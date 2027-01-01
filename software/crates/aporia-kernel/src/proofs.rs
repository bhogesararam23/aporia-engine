//! Proofs about the four operations on the compiled Rust itself, for every binary64 number, by the model checker
//! Kani (`scripts/kani.sh`, and CI). The C text in `software/verification` is a copy; this is not.
//!
//! What they show: that no input makes an operation panic or gives no number (a square root only that far); that the sum of two numbers that are far
//! apart is the exact one rounded up; that a product of two numbers of ordinary size is never below the exact one. The
//! other properties are too hard for a SAT solver and are stated in `software/verification/README.md`.

use crate::up::{product_up, quotient_up, root_down, root_up, sum_up};

/// Any number that is one: also infinite, zero and subnormal.
fn any() -> f64 {
    let v: f64 = kani::any();
    kani::assume(!v.is_nan());
    v
}

#[kani::proof]
fn a_sum_is_a_number() {
    let (a, b) = (any(), any());
    let r = sum_up(a, b);
    assert!(!r.is_nan());
    // An overflow is infinite, or the largest negative number, and nothing below the exact sum.
    let s = a + b;
    if s == f64::INFINITY {
        assert!(r == f64::INFINITY);
    }
}

#[kani::proof]
fn a_product_is_a_number() {
    let (a, b) = (any(), any());
    assert!(!product_up(a, b).is_nan());
}

#[kani::proof]
fn a_quotient_is_a_number() {
    let (a, b) = (any(), any());
    kani::assume(b != 0.0);
    assert!(!quotient_up(a, b).is_nan());
}

/// Only that they are numbers. Kani takes a square root to be any number near the root, and not even the same one
/// twice (two calls on one input differ, which was tried), so it cannot compare the two bounds.
#[kani::proof]
fn a_root_is_a_number() {
    let a = any();
    kani::assume(a >= 0.0);
    assert!(!root_down(a).is_nan() && !root_up(a).is_nan());
}

/// The exponent of a finite number, and 1 for a subnormal one, which has the same weight.
fn exponent(x: f64) -> i32 {
    ((x.to_bits() >> 52 & 0x7ff) as i32).max(1)
}

/// For two numbers of which one is more than 64 binary places smaller: the exact sum lies strictly between the larger
/// one and a neighbour of it, so the larger one rounded up is forced, whatever the smaller one is.
#[kani::proof]
fn a_sum_of_numbers_far_apart_is_rounded_up() {
    let (a, b) = (any(), any());
    kani::assume(a.is_finite() && b.is_finite() && a != 0.0 && b != 0.0);
    // Below the largest numbers, where a step up is the next number and not infinity.
    kani::assume(exponent(a) - exponent(b) > 64 && exponent(a) < 2000);
    let r = sum_up(a, b);
    assert!(r == if b > 0.0 { a.next_up() } else { a });
    assert!(sum_up(b, a) == r);
}

/// Sizes between 2^-400 and 2^400, where neither the product nor its error leaves the range of the format. Written as a
/// comparison of the number, which the solver manages in minutes; written with the exponent it had not in twenty.
fn middle() -> f64 {
    const LEAST: f64 = f64::from_bits((1023 - 400) << 52);
    const MOST: f64 = f64::from_bits((1023 + 400) << 52);
    let v: f64 = kani::any();
    kani::assume(v.abs() >= LEAST && v.abs() <= MOST);
    v
}

/// A fused multiply-add rounds once, so its sign is that of the exact `a * b - r`.
#[kani::proof]
fn a_product_is_never_below_the_exact_one() {
    let (a, b) = (middle(), middle());
    let r = product_up(a, b);
    assert!(a.mul_add(b, -r) <= 0.0);
}
