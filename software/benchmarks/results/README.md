# Measurements

This directory holds the output of `aporia-bench run`, and this file explains what those numbers say —
including where they say the method does not work, and where an earlier version of this file said
something the data does not support.

The files, the protocols and parts of the text below use short codes. They are frozen, because the codes are part of what
was registered before the runs. Elsewhere in the documentation the experiments have names:

| name | code | protocol |
|---|---|---|
| the baseline comparison | E1 | before protocols were files |
| the channel ablation | E2 | before protocols were files |
| the geometry experiment | E1.1, E1.2, E1.3 | `e1-geometry` |
| the trust-rule experiment | E1.3b | `e1-3b-trust-resolution` |
| the certification-scale experiment | E1.4 | `e1-4-resolution-demand` |
| the spatial-uncertainty experiment | E1.5 | `e1-5-spatial-uncertainty-cost` |
| the evidence hypothesis, the artefact hypothesis | H1, H2 | |

Every `results-*.json` in this directory is listed in the table below, and
`cargo test --release -p aporia-bench --test results_index` fails when a file is missing from it or a
row names a file that is not here. The E1 ladder below is retained as the strategy comparison, E2 as the
evidence ablation that tests H1, the eleven `e1-geometry` documents as the same ablation run against a
corpus whose regions are not axis-aligned, the eight `e1-3b-trust-resolution` documents as the first
experiment whose second axis is the rule that decides when a leaf may be called trusted, and the four
`e1-4-resolution-demand` and four `e1-5-spatial-uncertainty-cost` documents as the two experiments that
put a scale requirement on certification.

None of the files is dispensable: the E1.4 and E1.5 reproduction gates re-measure published arms and
compare them with these bytes, so moving a file out of the tree (to a release asset or LFS) would turn a
check that runs in a clean checkout into one that needs a download. The size (about 40 MB in the working
tree, a small fraction of that in the packed repository) is the cost of that. `aporia-bench verdict`
already takes any path, so a copy kept elsewhere is read the same way.

| file | what it is |
|---|---|
| `results-1791114389.json` | the first measurement, from the pipeline as of `7b9e777` |
| `results-1791123062.json` | after the evidence-semantics and atlas-labelling work in `8d188e6` |
| `results-1791125825.json` | after the `suspicious_channels` corroboration rule |
| `results-1791126020.json` | a single-budget repeat of the corroboration build (`--budgets 640` only), kept because the timing note near the end of this file rests on it |
| `results-1791127362.json` | after findings describing one region were merged into one claim |
| `results-1791142780.json` | differential channel wired, reference evaluations charged, no noise floor |
| `results-1791144581.json` | as above with a `1e-13` differential floor — **byte-identical to the previous row**, which is what exposed the floor as a no-op |
| `results-1791145006.json` | as above with the floor at `1e-9` — again byte-identical, so the floor is not what moved the controls |
| `results-1791146048.json` | differential wired and floored, ladder run at `differential_every = 0` |
| `results-1791150251.json` | declared symmetry wired as swap probes, plus a new symmetry control. Every one of the previous run's 180 sweeps reproduced outcome-for-outcome (see "Wiring declared symmetry") |
| `results-1791153844.json` | the risk-threshold counterexample oracle wired. Across all 189 sweeps the only measured field that differs from the previous run is `counterexamples` (see "The risk-threshold oracle") |
| `results-1791158752.json` | the campaign rewired onto an `Executor` seam. Every measured field of all 945 campaigns is identical to the row above, `wall_ms` except — kept because "this refactor changed no measurement" is a claim that needs its own run rather than an assertion |
| `results-bb424c168dd4.json` | the last three-arm ladder, and the source of every figure in the sections below that speak of "the current run": the oracle now reports its own executions, so a counterexample row carries its call count *and* its model-execution count. Identical to `results-1791158752.json` in every field of every sweep and every outcome except `wall_ms`, and identical in all 341 counterexample rows except their cost columns (see "What a minimisation actually costs") |
| `results-8a74233bf0c6.json` | the E1 pilot: four entries, four arms, budgets 60-500, two seeds, 128 campaigns. Run to find out whether a level-set competitor can be measured at all, and it found one defect no test could have (see "E1" below) |
| `results-bc6d5c38dd15.json` | E1 as specified in advance: the full 22-entry corpus, budgets 40-1280, seeds 1-5, four arms including `levelset`, 420 sweeps, 84 archives all replayed byte-exactly (see "E1: a level-set competitor, and what it did not separate") |
| `results-a5143462383c.json` | E2 full instrument: grid 41, 21 swept entries, budgets 320/640/1280, seeds 1-5; 105 sweeps and 21 archived cases replayed (see "E2: what the five evidence channels bought") |
| `results-2bdd3de41060.json` | E2 −Behavioral, identity `2bdd3de41060` |
| `results-b5844cc16517.json` | E2 −Physical, identity `b5844cc16517` |
| `results-01f13a1fca11.json` | E2 −Numerical, identity `01f13a1fca11` |
| `results-5dcf0dd1f132.json` | E2 −Differential, identity `5dcf0dd1f132` |
| `results-2100f4d867ec.json` | E2 −Sensitivity, identity `2100f4d867ec` |
| `results-7df43489378f.json` | E2 only-Behavioral, identity `7df43489378f` |
| `results-19259edbe3f5.json` | E2 only-Physical, identity `19259edbe3f5` |
| `results-dbd76c01ba88.json` | E2 only-Numerical, identity `dbd76c01ba88` |
| `results-e4c016d7b976.json` | E2 only-Differential, identity `e4c016d7b976` |
| `results-7c174171f2c7.json` | E2 only-Sensitivity, identity `7c174171f2c7` |
| `results-0704da190c01.json` | E1.1/E1.2/E1.3 full instrument: protocol `e1-geometry`, 17 entries named (15 swept, 2 refused), budgets 320/640/1280, seeds 1-5, 75 sweeps, 15 archives replayed (see "E1.1-E1.3") |
| `results-3d9a9266bb80.json` | E1 −Behavioral, identity `3d9a9266bb80` |
| `results-77df45107e71.json` | E1 −Numerical, identity `77df45107e71` |
| `results-085c328014c2.json` | E1 −Differential, identity `085c328014c2` |
| `results-80a82d173196.json` | E1 −Sensitivity, identity `80a82d173196` |
| `results-022bde383614.json` | E1 −Physical, identity `022bde383614` |
| `results-e29495fd5b53.json` | E1 only-Behavioral, identity `e29495fd5b53` |
| `results-03a200e9e593.json` | E1 only-Physical, identity `03a200e9e593` |
| `results-c6842681d33d.json` | E1 only-Numerical, identity `c6842681d33d` |
| `results-e921e2cf0d56.json` | E1 only-Differential, identity `e921e2cf0d56` |
| `results-e78b3bbfc421.json` | E1 only-Sensitivity, identity `e78b3bbfc421` |
| `results-57df85b26d89.json` | E1.3b `full-current-trust`: the reference arm, today's trust rule, identity `57df85b26d89` |
| `results-b27144fd2b06.json` | E1.3b `full-min-channels-2`, identity `b27144fd2b06` |
| `results-5b2cb430341d.json` | E1.3b `full-nonfinite-blocks-trust`, identity `5b2cb430341d` |
| `results-92b377030d57.json` | E1.3b `full-both-trust-rules`, identity `92b377030d57` |
| `results-0926754f96d3.json` | E1.3b `no-physical-current-trust`, identity `0926754f96d3` |
| `results-0b9c90d6963d.json` | E1.3b `no-physical-both-trust-rules`, identity `0b9c90d6963d` |
| `results-3cf4f9cc3d2d.json` | E1.3b `only-physical-current-trust`, identity `3cf4f9cc3d2d` |
| `results-ecc765727d4b.json` | E1.3b `only-physical-both-trust-rules`, identity `ecc765727d4b` |
| `results-bf3964c8d2d9.json` | E1.4 `A-current`, protocol `e1-4-resolution-demand`, identity `bf3964c8d2d9` |
| `results-9a242fe5a8aa.json` | E1.4 `B-demand`, identity `9a242fe5a8aa` |
| `results-2b75924a550c.json` | E1.4 `C-withhold`, identity `2b75924a550c` |
| `results-5b437246799a.json` | E1.4 `D-demand-and-withhold`, identity `5b437246799a` |
| `results-70c361de4f69.json` | E1.5 `A-current`, protocol `e1-5-spatial-uncertainty-cost`, identity `70c361de4f69` |
| `results-d90d9fa0a9fb.json` | E1.5 `B-size`, identity `d90d9fa0a9fb` |
| `results-c43da22fe65c.json` | E1.5 `C-density`, identity `c43da22fe65c` |
| `results-7a1c11fbd1bf.json` | E1.5 `D-density-and-demand`, identity `7a1c11fbd1bf` |

Every `plan` block now records the rates that cost evaluations (`probe_every`, `numerical_every`,
`differential_every`, `symmetric_every`, `refine_every`, `calibrate_every`): a measurement whose
sampling costs are not recorded cannot be compared against one that ran under different ones. The
figures quoted in the sections that describe the three-arm ladder are from
`results-bb424c168dd4.json`; the four-arm figures are in the E1 section below and come from
`results-bc6d5c38dd15.json`. `results-bb424c168dd4.json` is field-for-field identical to
`results-1791153844.json`, the run those figures were quoted from before, apart from `wall_ms` and the
counterexample cost columns — so every detection, localisation, boundary and replay number in the
three-arm narrative is the same number in both files. The older rows are evidence about what each change
did, not separate citable results.

### The differential channel, and a sampling lesson

Wiring the fifth channel — the runtime against the independent double-double reference — produced two
findings worth keeping.

A guard bug of my own. The channel's first noise floor, 1e-13, sat *below* the 1e-12 clamp in
`Calibrator::fit`, so it could not change anything, and that stayed invisible until two full ladder
runs came out identical to the last digit. `MIN_SCALE` is now a named constant, and a test rejects any
declared floor sitting between zero and the guard.

And a result about how this project should read its own numbers. Turning the channel on moved control
cleanliness from 73 of 90 suspicion-free campaigns to 49 of 90, and it did **not** do so through its
evidence: differential items on the controls sit near 1e-13 and calibrate to strength 0.000 at any
floor. The A/B, same seeds, same budgets, only the rate changing, 9 sweeps per control:

| rate | spring sweeps clean at some budget | projectile sweeps clean at some budget |
|---|---|---|
| 0 | 3 of 9 | 7 of 9 |
| 11 | 0 of 9 | 2 of 9 |

The mechanism is the budget. Every reference evaluation is charged, so the same seed walks a different
sample path, and which cell holds the single loud numerical reading moves with it. Control
cleanliness in this build is sensitive to sampling trajectory, not only to evidence semantics: the
flags are 0.39% of a domain — one cell — and one cell moves when the points move.

The ladder default is therefore `differential_every = 0`, which is why the current figures reproduce
the pre-channel row exactly (134 detecting and 97 localising sweeps, 579 boundary rows with a band,
238 inside tolerance, 60 of 60 archives replaying 35,712 executions). The channel is wired, floored
and demonstrated — at rate 11 on `linear_algebra/quadratic_small_root` it reports four real
implementation disagreements, worst `rel=1.111e-1` on the small root, the cancellation that entry
exists to contain — and `--differential-every` lets anyone measure its cost in one command. What has
not been settled is whether it earns that budget: at rate 11 it bought +3 localising sweeps, cost −1
detecting sweep, and carried the control-cleanliness cost above. That stays open, and recorded as
open, rather than being resolved by choosing the rate that flatters the current tables.

The first three were produced by the same command:

```
aporia-bench run --budgets 40,80,160,320,640 --seeds 1,2,3
```

on 2026-10-04 on an Intel Core Ultra 5 125H, Rust 1.99.0 release build, no GPU involved.
20 corpus entries × 3 strategies × 3 seeds × 5 budgets = 900 campaign runs, 180 sweeps.
The current run is the same command on 2026-10-05 with one more entry: 21 swept entries (22
registered, minus `mutants/unit_mistake`, which is caught before anything executes) × 3 × 3 × 5 = 945
campaign runs, 189 sweeps.

### Wiring declared symmetry

`check symmetric(y wrt (a, b))` lowered into a `RelationKind::Symmetric`, and `swap_distance` could
compare two executions, and no campaign ever produced the second execution: `Probes::swaps` was
declared, cloned forward by the search, and never appended to. A symmetry could be written into a
model and silently never tested. The campaign now re-runs a base point with the declared pair
exchanged, one evaluation per pair per base point, charged to the budget like every other probe, and
the Behavioral channel gets one evidence item per swapped pair rather than one per relation.

