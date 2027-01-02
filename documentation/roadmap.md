# Roadmap

What comes next, in the order in which it will be done. What is finished, with its evidence, is on a page of its own:
[what works today](status.md). Every open item has an issue with its design, and every milestone below is a
[milestone on GitHub](https://github.com/bhogesararam23/aporia-engine/milestones) with the same issues in it. The file
changes in the same commit as the code.

## Where it is going

**Any statement that can be calculated, answered so that nobody has to be believed.** It may be a theorem, a formula from
physics, a result in a paper or a change to a program. The answer has the same parts each time: where it is true, where it
is not, what that rests on, and how to check it without us.

There are two halves, and both exist. The *instrument* finds and proves where a calculation can be trusted. The *agent*
investigates a project with a language model and records what it did.

**It was not usable, and still is not for everybody.** Before this version of the plan was written, 40 small models were written
the way a newcomer would write them, and 6 worked. A sum of kilometres and metres compiled with a warning, and was then
*proven* with the wrong number. Both are repaired, and the page in a browser needs no installation at all. There is still no release. A program that wants to be trusted has to be
able to be used, and has to be checked itself. So those three things come first now:

| | milestone | what it gives |
|---|---|---|
| **Usable** | [3. A language one can write in](#3-a-language-one-can-write-in) | what one means is what is checked |
| | [4. Usable in ten minutes](#4-usable-in-ten-minutes) | from nothing to a first proven rule |
| **Trusted** | [5. Our own code, checked by others](#5-our-own-code-checked-by-others) | who checks the checker |
| | [6. Down to the machine](#6-down-to-the-machine) | C, C++, assembly, compilers |
| **Mathematics and the sciences** | [7. From a guess to a theorem](#7-from-a-guess-to-a-theorem) | new statements, and not only checked ones |
| | [8. Every field that calculates](#8-every-field-that-calculates) | 200 laws, from physics to economics |
| **The agent** | [9. An answer that can be checked](#9-an-answer-that-can-be-checked) | the same standard for a change to code |
| | [10. At home in a project](#10-at-home-in-a-project) | finds its way, and can be steered |
| | [11. Experiments, and not only repairs](#11-experiments-and-not-only-repairs) | improvements told apart from noise |
| | [12. Knowledge that outlives the session](#12-knowledge-that-outlives-the-session) | what was learned is checked again |
| **In use** | [13. Where people already work](#13-where-people-already-work) | editors, other agents |

Milestones [1 and 2](#the-ground-that-is-there), proofs that reach further and Lean as the judge, are finished.

**Why in this order.** Every later milestone is written in the language of milestone 3 and rests on the arithmetic of
milestone 5. A mistake there costs more with every law that is added on top. The mathematics comes next because all other
fields are written in it, and because an answer can be finished there: a proof can be checked by somebody who trusts nobody.
Milestone 9 goes on beside the others, because people use the agent now.

**How it is decided.** What can be measured first is measured first, and is not built when the number does not move
([why](decisions.md)). What was read for the new part is in [what a verdict rests on](trust.md); for the mathematics, in
[mathematics and proofs](mathematics.md); what no product was found to do, on [the frontier](frontier.md). A milestone is
finished when its last line is true, through the real binary, and not when its boxes are ticked. A small item of a later
milestone may come sooner. There are no dates: this has one maintainer.

## The ground that is there

- [x] **A rule is decided for every input**, by interval arithmetic, the mean value theorem, and branch and bound, for the real
      numbers and for what IEEE 754 binary64 calculates. The answer is a region ([how](instrument.md#proofs-instead-of-samples)).
- [x] **[153 laws with their proper names](domains.md) in 54 fields**, 15 of the fields in mathematics, each with an answer worked
      out by hand that a test compares.
- [x] **The units of the SI**, all seven base units and 22 named ones, and the constants that are exact by definition, from the
      ninth SI Brochure.
- [x] **The agent can prove**, with the tool `prove_model`, in the sandbox.
- [x] **How a miswritten law is noticed** was [measured](../software/research/mathematics/README.md): if its border is known,
      9% of the slips pass a proof; if it holds everywhere, 29%, and 9% once its border is looked at.

### 1. Proofs that reach further

*Undecided is an answer, but no result.* **Finished on 27 December 2026.**

- [x] **Inequalities whose two sides meet** (#236), such as Bernoulli's at x = 0: [Bernstein polynomials, repeated factors,
      and sums of squares](instrument.md#proofs-instead-of-samples) by Putinar's Positivstellensatz. A solver proposes, exact
      arithmetic checks. No law of the catalogue needs a margin for the real numbers any more.
- [x] **What the machine calculates** (#237): [affine arithmetic](instrument.md#proofs-instead-of-samples), so that rounding
      errors that cancel do cancel, and the largest error of a calculation as a proven number.
- [x] **A solution exists, and is the only one** (#238): [`solve`](instrument.md#proofs-instead-of-samples), with the
      intermediate value theorem and Rolle's theorem. Kepler's equation has one solution for every ellipse, and a cubic three
      where its discriminant says so.
- [x] **The equation and not the method** (#239): [`flow`](instrument.md#proofs-instead-of-samples) encloses the solution of a
      differential equation, by the Picard–Lindelöf theorem, Taylor's theorem with Lagrange's remainder, and Lohner's method
      against the wrapping effect.
- [x] **All whole numbers** (#240): [numbers of any size, modular exponentiation, and mathematical
      induction](instrument.md#proofs-instead-of-samples) over a loop. Gauss's sum holds for every n, and Fermat's little
      theorem was checked for a prime of 40 digits.

**It was to be finished when** Bernoulli's inequality is proven without a margin, the solution of Kepler's equation is proven to
be unique, 1 + 2 + … + n = n(n + 1)/2 is proven for every n, and Simpson's rule is decided for binary64. All four are laws of the
catalogue, and `aporia domains prove` shows it.

### 2. Lean as the judge

*A proof only its own program can read is a claim.* **Done.**

- [x] **A proof somebody else can check** (#241): [a certificate](instrument.md#a-proof-somebody-else-can-check) with the tree of
      regions and a reason for each leaf, and a second program in another language that shares no code with the first. It
      accepts the proofs of all 153 laws and refuses every damaged one.
- [x] **A model as a statement in Lean** (#242): [`aporia prove --lean`](instrument.md#in-lean), with Mathlib's real numbers, and with
      the conditions that Lean's total functions hide (`x / 0 = 0`, `log 0 = 0`). All 153 laws are stated.
- [x] **Lean checks it** (#243), in the kernel, with the three standard axioms and no other: a checker that is written and proven in
      Lean decides 119 laws, and 31 have a proof by hand. Three are stated and not proven.
- [x] **A Lean tool for the agent** (#244): [`check_proof`](agent-workbench.md#proofs-in-lean) says what a proof rests on: `sorry`, new
      axioms, the compiler, and whether the statement is still that of the original files.
- [x] **A statement is checked before it is proven** (#245): [`aporia examine`](instrument.md#is-it-the-statement-that-was-meant)
      says it back with its units, a counterexample, what it does not depend on, how close its sides come, and the border where
      it stops being true.
- [x] **Is it known already?** (#246) `find_theorem` searches Mathlib before anything is proven, on this computer.

**Finished when** the whole catalogue is a Lean project that builds in CI, each theorem with its axioms listed, and somebody who
has never run APORIA can check it.

It is finished: [`software/lean`](../software/lean/README.md). One thing turned out differently than it was planned. Lean does
not read the certificate with its cuts. Its checker finds the cuts on its own, which made the files shorter and the checker
smaller; the certificate is for the second program (#241).

## 3. A language one can write in

*A `.ap` file says what is meant, or is refused with the line that would say it.*

- [x] **Units that cannot be mixed by accident** (#266). `km + m` is an error, and `a to m` is how a conversion is said.
- [x] **Numbers with units** (#267): `let g = 9.81 m/s^2`.
- [x] **Functions and constants of one's own** (#268): `fn kinetic(m, v) = m * v^2 / 2`, `const g : m/s^2 = 9.81`.
- [x] **Formulas with cases** (#269): `if x < limit then a else b`, through the interpreter, the prover, the second checker and
      Lean.
- [x] **The number of a step, and sums** (#270): `loop k in 1..n`, `sum(k in 1..10 : 1/k^2)`.
- [x] **What people write first** (#271): `0 <= y <= 1`, `**`, `≤`, `θ`; and where it stays refused, the word that is meant.
- [x] **Messages that help** (#272): one for each mistake, at its place, with the name that was probably meant.
- [x] **[A reference of the language](language.md)** (#273), whose examples are run by a test.
- [x] **[Conditions between inputs](language.md#conditions)** (#274): `assume a <= b`. The condition is written into the inputs, `b = a + d`, and
      of the sides of a triangle that makes Ravi's substitution.
- [x] **`or`, `implies`, `!=`, half-open and unbounded ranges** (#275). Heron's formula is proven for every triangle, and not for those
      with sides up to 10.
- [x] **[A law used inside another model](language.md#another-model-in-this-one)** (#276). Not a digest but the text itself goes into the
      archive and the certificate, so an old result can be repeated when the file is gone.

Vectors and matrices (#252) are in milestone 8, because the fields that need them are there.

**Finished when** each of the 40 models of the newcomer either works, or is refused with one message that says what to write;
all 40 are tests; and no model that adds two scales can reach a verdict.

It is finished. 17 of the 40 work, and 6 did at the beginning. What cannot be written yet is
[a short list](language.md#what-cannot-be-written). Lean gets every new form as a statement, and proves the ones with a condition by hand only (#295).

## 4. Usable in ten minutes

*After the installation nobody knows what to type.*

- [x] **`aporia new`, and an answer that says what to do next** (#278): a first model that is proven as it stands, one line of
      advice after a proof that did not succeed, and `aporia check`, which only compiles.
- [x] **When a proof is undecided, say why** (#281). *"Who's wrong, you or Dafny?"* asked one of the experienced users in
      [a study](https://doi.org/10.1145/3763181). Now each answer has [a reason, its place and a next step](instrument.md#when-a-rule-is-not-proven), and a range on
      which the rule is proven as it stands. A test follows the advice and has to arrive at a proof.
- [x] **Conditions that reach what they are about** (#300, #301, #303), found by following that advice: with `assume x >= y` the root of
      `x - y` exists, and `x^2 + y^2 <= 4` counts although no input can be solved for.
- [x] **[In a browser, without installing](browser.md)** (#280): the language, the prover and the catalogue in one file of 0.8 MB, from
      which nothing can be sent. Its answers are the words of the program for every law.
- [x] **[Colours, formatting and messages in an editor](editors.md)** (#277): `aporia fmt`, a language server with proofs while one types,
      and an extension for VS Code whose colours are made from the tables of the compiler.
- [ ] **A release, and one line that installs it** (#279). The installers for Linux, macOS and Windows, a wheel, a Homebrew formula and
      signed statements of origin are there, and are tried on clean machines. Publishing the first release, and
      [the name](#for-the-owner), are the owner's decision.

**Finished when** three people who have never seen the project prove a rule of their own within ten minutes, with nobody beside
them, and where they got stuck is written down.

What can be built for it is built. It is **not finished**: nobody has tried it yet, and for that it has to be published first.

## 5. Our own code, checked by others

*A proof is worth as much as the program that made it.* The parts a verdict rests on, and what checks each of them today, are
in [a table](trust.md#what-a-verdict-rests-on).

- [ ] **The arithmetic everything rests on, proven for every number** (#282): the outward rounding of a sum, a product, a quotient
      and a root. [Done](../software/verification/README.md): a sum of binary32 by CBMC, all four on every pair of numbers with 8
      digits, and on the compiled binary64 Rust by Kani: a product between 2⁻⁴⁰⁰ and 2⁴⁰⁰ is never below the exact one, and a sum of two
      numbers far apart is the exact one rounded up. **Open:** a quotient, a root, and a sum of two numbers that are close, which a SAT
      solver does not finish. They want a theorem: Flocq has Knuth's and Dekker's in Rocq.
- [ ] **Kani on the Rust itself** (#283). The four operations and the exact whole numbers have [harnesses](../software/scripts/kani.sh) that
      run on every push. Not done: the reader of certificates is in Python and not Rust, and the parser has none.
- [ ] **The second checker is checked** (#284). [Every mistake it can be given is tried](../software/checker/README.md#how-it-is-tested),
      against what reaches its line, and the tests that they asked for found that it could not follow `atan2`, `asin` and `acos` up to
      ±1, or `cbrt` of a negative number. Types by mypy, and CrossHair on the interval arithmetic. The mistakes that nothing notices
      have still to be sorted into harmless ones and missing tests.
- [x] **More than one kernel for the Lean proofs** (#285): `nanoda`, `con-leche`, `con-ron` and `leanchecker`
      [accept all of them](../software/lean/README.md#checked-by-other-checkers-than-leans-own). Each checker that comes with Lean has a job of
      its own, started by hand; the two slowest had not answered when this was written.
- [ ] **No assumption about `exp` and `sin`** (#286). [Measured](cli.md#aporia-doctor) on the machine at hand. Correctly rounded functions in
      the place of the library are not done.
- [x] **Undefined behaviour is looked for** (#287): Miri, valgrind for the assembly, AddressSanitizer, and the C text with the
      sanitizers, on every push.

**Finished when** every row of that table names a program that we did not write, or says that there is none; and a mistake planted
in any of the rows turns CI red. **Both are true now.** The items above that stay open are what the programs could not do.

## 6. Down to the machine

*What people run is not a model. It is C, C++ or Fortran, after a compiler, on a processor with its own rounding.*

The engine is written in Rust and stays that way. Other languages come in where they can do what Rust cannot: assembly may
[use the rounding mode of the processor](trust.md#why-assembly), C is what the model checkers read and what every other
language can call.

- [x] **Interval kernels in assembly** (#288), for x86-64 and AArch64, compared bit for bit with the Rust. They are used where a
      differential equation is enclosed.
- [ ] **A prover that spends its time on arithmetic** (#291). It takes [between half and three quarters of the time](performance.md#the-prover-and-a-kernel-in-assembly-december-2026)
      it took, and [a sixth less again](performance.md#memory-the-prover-did-not-need-to-ask-for-january-2027); about a quarter of its
      instructions still go into asking for memory, most of them for fractions and polynomials.
- [x] **From a model to C, with the same bits** (#289): [`aporia compile`](compile.md), and the compiled program compared bit for bit
      with the model, for each compiler on the machine. That the proof carries over is tested on all 153 laws, and not proven.
- [x] **Which compiler flag changes the answer** (#290): [`aporia flags`](compile.md#which-flag-changes-the-answer), seven sets of flags,
      and the inputs at which a verdict changes.
- [ ] **Kernels on a graphics processor as programs under test** (#292). A question first; nobody here has the hardware.

**Finished when** a law of the catalogue is proven, written out as C, compiled by two compilers for two processors, and gives
the same bits as the model everywhere it was tried; and the page shows one flag that breaks it, and where. **Both are true
now**, for [Young's inequality](compile.md#what-this-one-shows) and for every other law. The prover's speed and the graphics
processor stay open.

## 7. From a guess to a theorem

*"Counterexample: x = 0.51" ends a conversation. "True up to 1/2" is a theorem.*

- [ ] **A false statement comes back with the region where it is true** (#247), as a hypothesis in a form that a person would
      write, and proven. Built: a condition for 78 of the 92 rules of the catalogue with a border in one or two inputs, and a Lean
      theorem where it is linear ([how](discovery.md#exactly-when)). Missing: nobody has compared them with a textbook's form, and
      Lean checks 13 of them.
- [x] **Finite problems decided completely** (#248): graphs, codes, schedules, Ramsey numbers. A solver for Boolean
      satisfiability finds the example or writes a refutation in the LRAT format, which is checked. The solver is our own and
      small: it reaches R(3,4) and not R(3,5) ([how far](discovery.md#a-finite-problem-decided-completely)); no Lean theorem yet.
- [x] **A number is recognised** (#249): 1.6449340668… is π²/6. Integer relations by lattice reduction (the LLL algorithm,
      where PSLQ was planned), with a measure of how surprising the relation is, and more digits as the test when you have them.
- [ ] **A closed form is checked** (#250), whoever found it: by differentiating, and by enclosures of both sides. The answer is
      the intervals on which it is right. Built for antiderivatives ([how](cli.md#aporia-antiderivative)). Missing: ten *published*
      wrong ones as the test (ours are the usual traps, written for it), and sums and limits in closed form.
- [x] **Open problems as the measure** (#251): drawn at random, with the prediction written down first, and every attempt
      published. [Fifty were drawn and none settled](../software/research/open-problems/results.md); 43 cannot even be stated
      in the language.

**Finished when** one investigation starts from a guess, refutes it, returns with the right hypothesis, and ends with a theorem
that Lean's kernel accepts; and when a run on fifty open problems is in the repository, whatever came out of it.

## 8. Every field that calculates

*7 of the 54 fields have one law. That shows that it can be written down, and not that the language is enough.*

- [ ] **Vectors, matrices and complex numbers** (#252), for linear algebra, quantum mechanics, control and statistics.
- [x] **Systems of equations, and the solution as a value** (#261): several unknowns by the Krawczyk operator and Brouwer's
      fixed-point theorem, for chemical equilibria and steady states.
- [ ] **Probability distributions as inputs** (#253), with proven bounds of a probability, for statistics, epidemiology and
      reliability.
- [ ] **The Buckingham Pi theorem** (#254): the dimensionless groups from the units, so that a border is a Reynolds number and not
      four numbers.
- [ ] **Conservation laws and symmetries** (#255) as rules of one line, after Noether's theorem: energy, momentum, mass, charge.
- [ ] **Reference values from the institutes that keep them** (#256): the CODATA constants with their uncertainties, and
      NIST's datasets with certified results.
- [ ] **200 laws, each accepted by Lean, and at least three in every field** (#257). There are 153, and 150 of them are proven
      in Lean. The fields that are missing, mathematics first: complex and functional
      analysis, topology, group theory, partial differential equations, stochastic processes; then statistical mechanics,
      plasma and particle physics, astrophysics, materials science, pharmacology, neuroscience, oceanography, hydrology,
      robotics, aerospace, electrical power and more. What cannot be written down is listed, and decides what the language
      learns next.
- [ ] **One real program for each group of fields** (#258), tried against a law through the [adapter](adapter-protocol.md).

**Finished when** there are 200 laws, no field has fewer than three, and six programs that people use were tried and the result
is on the page, whatever it is.

## 9. An answer that can be checked

*Two of the six repairs in the field trial changed results that had been right, and the report called both a success.*

- [ ] **What else did the change alter, in Node.js?** (#230) For Python functions [this is done](agent-workbench.md#what-else-a-change-alters):
      a thousand inputs, the old and the new function, and one example of each kind of difference.
- [ ] **Said in words** (#200): "every list with a repeated value", with how often the sentence is right on inputs it was
      not made from. [Tried](../software/research/frontier/README.md): it works for about half of the changes that alter
      only some results. For the others the report says that there is no short description.
- [ ] **What counts as a difference** (#223). For numbers nobody has to guess a tolerance: the host measures how far the
      program's own rounding moves the result, and reports what moves further.
- [ ] **A solver looks too** (#218): CrossHair, for Python functions with known types, finds an input that differs or says that
      there is none for these types. [Tried](../software/research/proven/README.md): together with the sweep it
      shows 53 or 54 of those 57 wrong changes.
- [ ] **What "no difference" is worth** (#212). That fewer than 0.3% of such inputs differ is said already. Missing is what
      "such" leaves out: the pairs of options that were never tried together.
- [ ] **Which edits are needed** (#213). Taken away one by one: what no check misses is either not needed or not tested, and
      the report names it.
- [ ] **No repair without a problem that was seen** (#202). The host has seen the problem on the original files and has
      seen it gone, or the report says in its first line that it has not. "There is nothing to repair" is a result.
- [ ] **The project's own checks after each edit** (#180): does it still compile, what do its type checker and linter say
      that they did not say before.
- [ ] **Where a number came from** (#174): the run and the line, beside the number.
- [ ] **A record that was rewritten whole is noticed** (#173): first against a head the reader has kept, then by a
      signature.
- [ ] **A rate** (#175). Forty live runs are observations. On a set of public defects, with the check kept from the model
      and a very small agent beside ours for comparison, they become a number. Everything after this point is judged by it.

**Finished when** the two wrong repairs of the field trial are run again and a reader of the report, who has not seen the
code, can tell that they changed results they should not have.

## 10. At home in a project

*A model with a small context spends most of it on finding its way, and with a local model the screen says `turn 3` for minutes.*

Finding its way:

- [ ] **The project's instructions** (#181): `AGENTS.md` is read at the start, and the nearest one when work moves into a
      directory. It informs the model and permits nothing.
- [ ] **A map of the code** (#182): what is defined where, cut to a size the model can afford.
- [ ] **Notebooks** (#183): read and edited by cell, without the pictures, and run in order, so that a result in a notebook
      can be compared before and after like any other.
- [ ] **Settings that are kept** (#184), the person's own and per project, instead of ten flags. A file inside a project can
      ask for something and never grant it.
- [ ] **Start with the model that is running** (#187): `aporia agent .` finds the local server and lets the person choose.

Being steered:

- [ ] **See it happen** (#186): the reply as it is written, and after each turn the time, the tokens and how full the
      context is.
- [ ] **Go back a step** (#185): `/steps` and `/back N`. What was undone stays in the record as tried and taken back.
- [ ] **A long session does not forget what it measured** (#188): when the conversation is shortened, a page made from the
      record takes the place of what was cut.
- [ ] **One question with an input** (#203): "`unique([5, 3, 5])` gives `[3, 5, 5]` after the change. Is that what you
      want?" The answer is kept as a test, and later changes are held against it.
- [ ] **What would sink the plan, first** (#229). A plan has one line that says when it is in vain, and the cheapest command that
      would show it. That runs before the rest. First it is measured whether a local model names anything that matters.
- [ ] **What it had read when it asked** (#204): a request for the network names the files and outputs that came in since
      the last approval, and where they are from.
- [ ] **Ask a stronger model one thing** (#205), after the person has seen the text that would leave the machine. First
      it is measured how many more defects a small model repairs that way.
- [ ] **Take the change home as a branch** (#189), with the measurements in the commit message, and without touching the
      branch that is checked out.

**Finished when** somebody with a local model starts with a directory and one sentence, watches a session of a hundred turns,
corrects it twice, takes it back once and brings it home; its record still passes its check; and the rate of milestone 9 has
gone up, or the turns to the first plan have gone down.

## 11. Experiments, and not only repairs

*An improvement that is smaller than the noise is not one.*

- [ ] **Measure more than once** (#190), old and new in turn, and say *not told apart* when the runs do not show
      more. How long is decided by a rule that allows looking after every pair (#214). Without one, equal programs are
      called different in [24% of the sessions](../software/research/proven/README.md).
- [ ] **Sealed test data** (#215). The person names them, the box does not contain them, and the host opens them once at the
      end. The best of many runs is measured again with fresh seeds.
- [ ] **Seeds that nobody chose** (#228), worked out from the change and the prediction, so that nobody can look for a lucky one,
      and anybody with the record can work them out again.
- [ ] **What is expected, before it runs** (#206). The host keeps the prediction of each explanation and prints it beside
      the result. An experiment for which all of them expect the same is pointed out before it costs an hour, and a
      measure on which a constant answer does as well is no measure.
- [ ] **No result is passed over** (#227). What contradicts a prediction or an earlier run stays open until an experiment
      explains it, or a sentence does. The report says which of the two it was.
- [ ] **A parameter sweep as one experiment** (#191): one approval, one table, one plot, and the observed order of
      convergence worked out by the host.
- [ ] **A conclusion with the choices it depends on** (#225): "better in 21 of 24 ways to analyse it, and not when the first 100
      samples are kept". With nothing to find, the best of 24 ways finds something in
      [19% of the studies](../software/research/combined/README.md).
- [ ] **A solver checked against a solution that was made up** (#216). The agent does the algebra, the host judges how fast
      the error falls. Of twelve planted mistakes this finds twelve, where the usual looks find six and three.
- [ ] **Go on from what was left open** (#194): the backlog of earlier investigations is offered at the start, each item
      with its evidence, and marked when the files have changed since.
- [ ] **Several attempts beside each other** (#192), each in its own copy, compared by the same measurements. The person
      chooses, or answers one question about one input that decides between them.
- [ ] **A second reader** (#193): a new conversation, or another model, reads the finished change and says what it doubts.
      Beside it, unmarked, it gets copies with a small planted mistake, so that the report can say how many of
      those it found.
- [ ] **The instrument against the published method nearest to it** (#177), AK-MCS (active learning with Kriging and Monte Carlo
      simulation), on the same corpus.

Attempts, second reader and AK-MCS cost time per run. They are built only if they beat one attempt that is
given the same time.

**Finished when** a study with a sweep, a repeated measurement and a rejected idea is done from one objective, and its
tables can be put into a paper as they are.

## 12. Knowledge that outlives the session

*The instrument finds where a computation stops being right, and the next commit does not know.*

- [ ] **A map of a change** (#201): for code with numbers as inputs, the region in which the new version differs by more
      than the person accepts. Today's instrument can be asked that without a change to it, and
      [a plain method draws the better map](../software/research/frontier/README.md). It has to beat that first.
- [ ] **A valid range beside the code** (#209), measured, in a file made to be read and reviewed. In CI it is measured
      again, and a change that shrinks it is told where: "it used to hold up to 60 N and now holds up to 45". For one
      parameter a tool does something near to this, and it is worth learning from.
- [ ] **A report its reader can run again** (#208). `--rerun` repeats the measurements of a record in the box, without a
      model: the same, within its spread, different, or cannot be run here.
- [ ] **A failed idea gets a second chance** (#226). It is kept with the check that refuted it. When the code it depended on has
      changed, the check can be run again, without a model.
- [ ] **A prediction with a date nobody can move back** (#217): a hash that the person stamps, or a service does if they
      allow it.
- [ ] **A probability that was counted** (#210), and "I do not know" below a line the person draws. A question until the
      runs of #175 exist.

**Finished when** a commit that shrinks the valid range of a real numerical function is stopped in CI and told where, and
somebody with nothing but the record of that session runs its report again on another machine.

## 13. Where people already work

- [ ] **Progress and result for programs** (#195): one event per line, with a versioned schema. The rest of this list stands
      on it.
- [ ] **In the editor** (#196), through the Agent Client Protocol: the plan is approved and the change is shown there.
- [ ] **For other agents** (#197): the sandbox, the comparison with the original, the check of a record and the instrument
      are offered as tools over MCP, so that a person can keep the agent they have.
- [ ] **With other tools** (#198): databases, literature search and laboratory software behind MCP servers, each started in
      the box and named in the plan.
- [ ] **Procedures one can add** (#199): a convergence study, an ablation, repeating a published number, as folders with a
      `SKILL.md`.

**Finished when** somebody who has never cloned this repository uses it from their editor, and somebody else uses only the
sandbox from another agent.

## Beside the milestones

### The sandbox

What each system enforces today is in a [table](status.md#execution-security-what-a-program-the-model-starts-can-and-cannot-do).
Open, in order of value (#293; Windows with real toolchains is #176):

1. **Windows with real toolchains** (#176). cargo cannot start rustc inside the AppContainer, because the NUL device is
   refused there, and the Node.js demonstration fails too; so the demonstrations run in the degraded mode, unboxed. Two
   designs to measure: a restricted token with an integrity level, and a local account of its own behind a firewall
   filter. Then the same adversarial tests as elsewhere (named pipes, the registry) and other versions of Windows.
2. **Older kernels, really.** Landlock is tested at every ABI level on one kernel, which is the same code with a lower
   number. A kernel below 5.13 needs a virtual machine in CI. Until then those rows are untested and said to be.
3. **The allowlist, traced on aarch64.** It was measured on x86-64 and is checked on aarch64 by running the toolchains
   under it. Trace there, and add Go, Java and Ruby if they are to be supported.
4. **macOS without a deprecated command.** `sandbox-exec` is deprecated by Apple; calling `sandbox_init` would remove the
   dependency. The view also shares the host's process list and `/tmp`.
5. **Named hosts on Windows**, where a container cannot reach the host's loopback without an exemption that would widen it;
   and tools that take their proxy only from a configuration file.
6. **A kernel of its own**, for people who need that: a small virtual machine or a user-space kernel, selectable, with the
   same report of what is enforced.

### Platforms

- Reproducing the published measurements on a second platform. The tests passing there does not imply it.
- A full build on musl or FreeBSD. The HTTPS provider needs the target's OpenSSL; a vendored one or another TLS library is
  a packaging decision for the owner.

### The instrument's own questions

What was measured, with the proper name of each experiment, is in [the instrument's page](instrument.md#the-research-question).

- **Which part of combining the witnesses does the work?** Calibration by isotonic regression and the discount for correlated
  evidence were never taken away one at a time.
- **What `trusted` means.** Three experiments left it open: labelled regions held failures that no witness had seen. The next one
  is registered before it runs, and asks whether an evaluation fell inside the region that was missed. Where a proof is
  possible, the question is gone.
- **A program that is not ours.** The adapter is tested and was never measured (#258).
- **Regions narrower than a leaf at depth 12** cannot be reached by sampling, in 3 of 9 entries about geometry. The prover
  reaches them where it can follow the model.
- **A more accurate form of an expression**, offered after its border was found, with the gain proven.

### For the owner

**The name.** `aporia` is taken on PyPI, crates.io and npm, and a research prototype for programming with agents has it as
well ([details](landscape.md#the-name)). Before the first release, decide whether to keep it, with packages called
`aporia-engine` for example, or to choose another. It gets dearer with every user.

**The first release.** Everything up to a draft is automatic: a tag `v0.1.0` builds, installs and tries it on clean machines, signs it, and
leaves a draft that only you can publish ([how](developer-guide.md#releasing)). With it come four places that need an account of yours: a
repository `homebrew-tap` for the formula, PyPI for the wheels, the marketplace for the VS Code extension, and GitHub Pages
for the page. None of them is needed for the release itself.

**Settings.** Branch protection on `main`, private vulnerability reporting and Dependabot's security updates are repository settings. They
were refused through the API (HTTP 403), so they are **not enabled**; they are under Settings (#85). For branch protection,
require these checks (the job names in `.github/workflows/ci.yml`): `fmt and clippy`, `minimum supported Rust (1.88)`,
`documentation links`, `corpus gate`, `test (ubuntu-latest, release)`, `test (ubuntu-latest, debug)`, `test
(ubuntu-24.04-arm, release)`, `test (macos-latest, release)`, `test (windows-latest, release)`, `every commit builds`; and
forbid force-pushes and deletion.

## Left out on purpose

- **A prover of our own for general mathematics.** Lean, Isabelle and Rocq have decades of work in them. What is built here
  finds regions and writes certificates.
- **"Proven" for anything a model says is proven.** The word is used for what a program checked, with the name of the program.
- **What was shown to work and did not here, or not yet.** Repairing just the suspicious lines, a rule for giving up and
  starting again, timing old and new at the same moment, a list of general properties, units for every number. The reasons
  are [on the frontier](frontier.md#proven-and-hardly-used).
- **A mode without limits.** `--batch` answers the questions in advance, inside the limits given on the command line. There
  will be no switch that removes the limits.
- **A grade for a check, counted by planted mistakes.** Tried, and hardly better than counting the lines that ran
  ([measurement](../software/research/frontier/README.md)).
- **Notes a model writes for itself between sessions.** Nobody can check them. What carries over is the record (#194), and a
  check that runs (#226).
- **Planted requests that test whether the person still reads.** Airports do it to their screeners. A program that asks to be
  trusted should not deceive the person who sits in front of it.
- **Teams of agents.** On one computer with one local model they wait for each other. Several attempts and a second reader
  are the two cases with a question behind them, and both have to earn their time.
- **A hosted service, schedules, chat connectors, voice, control of a browser or a desktop.** Others do these well, and none
  of them makes an answer easier to check.
- **Pictures as input**, for now: the local models this has been run with read text.

If one of these is wrong for you, an issue that says what you were trying to do is the way to change it.
