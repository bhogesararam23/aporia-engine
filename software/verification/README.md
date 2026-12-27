# The arithmetic under every verdict

Whether a rule is *proven* comes down to four operations: a sum, a product, a quotient and a square root, each rounded to
the next number that is not below the exact result. They are thirty lines of
[Rust](../crates/aporia-kernel/src/up.rs). If one of them were wrong for one pair of numbers, a proof could be wrong, and
hardly a test would notice. So the same thirty lines are here in C ([`rounding.h`](rounding.h)), where other programs can
look at them.

| | what is shown | by what | how long |
|---|---|---|---|
| [`every_pair.cpp`](every_pair.cpp) | all four operations are right for **every** pair of numbers of a format with 8 digits: 4 261 478 400 pairs, and every root | by trying them all | 40 s on 4 cores |
| [`sum.c`](sum.c), goal 1 | a sum is never below the exact one, for **every** pair of binary32 numbers | [CBMC](https://www.cprover.org/cbmc/), which turns the question into one for the SAT solver CaDiCaL | about 5 min |
| goal 2, with `check.sh all` | and it is the nearest such number, where no step overflows on the way | the same | more than half an hour |
| goal 3 | "the next number" is right for every binary64 number | the same | 1 s |
| [`answers.c`](answers.c) | the Rust and the C give the same bits, at every edge and for 700 000 random questions | [a test](../crates/aporia-kernel/tests/against_c.rs), on every push | 1 s |

[`check.sh`](check.sh) does all but the last, and first breaks the text in three places, to see that this is noticed. CI runs
it on every push.

**What this does not show.** For the product, the quotient and the root in binary64 there is no machine proof. The method does
not depend on the number of digits, but the constants do (`SMALL`, `BY` and the others), and those are tried at their
edges and not proven. CBMC did not finish a product of two binary32 numbers in 40 minutes. A proof for every format, in
Lean, is the next step ([#283](https://github.com/bhogesararam23/aporia-engine/issues/283) has the one for the compiled Rust).

**Something was learned.** The first version was tried on binary16, the usual format of 16 bits, and failed for 0.08% of the
quotients. The range of binary16 is so narrow that the error of a result can fall below its smallest number. binary64 has
room for that error, but only when a small number is made larger first, and the constants say how small. The format tried now is
bfloat16: 8 digits, and the range of binary32.