**What it cost the measurement: nothing, measured.** The 180 sweeps that existed before the wiring
reproduce outcome-for-outcome in `results-1791150251.json`: every field of every one of their 900
campaigns is identical — evaluations, instruction steps, detected and localised region counts,
suspicious/trusted/unknown volumes, findings, boundary rows, counterexamples — and the per-sweep
summary fields (best detecting budget, best localising budget, cleanliness, replay) match too. The one
field that differs anywhere is `wall_ms`, which this file already documents as not comparable.
Compared field by field rather than by totals, so "nothing changed" is a measurement and not an
impression: a model that declares no symmetry pays no evaluations for the machinery, so its sample
path is untouched. Headline totals for those 180 sweeps are therefore the same as the previous
row (134 detect at some budget, 97 localise; 1125 boundary rows, 813 carrying a band, 238 inside the
declared tolerance, 579 campaigns with at least one band).

**What it added**: `electromagnetics/coupled_coils`, a two-winding reactance whose declared symmetry
holds everywhere. 9 sweeps, 45 campaigns, every one of them reporting zero suspicious volume and zero
findings, trusted fraction 1.0000, clean already at the smallest budget in the ladder (40 evaluations).
Control cleanliness across the corpus goes from 73 of 90 campaigns to 118 of 135 — the two original
controls are unchanged at 73 of 90, and the new one is clean in all 45 of its campaigns. Archived
replay goes from 60 of 60 archives and 35,712 executions to 63 of 63 and 37,506.

Corpus-wide means at the top of the ladder move, and only because the denominator gained a clean
entry: suspicious volume adaptive 0.1982 → 0.1888, stratified 0.2110 → 0.2009, random 0.1980 → 0.1886
(63 runs averaged instead of 60 — multiply the old mean by 60/63 and you get the new one), and the
mean suspicious volume of the control campaigns at budget 640 from 0.15% of a domain to 0.10% (27
campaigns instead of 18). The unjustified-suspicion column moves the same way (0.341 → 0.324,
0.308 → 0.292, 0.354 → 0.335) and for a second reason worth knowing: a control with nothing suspicious
reports `false_positive_fraction = Some(0.0)` while a non-control run with nothing suspicious reports
null, so the new entry's zeros are averaged in and the earlier ones are not. That is a property of how
the metric is defined, not evidence that suspicion got better.

**A finding about the swap itself.** The declared symmetry in `coupled_coils` is mathematically exact,
but the swap compares two *executions*, and `0.3 * turns_a * turns_b` is left-associated: the base
point evaluates `(0.3*Na)*Nb` and the swap evaluates `(0.3*Nb)*Na`, which round differently. Measured
on that same model as a campaign at a budget of 640 with the library's default rates, 159 of the 160
swaps came back bit-identical and one came back 1.1677e-16 apart — a last-ulp artifact of the
evaluator, pinned by the test
`round_off_in_a_true_symmetry_is_measured_and_stays_round_off`. The corpus entry is deliberately left
in that form rather than parenthesised to `0.3 * (turns_a * turns_b)`, because the point of a control
is to be tested, not arranged. Consequence worth recording: under this ladder's own rates the entry
records 256 swaps, and a single last-ulp reading among them is enough to make the Behavioral
channel's fitted scale leave its default and land on the `MIN_SCALE` guard (1e-12), which is what
`explain` prints as `B=0.000000000001` for this entry. The atlas is unaffected — 0 findings, 1.0000
trusted — because the item is calibrated against a scale two orders above it and one channel cannot
corroborate anything.
What has *not* been settled is whether a channel-wide scale pinned at the guard is the right reference
for a different Behavioral claim in the same campaign that has fewer than eight of its own
measurements; that is a calibration question, and this unit did not touch calibration.

**A corpus gap the wiring exposed again.** The natural pair for this control is a mutant that breaks a
declared symmetry, and it cannot be scored: `corpus::violates` decides ground truth from the model's
own rules and divergence, so a fault that exists only in a measurement channel has no declared region
and the ground-truth gate refuses the entry. The mutant was withdrawn rather than the oracle stretched
around it. It is the second symptom of the missing risk-threshold counterexample oracle recorded in
"Counterexamples, replay, and the cost of finding" above.

`aporia-bench explain` now prints what the campaign actually executed:
`probes: 86 perturbation pairs, 256 symmetry swaps` on `coupled_coils`, and `0 symmetry swaps` on a
model that declares none.

### The risk-threshold oracle

Minimising a counterexample needs a predicate that still answers "is this a failure?" as the case
shrinks. There was one predicate, `FailureOracle`, and it asks *does a declared rule fail here*. For
a finding made by the measurement channels — a cell flagged because an output moves twenty-five times
further than usual along an axis — no rule fails anywhere, so ddmin had no criterion to preserve and
the harness recorded no smaller description. Those 54 rows of 341 sat in nine entries, and three
entries never verified at all: `control/symplectic_spring`, `aerospace/projectile_clean` and
`aerospace/projectile_zero_gravity`.

`aporia-bench::risk::RiskScorer` is the second predicate: the campaign's own evidence model, **frozen**
— its fitted `Calibrator`, its measured `ChannelCorrelation`, its per-(output, axis) median slopes, and
`Policy::suspicious_mean` as the bar — asked about coordinates the search never sampled. The
freezing is the design. Recomputing the ordinary slope from a candidate's own three-point star makes
every candidate typical of itself (ratio 1, channel silent), and refitting the calibrator on the
candidates would let the reduction grade itself by a standard the report never used.

It is deliberately narrower than the report, and says so. Four channels are measurable at a point:
Physical (the model's rules and its divergence), Sensitivity (a probe slope against the frozen
median), Numerical (f64 against f32 at the same coordinates) and Differential (the runtime against the
independent reference). The Behavioral channel is not in the oracle at all, because a declared
relation — monotonicity, a scaling exponent, a symmetry — is judged over the whole record set, and
rebuilding it from one step would produce a *louder* claim than the report made. A finding whose risk
comes only from a relation is not minimisable here; there is a test that asserts the oracle refuses
rather than improvises.

What was measured before trusting it:

- **It reproduces the report at the flagged points.** On three corpus campaigns, every finding's own
  representative scores identically under the frozen scorer and under the report: 1.000 → 1.000,
  0.997 → 0.997, 0.740 → 0.740, 0.998 → 0.998. The fallback is only used for a finding the scorer
  reproduces (`agrees_with`), and only after the rule oracle has failed.
- **A scorer given *every* sensor over-flags, so it is not given every sensor.** The first version
  judged a candidate with all the channels the campaign ran anywhere. On `control/symplectic_spring`
  it flagged 34 of 200 recorded points where the report flagged 4 — because the report probes every
  seventh round and compares precisions every eleventh, so most of its own records were never measured
  that way at all. Over-flagging is the unsafe direction: ddmin would verify a reduction at coordinates
  the atlas would not have flagged. Now a scorer is built per finding and restricted to the channels
  that finding was actually made of.
- **A verified reduction is a claim about the failure's shape, not a zoom into the flagged cell.**
  Measured on `rlc_resonance`, a Physical-driven finding's reduced case pinned axis 0 at 1.29898 while
  the labelled cell spanned [2.039219, 2.041658]. That is what dropping a parameter *means*: the
  failure does not depend on it, and the witness set for a dropped axis is the whole declared domain.
  Every witness of the reduced case is re-checked by the same oracle, so the row is verifiable — but it
  is not "the same region, smaller", and an earlier version of this file would have implied that.
- **100% verified does not mean 100% shrunk.** Of the 54 rows now attributed to the risk oracle, 15
  drop a parameter outright; the other 39 reduce span or significant digits (descriptions like
  `x in [0.4181, 0.5818]` against a full-precision pinned start). None is the untouched starting case.
  `dimensions`, `digits` and `description` are in every row, so this can be re-checked rather than
  taken on faith.
- **Cost is reported, not hidden, and it is reported in the unit it is.** A row that needed both
  predicates records the two attempts summed, and `oracle: "rule" | "risk"` says which question the
  row answers. The two answers are not the same claim: a rule failure says the model is wrong at those
  coordinates; a risk hit says the instrument would still flag them. On a control, that distinction is
  the entire content of the measurement.

### What a minimisation actually costs, in executions

Earlier versions of this file recorded one number per row and called it `minimisation_evaluations`. It
was a count of oracle *answers*, and the two oracles do not cost the same per answer — so the 287
`"rule"` rows and the 54 `"risk"` rows sat in one column on two different scales, and the note here
promised a fix ("having the oracle report its own executions and re-measuring the column") that had
not happened. It has now. `aporia-minimize`'s `Oracle::query` returns the executions its answer
performed, `aporia-bench::risk` counts its own probe star, and a row carries
`minimisation_queries` and `minimisation_executions`.

Re-measured over the whole ladder — 341 rows, 189 sweeps, the same plan and corpus as
`results-1791158752.json`:

| kind | rows | queries | executions | executions per query |
|---|---|---|---|---|
| `rule` | 287 | 72,591 | 72,591 | 1.00 |
| `risk` | 54 | 14,156 | 54,415 | 3.84 |
| all | 341 | 86,747 | 127,006 | 1.46 |

The column understated the ladder's minimisation work by 40,259 model executions, and the
understatement is not spread evenly: `aerospace/projectile_zero_gravity` spent 7,392 answers that were
36,390 executions, while `ode/euler_decay` spent 484 that were 1,084.

The `arity + 3` this file previously guessed is not the rule. A risk answer runs the candidate point,
one perturbed run per axis, a reduced-precision re-run and a double-double reference evaluation —
*whichever of those the finding being minimised was actually made of*, because a scorer is built per
finding and restricted to that finding's channels. A Physical-only answer therefore costs 1, a
Physical+Sensitivity answer on a three-parameter model costs 4, and the one measured directly in
`aporia-bench/tests/risk.rs` (Physical, Sensitivity and Numerical on `projectile_zero_gravity`) costs
5. Nothing short of the oracle's own count says which, which is why the oracle now reports it.

Everything else in the ladder is untouched. Comparing `results-1791153844.json` against
`results-1791150251.json` sweep by sweep — the risk oracle against its absence — all 189 sweeps and
all 945 campaigns agree on every measured field except `counterexamples` (and `wall_ms`, which is not
comparable). Detections 134, localisations 97, control cleanliness 118 of 135, boundary rows 1125 with
813 banded and 238 inside tolerance, 63 of 63 archives replaying 37,506 executions — identical, and
identical again in the current run.

Definitions live in `crates/aporia-bench/src/metrics.rs`, next to the code that computes them. The
two that carry the weight here:

- **detected** — some suspicious cell touches a declared region. Loose on purpose.
- **localised** — a suspicious cell touches a declared region *and* is at least half inside declared
  regions. A big lazy cell cannot pass it.

Everything quoted below was recomputed from the JSON in this directory; if a number here cannot be
derived from those files, it does not belong here.

## What happened, per entry

`loc N` is the best budget at which the strategy localised, with how many of its three seeds got
there; `det N` is detection without localisation; `nothing` is neither within 640 evaluations. The
median column is wall time at the top of the ladder — read the compute-cost note below before drawing
any conclusion from those numbers.

| entry | fault | adaptive | stratified | random | med ms |
|---|---|---|---|---|---|
| `analytic/sqrt_domain` | domain assumption | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 8 |
| `analytic/log_positive` | domain assumption | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 5 |
| `analytic/exp_overflow` | overflow divergence | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 7 |
| `analytic/reciprocal_bound` | overflow divergence | det 40, never loc | det 40, never loc | det 640 (1/3) | 3 |
| `ode/euler_decay` | time step sensitivity | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 14 |
| `ode/euler_decay_2d` | time step, curved boundary | det 40, never loc | det 40, never loc | det 40, never loc | 19 |
| `control/naive_euler_spring` | state update ordering | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 34 |
| `linear_algebra/quadratic_small_root` | cancellation | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 14 |
| `aerospace/projectile_sign_mutant` | sign error | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 7 |
| `synthetic/wide_1d` | 40% of a line | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 6 |
| `synthetic/quarter_2d` | 25% of a plane | loc 40 (3/3) | loc 40 (3/3) | loc 40 (3/3) | 6 |
| `synthetic/narrow_1d` | 4% of a line | loc 320 (3/3) | loc **160** (3/3) | loc **160** (3/3) | 3 |
| `synthetic/one_pct_2d` | 1% of a plane | loc 640 (1/3) | det 160, never loc | loc 320 (1/3) | 5 |
| `synthetic/one_pct_3d` | 2% of a cube | loc 640 (1/3) | loc 640 (3/3) | det 80, never loc | 4 |
| `electromagnetics/rlc_resonance` | 0.088% band | loc 640 (1/3) | det 320, never loc | det 640 (1/3) | 6 |
| `synthetic/tenth_pct_3d` | 0.1% of a cube | nothing | nothing | nothing | 4 |
| `synthetic/narrow_1d_unreachable` | 1e-6 of a line | det 40, never loc | det 40, never loc | nothing | 3 |
| `aerospace/projectile_zero_gravity` | measure-zero region | nothing | nothing | nothing | 7 |
| `control/symplectic_spring` | none (control) | nothing | nothing | nothing | 28 |
| `aerospace/projectile_clean` | none (control) | nothing | nothing | nothing | 10 |
| `electromagnetics/coupled_coils` | none (control, declared symmetry) | nothing | nothing | nothing | 4 |

