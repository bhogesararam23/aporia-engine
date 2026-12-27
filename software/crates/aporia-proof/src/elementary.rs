//! Enclosures of the elementary functions, made from the four operations and a square root.
//!
//! No library function is trusted here. Each value is a Taylor series evaluated in interval
//! arithmetic, plus the Lagrange form of its remainder as one more interval, after the argument has
//! been brought near zero. That gives an interval in which the exact value lies, whatever the
//! machine's own `exp` or `sin` would have answered.
//!
//! Only the end points of an interval are evaluated this way. Between them the functions are
//! monotone, apart from `sin`, `cos` and `cosh`, whose turning points are looked up.

use crate::interval::{Interval, Reading::Exact};
use std::f64::consts::{FRAC_PI_2, LN_2, LN_10};

const TWO: Interval = Interval::point(2.0);

/// The high part of ln 2, with enough trailing zeros that its product with an exponent is exact, and
/// the rest of it (the split of W. J. Cody and W. Waite).
const LN2_HIGH: f64 = f64::from_bits(0x3fe6_2e42_fee0_0000);
const LN2_LOW: f64 = f64::from_bits(0x3dea_39ef_3579_3c76);
/// The same split of half a turn.
const HALF_PI_HIGH: f64 = f64::from_bits(0x3ff9_21fb_5440_0000);
const HALF_PI_LOW: f64 = f64::from_bits(0x3dd0_b461_1a62_6331);

/// Beyond this many quarter turns the split above is no longer exact, and the answer is `[-1, 1]`.
const MOST_QUARTERS: f64 = 1_000_000.0;
/// Above this the exponential is larger than every binary64 number, below the other it rounds to 0.
pub const EXP_OVERFLOW: f64 = 709.79;
const EXP_UNDERFLOW: f64 = -745.2;

fn add(a: Interval, b: Interval) -> Interval {
    a.add(&b, Exact)
}

fn sub(a: Interval, b: Interval) -> Interval {
    a.sub(&b, Exact)
}

fn mul(a: Interval, b: Interval) -> Interval {
    a.mul(&b, Exact)
}

/// A quotient whose divisor is known not to hold zero.
fn div(a: Interval, b: Interval) -> Interval {
    a.div(&b, Exact).unwrap_or(Interval::WHOLE)
}

/// The interval between two neighbouring numbers on either side of a rounded constant.
fn about(v: f64) -> Interval {
    Interval::point(v).widened(1)
}

#[must_use]
pub fn half_pi() -> Interval {
    // The binary64 number is below the constant.
    Interval::new(FRAC_PI_2, FRAC_PI_2.next_up())
}

#[must_use]
pub fn pi() -> Interval {
    mul(TWO, half_pi())
}

/// `sum of x^k / k!` for the `k` in `first, first + step, ...`, with the signs of `sign` applied
/// alternately, and the Lagrange remainder of the first term left out.
fn taylor(x: Interval, first: u32, step: u32, alternating: bool, bound: f64) -> Interval {
    let power = if step == 1 { x } else { x.square(Exact) };
    let mut term = if first == 0 { Interval::ONE } else { x };
    let mut total = Interval::ZERO;
    let mut k = first;
    let mut negative = false;
    for _ in 0..18 {
        total = if negative {
            sub(total, term)
        } else {
            add(total, term)
        };
        negative = alternating && !negative;
        term = mul(term, power);
        for next in k + 1..=k + step {
            term = div(term, Interval::point(f64::from(next)));
        }
        k += step;
        if term.magnitude() < 1e-19 * total.magnitude() {
            break;
        }
    }
    // Every derivative is at most `bound` on the way from zero, so the rest is at most the first
    // term left out, times that.
    let rest = mul(Interval::point(term.magnitude()), Interval::point(bound)).hi;
    add(total, Interval::new(-rest, rest))
}

/// `2^k`, exactly, for a `k` that a normal number can hold.
fn power_of_two(k: i32) -> f64 {
    f64::from_bits(((1023 + k) as u64) << 52)
}

