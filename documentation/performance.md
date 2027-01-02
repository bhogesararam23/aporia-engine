# Performance: where the time goes, what was changed, what was not

This page is the evidence behind one decision: **where speed work is worth doing in this project, and in
what language.** Everything here was measured on one machine (4 cores, Intel Xeon @ 2.30 GHz, Linux,
rustc 1.97) with the harness in the repository, so any number can be reproduced and any claim here can be
checked against a run.

## Method

- `cargo run --release -p aporia-bench --example perf` prints evaluations per second for the
  interpreter alone and for the corpus gate's per-point pipeline, and the time of `bench verify`, from
  deterministic workloads (`APORIA_PERF_QUICK=1` is a smoke test of the harness, not a measurement).
- `valgrind --tool=callgrind` on `aporia bench run`, read with `callgrind_annotate --inclusive=yes`, says
  where instructions go.
- **Every change to how a model is evaluated is held to a pinned digest**
  (`aporia-bench/tests/evaluator_digest.rs`): every output bit, flag, step count, trace and rule value over
  the corpus lattice and a fixed pseudo-random walk, in both precisions, folded into one SHA-256. It is
  pinned for the exactly-rounded models on every platform and for all models on x86-64 Linux (another
  platform's `exp` may differ in the last bit, which is not a change to this evaluator). A speed-up that
  changes one bit of one answer is not a speed-up of this instrument.

## Where the time goes

| what | share | what it tells us |
|---|---|---|
| `bench verify` (the heavy CI gate, nine grids) | 76% of a `bench run` profile | the grid walk is the hot loop |
| `interp::run` inside it | 44% of the whole run | the interpreter matters, but is not everything |
| `malloc` / `free` / `memcpy` | about 43% of instructions in the first profile | allocation churn, not arithmetic |
| the arithmetic itself | small | a scalar interpreter step is about 23 ns on a loop-heavy model, almost all of it dispatch |
| a campaign, per evaluation | about 44 µs | the interpreter is under 1% of a campaign |

The interpreter runs at 15 million evaluations per second on a one-axis corpus model and at 0.22 million on
the loop-heavy two-axis one (165 steps per evaluation). The slow cases are the ones with loops.

## What was changed, and the measured effect

Best of three runs, same machine, before and after:

| metric | before | after | |
|---|---|---|---|
| interpreter, loop-heavy model (evals/s) | 214 k | 260 k | ×1.21 |
| interpreter, one-axis model (evals/s) | 15.3 M | 16.8 M | ×1.10 |
| corpus pipeline, loop-heavy model (evals/s) | 218 k | 257 k | ×1.18 |
| `bench verify --grid 51` | 0.253 s | 0.102 s | ×2.5 |
| `bench verify --grid 101` | 1.94 s | 0.89 s | ×2.2 |
| `bench verify --grid 130` | 3.94 s (1 thread) | 1.95 s (4 threads) | ×2.0 |

1. **The interpreter no longer clones a block's instruction list, or collects a vector of traces or slot
   initialisers, every time a block runs.** For a loop body that was every iteration. Builtin calls gather
   their (at most three) arguments on the stack. Safe Rust, digest unchanged.
2. **The verification lattice is walked on every core, results in index order** (`aporia-bench/src/par.rs`).
   Each point is judged on its own, so a chunk of indices goes to each worker as it frees up and the results
   are put back in order: the vector is the one a serial loop builds, bit for bit (tested against the
   serial walk for several sizes and worker counts, for exactly-once visiting, and for a worker panic
   reaching the caller; `bench verify --grid 130` prints identical output on one and four threads).
   `APORIA_THREADS` overrides the count, and 1 spawns nothing. Standard library only.

At grid 130 the speed-up is 2.0× on four cores, not 4×: about two thirds of the command is the parallel walk
and the rest (the tally and the adjacency check over the finished states) is still serial. That is the next
lever, and it is a small one (the whole gate takes seconds).

## The prover, and a kernel in assembly (December 2026)

| `aporia prove` on | before | after | |
|---|---|---|---|
| the cycles of Lotka and Volterra (a differential equation) | 11.4 s | 5.0 s | ×2.3 |
| explicit Euler with two free inputs, 41 rounds | 41.3 s | 29.4 s | ×1.4 |
| explicit Euler with one | 30.6 s | 20.6 s | ×1.5 |
| a symplectic spring | 17.5 s | 13.0 s | ×1.3 |
| van der Waals | 2.3 s | 1.8 s | ×1.3 |

One run each, before and after next to each other, and every answer the same.

1. **A product of two intervals looks at two products and not at eight.** The signs of the ends say which two, and rounding never
   changes an order. This is most of the gain where there is no differential equation.
2. **Sums of products of intervals are calculated in assembly** (`aporia-kernel`), with the processor rounding outwards
   itself: 2.8 ns for one interval and 54 ns in Rust, the same bits. Rust may not change the rounding mode
   ([why](trust.md#why-assembly)). It is used for the Taylor coefficients of a differential equation, and brings Lotka and Volterra
   from 12.2 s to 5.3 s on its own.

What was left then was asking for memory, about a quarter of the instructions.

## Memory the prover did not need to ask for (January 2027)

Two changes (#291). The values of a proof are numbered by what they were made from, and that table used the standard library's
hash, which guards against keys that somebody else chooses; these keys are the prover's own. And a gradient was a list of its
own, made and copied with every value; up to three slopes are now held in the value.

| `aporia prove` on | before | after |
|---|---|---|
| explicit Euler with two free inputs, 41 rounds | 31.1 s | 26.8 s |
| explicit Euler with one | 22.4 s | 19.2 s |
| a symplectic spring | 13.9 s | 12.4 s |
| all 196 models of the corpus and the catalogue, one after the other | 138 s | 117 s |

One run each on x86-64. All 196 reports and exit statuses are the same, byte for byte.

About a quarter of the instructions is still asking for memory. It goes into the exact fractions and polynomials that the real
reading and the binary64 reading both use, and into polynomials of the error bounds (#291).

## What was measured and **not** built

- **Hand-written assembly.** `software/microbenchmarks/asm-kernel` measures a NASM AVX2 routine for
  `sqrt(a·b + c) / d` (the shape of an evaluator's inner step) against the compiler's own AVX2 output,
  after checking all four implementations are bit-identical on awkward inputs. Over three runs the assembly
  is **0.78× to 1.02×** of the compiler's output: no advantage, so none is admitted there (the repository's rule).
  Where assembly may do something that the compiler may not, it is [another matter](#the-prover-and-a-kernel-in-assembly-december-2026).
  Widening vectors from SSE2 to AVX2 buys only 1.0× to 1.2× because the kernel is bound by the divide and
  square-root unit, not by instruction choice.
- **C++ (or any native language) for the evaluator.** It would speed up the 1% of a campaign that is
  arithmetic. Linking it in would also need `unsafe` and a foreign build in a workspace that forbids
  `unsafe` outside one crate, and would put a second implementation of the arithmetic next to the
  reference one the project's whole differential argument rests on. A native program *as an external
  program under test* is a different thing and is supported and measured (`software/examples/cpp-solver`).
- **A compiled, flat-tape evaluator (or a JIT, or SIMD across points).** The upper bound is Amdahl's:
  even an infinitely fast evaluator would speed `bench verify` by at most 1 / (1 − 0.44) = **1.8×** and a
  campaign by about **1.05×**. The realistic gain is a fraction of that, for a second evaluator whose
  semantics (lazy operand evaluation, per-run step counting, abort at the step budget) would have to be
  reproduced exactly and kept in step forever. The digest test would catch a divergence, but the cost is
  permanent and the gain is a few seconds of a gate. Recorded as an option with its bound, not built.
- **CUDA, Julia reference implementations:** still not built; no device, and no demonstrated need.

## Where speed work *would* pay

In order: the serial remainder of `bench verify` (≤ 1.5× more on this machine); allocation in the
per-point pipeline (`Observation`, the evidence vectors) for `bench run`, which is dominated by it; a
cheaper per-step dispatch in the interpreter if a loop-heavy corpus ever makes grids the bottleneck. None is
urgent, and each would be argued with this harness and held to the digest.
