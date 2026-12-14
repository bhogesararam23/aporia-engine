# Experiment: is hand-written assembly faster than compiler output?

**Answer, measured: no.** Not an experiment-in-progress and not part of the product: it exists to settle
the question the repository's own rule asks before any hand-written kernel is admitted
(`documentation/limitations.md`: "admissible only with a measured advantage over compiler output").
Nothing in the workspace depends on it, CI does not build it, and it is its own Cargo workspace on purpose.

## What it measures

The kernel is the shape of the inner step of a batched evaluator over a column of points:

```
y[i] = sqrt(a[i] * b[i] + c[i]) / d[i]        multiply, add, square root, divide
```

All four operations are correctly rounded in IEEE 754 binary64, so a correct kernel has no freedom to
differ in a single bit. Four implementations of the same computation:

| name | what it is |
|---|---|
| `safe` | a plain Rust loop, built for baseline x86-64 (SSE2), the way the product is built |
| `avx2_auto` | **the same safe loop**, with AVX2 enabled on the function; the compiler picks the instructions |
| `intrinsics` | explicit AVX2 (`std::arch`), four lanes per step, hand-written in Rust |
| `asm` | the NASM routine in `asm/kernel.asm`, hand-written AVX2 (`vmulpd`, `vaddpd`, `vsqrtpd`, `vdivpd`), called over the C ABI |

First every variant is checked **bit for bit** against `safe` on awkward inputs (zeros, negatives that
make the square root NaN, infinities, subnormals) at ten lengths including every tail size. A kernel that
fails that is not a candidate. Then each is timed at three sizes (fits L1; L2/L3; streams from memory),
as the best of seven runs.

## Result

Intel Xeon @ 2.30 GHz, NASM 2.16.01, rustc 1.97.0, `cargo run --release`. ns per element, one run:

| | n = 1024 | n = 65536 | n = 4194304 |
|---|---|---|---|
| `safe` (SSE2) | 1.341 | 1.635 | 2.102 |
| `avx2_auto` | 1.328 | 1.334 | 1.930 |
| `intrinsics` | 1.316 | 1.343 | 1.738 |
| `asm` | 1.318 | 1.372 | 1.945 |

Hand-written assembly over the compiler's own AVX2 output, three runs: **1.01× 0.97× 0.99×**,
**0.99× 1.02× 0.83×**, **1.00× 0.88× 0.78×**. At sizes that fit the cache it is the compiler's speed to
within noise; at the memory-bound size it is as likely to be slower as faster (that column is dominated by
the memory system and varies between runs).

## What it means

- **Hand-written assembly has no measured advantage over compiler output** on this kernel, so it is not
  admitted. A routine that is only as fast as what the compiler writes, in an architecture-specific file
  that every other target needs a second copy of, is a cost with no return.
- **Even widening the vectors barely helps.** AVX2 over baseline SSE2 is 1.0× to 1.2×, because the
  kernel is bound by the divide and square-root unit (about 1.3 ns per element is the divider's
  throughput), not by how the instructions are chosen. This is the useful finding: for the arithmetic an
  evaluator does, the lever is not a better instruction encoding.
- **Where the time actually goes** is in `documentation/performance.md`: dispatch and allocation in the
  interpreter, and a grid walk that was single-threaded. Both are addressed in Rust, without `unsafe`.

## Run it

```sh
cd software/microbenchmarks/asm-kernel
cargo run --release
```

x86-64 Linux with NASM and an AVX2 CPU runs all four; anywhere else the assembly variant is skipped and
the run says so. The `unsafe` here (the intrinsics and the FFI call) is the reason it is not in the
workspace, whose lint forbids it outside `aporia-hardening`.