/// The exponential of one number.
#[must_use]
pub fn exp_at(x: f64) -> Interval {
    if x == 0.0 {
        return Interval::ONE;
    }
    if x > EXP_OVERFLOW {
        return Interval::new(f64::MAX, f64::INFINITY);
    }
    if x < EXP_UNDERFLOW {
        return Interval::new(0.0, f64::from_bits(1));
    }
    let k = (x / LN_2).round();
    let times = Interval::point(k);
    let r = sub(
        sub(Interval::point(x), mul(times, Interval::point(LN2_HIGH))),
        mul(times, about(LN2_LOW)),
    );
    // On |r| < 0.35 no derivative of the exponential exceeds 2.
    let y = taylor(r, 0, 1, false, 2.0);
    let k = k as i32;
    let half = k / 2;
    let scaled = mul(
        mul(y, Interval::point(power_of_two(half))),
        Interval::point(power_of_two(k - half)),
    );
    Interval::new(scaled.lo.max(0.0), scaled.hi)
}

#[must_use]
pub fn exp(x: Interval) -> Interval {
    Interval::new(exp_at(x.lo).lo, exp_at(x.hi).hi)
}

/// The natural logarithm of one number that is not negative; of zero it is minus infinity.
#[must_use]
pub fn ln_at(x: f64) -> Interval {
    if x <= 0.0 {
        return Interval::new(f64::NEG_INFINITY, f64::MIN);
    }
    if x.is_infinite() {
        return Interval::new(f64::MAX.sqrt().ln(), f64::INFINITY);
    }
    // x = m * 2^e with m between the square roots of 1/2 and 2.
    let (scaled, shift) = if x < f64::MIN_POSITIVE {
        (x * power_of_two(60), -60)
    } else {
        (x, 0)
    };
    let bits = scaled.to_bits();
    let mut e = ((bits >> 52) as i32) - 1023 + shift;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > std::f64::consts::SQRT_2 {
        m /= 2.0;
        e += 1;
    }
    let mantissa = artanh_series(div(
        sub(Interval::point(m), Interval::ONE),
        add(Interval::point(m), Interval::ONE),
    ));
    let e = Interval::point(f64::from(e));
    add(
        mul(e, Interval::point(LN2_HIGH)),
        add(mul(e, about(LN2_LOW)), mantissa),
    )
}

/// `ln((1 + s) / (1 - s)) = 2 (s + s^3/3 + s^5/5 + ...)` for `|s| < 0.18`.
fn artanh_series(s: Interval) -> Interval {
    let square = s.square(Exact);
    let mut power = s;
    let mut total = Interval::ZERO;
    let mut k = 1.0;
    for _ in 0..16 {
        total = add(total, div(power, Interval::point(k)));
        power = mul(power, square);
        k += 2.0;
        if power.magnitude() < 1e-19 * total.magnitude() {
            break;
        }
    }
    // What is left out is smaller than a geometric series with the ratio s^2 < 1/30.
    let rest = mul(Interval::point(power.magnitude()), Interval::point(1.1)).hi;
    mul(TWO, add(total, Interval::new(-rest, rest)))
}

#[must_use]
pub fn ln(x: Interval) -> Interval {
    Interval::new(ln_at(x.lo).lo, ln_at(x.hi).hi)
}

/// The logarithm of a power of the base, which is a whole number.
fn whole_log(v: f64, base: f64) -> Option<f64> {
    if v <= 0.0 || v.is_infinite() {
        return None;
    }
    if base == 2.0 {
        let normal = v >= f64::MIN_POSITIVE && v.to_bits() << 12 == 0;
        return normal.then(|| ((v.to_bits() >> 52) as i32 - 1023).into());
    }
    // 10^22 is the largest power of ten that is a binary64 number.
    (0..=22).map(f64::from).find(|k| base.powi(*k as i32) == v)
}

/// The logarithm to the base 2 or 10.
#[must_use]
pub fn log(x: Interval, base: f64) -> Interval {
    let mut out = log_between(x, base);
    if let Some(k) = whole_log(x.lo, base) {
        out.lo = k;
    }
    if let Some(k) = whole_log(x.hi, base) {
        out.hi = k;
    }
    out
}