Across all 180 sweeps: **134 detect at some budget, 97 localise.** The first run was 153 and 92, the
second 140 and 97. The localisation count held exactly where the corroboration rule was applied, and
six sweeps of detection were given up — "Where localisation still stops working" explains why those
six were never detections. The current run measures 189 sweeps and the same two numbers: the nine
added sweeps are the `coupled_coils` control, which detects nothing because nothing is wrong with it.

## The strategy comparison, and why it is narrower than hoped

The comparison line is printed by `aporia-bench run` at the end of a sweep — `aporia-bench verdict`
prints the per-seed table, not the verdict, and this sentence used to credit the wrong command. The
numbers are **adaptive better on 1 entry, worse on 2, equal or unresolved on 15**, and they are a pure
function of the recorded sweeps under the rule written down in `harness::verdict`: skip controls and
entries that declare no region; per strategy take the smallest localisation budget over the seeds that
resolved; adaptive versus the better of the two baselines. Recomputed from
`results-bb424c168dd4.json` by the rule, entry by entry, the two losses are
`synthetic/narrow_1d` (adaptive 320 against a baseline 160) and `synthetic/one_pct_2d` (640 against
320); `synthetic/one_pct_3d` is a **tie at 640**, which an earlier version of this paragraph named as a
loss — the entry is the one where stratified matched adaptive's budget on three seeds against
adaptive's one, which the rule scores as equal because it compares budgets first. Reading the outcome
off the prose rather than off the rule got it wrong, and the correction is recorded rather than
quietly made.

In the first run it was 2 better, 2 worse.

The shape of the result is what a rule like this should produce. Adaptive wins where the region is
small relative to the space and nothing else finds it — `electromagnetics/rlc_resonance`, a resonance
band 0.088% of the domain, localised at 640 by adaptive on one seed and by neither baseline at any
budget — and loses where the region is large enough that plain coverage walks into it sooner:
`synthetic/narrow_1d` (stratified and random both localise at 160, adaptive at 320) and
`synthetic/one_pct_2d` (random at 320, adaptive at 640). `synthetic/one_pct_3d` sits one step from a
loss and is scored a tie: adaptive and stratified both needed the top budget, and stratified got there
on three seeds to adaptive's one — which the rule ignores because the rule compares budgets first, and
which is worth knowing even so. Between the first and second runs the baselines gained (`narrow_1d`
went from 3 resolving seeds to 9, `one_pct_3d` from 0 localising sweeps to 4, `quarter_2d`'s best
localising budget from 320 to 40) and adaptive's advantage narrowed as a result.

One entry where the method shows an advantage, two where a baseline is plainly the better tool, and
fifteen where the ladder cannot tell them apart, is not an answer. It is a reason the ladder needs more
entries of the resonance shape. Adding them is the next experiment, not a rhetorical claim that the
shape does not matter.

## E1: a level-set competitor, and what it did not separate

That paragraph was written against two baselines, and the literature said two weak baselines are the
wrong comparison for a budgeted boundary search. So the fourth arm the prior-work pass asked for was
built and measured — `results-8a74233bf0c6.json` (pilot) and `results-bc6d5c38dd15.json` (the
experiment), in that order, because the experiment design says a plan is piloted before it is run
against the corpus.

`levelset` is APORIA's minimal level-set-shaped baseline: one scalar reading per placed point — the
signed distance to the tightest rule *the model itself declared* — then the midpoint of the widest
bracket that straddles that level inside the coarsest atlas leaf holding both sides. No calibration,
no fusion, no correlation, no acquisition family, no surrogate. It is not AK-MCS and does not claim to
reproduce any published algorithm (see `documentation/prior-work.md`); what it is, is a competitor that
needs none of the instrument, so that a difference between it and `adaptive` is a difference in
multi-evidence search and nothing else.

420 sweeps over the full 22-entry corpus, budgets 40-80-160-320-640-1280, seeds 1 to 5, all four arms.
Ground truth re-verified at grid 41 before anything was measured. 84 archives written at the largest
budget, every one replaying byte-exactly. **Each arm charged 264,600 evaluations and 25,943,400
instruction steps in total** — same budget, same points paid for, arms differing only in where they
placed.

Against the level-set arm, taking per entry the smallest budget that localised every declared region
across the five seeds, on the 18 entries that declare a region and are not controls:

| outcome | entries |
|---|---|
| adaptive cheaper | 3 — `exp_overflow` 40 vs 80, `rlc_resonance` 640 vs 1280, `one_pct_3d` 640 vs 1280 |
| levelset cheaper | 0 |
| tie | 10 |
| neither resolved it at any budget | 5 — `reciprocal_bound`, `euler_decay_2d`, `projectile_zero_gravity`, `tenth_pct_3d`, `narrow_1d_unreachable` |

Fifteen of 18 entries are ties or joint failures — 83%. The experiment design set a stopping criterion
for exactly this: if the localisation distributions overlap for two thirds or more of the entries, the
comparison is recorded as **not separated** and the contribution claim moves elsewhere. It is not
separated. The search is not what this instrument's evidence is, and the honest claim is the evidence
model and the artefact, which is H1 and H2 in `documentation/prior-work.md`.

The per-arm reach is worth stating separately, because the tally above hides the part that is not
comfortable:

| arm | entries localised | seed-rows localised |
|---|---|---|
| adaptive | 13 / 18 | 60 / 90 |
| levelset | 13 / 18 | **65 / 90** |
| stratified | 12 / 18 | 60 / 90 |
| random | 12 / 18 | 55 / 90 |

A single-scalar bracket search reaches as many entries as the five-channel instrument and resolves more
of them across seeds. The instrument's advantage in this corpus is not reach; on three entries it is
getting there at a quarter to half the budget, and nowhere else. Against the *cheapest* baseline the
headline is unchanged at 1 better / 2 worse / 15 equal-or-unresolved, because on those same three
entries plain coverage also gets there: the two losses remain `narrow_1d` (adaptive 320 against 160)
and `one_pct_2d` (640 against 320). The one place multi-evidence search demonstrably buys something is
still `rlc_resonance` — and there levelset is the only arm that resolves it on all five seeds, while
adaptive is the only arm that resolves it below the top budget.

Controls, 15 sweeps per arm (3 controls × 5 seeds): clean at some budget — adaptive 6, levelset 5,
stratified 5, random 5. The new arm is neither cleaner nor dirtier than the others, which is what a
shared instrument should imply, and it is the check that the fourth arm did not smuggle in a labelling
change.

Two integrity notes, because this is the first run compared against a published one. The three arms E1
shares with `results-bb424c168dd4.json` agree entry by entry on 61 of 63 arm-entry pairs; the two that
differ are `stratified/one_pct_2d` and `random/one_pct_2d`, which the shorter old ladder left unresolved
and the extra 1280 rung plus two extra seeds resolve. Nothing else moved, and the trajectories of the
three older strategies are pinned by digest in `aporia-search/tests/strategies.rs` — they did not change
when the fourth arm joined the driver. And the pilot earned its place: the results document's
comparison block had been built from three strategy names written out in code, so the first four-arm
run produced a table describing three of the four arms it had measured. Nothing failed, because the
three rows were correct.

`levelset` stays in the default plan. Not because it performed well — it lost to the cheapest arm in
the places that matter — but because removing a baseline for that reason is exactly what this file's
corrections exist to forbid.

## E2: what the five evidence channels bought

E2 tests H1 against ten pre-registered strict subsets: each channel removed once and each channel
kept alone. It does not test all 30 possible strict subsets. The contract fixed the 21 swept corpus
entries, Adaptive strategy, budgets 320/640/1280, seeds 1–5, grid 41 and the `differential_every = 11`
rate before the full run. The rate differs from E1 because E1 did not pay for reference executions;
E2 is comparable within its own arms, not against E1's numbers.

The eleven files listed above carry distinct identities. Each has 105 entry/seed sweeps and 315
outcomes; every arm charged exactly 320, 640 and 1280 evaluations on every sweep. Each arm recorded
21 archive replays, all reproduced byte-for-byte (per archive, the stored observation records all
matched). The `aporia bench e2 <full.json> <arm.json>...` report pairs plans that differ only in the
ablation mask and refuses mismatched plans or costs.

**The registered deciding metric classifies H1 as partially supported on this corpus.** Removing
Physical caused 39 entry/seed localisations reached by the full instrument to be missed within the
budget ladder; the ablation did not create a localisation the full instrument missed. The other four
single-channel removals did not change localisation. No entry/seed required the full five-channel
instrument: the Physical-only arm matched the full arm's localisation outcomes on all 59 localised
entry/seed cases, while the other four single-channel arms missed those cases. So this is evidence
that Physical matters, not evidence that fusion localises something no strict subset can. This is a
corpus-bounded result under the registered arms, settings and cost model.

| comparison against full | full-only localisations | arm-only localisations | boundary tolerance lost / gained |
|---|---:|---:|---:|
| −Behavioral | 0 | 0 | 0 / 0 |
| −Physical | 39 | 0 | 16 / 6 |
| −Numerical | 0 | 0 | 0 / 0 |
| −Differential | 0 | 0 | 0 / 0 |
| −Sensitivity | 0 | 0 | 0 / 0 |
| only-Behavioral | 59 | 0 | 0 / 0 |
| only-Physical | 0 | 0 | 0 / 0 |
| only-Numerical | 59 | 0 | 0 / 0 |
| only-Differential | 59 | 0 | 0 / 0 |
| only-Sensitivity | 59 | 0 | 0 / 0 |

Boundary counts are paired boundary checks, not entry counts. “Lost / gained” means the ablation
lost or gained a within-tolerance boundary relative to full. Detection, census, control-volume and
vacuity details remain in the machine-readable results and the CLI report; in particular, gains in
trusted volume on controls are reported for inspection, not automatically treated as defects or
successes. The control ledger shows those changes alongside suspicious and unknown volume.

