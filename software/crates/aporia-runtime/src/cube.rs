//! The cube root, rounded to the nearest number.
//!
//! Libraries differ here by units in the last place: glibc's `cbrt` is two off at 2.9729875822907497, and the one
//! that Rust brings with it is not. A model has to give the same bits on every machine, and in the C that it is
//! written out as ([`crate::c`]), so the library's answer is only where this starts.

/// `value = mantissa * 2^exponent`, for a number above zero.
fn parts(v: f64) -> (u64, i32) {
    let bits = v.to_bits();
    let (field, mantissa) = (bits >> 52, bits & ((1 << 52) - 1));
    if field == 0 {
        (mantissa, -1074)
    } else {
        (mantissa | 1 << 52, field as i32 - 1075)
    }
}

/// Is the cube of the middle between `y` and the next number above it larger than `x`? Both are above zero.
///
/// The middle is `M * 2^(e-1)` with an odd `M` of at most 54 digits, so its cube is a whole number of at most 162
/// binary digits times a power of two, and the comparison is exact. It cannot be equal to `x`, which has 53.
fn middle_cubed_above(y: f64, x: f64) -> bool {
    let (m, e) = parts(y);
    let (n, j) = parts(x);
    let middle = u128::from(2 * m + 1);
    let square = middle * middle;
    let low_part = u128::from(square as u64) * middle;
    let high_part = (square >> 64) * middle;
    let (low, carry) = low_part.overflowing_add(high_part << 64);
    let top = (high_part >> 64) + u128::from(carry);
    // cube > n * 2^shift, where shift is between 106 and 162 for a y that is near the root.
    let shift = j - 3 * (e - 1);
    let n = u128::from(n);
    let (high, rest) = match shift {
        ..0 => return true,
        0..128 => {
            if top >> shift != 0 {
                return true;
            }
            let from_top = if shift == 0 { 0 } else { top << (128 - shift) };
            ((low >> shift) | from_top, low & ((1 << shift) - 1) != 0)
        }
        128..256 => (
            top >> (shift - 128),
            low != 0 || top & ((1 << (shift - 128)) - 1) != 0,
        ),
        _ => return false,
    };
    high > n || (high == n && rest)
}

/// The number nearest to the cube root of `x`, which is above zero, found from a first guess that is near it.
pub(crate) fn nearest_cube_root(x: f64, guess: f64) -> f64 {
    let mut y = guess;
    while middle_cubed_above(y.next_down(), x) {
        y = y.next_down();
    }
    while !middle_cubed_above(y, x) {
        y = y.next_up();
    }
    y
}

/// The cube root of `x`, rounded to the nearest number.
pub(crate) fn cube_root(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    nearest_cube_root(x.abs(), x.abs().cbrt()).copysign(x)
}
