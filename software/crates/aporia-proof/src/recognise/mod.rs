//! A number is recognised (#249): `1.6449340668482264365` is `pi^2 / 6`.
//!
//! A relation with small whole coefficients is looked for between the number and some constants, by reducing a
//! lattice. With few digits and many constants there is always some relation, so what counts is how many of the
//! digits are left over when those that it takes to write the relation down, and to choose it among all that
//! were tried, are taken off. What is found is a conjecture: it agrees to the places given, and no further is
//! claimed.

mod constants;
mod integer;
mod lattice;

pub use constants::{Constant, constant_digits};

use crate::exact::Natural;
use integer::Int;
use std::fmt::Write as _;

/// The digits that have to be left over. Of numbers that are nothing, one in about `10^SPARE` would have them.
const SPARE: f64 = 6.0;

/// The fewest digits of a number that is looked at, and the most.
const FEWEST: usize = 6;
const MOST: usize = 80;

/// Places to which the constants are calculated beyond those of the number.
const GUARD: u32 = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The number, written with the constants.
    pub text: String,
    /// The significant digits that were given.
    pub digits: usize,
    /// The digits that the whole numbers of the relation take.
    pub used: f64,
    /// Those that choosing among the forms tried takes, and those that are left.
    pub chosen: f64,
    pub left: f64,
    /// How many forms were tried.
    pub tried: usize,
}

/// A number as it was written: its value times `10^places`, and how many of its digits count.
struct Decimal {
    value: Int,
    places: u32,
    digits: usize,
}

fn decimal(text: &str) -> Result<Decimal, String> {
    let (negative, rest) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (whole, part) = rest.split_once('.').unwrap_or((rest, ""));
    let all = [whole, part].concat();
    if whole.is_empty() || !all.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "`{text}` is not a number written with digits and a point"
        ));
    }
    let digits = all.trim_start_matches('0').len();
    if !(FEWEST..=MOST).contains(&digits) || part.len() > MOST {
        return Err(format!(
            "a number of {FEWEST} to {MOST} significant digits is needed, and `{text}` has {digits}"
        ));
    }
    let ten = Natural::from(10);
    let value = all.bytes().fold(Natural::zero(), |n, b| {
        n.mul(&ten).add(&Natural::from(u64::from(b - b'0')))
    });
    Ok(Decimal {
        value: Int::new(negative, value),
        places: u32::try_from(part.len()).map_err(|e| e.to_string())?,
        digits,
    })
}

/// A power of a constant, or 1.
#[derive(Clone, Copy)]
struct Term {
    constant: Option<Constant>,
    power: u32,
}

impl Term {
    fn name(self) -> String {
        match (self.constant, self.power) {
            (None, _) => "1".to_string(),
            (Some(c), 1) => c.name().to_string(),
            (Some(c), p) => format!("{}^{p}", c.name()),
        }
    }
}

/// Every choice of at most `most` of the constants, the fewer first.
fn choices(constants: &[Constant], most: usize) -> Vec<Vec<Constant>> {
    let mut out = vec![Vec::new()];
    let mut last = out.clone();
    for _ in 0..most.min(constants.len()) {
        let mut next = Vec::new();
        for chosen in &last {
            let after = chosen.last().map_or(0, |c| {
                1 + constants.iter().position(|x| x == c).unwrap_or(0)
            });
            for &c in &constants[after..] {
                let mut more: Vec<Constant> = chosen.clone();
                more.push(c);
                next.push(more);
            }
        }
        out.extend(next.iter().cloned());
        last = next;
    }
    out
}

/// A relation `a x + sum of b_i t_i = 0` with `a > 0`, that holds to the places of `x`.
struct Relation {
    own: Int,
    others: Vec<(Int, Term)>,
    used: f64,
}

/// The digits that it takes to pick this relation among all of `terms` whole numbers none larger than its
/// largest: there are `(2 h + 1)^terms` of them. A number that is nothing in particular meets one of them to `d`
/// digits with a chance of no more than about `10^-d` times that many.
///
/// To count each coefficient by its own size would be wrong: there are very many more relations with one large
/// coefficient and small others than that counts.
fn cost(coefficients: &[Int]) -> f64 {
    let Some(height) = coefficients.iter().map(Int::size).max() else {
        return 0.0;
    };
    let text = height.add(height).add(&Natural::one()).to_string();
    let leading: f64 = text[..text.len().min(15)].parse().unwrap_or(1.0);
    let rest = text.len().saturating_sub(15) as f64;
    coefficients.len() as f64 * (leading.log10() + rest)
}

/// Look for a relation between `x` and the terms. All are whole numbers of `unit = 10^-(places + GUARD)`, and `x`
/// is right to within `error` of them.
fn relation(x: &Int, error: &Natural, terms: &[(Term, Natural)]) -> Option<Relation> {
    let n = terms.len() + 1;
    let values: Vec<Int> = std::iter::once(x.clone())
        .chain(terms.iter().map(|(_, v)| Int::natural(v.clone())))
        .collect();
    // A unit of the last column is the error of `x`, so that a true relation leaves a short vector.
    let basis = (0..n)
        .map(|i| {
            let mut row: Vec<Int> = (0..n).map(|j| Int::of(i64::from(i == j))).collect();
            row.push(values[i].nearest(&Int::natural(error.clone())));
            row
        })
        .collect();
    let shortest = lattice::reduced(basis).swap_remove(0);
    let mut a: Vec<Int> = shortest[..n].to_vec();
    if a[0].is_zero() {
        return None;
    }
    if a[0].is_negative() {
        a = a.iter().map(Int::neg).collect();
    }
    // It holds when what is left over is no more than the error of `x`, taken as often as `x` is.
    let left = a
        .iter()
        .zip(&values)
        .fold(Int::of(0), |sum, (a, v)| sum.add(&a.mul(v)));
    if *left.size() > a[0].size().mul(error) {
        return None;
    }
    let used = cost(&a);
    let mut a = a.into_iter();
    let own = a.next()?;
    let others = a
        .zip(terms.iter().map(|(t, _)| *t))
        .filter(|(a, _)| !a.is_zero())
        .collect();
    Some(Relation { own, others, used })
}

