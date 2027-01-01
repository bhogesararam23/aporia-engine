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
| [`proofs.rs`](../crates/aporia-kernel/src/proofs.rs) | on the compiled Rust, not on a copy, for **every** binary64 number: none of the four gives "no number" or panics; a sum of two numbers more than 64 places apart is the exact one rounded up | [Kani](https://model-checking.github.io/kani/), by [`scripts/kani.sh`](../scripts/kani.sh) | 1 min |
| the same | a product of two numbers between 2⁻⁴⁰⁰ and 2⁴⁰⁰ is **never below** the exact one, judged by a fused multiply-add | the same | 10 min |
| [`exact/proofs.rs`](../crates/aporia-proof/src/exact/proofs.rs) | the whole numbers of any size that proofs by algebra rest on: sums, differences, products, shifts and comparisons as Rust's 128-bit integers do them, for one and two digits | the same | 5 min |

[`check.sh`](check.sh) does all but the last, and first breaks the text in three places, to see that this is noticed. CI runs
it on every push.

### What this does not show

For **the quotient and the root** in binary64, and for **a sum of two numbers that are close**, there is no proof that the result is not
below the exact one. A SAT solver did not finish them: a quotient judged by a fused multiply-add ran for 40 minutes; a sum whose
exponents differ by a *fixed* amount, judged by exact 128-bit integers, did not finish in nine, because it asks the solver to see that two
circuits for addition are the same. Kani takes a square root to be any number close to the root, and not even the same one twice, so it
cannot compare the two bounds of a root. Those are tried: at every edge, on 700 000 random questions, and for every pair of a format of 16
bits. The method does not depend on the number of digits, but the constants (`SMALL`, `BY` and the others) do.

A proof for the whole of binary64 would want a theorem and not a larger search: that the error of a sum or a product is found exactly
(Knuth's and Dekker's), which [Flocq](https://flocq.gitlabpages.inria.fr/) has proven in Rocq. It is not done
([#282](https://github.com/bhogesararam23/aporia-engine/issues/282)).

**Something was learned.** The first version was tried on binary16, the usual format of 16 bits, and failed for 0.08% of the
quotients. The range of binary16 is so narrow that the error of a result can fall below its smallest number. binary64 has
room for that error, but only when a small number is made larger first, and the constants say how small. The format tried now is
bfloat16: 8 digits, and the range of binary32.

## The rest of the code

The compiled Rust, the assembly and the C are looked at for undefined behaviour by [`scripts/memory.sh`](../scripts/memory.sh): Miri on the two
places where Rust of ours handles pointers that it made, valgrind on every read and write of the assembly, AddressSanitizer on the crates with
`unsafe` code, and the C text with the sanitizers for addresses and undefined behaviour. Two tests of the sandbox limit the address space,
under which AddressSanitizer cannot start, and run without it. The sandbox needs the sanitizer's own signal handlers and leak check turned
off: its launcher is process 1 and refuses `ptrace`.

**What is not looked at.** Miri cannot run assembly or make system calls, so it sees neither the kernels in assembly (valgrind and the
comparison bit for bit do) nor the sandbox (AddressSanitizer does). Valgrind does not round in the direction the processor is told to,
so it says nothing about the numbers that the assembly gives, only about what it reads and writes. The assembly for AArch64 is compared
bit for bit on an ARM machine and not run under valgrind or a sanitizer.
