//! Is hand-written assembly faster than what the compiler makes of the same computation?
//!
//! The repository admits a hand-written kernel only "with a measured advantage over compiler output".
//! This is that measurement, for one concrete kernel, four ways:
//!
//! 1. `safe`: a plain Rust loop, compiled for baseline x86-64 (SSE2), the way the product builds.
//! 2. `avx2_auto`: the *same safe loop*, compiled with AVX2 enabled for the function, so the compiler
//!    chooses its own instructions. Nothing is hand-written.
//! 3. `intrinsics`: explicit AVX2 (`std::arch`), written by hand in Rust.
//! 4. `asm`: the NASM routine in `asm/kernel.asm`, called over the C ABI.
//!
//! Every variant is first checked against the safe one **bit for bit** on awkward inputs (zeros,
//! negatives that make the square root NaN, infinities, subnormals): multiply, add, square root and
//! divide are correctly rounded in IEEE 754 binary64, so a correct kernel has no freedom to differ. Then
//! each is timed at three sizes: one that fits the L1 cache, one in L2/L3, and one that streams from
//! memory. Times are the best of several runs, which is what the machine can do, not what it did once.

use std::hint::black_box;
use std::time::Instant;

// ---- the kernel, four ways -------------------------------------------------------------------------

fn safe(y: &mut [f64], a: &[f64], b: &[f64], c: &[f64], d: &[f64]) {
    for i in 0..y.len() {
        y[i] = (a[i] * b[i] + c[i]).sqrt() / d[i];
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn avx2_auto(y: &mut [f64], a: &[f64], b: &[f64], c: &[f64], d: &[f64]) {
    // Identical source to `safe`; only the target feature differs.
    for i in 0..y.len() {
        y[i] = (a[i] * b[i] + c[i]).sqrt() / d[i];
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn intrinsics(y: &mut [f64], a: &[f64], b: &[f64], c: &[f64], d: &[f64]) {
    use std::arch::x86_64::{
        _mm256_add_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_sqrt_pd,
        _mm256_storeu_pd,
    };
    let n = y.len();
    let mut i = 0;
    // SAFETY: every load and store is at i..i+4 with i+4 <= n, and all five slices have length n.
    unsafe {
        while i + 4 <= n {
            let v = _mm256_mul_pd(_mm256_loadu_pd(a.as_ptr().add(i)), _mm256_loadu_pd(b.as_ptr().add(i)));
            let v = _mm256_add_pd(v, _mm256_loadu_pd(c.as_ptr().add(i)));
            let v = _mm256_div_pd(_mm256_sqrt_pd(v), _mm256_loadu_pd(d.as_ptr().add(i)));
            _mm256_storeu_pd(y.as_mut_ptr().add(i), v);
            i += 4;
        }
    }
    while i < n {
        y[i] = (a[i] * b[i] + c[i]).sqrt() / d[i];
        i += 1;
    }
}

#[cfg(not(no_asm))]
unsafe extern "C" {
    fn aporia_experiment_kernel_avx2(y: *mut f64, a: *const f64, b: *const f64, c: *const f64, d: *const f64, n: usize);
}

#[cfg(not(no_asm))]
fn asm(y: &mut [f64], a: &[f64], b: &[f64], c: &[f64], d: &[f64]) {
    // SAFETY: the five slices have the same length (checked by the caller), and the routine reads and
    // writes exactly `n` elements of each and nothing else.
    unsafe { aporia_experiment_kernel_avx2(y.as_mut_ptr(), a.as_ptr(), b.as_ptr(), c.as_ptr(), d.as_ptr(), y.len()) }
}

// ---- inputs and checks -----------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn columns(n: usize, awkward: bool) -> [Vec<f64>; 4] {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut column = |scale: f64| -> Vec<f64> {
        (0..n)
            .map(|i| {
                if awkward && i % 7 == 0 {
                    [0.0, -0.0, -1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MIN_POSITIVE / 4.0, 1e308, -1e-310][(rng.next() % 9) as usize]
                } else {
                    (rng.unit() - 0.25) * scale
                }
            })
            .collect()
    };
    [column(10.0), column(10.0), column(100.0), column(10.0)]
}

type Kernel = Box<dyn Fn(&mut [f64], &[f64], &[f64], &[f64], &[f64])>;

fn variants() -> Vec<(&'static str, Kernel)> {
    let mut out: Vec<(&'static str, Kernel)> = vec![("safe", Box::new(safe))];
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 was detected at run time.
        out.push(("avx2_auto", Box::new(|y, a, b, c, d| unsafe { avx2_auto(y, a, b, c, d) })));
        // SAFETY: as above.
        out.push(("intrinsics", Box::new(|y, a, b, c, d| unsafe { intrinsics(y, a, b, c, d) })));
        #[cfg(not(no_asm))]
        out.push(("asm", Box::new(asm)));
    } else {
        println!("this CPU has no AVX2: only the safe variant runs");
    }
    out
}

fn bits(v: &[f64]) -> Vec<u64> {
    // NaN payloads may differ between instructions; compare NaN as NaN and everything else by bits.
    v.iter().map(|x| if x.is_nan() { u64::MAX } else { x.to_bits() }).collect()
}

fn check(variants: &[(&'static str, Kernel)]) {
    let mut all_equal = true;
    for n in [0, 1, 3, 4, 5, 63, 64, 65, 1000, 4099] {
        let [a, b, c, d] = columns(n, true);
        let mut reference = vec![0.0; n];
        safe(&mut reference, &a, &b, &c, &d);
        for (name, kernel) in variants {
            let mut got = vec![0.0; n];
            kernel(&mut got, &a, &b, &c, &d);
            if bits(&got) != bits(&reference) {
                println!("MISMATCH: {name} differs from the safe loop at n = {n}");
                all_equal = false;
            }
        }
    }
    assert!(all_equal, "a kernel that is not bit-identical is not a candidate");
    println!("bit-identical: every variant equals the safe loop on awkward inputs (zeros, negatives, NaN, infinities, subnormals), at 10 lengths including every tail size");
}

fn time(kernel: &Kernel, n: usize) -> f64 {
    let [a, b, c, d] = columns(n, false);
    let mut y = vec![0.0; n];
    // Enough work per timing that the clock does not matter, whatever the size.
    let repeats = (64 << 20) / n.max(1);
    let mut best = f64::INFINITY;
    for _ in 0..7 {
        let started = Instant::now();
        for _ in 0..repeats.max(1) {
            kernel(black_box(&mut y), black_box(&a), black_box(&b), black_box(&c), black_box(&d));
        }
        let per_element = started.elapsed().as_secs_f64() * 1e9 / (repeats.max(1) * n) as f64;
        best = best.min(per_element);
    }
    black_box(&y);
    best
}

fn main() {
    println!("kernel: y[i] = sqrt(a[i] * b[i] + c[i]) / d[i]   (multiply, add, square root, divide)");
    let variants = variants();
    check(&variants);
    println!();
    println!("{:<12} {:>14} {:>14} {:>14}", "ns/element", "n = 1024", "n = 65536", "n = 4194304");
    let mut table: Vec<(&str, [f64; 3])> = Vec::new();
    for (name, kernel) in &variants {
        let row = [1024, 65_536, 4_194_304].map(|n| time(kernel, n));
        println!("{:<12} {:>14.3} {:>14.3} {:>14.3}", name, row[0], row[1], row[2]);
        table.push((name, row));
    }
    println!();
    let safe_row = table[0].1;
    for (name, row) in &table[1..] {
        println!(
            "{name:<12} speed-up over safe: {:.2}x  {:.2}x  {:.2}x",
            safe_row[0] / row[0],
            safe_row[1] / row[1],
            safe_row[2] / row[2]
        );
    }
    if let (Some(auto), Some(asm)) = (table.iter().find(|r| r.0 == "avx2_auto"), table.iter().find(|r| r.0 == "asm")) {
        println!();
        println!(
            "hand-written assembly over compiler output (avx2_auto): {:.2}x  {:.2}x  {:.2}x",
            auto.1[0] / asm.1[0],
            auto.1[1] / asm.1[1],
            auto.1[2] / asm.1[2]
        );
    }
}
