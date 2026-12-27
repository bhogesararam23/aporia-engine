//! The assembly and the reference give the same numbers, and the numbers are right.

use aporia_kernel::{Ends, Term, in_assembly, product_up, products, reference, sum_up};

/// Numbers at which rounding does something of its own.
fn special() -> Vec<f64> {
    let mut out = vec![
        0.0,
        1.0,
        1.5,
        0.1,
        1.0 / 3.0,
        3.0,
        1e16,
        9_007_199_254_740_993.0,
    ];
    out.extend([
        f64::from_bits(1),
        f64::from_bits(2),
        f64::from_bits(3),
        f64::MIN_POSITIVE,
        f64::MIN_POSITIVE.next_down(),
        f64::MIN_POSITIVE.next_up(),
        1.0f64.next_up(),
        1.0f64.next_down(),
        f64::EPSILON,
        2f64.powi(-537),
        2f64.powi(-538) * 1.0f64.next_up(),
        1e-300,
        1e-160,
        1e160,
        1e300,
        f64::MAX,
        f64::MAX.next_down(),
        f64::MAX / 2.0,
        2f64.powi(1023),
        2f64.powi(970),
    ]);
    let negative: Vec<f64> = out.iter().map(|v| -v).collect();
    out.extend(negative);
    out
}

