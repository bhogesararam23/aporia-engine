# The instrument

APORIA's numerical trust instrument: hand it a computation, its input domain and whatever physical or
mathematical rules you know, and it executes, gathers five kinds of evidence, decides where the next experiment
goes, narrows in on the place where behaviour turns bad, and emits a Trust Atlas, a map of TRUSTED / SUSPICIOUS /
UNKNOWN over the parameter space in which every region carries replayable proof. It is not a bug finder; its
output answers *where trust stops, and how sharply*.

It has no cloud API, no model download and no language model in its reasoning path: the language, the
intermediate representation, the interpreters, the evidence model, the search, the minimiser, the archive and the
replay are implemented in this repository. The agent (`aporia agent`) can call it as one of its tools.

Commands below that start with `cargo` are run from `software/`; those that start with `aporia` use an
[installed binary](../README.md#install).

## Build and run

Rust 1.88 or newer (edition 2024; the minimum is the `rust-version` in `software/Cargo.toml`, and the tree
is built and measured with 1.99.0 on Windows; CI builds and tests with current stable on Linux, macOS and
Windows and checks the minimum) and the C toolchain
your target needs — MSVC plus the Windows SDK on `*-pc-windows-msvc`, `cc` on Linux, the Xcode command
line tools on macOS. On Linux the HTTPS provider also needs the OpenSSL development files and
`pkg-config` (`libssl-dev pkg-config` on Debian and Ubuntu); macOS and Windows use the platform TLS
library and need nothing extra. Python 3 and git are optional and each used by one thing: the
language-boundary fixture and three checkout tests. Apart from the TLS binding (`native-tls`, used only
for HTTPS endpoints, by `aporia agent` and `aporia investigate`), `rustix` on Unix (ending a command's
process group without `unsafe`), `libc` on Unix and `windows-sys` on Windows (the seccomp, Landlock, descriptor and job-object calls, in the one
crate that may use `unsafe`) and the handful of crates `cargo` fetches for them, there is no
dependency, and no service to configure. From `software/`:

```sh
cargo build --release                 # the workspace
cargo test --release                  # every crate's tests; the summary line gives the count
cargo fmt --all --check && cargo clippy --workspace --all-targets
cargo run --release -p aporia-cli -- run benchmarks/aerospace/projectile_sign_mutant/model.ap
cargo run --release -p aporia-bench -- list      # what the corpus contains
cargo run --release -p aporia-bench -- verify    # ground truth against direct evaluation
cargo run --release -p aporia-bench -- run --budgets 40,80,160,320,640 --seeds 1,2,3
cargo run --release -p aporia-bench -- explain analytic/sqrt_domain --budget 640
```

`aporia help` and `aporia --help` print the command list and every exit status; `aporia --version`
prints which build produced the number you are quoting — the same value an archive records as
`tool_version`. Each command answers `--help` too, rather than reading the flag as a filename.
[`documentation/portability.md`](portability.md) states which platforms have actually
been measured and which are only expected; the short version is that Windows x86_64 is the only one
where a ladder run has happened.

`aporia run <model.ap>` is the instrument's own front door: it compiles the file with the DSL
pipeline, spends an evaluation budget on it with the same campaign driver the benchmark uses, and
prints the atlas summary, the calibration it measured against, and up to three findings with the
loudest piece of evidence behind each. Exit status is `0` when nothing was flagged, `1` when
SUSPICIOUS regions were reported, `2` for bad usage, `3` when the model could not be read, compiled or
verified, and `4` when an external program stopped answering — so a CI job can fail on the difference
between those. `--budget N` sets the evaluation budget (default 640); no minimised case is reported,
because that is a separate oracle question (see `software/benchmarks/results/README.md`).

A model whose arithmetic lives elsewhere is named with `--program`:

```sh
aporia run beam.ap --program "./my-solver --steady"   # beam.ap declares `output deflection : mm`
```

The program is a child process, spoken to as one JSON request and one JSON response per line, and its
answers go to the same campaign as any other model's — same sampling, same five channels, same budget
accounting. The contract is [`documentation/adapter-protocol.md`](adapter-protocol.md),
and it is the whole interface: nothing else about your program is visible to APORIA. The report prints
`execution program \`…\`` so no reader has to guess who did the arithmetic. `software/crates/aporia-adapter`
ships `aporia-example-solver`, a worked example in about forty lines, and `software/examples/beam.py` is
the same contract satisfied in Python with its standard library alone — which is the version that has to
get the number encoding right by itself, because it shares no serialiser with the caller. A program that
exits, prints a banner, answers the wrong number of values, refuses a point or hangs is reported as what
it is (exit status `4`, and the map labelled incomplete) rather than filled in with plausible numbers.
`--timeout MS` bounds one answer, default 5000.

Two of the five channels cost evaluations, so they are sampled: every nth base point is re-run in
f32 (`--numerical-every N`, default 11) and through the independent double-double reference path
(`--differential-every N`, default 11); `0` turns a channel off. The summary has one `channel` line
per channel — how many executions it ran on and how many readings it produced — and when a channel
never ran, the verdict says so (`nothing suspicious … but numerical did not run`) instead of letting
silence read as a clean result. A model that loses every digit of its answer, such as
`(1e16 + x) - 1e16`, is `SUSPICIOUS` with these on and shows a `did not run` caveat with them off.
A program-backed model is compared in f32 or against the reference only when the program can answer
that way, and the `channel` lines show when it cannot.

An evaluation the interpreter had to cut off at its step budget (20 million steps) did not finish, so its
outputs are not results: each is reported as a finding (`was not computed`), the summary says
`aborted N/M evaluations hit the step budget`, and the run exits `1` instead of calling the region trusted.

`--archive DIR` writes the run out as an archive — model text, A-IR, every execution, the atlas
table, the boundary bands, the search decisions, the fitted calibration and a manifest that digests
each file — and `aporia replay <archive-dir>` reads it back. Those are two different questions and they
get two different exit statuses:

```sh
aporia run model.ap --archive run-0001     # 14 files, digested
aporia replay run-0001                     # integrity, then reproduction
```

If a byte no longer matches the manifest, that is an integrity failure (status 5): the archive is not
the one that was written. If every digest matches and re-executing the archived A-IR at the archived
points disagrees, that is a reproduction failure (status 6): the archive is fine and the arithmetic
moved. Collapsing the two into "something is wrong with the archive" is the mistake this split exists
to prevent. A run that was executed by an external program is checked for integrity and reported as
*not replayed* — re-running a program this command does not have is not the same experiment, and
printing "0 mismatches" over nothing would be a pass earned by not trying.

Two more commands read an archive, and neither executes anything:

```sh
aporia report run-0001                     # what the stored run says
aporia compare run-0001 run-0002           # what differs between two stored runs
```

`report` prints the archived configuration, counts, calibration, bands, decisions and finding blocks —
every number read from the files, none recomputed. `compare` puts two archives side by side and reports
each field as the same, changed with both values (`config.budget 40 -> 80`), or held by only one of
them. Findings are paired by the region they describe rather than by atlas cell id, because a cell id is
an index into one run's own partition and means nothing in the other's; a region one run did not find is
reported as missing there, not as a disagreement. Two archives whose models have different parameter
counts are not paired at all — those regions are coordinates in different spaces — and the command says
which sections it refused.

The three endings are three exit statuses: `0` identical, `8` the archives differ, `9` nothing disagreed
but a section could not be compared. `8` is deliberately not `1`: a difference between two runs is not a
claim that either found a region worth trusting less. A corrupt archive on either side stops the
comparison at `5` rather than producing a diff out of bytes that may have been edited.

`aporia compare --json` renders the same comparison for a caller rather than a reader: the verdict, a
tally, and one entry per section saying whether it could be compared at all — because the human form
prints only what moved, and "nothing printed" would be an ambiguous thing for a pipeline to conclude
agreement from. `report` has no JSON flag on purpose: `manifest.json` and `summary.json` inside the
archive already are its machine-readable form, and a third copy would be two things to reconcile.

`aporia-bench run` refuses to produce numbers when a declared region does not hold against direct
evaluation of the model's own rules, archives every top-of-ladder run, and replays each archive before
reporting. A benchmark that cannot be replayed is not a measurement.

The same commands are reachable from the instrument's own front door as `aporia bench <command>`, and
they are the same code: `aporia-bench` is a thin binary over `aporia_bench::cli::dispatch`, and so is
`aporia bench`. There is no second argument parser, corpus reader, sweep or results writer, which is the
only reason the two cannot drift into reporting different numbers for one plan.

```sh
aporia bench list                             what the corpus holds and what each entry claims
aporia bench verify --grid 40                 check every declaration against direct evaluation
aporia bench run --budgets 40,80 --seeds 1    sweep, archive, and write results-<identity>.json
aporia bench run --strategies adaptive,levelset,stratified,random   the four arms, one identity
aporia bench run --ablate differential        same points, same cost, one channel blind
aporia bench verdict benchmarks/results/results-1791153844.json
```

Four strategies, one driver: `random` and `stratified` are the naive arms, `levelset` is a budgeted
single-threshold bracket search over the model's own declared rules and needs none of the evidence
instrument, and `adaptive` is the multi-evidence search. The strategy list is part of the plan, so a run
with a fourth arm gets a fourth identity and cannot overwrite a measurement made with three. The
four-arm comparison has been run, and its result — that `adaptive` and `levelset` are not separated on
this corpus — is in
[`software/benchmarks/results/README.md`](../software/benchmarks/results/README.md).

`--ablate` silences a channel's *readings*, not its evaluations: the ablated arm is charged the same
executions and samples the same trajectory, so a difference between two arms is a difference in what
was concluded rather than in what was paid for. The list of silenced channels is part of the plan, so
it is part of the measurement identity — an ablation arm writes its own results file and cannot
overwrite the arm it was measured against. Silencing all five channels is refused at the command line;
with no evidence a campaign has nothing to search on, and it would report a domain of cells that were
never really assessed.

For `bench` the statuses are the harness's own, so a caller can check them from either name: `0` the
command did what was asked, `1` nothing was measured because a declared region did not hold, `2` the
command was refused. `1` is not `aporia run`'s status `1` — a corpus whose ground truth has drifted is a
different problem from a model that flagged a region, and the README says so rather than letting the
number carry both meanings.

### Windows with Smart App Control (developer note)

On Linux and macOS the commands above are the whole workflow; `scripts/test.sh`, `scripts/clippy.sh` and
`scripts/dev-env.sh` are helpers for one Windows setup and are not needed elsewhere.

With Smart App Control enabled, freshly linked test binaries on Windows can be refused by policy
(`os error 4551`) until Microsoft's cloud verdict arrives. `scripts/test.sh` runs the release profile,
forces a genuine re-link on retry, and prints why it is waiting. That is a machine policy, not a
project failure.

The same policy can block the `cargo-clippy` executable. `cargo clippy` is a thin driver that sets
`RUSTC_WORKSPACE_WRAPPER` to `clippy-driver` and re-enters `cargo check`; `clippy-driver` is allowed, so
`scripts/clippy.sh` performs that substitution and reports clippy's own findings on the same command
line, against the same workspace lints in `Cargo.toml`.

## A model looks like this

```
model euler_decay "explicit Euler on exponential decay, one free step size" {
  input dt in [0.001, 0.6]
  let k = 2
  state e = 1.0
  loop 41 {
    advance e = e - k * e * dt
    watch e
  }
  let final = e
  require final > 0
}
```

That is `software/benchmarks/ode/euler_decay/model.ap`, one of the entries of the benchmark corpus,
so the syntax shown is the syntax that runs.

Inputs carry units and declared domains, `state` and `advance` are integration, `watch` produces a
trace, `require` is physical evidence against the author's own contract and `check` is behavioural —
monotonicity, scaling as a power, symmetry, conservation within a tolerance, a Lipschitz bound. Units
are checked as dimension *and* scale: a sum of kilometres and metres is refused before anything executes.

The whole language, with its units, functions and constants, is on [a page of its own](language.md).

## Proofs instead of samples

`aporia run` evaluates a model at some hundreds of points. Whatever lies between them is an inference. `aporia prove`
answers a harder question about the same file: does each `require` hold for *every* input of the declared domain?

```sh
aporia prove model.ap
```

```
rule   final > 0
  in the real numbers     proven for 83.3054%, broken for 16.6945%, undecided for less than 0.0001%
                          holds      dt in [0.001, 0.4999995231628418]
                          undecided  dt in [0.4999995231628418, 0.5]
                          broken     dt in [0.5, 0.6]
  as binary64 calculates  proven for 45.0694%, broken for 0%, undecided for 54.9306%
                          holds      dt in [0.001, 0.270965576171875]
                          undecided  dt in [0.270965576171875, 0.6]
                          also by a bound of the rounding errors
                          rounding moves left minus right by at most 3.3e-8
```

That is the model above. Theory puts the change at a step of exactly 1/2, and nobody told the program.

**The two readings.** A program can be read as mathematics or as what the machine calculates. A rule can be true in one
and false in the other: `finite(exp(x))` holds for every real number and is broken from x = 709.79 on in IEEE 754
binary64. A number written in the model means the binary64 number nearest to it, in both readings, and so do `pi` and `e`.

**How it works.** Everything here is old and has a name.

| step | what it is |
|---|---|
| a value for a whole box of inputs | interval arithmetic, and Moore's fundamental theorem of it |
| rounding outwards only where needed | the error-free transformations of Knuth (addition) and Dekker (product) |
| `exp`, `ln`, `sin` and the others | Taylor's theorem with the Lagrange form of the remainder, after the Cody-Waite reduction of the argument; the machine's own functions are not asked |
| a tighter value | the mean value theorem, with derivatives by forward automatic differentiation |
| going to the end of an input | the monotonicity test: where a derivative keeps its sign, the extremes are at the ends |
| `e - k * e * dt` read as `e * (1 - k * dt)` | the distributive law, for the real numbers only |
| `x * v - v * x` is zero | a polynomial normal form, for the real numbers only |
| two values made in the same way are the same number | value numbering |
| which box next | branch and bound: the largest undecided box is cut in two, at the simplest number near its middle, until all is decided, the limit is reached, or the border of a broken rule is known to a millionth of the domain |

**Where both sides meet.** `(1 + x)^n >= 1 + n * x` is an equality at x = 0, and no value with a width can settle it there.
Then the model is run once more with formulas in the place of numbers, in fractions that are never rounded, and the rule
becomes a question about the sign of one polynomial. What decided it is named under the result (`also by …`).

| step | what it is |
|---|---|
| the sign of a polynomial on a box | its Bernstein coefficients, with de Casteljau's algorithm for the halves |
| `x^3 - 3 * x * y^2 + 2 * y^3` is `(x - y)^2 * (x + 2 * y)` | a factor that occurs twice is one the polynomial shares with its derivative (Euclid's algorithm); a square is never negative |
| never negative, and no square to be seen | a sum of squares, by Putinar's Positivstellensatz. A numerical method (Douglas and Rachford's) proposes it; only an exact check of the identity and of each matrix counts |
| the same with five to ten inputs, as Cauchy-Schwarz in three dimensions | a sum of squares that holds everywhere, over only the monomials that can take part (the Newton polytope). `--lean` hands the squares to `nlinarith` |
| `sqrt(x)`, `sin(x)`, `abs(x)` in a formula | a variable of its own, with `sqrt(x)^2 = x` and `sin^2 + cos^2 = 1` |
| `-p * log2(p) - (1 - p) * log2(1 - p) <= 1` at p = 1/2 | the derivative as a formula, in which terms cancel; if it has one sign, an end decides |

**What the machine calculates.** The second reading is decided in two ways. Either the enclosure of what binary64 can produce
settles the rule, or the real one does with a margin larger than all rounding errors together. For that the errors are
kept apart, one term for each rounding (affine arithmetic): in `0.5 * (x + 2 / x)` the error of `x` comes in twice, near the
square root of 2 with opposite signs, and cancels. The bound is printed as well. `rounding moves left minus right by at most
1.7e-16` holds for every input, and is not the largest error that was seen. There is no such line when the machine may have an
infinity, a NaN, or a jump of `floor` elsewhere.

**For every n, however large.** A loop is followed for the numbers of rounds in the domain. `aporia prove` also tries
mathematical induction over it, and if that works the answer has a second line:

```
rule   error <= 0
  in the real numbers     PROVEN for every input
                          and for every whole number n from 0 on, by mathematical induction
```

There are two ways to it. If a round adds a polynomial in the number of rounds, the state has a closed form (Faulhaber's
formulas), and what is checked is that the form is right for no rounds and goes from k rounds to k + 1. Otherwise the rule
itself is assumed after k rounds and has to follow after k + 1, which is how Bernoulli proved his inequality. The loop must
run `n` times for an input `n`, and may not use `n` inside. That nothing is found does not mean that there is an exception.

**How many solutions an equation has.** An iteration that settles does not show that there is a solution, nor that it is the
only one. `solve` asks for that:

```
solve anomaly : rad in [0, 6.283185307179586] : anomaly - eccentricity * sin(anomaly) = mean
solve x in [-4, 4] : x ^ 3 + p * x + q = 0 has 3 solutions
```

Without a number it means exactly one, for every input of the model. `aporia run` tries 257 places in the range and counts
the changes of sign, which can miss two solutions that lie close together. `aporia prove` cuts the range into stretches on
which the two sides are never equal, or on which their difference only rises or only falls. In the second case there is at
most one solution (Rolle's theorem), and there is one exactly if the signs at the ends differ (Bolzano's intermediate value
theorem). Where two solutions meet, as at the border of the cubic's discriminant, it stays undecided. Where there is one
solution, [the lines below can use its name](language.md#equations-and-differential-equations).

Several equations in as many unknowns, up to three, are counted in another way, since a change of sign says nothing there.
Krawczyk's operator takes a box of the unknowns to a box that holds every solution in it; where that lies inside the box,
there is exactly one (Brouwer, and Moore for the "no second one"). Each solution is shut in like that, and the rest of the
range is halved until every piece is shown to have none.

**Differential equations.** `flow` lets the state follow an equation for some time. This is a pendulum of one metre, let go at
90 degrees:

```
state angle : rad = pi / 2
state speed : 1/s = 0
flow time in 200 steps {
  angle' = speed
  speed' = -gravity / length * sin(angle)
}
```

`aporia run`, and the binary64 half of a proof, carry out the classical Runge–Kutta method with that many steps (1000 if
nothing is said). The real-number half is about the *equation*: at every step a box is found that the solution cannot leave
(the Picard–Lindelöf theorem), and inside it the solution is a Taylor polynomial of degree 11 plus Lagrange's remainder. So
that the boxes do not grow when the solution turns, they turn with it (Lohner's method). For the pendulum the first pass
through the lowest point is enclosed between 0.5920615 s and 0.5920617 s, which is what the complete elliptic integral gives.
A method can be written beside the equation and compared with it, instead of with a finer step: that is the law
`euler-method-error` of the catalogue. An equation whose right side has a corner, or whose solution goes to infinity, stays
undecided there, and so does a wide range of starts over a long time.

**Large whole numbers.** The real-number reading calculates with whole numbers of any size: `10^39 + 3` is a number of 40
digits, and `mod_pow(a, n, m)` the remainder of `a^n` divided by `m`, by repeated squaring. `aporia run` executes the same
model with 64-bit integers and reports the overflow.

**What it does not do.**

- *Undecided is not a warning.* It means that the arithmetic was too coarse. Where both sides are equal, a rule that is
  true for the real numbers is often false for single binary64 numbers, and those are not looked for.
- It decides `require`. The `check` relations (monotone, symmetric, conserved) are measured by `aporia run` and are not
  proven.
- For `exp`, `sin` and the like, IEEE 754 promises no accuracy. The binary64 reading assumes 8 units in the last place
  and the right sign, and says so under every result that uses it. `aporia doctor` measures the C library of the machine at
  hand at 10,500 places, the hard ones among them, against true values calculated by [mpmath](https://mpmath.org) with 200
  binary digits, and says what it finds. Places are tried and not all of them: it is a measurement and no proof.
- A model whose values come from a program, or are in binary32, is not followed.
- The proof depends on this code being right. It is tested by running the programs at points of the proven boxes: the
  whole corpus, every operation, and hundreds of programs made at random. It need not be believed alone:
  [a second program](#a-proof-somebody-else-can-check) and [Lean](#in-lean) check what it says about real numbers.


### When a rule is not proven

"Undecided" says neither that a rule is false nor that it is true. The last lines of the answer say why, where, and what would help:

```text
why    `sqrt(x + y)` has no value at x = -0.75, y = 0.125 (line 3), and no rule about it holds there
next   `assume x + y >= 0`, or narrow the range of the inputs. For x in [0, 1] it is proven as it stands
```

| `kind` in the JSON | what it means | what helps |
|---|---|---|
| `false` | an input at which it is false. It may be a single number, as for `abs(x) > 0` | change the rule, or leave the place out |
| `undefined` | a part has no value somewhere, and no rule about nothing holds | the condition under which it has one |
| `meets` | the two sides are the same number at a place, and bounds of two things that meet always overlap | their difference as something that cannot be negative |
| `wide` | the bounds of a part are much wider than its values, because an input is read several times | reading it fewer times: `sin(x)*cos(y) - cos(x)*sin(y)` is `sin(x - y)` |
| `rounding` | the sides come closer than the calculation is exact | room in the rule, or `--reading real` |
| `border` | only a sliver at the border is open | nothing: the border is what one wanted to know |
| `not-followed` | the program does something that is not followed | another way to write it |
| `boxes` | nothing of these: the search ended | `--boxes` with a larger number |

An example at which a rule is false is a proof that it is false, and is calculated with bounds like everything else. The other reasons are
explanations and no proofs. The range on which a rule is proven is one: it is made of the boxes that were.
## Is it the statement that was meant?

```sh
aporia examine model.ap
```

```
rule   power >= line
  says      for every x from -1 to 3 and every whole n from 1 to 12: power >= line
  units     both sides are plain numbers
  holds     for every input
  closest   the two sides meet at x = -1, n = 1
  beyond    x below -1: it stops being true at -2.338591
  beyond    x above 3: still true at 403, and nobody looked further
  beyond    n below 1: still true at 0, and nobody looked further
  beyond    n above 12: still true at 1112, and nobody looked further
```

This is Bernoulli's inequality, and the first border is news to somebody who knows it from a book: for these n it holds a good
way below -1. No program knows what was meant. This one shows what would look different if there were a slip: a bound with
a factor too much is no longer reached, and a changed exponent moves the border. Of 668 slips in laws that hold for every
input, a proof lets 29% pass, and 9% pass if somebody compares these lines with the source as well. When the agent proves a
model, it is shown this without asking.

## A proof somebody else can check

`aporia prove` has to be believed, unless there is a second program. So the proof can be written down:

```sh
aporia prove model.ap --certificate proof.json
python3 software/checker/aporia_check.py proof.json model.ap
```

```
rule   growth <= 1
  SHOWN    holds for 50.0000%, is broken for 50.0000%, not claimed for 0.0001%, in 23 parts

accepted
```

The certificate holds the text of the model, how its domain was cut, what is claimed for each part, and what was hard to
find: how a polynomial is a square times something or a sum of squares, the closed form of a state, the stretches between the
solutions of an equation, the boxes that hold one solution each of a system. It contains nothing that has to be believed. The [checker](../software/checker/README.md) shows
every claim again. It is a single file in Python, which uses nothing outside the standard library and shares no code with
APORIA: it reads the model from its text, calculates with 77 digits and with fractions, and has its own bounds of `exp`,
`sin` and the others. With the model as the second file it also makes sure that the proof is about that model.

It reads conditions, rules with `or` and ranges without an end as well, and other models that are used, whose text is in the
certificate.

On every push, it has to accept the proofs of all 153 laws and of 42 models of the benchmark corpus, and to refuse 200
certificates that were damaged so that each claims something false. What it covers is the reading in the real numbers. The
binary64 half of `aporia prove` has no certificate, and the units are checked by APORIA alone.

Two programs that agree can still make the same mistake, and one of the authors is the same. A checker that is itself proven
is the next section.

## In Lean

```sh
aporia prove model.ap --reading real --lean Model.lean
```

This writes the model as a text for [Lean](https://lean-lang.org) with Mathlib: each rule as a proposition, line by line like the
model, and below it theorems about where it holds and where it is broken.

```lean
/-- `entropy_made >= 0` -/
def Rule1 (efficiency : ℝ) : Prop :=
  let heat : ℝ := 1000
  let hot : ℝ := 500
  let cold : ℝ := 300
  cold ≠ 0 ∧
  hot ≠ 0 ∧
  let entropy_made : ℝ := heat * (1 - efficiency) / cold - heat / hot
  entropy_made ≥ 0

theorem holds1_1 : ∀ efficiency ∈ Set.Icc (0 : ℝ) 0.39999, Rule1 efficiency := by …
theorem broken1_2 : ∀ efficiency ∈ Set.Icc (0.40001 : ℝ) 0.6, ¬ Rule1 efficiency := by …
```

To have Lean check your file, write it into `software/lean`, where Mathlib and the checker are:

```sh
aporia prove model.ap --reading real --lean software/lean/Model.lean
cd software/lean && lake exe cache get && lake build Aporia
lake env lean Model.lean
```

No answer is the good answer: Lean says something only when it does not accept a theorem.

The theorems are not APORIA's word. They call a checker that is [written in Lean and proven there](../software/lean/README.md), and
Lean's kernel carries it out. Before a theorem is written, the same steps are tried in Rust, so that a file with theorems is one
that builds. Where bounds are not enough, because the two sides meet, the statement stands alone and is not called a theorem.

All 153 laws of the catalogue are stated that way, and [150 of them are proven](../software/lean/LAWS.md): 119 by the checker and 31 by
hand. CI builds them and makes sure that they rest on Lean's own three axioms and nothing else.

## The research question

Whether an adaptive search finds distrusted regions with fewer executions than simple exploration is an old question
with a literature of its own (AK-MCS, excursion sets; see [prior work](prior-work.md)), and comparing with random points
alone would be a strawman. So two other questions were asked, and written down before anything was measured:

> **The evidence hypothesis.** Five different signals, calibrated on the run and discounted where they are correlated,
> localise regions that no smaller set of them localises at the same budget.
>
> **The artefact hypothesis.** A map whose every region can be executed again changes what a reader can *do* with a
> result: verify it, compare two runs, dispute a label.

| experiment | what was compared | what came out |
|---|---|---|
| **The baseline comparison** | the adaptive search with random points, stratified points and a level-set search, on 21 entries | not better than the level-set search: both reach 13 of 18 entries, and 15 of 18 are ties |
| **The channel ablation** | the five signals with each one removed and each one alone, 11 arms | the rules a model declares do all of the localising: alone they find the same 59 cases as all five together. On one entry two other signals add a detection |
| **The geometry experiment** | the same 11 arms where the true regions are diagonal, curved or discrete | the same answer; 17 of 45 cases could not be decided, because the regions are narrower than the map can draw |
| **The trust-rule experiment** | eight stricter rules for the label `trusted` | none makes it safer at an acceptable price |
| **The certification-scale experiment** | a leaf has to be small before it may be trusted | a third of the false labels is left, and 29 points more of the domain are unknown, which is more than was allowed |
| **The spatial-uncertainty experiment** | where the false labels are, and what removing them costs | they can be located now; removing them costs over 200 times as much area as it corrects |

So **the evidence hypothesis** is recorded as *partially supported* for that one detection, and not for what it named, which is
localising. No superiority of the search is claimed. What can be defended is the artefact and the machinery that produced these negatives; whether it counts
as research is open. `Trusted` never means *proven correct*. It means that the signals this run was allowed to consult saw no
problem. For a proof there is [`aporia prove`](#proofs-instead-of-samples).

The numbers, the reasoning and the corrections are in the [results](../software/benchmarks/results/README.md), where each
experiment also has the short code its frozen files carry.

## Status

Working and measured: the language, A-IR and both interpreters; five evidence channels with
experiment-calibrated strengths and fusion that refuses to double count; the adaptive atlas and search;
counterexample minimisation with verified claims; replayable archives; the benchmark corpus and the
strategy comparison.

Working and tested end to end, but not measured as a research result: the command line (`run`, `replay`,
`report`, `compare`, `bench`) and the adapter for programs APORIA does not compile, which is a real child
process over pipes — its five failure modes are exercised by spawning it, not by simulating them. A model
that declares `output` values is analysed through that program by the same campaign as any interpreted
model, in either of the two example languages; that is a demonstration that the boundary works, not a
benchmark of it, and no ladder run has ever used a program.

Two things the instrument now refuses rather than mis-measures, both found by running them and looking at
what came out: a model whose parameter domain is unbounded (its coverage fractions are `NaN`, its
bisection loses a third of the run's evaluations outside every leaf), and a benchmark entry whose values
come from a program the harness has no way to run.

Not done: hand-written x86-64 kernels, which are only admissible with a measured
advantage over compiler output; one was measured (`software/microbenchmarks/asm-kernel`) and has none,
so none is written; a CUDA backend, which cannot be compiled or
measured on the machine this was built on because it has no NVIDIA device — stated rather than hidden,
and the design is deferred with its trigger recorded; and Julia reference implementations.
The comparisons above have been run, and neither the search nor the combination of signals was shown to be
better than the simpler thing beside it. The prior-work pass has been done and is written up in
[`documentation/prior-work.md`](prior-work.md); it narrowed the question rather than
answering it.

Everything above is described as it is: the repository keeps its failed experiments and its corrected
documentation in the open rather than presenting only what worked.
[`documentation/limitations.md`](limitations.md) is the full list of what this cannot yet
support a claim about.