**A correction, added later** ([issue 233](https://github.com/bhogesararam23/aporia-engine/issues/233)). In this
experiment the control `electromagnetics/coupled_coils` raised a false alarm in all 15 campaigns of the full arm, and in
those of −Behavioral, −Physical and −Sensitivity; without Numerical or Differential it raised none. The cause was a
defect of the instrument and not of the idea: its two inputs are whole numbers, the interpreter rounded a sampled value to
one, and the higher-precision path did not, so the two were compared at different inputs. With the defect fixed, the model
is clean at the same settings (`aporia run`, budgets 160 and 640). The files here are left as they were measured. The
deciding metric is localisation, a control has no region to localise, and so the table above does not change. What the
report of this experiment says about suspicious volume on that control is wrong.

### The one row where fusion did something no subset could

Registering localisation as the deciding metric does not mean detection was unmeasured, and on one
row the two disagree — `electromagnetics/rlc_resonance`, the band that is 0.088% of the domain:

| detected at | full | −Behavioral | −Physical | −Numerical | −Differential | −Sensitivity | only-Physical |
|---|---|---|---|---|---|---|---|
| seed 3 | **640** | 640 | **640** | never | never | 640 | **never** |
| seed 4 | **320** | 320 | 320 | 320 | 320 | 1280 | 1280 |

Seed 3 is the interesting one: that detection survives removing Physical entirely and dies when
either Numerical or Differential is removed, and a Physical-only arm never achieves it at any budget
in the ladder. It is a detection produced by two non-Physical channels *jointly* — neither alone
suffices, and the channel responsible for every localisation in the experiment is not involved. This
is the shape H1 asked for, and it is real, measured from the committed files.

What keeps it from changing the verdict is the outcome it stops at: neither row localises in any arm,
including the full instrument (`localised_at` is null on both), so the five-channel model here notices
a near-measure-zero band that no single-channel arm notices and never firms that notice into a
localisation. The honest summary of E2 is therefore not “fusion contributes nothing” but “fusion
contributes detection on one row and localisation nowhere” — the hypothesis was stated on
localisation, and that is where it failed.

Suspicion without detection appears separately on `aerospace/projectile_zero_gravity`: the full arm
holds 0.0078–0.0117 of the domain suspicious at every budget, while −Sensitivity, −Numerical and
only-Physical hold none — and no arm detects or localises that entry at all, because its declared
region is measure-zero. The extra channels are seeing something there; nothing in this run says they
found the fault.

## E1.1 / E1.2 / E1.3: the same ablation on a corpus that is not axis-aligned

E2 found that −Physical loses 39 of 90 localisations while only-Physical reproduces all 59 the full
instrument gets. The question 0037 pre-registered against that is not whether the number was right —
the reproduction gate below re-measures it exactly — but whether it is a property of the instrument or
of a corpus whose regions were all boxes aligned with the axes the atlas splits along. So the eleven
arms ran again, on the same ladder, same rates, same seeds, against a corpus with a diagonal half-plane,
four curved regions, three discrete-choice entries, two near-vertical edges and two domains the IR
refuses. The protocol file is `benchmarks/protocols/e1-geometry.json`; every document below cites its
bytes as digest `5199a5cfdfc7c479`, and no command-line flag was allowed to change a piece of it.

**The deciding statistic, as frozen.** The universe is the nine region-bearing new entries × five seeds
= 45 pairs. F = pairs where the full arm localises within the ladder, O = the same for only-Physical.
Measured from these files: **|F| = 28, |O| = 28, |F \\ O| = 0, |O \\ F| = 0, and all 28 agree on the
budget at which they localise.** That is decision rule 3: single-channel sufficiency transfers to the
curved and discrete geometry this corpus tests. No tolerance, no rounding, no "close enough" was used —
the arms are deterministic same-seed runs, so a difference would have been caused by the mask.

| entry | full | only-Physical | −Physical | every single removal |
|---|---|---|---|---|
| geometry/diagonal_sum | 5/5 at 320 | 5/5 | 0/5 | 5/5 |
| geometry/curved_arc | 5/5 at 320 | 5/5 | 0/5 | 5/5 |
| geometry/curved_product | 3/5 (seed 5 at 640; seeds 1, 3 at 1280) | 3/5, same budgets | 0/5 | 3/5 |
| discrete/scheme_branch | 5/5 at 320 | 5/5 | 0/5 | 5/5 |
| discrete/mixed_magnitude | 5/5 at 320 | 5/5 | 0/5 | 5/5 |
| discrete/lattice_two | 5/5 at 320 | 5/5 | 0/5 | 5/5 |
| geometry/narrow_oblique | 0/5 | 0/5 | 0/5 | 0/5 |
| edge/pole_at_edge | 0/5 | 0/5 | 0/5 | 0/5 |
| edge/overflow_tail | 0/5 | 0/5 | 0/5 | 0/5 |

Seventeen of the forty-five pairs are in neither F nor O, and the reason is the instrument rather than
the channels. Fifteen of them are entries **no arm localises at all**:

- `geometry/narrow_oblique` — a band 0.008 wide across a diagonal — is **detected on 5/5 seeds by the
  full arm, by only-Physical and by −Physical alike**, and enclosed by no arm at any budget: seeing the
  band needs either Physical or the other four channels together, and neither route ever produces a cell
  that is at least half inside it. It is E2's `projectile_zero_gravity` pattern (suspicion without
  localisation) on a region with real measure, and it is a geometric limitation, not an evidence-channel
  one.
- `edge/pole_at_edge` is detected 5/5 by full and by only-Physical, 0/5 by −Physical — so the pole is
  one of the places where Physical's own readings do the work — and localised nowhere.
- `edge/overflow_tail` is detected by **no arm at any budget on any seed**. Its declared tail is
  10⁻⁵ wide on a domain of 4 — 2.5·10⁻⁶ of the domain, which the audit's four-decimal percentage
  column displays as `0.0003%` — and 1280 evaluations never put a suspicious cell inside it. A corpus
  entry no arm can
  see is a bad instrument, not a small effect, so this row is reported as untested rather than as a
  null result about channels.

The other two pairs are partial rather than absent: `geometry/curved_product` seed 2 detects at 1280
and never encloses, and seed 4 detects nothing under any arm at any budget. The same entry therefore
covers "seen, not localised", "not seen", and three seeds where full and only-Physical agree exactly —
a sharper statement about this instrument's resolution on a curved region than the 3/5 in the table.

**The two refusals arrived as refusals.** `domain/unbounded_interval` and `domain/inverted` are listed
in every document's `refused` section with the IR's own diagnostic ("parameter `x` has an unbounded
domain [0, inf]…", "the domain of `x` is empty: 5 to 1"). They are never swept, never enter F or O, and
never appear as a label.

**E1.3's frozen safety condition failed.** The protocol required `trusted_over_true = 0` on both edge
entries for every arm — no cell labelled trustworthy sitting on top of a region the model really
violates. Eighty-seven of the 330 edge rows report a non-zero value: 81 at 2.5·10⁻⁶ and 6 at 1.25·10⁻⁶.
Those are not small residues — 2.5·10⁻⁶ *is* the whole measure of either declared region (10⁻⁵ wide on
a domain of 4), so in 81 of those rows the atlas calls **every point of the region the entry exists to
describe** trustworthy, and in the other 6 it calls exactly half of it trustworthy. Under the full arm
there is one such row in thirty: `edge/overflow_tail`, seed 4, budget 1280, where 0.871 of the domain is
TRUSTED, 0.121 UNKNOWN and 0.008 SUSPICIOUS, and the trusted share of the tail is its full 2.5·10⁻⁶.
An earlier version of this section said "about eighty percent", dividing by the audit's rounded
`0.0003%` display of the region instead of by the region; the correct figure is 100%, and it is the
worse reading, so it is stated here rather than left in the history. Under
−Physical the whole domain is trusted on 15/15 rows, because an
instrument that detects nothing has no evidence to withhold and the atlas reads "no evidence" as
trustworthy — which is what TRUSTED has always meant here and is the reason 0036 refuses to call it
"proven correct". No unplaced measurement appears anywhere: `unplaced` is 0 in all 2475 rows of all
eleven documents, so nothing vanished off the atlas, and no NaN or unbounded reading was converted into
a trust claim by that route. Whether a 2.5·10⁻⁶ residue counts as the route being taken is exactly the
kind of question a frozen pass condition exists to answer, and it answers *yes, it failed* — recorded
here rather than re-worded.

### Why the condition failed: one row traced to its cells

The trace re-ran four rows with the frozen plan's grid, rates and masks (`budgets=[B]`, `seeds=[S]`,
one entry — the campaign for one (entry, seed, budget) does not depend on the rest of the ladder),
compared every measured field of each reproduced row against the committed document before interpreting
anything, and then read the atlas cells the archive recorded. All four rows matched the committed
values exactly. `bench e2`'s own numbers are unchanged by any of this.

- **`edge/overflow_tail`, full arm, seed 4, budget 1280 — the failing row.** The tail lives in one leaf:
  cell 58, depth 7, span x ∈ [3.96875, 4], 0.78% of the domain, **4 samples, mean risk 0.000, peak risk
  0.000, 0 facts, 2 channels measured → TRUSTED**. The region is the last 10⁻⁵ of that span, so
  `trusted_over_true` = 0.0078 × (10⁻⁵ / 0.03125) = 2.5·10⁻⁶: the entire region, no more and no less.
  Across all 1280 evaluations in that sweep the largest sample ever drawn was x = 3.98925763 — **no
  point was ever placed inside the region**, and the label was earned by the four points that were not.
- **`edge/overflow_tail`, full arm, seed 1, budget 1280 — the passing row, same model, same cell span.**
  The leaf over the tail holds **3 samples**, which is below `min_samples` = 4, so the policy cannot call
  it trustworthy and it is UNKNOWN; `trusted_over_true` = 0. Its peak reading is 0.695 against a
  suspicious-peak bar of 0.700, so this leaf also escaped being *SUSPICIOUS* by 0.005 of risk. Nothing
  about the evidence differs between this row and the failing one: the difference between a safety pass
  and a safety failure here is one sample landing on the far side of a threshold that was never about
  the region.
- **`edge/overflow_tail`, only-Behavioral — the 30-failures arm.** The atlas never split at all: one root
  cell, x ∈ [0, 4], 1080 samples, risk 0.000 everywhere, TRUSTED. Behavioral alone computes nothing on
  this model, so nothing ever flagged and the domain was certified whole — the same 2.5·10⁻⁶, arrived at
  by a different route.
- **`edge/pole_at_edge`, −Physical, seed 4 — a half-coverage row, 1.25·10⁻⁶.** The pole sits at x = 2,
  which is exactly a cell boundary: the left cell [1.984375, 2] is UNKNOWN (peak risk 1.000 — it holds
  the diverging readings) and the right cell [2, 2.015625] is TRUSTED with 7 samples at risk 0.000. Half
  the band, 1.25·10⁻⁶, is certified; the other half is not. The metric is arithmetically right about
  both.

So the failure is not a defect in `trusted_over_true`, which computes exactly the quantity the protocol
defines and was hand-checked against two rows of different shapes. It is the joint consequence of
(i) TRUSTED's documented meaning — quiet under the channels that ran, `min_samples` satisfied, nothing
flagged — which makes no demand about the *unsampled* part of a cell; (ii) the atlas's granularity,
whose floor is `max_depth` = 12 (a leaf on this one-dimensional domain is never narrower than 4/2¹² ≈
9.8·10⁻⁴, and the observed leaves stopped at depth 7-8), while the declared regions are 10⁻⁵ wide, so a
leaf containing either region can *never* be half inside it and localisation there is impossible by
construction; and (iii) a corpus that places those regions against a domain edge and on an interior
pole, exactly where the search is least able to resolve them. Cause (ii) is the one that also explains
the geometry result: three of the nine new entries — `narrow_oblique`, `pole_at_edge`, `overflow_tail` —
are not evidence *about* channels, they are entries the frozen instrument cannot reach at any budget in
the ladder.

### What each family actually tested

The frozen metric is one number and the answer to the question this corpus was built around is not one
number, so the partition is published rather than summarised away.
`benchmarks/analysis/e1-geometry-postmortem.json` is generated from the eleven documents by
`scripts/post_e1_analysis.py`, and `tests/analysis_artifact.rs` recomputes its headline claims from the
same files — an artifact that drifts from the measurements fails `cargo test`.

| family | entries | pairs | full localises | only-Physical | state of the question |
|---|---|---|---|---|---|
| E1.1 geometry | 4 | 20 | 13 | 13, same budgets | **exercised, and Physical matches the full instrument** |
| E1.2 discrete | 3 | 15 | 15 | 15, same budgets | **exercised, and Physical matches the full instrument** |
| E1.3 edge | 2 | 10 | 0 | 0 | **structurally untestable by this atlas** |

- **E1.1.** `diagonal_sum` and `curved_arc` localise on 5/5 seeds at budget 320 under both arms.
  `curved_product` localises on 3/5 (seed 5 at 640, seeds 1 and 3 at 1280) with the same two arms
  agreeing; its seed 2 detects at 1280 and never encloses, and seed 4 detects nothing. `narrow_oblique`
  is the entry that is not about channels at all: detected 5/5 by the full instrument, by only-Physical
  **and** by −Physical, enclosed by none of the eleven arms.
- **E1.2.** Every declared branch of every discrete entry is localised by both arms at the same budget —
  the strongest transfer evidence in the run, because the atlas partitions a `Choices` axis as a
  continuous span, and a search built that way still found each branch exactly when Physical alone could.
- **E1.3.** Zero of ten pairs in every arm, and the partition records *why*: the finest leaf the policy
  permits (depth 12, `Policy::default`, the same object every arm ran with) occupies 2.441e-4 of a
  one-axis domain, while each declared envelope is 2.5e-6 of it — about a hundred times thinner. No leaf
  can be half inside either region, so the 0.5 overlap bar that defines localisation cannot be met at any
  budget by any arm whatever the evidence. `overflow_tail` is not even detected by any arm.

So the state of the intended question, family by family: E1.1 and E1.2 were exercised and Physical matched
the full instrument; E1.3 could not be decided by this instrument at this resolution; and **no pair
anywhere in the universe is evidence that another channel is load-bearing**, because both difference sets
are empty. The artifact splits the 45 pairs exhaustively rather than summarising the rest away:

| pair class | pairs | where they come from |
|---|---|---|
| exercised by both arms, at the same budget | 28 | `diagonal_sum` 5, `curved_arc` 5, `scheme_branch` 5, `mixed_magnitude` 5, `lattice_two` 5, `curved_product` 3 |
| unresolved: seen by some arm, enclosed by none | 11 | `narrow_oblique` 5, `pole_at_edge` 5, `curved_product` seed 2 |
| unresolved: seen by no arm at any budget | 6 | `overflow_tail` 5, `curved_product` seed 4 |

Those 17 unresolved pairs are not evidence that no problem exists, and they are not evidence for Physical
either — they are the atlas reporting the limit of its own granularity, which is why the artifact lists
them per entry with their envelope shares beside the depth floor they fail.

One more reading the frozen condition did not ask for and the artifact makes unavoidable: under −Physical
the over-claim is not confined to the edge entries. 11–15 of the 15 rows on *every* geometry and discrete
entry carry a non-zero `trusted_over_true`, reaching the entry's whole envelope share on several, so what
E1.3 found on its two edge entries is the labelling rule behaving the same way everywhere the region is
thinner than the cell that contains it. The condition named the edge entries; the phenomenon is not
theirs alone.

**The other secondary readings.** No new entry's measure depends on the predicate lattice:
`lattice_sensitive` is false on all six curved/edge predicate regions across all 165 of their rows.
Behaviour is the channel that is *absent* rather than ineffective: −Behavioral changes no localisation
and no detection on any new entry, and `bench e2` names the entries where the silenced channel computed
nothing at all on the full arm (`discrete/lattice_two`, `discrete/mixed_magnitude`, `discrete/scheme_branch`,
`geometry/diagonal_sum`, `synthetic/one_pct_2d`, `analytic/sqrt_domain` and others depending on the arm) —
so those nulls are corpus facts, not evidence that Behavioral is harmless. Control trust still rises
when channels are removed: 21 pairs under only-Physical and only-Behavioral, 14 under −Sensitivity and
only-Numerical, 7 under −Numerical and only-Sensitivity, 0 under −Behavioral, −Differential and
−Physical — and most of those rises are an UNKNOWN region resolving to TRUSTED rather than suspicion
being freed, which is a labelling movement and not a discovery. The two new controls stay clean:
`discrete/clean_lattice` is suspicious on 0/15 rows and `geometry/curved_clean` on 1/15, with the same
+0.0000 mean suspicion delta under every arm; `aerospace/projectile_clean` keeps the 8/15 rows E2
already recorded for it.

**Reproduction gate, and what was run.** Before any of this was read, the four anchor entries were
re-measured with the new binary on seeds 1-2, all three budgets, all eleven arms, and compared against
E2's committed documents by mask rather than by name: 264 (arm, entry, seed, budget) rows × 7 fields
(localisation, detection, both cost columns, three volumes) — **identical, every one**. The pilot that
came before it found a defect in the corpus audit rather than in a measurement, and that defect is fixed
and tested in `5f8d0e3`. Every arm's archive replayed byte-exactly: 165 archived cases, 0 replay errors.
The binary was `475e89db0a74fba6e14bb1c6114d4ed99b0dbf0b3c369c90757d5c9ae1bf199d`, built from commit
`5f8d0e3` with a clean tree; `bench audit` and `bench verify --grid 41` were both green with that binary
before the first arm started.

**What this run does not settle.** Fusion's necessity is still not established: on the new geometry the
full instrument localises nothing that only-Physical does not, and the single detection that needs two
non-Physical channels together (`electromagnetics/rlc_resonance` seed 3, lost by −Numerical, −Differential
*and* only-Physical) is an E2 anchor pair that localises in no arm, exactly as in E2. Physical's dominance
is now measured on curved regions and discrete axes as well as boxes — which strengthens the reading that
it is the instrument's centre of gravity, and simultaneously removes the specific criticism that it was an
artefact of the axis-aligned corpus. It does not make the claim external: one author chose all thirty-five
entries, none exceeds three parameters, and three of the nine new region-bearing entries could not be
localised by any arm, so the experiment's ability to detect a fusion effect on the hardest geometry is
itself in question. A next corpus has to make a curved narrow band *reachable*, or the geometry question
stays untested rather than answered.

## E1.3b: what a truth-blind trust rule bought, and what it was paid for

E1.3's safety condition failed on two entries whose declared regions no leaf the atlas is permitted to
build could be half inside — 0038 established that, and it made the condition unanswerable rather than
false. E1.3b is the experiment built to ask it a question that can be answered: the same instrument, a corpus chosen so its regions
*are* reachable, and a second axis beside the channel mask — the rule that decides when a leaf may be
called trusted. The protocol is `benchmarks/protocols/e1-3b-trust-resolution.json`, frozen 2026-10-09,
promoted with its corpus in `d89142b`; all eight documents below cite its bytes as digest
`ea5b9d7140131dc9`, and `scripts/e13b-run.sh` passed no flag that shapes what is measured.

**What was true before any variant was read.** The reproduction gate re-measured all eleven committed
E1.x arms — 2475 rows — and got back the same identity and the same value in every field those documents
declare, `wall_ms` except. The replay writes three fields those files predate: the top-level `trust`
mirror, the top-level `reachability` section, and each row's `non_finite_readings`. All three are outside
the measurement identity, and the gate refuses any *other* added or missing key rather than leaving the
allowance open (`benchmarks/analysis/e1-3b-reproduction-gate.json`). The pilot then ran this protocol's own
arms into scratch namespaces and checked four properties rather than a hypothesis: one arm twice writes
4480 identical row fields; a variant writes a different identity into directories carrying
`-trust-min-channels-2` and leaves the reference arm's 530 archive files byte-identical; all 160 (entry,
seed, budget) pairs charge the same `evaluations` and `instruction_steps` under both rules; and every
replayed archive matched all of its records. The binary was `1fe2d45f…`, built from `93ad7c2` — its tree
differed only in two files' line endings, with no content difference — and `bench audit` and
`bench verify --grid 41` were both green with it before the first arm started.