/// Numbers of every size, by Marsaglia's xorshift.
struct Numbers(u64);
impl Numbers {
    fn bits(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// A finite number between about 2^-spread and 2^spread.
    fn next(&mut self, spread: i32) -> f64 {
        let digits = self.bits() >> 12 | 0x3ff0_0000_0000_0000;
        let size = i32::try_from(self.bits() % u64::try_from(2 * spread + 1).unwrap()).unwrap();
        let sign = if self.bits() & 1 == 0 { 1.0 } else { -1.0 };
        let half = 2f64.powi((size - spread) / 2);
        (sign * f64::from_bits(digits) * half * half).clamp(f64::MIN, f64::MAX)
    }
}

/// `x + y - r` or `x * y - r` as a whole number of units of 2^-2148, by its sign.
fn exact(v: f64) -> (i128, i32) {
    let bits = v.to_bits();
    let power = i32::try_from(bits >> 52 & 0x7ff).unwrap();
    let digits = i128::from(bits & 0xf_ffff_ffff_ffff);
    let (digits, power) = if power == 0 {
        (digits, -1074)
    } else {
        (digits | 1 << 52, power - 1075)
    };
    (if v < 0.0 { -digits } else { digits }, power)
}

/// Is `r` the smallest number that is not below `a * b`?
fn is_product_up(a: f64, b: f64, r: f64) -> bool {
    let not_below = |r: f64| {
        if r == f64::INFINITY {
            return true;
        }
        if r == f64::NEG_INFINITY {
            return false;
        }
        let ((x, p), (y, q), (z, s)) = (exact(a), exact(b), exact(r));
        compare(z, s, x * y, p + q) != std::cmp::Ordering::Less
    };
    not_below(r) && !not_below(r.next_down())
}

/// Compare `a 2^p` and `b 2^q`, where both numbers have at most 106 digits.
fn compare(a: i128, p: i32, b: i128, q: i32) -> std::cmp::Ordering {
    if a.signum() != b.signum() || a == 0 || b == 0 {
        return a.signum().cmp(&b.signum());
    }
    let length = |v: i128| 128 - i32::try_from(v.unsigned_abs().leading_zeros()).unwrap();
    let (top, other) = (length(a) + p, length(b) + q);
    let by_size = if top == other {
        let least = p.min(q);
        // The same length, so the shift is at most 105 for a number of 53 digits.
        let (x, y) = (a.unsigned_abs(), b.unsigned_abs());
        let wide = |v: u128, by: i32| -> [u128; 2] {
            // Up to 211 digits in two halves.
            let by = u32::try_from(by).unwrap();
            if by == 0 {
                [0, v]
            } else if by < 128 {
                [v >> (128 - by), v << by]
            } else {
                [v << (by - 128), 0]
            }
        };
        wide(x, p - least).cmp(&wide(y, q - least))
    } else {
        top.cmp(&other)
    };
    if a > 0 { by_size } else { by_size.reverse() }
}

#[test]
fn a_product_is_rounded_to_the_next_number_above() {
    let all = special();
    for &a in &all {
        for &b in &all {
            if a != 0.0 && b != 0.0 {
                let r = product_up(a, b);
                assert!(is_product_up(a, b, r), "{a:e} * {b:e} is not {r:e}");
            }
        }
    }
    let mut numbers = Numbers(1);
    for spread in [10, 600, 1070, 2140] {
        for _ in 0..200_000 {
            let (a, b) = (numbers.next(spread / 2), numbers.next(spread / 2));
            let r = product_up(a, b);
            assert!(is_product_up(a, b, r), "{a:e} * {b:e} is not {r:e}");
        }
    }
}

fn same(acc: &[Ends], terms: &[Term<'_>]) {
    let (mut fast, mut slow) = (acc.to_vec(), acc.to_vec());
    products(&mut fast, terms);
    reference(&mut slow, terms);
    let bits = |v: &[Ends]| -> Vec<u64> { v.iter().flatten().map(|v| v.to_bits()).collect() };
    assert_eq!(
        bits(&fast),
        bits(&slow),
        "{acc:?} {terms:?}\n{fast:?}\n{slow:?}"
    );
}

fn between(a: f64, b: f64) -> Ends {
    [a.min(b), a.max(b)]
}

#[test]
fn every_pair_of_special_values_agrees_to_the_last_bit() {
    let all = special();
    for &a in &all {
        for &b in &all {
            // The product of two points, added to zero and to a third number, and then as the ends of ranges.
            for start in [0.0, 1.0, -1e-300, f64::MAX] {
                same(
                    &[[start; 2]],
                    &[Term {
                        s: &[[a; 2]],
                        by: [b; 2],
                    }],
                );
            }
            let s = [between(a, b), between(-a, b), between(0.0, a)];
            same(
                &[[0.0; 2]; 3],
                &[Term {
                    s: &s,
                    by: between(a, b),
                }],
            );
            same(
                &[between(a, b); 3],
                &[Term {
                    s: &s,
                    by: between(b, 1.0),
                }],
            );
        }
    }
}

#[test]
fn unbounded_ends_follow_the_rules_of_intervals() {
    let inf = f64::INFINITY;
    let mut acc = [[0.0; 2]];
    products(
        &mut acc,
        &[Term {
            s: &[[0.0, 0.0]],
            by: [-inf, inf],
        }],
    );
    assert_eq!(acc, [[0.0, 0.0]]);
    products(
        &mut acc,
        &[Term {
            s: &[[1.0, 2.0]],
            by: [3.0, inf],
        }],
    );
    assert_eq!(acc, [[3.0, inf]]);
    // The largest number is a bound of what lies beyond it.
    let mut acc = [[1e308; 2]];
    products(
        &mut acc,
        &[Term {
            s: &[[1e200; 2]],
            by: [1e200; 2],
        }],
    );
    assert_eq!(acc, [[f64::MAX, inf]]);
    assert_eq!(sum_up(inf, -inf), inf);
}

#[test]
fn long_sums_of_random_intervals_agree() {
    let mut numbers = Numbers(7);
    for round in 0..3_000u64 {
        let spread = [4, 60, 500, 1070][usize::try_from(round % 4).unwrap()];
        let n = usize::try_from(numbers.bits() % 9).unwrap();
        let count = usize::try_from(numbers.bits() % 70).unwrap();
        let mut some = |n: usize| -> Vec<Ends> {
            let mut one = || between(numbers.next(spread), numbers.next(spread));
            (0..n).map(|_| one()).collect()
        };
        let (acc, by) = (some(n), some(count));
        let parts: Vec<Vec<Ends>> = (0..count).map(|_| some(n)).collect();
        let terms: Vec<Term<'_>> = parts
            .iter()
            .zip(&by)
            .map(|(s, by)| Term { s, by: *by })
            .collect();
        same(&acc, &terms);
    }
}

/// If the rounding mode were not put back, everything after a kernel would be calculated wrongly.
#[test]
fn the_rounding_of_everything_else_is_left_alone() {
    let mut acc = [[0.1, 0.3]; 5];
    products(
        &mut acc,
        &[Term {
            s: &[[0.1, 0.7]; 5],
            by: [0.1, 0.3],
        }],
    );
    let (a, b) = std::hint::black_box((1.0, 1e-30));
    assert_eq!(a + b, 1.0);
    assert_eq!(-a - b, -1.0);
}

/// Not a promise, a look: `cargo test --release -p aporia-kernel -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn how_fast() {
    let mut numbers = Numbers(3);
    let s: Vec<Ends> = (0..6)
        .map(|_| between(numbers.next(4), numbers.next(4)))
        .collect();
    let terms: Vec<Term<'_>> = (0..16)
        .map(|_| Term {
            s: &s,
            by: [0.4, 0.5],
        })
        .collect();
    for (name, f) in [
        ("processor", products as fn(&mut [Ends], &[Term<'_>])),
        ("reference", reference),
    ] {
        let begin = std::time::Instant::now();
        let mut acc = [[0.0; 2]; 6];
        for _ in 0..100_000 {
            acc = [[0.0; 2]; 6];
            f(std::hint::black_box(&mut acc), std::hint::black_box(&terms));
        }
        let each = begin.elapsed().as_secs_f64() * 1e9 / (100_000.0 * 96.0);
        println!(
            "{name}: {each:.2} ns for one interval ({acc:?}), assembly {}",
            in_assembly()
        );
    }
}
