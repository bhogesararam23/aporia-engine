# APORIA

**An agentic research and development workbench for code-driven work. Give it a project and an
objective: it inspects what exists, identifies missing experiments and untested assumptions, proposes an
evidence-backed plan, and — after you approve it — runs the approved work in an isolated copy, interprets
the recorded results, and leaves a record someone else can verify.**

The product is the agent and the complete workflow. Its first capability is APORIA's own numerical trust
instrument: hand it a computation, its input domain and whatever physical or mathematical rules you know,
and it executes, gathers five kinds of evidence, decides where the next experiment goes, narrows in on the
place where behaviour turns bad, and emits a Trust Atlas — a map of TRUSTED / SUSPICIOUS / UNKNOWN over the
parameter space in which every region carries replayable proof. The instrument is not a bug finder; its own
output answers *where trust stops, and how sharply*. The governing product definition is
[the charter](documentation/product-charter.md); the workflow and its current boundaries are in
[the agent workflow](documentation/agent-workflow.md).

The instrument has no cloud API, no model download, and no LLM in its reasoning path. Everything that
reasons inside it — the language, the intermediate representation, the interpreters, the evidence model,
the search, the minimiser, the archive and the replay — is implemented in this repository. The agent layer
above it is model-backed behind a provider boundary (`aporia-agent`): the provider can be a scripted
transcript, a local OpenAI-compatible endpoint, or a future implementation, and the record names which one
ran. The instrument the agent calls stays deterministic and replayable.

## The agent workflow

```sh
aporia investigate <project> --objective "…" --provider scripted:<transcript>|http(s)://host/v1 \
    [--model NAME] [--api-key-env VAR] [--ca-file FILE] [--approve] [--allow-exec PROGRAM]… [--workdir DIR]
aporia investigate report <investigation-dir>
```

It inspects the project into numbered facts, asks the model for gaps and an ordered plan, prints the plan
and refuses to run it without approval, executes only the approved tasks in a sandbox copy, gives the
model the recorded results (not the original project) to interpret, and writes a hash-chained journal, a
host-generated report and a manifest. Findings must cite recorded evidence ids. `report` verifies the
record without executing anything. A scripted provider is labelled as one; a budget that runs out is an
incomplete record, not a conclusion.

The full contract — exit codes, permissions, record layout, what is not guaranteed — is in
[documentation/agent-workflow.md](documentation/agent-workflow.md). A demonstration on the corpus entry
`aerospace/projectile_sign_mutant` is in
[software/examples/investigate](software/examples/investigate/README.md).

## The agent workbench

```sh
aporia agent <project> --objective "…" --provider scripted:<transcript>|http(s)://host/v1 \
    [--model NAME] [--api-key-env VAR] [--ca-file FILE] [--allow-exec PROGRAM]… [--allow-write] [--private-home] [--batch]
aporia agent list
aporia agent report <investigation-dir>
```

This is the second slice, and the one the product charter describes: an iterative, supervised
investigation. The agent inspects a real project through a registry of tools — files, search,
dependencies, tests, experiments, results, read-only Git context, and the instrument — proposes a
plan grounded in what it read, and waits for you to approve the scope before anything runs. After
that it keeps going: it runs what was approved, reads the results, decides what to do next, keeps a
backlog of the work it found but did not do, can change files in its own copy of the project, and
compares before and after. You can talk to it between turns, approve or refuse, and watch what it
does. Every decision and every result is recorded.

The contract is in [documentation/agent-workbench.md](documentation/agent-workbench.md), and the
demonstration — a small numerical project with a real defect, fixed and measured in the workspace —
is in [software/examples/agent-demo](software/examples/agent-demo/README.md).

The research question below belongs to the instrument, not to the agent: it is a measured claim about the
Trust Atlas, and the agent does not change the evidence model it uses.

## The research question

Stated as a hypothesis to be measured, not a claim. It was rewritten on 2026-10-06 after a prior-work
pass ([`documentation/prior-work.md`](documentation/prior-work.md)), which found that the question this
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
[`software/benchmarks/results/README.md`](software/benchmarks/results/README.md). E2's substance, in one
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

## What is here