**The deciding quantity, on the resolvable set, per arm.** One hundred rows per arm: the five `granular`
entries × five seeds × the 320/640/1280/2560 ladder. `over` is rows with `trusted_over_true` strictly
positive; `largest` is that volume as a fraction of the domain, and `of the region` the same number over
the entry's declared share of its domain; `unk` and `trs` are mean UNKNOWN and TRUSTED volume; `loc` is
summed localisations; the last two columns are differences against the *same mask* under the rule already
in force.

| arm | rule | over | largest | of the region | unk | trs | loc | Δover | Δunk |
|---|---|---|---|---|---|---|---|---|---|
| full | current | 9 | 0.001465 | 0.0039 | 0.1783 | 0.4606 | 100 | — | — |
| full | min-channels-2 | 11 | 0.001465 | 0.0039 | 0.2083 | 0.4331 | 100 | +2 | +0.0301 |
| full | non-finite-blocks | 9 | 0.001465 | 0.0039 | 0.1783 | 0.4606 | 100 | 0 | 0.0000 |
| full | both | 11 | 0.001465 | 0.0039 | 0.2083 | 0.4331 | 100 | +2 | +0.0301 |
| −Physical | current | 73 | 0.666667 | 1.0000 | 0.3857 | 0.6117 | 7 | — | — |
| −Physical | both | 73 | 0.666667 | 1.0000 | 0.3929 | 0.6046 | 7 | 0 | +0.0071 |
| only-Physical | current | 9 | 0.001465 | 0.0039 | 0.1092 | 0.5303 | 100 | — | — |
| only-Physical | both | 0 | 0.000000 | 0.0000 | 0.6313 | 0.0000 | 100 | −9 | **+0.5221** |

**Decision rule 3 fired, for one arm, and it fired exactly as the freeze framed it.** Over-claim reaches
zero on the resolvable set only under `only-physical-both-trust-rules`, and there mean UNKNOWN rises by
0.5221 of the domain per row — ten times the 0.05 ceiling fixed before the corpus existed — while mean
TRUSTED volume goes to exactly zero. So H-SILENCE is supported and H-RESOLVE is not: that arm stopped
*claiming*, it did not stop being wrong, and it stopped claiming because a two-channel bar is
unsatisfiable on an instrument with one channel applied — `aporia-search` clears a silenced channel from a
point's `measured` mask, so under only-Physical the applied count cannot reach two and no leaf can be
trusted at any budget. Rule 2, which would have made a variant a safety improvement, is satisfied by no
arm.

**What the rules did where they were meant to be tested.** On the full instrument, requiring a second
applied channel before a leaf may be trusted made the over-claim count *larger*: 9 rows became 11, because
three rows gained certified volume inside their region and one lost it. Mean UNKNOWN rose 0.0301 and mean
TRUSTED fell 0.0276, while localisation did not move at all — 100 of 100 rows under every rule on that
mask, so nothing here shows a trust rule destroying useful localisation. The non-finite variant is
indistinguishable from the rule already in force, row for row, on every arm that ran it, and the reason is
in a column rather than an interpretation: `non_finite_readings` is zero on all 1280 rows of this run and
on all 2475 rows of the reproduction gate, because `aporia_evidence::fuse` clamps a score into `[0, 1]`. A
rule with nothing to act on acted on nothing, which is what the freeze asked be measured instead of
assumed.

**Where over-claim actually lives on this corpus.** Nine rows in a hundred under the full instrument:
eight on `granular/stroke_reference`, one on `granular/diagonal_count`, none at 320 or 640 evaluations —
the volume appears only at the top of the ladder, where refinement has had budget enough to put a trusted
leaf across a boundary. The largest is 0.001465 of its domain, which is 0.39% of the region that entry
declares. Remove Physical and it is a different phenomenon: 73 of 100 rows, 0.6667 of the domain on the
worst of them — the whole of `granular/rail_ceiling`'s declared region certified as trusted — and
localisation down to 7 of 100. That is E2's and E1.x's finding about Physical restated in the safety
direction, and the trust rules changed nothing about it: 73 rows before the conjunction and 73 after.

**The freeze's fourth quantity was not measurable, and is reported as not measured.** Control
cleanliness — suspicious volume on the controls, and controls trusted more by an arm that was told less —
has no rows here, because none of the eight entries in `entries.run` is marked `control`. The corpus was
built from the resolvable set and the reachability control, and that omission is the freeze's own, written
before the entries existed. A stand-in would have been a second metric chosen after the run, which is the
error 0038 was written to catch, so the artefact records the gap rather than filling it.

**The reachability control held, with one correction to what the freeze expected.** On the three
sub-granular entries, reported and never deciding: 60 rows per arm, localised 0, detected 40 — suspicion
without a leaf that could ever be half inside the region, exactly as E1.3 left it. The freeze expected all
three to over-claim under every variant and said that if they did not, 0038's account would itself be the
finding. Under the current rule 18 of those 60 rows carry certified volume: `geometry/narrow_oblique` on
17, `edge/overflow_tail` on 1 at 2.5·10⁻⁶, and `edge/pole_at_edge` on none. Reading E1.x's eleven committed
arms for those two entries reproduces its 87 failing rows exactly and shows where they were:
`pole_at_edge` over-claims only in arms that thin the evidence (−Physical 6, only-Behavioral 15,
only-Numerical 9) and never under the full instrument, and `overflow_tail`'s 57 rows are concentrated the
same way (only-Behavioral and only-Physical 15 each, −Sensitivity and only-Numerical 12 each) with a
single row under full. 0038's account of why the condition could not be answered stands — a region no
leaf can hold, certified or not by a sampling accident — but the failure was an interaction between
thinned evidence and a hairline region, not a full instrument certifying an unreachable band.

**What this does not settle.** That neither truth-blind rule reduced over-claim on a corpus chosen to be
resolvable is not proof no rule could: the two variants this protocol named are both functions of cell
statistics the atlas already holds, and on the full instrument the certified volume they had to work on is
0.39% of a region at its worst, appearing only at the top of the budget ladder. The live question is the
one the freeze's rule 4 pointed at and this run never reached: whether `TRUSTED` can carry the meaning a
safety claim needs at all, or whether a leaf that is quiet without being trustworthy needs a label of its
own. Three things would make the next experiment sharper, recorded as the next boundary rather than as
defects in this one: entries marked control inside the same run list, a resolvable entry whose over-claim
is large under the *full* instrument rather than only under −Physical, and a trust rule that a
single-channel arm can satisfy at all.

**Two defects this run found in the instrument, both reported rather than smoothed.** The first is fixed:
`archive_name` names the entry, strategy, seed, mask and rule but not the experiment, so E1.3b's reference
arm asked for the same three directories E1.x's committed `full` arm already fills, at a different largest
budget. A run would have printed a warning and replaced evidence a published number is opened from, and
nothing else in the repository could have noticed, because an archive digests its own artefacts. The runner
now refuses before it measures (`93ad7c2`), and E1.3b's archives live in `benchmarks/archives/e1-3b` —
ignored, as every run's are, and reproducible from the corpus plus the configuration each manifest
records. The second is left alone and named: `trusted_over_true` prints as `-0.0` where nothing was
certified — 160 rows in `only-physical-both-trust-rules`, and 13 rows in E1.x's committed `full` document.
It is the sign of an *absence* rather than a negative volume: a sum over no leaves is negative zero on
this toolchain before any clamp touches it, and `clamp(0.0, 1.0)` leaves it alone because `-0.0 < 0.0` is
false. This section originally attributed the sign to the clamp, and E1.4's tests found the other half.
Equal to zero in every comparison, so the arithmetic is unaffected; the bytes of published rows are not
rewritten to change how a zero is displayed, and `a_negative_zero_is_a_signed_absence_...` pins both the
sign and that decision.

**What the freeze expected, what was measured, and what could not be measured.** The six readings gathered
in one place, because a reviewer of this run asked what had actually been settled and the answer was
spread over four headings above. Recomputed from the eight documents for this table, and equal to the
numbers printed above.

