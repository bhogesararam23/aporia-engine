//! Proofs about the whole numbers of any size, on the compiled Rust, by Kani (`scripts/kani.sh`, and CI). Every proof
//! by algebra rests on them. Here every number of one and of two digits of 32 bits is compared with Rust's own 128-bit
//! integers; how many digits there are is fixed in each proof, so that the loops are too. Longer numbers go through the
//! same loops, which is an argument and not a proof, and division, whose loop multiplies, is not proven here but tried.

use super::natural::Natural;

/// A number of one digit, and one of two, with every value that it can have.
fn one_digit() -> (Natural, u128) {
    let d: u32 = kani::any();
    kani::assume(d != 0);
    (Natural::of_digits([d]), u128::from(d))
}

fn two_digits() -> (Natural, u128) {
    let (low, high): (u32, u32) = (kani::any(), kani::any());
    kani::assume(high != 0);
    (
        Natural::of_digits([low, high]),
        u128::from(high) << 32 | u128::from(low),
    )
}

fn value(n: &Natural) -> u128 {
    n.to_u128().expect("at most four digits")
}

fn sum_and_difference((a, x): (Natural, u128), (b, y): (Natural, u128)) {
    assert!(value(&a.add(&b)) == x + y);
    if x >= y {
        assert!(value(&a.sub(&b)) == x - y);
    }
}

#[kani::proof]
#[kani::unwind(8)]
fn sums_and_differences_of_short_numbers() {
    sum_and_difference(one_digit(), one_digit());
}

#[kani::proof]
#[kani::unwind(8)]
fn sums_and_differences_of_long_and_short_numbers() {
    sum_and_difference(two_digits(), one_digit());
}

#[kani::proof]
#[kani::unwind(8)]
fn sums_and_differences_of_long_numbers() {
    sum_and_difference(two_digits(), two_digits());
}

#[kani::proof]
#[kani::unwind(8)]
fn products_of_short_numbers() {
    let ((a, x), (b, y)) = (one_digit(), one_digit());
    assert!(value(&a.mul(&b)) == x * y);
}

/// Every shift to the right within a digit, and past one.
#[kani::proof]
#[kani::unwind(5)]
fn shifts_to_the_right() {
    let (a, x) = two_digits();
    let part: usize = kani::any();
    kani::assume(part < 32);
    assert!(value(&a.shifted_right(part)) == x >> part);
}

#[kani::proof]
#[kani::unwind(5)]
fn shifts_past_a_digit_to_the_right() {
    let (a, x) = two_digits();
    assert!(value(&a.shifted_right(32)) == x >> 32);
    assert!(value(&a.shifted_right(45)) == x >> 45);
    assert!(value(&a.shifted_right(70)) == x >> 70);
}

/// A shift to the left by a symbolic distance runs out of memory, so these are the distances that have something of
/// their own: none, one bit, many, all but one, and past a digit.
#[kani::proof]
#[kani::unwind(5)]
fn shifts_to_the_left() {
    let (a, x) = two_digits();
    assert!(value(&a.shifted_left(0)) == x);
    assert!(value(&a.shifted_left(1)) == x << 1);
    assert!(value(&a.shifted_left(13)) == x << 13);
    assert!(value(&a.shifted_left(31)) == x << 31);
    assert!(value(&a.shifted_left(32)) == x << 32);
}

#[kani::proof]
#[kani::unwind(8)]
fn the_order_and_the_lengths_are_right() {
    let ((a, x), (b, y)) = (two_digits(), one_digit());
    assert!(a.cmp(&b) == x.cmp(&y));
    assert!(a.bits() == (128 - x.leading_zeros()) as usize);
    assert!(a.trailing_zeros() == x.trailing_zeros() as usize);
}
