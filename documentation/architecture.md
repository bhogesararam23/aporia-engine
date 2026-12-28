# Architecture

APORIA is two programs in one binary: an **agent**, in which a language model investigates a project under rules the
host enforces, and an **instrument**, which maps where a computation can be trusted and has no model in it. The agent
can start the instrument like any other program. This page describes the design as it is; where a step exists but has
not been measured broadly, it says so. Unfamiliar words are in the [glossary](glossary.md).

- [The agent](#the-agent)
- [The instrument](#the-instrument), from [the language](#the-language-and-a-ir) to [replayable
  archives](#minimisation)
- [Which crate holds what](#the-crates)

## The agent

```mermaid
flowchart LR
    person([Person])
    model([Model server])
    project[(Project)]
    subgraph host [aporia, the host]
        session[Session]
        engine[Engine: budgets, scope, checks]
        tools[Tools]
    end
    subgraph record [Record, a directory]
        workspace[(Workspace copy)]
        journal[(Journal, hash chain)]
        report[Report]
    end
    sandbox[[Private view: a program runs here]]

    person <-->|approve, refuse, message| session
    session <--> engine
    engine <-->|chat with tool calls| model
    engine --> tools
    project -->|copied once, then only read| workspace
    tools -->|read, edit| workspace
    tools -->|start an approved program| sandbox
    sandbox <--> workspace
    engine -->|every event, before it takes effect| journal
    journal -->|written by the host| report
```

Four rules shape it:

- **The model asks and the host decides.** The model never runs anything. It asks for a tool by name, and the host
  checks the arguments, the approved scope and the budget first.
- **The journal comes first.** An event is recorded before it takes effect, so a session that was killed goes on from
  its journal, and a call that may have run halfway is reported as interrupted instead of run again.
- **What a program can reach does not depend on the model or on the program.** The kernel enforces it, and the view is
  tested from inside before the program's first instruction. A view that cannot be built means that the program is not
  run.
- **The report comes from the journal.** The model's own summary is in a section that says so.

One turn, once a plan has been approved:

```mermaid
sequenceDiagram
    participant M as Model
    participant H as Host
    participant V as Private view
    participant J as Journal
    H->>M: conversation, and the tools allowed now
    M->>H: run_command python3 experiment.py
    H->>J: the call was requested
    H->>H: known tool? valid arguments? in the scope? budget left?
    alt refused
        H->>M: the reason, as the tool's result
    else allowed
        H->>J: the call has started
        H->>V: start, with a timeout and resource limits
        V->>H: exit status, output, what was enforced
        H->>J: the result, as I3
        H->>M: the result, and its id to cite
    end
```

[The agent workbench](agent-workbench.md) has every tool, permission and check, and
[decisions](decisions.md) has the reasons.

## The crates

An arrow means "depends on". A dependency that already follows from a longer path is not drawn. `aporia-cli` depends on
most crates; only its four main ones are shown. A test compares this picture with the crates' `Cargo.toml` files.

```mermaid
flowchart TD
    cli[aporia-cli: commands and exit statuses]
    cli --> agent
    cli --> bench
    cli --> adapter
    cli --> verdict
    web[aporia-web: the same answers for a page in a browser]
    web --> verdict

    subgraph application [The agent]
        agent[aporia-agent: engine, tools, provider, journal, report]
        sandbox[aporia-sandbox: workspace copy, private view]
        hardening[aporia-hardening: system calls, in unsafe code]
        agent --> sandbox --> hardening
    end

    subgraph instrument [The instrument]
        bench[aporia-bench: corpus and measurements]
        search[aporia-search: campaign]
        minimize[aporia-minimize]
        properties[aporia-properties: channels]
        evidence[aporia-evidence: calibration, fusion]
        boundary[aporia-boundary: the atlas]
        numerics[aporia-numerics: higher precision]
        runtime[aporia-runtime: interpreter]
        verdict[aporia-verdict: what is said about a model, in words, JSON and Lean]
        proof[aporia-proof: rules proven for every input]
        kernel[aporia-kernel: outward rounding, in Rust and assembly]
        dsl[aporia-dsl: the language]
        adapter[aporia-adapter: external programs]
        ir[aporia-ir: A-IR]
        bench --> dsl & search & minimize
        search --> boundary & properties
        minimize --> properties
        properties --> evidence & numerics & runtime
        numerics --> ir
        verdict --> proof & dsl & numerics & runtime & store
        proof --> ir & kernel
        boundary --> ir
        runtime --> ir
        dsl --> ir
        adapter --> runtime
    end

    store[aporia-store: archives, digests, JSON]
    agent --> store
    sandbox --> store
    search --> store
    adapter --> store
    store --> boundary & evidence & runtime
```

`aporia-agent` and the instrument's crates do not depend on each other: the agent starts the `aporia` binary and reads
the archive it leaves. [The developer guide](developer-guide.md#the-crate-edges-and-why-they-are-that-way) gives the
reason for each edge.

## The instrument

The sections from here on follow one run, in the order it happens.

```mermaid
flowchart LR
    ap[model.ap] -->|language| air[A-IR]
    air -->|who computes| run[Executor]
    run -->|what was seen| obs[Observations]
    obs -->|what it means| ev[Evidence]
    ev -->|where trust ends| atlas[Atlas]
    atlas -->|what to report| finding[Findings]
    finding -->|proof| archive[(Archive)]
    atlas -->|where to look next| run
```

## The language and A-IR

`aporia-dsl` lexes, parses, checks and lowers; `aporia-ir` is the only interchange format after that.
Three-address instructions, counted loops, `state`/`advance` for integration, `watch` for traces,
`require` for the author's own contract and `check` for declared behaviour (monotonicity, scaling as a
power, symmetry, conservation, a Lipschitz bound).

Two things about it are load-bearing:

- **Units are dimension *and* exact SI scale.** `km^2/h^2 / (m/s^2)` compared against a bare zero is
  rejected before anything executes. This is not pedantry: a scale mismatch is the most common way a
  scientific model is wrong and the easiest to miss, because the numbers still come out.
- **A-IR has a canonical text form with bit-exact literals.** An archive stores that form and replay
  re-parses it, so "the same model" means the same bytes, and a float in a model cannot drift through
  a round-trip.

`aporia-ir::verify` is the gate every backend trusts. It refuses what cannot be executed or sampled
rather than computing something meaningless: a model with no blocks, an operand that points outside
the instruction list, a rule on a value that was never declared, a parameter domain that is unbounded,
inverted, empty or holds a non-finite choice. The unbounded-domain refusal is recent and measured: an
`input x in [0, inf]` used to produce a coverage line of `NaN`, a third of the run's evaluations
outside every leaf, and a SUSPICIOUS finding printed at risk 0.000 with no evidence behind it.

## Execution

`aporia-runtime`'s `Executor` trait is the boundary: `execute(&mut self, model, x, cfg) -> Outcome`,
plus two capability questions — `varies_with_precision()` and `has_reference_path()`. Two
implementations ship:

| executor | what it is | capabilities |
|---|---|---|
| `Interp` | the scalar interpreter, the reference meaning of A-IR | precision varies, reference path exists |
| `Program` | a child process, one JSON request and response per line | neither: asking it about precision would measure whether it ignores a field it was never sent |

The capability flags describe the *execution path*, not the model. A model the interpreter cannot run
at all — one containing `Opaque`, the instruction that means "some program answers this" — is caught at
the input boundaries that can report a refusal: `aporia run` before spending a budget, and
`aporia-bench`'s corpus gate. `aporia_search::run` does not check, deliberately: it has no way to
decline a budget it was handed, and returning a half-spent campaign as a refusal would be inventing a
result.

An `Outcome` carries outputs, traces, flags (`nan`, `inf`, step-limit) and the instruction steps
executed. A program that stops answering produces non-answers — every declared output NaN — which the
divergence channel reads as a fact about that point, and the exit status reports as an incomplete map
rather than as a result.

## Evidence

`aporia-properties` turns executions into evidence items; `aporia-evidence` decides what they mean.

Five channels, each with its own noise floor: **Behavioral** (how outputs move when inputs move —
declared relations, inferred patterns), **Physical** (did a declared rule hold, did anything leave the
reals), **Numerical** (does the answer depend on rounding — f64 against f32 at the same coordinates),
**Differential** (do two independent execution paths agree), **Sensitivity** (did a tiny input change
produce an implausible output change).

Every item names the observations it was made from. That is not bookkeeping: the cell a finding is
charged to is decided by which observations it names, and a relation measured as "every observation in
the experiment" once put a correct model's whole domain into SUSPICIOUS because one power-law exponent
came out 0.02 from the declared value.

Then two steps that make the numbers commensurable:

- **Calibration by excess over typical.** `scale = median(magnitudes)` per *claim stratum*, clamped by
  a noise floor and a `MIN_SCALE` guard, and `strength = 1 − exp(−(m/scale − 1))`. Absolute evidence —
  a violated `require`, a NaN — is strength 1.0 by construction and skips calibration. A channel whose
  readings are pure noise therefore gets ~0 strength rather than a loud opinion.
- **Correlation-aware noisy-OR fusion.** Two channels that fire together on the same observations are
  not two findings; the correlation matrix is measured from the run, and provenance discounting stops a
  single measurement being counted through several sensors.

Fusion is a calibrated noisy-OR over measured correlation; a new channel that is not in that matrix is
a channel *assumed* independent, which is a claim, not a default.

## The Trust Atlas

`aporia-boundary` keeps a forest of axis-aligned cells over the declared domain. Each cell keeps its
own measurements — samples, risk sum and maximum, which channels spoke, which channels were *applied*,
how many absolute facts — because a label that cannot be re-derived from the evidence under it is a
colour on a map.

Bisection happens where it buys something: refinement is driven by risk spread and by
`refine_below`, so cells that are uniformly boring are not subdivided, and a coarse cell is labelled
coarse rather than being allowed to imply resolution it did not pay for.

`Policy` decides the three labels. A cell is SUSPICIOUS only when it looks troubled in aggregate *and*
some single evaluation inside it either holds an absolute fact or was seen the same way by two
independent channels (`suspicious_channels = 2`): a loud single-channel measurement is a lead, not a
finding, and that rule removed the last false positives on the controls. A cell is TRUSTED only when it
has enough samples and enough channels have actually been *applied* to it; everything else is UNKNOWN.
`TRUSTED` never means proven correct — it means no current evidence of a problem under the tested
assumptions and evidence model.

Two recent fixes are worth naming because they were invisible defects: a **discrete choice axis** was
being bounded in index space while the sampler returns option values, so 38 of 120 measurements in a
real model fell outside every leaf; and the loss had no signal, since `locate` answered "leaf 0" for
anything it could not place. Now `leaf_of` returns an `Option`, unplaceable measurements are counted in
`coverage.unplaced`, and that count reaches the report, `summary.json` and `compare`. A cell whose mean
risk is not a number is now labelled UNKNOWN rather than falling through every comparison against NaN
into `Trusted`.

## Adaptive search

`aporia-search` runs the campaign: budget, sampling, acquisition, two-stage risk, findings. Six
acquisition families — Random, Coverage (a Halton sequence), Boundary, Uncertainty, Sensitivity,
Contradiction — and a UCB meta-policy over new information per evaluation, plus a seventh variant that
is not an evidence-driven family at all: **LevelSet**, APORIA's level-set baseline. **All four
strategies are the same driver with a different rule for placing a point**, which is what makes a
difference in outcome a statement about where points were placed and not about the code that placed
them.

LevelSet reads one scalar per placed point: `aporia_properties::level`, the signed distance to the
tightest rule the model itself declared (`require y >= 0`, `require finite(z)`), positive inside,
negative outside, scaled by the same residual the physical channel reports a violation in. It then
places the midpoint of the widest bracket that straddles that level inside the coarsest atlas leaf
holding both sides. It uses no calibration, no fusion, no correlation and no acquisition-family choice,
so it is the competitor that needs none of the instrument — the shape the excursion-set and AK-MCS
literature works with, implemented minimally and interpretably rather than as a Gaussian process. Three
things follow and are part of the design rather than accidents: it needs a model that declares a rule it
can cross, so an entry with only `check` relations gives it nothing and it degrades to the coverage
design instead of inventing a boundary; its resolution is bounded by the atlas's `max_depth`, not by its
own bisection; and the *map it reports* is labelled by the same shared instrument as every other arm,
because a strategy chooses where to go and does not decide what the evidence means.

Two-stage risk is the reason the map and the report agree: `online_risk` is what the search could see
while it was looking, and `final_risk` is measured again after the whole record set exists, because
some evidence — a declared relation, an inferred pattern, a sensitivity reading against the
experiment's own distribution — only exists at the end. A `remeasure` pass relabels every cell from the
finished evidence and costs no executions, since it re-arranges measurements already paid for.

Sampling is charged honestly: every probe star, precision pair, reference evaluation and symmetry swap
consumes budget. That is why wiring the differential channel moved control cleanliness from 73 to 49 of
90 sweeps *without its evidence ever firing* — the budget moved, so the trajectory moved, so the one
cell holding a marginal reading moved. This project calls that a ladder methodology problem and records
it rather than tuning the rate that flatters the table.

## Minimisation

`aporia-minimize` shrinks a failure to the part that causes it: ddmin over parameters, then per-axis
interval bisection, then significant-digit reduction — in that order, because each step's claim is
stated in terms the previous one produced. Every reduction is accepted only after the resulting case is
re-verified against the oracle, so the output is a description that still fails, or nothing.

A `Case` is three states per parameter — pinned, band, dropped — and each is a claim checked at the
sample points that make it. A dropped parameter means "the failure survived samples across its whole
declared domain", *not* "the failure is independent of it", and `Case::witnesses()` lists exactly what
was executed so a reader can see the basis for the claim. Turning a drop into a proof needs symbolic
reasoning about the model, which this project does not claim to do.

The oracle is an input (`Oracle::query(x, engine) -> Verdict`, where a `Verdict` carries the answer *and
the model executions it cost*). Two ship: `FailureOracle` asks whether a declared rule fails — one
execution per answer — and `aporia-bench`'s `RiskOracle` asks whether the report would still flag the
point, against the campaign's own frozen calibrator, correlation and per-axis slope reference,
restricted to the channels the finding was actually made of. The second costs several executions per
answer, and the published column now reports both units rather than guessing the factor.

The `Executor` is a parameter of the question, not a field of the oracle, and that split is the
design. An oracle must be a function of the point alone — `&self` is what says so — while an execution
may be a live child process whose next answer depends on state it holds, which is why
`Executor::execute` takes `&mut self` in the first place. So `minimize` threads the caller's path
through every verification, and neither minimiser reaches for `interp::run` on its own. A finding
discovered in an external program is shrunk and re-checked by that program: verified by APORIA's
interpreter, it would be a statement about arithmetic the model's own program never performed — for a
model declaring an `output` the A-IR does not compute, the interpreter answers NaN, NaN violates the
declared rule everywhere, and the reduction would correctly conclude that no parameter matters about a
computation that does have one. The adapter tests run both paths on the same finding and assert they
disagree.

Capabilities travel with the path. `varies_with_precision()` and `has_reference_path()` gate the
Numerical and Differential channels in the campaign, and `RiskScorer` inherits the same limits from the
executor it is handed: a program's campaign has no second rounding and no second implementation, so its
findings are minimised against Physical and Sensitivity, which a program *can* answer. A scorer built
from one path and asked of another answers nothing — `Reading::unmeasurable` — rather than fusing fewer
items and returning the lower score that follows, because a reduction graded by a question the report
never asked is not a smaller version of the finding.

A finding made only of a declared relation is not minimisable by the risk oracle: a relation is judged
over the whole record set, and rebuilding it from a candidate's three-point neighbourhood would produce
a *louder* claim than the report made. The oracle refuses, and a test asserts it refuses.

## Turning a channel off, and what that is for

`Config.silenced` is a channel mask, and what it does *not* do is the point: it drops readings where
they are produced, after the execution that would have produced them has been charged. Ablating a
channel therefore changes what the instrument is allowed to conclude and not what it paid, which is the
only basis on which two arms of an evidence comparison are commensurable. The mask is applied before
calibration — a silenced channel must not move the fitted scales or the measured correlation either —
in the online pass and in the retrospective one where the Behavioral relations are computed over the
whole record set, and to the "which channels were applied" mask the labelling policy consults, so
`min_channels` cannot be satisfied by evidence the arm was blind to. `aporia-bench` exposes it as
`--ablate behavioral,differential`, records the list in the plan, and so in the measurement identity:
an ablation arm writes its own results file and cannot overwrite the arm it is compared against.
Silencing every channel is refused at the command line; the test for what would otherwise happen is the
one that shows an arm blind to everything labels the domain UNKNOWN rather than trusting it.

Every results row carries what each channel actually did on that campaign: `applied` (executions the
channel's measurements ran on), `computed` (items it produced before the mask dropped anything),
`readings` (items the arm kept), `strong` (kept items reaching the report's own loudness bar under
that campaign's final calibrator), `findings` (findings carrying it) and the `silenced` bit. The six
counts exist so that three situations which read identically as "zero" stay three different facts: a
channel that never ran, one that ran and had nothing to say, and one that was silenced *after* it had
something to say. They are derived from the campaign's own records rather than from the requested
mask — a census computed from the mask could not distinguish the third case from the second, and the
difference is what the channel ablation's nulls are interpreted against. `aporia bench explain` prints the same table.

One asymmetry to read deliberately: `findings` counts *findings that carry the channel*, not readings,
and a relational reading names every observation it compared — so one Behavioral reading about one
declared relation can be carried by many findings, and a small `computed` next to a large `findings`
is the shape of a relation measured over a whole record set, not a contradiction.

The comparison itself lives in `aporia-bench::e2`, deliberately apart from the strategy comparison:
strategy arms differ in where they placed points, evidence arms differ in what they were allowed to
conclude at the same placements and the same charge. It pairs an ablated arm with the full arm on
entry, seed and budget, refuses documents whose plans differ in anything except the mask or whose
pairs charged different evaluations, and reports each quantity in one of four states — same, changed,
not measurable, not applicable — because a boundary an arm produced no band for is not a boundary
with zero error, and a control has no regions to localise. The `--json` form carries the same
comparison for machines.

## The application layer: how it began

This section describes the first slice of the agent, `aporia investigate`, added on 2026-10-29: two crates and one
command, with the instrument behind a process boundary. `aporia agent` grew out of it and is described
[above](#the-agent); what is said here about crates, dependencies and the instrument's process boundary still holds.

```
project ──▶ inspect ──▶ propose ──▶ approve ──▶ execute ──▶ interpret ──▶ record
              (host)     (model)     (person)    (host)      (model)       (host)
                                                    │
                                                    └── aporia run <model.ap> ── archive
```

`aporia-sandbox` owns the workspace: a complete copy of the source (or a named refusal), a SHA-256 for
every copied file, path containment after canonicalisation, argv-only execution with no shell, a fixed
working directory, a scrubbed environment, a per-command timeout, and a bounded retention window whose
digest still covers every byte read. It writes no JSON and knows nothing about models.

`aporia-agent` owns everything above that: the provider boundary, inspection facts, the plan schema and
its refusals, the orchestrator state machine, the investigation journal and the host-generated report.
The provider trait is the only seam a language model touches. Two implementations exist: a scripted
transcript (a test double and the offline demonstration, labelled as such in the record) and an
OpenAI-compatible HTTP endpoint with a hand-written client (no dependency). The workbench adds an
HTTPS provider on the same wire code, using the platform TLS library through `native-tls`, which is used
only for HTTPS. `aporia agent` and `aporia investigate` open their provider through one `ProviderSpec`.
`aporia-sandbox` names one more dependency, on Unix only: `rustix`, the safe wrapper for ending a process
group (the workspace forbids `unsafe`). It is a new crate in a Linux build; on macOS it was already there
through `native-tls`'s own dependencies. On Unix and Windows it also names `aporia-hardening`, a workspace crate that
depends only on `libc` (Unix) and `windows-sys` (Windows) and holds the seccomp filters (a denylist and a
measured allowlist), the Landlock ruleset, the closing of inherited descriptors and the Windows job object.
It is allowed `unsafe`, because those calls have no safe wrapper in `rustix`. Two more crates are: `aporia-kernel` calls a
block of assembly, and `aporia-web` takes a text out of the memory that a page in a browser wrote it into. The filters are
data with a reference interpreter, so what they refuse is tested without a kernel, and the kernel tests apply
them in a child process.

`aporia-cli` adds `investigate` and `investigate report` and keeps its existing role: words, permissions
and exit statuses. The plan is printed and refused unless `--approve` is given or stdin is a terminal.
`--allow-exec` names the bare programs an `exec` task may run; with none, every exec task is rejected
before approval. Model turns, tool calls and wall-clock time are host-enforced budgets; exhaustion
produces an explicitly incomplete record rather than a delivery.

The host executes the approved tasks. The model cannot add a task after approval, and a follow-up it
believes in is recorded as a suggestion, not run. Every gap must cite inspection fact ids; every finding
must cite fact or task-result ids the host recorded. That is the structural part of "grounded
recommendations": a recommendation that cannot point at evidence never reaches approval.

The instrument is called as a program, not linked as a library. `instrument_run` starts the `aporia`
binary in the sandbox and records the archive manifest's path, digest and file count; the agent never
reads the in-memory atlas. The archive is the contract a later reader can replay, and linking the
analysis crates would let the agent bypass it. The instrument therefore stays the same deterministic
artefact described in the rest of this page; the agent adds orchestration, permissions and a record
around it, not a second evidence model.

The record is a directory whose `journal.jsonl` is a SHA-256 hash chain and whose `manifest.json` is
written last. It carries the inspection, the proposed plan, the approval decision, each task's real exit
status and captured streams, each finding's kind and evidence ids, and the sandbox copy's digest. The
human report is generated by the host from those events, not from model prose. `aporia investigate
report` verifies the chain and the recorded sandbox digest and prints the report without executing
anything; a changed byte exits `5`.

Not in this slice: a graphical workbench, an automatic patch-and-verify stage, model-driven expansion of
an approved plan, an operating-system jail, vendor-specific provider adapters, and command replay. (HTTPS to an
OpenAI-compatible endpoint arrived with the workbench and both commands use it.) The exact limits
are kept in [limitations.md](limitations.md#the-agent-workflow-first-slice) and
[agent-workflow.md](agent-workflow.md).

## Where each concern lives, and why that matters

`aporia-cli` contains rendering and exit statuses. `aporia-bench` contains the corpus, the truth gate,
the metrics, the results identity and the ablation comparison. `aporia-store` contains the byte contract and the comparison.
`aporia-agent` contains the only model-facing code, the plan refusals, the investigation state machine
and the investigation record; `aporia-sandbox` contains the copy and the process limits. There is
exactly one `StoredFinding` constructor, one campaign configuration serializer, one number
encoding, one strategy vocabulary, one archive layout, one plan validator and one journal writer. Every
bug in this project's own correction list came from a place where two callers described the same thing
independently — which is the reason this sentence is in the architecture page rather than only in the
guide.
