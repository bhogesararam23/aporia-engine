# Benchmark corpus

APORIA's claims are measurements, and a measurement needs a known answer. This corpus is the set of
answers: small scientific models written in the Aporia DSL, each with a `truth.json` that states
where the model really stops being trustworthy and why.

Nothing here is downloaded. Every model was written for this project, so the licence is the
repository's MIT and there is no attribution obligation. External families (SciMLBenchmarks,
OpenMDAO examples, NASA NTRS, NIST Matrix Market) are the intended source for later entries and are
recorded as *not yet used* rather than credited in advance.

## Layout

```
benchmarks/
  registry.json                 families, entries, fault classes covered and not covered
  protocols/<id>.json           an experiment specified in full before its corpus or its arms existed
  <family>/<name>/model.ap      the computation, in the Aporia DSL
  <family>/<name>/truth.json    the ground-truth region, its boundaries, and the derivation
```

## Experiment protocols

A results file says what was measured. A protocol file says what was *going* to be measured, and it
has to exist first: a metric chosen after the arms are read is not a metric. `protocols/` holds them:
the arms, the entry list, the budgets, the seeds, the rates, the deciding statistic and the decision
rule, written down before the corpus they name exists.

The runner reads them, which is what makes them more than a note. `aporia-bench run --plan
protocols/<id>.json --arm <name>` takes its whole definition from the file, refuses any command-line
flag that would shape what is measured (`--budgets`, `--seeds`, `--only`, `--ablate`, the sampling
rates), requires the arm to be named rather than guessed, and writes the protocol id and arm into the
results document. A protocol file with no `primary_metric` is refused outright: without a written
decider it is a plan, not a pre-registration.

`protocols/e1-geometry.json` is the geometry experiment — whether the channel ablation's finding that one channel suffices
transfers to corpus entries whose geometry does not match the atlas's axis-aligned partition. It was
committed on 2026-10-08, and the entries its `entries` list names did not exist when it was written
and are authored against it, not the other way round. Its arms, budgets, seeds and rates are the channel ablation's,
unchanged on purpose: the only variable is the shape of the truth.

`protocols/e1-3b-trust-resolution.json` is the trust-rule experiment — whether a truth-blind tightening of the trust rule
stops `TRUSTED` covering a violated region, and what that costs in UNKNOWN area and in localisation. Its
schema is `aporia.protocol/draft-1`, deliberately, and its `entries.run` is empty: the rule variants the
arms name need an instrument dimension that does not exist yet, and the resolvable corpus the metric
measures has not been authored. So the runner refuses it twice over — first by schema name, then by the
empty list — and `tests/protocol.rs` checks both refusals plus the one thing that must still be true
underneath them: with the schema promoted and three existing entries handed to it, the file parses as a
protocol with its eight arms and its frozen plan intact. A freeze that could be run early is a freeze
that can be quietly amended by the first run; this one becomes runnable only in a commit that fills the
list, and that commit is not allowed to contain a measurement.

`protocols/e1-4-resolution-demand.json` is the certification-scale experiment — whether the fault is the *scale* at which certification is
granted rather than the requirements a quiet leaf meets, and whether a fourth label carries information UNKNOWN
does not. It is the first `aporia.protocol/3`, which is what its schema number is for: a /3 file must register
its control entries inside `entries.run` (the trust-rule experiment's freeze named none, so its fourth quantity was unmeasurable and
this one is not), must state the certification bar it measures against, must keep every result-affecting rule out
of the plan's shape so the identity covers it, and must give its primary metric a denominator and an aggregation
rather than a name. That schema is also why this file could be committed before `granular/fit_band` existed: the
reader accepts a freeze whose entries are absent and refuses one whose decision is vague. Note that the paragraph
above describes `e1-3b-trust-resolution.json` as it was at its freeze — its schema was promoted and its list
filled in `d89142b`, and eight arms were measured under digest `ea5b9d7140131dc9`, so the file now cited as
unreadable is the one `results/README.md` reports.