fn log_between(x: Interval, base: f64) -> Interval {
    let scale = if base == 2.0 {
        // The binary64 value of ln 2 is below the constant.
        Interval::new(LN_2, LN_2.next_up())
    } else {
        about(LN_10)
    };
    div(ln(x), scale)
}

/// The sine and the cosine of one number.
fn sin_cos_at(x: f64) -> (Interval, Interval) {
    let quarters = (x / FRAC_PI_2).round();
    if quarters.is_nan() || quarters.abs() > MOST_QUARTERS {
        let all = Interval::new(-1.0, 1.0);
        return (all, all);
    }
    let times = Interval::point(quarters);
    let r = sub(
        sub(
            Interval::point(x),
            mul(times, Interval::point(HALF_PI_HIGH)),
        ),
        mul(times, about(HALF_PI_LOW)),
    );
    let one = |v: Interval| Interval::new(v.lo.max(-1.0), v.hi.min(1.0));
    let sin = one(taylor(r, 1, 2, true, 1.0));
    let cos = one(taylor(r, 0, 2, true, 1.0));
    match (quarters as i64).rem_euclid(4) {
        0 => (sin, cos),
        1 => (cos, sin.neg()),
        2 => (sin.neg(), cos.neg()),
        _ => (cos.neg(), sin),
    }
}

/// The whole numbers `n` for which `n` quarter turns may lie inside the interval, or `None` when there
/// are more than one turn of them.
fn quarter_turns(x: Interval) -> Option<Vec<i64>> {
    if !x.is_bounded() || x.magnitude() > MOST_QUARTERS || x.width() > 6.0 {
        return None;
    }
    let q = div(x, half_pi());
    Some((q.lo.ceil() as i64..=q.hi.floor() as i64).collect())
}

fn wave(x: Interval, sine: bool) -> Interval {
    let Some(turns) = quarter_turns(x) else {
        return Interval::new(-1.0, 1.0);
    };
    let at = |v: f64| {
        let (sin, cos) = sin_cos_at(v);
        if sine { sin } else { cos }
    };
    let mut out = at(x.lo).hull(&at(x.hi));
    let top = i64::from(sine);
    for n in turns {
        match n.rem_euclid(4) {
            r if r == top => out.hi = 1.0,
            r if r == top + 2 => out.lo = -1.0,
            _ => {}
        }
    }
    out
}

#[must_use]
pub fn sin(x: Interval) -> Interval {
    wave(x, true)
}

#[must_use]
pub fn cos(x: Interval) -> Interval {
    wave(x, false)
}

/// The tangent, or `None` when the interval may hold a pole.
#[must_use]
pub fn tan(x: Interval) -> Option<Interval> {
    if quarter_turns(x)?.iter().any(|n| n % 2 != 0) {
        return None;
    }
    let at = |v: f64| {
        let (sin, cos) = sin_cos_at(v);
        sin.div(&cos, Exact)
    };
    Some(Interval::new(at(x.lo)?.lo, at(x.hi)?.hi))
}

/// The arc tangent of one number.
#[must_use]
pub fn atan_at(x: f64) -> Interval {
    if x < 0.0 {
        return atan_at(-x).neg();
    }
    if x.is_infinite() {
        return half_pi();
    }
    if x > 1.0 {
        return sub(
            half_pi(),
            atan_small(div(Interval::ONE, Interval::point(x))),
        );
    }
    atan_small(Interval::point(x))
}

/// The arc tangent on `[0, 1]`: halved twice with `atan x = 2 atan(x / (1 + sqrt(1 + x^2)))`, then
/// Gregory's series, whose error is below the first term left out.
fn atan_small(x: Interval) -> Interval {
    let mut y = x;
    for _ in 0..2 {
        let root = add(Interval::ONE, y.square(Exact)).sqrt(Exact);
        y = div(y, add(Interval::ONE, root));
    }
    let square = y.square(Exact);
    let mut power = y;
    let mut total = Interval::ZERO;
    let mut k = 1.0;
    for i in 0..16 {
        let term = div(power, Interval::point(k));
        total = if i % 2 == 0 {
            add(total, term)
        } else {
            sub(total, term)
        };
        power = mul(power, square);
        k += 2.0;
    }
    let rest = div(power, Interval::point(k)).magnitude();
    mul(Interval::point(4.0), add(total, Interval::new(-rest, rest)))
}

