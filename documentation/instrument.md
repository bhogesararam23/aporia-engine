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

That is `software/benchmarks/ode/euler_decay/model.ap`, one of the twenty-one corpus entries E2 swept —
the measurements above come from those twenty-one and from fifteen of the thirty-five that E1.x names —
so the syntax shown is the syntax that runs.

Inputs carry units and declared domains, `state` and `advance` are integration, `watch` produces a
trace, `require` is physical evidence against the author's own contract and `check` is behavioural —
monotonicity, scaling as a power, symmetry, conservation within a tolerance, a Lipschitz bound. Units
are checked as dimension *and* exact SI scale, so `km^2/h^2 / (m/s^2)` compared against a bare zero is
rejected before anything executes.

**Units** are those of the International System of Units, by symbol or by name: the seven base units (`s`, `m`, `kg`,
`A`, `K`, `mol`, `cd`) and the units with special names (`rad`, `sr`, `Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `F`, `ohm`,
`S`, `Wb`, `T`, `H`, `lm`, `lx`, `Bq`, `Gy`, `Sv`, `kat`). The degree Celsius is refused, because converting it needs an
offset: work in kelvin. Common multiples (`km`, `mm`, `g`, `ms` and so on) and some units accepted beside the SI (`min`,
`h`, `day`, `L`, `t`, `eV`, `au`, `deg`) are there too; other prefixes are written out, as `1000 * N`.

**Constants** without a unit are `pi`, `tau`, `e` (Euler's number), `sqrt2` and `inf`. These constants of nature bring
their unit, and their values are exact by definition ([SI Brochure](https://www.bipm.org/en/publications/si-brochure),
9th edition):

| name | value | unit |
|---|---|---|
| `caesium_frequency` | 9 192 631 770 | Hz |
| `speed_of_light` | 299 792 458 | m/s |
| `planck_constant` | 6.626 070 15 × 10⁻³⁴ | J s |
| `elementary_charge` | 1.602 176 634 × 10⁻¹⁹ | C |
| `boltzmann_constant` | 1.380 649 × 10⁻²³ | J/K |
| `avogadro_constant` | 6.022 140 76 × 10²³ | 1/mol |
| `luminous_efficacy` | 683 | lm/W |
| `reduced_planck_constant` | `planck_constant` / 2π | J s |
| `molar_gas_constant` | `avogadro_constant` × `boltzmann_constant` | J/(mol K) |
| `faraday_constant` | `avogadro_constant` × `elementary_charge` | C/mol |
| `stefan_boltzmann_constant` | 2π⁵k⁴ / (15h³c²) | W/(m² K⁴) |

Newton's constant of gravitation is measured and not exact, so a model writes the value it means. A name that the model
declares itself means what the model says, also when it is spelled like one of these.

## Proofs instead of samples

`aporia run` evaluates a model at some hundreds of points. Whatever lies between them is an inference. `aporia prove`
answers a harder question about the same file: does each `require` hold for *every* input of the declared domain?

```sh
aporia prove model.ap
```

```
rule   final > 0
  in the real numbers     proven for 83.3055%, broken for 16.6945%, undecided for less than 0.0001%
                          holds      dt in [0.001, 0.49999967098236076]
                          undecided  dt in [0.49999967098236076, 0.5000002422332763]
                          broken     dt in [0.5000002422332763, 0.6]
  as binary64 calculates  proven for 8.6121%, broken for 0%, undecided for 91.3879%
                          holds      dt in [0.001, 0.052586242675781256]
                          undecided  dt in [0.052586242675781256, 0.6]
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
| which box next | branch and bound: the largest undecided box is halved, until all is decided, the limit is reached, or the border of a broken rule is known to a millionth of the domain |

**What it does not do.**

- *Undecided is not a warning.* It means that the arithmetic was too coarse, as it mostly is for a long computation read
  as binary64, where the laws of algebra may not be used.
- It decides `require`. The `check` relations (monotone, symmetric, conserved) are measured by `aporia run` and are not
  proven.
- For `exp`, `sin` and the like, IEEE 754 promises no accuracy. The binary64 reading assumes 8 units in the last place
  and the right sign, and says so under every result that uses it.
- A model whose values come from a program, or are in binary32, is not followed.
- The proof depends on this code being right. It is tested by running the programs at points of the proven boxes: the
  whole corpus, every operation, and hundreds of programs made at random. No proof assistant has checked it. That is
  [on the roadmap](roadmap.md).

## The research question

Stated as a hypothesis to be measured, not a claim. It was rewritten on 2026-10-06 after a prior-work
pass ([`documentation/prior-work.md`](prior-work.md)), which found that the question this
README used to ask — whether a multi-evidence search localises distrust regions with fewer executions
than simpler exploration — is already the published objective of the excursion-set and
active-learning-reliability literature (AK-MCS; Azzimonti et al.; Raghavan & Johansson). Against that
literature, comparing against random and stratified sampling measures a strawman. Two sharper
questions replace it:

> **H1 — evidence.** Does fusing five heterogeneous signals with correlation-aware, run-fitted
> calibration localise regions that no strict subset of them localises at the same budget?
>
> **H2 — artefact.** Does an atlas whose every region carries re-executable provenance change what a
> downstream reader can *do* with a result — verify it, compare two runs, dispute a label — compared
> with a score or a region list without provenance?

H1 is answerable with the ablation the harness supports (`aporia bench run --ablate …`, which drops
a channel's *readings* while charging its evaluations, so the arms cost the same). H2 is a claim about
this repository's own behaviour, checked by the replay, report and compare tests — and the honest risk
is that H2 is engineering rather than research.

H1 has now been measured in E2 across 11 ablation arms and is **partially supported on this corpus**;
the measured answer to the older search-advantage question is **a negative** (E1), both detailed in
[`software/benchmarks/results/README.md`](../software/benchmarks/results/README.md). E2's substance, in one
line: removing Physical costs 39 of the 59 localisations the instrument reaches, but a **Physical-only
arm matches the full five-channel instrument on every one of those 59, at the same charged cost** — so
fusion did not localise anything no subset could. What it did buy is narrower and is recorded as such:
on one entry (`rlc_resonance`) a detection that survives removing Physical and dies when either
Numerical or Differential is removed, and that a Physical-only arm never achieves — real, joint, and
about detection rather than the localisation the hypothesis named. In short: the
three-arm ladder localises `electromagnetics/rlc_resonance`, a band 0.088% of the domain, where neither
random nor stratified localises anything at any budget, and loses on two entries where plain coverage is
the right tool — one entry wide. The comparison that could have changed that verdict has now been run.
A fourth arm, `levelset` — a budgeted single-threshold bracket search in the shape the excursion-set
literature uses, needing none of the evidence instrument — reaches as many entries as the five-channel
search (13 of 18) and resolves more of them across seeds, and the two arms tie or fail together on 15 of
18 entries. By the criterion fixed before the run, **the search is not separated from the baseline**, and
by the criterion fixed before E2, **the five-channel evidence model is not separated from its Physical
channel alone on localisation, on this corpus**. That result has since been re-measured where the corpus
stops matching the atlas: **E1.1/E1.2/E1.3** ran the same eleven arms, ladder, rates and seeds over a
diagonal half-plane, four curved regions and three discrete-choice entries, and the difference set the
pre-registration decided on is empty again — of the 45 (entry, seed) pairs it names, the full instrument
localises 28 and a Physical-only arm localises those same 28 at the same budgets. So the axis-aligned
shape of E2's corpus is not what made Physical look dominant. That answer is family-wise, and the
families differ: the 13 geometry pairs and the 15 discrete pairs were exercised and Physical matched,
while the 10 edge pairs settled nothing at all, because no leaf the atlas is permitted to build can be
half inside a region that thin. The same run found a limitation that
belongs to the instrument rather than to the channels: three of the nine new region-bearing entries are
localised by no arm at all, one of them detected by no arm at any budget, and the frozen safety
condition on `TRUSTED` covering a truly-failing edge region **failed as written** — recorded as a failure
rather than re-worded. What this repository can therefore defend is the
artefact — a map whose every region carries re-executable provenance, plus the measurement machinery
that produced these negatives — and not a demonstrated superiority of either its search or its
evidence fusion; whether the artefact counts as research (H2) is still open. Numbers
are recorded only from runs that actually happened, and `TRUSTED` never means *proven correct* — it means
no current evidence of a problem under the tested assumptions and evidence model, where *which channels
were allowed to speak* is recorded per row and, as E2 measured, a label can be won by silencing the
channel that was withholding it.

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
The evidence ablation that H1 asks for has now been run (E2, across 11 arms, showing Physical is
essential while fusion does not improve on Physical alone on this corpus). The search comparison
against an adaptive-learning baseline has also been run: `levelset` is implemented, measured across the
corpus, and the result is that the multi-evidence search is not separated from it on this corpus (E1,
above). The prior-work pass has been done and is written up in
[`documentation/prior-work.md`](prior-work.md); it narrowed the question rather than
answering it.

Everything above is described as it is: the repository keeps its failed experiments and its corrected
documentation in the open rather than presenting only what worked.
[`documentation/limitations.md`](limitations.md) is the full list of what this cannot yet
support a claim about.
