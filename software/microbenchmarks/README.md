# Microbenchmarks

Stand-alone experiments that answer one question each, with a measurement. They are **not part of the
product**: each is its own Cargo workspace, nothing depends on them, and CI does not build them. A result
that changes a decision is recorded in `documentation/decisions.md` and `documentation/performance.md`;
the experiment stays so the number can be reproduced.

| directory | question | answer |
|---|---|---|
| `asm-kernel` | is hand-written x86-64 assembly faster than compiler output, for the kernel an evaluator would run? | no: 0.8× to 1.02× of the compiler's own AVX2 code |

(`software/experiments/` is a different thing: it is where the benchmark harness writes generated runs, and
it is git-ignored.)