/// `-sum of b_i t_i`, written, and whether it is one term.
fn sum_of(others: &[(Int, Term)]) -> (String, bool) {
    let mut out = String::new();
    for (b, term) in others {
        // The term is on the other side of the equation, so its sign is turned.
        let negative = !b.is_negative();
        let sign = match (out.is_empty(), negative) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        let size = b.size().to_string();
        let term = match term.constant {
            None => size,
            Some(_) if size == "1" => term.name(),
            Some(_) => format!("{size} * {}", term.name()),
        };
        let _ = write!(out, "{sign}{term}");
    }
    let single = others.len() == 1;
    (out, single)
}

/// The number that the relation says `x` is; with `inverted`, the relation is of `1 / x`.
fn written(relation: &Relation, inverted: bool) -> String {
    if relation.others.is_empty() {
        return "0".to_string();
    }
    let (sum, single) = sum_of(&relation.others);
    let own = relation.own.size().to_string();
    let wrapped = if single {
        sum.clone()
    } else {
        format!("({sum})")
    };
    if inverted {
        // x = a / sum.
        if single && sum.starts_with('-') {
            return format!("-{own} / {}", &sum[1..]);
        }
        let below = if single && !sum.contains('*') {
            sum
        } else {
            format!("({sum})")
        };
        return format!("{own} / {below}");
    }
    if own == "1" {
        sum
    } else {
        format!("{wrapped} / {own}")
    }
}

/// The number written with the constants, at most `together` of them at once, each up to the power `degree`.
///
/// # Errors
/// When `text` is not a number of enough digits.
pub fn recognise(
    text: &str,
    constants: &[Constant],
    degree: u32,
    together: usize,
) -> Result<Option<Found>, String> {
    let number = decimal(text)?;
    let places = number.places + GUARD;
    let ten = Natural::from(10);
    let unit = ten.power(places);
    let x = Int::new(
        number.value.is_negative(),
        number.value.size().mul(&ten.power(GUARD)),
    );
    let error = ten.power(GUARD);
    let degree = degree.clamp(1, 4);
    let powers: Vec<(Constant, Vec<Natural>)> = constants
        .iter()
        .map(|&c| {
            let one = c.fixed(places);
            let mut all = vec![one.clone()];
            for _ in 1..degree {
                let next = all[all.len() - 1].mul(&one).divided_by(&unit).0;
                all.push(next);
            }
            (c, all)
        })
        .collect();
    // The number itself, and one over it: `6 / pi^2` is a relation of the second.
    let mut forms = vec![(x.clone(), error.clone(), false)];
    if !x.is_zero() {
        let over = unit.mul(&unit).divided_by(x.size()).0;
        // The error of 1/x is that of x, divided by x^2.
        let moved = over.mul(&over).mul(&error).divided_by(&unit.mul(&unit)).0;
        let moved = moved.add(&Natural::one());
        forms.push((Int::new(x.is_negative(), over), moved, true));
    }
    let choices = choices(constants, together);
    let tried = choices.len() * forms.len();
    let chosen_cost = (tried as f64).log10();
    let mut best: Option<(usize, Found)> = None;
    for chosen in &choices {
        if best.as_ref().is_some_and(|(size, _)| *size < chosen.len()) {
            break;
        }
        let mut terms = vec![(
            Term {
                constant: None,
                power: 0,
            },
            unit.clone(),
        )];
        for c in chosen {
            let (constant, all) = powers.iter().find(|(x, _)| x == c).ok_or("no constant")?;
            for (power, value) in (1..).zip(all) {
                let term = Term {
                    constant: Some(*constant),
                    power,
                };
                terms.push((term, value.clone()));
            }
        }
        for (value, error, inverted) in &forms {
            // `phi^2 = phi + 1`: its square adds nothing, and would make the vectors dependent in all but name.
            let terms: Vec<(Term, Natural)> = terms
                .iter()
                .filter(|(t, _)| !dependent(*t))
                .cloned()
                .collect();
            let Some(found) = relation(value, error, &terms) else {
                continue;
            };
            // What the digits of 1/x are worth is what those of x are.
            let left = number.digits as f64 - found.used - chosen_cost;
            if left < SPARE || best.as_ref().is_some_and(|(_, b)| b.left >= left) {
                continue;
            }
            best = Some((
                chosen.len(),
                Found {
                    text: written(&found, *inverted),
                    digits: number.digits,
                    used: found.used,
                    chosen: chosen_cost,
                    left,
                    tried,
                },
            ));
        }
    }
    Ok(best.map(|(_, found)| found))
}

/// Whether a power of a constant is a whole combination of lower terms.
fn dependent(term: Term) -> bool {
    use Constant::{Phi, Sqrt2, Sqrt3, Sqrt5};
    term.power >= 2 && matches!(term.constant, Some(Sqrt2 | Sqrt3 | Sqrt5 | Phi))
}
