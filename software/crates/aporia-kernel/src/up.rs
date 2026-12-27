//! The four operations every verdict rests on: a sum, a product, a quotient and a root, rounded to the next
//! number that is not below the exact result.
//!
//! Rust rounds to the nearest number. The error it made is known exactly, or at least its sign: for a sum by
//! Knuth's `TwoSum`, for the others by a fused multiply-add. Where the result came out too small, the next
//! number is the right one. Rounding down is rounding up with the signs changed.
//!
//! The same text in C is `software/verification/rounding.h`. A model checker proves it for every pair of
//! numbers of binary32 (the sum), and a program tries every pair of a format of 16 bits (all four).
//! `tests/against_c.rs` holds the two texts against each other.

/// 2^-900. Below this the error of a product or a quotient may have no room above the smallest number.
const SMALL: f64 = f64::from_bits((1023 - 900) << 52);
/// 2^400. A divisor from here on needs no care.
const LARGE: f64 = f64::from_bits((1023 + 400) << 52);
/// 2^600, which makes a small number large enough, and its square root. Powers of two change no digit.
const BY: f64 = f64::from_bits((1023 + 600) << 52);
const HALF_BY: f64 = f64::from_bits((1023 + 300) << 52);

/// `a + b`, rounded up. An infinity against its opposite says nothing about a bound, so it is infinite.
#[inline]
#[must_use]
pub fn sum_up(a: f64, b: f64) -> f64 {
    let s = a + b;
    if s.is_nan() {
        return f64::INFINITY;
    }
    if a.is_infinite() || b.is_infinite() {
        return s;
    }
    if s.is_infinite() {
        // Beyond the largest number: rounded up it is infinite, or minus the largest one.
        return if s > 0.0 { s } else { f64::MIN };
    }
    let bb = s - a;
    let error = (a - (s - bb)) + (b - bb);
    if error.is_nan() {
        // A step on the way overflowed, which takes two numbers close to the largest. Their halves are exact.
        let (a, b, s) = (a / 2.0, b / 2.0, s / 2.0);
        let bb = s - a;
        let error = (a - (s - bb)) + (b - bb);
        return if error > 0.0 {
            2.0 * s.next_up()
        } else {
            2.0 * s
        };
    }
    if error > 0.0 { s.next_up() } else { s }
}

/// `a * b`, rounded up. Zero times an unbounded end is zero, because an interval has no infinity in it.
#[inline]
#[must_use]
pub fn product_up(a: f64, b: f64) -> f64 {
    let p = a * b;
    if a == 0.0 || b == 0.0 {
        return 0.0;
    }
    if a.is_infinite() || b.is_infinite() {
        return p;
    }
    if p.is_infinite() {
        return if p > 0.0 { p } else { f64::MIN };
    }
    if p == 0.0 {
        // Too small for any number, and not zero.
        return if (a > 0.0) == (b > 0.0) {
            f64::from_bits(1)
        } else {
            0.0
        };
    }
    let error = if p.abs() < SMALL {
        let (small, large) = if a.abs() < b.abs() { (a, b) } else { (b, a) };
        (small * BY).mul_add(large, -(p * BY))
    } else {
        a.mul_add(b, -p)
    };
    if error > 0.0 { p.next_up() } else { p }
}

/// `a / b`, rounded up, for a `b` that is not zero.
#[inline]
#[must_use]
pub fn quotient_up(a: f64, b: f64) -> f64 {
    let q = a / b;
    if q.is_nan() {
        // Both are infinite, so every ratio of that sign is possible.
        return if (a > 0.0) == (b > 0.0) {
            f64::INFINITY
        } else {
            0.0
        };
    }
    if a.is_infinite() || b.is_infinite() || a == 0.0 {
        return q;
    }
    if q.is_infinite() {
        return if q > 0.0 { q } else { f64::MIN };
    }
    let (a, b) = if a.abs() < SMALL && b.abs() < LARGE {
        (a * BY, b * BY)
    } else {
        (a, b)
    };
    let rest = (-q).mul_add(b, a);
    if if b > 0.0 { rest > 0.0 } else { rest < 0.0 } {
        q.next_up()
    } else {
        q
    }
}

/// `x - r * r`, or its sign where that is too small.
fn root_error(x: f64, r: f64) -> f64 {
    if x < SMALL {
        let r = r * HALF_BY;
        (-r).mul_add(r, x * BY)
    } else {
        (-r).mul_add(r, x)
    }
}

/// The square root of a number that is not negative, rounded up.
#[inline]
#[must_use]
pub fn root_up(x: f64) -> f64 {
    let r = x.sqrt();
    let exact = x == 0.0 || x.is_infinite();
    if !exact && root_error(x, r) > 0.0 {
        r.next_up()
    } else {
        r
    }
}

/// The square root of a number that is not negative, rounded down.
#[inline]
#[must_use]
pub fn root_down(x: f64) -> f64 {
    let r = x.sqrt();
    let exact = x == 0.0 || x.is_infinite();
    if !exact && root_error(x, r) < 0.0 {
        r.next_down()
    } else {
        r
    }
}