`protocols/e1-5-spatial-uncertainty-cost.json` is the spatial-uncertainty experiment — whether unsupported regional certification is a
phenomenon of spatial scale at all, and if so whether the scale that matters is a leaf's size or the density
of evidence inside it. It is the first `aporia.protocol/4`, and the one thing that schema adds is a frozen
`pilot`: the certification-scale experiment's stopping rule described a pilot of one entry and two budgets, its runner refuses every flag
that shapes a measurement beside `--plan`, and so the pilot had no way to be smaller than the experiment and
ran it whole. A `/4` file states the scope and `--pilot` reads it from the file, which can only narrow the
plan in the four dimensions the plan already declares. Its primary metric divides by the entry's own declared
region rather than by the domain, because the survey in `analysis/e1-5-region-column-survey.json` measured
the whole certified over-claim of the committed corpus at 0.000171 of a domain whose regions cover 0.1609 of
it; its two cost rules are a break-even exchange rate and a withdrawal bound rather than the absolute area
ceiling the certification-scale experiment had; and its ten outcomes include the one the certification-scale experiment's seven left unwritten — an arm that cuts the
metric to zero, holds every other guard and pays more in blindness than it removes. It was committed naming
four entries that did not exist yet; they are authored now, and `tests/e15_protocol.rs` checks that every
name the freeze carries is answered by the corpus and classified the way the freeze claims it is.

## What a `truth.json` says

`regions` is a union of axis-aligned boxes in the model's own parameter names. A point inside one of
them is a point where the model is genuinely wrong, by the derivation quoted in the file. Boxes were
chosen over an arbitrary predicate because a box is checkable: `aporia-bench verify` evaluates the
model on a dense grid and refuses a corpus entry whose declared boxes do not match what the model
actually does. The declared boundary values come next to them, with a tolerance, which is what the
boundary-precision metric is measured against.

Three shapes are deliberately included because each breaks something:

- **A control** (`aerospace/projectile_clean`, `control/symplectic_spring`,
  `electromagnetics/coupled_coils`) has no region at all. Anything APORIA calls suspicious there is a
  false positive, and that is the only way to find out. `coupled_coils` controls a specific sensor: its
  `check symmetric(reactance wrt (turns_a, turns_b))` holds mathematically everywhere, so it is the
  entry that the swap probe runs on, and it is written left-associated on purpose — the probe has to
  survive the last-ulp differences the evaluator produces (measured on this model: 159 of 160 swaps
  bit-identical, one differing by 1.1677e-16) without turning them into suspicion.
- **A narrow band** (`analytic/reciprocal_bound` at 2e-6 wide, `electromagnetics/rlc_resonance`)
  tests whether the search spends evaluations where it matters. A coarse atlas should report
  UNKNOWN here, not TRUSTED.
- **A curved boundary** (`ode/euler_decay_2d`, where instability needs `k*dt > 1`) is a hyperbola that
  an axis-aligned partition can only stair-step. The corpus declares the inner approximation as
  boxes and says so, so the reported cell count is the price of that representation rather than a
  mystery.

## Fault classes

The specification's fault library (§20) is the checklist. Covered today: sign error, boundary
condition, unit mistake, cancellation, time-step sensitivity, state-update ordering, overflow,
incorrect domain assumption. Not covered yet: incorrect constant, incorrect stopping condition,
normalisation, scalar/SIMD and CPU/GPU divergence — the last two need the CUDA backend, which
cannot be built or measured on this machine.

`mutants/unit_mistake` is the interesting one of the bunch, because the correct answer is that
APORIA never executes it: the unit checker rejects `km^2/h^2 / (m/s^2)` compared against a bare zero
at compile time. A fault class that becomes a type error should not be counted as a detection
success by a runtime search.

## Reproducing a run

`aporia-bench` writes an experiment archive for every run (see `software/crates/aporia-store`), and
the recorded numbers in `results/` came from those archives, so a claim in this repository can be
replayed rather than trusted.