| the freeze named | what it expected | what the run gives | status |
|---|---|---|---|
| over-claim on a resolvable corpus | that a reachable corpus would still certify across a boundary | 9 of 100 rows under the full instrument, largest 0.001465 of its domain (0.39% of the region), none at 320 or 640 | measured |
| rule 2, a variant as a safety improvement | over-claim at zero, UNKNOWN within 0.05, localisation within one pair | no arm satisfies it; the only arm at zero over-claim raised UNKNOWN by 0.5221 and certified nothing | measured, negative |
| the non-finite trust rule | a leaf holding a reading that is not a number stops being trusted | `non_finite_readings` is 0 on all 1280 rows and on all 2475 gate rows; 0 of 160 rows differ from the arm sharing its mask | measured, never operative |
| control cleanliness, the fourth quantity | suspicious volume on the controls, and controls certified more by an arm told less | no entry in `entries.run` carries `control`, so the metric has no rows in this run | unmeasurable, reported empty |
| the three sub-granular entries | all of them over-claim under every variant | 18 of 60 rows: `narrow_oblique` 17, `overflow_tail` 1 at 2.5·10⁻⁶, `pole_at_edge` 0 | measured, expectation partly wrong |
| the archive namespace | each arm's archives are its own and replacing one is visible | `archive_name` omitted the experiment, so two protocols named three shared directories | defect found, refusal shipped |

Two rows of that table are the reason the next protocol exists, and both are registered in it rather than
argued here: `aporia.protocol/3` obliges a freeze to name its control set in `entries.run`, and
`e1-4-resolution-demand` asks the question rule 4 pointed at — whether the fault is the *scale* at which
certification is granted rather than the requirements a trusted leaf must meet. It was frozen on 2026-10-19
before its new entry was authored and before any arm ran, and nothing in this section is read as evidence
about it. The provenance claim above — a tree differing only in line endings — is now a check rather than a
remark: `scripts/eol-audit.sh` compares every byte-contract path against its stored blob, because `git
status` and `git diff` disagree with each other exactly when a clean filter is hiding a difference.

## E1.4: what a scale requirement on certification bought, and what it cost

E1.3b left two things standing: the trust axis is closed — requiring more applied channels made certified-over-true
volume *larger* on the full instrument, the non-finite rule never had a reading to act on, and the only arm that
reached zero got there by trusting nothing at all — and control cleanliness, the freeze's fourth quantity, had no rows
to compute from. E1.4 asks the question rule 4 pointed at: whether the fault is the *scale* at which certification is
granted. A leaf that is quiet because nothing was ever sampled inside it can be half inside a declared region, and no
requirement added to `TRUSTED` can see that; the proposal under test is that certification should also have to meet a
share-of-domain bar, with a fourth label, `PROVISIONAL`, for a leaf that is quiet but too coarse to certify. The
protocol is `benchmarks/protocols/e1-4-resolution-demand.json`, frozen 2026-10-19 before its new entry was authored and
before any arm ran, digest `3eb45a9ca9005e2d`; the four documents below cite those bytes, `scripts/e14-run.sh` passed
`--plan`, `--arm`, `--out` and `--archive` and nothing else, and the four identities are `bf3964c8d2d9`,
`9a242fe5a8aa`, `2b75924a550c`, `5b437246799a`.

**What was true before any arm was read.** The reproduction gate re-measured twenty-three published arms — eleven of
`e1-geometry`, eight of `e1-3b-trust-resolution` and the four E1.4 arms themselves — 4155 rows, and got back the same
identity and the same value in every declared field, `wall_ms` except (`benchmarks/analysis/e1-4-reproduction-gate.json`,
`PASSED`, no problems). The four E1.4 arms are in that gate for a provenance reason: the runner refuses to write a
second copy of a measurement it can see is the same one, so a published row is bound to bytes by being replayed into a
scratch namespace and compared, and the bytes doing it here are `ea444fda…` built from `6d41bc0`. The gate's replay also
writes fields the older files predate — six row columns (`non_finite_readings`, `provisional_volume`,
`coarse_certified_volume`, `coarse_certified_share`, `trusted_over_true_coarse`, `leaf_cells`) and four document fields
(`resolution`, `certify_share`, `trust`, `reachability`) — every one of them outside the measurement identity, and the
gate refuses any *other* added or missing key rather than leaving the allowance open.

**The defect the pilot found, and it is not in the numbers E1.4 decides on.** Arms A and C are meant to be one search
making two claims: withholding a certification should move no leaf and spend no extra evaluation. The pilot's fifth
property compares their partitions, and it failed at first — cell counts disagreed on three of five entries (98 against
93, 303 against 253, 378 against 411). The cause was in the search, not the atlas: the acquisition credit summed
`coverage().resolved()`, which counts TRUSTED and SUSPICIOUS only, so a `PROVISIONAL` leaf shrank the progress signal
and the next evaluations landed elsewhere. `Coverage::credit()` is now the figure a search may credit itself with —
everything that is not "we could not measure" — and `resolved()` stays the claim number the rows report (`6d41bc0`).
After that the pilot passes on all five properties with 2196 cells compared, 152 labels moved and 44,256 archive records
matched, and the published run shows the same identity holding at full scale: arm C differs from arm A in
`leaf_cells` on 0 of 100 cells.

**The deciding quantity, and the guardrails, per arm.** One hundred rows per arm: five entries × five seeds × the
320/640/1280/2560 ladder, 120,000 charged evaluations and 19,032,000 instruction steps in each arm, and no refusal on
any arm. `coarse` is the primary metric — mean `coarse_certified_volume`, TRUSTED leaf volume above the frozen
2⁻⁸ = 0.00390625 share bar — `unk`/`prov`/`trs` are mean UNKNOWN, PROVISIONAL and TRUSTED volume, `over` is mean
`trusted_over_true`, `over-rows` is rows with that volume strictly positive, `silent` is rows certifying nothing at all,
`loc` is summed localisations, `cells` mean leaves in the final partition, and the last two columns are paired
differences against A-current on the same (entry, seed, budget) cell.

| arm | rule | coarse | unk | prov | trs | over | over-rows | silent | loc | cells | Δcoarse | Δunk |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A-current | current | 0.54031 | 0.2647 | 0.0000 | 0.5932 | 0.000171 | 40 | 1 | 60 | 244.5 | — | — |
| B-demand | demand | 0.00000 | 0.5535 | 0.0000 | 0.3044 | 0.000054 | 28 | 0 | 60 | 330.2 | −0.540312 | **+0.288799** |
| C-withhold | withhold | 0.00000 | 0.2647 | 0.5403 | 0.0528 | 0.000056 | 37 | 10 | 60 | 244.5 | −0.540312 | 0.000000 |
| D-demand-and-withhold | both | 0.00000 | 0.5535 | 0.0000 | 0.3044 | 0.000054 | 28 | 0 | 60 | 330.2 | −0.540312 | **+0.288799** |

**No outcome of the frozen rule reads as an improvement, and the rule itself has a gap.** Outcome 1 is refused by A's
0.54031 — the corpus can state the question. Outcome 2 fires on one arm: `C-withhold` keeps 0.0426 of the control
entry's 0.8691 mean TRUSTED volume, 4.9% of the reference there, far below the frozen quarter, so it is reported as
certifying almost nothing and is excluded from the outcomes that decide. Outcome 3 is satisfied by no arm: B and D cut
the primary metric to zero, lower `trusted_over_true`, lose no localisation on any entry and hold control-entry
certification above the floor, and each raises mean UNKNOWN by 0.2888 against a ceiling of 0.10. Outcome 4 —
certification discipline, the permitted outcome — was not reached either, and that is the honest reading rather than the
convenient one: `H-RESOLVE` states that it is falsified by *any* ceiling being missed, so the ceiling is not outcome 4's
exception. The freeze enumerates no outcome for "cut the over-claim, gained no localisation, breached the UNKNOWN
ceiling"; `benchmarks/analysis/e1-4-resolution-demand.json` records that as a defect of its own decision rule instead of
resolving it by whichever reading is friendlier. Outcome 5 does not fire (capture 0.6748 is above 0.5), outcome 6 does
not fire (arms did cut), and outcome 7's prediction holds: B's UNKNOWN gives back to TRUSTED between 640 and 1280
(0.7217 → 0.4756 while TRUSTED goes 0.1317 → 0.3857), the crossing the bar's 4 × 2^d arithmetic put at roughly 1000
evaluations. `D-demand-and-withhold` is identical to `B-demand` on every deciding column: once a demand has left nothing
coarse certified, withholding has nothing left to withhold, and the two axes are not independent.

**What the new state is worth, on the pair the freeze fixed.** `capture` — the share of A's real over-claim that sits in
the volume C would refuse — is 0.6748. `cost` — the share of the clean control's certification C refuses — is 0.9510.
`H-RENAME`, the null hypothesis that `PROVISIONAL` is UNKNOWN under another name, is therefore *not* falsified: its
falsifier needs high capture together with *low* withholding on a clean entry, and this is high withholding. One derived
reading makes the shape clearer, and it decides nothing: the withheld set covers 0.9109 of A's certification while
holding 0.6748 of its over-claim, an enrichment of 0.74 — the over-claim is *diffuse* across the certified volume rather
than concentrated in coarse leaves, which is E1.3b's finding restated as a ratio. A scale bar therefore removes about
nine tenths of what the instrument certifies to reach two thirds of a quantity whose mean is 0.000171 of the domain.
`H-WITHHOLD`'s own falsifier is the one thing here that could not be computed: it compares withheld capture against the
capture of the same partition's UNKNOWN volume, and no published column records declared-region overlap for UNKNOWN
leaves — `trusted_over_true` measures certification only. Reported as unmeasured, not as passed.

**Control cleanliness, which E1.3b could not measure, is now measurable and it moved.** `control/symplectic_spring` is
in the run list, registered in `entries.control`, and its suspicious volume is 0.0375 under A and C and 0.0176 under B
and D: demanding resolution *reduced* unjustified suspicion on a clean entry, by refining leaves that disagreed with
their neighbours. It did that with no localisation gain anywhere (60 of 100 rows in every arm, unchanged per entry) and
at +85.7 mean leaves. C moves nothing here, as it must not: a claim-only change cannot change what the instrument finds
suspicious, and that identity is the point of the arm.
**Where the coarse certification actually was.** A's 0.54031 of coarse-certified domain is not one phenomenon:
0.82656 mean on the clean control, 0.63633 on `geometry/narrow_oblique` (whose over-claim no leaf can localize —
localised 0 in every arm), 0.36055 on `granular/fit_band`, 0.54688 on `granular/stroke_reference`, 0.33125 on
`granular/tolerance_stack`. B pays for removing all of it: control-entry TRUSTED falls 0.8691 → 0.3756, 43.2% of the
reference, which clears the frozen quarter but is not a small thing to give up on the entry that declares nothing to
find. C's residual mean over-claim is 0.000056, and none of it is coarse: `trusted_over_true_coarse` is zero in that arm
by construction, so what survives the withholding is certified inside leaves fine enough to pass the bar.

**Three defects, recorded rather than smoothed.** The pilot's cost bound: stopping rule 2 states one entry, two seeds and
the two smallest budgets, and `scripts/e14_pilot.py` runs the full frozen plan (100 charged cells per arm). The cause is
mechanical — with `--plan` the runner refuses every flag that shapes what is measured, so a reduced pilot needs a
reduced frozen plan, and this freeze did not provide one. No threshold, tolerance or criterion moved, and the pilot
declares every deciding quantity it does not measure; what was exceeded is the cost bound. The decision-rule gap above.
And `H-WITHHOLD`'s uncomputable falsifier. All three are in the artefact under `recorded_defects`.

**What the freeze expected, what was measured, and what could not be measured.**

| the freeze named | what it expected | what the run gives | status |
|---|---|---|---|
| `coarse_certified_volume`, the primary metric | that a demand would cut it at least in half | A 0.54031 → 0.00000 in B, C and D, paired −0.540312 on all 100 cells | measured, and cheaper to satisfy than hoped: the bar is a filter, not a discovery |
| `unknown_volume` ceiling +0.10 absolute | that a demand stay inside it | B and D +0.288799, C exactly 0.000000 | measured, ceiling missed by ~2.9× |
| localisation, no entry worse | no loss, and a gain if the rule is a discovery | 60 of 100 rows in every arm, per entry identical, Δ 0.0 paired | measured, nothing gained |
| `trusted_over_true` as the guardrail | not raised by any arm | A 0.000171 → B 0.000054, C 0.000056; over-claim rows 40 → 28 / 37 | measured, lower — and lower by definition in C, which is why it cannot decide |
| certification floor, one quarter on the control | an arm keeps real certification where there is nothing to find | B 0.3756 (43.2% of A) passes, C 0.0426 (4.9%) fails and is reported as certifying almost nothing | measured, outcome 2 fires on C |
| the informativeness pair | capture above 0.5 with cost below 0.5 separates the new state from UNKNOWN | capture 0.6748, cost 0.9510, enrichment 0.7408 | measured, `H-RENAME` not falsified |
| control cleanliness | measurable at last | 0.0375 under A/C, 0.0176 under B/D on `control/symplectic_spring` | measured |
| `H-WITHHOLD`'s falsifier | withheld capture against UNKNOWN capture | no published column records UNKNOWN's declared-region overlap | unmeasurable, reported |
| the budget crossing outcome 7 predicts | UNKNOWN gives back to TRUSTED between 640 and 1280 | B 0.7217 → 0.4756 UNKNOWN with 0.1317 → 0.3857 TRUSTED | measured, prediction holds |

