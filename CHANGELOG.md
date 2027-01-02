# Changelog

All notable changes to APORIA are recorded here. The version is `0.1.0` and has not been released, so
there is one **Unreleased** section; entries name the issue they close where there is one. Changes to a
format that a record is written in are also listed under [Record schemas](#record-schemas), because
those are read later, possibly by another build.

## Unreleased

### Changed behaviour you can see

- **Systems of equations** (#261): `solve x in [..], y in [..] : f = 0, g = 0` counts the solutions of up to three
  equations in as many unknowns. `aporia prove` shuts each into a box by Krawczyk's operator and shows the rest of the range
  to have none; the second checker verifies the boxes; `run` counts by Newton's method from a grid of starts. Equations may
  go on to the next line after `:` and `,`.
- **The solution of an equation has a name** (#261): where `solve` finds exactly one, later rules can use it, as in "the
  eccentric anomaly is never behind the mean anomaly", which is proven and is in the catalogue with a proof in Lean.
- **Catalogue**: Euclid's diameter is new: a line through the centre of a circle meets it twice.
- **[Vectors, matrices and complex numbers](documentation/language.md#vectors-matrices-and-complex-numbers)** (#252):
  `input A : symmetric 3`, `let y = A * x`, `det`, `dot`, `norm`, `positive_definite`, `z : complex`. Each is written out
  into its entries, so a report and a proof name `x_1`, `A_1_2` and `z_re`. The second checker reads them on its own.
- **Names that are new to the language**: a unit annotation may not begin with `vector`, `matrix`, `symmetric` or `complex`,
  and an input called `dot` or `det` can still be used, since the functions are read as calls only.
- **Catalogue**: Cauchy-Schwarz in three dimensions is new, and the linear algebra is written with matrices.
- **Sums of squares with up to ten inputs** (#252): a polynomial rule that holds everywhere, such as Cauchy-Schwarz in three
  dimensions, is proven, and `--lean` writes it as a theorem.
- **`aporia prove` says exactly when a rule holds** (#247) where it is broken for some input: `exactly when  step <= 0.04`. With
  `--lean`, 13 laws of the catalogue now have that as a theorem in both directions ([from a guess to a theorem](documentation/discovery.md)).
- **`aporia decide`** (#248) takes a model whose inputs have few values each and finds values at which every rule holds, or proves
  with a checked LRAT refutation that there are none.
- **Fifty open problems drawn at random** (#251), [none settled](software/research/open-problems/results.md).
- **`aporia recognise`** (#249) names the constants a number is made of: 1.6449340668482264365 is `pi^2 / 6`.
- **`aporia antiderivative`** (#250) checks a closed form, and says where it breaks or differs.
- **`aporia compile`** (#289) writes a model as a C function that gives the same bits, and with `--check` builds it and compares the two.
  All 151 laws give the same bits with GCC and Clang, on x86-64 and on AArch64.
- **`aporia flags`** (#290) builds that C, or a C or C++ program of yours, with one set of compiler flags after another and names the
  first that changes what a rule says, and where. [Young's inequality breaks under a fused multiply-add](documentation/compile.md#what-this-one-shows).
- **A rule that calculates with a program's output was not judged** (#313): `require y * 2 >= 0`, broken at every input, was reported
  trusted. It is judged now.
- **Three results differed between machines** and are one now: `clamp` with crossed bounds has no value (#311), `-0` is smaller than `+0`
  in `min` and `max` (#312), and `cbrt` is the nearest number to the root everywhere (#289).
- **`aporia prove` takes a sixth less time** (#291) and prints the same, byte for byte.
- **`aporia doctor` measures the machine's `exp` and `sin`** (#286): 15 functions at 700 places each, against values that mpmath calculated. The proofs about
  binary64 allow 8 units in the last place, and nothing looked at that before.
- **The second checker confirms proofs that use `atan2`, `asin` or `acos` up to -1 and 1, and `cbrt` of a negative number** (#284). It refused them
  before, so no false proof got through, but a true one could not be confirmed.
- **Our own code is checked by programs that are not ours** (#282 to #287): Kani on the compiled Rust, Miri, valgrind and the sanitizers on the
  `unsafe` code, mypy on the checker, and a gate that plants a mistake in each part a verdict rests on. [The table](documentation/trust.md#what-a-verdict-rests-on)
  says which, and what is still checked by nothing.
- **[In a browser](documentation/browser.md)** (#280): the language, the prover and 151 laws in one file of 0.8 MB. Nothing to install, no
  request can leave it, and a link carries the model.
- **[In your editor](documentation/editors.md)** (#277): `aporia language-server` with messages and proofs while you type, an extension for VS Code, and
  `aporia fmt`, which gives a model its one form.
- **Why a rule is not proven, and what would help** (#281). `aporia prove` ends with `why` and `next`, and with a range on which the rule is proven as
  it stands. It finds single inputs at which a rule is false that were "undecided" before, and then ends with status 1 and not 9.
- **A condition reaches what it is about** (#300): `assume x >= y` makes `sqrt(x - y)` exist, and conditions such as `x * y >= 1` count.
- `==` is decided for binary64 where the bound of the rounding errors allows it (#301): `(x + 1) - 1 == x`.
- **A line goes on** inside brackets and around an operator (#303), as the page of the language always said.
- **Installers** for Linux, macOS and Windows, wheels and a Homebrew formula (#279). They wait for the first release.
- **[Conditions between inputs](documentation/language.md#conditions)** (#274). `assume a <= b` limits every rule to the inputs for which it is true. A
  proof writes the condition into the inputs, a run draws again and says how often, and a model whose assumptions nobody meets is refused.
- **`or`, `implies`, `not`, `!=`, and ranges `(0, 1]` and `[0, inf)`** (#275). `require x > 0 implies ln(x) <= x - 1` needs the logarithm only where there is
  one. A statement can be about every number: Heron's formula is proven for every triangle.
- **[`use`](documentation/language.md#another-model-in-this-one)** (#276): the constants, functions and `let` lines of a law of the catalogue, or of a file
  beside the model, as `beam.area(3 m, 4 m)`. Their text goes into the archive and the certificate.
- **Seven more laws** that could not be stated before (#257): Heron, Chebyshev's sum inequality, Nesbitt, Schur, the harmonic mean, the irrationality
  of √2 and Fermat's last theorem for cubes. Lean confirms all seven, and 148 of 151 laws.
- **A judge for the prover and the checker** (#284, #296): `software/checker/random_models.py` tries what is claimed about thousands of random models.
- `aporia run` refuses a range without an end, and text behind a model that is no other model is an error.
- **A rule is said back with its brackets** (#297). `a * (a - b)` was named `a*a-b`, also by `aporia examine`, which is there to show what a
  statement says. The verdicts were about the right rule.
- **A false statement could be proven** (#296). For a function of a quotient whose numerator is one input, such as `ln(y / (x - y))`, the
  formula for the derivative took the inner derivative as 1, and a rule could be decided at the wrong end of a box. `aporia prove
  --reading real` was wrong for such models, in every version until now. The second checker refuses these proofs, and accepts all of
  the catalogue and the corpus. If you have such a model, prove it again.
- **[The model language on one page](documentation/language.md)** (#273), with a first model in five minutes. A test runs every example.
- **`aporia new NAME`** (#278) writes a first model with a comment beside each line. After a proof that did not succeed, one line says
  what to do next: an input at which the rule is false, or how to look closer. **`aporia check FILE...`** only compiles.
- **Proofs take less time** (#288, #291): Lotka and Volterra's cycles 5 s and not 11, long simulations two thirds of what they took.
  Sums of products of intervals are calculated in assembly, for x86-64 and AArch64, with the processor's own rounding. The answers
  are the same to the last bit, and `APORIA_KERNEL=reference` turns it off.
- **Who checks the checker?** (#284) `software/checker/mutate.py` plants mistakes in the second checker, and tests with 14 binary digits
  show a bound that is rounded the wrong way. 150 of 240 mistakes are noticed.
- **The arithmetic under every verdict was proven and tried** (#282): in C, by the model checker CBMC for every sum of binary32
  numbers, and for all four operations on every pair of numbers of a format of 16 bits
  ([`software/verification`](software/verification/README.md)).
- **40 more laws, and seven more fields** (#257): 144 laws in 54 fields, among them Mantel's theorem, Erdős's bound of a Ramsey
  number, Vickrey's auction, the Shannon–Hartley theorem, Erlang's loss formula, Wien's law and the rocket equation. Lean
  confirms 141 of them. New are astrophysics, aerospace, oceanography, hydrology, pharmacology, electrical engineering and
  materials science.
- **Kilometres and metres no longer add up** (#266). `a + b` with `a : km` and `b : m` compiled with a warning, and `aporia prove`
  then said PROVEN about a wrong number. Two scales of one dimension are an error now, on both sides of an operator, of a
  comparison, of a declaration and of an `advance`. The conversion is written, `(a to m) + b`, and is exact in the real
  numbers: `v to m/s` of a speed in km/h is `v * 5 / 18`.
- **Numbers with units** (#267): `9.81 m/s^2`, `require d <= 25 m`, `input v : m/s in [0, 50 km/h]`. 37 more units have a name, among
  them kN, kPa, kWh, kHz and keV. `aporia examine` says a speed in km/h back as km/h; it said m/s before.
- **Constants, functions, sums and numbered loops** (#268, #270). `const g = 9.81 m/s^2`, `fn kinetic(m : kg, v : m/s) : J = m * v^2 / 2`,
  `sum(k in 1..10 : 1/k^2)`, `product(...)` and `loop k in 1..n { ... }`. They are written out before anything else reads the
  model, so a proof, its certificate and the statement in Lean are those of the long form.
- **Formulas with cases** (#269): `if income <= 50000 then 0.2 * income else ...`. Only the side that is taken has to have a value, so
  `if x > 0 then ln(x) else 0` is fine everywhere, for the interpreters, the prover, the second checker and Lean. The prover
  cuts its boxes where a condition changes.
- **What people write first** (#271). `0 <= y <= 1` is two rules. `θ` is the name `theta` and `Δt` is `Delta_t`; `≤ ≥ ≠ · × − ² ³ ∞` are read
  as what they are, and `**` as `^`. A letter of another script is refused, because some look like Latin ones. A model may
  have rules about its inputs and no `let`.
- **One message for one mistake, at its place** (#272). Of forty small models written the way a newcomer would, each works now
  or is refused with one message that says what to write: "did you mean `speed`?", "that two numbers are the same is `==`".
  Warnings pointed at line 1 whatever they were about.
- **Lean confirms it** (#242, #243). `aporia prove model.ap --reading real --lean Model.lean` writes the rules as statements in
  Lean with Mathlib, and theorems for the ranges on which they hold or are broken. Lean's kernel decides these with
  [a checker](software/lean/README.md) that is written and proven in Lean. All 104 laws are stated, and 101 are proven, on Lean's own
  three axioms and nothing else.
- **What does a proof rest on?** (#244) The agent's tool `check_proof` builds a module of a Lean project and says what is wrong first:
  a changed statement, a changed definition under it, `sorry`, a foreign axiom, or a calculation that is believed to the compiler.
- **Is it known already?** (#246) `find_theorem` looks for a theorem in the packages of a Lean project, by words and by its statement.
- **Is it the statement that was meant?** (#245) The new command `aporia examine` says a model's rule back in words and with its
  unit, and shows what gives a slip away: a counterexample, an input that makes no difference, a bound that is never reached,
  and where beyond its range the rule stops being true. After a proof, the agent is shown this without asking.
- **A proof that somebody else can check** (#241). `aporia prove model.ap --certificate proof.json` writes the proof down, and
  [`aporia_check.py`](software/checker/README.md) shows every claim again: one file of Python that shares no code with
  APORIA. It accepts the proofs of all 104 laws and refuses certificates that were damaged.
- **A value kept from before a loop stays what it was** (#263). `let before = x`, where `x` is a state, gave the state's *last* value
  when a loop followed. A rule that compared the two was judged on the wrong number. The same held for a `require` before a loop.
- **Differential equations** (#239). In a `flow` block each state gets its rate of change, as in `speed' = -sin(angle)`. The
  interpreters follow it with the classical Runge–Kutta method, and `aporia prove` encloses the solution of the equation
  itself: the period of a pendulum to seven digits, and the error of Euler's method against the equation.
- **A state with a unit is a real number**, also when it begins with `0` and not with `0.0`. `state speed : m/s = 0` could not be
  advanced before.
- **How many solutions an equation has** (#238). The new line `solve x in [lo, hi] : left = right`, with `has 3 solutions` if it is
  not one, is a rule like `require`: `aporia run` samples it and `aporia prove` decides it for every input. Kepler's equation
  in the catalogue is now the equation itself, and no longer only its slope.
- **What the machine calculates is decided much more often** (#237). `aporia prove` follows each rounding error on its own, so
  that errors with opposite signs cancel. Newton's square root, Simpson's rule and the elastic collision were undecided for
  every input as binary64 calculates and are proven now. It also prints a bound of the rounding errors that holds for
  every input.
- **Proofs for every n, however large** (#240). `aporia prove` tries mathematical induction over a loop that runs `n` times:
  Gauss's sum, Nicomachus' theorem, Cassini's identity and Bernoulli's inequality are proven for all whole numbers and not
  only for those of the domain. Whole numbers of any size are calculated exactly in the real-number reading, and the new
  function `mod_pow(a, n, m)` is modular exponentiation: Fermat's little theorem is checked for a prime of 40 digits.
- **Twelve more laws** in the [catalogue](documentation/domains.md): 104 in all.
- **A long whole number is an error and no other number** (#260). `100000000000000000000` in a model was silently read as
  9223372036854775807, and `9007199254740993` as its neighbour. The message says how to write it.
- **Inequalities whose two sides meet are proven** (#236). Bernoulli's, Young's and Samuelson's inequality, the entropy of a
  coin and five other laws needed a small margin before, because both sides are equal somewhere. `aporia prove` now decides
  the sign of a polynomial exactly, by Bernstein polynomials, repeated factors and sums of squares, and says which one it
  was. The arithmetic behind it is in whole numbers and fractions of any size.
- **A new [roadmap](documentation/roadmap.md)**, in ten milestones. Mathematics comes first: proofs that reach further, Lean as
  the judge, from a guess to a theorem, and every field that calculates. Its 23 new items each have an issue with a design,
  and [mathematics and proofs](documentation/mathematics.md) has the tools and the 53 papers behind them.
- **Names instead of codes.** The documentation calls each experiment by what it did; the codes of the frozen files are in
  one table.
- **The agent can prove, too.** The new tool `prove_model` decides the rules of a model for every input, in the sandbox and
  without a network. It counts as passed only when every rule is proven, so a change is not called checked because of a
  proof that was left undecided.
- **A catalogue of laws in 47 fields**, 15 of them in mathematics. The new command `aporia domains` lists
  [92 laws with a proper name](documentation/domains.md), prints one as a model to start from, and proves them for every
  input. Each has an answer that was worked out by hand, and a test compares the two.
- **A quantity written as a number adds to a calculated one** (#235). `let a : m = 2.5` and then `a + x` was refused with
  a message about mixed dimensions on line 1. Metres and seconds are still not added.
- **Powers and remainders of whole numbers** (#234). `2 ^ n` with a whole-number `n` crashed the instrument; it is a real
  number now, because it is a half for n = -1, while `n ^ 2` stays whole. `%` is never negative for whole numbers either,
  as it already was for the others. A pure number raised to any power has no unit, and there is no warning about it.
- **No more false differences on whole-number inputs** (#233). For an input declared `count` the higher-precision path used
  the sampled value without rounding it, so `aporia run` compared two different inputs and reported what it found. One
  small model went from 36 findings to none. One published experiment counted such false alarms on a control;
  [the correction](software/benchmarks/results/README.md#e2-what-the-five-evidence-channels-bought) says which, and why its
  conclusion stands.
- **All units of the SI, and its constants.** The language knew 10 of the 22 units with special names and five of the seven
  base units. All are there now (the degree Celsius is refused with the reason), with a test against the table of the SI
  Brochure. Eleven constants of nature that are exact by definition, such as `speed_of_light` and `planck_constant`,
  can be used by name and [bring their unit](documentation/instrument.md#a-model-looks-like-this).
- **A name that a model declares is never read as a constant** (#232). In a range, a tolerance or a scaling exponent, a
  model's own `e` was silently taken for 2.718281828459045, so its rule was checked against a number that nobody wrote.
  That is an error now, which says why.
- **A rule can be proven for every input.** The new command [`aporia prove`](documentation/instrument.md#proofs-instead-of-samples)
  decides each `require` of a model over its whole domain, by interval arithmetic: proven, proven to be broken, or
  undecided, and where. It reads the model twice, as mathematics and as IEEE 754 binary64 calculates, because a rule can
  be true in one and false in the other. It needs no model server and no solver.
- **What else does the change alter?** (#171, #222) The new tool `try_inputs` calls the original and the changed version of a
  Python function with a thousand inputs made from an example, and shows one input of [each kind of
  difference](documentation/agent-workbench.md#what-else-a-change-alters) to the model, on the screen and in the report. Both versions run
  in the full sandbox with the project's files read-only. When nothing differs, the report says what that is worth, and when
  nobody tried, it says that.
- **macOS and Windows: a view with a read-only workspace.** The self-test of the view expected that every command can write
  where it runs, and refused those that must not. It now holds the system to what was asked, in both directions: where
  the workspace is to be read-only, being able to write there refuses the command.
- **`source_git` works for a project that is reached through a link.** In the full sandbox every query was refused there, and
  so it was for every project below `/var` or `/tmp` on macOS. There the system's own Git answers now, because one from
  Homebrew does not start in that view.
- **A project's own list of what the model must not see** (#220): [`.aporiaignore`](documentation/agent-workbench.md#what-a-project-keeps-to-itself).
  What it names is not copied, inspected or shown. A line that finds nothing is mentioned, and one that is not
  understood stops the session. While it was built, `read_results` turned out to show a JSON file that holds credentials when
  the person had put it into the copy; it refuses now.
- **What the model read** (#172). The report lists [each file the model opened and how much of
  it](documentation/agent-workbench.md#what-the-model-read), counted by the host, and names the changed files that it did not read to the
  end, on the screen as well. `read_file_range` ends with the lines it showed and how many the file has, and no longer tells
  a model that asks for lines past the end that it has seen the whole file.
- **Ideas made of two or three results put together** ([frontier](documentation/frontier.md#put-together)): twelve, each with its
  parts, the nearest thing that exists and the searches made. Six were tried
  ([trials](software/research/combined/README.md)), eight are on the roadmap or done, and four are left out with the reason.
- **Files that hold credentials stay out of the copy** (#179): `.env` and its variants, private keys, key stores and the logins
  of known tools ([the list](documentation/agent-workbench.md#files-that-hold-credentials)). Until now a `.env` was copied
  like any other file, and its text went to the model server when the model read it. Such files are named at the start
  and in the report, and no tool reads, searches or writes them. `--include-file NAME`, for `aporia agent` and `aporia
  sandbox`, puts one back for programs that need it. `aporia sandbox` and `aporia investigate` say what was left out too.
- **Old results that hardly anybody uses** are on [the frontier](documentation/frontier.md#proven-and-hardly-used) too:
  thirteen, each with the nearest thing that exists and the searches made. Seven are on the
  [roadmap](documentation/roadmap.md) (#212 to #218), six are left out with the reason. Twenty-one more papers are in [related
  research](documentation/related-research.md). No behaviour of the program changes.
- **Eight of them were tried** (`software/research/proven`). A solver beside the sweep shows 53 or 54 of 57 hidden
  defects, where the sweep alone shows 43 or 44. Stopping a timing when it looks good
  finds a difference between equal programs in 24% of the sessions, and in 3% with a rule made for looking. A made-up
  solution finds twelve of twelve planted mistakes in a solver. Three did not do what was hoped.
- **What no product was found to do** ([documentation/frontier.md](documentation/frontier.md)): thirteen ideas, most of
  them on paper only, each with the nearest thing that exists, its sources and the searches made, as data in
  `documentation/data/ideas.json`. Eleven are on the [roadmap](documentation/roadmap.md) (#200 to #210), which has a sixth
  milestone, *knowledge that outlives the session*. Two are left out, with the reason. Twenty-nine more papers are in
  [related research](documentation/related-research.md). No behaviour of the program changes.
- **Three of them were tried** (`software/research/frontier`): a short rule describes about half of the changes that alter
  only some results; a grade for the strength of a check says hardly more than the lines it runs; and the map of a
  numerical change is drawn better by a plain method than by the instrument as it is.
- **The name is not ours alone:** `aporia` is taken on PyPI, crates.io and npm ([details](documentation/landscape.md#the-name)).
- **A new roadmap** ([documentation/roadmap.md](documentation/roadmap.md)): milestones in order, each with a line that
  says when it is finished, issues with the design of its items (#171 to #199), and what is left out on purpose. What is finished moved
  to [what works today](documentation/status.md). The [comparison](documentation/landscape.md#feature-by-feature) goes
  feature by feature now. No behaviour of the program changes.
- **Known problem, written down:** a `.env` in the project is copied and can be read by the model, so with a hosted model
  its text leaves the machine (#179). See [limitations](documentation/limitations.md).
- **Two new pages compare APORIA with the others, and say where it is behind.** [The field](documentation/landscape.md)
  has thirty-four tools: agents, sandboxes, record keepers, numerical and reliability tools. [Related
  research](documentation/related-research.md) has papers and eleven datasets. The tables are made from
  `documentation/data/*.json`, where each entry names its source and the day it was read, and a test keeps pages and data
  together. Seven things worth taking became issues #171 to #177.
- **A measurement of what a sweep over many inputs would show** (`software/research/change-sweep`), with the 164 Python
  defects of HumanEvalPack (MIT). Of 57 wrong changes that one documented example does not show, running old and new code
  on up to 1,000 inputs made from that example shows 43 or 44. This is what #171 will be built on.
- **`cargo test` is compared with the original files** (#169). Rust runs tests on several threads and prints them as they
  end, four tests in 17 orders in 40 runs. The host took that for random output and said nothing, or, when the lines were
  short, said "the same output" whatever was in them. Lines that come in another order each time are now compared without
  the order; an order that stays still counts. On a real `cargo test` whose output a change did not alter the host said so
  5 times of 8 before, and 8 of 8 now.
- **The answer to an edit quotes what the project's documentation says about the changed names** (#166), with file and
  line, and the report has the passages too. Twice in the field trial a model turned a `floor` into a `round` for an
  option whose section in the README says "This does not round any numbers", and it never opened the README. At most
  three short passages, each once in a session, and none when the documentation says nothing: on the changes between
  releases of seven real packages, 4 of 73 changed files get one.
- **The report lists the lines of output that a change altered** (#167), and so do the end of a session and its list of
  changes. It said only "other output". In the field trial's last run the one line that shows the change is wrong,
  `0.99 seconds` turned into `1 second`, was in the journal and nowhere a person looks.
- **The agent may delete its own test script after a change without having to test the change again** (#164). In the
  field trial a model fixed the code, tested it, deleted the script, and was refused: "nothing has been run since". One
  run lost its last minutes to that, and its report said "NOT RUN". It now says what was run, and that the script was
  deleted afterwards. After a failure nothing changes, and neither does it for a file of the project.
- **A long session on a local server spends less time reading the same text again** (#163). When a conversation reached
  its limit, a little was cut from its beginning each time something was added, and the server then had to read the rest
  again, 10 to 22 minutes each time on four processor cores. Room is now made in steps of a quarter of the limit. In a
  simulated session of 60 turns that halves the text a server has to read.
- **After a change, a command is also run on the original files, and what differs is shown** (#162), to the model with
  the result and to you in the report: `- 1.09 seconds`, `+ 1.1 seconds`; that the command failed there; or that it did
  the same, so that the run shows no effect of the change. An exit status of 0 cannot say any of this. In the field
  trial a model broke 4,965 inputs, saw one of them in its own output, and called it correct. Only in the full box and
  without a network. `--no-comparison` leaves it out.
- **A reply that goes round in exact rounds is cut after 1 KiB of them** instead of 4 (#161). A live model wrote the same
  call with other digits for 25 minutes on one line. No file of 1 495 that people wrote has such a stretch.
- **A reply that ran out of time is kept.** The record has the start of what the model had written, so a slow reply
  can be told from one that goes round in circles (#160).
- **On macOS, a program that does not exist is reported as not started.** `sandbox-exec` says so with status 71 of its
  own, which was passed on as if the program had run and ended with it.
- **`read_file` and `read_file_range` say how to read on** (#158). A long file was cut at 32 KB with "output
  truncated" and nothing else, so a live model read the same 32 KB three times. They now show whole lines, say which
  ones out of how many, and name the call that shows the next.
- **`aporia sandbox DIR -- PROGRAM` runs one command in the box an investigation uses** (#156): in a copy that is
  removed afterwards, without the network and without a model. It answers "will my tests work in there?".
- **On Linux, a program in the box can end itself with a signal** (#157). It was process 1 of its PID namespace,
  and the kernel drops a signal that process 1 sends itself, so a program that ended by raising one went on and could
  end with status 0. The launcher now stays as process 1, confined like the program and closed to it, and passes on
  the program's status or signal.
- **A reply that never ends is cut off** (#151). A model that falls into a loop used to keep the session waiting until
  its window was full, 31 minutes in one live run. Replies are now read while they are written: one that repeats itself is
  stopped, what was cut off is not run, and the model is told to take smaller steps. A long reply is announced every
  half minute, and a reply that ran out of time says how much of it had come. A server that cannot stream is asked for the
  whole reply, as before.
- **Documentation for somebody who is new here**, with pictures and recordings of real runs: getting started, the whole
  command line, troubleshooting, a glossary and diagrams of how the parts fit. Tests keep links, pictures, flags and the
  crate diagram true. `aporia demo` now says that no model is running and that its replies are a script; it called them
  a recording.
- **A patch no longer undoes what you changed in the meantime.** `aporia agent diff` and `export` compared the
  investigation's copy with the project as it is now, so a line you edited after the run came out as a change of the
  agent's, and with the project moved away every changed file looked new. They now compare with the files that were
  copied, which the record keeps under `originals/` when a tool first changes them; a file that changed in the
  project since is named. `revert_file` uses the same originals. An older record falls back to the project's file
  while its digest still matches, and is refused with status 3 when it does not
  ([#152](https://github.com/bhogesararam23/aporia-engine/issues/152)).
- **The warning about a name that a write took away is no longer given for a name the file only imported**, or for one
  that the using file defines itself. JavaScript's `const { a, b } = ...` is understood.
- **A reply that was cut off no longer ends a session for good (#150).** Its broken tool call stayed in the conversation, and
  llama.cpp's server refuses every request that holds one, also after a resume. The server is now sent valid JSON in
  its place; the record keeps what the model sent. The model is told that the reply was too long.
- **The arguments of old calls count towards the size of a conversation (#149).** In live run 29 they were a
  third of the request: five versions of a script the model had since replaced. The host counted none of it. Long
  arguments of earlier calls are now shortened like old tool output, and what the last turn asked for is cut last.
- **A request that is too long for the model's window is shortened and sent again (#149).** It used to end the session.
  Older tool output is left out of the conversation, never out of the record, and a resume keeps the smaller limit.
  The wording of llama.cpp's own server is recognised too.
- **A failed program that looked one level above the workspace is told so.** A live model imported `../src/x.js` from a
  script in the project's root and needed four runs to see it. When the workspace has the file, the failure now says
  how a script in the root reaches it.
- **A directory that is not there is answered with those that are.** A live model looked for `tests` and `test` in turn,
  four times, in a package that has neither; the answer now names the directories next to the missing one.
- **A script that was written and not run is not evidence (#148).** In live run 28 the model's plan named no program, so
  it was never offered `run_command`, and it reported what its script "shows" without running it. A session that
  allows a program now offers it after such a plan and asks the person when it is called. A finding that cites only
  what the agent wrote itself is marked in the report ("CITES ONLY THE AGENT'S OWN CHANGE"), an experiment cannot be
  finished on it, and an investigation with a change nobody ran does not close without saying so.
- **The host no longer calls an existing file missing (#147).** Two answers of the form "`x.js` is not a directory"
  counted as "`x.js` does not exist", and the model was then refused when it tried to read the file.
- **A text search can name one file.** The agent's `search_text` took only directories, and a live model that asked for
  one file was told that it "is not a directory", four times.
- **`--expose-ro` refuses a directory that contains your home directory.** It refused the home itself, and `/home`
  passed.
- **A recorded result that was corrected by hand is pointed out (#139).** When an edited JSON file has exactly the names
  a program printed in the same session, and other values than any run printed, the host's verdict on the changes names
  them, with the run to compare. It is a note and refuses nothing. In live run 26 the model changed one of two
  numbers in a stored baseline that way.
- **Long output keeps its end (#145).** The model was shown the first 2,000 bytes a failing command wrote to stderr,
  and stdout only when stderr was empty. For a Rust crate with a few dependencies that was a list of `Compiling`
  lines and no word of the failing tests. A failure now carries both streams, each with its beginning and its end
  and the number of bytes missing between them, and so does a command that ran out of time.
- **A project runs with its own dependencies (#140).** Its programs saw the packages of the machine, or none: a
  Node.js project failed on its first `require`, a Rust one could not resolve a crate, and a Python suite passed
  against another version than the project's. Programs now get the project's virtual environment, a copy of its
  `node_modules`, and the crates and Go modules already downloaded, all without writing to yours. What is found is
  said at the start and with the approval. A package installed with `pip install -e .` is imported from the
  workspace, so the change is what is tested. Toolchains installed by `nvm`, `pyenv`, `uv` and the like now start.
  `--no-dependencies` turns it off.
- **The plan approval said programs see your home directory when they did not.** Inside the private view the home
  is always an empty one, and it now says so.
- **A symbolic link no longer stops a session (#141).** One that stays inside the project is a link in the copy, and
  a change through it is refused with the name of the real file. One that leaves the project is still never
  followed. It is left out and named at the start, to the model and in the report, and so is a file over the size
  limit, which also used to end the session. Any directory with a `pyvenv.cfg` counts as a virtual environment.
- **A source directory called `target` or `venv` is copied (#142).** It was skipped by its name alone. `target` is
  now build output only beside a manifest that produces one, or when it carries a cache marker.
- **A program may use every core, and a slow test suite may finish (#143).** The CPU limit of a command was its
  timeout, whatever the number of cores, so four busy threads were killed after 15 of their 60 seconds. It now
  counts the cores. A command may ask for up to thirty minutes (was five) and never gets more than the session
  has left; one that runs out of time is told how much it could have asked for.
- **An investigation has 80 turns, 160 tool calls and two hours unless told otherwise** (was 32, 64 and ten
  minutes). Both blind live runs needed 37 to 40 turns and 35 to 85 minutes.
- **`aporia doctor` says whether a machine is ready, by trying (#137).** It runs each toolchain it finds inside the
  same private view a plan's programs get, finds model servers on this machine, lists a server's models, and asks
  the chosen one for a tool call: a server that chats and never calls a tool looks healthy and gets nowhere.
- **`aporia demo` runs a complete investigation with nothing but the binary** and Python or Node.js: a recorded
  model, and everything else for real. The project and its transcript are built in.
- **The host's verdict on a change is one line.** A line break in a command the model ran could add a line below
  `checked by the host:`, at the export approval too. It is now shown as `\n`.
- **Binaries are built for Linux (x86-64, arm64), macOS (Apple silicon) and Windows**, each unpacked elsewhere and
  used before it is kept; a version tag puts them in a draft release. The README begins with installing and
  using, and the instrument has a page of its own.
- `.aporia/`, the default work directory, ignores itself in git: records hold copies of the project.
- **A session goes on by itself (#137).** At a terminal it stopped after every model turn until a line was typed,
  so a 37-turn investigation took 37 presses. Now it stops for approvals only; a message or a `/command` typed
  meanwhile is taken before the next turn, `--step` brings the old pace back, and a pipe still answers line by
  line. An empty line, a slip or a `/command` at the approval question is no longer a refusal that ends the
  investigation, and closing the terminal there leaves the question open for a resume.
- **A plan can be sent back.** At the approval, anything longer than yes or no returns the plan to the model with
  those words, and the revised plan is asked about in its turn.
- **A plan could forge the approval prompt.** A line break in a task title could add a `scope:` line and an escape
  sequence could conceal the real one. Everything a model or a project wrote is now printed as one line with
  control, bidirectional and zero-width characters spelled out, in `agent` and in `investigate`.
- **Records have names.** `agent report`, `status`, `diff`, `export` and `resume` take an id from `agent list` or
  `latest`, not only a path; the first three take the newest when none is given. `agent diff` and `/diff` show
  what was changed before anything is exported, and a session ends with its findings and the commands to run next.
- **A wrong command line is answered in two lines**, with the flag or command that was probably meant, where it
  used to be followed by sixty lines of usage. `aporia agent --help` is grouped by what the flags are for.
- **`APORIA_PROVIDER`, `APORIA_MODEL` and `APORIA_API_KEY_ENV`** stand in for the flags when `--provider` is not
  given. With `--provider`, none of them is read: a key meant for one endpoint does not reach another.
- **A model cannot close over a change its own record contradicts (#87).** The first live model to change a
  project broke an import, was shown the `ImportError`, and closed with "the experiment output confirms
  proper convergence"; the host accepted it. The host now keeps what was run since the last change. `finish`
  is refused once while that is failing, or while nothing has run, with the failure's own words; after
  that it closes only if `unresolved` says something, so an honest "I could not fix it" stays possible. The
  report, `investigation.json` and the end of the run state the host's verdict before the model's summary:
  `FAILING`, `NOT RUN`, `TEST NOT RUN` (what ran
  was clean, and a test file that was changed was not among it: a 30B model fixed the rule correctly, added a
  test that raises a `NameError`, and closed without running it), no net change, or "exited 0 the last time it ran" (an exit status, and worded as
  one). A completed investigation whose change is failing exits 1.
- **The verdict is shown wherever a person decides about a change:** `aporia agent report` (derived from the
  journal, so records made before this are judged too), `aporia agent export` before it asks, and the approval
  of an export the model proposed.
- **A session whose replies never hold a tool call ends after six of them and says what came back.** A model
  server's generic chat format returned every call as the text `functions.list_files:`, and the session spent
  its whole budget repeating that a call was expected. The reason names the server's chat format as the
  likely cause.
- **The quantity check accepts a rounded reading and speaks once.** It flagged `-0.4998` and `-0.5` as absent from
  evidence that says `-0.4998372395833333`, and asked for "a corrected finding" each time, so a competent model
  recorded the same finding five times. A number written with fewer decimals than the evidence is now a
  reading of it (same sign, never a rounding to zero), each quantity is mentioned once, and the message says
  the finding stands.
- **An investigation the provider failed can be resumed.** A provider that stopped answering ended the session as
  `failed` and sealed its record, and a sealed record could not be reopened: a 97-minute run was lost to one
  slow reply. `aporia agent resume` now verifies such a record against its seal, reopens it and goes on; the
  journal keeps the failure and the resume. A record that concluded (completed, refused, cancelled, out of
  budget) is still history. The failure message says how to continue.
- **A second blind live run (#87).** Run 26 found, fixed and measured the defect of the Node.js demonstration in a
  terminal session with one approval, across a killed server and a resume. It also typed a new number into a
  recorded result, which the host did not notice.
- **A live model found a defect, fixed it and measured the fix (#87).** Run 25: Qwen3-30B-A3B at 2 bits on a
  local llama.cpp server, on a project that does not say what is wrong. One run on one project, committed with
  its workspace (`documentation/evidence/live-model/qwen3-30b-run25`).
- **The demonstration projects no longer tell the agent their defect (#136).** Their READMEs, comments and an
  enclosed transcript named the faulty line and the remedy, so no live run could show a model *finding* it. The
  answers and the scripted transcripts now live beside the projects (`software/examples/README.md`,
  `examples/transcripts/`), and a test keeps them out. In the Python project the stated "correct" errors were
  wrong and `observed_order` was a ratio, not an order; both are fixed.
- **A finished experiment whose result cites nothing is told where the id goes** and which runs it could mean.
- **`list_files` with an empty path lists the workspace root.**
- **The Python demonstration's own test suite passes as committed (#134).** One of its tests checked a guard the
  rule does not have, so it failed before anyone touched it, and an agent that fixed the rule and ran the
  suite was told it had failed. Found by a live model doing exactly that. Each demonstration's suite is now run.
- **`edit_file`: replace one exact passage and leave the rest alone.** `write_file` replaces a whole file, so
  a model that wanted to change one line had to reproduce all of it from memory. The passage must occur
  once; if it differs from the file only in spacing the refusal quotes the file's own lines; CRLF files keep
  their endings. `write_file` says in its description that what is left out is gone.
- **A write that takes away a name something still uses says so at once**, with where it is used (top-level
  names in Python, JavaScript/TypeScript and Rust; advice from a scan, never a refusal). The result of a
  write is now a unified diff against the text it replaced, not a line-by-line comparison by position.
- **A plan deadline: a model that only looks is left with the plan's own tools (#87).** After a third of
  the turn budget (at least six turns) with no `propose_plan` or `revise_plan` attempted, every tool except
  `propose_plan`, `revise_plan`, `record_finding`, `propose_experiment` and `finish` is left out of
  the request, once told why (`Planning notice:`); any attempt, even a refused one, returns the tools and restarts the count, so a model that sends one empty plan and goes back to reading is forced again after another stretch. A call to a tool the request left out is refused and not run (`is not offered this turn`), because a server that does not build a grammar from the tool list can still be sent one, and the same now holds for the tool withheld for a repeated-call stall. A
  repeated-tool check could not see a model that alternates two tools, which a 4B and a 30B both did for
  their whole budget. A pure function of the conversation, so a resume agrees. **With it, run 15 was the
  first live-model run to get a plan approved**, run a program in the sandbox and change the workspace
  (committed: `documentation/evidence/live-model/qwen3-4b-run15`); its change broke the experiment, so it is
  not a verified fix and #87 stays open.
- **Two more hints a live model needed.** A refused read of a result file says that a command's output is in
  that `run_command` call's own result and is not saved under its name (the model asked for
  `experiment.py.output`), and a provider error that says the request overflowed the model's window now
  names `--context-limit-kb` and what it does not bound (the system prompt and the tool definitions).
- **The plan schema no longer carries `maxLength` or `maxItems`.** llama.cpp compiles a tool's schema into a
  grammar and expands `maxLength: 4096` into nested repetition past its recursion limit; the server
  aborted. The parsers enforce every bound (a review found that five lists had lost theirs with `maxItems`; they are capped again, tested), and a test keeps the schema free of them.
- **`aporia agent --allow-host`: a program gets named hosts, not the whole network (Linux and macOS, #86).**
  `--allow-host crates.io` (repeatable; `*.host` for subdomains, `host:8443`; `--allow-private-addresses` to
  let a name resolve to a private address) gives a plan's programs those hosts and nothing else. The view
  keeps its empty network namespace; the one way out is `127.0.0.1:3128`, relayed by the launcher to a
  `CONNECT` proxy in the host that judges the name before resolving it, resolves it itself and refuses
  loopback, private, link-local (cloud metadata) and shared-space addresses. A program that ignores
  `HTTPS_PROXY` has no network at all. Behind a host proxy the filter chains through `HTTPS_PROXY`, with
  its credentials in the host process only. Each result reports the rules, the connections allowed and
  denied, and the denied hosts. Exclusive with `--allow-network` and `--ask-network`; on macOS the Seatbelt
  profile has one network rule, for the proxy's loopback port (measured on a macOS runner); refused by name
  on Windows. Tested from inside the view and, once by hand, with a real HTTPS client against the
  internet (200 for the listed host, 403 for another). See decision D10.
- **Host presets, and a failure that names the host the list refused.** `--allow-host @rust` (also
  `@python`, `@node`, `@go`, and in a plan's `network_hosts`) stands for the hosts of that toolchain's
  default registry; each was measured with the real toolchain fetching a real package (cargo, pip, npm and
  go, `aporia-cli/tests/real_network.rs`), working with exactly those hosts and failing, naming the missing
  one, without any one of them. The record keeps the hosts, not the name. The proxy variables now include
  `npm_config_https_proxy`, `CARGO_HTTP_PROXY` and `PIP_PROXY`, and `NO_PROXY` is `aporia.invalid` instead of
  empty (npm read an empty entry as every host and skipped the proxy). A command that fails because the
  allow-list refused a host says so in the failure the model reads.
- **`propose_plan` and `revise_plan` carry a complete argument schema.** Their schema said only that a gap,
  a task and the scope were objects, so a model had to guess the field names; two different models
  (Qwen3-4B and Qwen3-30B-A3B) guessed `description` for a gap in their first plan, and a server that builds a
  grammar from the schema (llama.cpp does for tool calls) could not have refused it. The schema now names
  every field with its type, bounds and, for a gap's priority, the four values; a test holds its property
  names to the lists the parsers read. An unknown field in any tool call now answers with the fields the
  object takes, and is reported before a missing one. Whether this lets a small model get a plan approved
  is not yet measured (#87).
- **A plan can ask for named hosts instead of the whole network.** Under `--ask-network` a plan's scope may
  carry `network_hosts` (the `--allow-host` grammar) instead of `allow_network: true`; the model is told to
  prefer it, a rule the grammar refuses is sent back with the reason, and both together are refused. The
  approval prompt prints the hosts; a revision that adds a host the approved list does not already cover
  is a scope expansion and is asked again (a wildcard covers what is under it, not its apex). The scope
  record gains `network_hosts` only when asked for.
- **Windows: an AppContainer filesystem and network boundary, probed from inside (#86, #122).** Each
  command on Windows now gets an AppContainer profile granted only the exposed paths (the host's access lists
  are edited for the command's lifetime and restored afterwards), no network capability (loopback
  included), and a launcher that passes it only its three standard handles; the job object stays around
  it. Before the command runs the launcher starts itself in the container and tries to read and write
  outside the view, list the real profile directory, reach a non-loopback address and the host's loopback,
  and use a leaked handle; a container that fails its own probe refuses the command, or runs it
  `degraded` by permission. Seven protections are reported per command: `appcontainer_token`,
  `appcontainer_filesystem`, `appcontainer_network`, `inherited_handles`, `job_limits`,
  `process_tree_kill`, `environment`. Measured natively on `windows-latest`. **Limit found by that
  measurement:** a program that opens the NUL device for a child's input (cargo starting rustc) is refused
  inside the container, so the container is built only in the strict mode; with
  `--allow-degraded-sandbox` a Windows command runs unboxed, as before, and the record says why. The
  Python, Node.js and Rust demonstrations still pass that flag on Windows.
- **The agent against a real model (#87, partly): eight runs, one committed record, and what they fixed.**
  Run against Qwen3-4B-Instruct on a local `llama-cpp-python` server. Fixed because of it: an assistant
  message that only calls tools is sent with an empty-string content, not `null`, which a strict server
  refused with a 422 (#128); a failed file read says paths are relative to the workspace and names the file
  that was probably meant; reading past the end of a file is an empty page, not an error; a path reported
  missing twice is refused whatever else changes; six turns of one tool earn a progress notice and eight
  withhold the tool until the model does something else; an unknown field in a tool call lists the fields the
  object takes; the objective prompt no longer hands the model the user's project path; and
  `aporia agent --context-limit-kb N` bounds the conversation for a small local window (recorded in
  `session.started` only when set). **No run got a plan approved, so #87 stays open**; the report is
  `documentation/live-model.md` and the record verifies with `aporia agent report`.
- **A finding's quantities are checked against the evidence it cites (#129).** The host keeps the full text
  of each tool result in memory (the journal has it; a resume rebuilds it; it is not part of
  `investigation.json`), and `record_finding` compares the finding's significant numbers (a fraction or
  exponent, a sign, or three or more digits) with the cited evidence and the objective. Any found in none of
  them is recorded with the finding as `unverified_quantities`, shown in the report as `NOT FOUND IN THE
  CITED EVIDENCE`, and told to the model once. A flag, not a refusal: a derived number is legitimate. Over
  the committed real-model record it flags nothing (that model's `-0.5` is in the README it read, which an
  earlier draft of the live-model report wrongly called invented).
- **Faster, with the numbers: `bench verify` ×2.0 to ×2.5, the loop-heavy evaluator ×1.2.** The interpreter
  no longer allocates per block execution and the verification lattice is walked on every core with the
  results in index order (`APORIA_THREADS` sets the count; output identical for every count). A digest of
  every output bit over the corpus lattice now pins the evaluator, and `documentation/performance.md` is
  the profile and what it decided: hand-written assembly was measured against compiler output
  (`software/microbenchmarks/asm-kernel`) and has no advantage (0.78× to 1.02×), so none is admitted.
- **A C++ example program, and what it measures about native code.** `software/examples/cpp-solver` is an
  external program in C++17 (standard library only) that speaks the line protocol, with the model it
  answers. Built with and without fused multiply-add it gives different answers and opposite verdicts on the
  same model (the instrument reports `SUSPICIOUS` for the fused build and nothing for the strict one, and
  says that its numerical and differential channels did not run), and each build is bit-identical to
  Rust's own two-rounding and one-rounding forms. A native program that dies by SIGSEGV is reported, not
  hung on; a program that honours the user's locale writes a decimal comma unless it pins `LC_NUMERIC`,
  which the tests show by building the variant without the pin. Tested wherever a C++ compiler runs
  (not Windows).
- **Windows commands start faster.** The probe that runs inside the container before each command no longer
  waits three seconds for each network question: a refusal is immediate or silent and a reachable
  listener answers in milliseconds. Measured on the Windows runner by the same boundary tests: 17 commands
  took 56 s one at a time before and 13.7 s after (17 s and 5.4 s in parallel). Nothing about what is
  checked changed.
- **A weekly RustSec advisory check (`.github/workflows/audit.yml`).** `cargo audit --deny warnings` runs
  when the lockfile changes and every Monday, in its own workflow so the schedule does not re-run the build
  matrix. It found nothing when added (51 dependencies, 1641 advisories). Dependabot keeps versions moving;
  this is what notices an advisory against one nobody touched.
- **`aporia-hardening` compiles for aarch64 musl, and musl, FreeBSD and Windows ARM64 are type-checked in CI
  (#126; the DSL lexer no longer panics on a backslash before a multi-byte character, #124).** `libc` has no `SYS_kexec_file_load` there, so the crate did not build; the call number is now
  supplied (294) where it is missing and a test on the aarch64 runner checks it against `libc` elsewhere.
  The new job is a type-check only: nothing is claimed to work on those targets, and `aporia-agent` and
  `aporia-cli` are not built on musl or FreeBSD because `native-tls` needs the target's OpenSSL.
- **`aporia agent --ask-network`: the plan asks for the network and a person decides.** A plan may set
  `scope.allow_network` when the project needs the host's network (to fetch dependencies, say). It is
  granted to the plan's programs only if the session was started with `--ask-network` (a ceiling that
  grants nothing by itself) and the plan is approved; a plan that does not ask gets none, a plan that asks
  in a session without the flag is refused naming the flag, and a revision that newly asks is a scope
  expansion put to the person again. `--allow-network` (every program, from the start) is unchanged and
  excludes it; `investigate` refuses the flag. The grant is still the host's whole network.
- **Windows: access a killed host left granted is revoked by the next command (#86, #123).** Each view
  journals what it is about to grant (the container's name and SID, then each path) in the user's temporary
  directory and removes the journal after revoking; the next view sweeps the journals of processes that
  have ended, revoking each entry and deleting the profile. Measured natively, along with: the
  `internetClient` grant (a container granted the network reached a public address the host could reach),
  a child of the command being inside the same view, and every spelling of the NUL device being refused
  for reading and writing inside the container.
- **Every command's isolation is reported protection by protection, as `enforced`, `unsupported`,
  `degraded` or `refused` (#86).** The structured result gained `protections`, an array of
  `{name, state, detail}` (eleven names on Linux, six on macOS, one per mechanism: namespaces, mounts,
  capabilities, `no_new_privs`, network, Landlock, seccomp, descriptors, rlimits, process-tree kill and
  cgroup on Linux), and the text line ends `protections: N enforced, …`. A protection is `enforced` only
  when the command's own process measured its effect; a view that was never built labels every protection
  `degraded` or `refused`, never `enforced`.
- **Descriptors the host left open no longer reach the program (#86).** A real defect found by test: a
  descriptor above 2 that the host held open when it started a command was inherited by the program, and
  a descriptor is a capability a path check cannot see. The launcher closes them first, before it does
  anything else, and the program counts its own (`inherited_descriptors=0`) and the launch fails if it is
  not zero.
- **`--seccomp-profile allowlist`, a default-deny system-call filter measured against real toolchains
  (#86).** 215 calls (251 on x86-64, including 36 legacy ones aarch64 never had) that `cargo build`,
  `cargo test`, `rustc`, `node` (and `node --test`), `python3`, `git` and `cc` were observed to make under
  `strace -f`; everything else answers `ENOSYS`, so a program that probes a newer call falls back. The
  denylist stays the default. Both check the architecture first (x86-64 and aarch64; x32 is killed; any other
  is `unsupported`). The three demonstrations pass under the allowlist in CI. (An earlier commit message
  says 263 calls; that figure was wrong and this is the measured one.)
- **`--require-hardening` on `agent` and `investigate`** refuses to run a program unless both Landlock and
  seccomp were applied (it was the library-level `IsolationPolicy::require_hardening()` only), and
  `--allow-degraded-sandbox` contradicts it. Landlock now negotiates its ABI explicitly (rights by ABI:
  `REFER` from 2, `TRUNCATE` from 3, device `ioctl` from 5, abstract-socket and signal scopes from 6) and
  is tested at every ceiling from 1 to 7; `/proc` writes and `/tmp` writes are measured from inside.
- **A cgroup v2 around the whole process tree, where one is delegated (#86).** `memory.max`, `pids.max`
  (and `memory.swap.max=0`, `memory.oom.group=1` where the kernel allows), joined by the launcher before it
  creates any namespace, read back, and killed with `cgroup.kill`; `cgroup_*` facts record the kernel's own
  counters. Where no subtree is delegated the report says `cgroup_status=unsupported: <why>` and the
  `setrlimit` limits are what bind. The CI steps create a delegated subtree for an unprivileged user and
  require it.
- **A macOS Seatbelt view (#86).** A deny-by-default profile with no network rule unless granted, probed
  by `sandbox-exec` running the launcher before the command: the probe tries to read a canary outside the
  view and the real home, write outside the workspace and connect to a host loopback listener, and the
  view is `enforced` only if every attempt was refused. It was written and type-checked without a Mac;
  it runs only on the macOS CI runner.
- **A Windows job object around every command (#86).** The command starts suspended, joins a job
  (kill on close, no breakaway, tree-wide committed-memory and process limits, UI restrictions) and is then
  resumed; a timeout or cancel terminates the job instead of `taskkill`, so a detached worker no longer
  survives, and the report is read back from the kernel. A job restricts neither files nor network:
  Windows still refuses to run a program unless `--allow-degraded-sandbox`, and the report says what the job
  does and what it does not. AppContainer is not implemented. The default limits there leave out the ones
  a job cannot carry (`file_bytes`, `open_files`) and the summed CPU limit that would stop a parallel
  build before its deadline.
- **A Rust project's toolchain is found wherever the `cargo` and `rustup` proxies are installed (#86).** The
  rustup home was exposed only when `cargo` sat in the cargo home's own `bin`; a package manager's prefix
  (Homebrew's, on the macOS runner) got a private `HOME` with no toolchain and tried to download one. Found by
  running the Rust demonstration natively on macOS; the sandbox now exposes the rustup home when a proxy is
  found in any exposed `PATH` directory.
- **Adversarial tests added for exhaustion and the kernel's interfaces:** a full private `/tmp` stops at its
  cap; sysrq, `core_pattern`, `drop_caches`, `modprobe`, `binfmt_misc`, `uevent_helper` and the cgroup root
  cannot be opened for writing; `/dev/mem`, `/proc/kcore` and the kernel log cannot be read; `/sys` is absent
  and `/proc/1/root` is the view's root.
- **CI** runs the suite on `ubuntu-24.04-arm` as well (aarch64), runs the three demonstrations under the
  allowlist, and runs the cgroup tests as an unprivileged user on a delegated subtree.
- **The Linux view now also carries a Landlock ruleset and a seccomp system-call filter, both measured from
  inside and reported (#86).** After capabilities are dropped, the launcher restricts the filesystem with a
  Landlock ruleset built from the same paths the mounts expose (so the kernel's access check restates the
  view; `/proc` becomes read-only; the directories *above* an exposure can be walked through but no longer
  listed), then installs a classic-BPF **denylist**: mounting and the new mount API, `setns`, nested user
  namespaces (`unshare` and `clone` with `CLONE_NEWUSER`; `clone3` is answered `ENOSYS` so libc falls back to
  the `clone` that can be inspected), `bpf`, `perf_event_open`, `userfaultfd`, `io_uring`, keyrings, module
  loading, cross-process memory access, clock and hostname changes. A foreign or x32 system-call ABI kills the
  process. On a kernel with Landlock ABI 6 the ruleset also stops the command connecting to an abstract Unix
  socket created outside it, which closes the gap that remained when the host's network is granted. What
  was applied is read back (the kernel's own seccomp counters, a refused listing of `/`, a refused connection
  to a socket created before the restriction) and the launch fails if it disagrees. **A kernel or
  architecture without a layer** gets `…_status=unsupported: <why>` in the report and a matching entry in
  `not_enforced`, and the command still runs; `IsolationPolicy::require_hardening()` (launcher
  `--require-hardening`) refuses instead. A layer that exists but fails to apply always refuses. Still true,
  and stated in every record: a denylist is not an allowlist (anything it does not name, `ptrace` and the
  socket interface among it, reaches the kernel). The code is a new crate, `aporia-hardening`, the only one
  allowed `unsafe`; it depends only on `libc`.
- **The programs the agent runs are now confined by a kernel-enforced private view on Linux, measured and
  reported on every command (#86).** Resource limits bound how much a command can use; this bounds what it
  can see and reach. The launcher builds a private root (workspace writable; system and toolchain
  directories read-only; a private `HOME` and `/tmp`; no network; every capability dropped; its own PID
  namespace) out of unprivileged user namespaces and `rustix`'s safe wrappers, checks the result from the
  inside (process 1, no capabilities, `no_new_privs`, read-only root, only `lo`) and starts the command only
  if the checks pass. `run_command`, `instrument_run`, the host's `git` calls and `aporia investigate` all use
  it. **Where it cannot be built the command is not run** (macOS, Windows, a kernel or host policy that
  refuses unprivileged user namespaces): the old behaviour, resource limits only, now requires
  `--allow-degraded-sandbox` and every result is labelled `DEGRADED`. New flags: `--allow-network` (the
  host's network for project programs, session-wide and recorded), `--expose-ro DIR` (a read-only
  directory, refused for `/`, the home directory and credential directories) and
  `--allow-degraded-sandbox`. Not done, and stated in every record: a system-call denylist rather than an
  allowlist (see the entry above), per-process rather than per-tree limits, exposed paths are readable, no
  macOS or Windows view.
  **Upgrade note:** an existing workflow that ran programs unisolated on macOS or Windows must add
  `--allow-degraded-sandbox`; on Linux a toolchain that kept state in `~/.cargo` or `~/.cache` now sees
  an empty private home, and a project that needs the network or a package cache must be given it
  explicitly.
- `aporia investigate` is now documented as a compatibility command; `aporia agent` is the product (see
  `documentation/agent-workflow.md`). It keeps its behaviour and takes the same isolation flags.
- `aporia bench verify` no longer depends on where a grid point lands (#107): a lattice point exactly on a
  closed declared edge (`granular/semantic_step` at `duty = 0.58` on grids 51 and 101, the band entries on
  grid 101) is reported and counted neither for nor against the declaration, and a curved entry
  (`ode/euler_decay_2d`, grids 79 and up) is judged by its 90% rule alone, not also by naming the first
  failing point between its boxes. No entry, corpus identity or published result changed; the gate now
  passes on every grid from 20 to 130 and CI runs it on 33, 40, 41, 51, 64, 79 and 101.
- On Windows the allowlist gained `ProgramData` and nothing else, and a native `cargo` build links inside
  the sandbox again (#118). It was measured: Rust finds the MSVC linker through Visual Studio's registry
  under `%ProgramData%`; without it, on a machine with Git for Windows, Git's own `link` ran in place of
  `link.exe`. `USERPROFILE`, `APPDATA` and the Visual Studio/SDK variables remain withheld.
- A third offline demonstration, `software/examples/agent-demo-rust/`: a Rust crate whose even-window median is
  wrong while its tests pass, investigated with `cargo test` and a `cargo run --example` check inside the
  sandbox. Its test starts the real binary, so it is also the first end-to-end run of a real build under the
  sandbox's resource limits (#86): they were applied and the build fit inside them.
- Commands the agent runs for the project now run under kernel resource limits on Unix: CPU time per process,
  one file's size and, on Linux, memory and the number of tasks (#86). A launcher (the `aporia` binary's hidden
  `__sandbox-launch` mode) applies them with `setrlimit` before the command starts, so a busy loop, an
  unbounded allocation, a runaway write or a thread bomb is stopped by the kernel and not only by the wall-clock
  timeout. Every `exec` result records the limits requested, whether they were applied and what is known not to
  be enforced (the task limit against a superuser, a limit the platform cannot apply, Windows). Network isolation and a narrower filesystem
  view were not part of that change; they are the isolation entry above.
- The `limits` an `exec` ran under are now in the journal, not only in the result handed to the model: the journal
  keeps a result's text, so a successful result's text carries a `limits:` line and a failure's carries
  `[limits: …]` when a limit was not applied or is what ended the command (#86; #115 had put them only in the
  structured result).
- The agent's experiment backlog is ranked by more than the model's priority label: within a priority, work
  that can start comes before work that is `blocked` or waits on another unfinished experiment, then the one
  citing more distinct evidence, then the earlier id. Ids were compared as text, so `X10` was listed before
  `X2`; they are now compared as numbers. `estimated_cost` is free text and is not ranked on.
- The HTTPS provider honours `https_proxy` / `HTTPS_PROXY` and `no_proxy` / `NO_PROXY`: it opens an HTTP `CONNECT`
  tunnel and does the TLS handshake inside it, with the same single deadline. Loopback is never proxied, proxy
  credentials are sent only in `Proxy-Authorization` and appear in no error, label or record, and a refused
  tunnel is reported as the proxy's answer and not retried (#84).
- `aporia run` samples the numerical and differential channels by default (every 11th point) and has
  `--numerical-every N` / `--differential-every N`; the summary lists what each channel did and the
  verdict names the channels that did not run (#39). A model that is wrong by the same amount
  everywhere is now `SUSPICIOUS` with the reference path on.
- An evaluation cut off at the interpreter's step budget is reported as a finding and counted in the
  summary instead of being read as a result; `aporia run` exits `1` for it (#40).
- A rule that fails on its own bound is now a violation: `require vout < 4` at `vout = 4` was reported
  clean, because the distance to the bound is exactly zero and a zero-magnitude finding was dropped. It
  is reported at one rounding step (`f64::EPSILON`) and the rule's own comparison decides whether it
  fired, so `<=` and `>=` are unchanged. This changes what a campaign can find when it evaluates a
  point exactly on a bound (the `discrete/scheme_branch` and `ode/euler_decay_2d` ladder archives
  differ in their findings); results already published were measured before it and are not rewritten
  (#80).
- `aporia bench verify` and `bench audit` no longer evaluate a point past an axis's upper edge: the last
  grid point is the edge itself (`lo + step * (n - 1)` could land an ulp beyond it, which made the
  `aerospace/projectile_clean` control report a violation at `a = pi/2` on some grids). The documented
  gate `bench verify --grid 40` passes, and a test now checks grids 33, 40, 41 and 64 (#80). Two
  entries still disagree with direct evaluation on other grids (`granular/semantic_step` at 51 and 101,
  `ode/euler_decay_2d` on some grids from 79 points up); they are recorded in `limitations.md`.
- `aporia agent report` and `investigate report` no longer print the model's closing summary as if the
  host had recorded it. The report opens with a `What the host recorded` count (tool calls, findings,
  backlog items, approvals, artefacts, changed files); the `Delivery` section is headed as the model's
  own closing summary, says the host did not verify it, quotes it, and names any path in it that is
  not a recorded artefact or change. A summary that claimed an instrument run and an archive after a
  session in which nothing ran used to read as a result (#81).
- Altering, truncating, emptying or deleting `sandbox.json` (the baseline the record's "the original was
  not changed" and the export diff rest on) or `inspection.json` (the facts plans and findings cite) is
  now an integrity failure, exit `5`, from `agent report` and `investigate report`; both were accepted
  before. Records written earlier still verify and are reported as not covering those files (#82).
- `aporia agent` and `aporia investigate`:
  - both commands and `agent resume` now share one flag parser (`aporia-cli/src/flags.rs`) (#37); as a
    result `agent` range-checks `--max-turns` (1–1000), `--max-tool-calls` (1–10000) and `--timeout`
    (1 ms–24 h) exactly as `investigate` always did, and refuses a value outside them with a usage error
    instead of starting;
  - a provider request is bounded by one deadline across DNS, connect, TLS handshake, request and
    retries, and `--provider-timeout MS` sets it (#22);
  - `agent export` refuses a destination that is a link or an existing file unless `--force` is given
    (#30);
  - `agent report` prints what it verified, and the derived `report.md` and `investigation.json` are
    verified against the manifest, and it cross-checks the files the edit tools changed against the
    digests the journal recorded, naming any that differ (informational: a command may have changed
    them since) (#31);
  - a timeout, a cancel and a normal exit end the command's whole process group (#25);
  - children receive one minimal environment (`aporia_sandbox::minimal_environment()`) on every
    execution path, and credential-shaped names are read as words, including the `GIT_CONFIG_*` family
    (#10, #27);
  - `aporia agent --private-home` runs every program the agent starts with an empty `HOME` inside the
    investigation record instead of the user's; it is opt-in, a resume keeps it, and the plan approval
    now lists the variable names a program inherits and whose `HOME` it gets (#27);
  - the sandbox copy skips a link named like an ignored directory instead of aborting (#23);
  - the provider's own error is kept when a session fails, chunked responses are decoded, errors are
    classified by status first, and a provider error body is cut on a character boundary instead of
    panicking (#19, #20, #21).
- Command line: the bare word `help` is a help request only when it stands alone (#17); a non-Unicode
  argument is a usage error, exit `2`, instead of a panic (#16); a closed standard output ends the
  command quietly, exit `0` for a broken pipe and `13` for a real write error (#15).
- The parser bounds expression and loop nesting (128) and the rendered diagnostics (#14, #52).
- A `truth.json` without a `method` is refused, naming the field, instead of being read as `"analytic"`,
  and an archive manifest whose calibration scale is not a number is refused, naming the channel, instead
  of reading as `0.0`; every committed entry and archive already satisfies both (#88).
- A flat chain of operators is no longer counted as nesting: `x + x + ... + x` with more than 128 terms
  compiled to "this nests deeper than 128 levels", although it is not nested. Parentheses, calls,
  unary operators, powers and loops are still bounded at 128 levels; a chain of one operator may run to
  10,000 operators (`aporia_dsl::parser::MAX_CHAIN`) and past that says it chains too many. The
  lowering, the constant folder, the unit resolver and the destructor follow the left edge of a chain in
  a loop, so its length costs memory and not stack, and the instructions emitted are unchanged (#83).
- `aporia replay`, `report` and `compare` verify every archive file against the manifest before parsing
  it, and name an unlisted or altered file as an integrity failure, exit `5`, not an input error (#28,
  #29).
- `write_file` uses a unique exclusive temporary name (#26).
- `aporia replay` treats any NaN as equal to any other NaN: the sign and payload of an invalid operation's NaN differ between x86 and Arm, and an archive written on one used to fail to replay on the other. Everything else is still compared bit for bit, and the `nan`/`invalid_domain` flags exactly.
- CI (`.github/workflows/ci.yml`) runs fmt, clippy, release tests on Linux, macOS and Windows, debug tests and the 1.88 minimum-version check (#11).
- CI also builds the documentation with `-D warnings` (about forty broken intra-doc links were fixed, most of
  them left by the module splits) and runs the corpus gate: `bench verify` on grids 33, 40, 41 and 64 and
  `bench audit`. `.github/dependabot.yml` proposes cargo and workflow-action updates weekly (#85). Branch
  protection on `main` and private vulnerability reporting are repository settings and are not made by this
  change.
- The workspace tests compile on Linux (#9), the `source_git` test no longer fails when `GIT_CONFIG_COUNT`
  is set (#10) and the lint gate is clean on current stable clippy (#12).
- A signal kill is recorded as a signal, not `exited -1` (#24).
- `aporia agent report` prints the investigation directory, not a Debug vector (#18).

### Internal

- `aporia_runtime::batch` (`run_batch`, `BatchOutcome`) is removed: it was exported, tested and never
  called, and it contradicted the developer guide's "nothing here is a placeholder" (#88).
- The unit tests of `atlas`, `campaign`, `analyse.rs`, `truth.rs` and `lower` live in sibling
  `tests.rs` files, and `atlas.rs`, `campaign.rs`, `harness.rs` and `lower.rs` are now module directories
  split by responsibility with their public paths unchanged; the benchmark and ablation outputs
  (3,752 files) hash identically before and after (#36). The `Temp` directory helper that 22 integration-test
  files each defined is one `tests/common/mod.rs` per crate. The `too_many_lines` allowances are
  unchanged.
- `aporia investigate` and `aporia agent` open their provider through one `ProviderSpec`, share the export
  containment rule and (since #37) one flag parser. The question of deprecating `investigate` was
  answered "keep both", and `agent-workflow.md` says why (#37).
- CI runs the test suite on macOS and Windows. macOS refuses the committed TLS test certificate's ten-year
  validity, so there the HTTPS tests generate a 30-day localhost certificate with the system `openssl`
  command (`crates/aporia-agent/tests/common/tls.rs`) and run; Windows environment-name tests compare
  case-insensitively, and the untrusted-certificate test accepts a timeout as well as an unreachable error.

### Dependencies

- `aporia-sandbox` depends on `rustix` on Unix (`default-features = false`) to end a command's process group
  without `unsafe` (#25). On Linux that is a new crate in the build; on macOS it was already there through
  `native-tls`. The documentation said `native-tls` was the one dependency until #77 corrected it.

### Documentation

- The README, usage text and documentation describe HTTPS as shipped (#32) and no longer hard-code
  test or crate counts (#13, #33).
- Added `SECURITY.md`, `CONTRIBUTING.md`, issue and pull request templates, and this file (#34), and later a
  short `CODE_OF_CONDUCT.md` (#34).
- The results directory has an index: every committed results document appears in
  `software/benchmarks/results/README.md`, and a test keeps the table and the directory in step (#35).
- Corrected pages the fixes had left stale (#77): CI exists, `investigate` takes HTTPS through the shared
  provider, Unix ends a process group, the Differential fixed strength is `aporia run` only, replay's NaN
  rule, the `rustix` dependency, and `export --force`.

## Record schemas

- A certificate (`aporia.certificate/1`) may hold parts shown `by` `boxes`, with `boxes`: for each solution of a system of
  equations the range of every unknown. Certificates of models without a system are written as before.
- `aporia prove --json` gains for each rule `holds_exactly_when` (`condition`, `shown_by`: `solving` or `every value`), `null` when no
  condition was found or none is needed.
- New: `aporia.recognition/1` (`aporia recognise --json`), `aporia.antiderivative/1` (`aporia antiderivative --json`) and
  `aporia.decision/1` (`aporia decide --json`).
- `aporia prove --json` (`aporia.proof/1`) gains for each rule `counterexample`, `explanation` (`kind`, `because`, `next`, `line`) and `proven_on`
  (`input`, `lo`, `hi`), each `null` when there is nothing to say.
- `session.started` gains `notes`, what the model was told about the copy and the installed dependencies before
  it began, and its `isolation` object `project_dependencies`, each only when there is something to say; a record
  without the second resumes without them. `sandbox.json` gains `left_out` (`path`, `reason`), only when
  something was. A new event, `dependencies.copied` (`path`, `files`, `bytes`), records each `node_modules` copied.
  A plan approval's `child_environment` gains `installed`.
- The agent journal gains the event `approval.returned` (`kind`, `version`): a plan sent back for changes. It is
  followed by a `plan.decided` refusal of that version and a `user.message`, both as before. An older build
  that resumes such a journal asks about the returned plan again.
- `investigation.json`'s `plan` object gains `change_check` (`state`: `unchanged`, `not_run`, `failing`,
  `test_not_run` (with `tests`) or `ran_clean`; `runs`: the programs run since the last change, with their evidence ids), only when something was
  changed. It is derived from the journal, whose events are unchanged; a resume derives the same value.
- `session.started`'s `isolation` object gains `network_hosts` (and `network_private_addresses` when set), and an
  approved or proposed plan's `scope` gains `network_hosts`: each only when `--allow-host` was given or the
  plan asked for named hosts, so every earlier record reads as before. The hosts are written expanded (a
  preset is replaced by the hosts it stands for).

What is written, what a reader does with an older or newer one, and what has changed. A record is
never rewritten by a newer build; it is read, and an unknown version is refused by name rather than
guessed at.

| record | field | current | reader behaviour |
|---|---|---|---|
| analysis archive `manifest.json` | `"schema"` | `aporia.experiment/1` | any other value is refused, naming the value |
| archive `findings/*.apx` | `"schema"` | `aporia.finding/1` | any other value is refused |
| archive `summary.json` | `"schema"` | `aporia.summary/1` | written, read by `report` |
| `aporia compare --json` | `"schema"` | `aporia.compare/1` | output format only |
| agent record `manifest.json`, `investigation.json` | `"schema"` | `2` | |
| agent `session.json` (checkpoint) | `"schema"` | `1` | a different value is refused; a corrupt or unreadable checkpoint is rebuilt from the journal |

Changes within a schema, with the reader's treatment of records that predate them:

- **Archive `manifest.json` config** — `absolute_differential: true` is written under `config` only
  when a run used it (`aporia run`); a run that did not has exactly the bytes it had before, so older
  archives and the benchmark's are unchanged (#39). `compare` shows it as present on one side only.
- **Archive verification** — every file in the archive must be listed in the manifest with a matching
  digest, and a file that is present but unlisted is an integrity problem (#28, #29).
- **Agent `model.response` events, `cut`** — an optional text, written only when a reply ended before the model ended it:
  why (#151). A reader from before it ignores the field.
- **Agent `model.unfinished` events** — new, with `turn`, `bytes` and `text`: what a model had written when no whole
  reply came, up to 32 KB of it, reasoning left out (#160). A reader from before it ignores the event.
- **Agent `documentation.quoted` events** — new, with `name`, `path`, `line` and `text`: a passage of the project's
  documentation that the model was shown (#166). `investigation.json` has them as `documentation`, when there are any.
  An older reader ignores both.
- **Agent `investigation.json`, `altered_output`** — a run in the change check gained this optional list: the lines of
  its output that differ from what the same command printed with the original files (#167).
- **Agent `investigation.json`, `script_deleted`** — a run in the change check gained this optional `true`: the agent
  deleted its own script after the run (#164).
- **Agent `investigation.json`, `with_original_files`** — a run in the change check gained an optional text: what the same
  command did with the original files (#162). `session.started` has `compare_with_original: false` in `isolation` when
  the session was started with `--no-comparison`; a reader from before it refuses that record.
- **Agent `context.shortened` events** — new, with one field `limit` in bytes: the size the conversation was cut to when
  the server said it did not fit (#149). A reader from before it ignores the event.
- **Agent `finding.recorded` events, `cites_only_own_change`** — a finding gained an optional `true`, written only when
  everything it cites is a call by which the agent itself wrote something (#148). A reader from before it refuses a
  record that has it.
- **Agent `finding.recorded` events, `unverified_quantities`** — a finding gained an optional array of the
  quantities it states that appear in none of the evidence it cites, written only when it is non-empty (a
  finding with none records the bytes it always did) and read as empty when absent.
- **Agent `session.started` isolation config and approved scope, network asking** — the recorded isolation
  config gained `ask_network: true`, written only when `--ask-network` was given (a session that does not
  ask records exactly the bytes it did before; a record that has both `ask_network` and a blanket
  `network: allowed` is refused as contradicting itself), and a plan's scope, an approved scope and the
  recorded proposal gained `allow_network`, optional on read and `false` when absent, so every record
  written before the flag resumes as it ran.
- **Agent `session.started` and `investigation.started` events, isolation protections** — the
  `isolation` object a tool result carries gained `protections` (see above) and the measured keys
  `platform`, `landlock_abi_cap`, `landlock_probe_proc_write`, `landlock_probe_tmp_write`,
  `seccomp_profile`, `seccomp_named`, `inherited_descriptors`, `rlimits_applied`, `cgroup_status`
  (with `cgroup_path`, `cgroup_memory_max`, `cgroup_pids_max`, `cgroup_oom_kills`,
  `cgroup_pids_limit_hits`, `cgroup_memory_peak`, `cgroup_membership`) and, on macOS, `seatbelt_*` and, on
  Windows, `platform=windows`, `appcontainer_status`, `appcontainer_package_sid`, `appcontainer_grants` and
  `appcontainer_probe_*`. The
  recorded session isolation config gained optional `require_hardening` and `seccomp_profile`; a
  record without them resumes with `false` and `denylist`, which is what it was run under. The limits
  note of a Windows command gained the job object's read-back.
- **Agent `session.started` and `investigation.started` events** — gained `isolation`
  (`{"mode": "enforce"|"allow_degraded", "network": "denied"|"allowed", "expose_read_only": [...]}`). A
  record without it resumes under `enforce` with the network denied, never under a permission nobody
  gave. Tool results of `run_command` and `instrument_run` gained an `isolation` object (the measured
  facts and the `not_enforced` list) and a text line, and an `investigate` `task.completed` event and
  report gained `isolation` (text; absent from tasks that never ran). Readers that ignore unknown fields
  are unaffected. The `measured` object of an enforced view gained `landlock_*` and `seccomp_*` keys
  (`seccomp_status`, `seccomp_denied`, `seccomp_filters`, `seccomp_mode`, `landlock_status`, `landlock_abi`,
  `landlock_handled_fs`, `landlock_scopes`, `landlock_rules`, `landlock_missing`, two `landlock_probe_*`
  results); a record written before has none of them, and its `not_enforced` still says "no system-call
  filter", which was true of it.
- **Agent `session.started` event** — gained `private_home` (a boolean, #27). A record without it is
  read as `false`, the user's own `HOME`, which is what it ran with.
- **Agent record manifest** — gained a `derived` object holding the digests of `report.md` and
  `investigation.json` (#31). A record written before that has no `derived` object, and the reader
  verifies only what the manifest names: the journal chain and the `sandbox.json` digest, as before.
- **Agent record manifest, `derived`** — now also holds `sandbox_sha256` and `inspection_sha256`, and
  the first-slice `aporia investigate` manifest gained a `derived` object too (#82). `verify_record`
  checks each digest the manifest names, so altering or deleting `sandbox.json` or `inspection.json`
  is an integrity failure (exit `5`). A record without those keys verifies as before, and `agent
  report` lists the files it could not verify.
- **Evidence strengths** — the Differential channel's calibration is unchanged for the benchmark and
  the library; only `aporia run` opts into the fixed strength (`Config::absolute_differential`).

If you change what a record contains, bump the schema when an old reader would misread it, keep the
reader tolerant of the older shape when it can, and add a line here.
