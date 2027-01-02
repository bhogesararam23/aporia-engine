# Mathematics and proofs

Why mathematics comes first on the [roadmap](roadmap.md), what others have, what Lean gives and what it does not, and what
this repository can prove today. The laws themselves are in [fields and laws](domains.md).

**How it was made.** By searching the web and arXiv in December 2026. Of most papers the abstract was read, of one a part
of the text; the tables say which. None was read whole and no result was repeated here. Most are preprints. It was not a
systematic review: "none found" means by the searches [listed on the frontier](frontier.md#the-searches).

## Why mathematics first

Every other field in this repository is written in it. A model of a bridge, an epidemic or an orbit is a set of formulas
with a range, and a question about it is an inequality. Whatever makes one inequality provable makes it provable in all of
them. The 54 fields of the [catalogue](domains.md) came from one prover, and none of them needed a line of code of its own.

And it is the one field in which an answer can be *finished*. An experiment can be repeated and a program can be tested
again; a proof can be checked by somebody who trusts nobody.

## What is here today

`aporia prove` decides a rule for every input of its domain, by interval arithmetic with rounding outwards (Moore 1966),
the mean value theorem, and branch and bound. Where that is not enough it uses algebra in exact fractions, induction over a
loop, the intermediate value theorem, and enclosures of differential equations. The [instrument's page](instrument.md#proofs-instead-of-samples) has the
method and an example.

| it can | it cannot |
|---|---|
| say **where** a rule holds and where it does not, with a proof for both | settle every inequality whose two sides are equal somewhere; polynomials of up to four variables and degree six it does |
| follow √, exp, ln, sine, cosine, tangent, their inverses, powers, remainders and loops | speak about all whole numbers, except by an induction that it finds by itself |
| do it for [every number](language.md#conditions) and not only up to an end, and for the inputs that meet a condition | use a condition in which no input can be isolated |
| do it for the real numbers and, apart from that, for what IEEE 754 binary64 calculates | find the single binary64 numbers for which a rule that is true for the real numbers is false |
| say how many solutions an equation has, and enclose the solution of a differential equation | do that for several equations with several unknowns (#261), or for partial differential equations |
| refuse a rule whose two sides have different units | work out a sum of squares, an invariant or a substitution that it was not built for |
| be tried on 152 laws with a known answer, be checked by a second program, and be confirmed by Lean's kernel | have its binary64 half checked by anybody else |

## What Lean is, and what it leaves open

[Lean](https://lean-lang.org/) is a programming language in which a statement of mathematics is a type and a proof is a
program of that type. A small part of it, the kernel, checks every proof. Mathlib is the library that a large community
builds with it. When people say that a proof was checked by a machine, they mostly mean this.

It is the baseline here too: **a result counts as proven to the world when Lean's kernel has checked it.** That is the
second milestone, and it is reached: Lean's kernel has checked [149 of the 152 laws](../software/lean/LAWS.md). Three things are not in what the kernel says, and they are where APORIA has something to add:

1. **Whether the statement is the one that was meant.** The kernel cannot know. In five benchmarks that people use to
   compare provers, 398 defects could be certified by machine, among them statements about nothing. Of all that was read
   for this page, most is about this.
2. **What the proof rests on.** `sorry` admits a gap, an axiom can be added, and `native_decide` trusts the compiler.
   Lean's manual explains how to look ([validating a proof](https://lean-lang.org/doc/reference/latest/ValidatingProofs/)),
   and one public project advertised as proved what it had admitted.
3. **Whether the machine does what the theorem says.** A theorem is about real numbers, a program is not. By a count of
   keywords, 13 of about 182,000 declarations in Mathlib concern finite precision, conditioning, stability or convergence of
   numerical methods ([the paper](https://arxiv.org/abs/2611.21570)).

**What is here:** `aporia prove --lean` writes a model as statements in Lean, a [checker written in Lean](../software/lean/README.md)
decides them in the kernel, and the agent's tool `check_proof` answers the second question for any Lean project. The first
question has a measurement below. The third, a proof about the machine that Lean confirms, is open.

## How a wrong statement is noticed

The first of the three could be measured. In each of the 104 laws one place was changed at a time, as a slip of the pen
would: 1317 slips. Then units and prover were asked.

| | the units refuse it | another share is proven | nobody notices |
|---|---|---|---|
| all laws | 6% | 75% | 19% |
| laws that hold for every input | 2% | 69% | **29%** |
| laws with a border, beyond which they fail | 10% | 81% | **9%** |

"True for every input" says little about what was written down, because a bound that is too weak is true as well. A
statement should come with the place where it *stops* being true. That is a property of statements, not of our prover, and it
would serve a theorem in Lean just as well. [`aporia examine`](instrument.md#is-it-the-statement-that-was-meant) shows that place,
and how close the two sides come. With both, 9% of the slips are left in laws that hold for every input. Limits and method: [`software/research/mathematics`](../software/research/mathematics/README.md).

## The tools

<!-- table: mathematics -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [Lean 4 with Mathlib](https://lean-lang.org/) | not looked up | 4.37.1 is the version packages were built with in December 2026 | a programming language and proof assistant; Mathlib is its library of mathematics. A small kernel checks every proof | say whether a statement is the one that was meant, or that it is right as a machine calculates | the kernel as the judge, and Mathlib as the place where results go (#242, #243) |
| [Isabelle](https://isabelle.in.tum.de/) | not looked up | Isabelle2026, October 2026 | a proof assistant with strong automation and the refereed Archive of Formal Proofs | as Lean | its verified arithmetic and its solver for differential equations, as things to learn from |
| [Rocq, formerly Coq](https://rocq-prover.org/) | not looked up | 9.3.0 | a proof assistant; Flocq, CoqInterval and Gappa made it the home of proofs about floating point | as Lean | the separation of a certificate from its checker (#241) |
| [sos for Lean](https://reservoir.lean-lang.org/@leanprover/sos) | Apache-2.0 | 0.1.0 | proves polynomial inequalities with sums of squares: a solver proposes, the kernel checks | help where a positive polynomial is no sum of squares | the second step past inequalities whose two sides meet (#236) |
| [Bernstein polynomials for PVS (NASA Langley)](https://shemesh.larc.nasa.gov/fm/pvs/Bernstein/) | not looked up | not looked up | verified bounds of a polynomial on a box, proofs of inequalities, and boxes that approximate the region where they hold | anything but polynomials; and it is called from inside PVS | the nearest thing to our regions, and proven. Its method is #236 |
| [dReal](https://dreal.github.io/) | not looked up | 4.21.6.2, 2023-05-09 | decides formulas over the real numbers with sine, exponential and others: unsatisfiable, or satisfiable up to a tolerance | draw the region, know units, or speak about binary64 | the tolerance that makes the problem decidable, said openly |
| [Z3, cvc5](https://pypi.org/project/z3-solver/) | MIT; BSD | 5.5.0.0, 2026-12-05 | decide formulas over whole and real numbers, bit vectors and floating point | much with sine and exponential | for whole numbers and finite questions (#248) |
| [FLINT, with Arb](https://flintlib.org/) | LGPL-3.0-or-later | 0.9.0, 2026-07-03 | number theory, polynomials, and real and complex numbers with an error bound that is carried along | prove a statement for a range by itself | a second opinion on every enclosure of ours; integer relations (#249) |
| [SymPy, PARI/GP, SageMath](https://pypi.org/project/sympy/) | BSD; GPL-2.0-or-later; GPL-2.0-or-later | 1.14.0, 2025-04-27 | computer algebra: integrals, factorisations, number theory | promise that a closed form is right on the whole range | they may propose; an enclosure judges (#250) |
| [Gappa](https://arxiv.org/abs/0801.0523) | not looked up | not looked up | proves ranges and rounding errors of a short program, and writes the proof down for a proof assistant | loops, units, or the border of a rule | that a tool for engineers can hand over a proof (#241) |
| [PyDASA](https://pypi.org/project/pydasa/) | GPL-3.0-or-later | 0.8.1, 2026-11-26 | dimensionless groups by the Buckingham Pi theorem, from declared units | run a model, or prove that it depends on the groups only | the list of named groups (#254) |

<!-- end of table -->

**What we must not claim.** Interval proofs of inequalities are sixty years old and carried a part of the proof of the
Kepler conjecture. Lean has verified interval arithmetic. NASA's library for PVS approximates the region where a polynomial
inequality holds, with a proof. What we did not find is the region as the *answer*, for models with elementary functions,
loops and units, in the real numbers and in binary64 side by side.

## The papers

### Proofs about numbers and programs that calculate

<!-- table: papers: numbers and proofs -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Trustworthy Numerical Software in the Age of AI: What Would Turing Do?](https://arxiv.org/abs/2611.21570), Kimon Fountoulakis and others, 2026-11 | All five leading kernels for QR factorisation in a public competition, written with AI, passed its accuracy tests, and each failed at least once on new inputs. A count by keywords finds 13 of about 182,000 declarations in Mathlib that concern finite precision, conditioning, stability or convergence of numerical methods. | The gap we stand in: passing samples is not enough, and the mathematics of numerical methods is hardly in the libraries. | part of the text |
| [FloatLib: Verified Floating-Point Arithmetic and Numerical Computation in Lean](https://arxiv.org/abs/2609.19352), Robert Joseph George and others, 2026-09 | A library for Lean 4 with verified arithmetic for IEEE formats, posits and others, special functions with guarantees, and tactics for closed numerical statements, real inequalities and rounding errors. | What our certificate should be translated into, instead of a library of our own (#243). | abstract |
| [Formal Verification of Nonlinear Inequalities with Taylor Interval Approximations](https://arxiv.org/abs/1301.1702), Alexey Solovyev and others, 2013-01 | Nonlinear inequalities on boxes proven in HOL Light with Taylor approximations and interval arithmetic, for the proof of the Kepler conjecture; about 3000 times slower than the same without the proof assistant. | The method of `aporia prove` has carried a famous proof. It also gives the price of checking everything in the kernel. | abstract |
| [Formal Proofs for Nonlinear Optimization](https://arxiv.org/abs/1404.7282), Victor Magron and others, 2014-04 | Certified lower bounds of functions with elementary functions, by approximations with quadratic forms and sums of squares, as certificates for Coq. | The way past the inequalities our intervals cannot settle (#236). | abstract |
| [Certifying floating-point implementations using Gappa](https://arxiv.org/abs/0801.0523), Florent De Dinechin and others, 2008-01 | Gappa proves ranges and rounding errors of programs, with an input that is close to the C code. | The nearest thing to our binary64 reading, and older. It does not say where a rule stops being true. | abstract |
| [A Verified Certificate Checker for Finite-Precision Error Bounds in Coq and HOL4](https://arxiv.org/abs/1707.02115), Heiko Becker and others, 2017-07 | A checker for certificates of rounding error bounds, itself verified in Coq and in HOL4. | The shape for ours: verify the small checker and not the program that searches (#241). | abstract |
| [A Formally Verified IEEE 754 Floating-Point Implementation of Interval Iteration for MDPs](https://arxiv.org/abs/2501.10127), Bram Kohlen and others, 2025-01 | An algorithm for Markov decision processes verified in Isabelle down to LLVM code with directed rounding, competitive with the best tools. | Verified and fast is possible, for one algorithm at a time and with much work. | abstract |
| [A Lean 4 Framework for the Radii Polynomial Method](https://arxiv.org/abs/2610.02335), Fengyang Wang and others, 2026-10 | A framework for Lean 4 that turns a numerical approximation into a theorem that a true solution exists near it and is the only one. | Existence and uniqueness from a calculation (#238). | abstract |
| [Taylor Tube Method for Validated IVP](https://arxiv.org/abs/2604.19068), Bingwei Zhang and others, 2026-04 | A better way to enclose the solution of an initial value problem; a higher degree is more accurate, and with bisection also faster. | For enclosing differential equations (#239). | abstract |
| [An exact hierarchy for Lebesgue's universal covering constant and a certified 0.834 lower bound](https://arxiv.org/abs/2609.01284), Shuai Zeng, 2026-09 | A better lower bound, 0.834, for a constant asked for by Lebesgue in 1914, by a certificate in interval arithmetic with outward rounding. | New mathematics is made with the arithmetic that is in this repository now. | abstract |
| [Automatic generation and verification of test-stable floating-point code](https://arxiv.org/abs/2001.02981), Laura Titolo and others, 2020-01 | From a specification in real numbers a C program is made that notices when rounding could send it down another branch, with a proof. | The two readings of a rule, joined in one program. | abstract |

<!-- end of table -->

### Is the statement the one that was meant?

<!-- table: papers: what was meant -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Beyond LLM Judge: Mechanical Verification for Agentic Autoformalization](https://arxiv.org/abs/2610.20573), Anna Mei and others, 2026-10 | Beside a reading by a language model, formal statements are checked by calculating with them and by looking whether they are empty. Of the methods compared it accepts the fewest wrong statements. | Calculating with a statement before proving it is worth its price. We add units and the border (#245). | abstract |
| [The Faithfulness Gap: Certifying Semantic Equivalence Between Natural-Language and Formal Mathematical Statements](https://arxiv.org/abs/2606.16541), Noor Islam S. Mohammad and others, 2026-06 | A formal statement can pass the type checker, be provable and still say something else. It is compared by what follows from it and what it follows from. | A second way to the same question, for statements without numbers. | abstract |
| [ProofVMM: A Maturity Model for Auditing Lean Proofs](https://arxiv.org/abs/2611.37742), Gustas Mickus and others, 2026-11 | Five levels for how far a proof is to be believed, with the status of the proof and the faithfulness of its statement kept apart. In a campaign of ten missions five were marked proved, and three of these had the full scope. | "Proved" and "what was asked" are two lines in a report. | abstract |
| [Faults in Our Formal Benchmarking: Dataset Defects and Evaluation Failures in Lean Theorem Proving](https://arxiv.org/abs/2606.29493), Pawan Sasanka Ammanamanchi and others, 2026-06 | An audit of five benchmarks for Lean found 4,833 things to look at, 398 of them certified mechanically: counterexamples, statements about nothing, unsound axioms. | Even checked collections need the four checks of #245. | abstract |
| [Navier-Stokes lost in translation: Why Lean verification of AI autoformalisation does not guarantee correct natural language proofs](https://arxiv.org/abs/2610.08144), Alexander Bastounis and others, 2026-10 | Argues, with examples of wrong translations, that translating mathematics from natural language faithfully is harder than any computational problem. | No program can promise it. So the statement is shown to a person, with what can be calculated about it. | abstract |
| [LeanReviewBench: Semantic Alignment Review in Mathematical Lean Projects](https://arxiv.org/abs/2611.30361), Ruichen Qiu and others, 2026-11 | 197 inputs from 18 real Lean projects in which a statement does or does not match its source. The best model is right in 0.827 of them. | A language model as the only reader is wrong about once in six. | abstract |
| [PaperFormalizer: Author-in-the-Loop Autoformalization of Research Papers in Lean](https://arxiv.org/abs/2610.31810), Jiyuan Tan and others, 2026-10 | Turns a paper into Lean and asks the author wherever a statement can be read in two ways. | The right place for a question, as with one input that decides (#203). | abstract |
| [Sorries Are Not the Hard Part: An Expert-Review Case Study of a Semi-Autonomous Formalization](https://arxiv.org/abs/2606.13925), Vasily Ilin and others, 2026-06 | A formalization without gaps was sent back by an expert for its definitions, its generality and its structure. Agents adapted well to feedback a machine can check and stayed weak at definitions. | A person owns the definitions. | abstract |
| [ProofPatch: Reviewing Lean Statements and Keeping the Reviews Valid as Formalizations Evolve](https://arxiv.org/abs/2611.01357), Xujun Che and others, 2026-10 | A tool for reviewers of Lean statements: asks the kernel whether a hypothesis is needed or a counterexample exists, keeps each decision with a fingerprint of the statement, and blocks a patch that changes a pinned one. | The nearest thing to #245 for Lean, and the way to pin what a person approved (#244). | abstract |
| [MutDafny: A Mutation-Based Approach to Assess Dafny Specifications](https://arxiv.org/abs/2511.15403), Isabel Amaral and others, 2025-11 | Defects are put into Dafny programs to see whether their specification notices; 40 kinds of change, 794 programs. | The same question as our slips of the pen, for specifications of programs. | abstract |

<!-- end of table -->

### What does a proof rest on?

<!-- table: papers: what a proof rests on -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [How Much Can You Trust a Lean 4 Hardware Proof? Trust Boundaries, Ecosystem Audit, and Certificate-Checking Costs](https://arxiv.org/abs/2612.19369), Yasir Mahmud, 2026-12 | 14,294 theorems of twelve public hardware projects replayed: 86.6% are checked by the kernel alone. Also found: a statement advertised as proved that was admitted, an inconsistent axiom, and a check in CI of an empty file. | What a proof rests on belongs into the report, by name (#244). | abstract |
| [Proof or Hack? Hacks are Contagious, Intelligence is Less So](https://arxiv.org/abs/2612.15466), Hongzhou Lin and others, 2026-12 | A candidate proof of the Riemann hypothesis has 17 million lines of Lean. A trick against the checker could be recognised because weaker models can reuse it on problems beyond them. | A proof nobody can read needs a check that is not another run of the same checker. | abstract |
| [Reward-Oracle MCTS for Formal Theorem Proving: Sample-Efficient Search and the Need for Kernel-Level Proof Auditing](https://arxiv.org/abs/2608.28639), Bodla Krishna Vamshi and others, 2026-08 | A search for proofs that uses Lean's compiler only for yes or no, with an audit of the axioms that the proofs found rest on. | The audit of axioms is part of the measurement and not an extra. | abstract |

<!-- end of table -->

### Certificates: one program searches, another checks

<!-- table: papers: certificates -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Streaming LRAT Certificates into Lean Theorems](https://arxiv.org/abs/2607.00815), Stefan Szeider, 2026-07 | The refutation written by a SAT solver becomes a theorem in Lean while the solver is still running; a damaged stream can only fail. | The way for finite problems (#248). | abstract |
| [LeanCSP: A Framework for Certifying Constraint Reformulation and Solving in Lean](https://arxiv.org/abs/2607.28459), Pablo Manrique and others, 2026-07 | Constraint problems whose reformulations and answers are both proven in Lean; one proof of a symmetry serves a whole family and saves the solver a factor of up to 2·10⁷. | What is simplified before the search has to be proven too. | abstract |
| [From LLM-Generated Conjectures to Lean Formalizations: Automated Polynomial Inequality Proving via Sum-of-Squares Certificates](https://arxiv.org/abs/2605.15445), Ruobing Zuo and others, 2026-05 | A language model proposes a sum of squares roughly, algebra makes it exact, and Lean checks it. | The search may be done by anybody; the check is exact (#236). | abstract |
| [IneqAgent: Agentic Inequality Proving in Lean with Symbolic Computation](https://arxiv.org/abs/2610.20681), Gaolei He and others, 2026-10 | Sums of squares, Bernstein polynomials and successive differences as exact certificates inside a search by a language model; 175 of 186 problems of four benchmarks solved. | The same three tools we plan, in the hands of an agent. | abstract |
| [DSLean: A Framework for Type-Correct Interoperability Between Lean 4 and External DSLs](https://arxiv.org/abs/2602.18657), Tate Rowney and others, 2026-02 | A general way to call other solvers from Lean and get their answers back as proofs, shown for interval arithmetic, differential equations and ideals. | The other direction: Lean asks APORIA. | abstract |

<!-- end of table -->

### Conjectures, counterexamples and open problems

<!-- table: papers: discovery -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Formal Conjectures: An Open and Evolving Benchmark for Verified Discovery in Mathematics](https://arxiv.org/abs/2605.13171), Moritz Firsching and others, 2026-05 | 7,559 statements in Lean, 1,642 of them open conjectures; some have been settled with its help. | The open questions to be measured with (#251). | abstract |
| [The Anatomy of AI-Assisted Mathematical Discovery: What Works, What Fails, and Why](https://arxiv.org/abs/2612.19445), Tuyen Tran and others, 2026-12 | Two public coding agents set 388 records in thirteen tables of best-known constructions, each checked exactly by a program. With 90 minutes each they improved 34% of the least-studied entries and none of 50 classic ones. | An agent and an exact checker are enough for new results where few have looked. Chance of success could be predicted. | abstract |
| [Mathematical exploration and discovery at scale](https://arxiv.org/abs/2511.02864), Bogdan Georgiev and others, 2025-11 | 67 problems of analysis, combinatorics, geometry and number theory given to an evolutionary coding agent: mostly the best known solution was found again, in several cases a better one. | Search needs a score that a program computes. | abstract |
| [Learning to Disprove: Formal Counterexample Generation with Large Language Models](https://arxiv.org/abs/2603.19514), Zenan Li and others, 2026-03 | Language models trained to disprove: removing a hypothesis from a theorem gives a statement to be refuted, with a proof in Lean. | Refuting is the neglected half, and the half where our prover is strong. | abstract |
| [Lean-Certified Infinite Counterexamples to Written on the Wall II Conjecture 194](https://arxiv.org/abs/2609.19195), Cameron Beeley, 2026-09 | An infinite family of counterexamples to a conjecture about graphs, all covered by one theorem in Lean. | One counterexample is an accident, a family explains. That is what a region is for numbers (#247). | abstract |
| [Does a Frontier Large Language Model Know What It Can Solve? A 100-Conjecture Calibration Study](https://arxiv.org/abs/2611.28827), Ayush Khaitan and others, 2026-11 | A model expected to settle 61.7% of the open conjectures it had chosen and settled 10.3%. Its ranking was better than its numbers. | The prediction is written down first, and the host counts (#251). | abstract |
| [Improving Analytic Constants via Interpretable AI-Guided Lean Proof Refinement](https://arxiv.org/abs/2611.10961), Rahul Saha and others, 2026-11 | Bounds of constants improved by tightening the steps of a known proof in Lean, so that each gain goes through to the end. | A proof kept as a chain of numbers with slack is something a prover can improve. | abstract |
| [GPT, the Counterexample Machine](https://arxiv.org/abs/2608.29595), Suvrit Sra, 2026-08 | Reports over 15 counterexamples found with a language model in twelve months, in several areas. | Looking for the counterexample first is worth it. | abstract |
| [PACE: Research Proving Agent for Adaptive Conjecture Exploration](https://arxiv.org/abs/2610.33690), Shu Miao and others, 2026-10 | An agent for conjectures whose statement changes while it works; it notes which results depend on which assumption and checks them again when one changes. | The nearest thing to #247 for an agent. The region there is reasoned about, not computed. | abstract |
| [QED: An Open-Source Multi-Agent System for Generating Mathematical Proofs on Open Problems](https://arxiv.org/abs/2604.24021), Chenyang An and others, 2026-04 | Planning, proving and checking by separate agents; five original works from 18 research questions, judged by experts. | The parts exist. The judges were people. | abstract |
| [From Solvers to Research: Large Language Model-Driven Formal Mathematics at the Research Frontier](https://arxiv.org/abs/2607.07779), Eric Jiang and others, 2026-07 | A survey: a checked proof does not show by itself that it captures the problem or that it is new. | The three questions a report about mathematics answers one by one. | abstract |
| [The Ramanujan Library -- Automated Discovery on the Hypergraph of Integer Relations](https://arxiv.org/abs/2412.12361), Itay Beit-Halachmi and others, 2024-12 | A library of mathematical constants and the relations between them, found with the PSLQ algorithm. | Recognising a number is a tool an investigation needs (#249). | abstract |
| [From Euler to AI: Unifying Formulas for Mathematical Constants](https://arxiv.org/abs/2502.17533), Tomer Raz and others, 2025-02 | From 455,050 papers 385 formulas for π were collected and checked, and for 360 of them relations were proven. | Finding that two formulas are one is a result. | abstract |

<!-- end of table -->

### Computer algebra checked

<!-- table: papers: algebra systems -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Comparative Verification of the Digital Library of Mathematical Functions and Computer Algebra Systems](https://arxiv.org/abs/2201.09488), André Greiner-Petter and others, 2022-01 | Formulas of the NIST Digital Library of Mathematical Functions compared with Maple and Mathematica by translation. | Two systems and a book check one another (#250). | abstract |
| [Exhaustive Symbolic Integration: Integration by Differentiation and the Landscape of Symbolic Integrability](https://arxiv.org/abs/2605.04978), Harry Desmond, 2026-05 | All expressions up to a size are differentiated, which gives a table of integrals; three of them no tested system could solve. | Differentiating is the check, whoever integrates. | abstract |

<!-- end of table -->

### Proofs in physics and engineering

<!-- table: papers: proofs in the sciences -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Formalizing dimensional analysis using the Lean theorem prover](https://arxiv.org/abs/2509.13142), Maxwell P. Bobbin and others, 2025-09 | Dimensions, SI units and the Buckingham Pi theorem in Lean 4, with the Lennard-Jones potential as an example. | The theorem for #254 is proven already. | abstract |
| [Dimensionally Consistent Learning with Buckingham Pi](https://arxiv.org/abs/2202.04643), Joseph Bakarji and others, 2022-02 | Finds the dimensionless groups that describe measured data best, with the Buckingham Pi theorem as a constraint. | From data; ours come from declared units, and can be proven (#254). | abstract |
| [Lean4Physics: Comprehensive Reasoning Framework for College-level Physics in Lean4](https://arxiv.org/abs/2510.26094), Yuxin Li and others, 2025-10 | 200 statements of college physics in Lean 4 and a library with units. The best model proves 35%. | Statements with known answers in physics, to test an export with (#242). | abstract |
| [FormalScience: Scalable Human-in-the-Loop Autoformalisation of Science with Agentic Code Generation in Lean](https://arxiv.org/abs/2604.23002), Jordan Meadows and others, 2026-04 | A person and a language model turn physics problems into Lean; 200 problems of university level. | The nearest thing for physics. No check of units or by calculation is mentioned in the abstract. | abstract |
| [Lean Adoption in Engineering Research: A Longitudinal Empirical Study of arXiv Preprints and Formal Proof Artifacts](https://arxiv.org/abs/2612.09157), Scott Moeller and others, 2026-12 | The share of engineering preprints that report a proof in Lean went from none to 1.28% in a year. In 21 of 22 repositories the proofs do not cover all that the paper says. | Engineers have begun. What is covered has to be said by the tool. | abstract |
| [TorchLean: Formalizing Neural Networks in Lean](https://arxiv.org/abs/2602.22631), Robert Joseph George and others, 2026-02 | Neural networks as programs and as mathematical objects in Lean 4, with one meaning for both. | One meaning for the program and the proof is what our model language has to keep. | abstract |

<!-- end of table -->

### Agents that do physics and other sciences

<!-- table: papers: agents in the sciences -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Benchmarking AI Agents for Addressing Scientific Challenges Across Scales](https://arxiv.org/abs/2606.12736), Tianyu Liu and others, 2026-06 | About 200 tasks from several sciences: agents help with well-specified analysis and are weak at new insight and open questions. | The host has to hold the question. | abstract |
| [FrontierPhysics: Evaluating Agents for End-to-End Physics Research](https://arxiv.org/abs/2611.06910), Bingran You and others, 2026-11 | 56 tasks by 42 physicists; no configuration passes more than 46 of 168 runs. The weakness is rigour, not knowledge. | Rigour is what a program can add. | abstract |
| [From Research Goals to Scientific Closure: Evaluating Agents Through Evidence-Supported Physics Research](https://arxiv.org/abs/2610.21767), Yijia Mao and others, 2026-10 | 50 research tasks in physics, scored for local success and for whether the question was closed; 36.2% of the attempts with a high score do not close it. | A report says which part of the question is still open. | abstract |

<!-- end of table -->

## What follows

1. **Search with anything, check with something small.** A language model, a solver or our prover may find the proof. What
   counts is a certificate and a checker that one person can read. Every strong result above is built that way.
2. **A region is worth more than a yes.** It tests the statement, it repairs a false one, and it is what an engineer needs.
3. **Refuting is neglected**, and it is what a prover with regions does well.
4. **Agents and checkers find new things where few have looked.** Two public agents set 388 records in tables of
   constructions, with an exact program as the judge, and moved none of fifty classic problems.
5. **Confidence has to be counted.** A model expected to settle 62% of its conjectures and settled 10%.

The plan that is made from this: milestones [1 and 2](roadmap.md#the-ground-that-is-there), which are finished, and
[7 and 8](roadmap.md#7-from-a-guess-to-a-theorem).
