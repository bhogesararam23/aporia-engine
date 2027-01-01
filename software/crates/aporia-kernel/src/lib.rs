//! Sums of products of intervals, rounded outward.
//!
//! A processor can round toward infinity, and Rust may not use that: changing the rounding mode outside a
//! block of assembly is undefined behaviour, because the compiler moves arithmetic across the change
//! ([`_mm_setcsr`](https://doc.rust-lang.org/stable/core/arch/x86_64/fn._mm_setcsr.html)). So the engine
//! rounds to the nearest number, works out on which side of the exact one it lies, and corrects it. That is
//! right, and slow. This crate has the one operation where it matters, in assembly for x86-64 and 64-bit ARM.
//!
//! **One contract.** [`products`] adds `s[j] * y` to `acc[j]`, for each term one after the other. The lower
//! end of a product is the smallest of its four products, rounded down, and the sum is rounded down again;
//! the upper end the same way up. That determines every bit. [`reference()`] does it in Rust, and gives the
//! same numbers on every platform.
//!
//! **What a verdict rests on.** No model checker reads assembly, so the assembly is only trusted as far as
//! it agrees with the reference, which is tried on every pair of special values and on random ones
//! (`tests/agree.rs`). `APORIA_KERNEL=reference` turns it off, and no answer may change.

mod up;

use std::sync::OnceLock;

#[cfg(kani)]
mod proofs;
pub use up::{product_up, quotient_up, root_down, root_up, sum_up};

/// The two ends of an interval: the lower one, and the upper one.
pub type Ends = [f64; 2];

/// `s[j] * by` for every `j`.
#[derive(Clone, Copy, Debug)]
pub struct Term<'a> {
    pub s: &'a [Ends],
    pub by: Ends,
}

/// What the assembly reads.
#[repr(C)]
#[derive(Clone, Copy)]
struct Raw {
    s: *const Ends,
    by: Ends,
}

/// How many terms are handed over at once.
const AT_ONCE: usize = 32;

/// `acc[j] += sum of terms[i].s[j] * terms[i].by`, rounded outward after every operation.
///
/// Where an end is infinite or no number the reference is used: zero times an unbounded end is zero for an
/// interval, and no number for a processor.
///
/// # Panics
/// When a term does not have as many intervals as `acc`.
pub fn products(acc: &mut [Ends], terms: &[Term<'_>]) {
    assert!(terms.iter().all(|t| t.s.len() == acc.len()));
    if !in_assembly() || !finite(acc) || !terms.iter().all(|t| finite(t.s) && finite(&[t.by])) {
        reference(acc, terms);
        return;
    }
    let nothing = Raw {
        s: std::ptr::null(),
        by: [0.0; 2],
    };
    for (chunk, some) in terms.chunks(AT_ONCE).enumerate() {
        let mut raw = [nothing; AT_ONCE];
        for (to, from) in raw.iter_mut().zip(some) {
            *to = Raw {
                s: from.s.as_ptr(),
                by: from.by,
            };
        }
        // SAFETY: `raw` has `some.len()` terms, each with a pointer to `acc.len()` intervals (asserted
        // above), and `acc` is as long. Rust's rules keep `acc` apart from all of them.
        unsafe { assembly(acc, &raw[..some.len()]) };
        if !finite(acc) {
            // An end overflowed. That is a bound too, and the rest follows the rules for unbounded ends.
            reference(acc, terms.get((chunk + 1) * AT_ONCE..).unwrap_or(&[]));
            return;
        }
    }
    normal(acc);
}

/// Is the assembly used? It is there for x86-64 and 64-bit ARM, and `APORIA_KERNEL=reference` turns it off.
pub fn in_assembly() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    // Miri runs Rust and not assembly, so under it there is the reference alone.
    let there = cfg!(all(
        any(target_arch = "x86_64", target_arch = "aarch64"),
        not(miri)
    ));
    there && *ON.get_or_init(|| std::env::var_os("APORIA_KERNEL").is_none_or(|v| v != "reference"))
}

fn finite(ends: &[Ends]) -> bool {
    ends.iter().flatten().all(|v| v.is_finite())
}

/// There is one zero for an interval, and two for a processor.
fn normal(ends: &mut [Ends]) {
    for v in ends.iter_mut().flatten() {
        *v += 0.0;
    }
}

/// # Safety
/// Every term's `s` has to point to `acc.len()` intervals.
#[cfg(target_arch = "x86_64")]
unsafe fn assembly(acc: &mut [Ends], terms: &[Raw]) {
    // SAFETY: by the caller. The block changes only the registers it names, `acc`, and 16 bytes below the
    // stack pointer, which `asm!` leaves room for unless `nostack` is said. It restores MXCSR.
    unsafe {
        std::arch::asm!(
            include_str!("x86_64.s"),
            inout("rdi") acc.as_mut_ptr() => _,
            inout("rsi") terms.as_ptr() => _,
            inout("rdx") terms.len() => _,
            inout("rcx") acc.len() => _,
            out("rax") _, out("r8") _, out("r9") _,
            out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm4") _,
            out("xmm5") _, out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _,
            options(raw),
        );
    }
}

/// # Safety
/// Every term's `s` has to point to `acc.len()` intervals.
#[cfg(target_arch = "aarch64")]
unsafe fn assembly(acc: &mut [Ends], terms: &[Raw]) {
    // SAFETY: by the caller. The block changes only the registers it names and `acc`, and restores FPCR.
    unsafe {
        std::arch::asm!(
            include_str!("aarch64.s"),
            inout("x0") acc.as_mut_ptr() => _,
            inout("x1") terms.as_ptr() => _,
            inout("x2") terms.len() => _,
            inout("x3") acc.len() => _,
            out("x8") _, out("x9") _, out("x10") _, out("x11") _, out("x12") _, out("x13") _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
            out("v16") _,
            options(raw, nostack),
        );
    }
}

/// # Safety
/// It is never called: there is no assembly for this processor.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
unsafe fn assembly(_: &mut [Ends], _: &[Raw]) {
    unreachable!("`in_assembly` is false here");
}

/// The same in Rust: rounded to the nearest number, and moved by one where that is the wrong side.
///
/// The error of a sum is exact by Knuth's `TwoSum`, and that of a product by a fused multiply-add.
pub fn reference(acc: &mut [Ends], terms: &[Term<'_>]) {
    for term in terms {
        for (a, s) in acc.iter_mut().zip(term.s) {
            let [lo, hi] = product(*s, term.by);
            *a = [-sum_up(-a[0], -lo), sum_up(a[1], hi)];
        }
    }
    normal(acc);
}

/// The product of two intervals.
fn product(s: Ends, y: Ends) -> Ends {
    let mut out = [f64::INFINITY, f64::NEG_INFINITY];
    for a in s {
        for b in y {
            out[0] = out[0].min(-product_up(-a, b));
            out[1] = out[1].max(product_up(a, b));
        }
    }
    out
}
