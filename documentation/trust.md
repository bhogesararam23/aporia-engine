# What a verdict rests on

A proof is worth as much as the program that made it. This page lists the parts of APORIA that a verdict rests on, what
checks each part today, and which programs of other people could check it. It also says why some of the code is, or will be,
in other languages than Rust. It is the reading behind milestones 3 to 6 of the [roadmap](roadmap.md), done in December 2026.

- [What a verdict rests on](#what-a-verdict-rests-on)
- [Programs that check programs](#programs-that-check-programs)
- [Why assembly](#why-assembly)
- [Which language for what](#which-language-for-what)
- [Whether anybody can use it](#whether-anybody-can-use-it)
- [What was not read](#what-was-not-read)

## What a verdict rests on

From the text of a model to the word *proven*. "Another program" means one that shares no code with the part.

| part | written in | what checks it today | what is missing |
|---|---|---|---|
| reading a model: names, units, functions, sums, cases | Rust, `aporia-dsl` | the second checker reads the text once more, with a parser and a table of units of its own; `aporia examine` says the statement back | a second reader that was written by somebody else |
| the four operations, rounded outward | Rust, [`aporia-kernel/src/up.rs`](../software/crates/aporia-kernel/src/up.rs) | [the same text in C](../software/verification/README.md): CBMC for every sum of binary32, every pair of a format of 16 bits for all four, and a comparison of the two texts | the product, the quotient and the root in binary64; the compiled Rust ([#283](https://github.com/bhogesararam23/aporia-engine/issues/283)) |
| sums of products of intervals | assembly for x86-64 and AArch64 | the reference in Rust, bit for bit, for every pair of special values and random sums; one switch turns it off | a proof about the machine code: no program that was read does it for floating point |
| the proof as a tree of regions | Rust, `aporia-proof` | a certificate, read by [another program](../software/checker/README.md) in Python with exact fractions. Of 240 mistakes planted in *that* program, 150 are noticed | [#284](https://github.com/bhogesararam23/aporia-engine/issues/284) |
| the same laws for the real numbers | Lean, [`software/lean`](../software/lean/README.md) | Lean's kernel, with three standard axioms | [#285](https://github.com/bhogesararam23/aporia-engine/issues/285) |
| the statement in Lean is the model's | Rust, `aporia-verdict/src/lean` | reading; damaged statements in tests | a proof about the translation, not planned |
| `exp`, `sin` and the like on this machine | the C library | **nothing: assumed right to 8 units in the last place**, and the report says so | [#286](https://github.com/bhogesararam23/aporia-engine/issues/286) |
| the compiled program does what the model does | the reader's compiler | the [adapter](adapter-protocol.md) runs it; that is sampling | [#289](https://github.com/bhogesararam23/aporia-engine/issues/289), [#290](https://github.com/bhogesararam23/aporia-engine/issues/290) |

## Programs that check programs

| program | reads | what it gives | what stands in the way here |
|---|---|---|---|
| [CBMC](https://www.cprover.org/cbmc/) | C | an answer for every input up to a bound, bit by bit, with the rounding mode as a variable | needs the arithmetic written in C as well. Tried: [below](#why-assembly) |
| [Kani](https://arxiv.org/abs/2607.01504) | Rust, compiled | the same on the Rust itself; over 16,000 harnesses run for each change of the standard library | ["does not support assembly code"](https://model-checking.github.io/kani/rust-feature-support.html), and square roots and sines are over-approximated |
| [Verus](https://verus-lang.github.io/verus/guide/features.html) | Rust with specifications in it | proofs without a bound | floating point "partially supported"; hardware intrinsics are not. The code would be written again |
| [Creusot](https://github.com/creusot-rs/creusot) | safe Rust with contracts | proofs through Why3 | the same; nothing about floating point in its readme |
| Aeneas and Hax | safe Rust | the program as a definition in Lean | done for [cryptography](https://arxiv.org/abs/2605.30106), where the authors met limits of the extraction and versions of Lean that drifted apart |
| [ESBMC](https://arxiv.org/abs/2605.26169) | C, C++, Python, Rust, Solidity, Kotlin, CUDA | bounded checking with a floating-point theory | a second opinion beside CBMC |
| [CrossHair](https://crosshair.readthedocs.io/en/latest/limitations.html) | Python | looks for an input that breaks a contract | "the absence of a counterexample does not guarantee that the property holds" |
| [Frama-C](https://www.frama-c.com/fc-plugins/wp.html) | C with contracts | proofs through external provers | worth it when there is C that others are to call (#289) |
| [Lean's own collection](https://lean-lang.org/doc/reference/latest/releases/v4.35.0/) | exported Lean proofs | lean4lean, nanoda and others beside the kernel, with one flag | nothing: next in line |

None of them replaces the tests. A model checker proves the function it is given; whether the function is the right one stays a
question for a person.

**Kernels written by language models** are proven now, for graphics processors: equal to a specification
[over binary32 in Lean](https://arxiv.org/abs/2610.24548), with the library functions left opaque, or
[with real numbers in place of floats](https://arxiv.org/abs/2611.04447), which its authors say "does not allow for reasoning
about quantization error or numerical stability". Neither says for which inputs a kernel leaves the law it is for. That half
is what the instrument does, on ordinary processors ([#292](https://github.com/bhogesararam23/aporia-engine/issues/292)).

**Compilers.** With `-ffast-math` and without, and between compilers, the same source gives other numbers:
[LLM4FP](https://arxiv.org/abs/2509.00256) has a language model write programs that show it, and reports
an inconsistency rate of 29%. It looks for *a* program that differs. The question of a user is the other one: for which inputs does *my*
program change its verdict ([#290](https://github.com/bhogesararam23/aporia-engine/issues/290))?

## Why assembly

An interval has to be rounded outward: its upper end up, its lower end down. The processor can do that. It has a register that
says in which direction to round. **Rust may not use it.** [Its documentation](https://doc.rust-lang.org/stable/core/arch/x86_64/fn._mm_setcsr.html)
says that "modifying the masking flags, rounding mode, or denormals-are-zero mode flags leads to immediate Undefined
Behavior", even when the register is put back, because the compiler moves arithmetic across the change. It names the way out:
a block of assembly.

So the engine rounds to the nearest number, works out the sign of the error with Knuth's TwoSum or a fused multiply-add,
and moves the result one step when it is on the wrong side. That is right, and slow. The first measurement, for a dot product of
4,096 intervals on an Intel Xeon at 2.1 GHz, the same enclosure to the last bit from both:

| | per term |
|---|---|
| Rust, as `interval.rs` did it, compiled for x86-64-v3 | 31 to 38 ns |
| the same on plain x86-64, where a fused multiply-add is a call into a library | 59 ns |
| assembly with the rounding mode switched once | 1.8 to 3.0 ns |

This is not a rule that assembly is faster. For ordinary arithmetic it was [measured not to be](../software/microbenchmarks/README.md):
0.8 to 1.02 times the compiler's own code. It is faster here because it may do something else.

**So it is in the prover now**, where a differential equation is enclosed, and [makes that 2.3 times as fast](performance.md#the-prover-and-a-kernel-in-assembly-december-2026).
An assembly kernel can be read by none of the programs in the table above. So there is a version in Rust with the same
contract, the two are compared bit for bit on Intel and ARM, no answer depends on which one ran, and
`APORIA_KERNEL=reference` turns the kernel off.

## What the second reader is for

In December 2026 `aporia prove` was found to have proven [a false statement](https://github.com/bhogesararam23/aporia-engine/issues/296): `ln(y / (x - y)) > y` on a small
box, where it is false at x = 0.9, y = 0.5. A formula for a derivative was wrong for one kind of quotient, and had been since it
was written. Three things are worth knowing about it:

- **The second checker refused the proof.** It has its own way to the derivative. It accepts the proofs of all laws and of the corpus, so none
  of them rested on the mistake. Whoever writes a certificate and has it checked would have seen it.
- **A random test found it,** a new one. The older one tries more than 40,000 points of programs put together at random, and never put
  a quotient of this kind under a function. There is a test for that kind now, with 336 such rules.
- **Both are set against each other since then.** `random_models.py` has the prover claim something about random models, tries every claim at
  points, and lets the checker read the proof. With the mistake put back it raises the alarm. A third of the models have a condition that cannot be
  solved for an input (#300); with a mistake planted there, 34 of the 6,000 models are contradicted, and none without it. It runs on every push.
- So a proof that matters is worth the second command: `aporia prove model.ap --certificate proof.json`, and then
  `python3 software/checker/aporia_check.py proof.json model.ap`.

## Which language for what

More languages are no aim of their own: each one is a compiler to install and a reader who has to know it. One comes in when
it can do something that Rust cannot, or when a second program in *another* language is the point.

| language | what for | today |
|---|---|---|
| Rust | the engine, the prover, the agent, the sandbox | all of it |
| Lean | statements and proofs that nobody has to believe us | 151 laws, 148 proven |
| Python | the second checker, on purpose without a line in common | one file |
| assembly | sums of products of intervals, with the processor's own rounding | [two kernels](../software/crates/aporia-kernel/src), x86-64 and AArch64 |
| C | what CBMC reads, and what every other language can call | [the four rounded operations](../software/verification/README.md) |
| C++ | trying every number of a small format; programs under test, with the compiler as part of the arithmetic | [every pair](../software/verification/every_pair.cpp), [one solver](../software/examples/README.md) |
| JavaScript | programs under test, the page in a browser, the extension for VS Code | small, without any package |

## Whether anybody can use it

**Tried on ourselves.** 40 models of a few lines were written the way somebody would who knows mathematics or physics and has
read no documentation: `let y = if x > 0 { x } else { -x }`, `9.81 m/s^2`, `0 <= y <= 1`, `log(x)`, `θ`. Six worked. The others
met a syntax error, mostly one that did not say what to write. The forty are a test now: 17 work, and each of the others is
refused with one message, at its line, that says what to write. One thing was worse than an error: `km + m` compiled, with a
warning, and `prove` then said PROVEN for a wrong number ([#266](https://github.com/bhogesararam23/aporia-engine/issues/266)). It is refused now.

**What users of other tools say.** No study of this tool exists. Four of similar ones were read:

- [14 experienced users of Dafny](https://doi.org/10.1145/3763181), interviewed. The hard part begins when a proof is refused:
  is the statement false, or was the proof not found? *"Who's wrong, you or Dafny?"* Here the two are different answers,
  *broken* with an example and *undecided*, and the second says why and what to do
  ([how](instrument.md#when-a-rule-is-not-proven)).
- [30 practitioners of deductive verification](https://arxiv.org/abs/2510.20514), from industry and universities. The barriers
  are cost against benefit, the effort of writing specifications, the expertise, automation nobody can look into, and proofs
  that break when the code changes. They advise a low entrance with a high ceiling, and languages made for a field, because
  writing down what is meant is where many stop. That is the case for `.ap`.
- [1,420 questions on Stack Overflow and 31 answers to a survey](https://arxiv.org/abs/2506.23696), about languages with
  verification in them. Counterexamples a person can read come first.
- [16 users of verifiers for cryptographic protocols](https://arxiv.org/abs/2609.16323). They miss messages that point to the
  place and say what to do.

That a failed proof has one of a few reasons, and that trying points tells them apart, is known for longer: StaDy, a tool for C,
sorts failures into "non-compliance, subcontract weakness and prover incapacity"
([Petiot and others, 2015](https://arxiv.org/abs/1508.01691)). Here too, trying points turned out to matter most: `sin(x*y)*cos(y*z) - sin(z*x) <= 1.9999`
was *undecided* until a point was tried, and it is false.

From this comes the order of the plan: first that what one means can be written, then the first ten minutes, then the parts
nobody sees.

**What other languages do.** [Numbat](https://numbat.dev/docs/basics/conversions/), a language for calculating with units,
writes a conversion as `120 km/h -> mph` or with `to`. [Stan](https://mc-stan.org/docs/reference-manual/), a language for
statistical models, has a reference manual from the encoding of characters to deprecated features. Both are the example for
[#267](https://github.com/bhogesararam23/aporia-engine/issues/267) and [#273](https://github.com/bhogesararam23/aporia-engine/issues/273).

## What was not read

The sites of Gappa and of CORE-MATH did not answer when this was written, so nothing is claimed about them here. The paper on
IGen, a compiler for interval arithmetic with the rounding of the processor, could not be opened either; it is the nearest
relative of the kernels above and has to be read before their speed is compared with anybody's. "Not found" on this page means
not found by about twenty searches, and no more.