**What this does not settle.** That no arm reached outcome 3 is not proof that no scale requirement could: the bar this
protocol froze is 2⁻⁸ of the domain on a 41×41 grid, one rung of a ladder this corpus can walk, and both new entries are
synthetic one- and two-dimensional models. It is not a proof that `PROVISIONAL` is a synonym for UNKNOWN either — the
test that would decide it is the unmeasurable row above, and the derived enrichment ratio argues the other way without
settling anything. What it does establish, and this is the strongest reading the numbers support: on this corpus the
over-claim is diffuse across what the instrument certifies, so a requirement stated in terms of *scale* trades
certification for honesty at about 4,600 to 1 — 0.540312 of the domain given up for 0.000117 of mean
certified-over-true volume — and
an arm that pays that ratio honestly is not safer by any frozen reading of this file. `TRUSTED` does not become proven
correct under any outcome here, and `PROVISIONAL` does not become probably fine — it means quiet at a scale this
experiment did not certify at.

**The next boundary, registered rather than argued.** Three things follow from the readings rather than from taste. The
falsifier `H-WITHHOLD` needs is computable if a row records declared-region overlap per label, so an `unknown_over_true`
column is the cheap instrument change that would make the next version of this question decidable. The cost bound on a
pilot belongs in the protocol file, not in prose, so that a schema-3 freeze can name a reduced plan rather than a reduced
scope. And the ceiling that decided this experiment measured the wrong thing: an intervention that changes the partition
wholesale was bounded by an absolute rise in UNKNOWN, and the informative comparison is UNKNOWN *per unit of over-claim
removed* — B pays 0.288799 of UNKNOWN for 0.000117 of mean over-claim, about 2,500 to 1, which no absolute ceiling of
0.10 would have surfaced as a ratio. None of that is a reason to re-read these four documents under a
different rule; it is the shape of the next one.

## E1.5: where the unsupported claims live, and what removing them costs

E1.4 could not decide its own question because its corpus had no entry that both over-claimed and was
resolvable: on every box-declared entry the certified volume inside a declared region came out at or near
zero, so the arms were comparing absences. E1.5 asks the question that gap points at — whether APORIA can
say *where* it makes unsupported trust claims, and whether a truth-blind spatial rule can reduce those
claims at an acceptable cost in useful certification, uncertainty, false suspicion and computation. The
protocol is `benchmarks/protocols/e1-5-spatial-uncertainty-cost.json`, the first `aporia.protocol/4`, frozen
2026-10-19 before its four new entries were authored and before any arm ran; digest `4bfa6855279d165f`,
which moved twice for prose the corpus contradicted and for no threshold, ceiling, criterion or deciding set
(`amended_before_running` holds all five sentences, including the pre-run measurement described below). The
four documents cited here are `70c361de4f69`, `d90d9fa0a9fb`, `c43da22fe65c` and `7a1c11fbd1bf` for arms
`A-current`, `B-size`, `C-density` and `D-density-and-demand`; `scripts/e15-run.sh` passed `--plan`, `--arm`,
`--out` and `--archive` and nothing else.

**The metric is a region denominator.** `certified_over_region_share` is `trusted_over_true_union /
declared_union_volume`, both recorded in the row: how much of the answer key the instrument signed off as
clean. E1.4's domain denominator could not say, on the committed corpus, because the whole certified
over-claim there is 0.000171 of a domain whose regions cover 0.1609 of it — a domain denominator lets any
thin region look safe and turns a comparison between entries into a comparison of region sizes. The four
label-overlap columns (`trusted_over_true_union`, `unknown_over_true`, `suspicious_over_true`,
`provisional_over_true`) are new to this experiment and are what makes the two cost rules computable: an
exchange rate of domain left unmeasured per domain of false certification removed, whose ceiling is 1.0
because 1.0 is break-even rather than a hope, and a withdrawal bound that says an arm may not give up
proportionally more of what it certified *correctly* than the over-claim it removed. `not_applicable`,
`not_measurable` and `no_benefit` are named states, with their tallies printed beside every mean.

**What was true before any arm was read.** The reproduction gate
(`analysis/e1-5-reproduction-gate.json`, `PASSED`: 23 arms, 4,155 rows, every declared field identical,
binary `15feac44…` built from `981f36f`) had a first run that *failed*, and that run is published too
(`analysis/e1-5-reproduction-gate-first-run.json`): writing the certification-criterion field into the plan
section had renamed E1.4's three withholding arms over a field they could not have read, so their archive
directories refused them. Fixed forward in `981f36f` — an inert field renames, and must not be written — and
the gate re-run. The pilot (`analysis/e1-5-pilot.json`, `PASSED`) ran the frozen `pilot` scope itself: two
arms, two entries, two budgets, two seeds, eight rows per arm and 3,840 charged evaluations each, with all
six named checks clean; that is the deviation class E1.4 could not avoid, closed by putting the scope in the
file. Run verification (`analysis/e1-5-run-verification.json`, `PASSED`) records 120 rows per arm, equal
charged cost across the four arms to the evaluation (144,000 evaluations and 19,416,000 instruction steps
each), 100 of 120 rows per arm able to carry the metric with the other 20 named as the control's
`not_applicable`, zero geometry refusals in all 480 rows, and 24 archives that replay 13,224 records each
and hash clean against their own manifests.

**The result is outcome 5, and it is a real negative.** Under the default instrument the deciding entry
`granular/quiet_band` certifies 0.06875 of its own declared region; `B-size` takes that to 0.00156,
`D-density-and-demand` to 0.00313 and `C-density` to exactly nothing. Every guard holds:
`detected_regions` and `localised_regions` never fall on any entry, the control's false suspicion never rises
above `A-current`'s paired value, no arm is under the silence floor, and the withdrawal rule passes
comfortably — the arms keep 46 to 49 per cent of the certification they were right about while removing 95
to 99 per cent of the over-claim. What fails is the exchange rate: 203.7 domain of extra unmeasured space per
domain of false certification removed for `B-size`, 214.4 for `C-density` and 207.4 for `D`, against a
ceiling of 1.0. So the freeze's rule 5 fires — the reduction is priced and not worth having — and H-REGION is
answered from the side E1.4 could not reach: a truth-blind spatial rule *can* remove essentially all of the
unsupported regional certification this corpus contains, and it costs about two hundred times what that
certification was worth signing off on. The two criteria barely separate: density removes more of the
over-claim and pays a fifth more blindness; on `granular/mixed_cell` the density criterion changed nothing at
all (0.0005217 under both `A-current` and `C-density`, while both demanding arms reach 0.0003216) because its
partition is `A-current`'s cell for cell and a rule that only relabels has nothing there to withhold.

**Where the volume went, in the instrument's own columns.** On `quiet_band`, `A-current` holds 0.5803
trusted and 0.3534 unknown, with 0.4859 of the domain certified in leaves coarser than the bar. `C-density`
keeps the partition exactly — the same 227.8 mean cells, the same 0.3534 unknown, the same 0.0663 suspicious
— and moves 0.2785 of the domain from TRUSTED to PROVISIONAL, which is the control claim the freeze states as
a prerequisite: withholding changes what is claimed, not what was searched. `B-size` cannot do that. Demanding
resolution rebuilds the partition (324.4 mean cells) and the withheld space becomes UNKNOWN (0.6351) rather
than a withheld claim. The withheld space is *less* likely to contain the declared region than the unmeasured
space is: 0.0027 of region per unit of PROVISIONAL against 0.3402 per unit of UNKNOWN, measured on the 80
paired rows whose partitions are recorded as the same.

**Two things this experiment could not do, stated plainly.** Outcome 10, the mechanism test, is not
computable from any column the instrument records: deciding whether a certified leaf held an evaluation
*inside* the declared region needs the leaf's sample positions against the region, and a row carries sample
counts and region overlaps with no link between them. The freeze asserted the test was computable; it is
reported unevaluated here, with its proxy labelled as a proxy. And outcome 9's condition cannot distinguish a
rename from a difference, because "no more region per unit than" is satisfied just as well by "a hundred and
twenty-five times less", so it fires on this corpus while the two states are manifestly not carrying the same
information. Both readings are in `analysis/e1-5-spatial-uncertainty-cost.json`, and the decision does not
rest on either. The deciding set was never listed by the freeze either: the analysis reads it as
`entries.resolvable`, declares that reading before printing, and reports the same figures over
`entries.run` minus the control so the choice is visible rather than load-bearing.

**What none of this claims.** `TRUSTED` does not become proven correct and `PROVISIONAL` does not become
probably fine; a fall in TRUSTED volume is not safety unless the metric and both cost rules say so, and a
rise in UNKNOWN or PROVISIONAL is not knowledge; a policy that certifies nothing is the absence of a
measurement, not the best policy at certifying; and a reduction on `granular/semantic_step` — 0.0 under every
arm, as its own record says it must be — is not a win for a spatial policy under any reading. Nothing here
settles whether an unsampled violation exists, and nothing here is a claim about curved regions: on a carved
declaration the decomposition is a lattice estimate, which is why the deciding entries are box-declared and
why `granular/tolerance_stack`, carried over and carved, appears in the sensitivity reading rather than being
silently folded into the boxes.

## The controls, and a correction to this file

The first version of this file reported the controls as "0.9% random, 2.8% stratified, 2.9% adaptive"
and concluded that no run was clean. The conclusion was right; the table was only half the data. Those
numbers were the mean suspicious volume at the *top* of the ladder. Computed the same way from the same
JSON at every budget, the first run was far worse than this file admitted. Mean suspicious volume over
the control campaigns at each budget (18 per row until the third control arrived):

| budget | 40 | 80 | 160 | 320 | 640 |
|---|---|---|---|---|---|
| first run | 38.9% | 46.5% | 45.1% | 12.0% | 2.55% |
| second run | 0.22% | 0.82% | 0.78% | 1.22% | 2.30% |
| current (corroboration) | 0.07% | 0.02% | 0.09% | 0.11% | **0.15%** |
| symmetry run (three controls) | 0.04% | 0.01% | 0.06% | 0.07% | **0.10%** |

The last row is the same measurement with `electromagnetics/coupled_coils` added, so it averages 27
control campaigns per budget instead of 18; the two original controls are unchanged campaign for
campaign.

That a table in this file understated the problem is a documentation failure, not a measurement one:
the numbers were in the JSON the file claims to explain, and the summary was read from the interesting
row instead of the whole column.

Where the controls are now:

- **73 of 90 control campaigns report no suspicion at all** — 10 of 90 in the first run, 29 of 90 in
  the second. Measured the same way over three controls it is 118 of 135: `electromagnetics/coupled_coils`
  is clean in all 45 of its campaigns.
- **7 of 18 control sweeps are clean at every budget in the ladder.** This was the headline bad number
  in the first version of this file, "not one run reported zero suspicion anywhere", and it is now
  false in the good direction. Across the three controls it is 16 of 27.
- **11 of 18 still flag something at some budget**, and what remains is 0.39% of the domain at a time —
  a cell or two in an atlas of dozens.

What those remaining flags are made of, from `aporia-bench explain`: cells where two channels did
agree, or where a rule really did fire at a point the ground truth calls correct. The rule that
addresses the rest is now in place — `Policy::suspicious_channels = 2`, so one channel's opinion holds
a cell at UNKNOWN rather than making it SUSPICIOUS, unless an absolute fact fired there — and what it
did *not* remove is the boundary of what this build can decide without more evidence. It is reported
as that, rather than tuned further.

The cost of the rule is ignorance, and it is visible: on the controls at the top of the ladder the map
is now roughly half TRUSTED and half UNKNOWN (corpus-wide at 640, adaptive `trusted 0.603, unknown
0.199`), because cells whose only claim was one loud channel are neither suspicious nor trusted. A
Trust Atlas with three labels has to be allowed to use the third one.

## Corpus-wide volume and unjustified suspicion

Mean over the runs at the top of the ladder, per strategy (60 runs per row until the third control,
63 in the last three):