```
software/crates/
  aporia-ir         A-IR: three-address instructions, operands, counted loops, dimension algebra,
                    canonical text form with bit-exact literals
  aporia-dsl        the Aporia language: lexer, parser, unit checker, lowering to A-IR
  aporia-runtime    scalar interpreter (the reference meaning),
                    f64/f32 modes, traces, flags
  aporia-numerics   double-double arithmetic, ulp/relative/cancellation metrics, splitmix64,
                    a reference evaluator that shares no arithmetic with the runtime
  aporia-properties probes, constraints, divergence, declared relations, inferred patterns,
                    sensitivity
  aporia-evidence   five evidence channels, calibration by excess over typical, correlation-aware
                    noisy-OR fusion with provenance discounting
  aporia-boundary   the Trust Atlas: adaptive bisection whose cells keep their measurements,
                    labelling policy, boundary bands, CSV
  aporia-search     acquisition families, Halton sampling, UCB meta-policy, the budgeted campaign
                    driver, two-stage risk, findings
  aporia-minimize   counterexample minimisation: ddmin over parameters, per-axis interval bisection,
                    significant-digit reduction — each accepted only after re-verification
  aporia-store      run archives: manifest, SHA-256 digests, fixed-record observations, findings,
                    atlas CSV, bit-exact replay against the archive's own A-IR, and the comparison
                    of two stored runs
  aporia-bench      the measurement harness: corpus registry, ground truth, metrics, strategy
                    comparison, verdict, explanation
  aporia-adapter    the external-computation boundary: a child program, its line protocol, its
                    failure modes, and an example solver to copy
  aporia-sandbox    the investigation workspace and the execution boundary: a complete copy with a
                    digest per file, path containment, argv-only execution, timeouts, output caps, a
                    scrubbed environment and, on Linux, a measured private view (read-only toolchain,
                    private home, no network, a seccomp filter, a Landlock ruleset and, where
                    delegated, a cgroup), on macOS a probed Seatbelt profile, and on Windows a probed
                    AppContainer inside a job object; each reports per protection whether it was enforced, unsupported,
                    degraded or refused, and the view fails closed where it cannot be built
  aporia-hardening  the platform calls the sandbox needs that have no safe wrapper: on Linux a seccomp
                    system-call filter (denylist, and a measured allowlist) and a Landlock ruleset, on
                    Unix closing inherited descriptors, on Windows an AppContainer profile with per-path access grants and a job object. The one crate in the
                    workspace allowed `unsafe` (each use has a safety argument), and it depends only on
                    `libc` and `windows-sys`; the rest of the workspace still forbids it
  aporia-agent      the application layer: inspect, plan validation and evidence grounding, the
                    provider boundary (scripted and local HTTP), the orchestrator, the hash-chained
                    investigation journal and the host-generated report
  aporia-cli        the command line: `aporia run <model.ap>` (optionally `--program`, `--archive`,
                    `--numerical-every`, `--differential-every`),
                    `aporia replay`, `aporia report`, `aporia compare`, `aporia bench`, and
                    `aporia investigate`
software/benchmarks/  the corpus of models with declared ground truth (`aporia-bench list`
                    prints every entry), the frozen protocol files the
                    experiments read before they run, and the committed measurements
software/examples/    external programs in other languages and the models they answer for —
                      `beam.py` (Python 3, standard library only), `beam.ap`, and a human-authored
                      investigation transcript for the first end-to-end demonstration
software/scripts/     dev-env, test runner, lint gate, and the gate that build-verifies every
                      committed tree
documentation/        product charter, agent workflow, architecture, adapter protocol,
                      reproducibility, portability, prior work, contributor guide, limitations —
                      the developer-facing docs, tracked and public
.github/              the CI workflow and the issue and pull request templates
```

To contribute, see [CONTRIBUTING.md](CONTRIBUTING.md); to report a security problem, [SECURITY.md](SECURITY.md);
for what changed and what a record's reader does with an older one, [CHANGELOG.md](CHANGELOG.md).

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
[`documentation/portability.md`](documentation/portability.md) states which platforms have actually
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
accounting. The contract is [`documentation/adapter-protocol.md`](documentation/adapter-protocol.md),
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
[`software/benchmarks/results/README.md`](software/benchmarks/results/README.md).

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
[`documentation/prior-work.md`](documentation/prior-work.md); it narrowed the question rather than
answering it.

Everything above is described as it is: the repository keeps its failed experiments and its corrected
documentation in the open rather than presenting only what worked.
[`documentation/limitations.md`](documentation/limitations.md) is the full list of what this cannot yet
support a claim about.

## License

MIT — see [LICENSE](LICENSE).
