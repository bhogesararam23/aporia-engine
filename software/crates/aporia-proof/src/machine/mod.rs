//! Is the C library on this machine as good as the proofs assume (#286)?
//!
//! What a program calculates as binary64 goes through `exp`, `sin` and the like, for which IEEE 754 promises nothing.
//! A proof about it allows each answer [`LIBRARY_ULPS`] units in the last place from the true value, on the right side
//! of zero. Here that is looked at, on the machine at hand: at 700 places for each function, the hard ones among them,
//! against true values that `mpmath`, a program that is not ours, calculated with 200 binary digits
//! (`scripts/libm_table.py` writes the table, and CI writes it again to see that it is the same). Places are tried and
//! not all of them, so this is a measurement and no proof.

use crate::interval::LIBRARY_ULPS;

const TABLE: &[u8] = include_bytes!("table.bin");
const RECORD: usize = 33;

/// The functions, in the order of the numbers in the table. [`compute`] is what the program calls.
const NAMES: [&str; 15] = [
    "exp", "ln", "log2", "log10", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh",
    "tanh", "cbrt", "pow",
];

/// A function of the library, of one number or of two, by its number in the table: the same calls that the interpreter
/// makes.
fn compute(number: u8, x: f64, y: f64) -> f64 {
    match number {
        0 => x.exp(),
        1 => x.ln(),
        2 => x.log2(),
        3 => x.log10(),
        4 => x.sin(),
        5 => x.cos(),
        6 => x.tan(),
        7 => x.asin(),
        8 => x.acos(),
        9 => x.atan(),
        10 => x.sinh(),
        11 => x.cosh(),
        12 => x.tanh(),
        13 => x.cbrt(),
        _ => x.powf(y),
    }
}

/// What was found for one function.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    pub name: &'static str,
    pub tried: usize,
    /// Places at which the answer is further from the truth than the proofs allow, or on the wrong side of zero. Any
    /// one is a reason not to trust a proof about `binary64` on this machine.
    pub beyond: usize,
    /// The furthest that an answer was from the truth, in units in the last place.
    pub worst: f64,
    /// Where that was.
    pub at: (f64, f64),
}

/// Every function of the table, with what this machine's library gives for it.
#[must_use]
pub fn measure() -> Vec<Measured> {
    measured(compute)
}

fn measured(machine: fn(u8, f64, f64) -> f64) -> Vec<Measured> {
    let mut out: Vec<Measured> = NAMES
        .iter()
        .map(|name| Measured {
            name,
            tried: 0,
            beyond: 0,
            worst: 0.0,
            at: (0.0, 0.0),
        })
        .collect();
    for record in TABLE.as_chunks::<RECORD>().0 {
        let number = record[0];
        let mut words = record[1..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| f64::from_le_bytes(*b));
        let mut next = || words.next().unwrap_or(f64::NAN);
        let (x, y, high, low) = (next(), next(), next(), next());
        let got = machine(number, x, y);
        let seen = &mut out[usize::from(number)];
        seen.tried += 1;
        let unit = high.abs().next_up() - high.abs();
        // The first subtraction is exact when the two are close, and when they are not it does not matter.
        let error = if got.is_finite() {
            ((got - high) - low).abs() / unit
        } else {
            f64::INFINITY
        };
        if error > seen.worst {
            (seen.worst, seen.at) = (error, (x, y));
        }
        let wrong_side = (high > 0.0 && got < 0.0) || (high < 0.0 && got > 0.0);
        if error > f64::from(LIBRARY_ULPS) || wrong_side {
            seen.beyond += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{NAMES, RECORD, TABLE, compute, measure, measured};

    #[test]
    fn this_machines_library_is_as_good_as_the_proofs_assume() {
        assert_eq!(TABLE.len() % RECORD, 0);
        let all = measure();
        assert_eq!(all.len(), NAMES.len());
        for seen in all {
            assert_eq!(seen.tried, 700, "{seen:?}");
            assert_eq!(seen.beyond, 0, "{seen:?}");
        }
    }

    #[test]
    fn a_library_that_is_wrong_is_noticed() {
        // 16 units in the last place, and an answer on the wrong side of zero.
        let far = measured(|n, x, y| compute(n, x, y) * (1.0 + 16.0 * f64::EPSILON));
        assert!(far.iter().all(|seen| seen.beyond > 500), "{far:?}");
        let turned = measured(|n, x, y| -compute(n, x, y));
        assert!(turned.iter().all(|seen| seen.beyond > 500), "{turned:?}");
        let nothing = measured(|_, _, _| f64::NAN);
        assert!(
            nothing.iter().all(|seen| seen.beyond == seen.tried),
            "{nothing:?}"
        );
    }
}