#[must_use]
pub fn atan(x: Interval) -> Interval {
    Interval::new(atan_at(x.lo).lo, atan_at(x.hi).hi)
}

/// The arc sine of the part of the interval inside `[-1, 1]`.
#[must_use]
pub fn asin(x: Interval) -> Interval {
    let at = |v: f64| {
        let v = v.clamp(-1.0, 1.0);
        if v.abs() == 1.0 {
            return if v > 0.0 { half_pi() } else { half_pi().neg() };
        }
        let p = Interval::point(v);
        let across = mul(sub(Interval::ONE, p), add(Interval::ONE, p)).sqrt(Exact);
        let ratio = div(p, across);
        Interval::new(atan_at(ratio.lo).lo, atan_at(ratio.hi).hi)
    };
    Interval::new(at(x.lo).lo, at(x.hi).hi)
}

#[must_use]
pub fn acos(x: Interval) -> Interval {
    let v = sub(half_pi(), asin(x));
    Interval::new(v.lo.max(0.0), v.hi)
}

/// The hyperbolic sine of one number. Near zero it is summed, because there the difference of two
/// exponentials would lose the digits.
fn sinh_at(v: f64) -> Interval {
    if v.abs() < 1.0 {
        return taylor(Interval::point(v), 1, 2, false, 2.0);
    }
    mul(Interval::point(0.5), sub(exp_at(v), exp_at(-v)))
}

fn cosh_at(v: f64) -> Interval {
    mul(Interval::point(0.5), add(exp_at(v), exp_at(-v)))
}

#[must_use]
pub fn sinh(x: Interval) -> Interval {
    Interval::new(sinh_at(x.lo).lo, sinh_at(x.hi).hi)
}

#[must_use]
pub fn cosh(x: Interval) -> Interval {
    let x = x.abs();
    Interval::new(cosh_at(x.lo).lo.max(1.0), cosh_at(x.hi).hi)
}

#[must_use]
pub fn tanh(x: Interval) -> Interval {
    // Away from zero as 1 - 2 / (e^2x + 1), which is smooth also where e^2x is no number any more.
    let at = |v: f64| {
        if v.abs() < 1.0 {
            return div(sinh_at(v), cosh_at(v));
        }
        let e = exp(mul(TWO, Interval::point(v)));
        sub(Interval::ONE, div(TWO, add(e, Interval::ONE)))
    };
    Interval::new(at(x.lo).lo.max(-1.0), at(x.hi).hi.min(1.0))
}

/// The cube root: a candidate, moved outwards until its cube shows that it is on the right side.
#[must_use]
pub fn cbrt(x: Interval) -> Interval {
    let cube = |v: f64| mul(Interval::point(v), Interval::point(v).square(Exact));
    let below = |v: f64| {
        let mut r = v.cbrt();
        while cube(r).hi > v {
            r = r.next_down();
        }
        r
    };
    if !x.is_bounded() {
        return Interval::WHOLE;
    }
    if x.is_point() && cube(x.lo.cbrt().round()).lo == x.lo && cube(x.lo.cbrt().round()).is_point()
    {
        return Interval::point(x.lo.cbrt().round());
    }
    Interval::new(below(x.lo), -below(-x.hi))
}

/// A whole power, by repeated squaring of the absolute value.
#[must_use]
pub fn powi(x: Interval, n: u32) -> Interval {
    let raise = |v: f64| {
        let mut base = Interval::point(v);
        let mut out = Interval::ONE;
        let mut left = n;
        while left > 0 {
            if left & 1 == 1 {
                out = mul(out, base);
            }
            left >>= 1;
            if left > 0 {
                base = base.square(Exact);
            }
        }
        out
    };
    if n == 0 {
        Interval::ONE
    } else if n % 2 == 1 {
        let signed = |v: f64| {
            if v < 0.0 { raise(-v).neg() } else { raise(v) }
        };
        Interval::new(signed(x.lo).lo, signed(x.hi).hi)
    } else {
        let x = x.abs();
        Interval::new(raise(x.lo).lo, raise(x.hi).hi)
    }
}