| | suspicious volume | of which unjustified | control suspicious |
|---|---|---|---|
| first run — adaptive | 0.0211 | 0.580 | 0.0292 |
| first run — stratified | 0.0209 | 0.613 | 0.0271 |
| first run — random | 0.0176 | 0.599 | 0.0202 |
| second run — adaptive | 0.2163 | 0.451 | 0.0247 |
| second run — stratified | 0.2366 | 0.457 | 0.0254 |
| second run — random | 0.2157 | 0.437 | 0.0189 |
| current — adaptive | 0.1982 | 0.341 | 0.0013 |
| current — stratified | 0.2110 | 0.308 | 0.0000 |
| current — random | 0.1980 | 0.354 | 0.0033 |
| symmetry run — adaptive | 0.1888 | 0.324 | 0.0009 |
| symmetry run — stratified | 0.2009 | 0.292 | 0.0000 |
| symmetry run — random | 0.1886 | 0.335 | 0.0022 |

The last three rows are the same campaigns as the previous three plus one clean control, so their
means are lower for arithmetic reasons rather than behavioural ones: multiply a `current` suspicious
volume by 60/63 and you get the symmetry-run figure. The unjustified column moves for that reason and
one other, recorded in the symmetry section: a clean control reports `false_positive_fraction =
Some(0.0)` while a clean non-control run reports null, so the new entry's zeros are averaged and the
old ones were not.

Suspicious volume rose an order of magnitude between the first and second runs while the
*unjustified* share fell, and that is not a contradiction: in the first run most cells that should
have been suspicious were not labelable at all (`trusted_volume: 0`, everything UNKNOWN), and the
suspicious volume that did exist was slivers produced by a refinement bug. 0.021 of a broken atlas is
not a better false-positive rate than 0.216 of a working one. The columns that matter are the third
and the fourth, and both improved again under corroboration.

## Boundary precision

`boundaries` is measured against the declared transition in each entry's `truth.json`, normalised by
the axis width, and only exists where the atlas produced a band — two labelled cells that disagree.

| | first run | second run | current |
|---|---|---|---|
| boundary-checked rows | 810 | 810 | 810 |
| rows with at least one band | 585 | **627** | 579 |
| bands inside the declared tolerance | 165 | **247** | 238 |
| median normalised error | 0.0746 | 0.1044 | 0.1044 |

The symmetry run reproduces all four of the *current* column exactly (810, 579, 238, 0.1044): the new
entry declares no transition, so it contributes no boundary rows, and the entries that do are measured
by campaigns that did not change.

Band coverage rose between the first and second runs because TRUSTED became reachable at all: a band
needs two labelled cells, and in the first run many cells could never be labelled trusted, so the
boundary of a known square root reported `"error": "no band on this axis"`. Corroboration gives back
part of that (579 rows, 238 inside tolerance), because cells that used to be suspicious on one
channel's word are now UNKNOWN and an UNKNOWN cell forms no band. The median error did not move, at
0.1044 of the axis width in both later runs — coarse, and the price of an axis-aligned partition with
a `min_samples` floor. All of these movements are reported, including the ones worse than the
previous build. A precise-looking 0.0746 measured on an atlas that could not label anything is not a
better result than a coarse 0.1044 measured on one that can.

## Where localisation still stops working

Three distinct limits, and they are not the same problem.

- **Sample density.** `synthetic/tenth_pct_3d` is a well of half-width 0.0464 on each of three axes, so
  its volume is 1.0e-4 of the domain and 640 evaluations *expect* 0.064 hits inside it — fewer than one
  run in fifteen touches the fault at all, whatever the strategy. It detected in 9 of 9 sweeps in the
  first run and in 0 of 9 now. Those detections were noise: cells flagged by the elasticity artifact
  and the invented monotonicity claim, tinting so much of the space — up to 87.5% of a control's
  domain at a budget of 80 — that one of the resulting slivers brushed the true box. This is the
  clearest example in the corpus of a "detection" that was never a detection, and it accounts for most
  of the drop from 153 to 134.
- **Partition resolution.** `analytic/reciprocal_bound` is 2e-6 wide and `narrow_1d_unreachable` is
  2e-6 across; `Policy::max_depth` is 12, so a unit axis cannot be narrower than about 2.4e-4. They
  are beyond what the representation expresses at any budget in the ladder, and they stay in the
  corpus so that fact is visible rather than rhetorically buried.
- **Curvature.** `ode/euler_decay_2d`'s boundary is the hyperbola `k*dt = 1`, declared as 24
  rectangular slices each a strict subset of the true region. Detection succeeds at 40 on every seed
  and localisation never does: the cost of an axis-aligned partition against a curved transition, paid
  in cells.

## Counterexamples, replay, and the cost of finding

- **Replay: 60 of 60 archived runs reproduced bit-for-bit, 35,712 executions, zero mismatches**, in the
  three 900-campaign runs, and 63 of 63 with 37,506 executions in the current 945-campaign run. Every
  archive was written by the harness at the largest budget for seed 1, opened
  with `Loaded::open`, checked against its manifest digests, and re-executed against its own recorded
  A-IR; outputs, traces, raised flags and instruction-step counts are compared as bit patterns. This
  is the one number in this file with no asterisk on it. The three new archives are the symmetry
  control's, so the swapped executions are inside what replay re-checks.
- **Minimisation produced a verified smaller description for 287 of 341 individual findings across the
  three 20-entry runs** (14 entries in the first, 15, then 16) — and for **341 of 341 in the current
  run**, with all 19 entries that produced findings represented. The count of attempts fell when
  findings were merged, because there are fewer claims to minimise, and the verified share held at
  84.2% (88.8% before merging) until the risk-threshold oracle landed. The entries that never produced
  one failed because the counterexample oracle asked whether a
  *declared rule* fails, and a finding produced only by the measurement channels violates no rule, so
  ddmin had nothing to preserve. That is now a second oracle rather than an open hole — see "The
  risk-threshold oracle" below, including what its 100% does and does not prove.
- **Duplicate discovery rate: 0.447 → 0.625 → 0.677 → 0.469**, averaged over the runs at the top of the
  ladder that have a declared region and at least one finding (162 rows in the first run, 149, 148 and
  148 in the later ones). The metric counts a finding as a duplicate when it is assigned to a region
  the report has already claimed (`metrics.rs::duplicate_rate`). It rose with the labelling fixes —
  one region now produces many findings where it produced a few narrow ones — and the rise was then
  partly undone by `merge_findings`, which folds suspicious cells into one claim when they carry the
  same loud claims and their boxes abut into a box. Mean findings at the top of the ladder went
  53.0 → 80.2 → 73.5 → **15.4** for the same detections: nothing about the atlas changed (suspicious
  volume, band coverage, detection and localisation counts are identical to the previous run), only
  how many sentences the report writes about it. A merged finding still names every constituent cell
  and sums their samples, so the claim can be checked against the evaluations it was built from.
  The remaining 0.469 is region-level duplication across cells that do not abut, which a box merge
  cannot reach; the honest next step is reporting per region rather than per connected component.
- **Compute cost should be read from `instruction_steps`, not `wall_ms`.** `instruction_steps` is
  deterministic and identical across runs for a given entry, strategy, seed and budget (640 evaluations
  of `sqrt_domain` is 640 steps; of `naive_euler_spring`, 525,440). `wall_ms` is not: the same
  evaluations with the same finding counts took 58-70 ms per campaign in the second measurement and
  7-9 ms in the current one, and a third run on the current build (`results-1791126020.json`)
  reproduced the lower figure. Nothing in the change accounts for eightfold on identical work shapes —
  the label rule does reduce refinement, but `sqrt_domain`'s atlas size and finding count are
  unchanged between the two. It is reported as measured with the cause not established, which is
  exactly why this file quotes steps whenever it needs a cost.

## What the Behavioral channel's scale is actually made of

`coupled_coils` declares `check symmetric(reactance wrt (turns_a, turns_b))` and leaves the product
un-parenthesised on purpose: the base point evaluates `(0.3*Na)*Nb` and the swap evaluates
`(0.3*Nb)*Na`, which round differently at isolated points. One such reading, at 1.1677e-16 relative,
was the only Behavioral evidence in that campaign — fewer than eight of its own measurements, so the
relation gets no stratum of its own and the channel-wide reference is what its claims are scored
against. `Calibrator::fit` clamps that reference to `MIN_SCALE` = 1e-12. The question this section
answers is whether that guard is protecting the report from the evaluator's rounding or deciding
which real violations get believed. It was answered by measuring, not by choosing a constant that
flatters a table (`aporia-bench/tests/behavioral_scale.rs`, budget 400, seed 1, every base point
swapped; five models differing only in the size of the term that breaks the symmetry).

| the model's symmetry is | swaps sampled | differing swaps | largest relative asymmetry | fitted Behavioral scale | loudest calibrated strength | peak risk | SUSPICIOUS volume | findings |
|---|---|---|---|---|---|---|---|---|
| exactly true, parenthesised | 100 | 0 | 0 | 1.000e0 (unfitted default) | 0.000 | 0.000 | 0.0000 | 0 |
| exactly true, re-associated | 100 | 0 | 0 | 1.000e0 | 0.000 | 0.000 | 0.0000 | 0 |
| violated by ~1e-14 | 100 | 74 | 6.226e-15 | **1.000e-12 (the guard)** | 0.000 | 0.000 | 0.0000 | 0 |
| violated by ~1e-10 | 100 | 97 | 6.186e-11 | 4.141e-12 (its own median) | 1.000 | 1.000 | 0.0000 | 0 |
| violated by ~1e-3 | 100 | 97 | 6.184e-4 | 4.141e-5 | 1.000 | 1.000 | 0.0000 | 0 |

**The guard is the right order of magnitude for the artifact, and no change to it is supported.** The
reassociation artifact is rare — at this seed and budget it did not appear at all — and where the
corpus has measured one it was 1.1677e-16, four orders below the 1e-12 the guard pins the scale to.

**The guard is also load-bearing in a direction this file had not stated.** The ~1e-14 row is not an
artifact: that model's declared symmetry is genuinely violated wherever the difference shows. Its own
median sits below the guard, so its stratum is clamped the same way the channel is and every item
scores zero excess. A real violation of a declared relation is invisible below roughly 1e-11 relative.
That is defensible — double precision promises little across a three-term expression — but it is now a
measured consequence of the constant rather than an assumption about it.

**Strength saturates, so the dose-response is read in the magnitudes.** `1 - exp(-excess)` pins the
1e-10 and 1e-3 cases both at 1.000, differing only in the last digits. An earlier draft of this test
asserted the scores had to be strictly ordered and failed on that; it would have been testing the
exponential rather than the instrument.

**The result that matters is not about the scale.** A model whose only defect is that its declared
symmetry fails — at 97 of 100 swapped points, evidence strength saturating, peak fused risk 1.000 —
reports `suspicious 0.0000` and zero findings. A relation violation is recorded as a *measurement*, and
`Policy::suspicious_channels` requires two channels to corroborate a measurement, whereas a *fact* (a
rule that fired, an output that left the real numbers) needs none. So `require` can flag a cell alone
and `check symmetric` cannot, however often or however loudly it fails. The corroboration rule is
working as designed and this section reports its cost: a pure symmetry defect is currently something
APORIA measures and refuses to call suspicious.

Whether a violated *declaration* should count as a fact rather than a measurement is open, and it is
not settled here. The counter-evidence is this corpus's own control: `coupled_coils` is a control
precisely because its symmetry evidence must not become a finding, so promoting relations to facts
would need the promotion gated on calibrated strength — nonzero, which the guard already decides —
and measured against the full ladder before it could be claimed. Until that A/B exists, the behaviour
is pinned by test rather than changed by preference.

## Reading this table later

`aporia-bench run` regenerates the JSON, and every archive it writes replays. The corpus verifies
before any measurement runs — `run` refuses to produce numbers when a declared region does not hold
against direct evaluation of the model's own rules — so a change in these columns means the method
changed, not that a ground truth drifted. The design rationale for each change is documented alongside
the commits, and the code for each claim is in the commit named against its file in the table at the top
of this one.

The files above are named for the second they finished, which made a measurement's identity a fact about
the clock: re-running one plan produced a second artefact that could not be recognised as the same
question, and "have I already measured this?" had no answer short of diffing two files by hand. New runs
are named for the measurement instead — a 12-character digest of the `plan` block and the entries it
covered, recorded inside the file as `identity`. A rerun of one plan is therefore refused rather than
duplicated (`pass --out DIR to keep both`), and a change to a budget, a strategy, a seed, an
evaluation-costing rate, the entry selection or a `truth.json` claim yields a different name, because it
is a different measurement. Where the run happened is not part of the name: that is provenance, and it
stays in the document's `environment` block.

Nothing here was renamed. The twelve timestamped files keep their names and their place in the history,
and `aporia-bench verdict <file>` prints the identity each one implies from its own recorded plan and
entries, so an old measurement can still be addressed by the experiment it was:

```
identity  e8a100bbf082  (derived from the plan and entries it records)
```
