# Limitations, and the questions that come up

What APORIA does not do, what it has not measured, and what it refuses to claim. This is the page to
read before quoting a number from this repository.

## The research claim

The question used to be whether a computation-aware, multi-evidence search localises regions of
distrust with fewer executions than simpler exploration. A prior-work pass
([`prior-work.md`](prior-work.md)) found that this is already the published objective of the
excursion-set and active-learning-reliability literature — AK-MCS labels a domain safe / failure /
uncertain under a simulation budget, and Azzimonti et al. produce an inside / outside / inconclusive
partition with error control and a stopping rule. Against that work, beating random and stratified
sampling is not the interesting comparison.

The question has therefore been split in two. The search half has now been measured and came back
unseparated, so what is left is the evidence and the artefact:

- **The evidence hypothesis.** Does fusing five heterogeneous signals, calibrated and correlation-discounted
  against the same run, localise regions that no strict subset of them localises at the same budget?
  Measured in **the channel ablation (run across 11 arms, grid 41, 105 sweeps each, all 3,465 outcomes budget-charged
  and census-verified): partially supported on this corpus.** Removing Physical causes 39
  localisations to be missed, but Physical alone matches the full instrument on all 59 localised cases,
  while the other 4 single-channel arms miss all 59. Evidence fusion did not localise something no
  strict subset could on this corpus. Two things this does **not** say, both because the corpus rather
  than the channels set the limit: it does not say Behavioral is unimportant — Behavioral had almost
  nothing to say to test (across the whole full-instrument run it computed 18 readings and spoke on 3
  of the 18 fault entries, because exactly one fault entry declares a `check` relation at all while
  the other two declarations sit on controls, so its null is vacuous rather than empty), and it does
  not say calibration or correlation-aware fusion are pointless — the channel ablation ablated *channels*, not the
  fusion machinery, which is the question two further ablations ask, of the calibration and of the correlation discount, and neither has been run.
- **The evidence hypothesis, re-measured on geometry the atlas does not partition along (the geometry experiment).** The channel ablation left one
  specific criticism unanswered: its corpus was boxes aligned with the axes the atlas splits, so
  Physical's parity might describe the instrument or might describe the corpus. **The geometry experiment tested that, and
  the answer is family-wise rather than one number.** The same eleven arms, ladder, rates and seeds ran
  over a diagonal half-plane, four curved regions and three discrete-choice entries. On the 20 geometry
  pairs and the 15 discrete pairs the full instrument localises 13 and 15, and a Physical-only arm
  localises those same pairs at those same budgets — both difference sets empty, which is the outcome the
  pre-registration decided on. So the axis-aligned shape of the channel ablation's corpus is not what made Physical look
  dominant, and on the discrete entries the result is the stronger form: the atlas partitions a
  `Choices` axis as a continuous span, and Physical alone still found every declared branch. The edge
  family did not test the question at all: its 10 pairs are localised by no arm because no leaf the
  policy permits (depth 12 → 2.441e-4 of the domain) can be half inside a region 2.5e-6 wide, and one of
  the two edge entries is detected by nobody. Seventeen of the 45 pairs in the frozen universe are
  unresolved for resolution reasons, not channel reasons, and they are reported as such: they are not
  evidence that fusion is unnecessary, and they are not evidence that Physical suffices either. Fusion's
  necessity remains unestablished — and on the geometry this corpus could actually reach, it remains
  unestablished on evidence that now spans boxes, curves and choices.
- **The artefact hypothesis.** Does an atlas whose every region carries re-executable provenance change what a
  reader can do with a result? Parts of this are tested in this repository; whether it counts as
  research rather than engineering is open.
- **The baseline comparison.** Adaptive versus a level-set baseline. **Run, and not separated** (see the list
  below). The arm stays in the default plan whatever it measures.

The measured answer to the *old* question is **a negative, and it has now been measured against the
baseline the literature actually uses**:

- Adaptive localises `electromagnetics/rlc_resonance`, a band 0.088% of the domain, at a budget where
  neither random nor stratified localises anything at any budget tested.
- It *loses* on two entries where plain coverage is simply the right tool.
- After the fixes that made the baselines better rather than worse, the advantage is **one entry wide**
  out of 21 swept entries, 189 sweeps, 945 campaigns.
- **The baseline comparison (run):** a fourth arm, `levelset` — a budgeted single-threshold bracket search over the model's
  own declared rules, needing none of the evidence instrument — reaches the same number of entries as
  adaptive (13 of 18) and resolves *more* of them across seeds (65 seed-rows to 60). The two arms tie or
  fail together on 15 of 18 entries; adaptive is cheaper on three and never dearer. By the criterion
  fixed before the run, **the search is not separated from the baseline**, so nothing in this repository
  may claim a search contribution on this corpus. What the instrument buys is earlier localisation on
  three entries, not reach.

- **The spatial-uncertainty experiment (run):** can the instrument say *where* its unsupported trust claims are, and can a truth-blind
  spatial rule reduce them at an acceptable cost? Measured, and answered in two parts. The location is now
  recordable: four per-label overlap columns on union geometry, with the decomposition refused rather than
  estimated where a region is not a sum of boxes. The reduction is real and not worth having: on the entry
  authored for it the default instrument certifies 0.06875 of its own declared region, a density-withholding
  arm takes that to exactly nothing while changing no cell of the partition, every other guard holds, and the
  exchange rate is 203.7 to 214.4 domain left unmeasured per domain of false certification removed against a
  ceiling of 1.0 that is break-even. So the frozen rule reports the reduction priced rather than the
  hypothesis confirmed, and the definition of `TRUSTED` stays unresolved — which is what this freeze said a
  negative would mean. Three limits are about the instrument and are recorded rather than smoothed: the
  mechanism question (did a certified leaf hold an evaluation *inside* the declared region?) is not
  computable from any column a row carries, so the account of *why* the over-claim happens is still
  untested; the test meant to distinguish `PROVISIONAL` from `UNKNOWN` is written as an inequality that
  fires on a difference just as well as on an equality, so it cannot mean its own sentence; and the whole
  deciding signal sits on five rows of twenty, all at the smallest frozen budget, which the pre-run
  measurement said before any arm ran.

One entry, and a baseline that matches the method's reach, is not an answer. And since the pass, no
claim of novelty appears anywhere in this repository: the metamorphic relations are standard,
minimisation is standard, dependence-aware fusion is standard outside testing, calibrated scores are
standard, and the three-label map is a known shape.
What survives is narrower and is listed at the end of
[`prior-work.md`](prior-work.md) — a five-signal score fitted from the run it grades, provenance under
every labelled region, a minimised case re-executed at its own witnesses, and honest refusals.

## Scientific limits that are part of the design

- **`TRUSTED` does not mean proven correct.** It means no current evidence of a problem under the
  tested assumptions and the evidence model that produced the map. A clean bill for a region is a
  statement about the samples and channels that region received.
- **A proof is about the rule in the file, for the range in the file.** `aporia prove` does not know whether it is the right
  rule. Of 1317 slips of the pen in the laws of the catalogue, 19% pass units and proof unnoticed, and 29% where a law
  holds for every input ([measurement](../software/research/mathematics/README.md)).
- **"Exactly when" is found by solving for one input** (or by trying every value of whole numbers). A border that is
  several conditions at once, as the triangle inequality is, is not found, and 14 of the 92 rules of the catalogue with a
  border in one or two inputs get none. Only where rule and condition are linear does Lean check it.
- **`aporia decide` has a small solver.** It reaches R(3,4) = 9 and not R(3,5) = 14. That there is no solution rests on
  the clauses being made rightly from the model and on the checker of the proof, and neither is proven; no Lean theorem.
- **`aporia recognise` gives a conjecture.** It searches the constants you give it, with small whole numbers. A miss does not
  say that a number is none of them, and a hit is agreement to the digits given and not a proof.
- **`aporia antiderivative` looks for a difference at 4001 points.** A difference that only shows between them is not found;
  the answer is then `not shown either way`, and never `right`.
- **Lean confirms only the half about real numbers,** and of it what its checker can follow: no `solve`, no `flow`,
  nothing where the two sides meet, except by hand, no rule with `or` or `implies`, nothing without an end, and an `if` only with one comparison and where both sides exist at its border. What is
  assumed is in the statement, and its checker does not use it. For a border it confirms both sides up to a small distance, and with
  several inputs the largest box of each kind. A [second program](../software/checker/README.md) checks the ones about real
  numbers and shares no code with the first, but it comes from the same hands. The binary64 half depends on one program. An
  inequality whose two sides are equal somewhere is decided in the real numbers if it comes down to a polynomial of up to
  four variables and degree six, or if a derivative says at which end to look. Otherwise it stays undecided there. As
  binary64 calculates it stays undecided in any case, and is often false for single numbers.
- **The compiler is tried, not proven.** `aporia compile --check` compares at the inputs it draws, with GCC and Clang on x86-64 and
  AArch64 under Linux and Apple's Clang on a Mac; no compiler on Windows is claimed. `aporia flags` tries seven sets of flags
  ([what it does not show](compile.md#what-this-is-not)).
- **A condition helps where an input can be written out of it.** `assume a <= b + c` becomes `a = b + c - d`. One in which every input is
  squared, or under a root, only leaves out the parts of the domain where it is false, and what lies along its border stays undecided.
- **Of a range without an end no share can be told,** and nothing can be sampled from it. In binary64 such a range ends at the largest
  number, 1.8·10³⁰⁸, and a square overflows long before.
- **`use` takes over formulas and not proofs.** What was proven of the other model was about its ranges.
- **Induction is tried and not searched for.** It finds closed forms that are polynomials, and rules that carry themselves
  from one round to the next. It does not look for a stronger rule, and says nothing when it fails.
- **The catalogue shows what the instrument can follow, not what a field needs.** 7 of the 54 fields have one law. No law of
  topology, group theory or complex analysis is in it, and none is about a partial differential equation.
- **A differential equation is followed for a while and from a narrow box.** The enclosure of a wide range of starts grows until
  it says nothing, and boxes are cut until the limit of work is reached. A right side with a corner (`abs`, `min`) where the
  solution crosses it is not followed.
- **`solve` has one unknown** (#261), and its answer is a number of solutions. The solution itself cannot be used in the model.
- **Dropping a parameter in a minimised case is a sampling claim.** "The failure survived samples
  across its whole declared domain", not "the failure is independent of it". The witness points are
  listed by `Case::witnesses()` so the basis is visible; making it a proof needs symbolic reasoning
  about the model, which this project does not claim to do.
- **An interval in a case is a boundary in the samples.** Bisection assumes monotonicity between the
  value and the edge. A failure region with a hole in it is reported as the interval the samples
  support, and that is stated rather than hidden.
- **A minimised risk case is not "the same region, smaller".** Measured on `rlc_resonance`, a
  Physical-driven finding's reduced case pinned axis 0 at 1.29898 while the labelled cell spanned
  [2.039219, 2.041658] — because dropping an axis hands that axis back to the whole declared domain,
  which is exactly what the claim says.
- **A finding made only of a declared relation cannot be minimised at all.** Relations are judged over
  the whole record set; rebuilding one from a candidate's three-point neighbourhood would produce a
  louder claim than the report made. The oracle refuses, and a test asserts the refusal.
- **The Behavioral channel's noise floor has a measured cost.** `MIN_SCALE = 1e-12` in calibration is
  four orders of magnitude above the artifact it exists to swallow, so a real violation below roughly
  1e-11 relative scores zero and a single-channel violation never flags — `Policy::suspicious_channels
  = 2` requires corroboration. Both are recorded with their counter-evidence rather than assumed away.
- **Calibration reads "uniform" as "typical", except for the reference path.** A channel's strength is
  the excess over the median of its own readings, so when every reading is equally anomalous nothing
  stands out and the strength is 0. `aporia run` opts the Differential channel out of that
  (`Config::absolute_differential`): above a relative disagreement of 1e-6 (`DIFFERENTIAL_FLOOR`, the f32
  precision gap) its strength comes from the size alone, which is what makes `(1e16 + x) - 1e16`
  SUSPICIOUS there. The library default and the benchmark keep the relative calibration, because every
  published number was measured with it and would not reproduce otherwise; so on the benchmark's
  semantics a model that loses every digit *everywhere* is still read as typical. The Numerical channel and
  the others are relative on every path, so a model that is *uniformly* sensitive in every cell is still
  not called suspicious by them.
- **Ground truth is rules-and-divergence only.** `corpus::violates` decides a declared region from the
  model's own rules, so a fault that exists only in a measurement channel has no ground truth and
  cannot be scored. That has withdrawn two candidate mutants; the gap is open.
- **Unbounded domains are refused, not analysed.** A parameter extent that is infinite has no defined
  volume fraction, no workable bisection and no sampler; APORIA has no exploration window separate
  from the declared domain, so it asks for the extent that will actually be sampled instead of printing
  `NaN` for coverage.
- **Correlation between channels is measured per run**, from that run's own records. A run with few
  samples has a weak estimate, and `correlation_samples` is archived so the reader can see how weak.
- **A `TRUSTED` label can be earned by silencing the channel that was withholding it.** The channel ablation measured
  this directly: on `aerospace/projectile_clean` at seed 1 and budget 320 the full instrument marks
  **100% of the domain UNKNOWN and none of it suspicious**, while the arm blind to Sensitivity marks
  the same domain **100% TRUSTED** (and so do the arms that keep only one channel). The volume was
  measured either way — Physical applies to every record — but the labelling policy holds a cell at
  UNKNOWN when one channel's reading is loud and nothing corroborates it, and an arm that cannot hear
  that channel is no longer held. So an arm with *less* evidence is not merely less cautious in this
  build; on those pairs it is more decisive. This is the documented cost of the three-label policy
  (a suspicious cell needs two channels; trust needs the channels that ran to stay quiet), not a
  defect the channel ablation fixed: changing the corroboration rule because one channel looks unhelpful would destroy
  the comparison that measured it. What is now true is that `TRUSTED` means *quiet under the channels
  this run was allowed to consult*, and every results row records which those were.
- **`TRUSTED` sitting on a region the model really violates is now measured, traced, and not a metric
  defect.** The geometry experiment pre-registered a pass condition — on its two edge entries every arm must report
  `trusted_over_true` (the fraction of the domain that is both labelled TRUSTED and inside a declared
  region) of exactly 0. It failed as written: 87 of 330 edge rows report a non-zero value, 81 of them at
  2.5·10⁻⁶ and 6 at 1.25·10⁻⁶ — and since each declared region *is* 10⁻⁵ wide on a domain of 4, which
  is exactly 2.5·10⁻⁶ of it, those rows are not marginal: 81 of them certify **the whole of the region
  the entry exists to describe** as trustworthy, and the other 6 certify exactly half. Traced to the
  cell, the full instrument's single failing row (`edge/overflow_tail`, seed 4, budget 1280) is a
  depth-7 leaf spanning x ∈ [3.96875, 4] that holds 4 samples, a peak risk of 0.000 and two channels
  measured: the policy's `min_samples` is 4, so the leaf is trusted — while across all 1280 evaluations
  of that sweep **no point was ever placed inside the region at all** (the largest sample drawn was
  x = 3.98925763, the region begins at 3.99999). The same entry, same arm, same budget at seed 1 has a
  3-sample leaf over the same span, which the policy refuses to trust, and the condition passes. One
  sample is the difference between pass and fail. `unplaced` is 0 in all 2475 rows of the run, so no
  measurement fell off the atlas and no non-finite reading reached a label through that route: the
  quantity computed exactly what the protocol defined, over a cell whose trusted status was earned by
  the points that missed the region. And the phenomenon is not the edge entries' alone: under −Physical,
  11 to 15 of the 15 rows on *every* geometry and discrete entry carry a non-zero `trusted_over_true`,
  reaching the entry's whole declared envelope share on several. The frozen condition named two entries;
  the labelling rule behaves this way wherever a region is thinner than the cell that contains it. The
  condition was frozen precisely so that this would be a finding
  rather than a wording choice, so it stays recorded as a failed condition, and the labelling rule is
  left for a new pre-registration (the trust-rule experiment) to change rather than being adjusted now.
- **Two pre-registrations have since tried to change what `TRUSTED` means, and neither produced a safer
  instrument.** The trust-rule experiment (protocol digest `ea5b9d7140131dc9`, eight arms) asked whether requiring more
  evidence before a leaf may be trusted reduces over-claim. On the full instrument the two-channel rule
  made it *larger* — 9 rows became 11 — the non-finite rule never had a reading to act on
  (`non_finite_readings` is 0 on all 1280 rows), and the only arm that reached zero over-claim reached it
  by certifying nothing at all, with mean UNKNOWN +0.5221 per row against a frozen 0.05 ceiling. The certification-scale experiment
  (digest `3eb45a9ca9005e2d`, four arms) asked the same question about *scale*: a 2⁻⁸ share-of-domain bar
  before certification, plus a fourth label for a leaf that is quiet but too coarse to certify. It removed
  coarse certification entirely (mean `coarse_certified_volume` 0.54031 → 0), lowered measured over-claim
  (0.000171 → 0.000054) and moved localisation nowhere (60 of 100 rows in every arm, including the
  reference) — but at +0.2888 absolute UNKNOWN against a +0.10 ceiling, so its own pre-registered
  hypothesis is recorded as falsified and no arm is reported as an improvement. The reading that carries
  the information is a ratio the ceiling cannot express: the leaves the bar refuses cover 91.1% of what the
  instrument certifies while holding 67.5% of the over-claim, so scale is where the *certification* is, not
  where the *error* is; the over-claim is diffuse, which makes the trust-rule experiment's account of it — a leaf trusted
  because the sampled points missed the region — the likelier mechanism. `TRUSTED` therefore still means
  *quiet under the channels this run was allowed to consult, at whatever scale its leaves happened to
  reach*; that has now been measured twice, from two directions, and tightened neither way. What remains
  unmeasured is recorded rather than papered over: the test that would separate the fourth label from
  UNKNOWN needs declared-region overlap per label, and no published column carries it
  (`benchmarks/analysis/e1-4-resolution-demand.json`, `recorded_defects`).
- **The atlas cannot enclose a region narrower than its leaf, and the arithmetic is now measured rather
  than asserted.** `Policy::default` caps refinement at depth 12, splitting the longest normalised axis
  each time. On the one-dimensional edge domains that puts the floor of a leaf at 4/2¹² ≈ 9.8·10⁻⁴ of
  the span — about a hundred times wider than either declared edge region, so no leaf can be half
  inside them and the 0.5 overlap bar that defines localisation is unreachable *by construction*. The
  two-dimensional diagonal strip is the same story with different numbers: at depth 12 the smallest
  leaf in `geometry/narrow_oblique` measured 0.03125 a side against a strip 0.00566 wide, and the best
  inside-fraction achieved by any of the 197 leaves in that traced atlas was 0.262 — where localisation
  needs 0.5. Three of
  the nine new region-bearing entries are localised by *no* arm at any budget: `geometry/narrow_oblique`
  (a band 0.008 wide crossing a diagonal) is detected on all five seeds by the full instrument, by
  Physical alone and by the instrument blind to Physical, and never enclosed; `edge/pole_at_edge` is
  detected by every arm that keeps Physical and by none of the single non-Physical channels;
  `edge/overflow_tail` is detected by nobody. This is a limitation of partitioning axes, not of the
  evidence model — which is also why the geometry experiment cannot say whether fusion would have
  helped there: on parts of the corpus the instrument cannot reach, every arm is equally wrong.

## Engineering status

Working and measured end to end: the language, A-IR, both interpreters, the five channels, calibration
and fusion, the adaptive atlas, minimisation with verified claims, replayable archives, the benchmark
corpus and the strategy comparison, `run`/`replay`/`report`/`compare`/`bench`/`version`.

Working, tested, **not measured as a research result**: the external-program boundary. It is a real
child process over pipes, its failure modes are exercised by spawning it rather than simulating them,
and it has been demonstrated in two languages — but no ladder run has ever used it, so there is no
number for how adaptive search behaves on a foreign computation at scale. That is a measurement nobody
has taken.

Not done, and not faked:

- Hand-written x86-64 kernels: admissible only with a measured advantage over compiler output. That was
  measured (`software/microbenchmarks/asm-kernel`, [performance.md](performance.md)): a hand-written AVX2
  routine for the evaluator's inner step is 0.78× to 1.02× of the compiler's own output, so none is
  admitted and none is written.
- A CUDA backend: the machine this was built on has no NVIDIA device, so it can be neither compiled nor
  measured here. Deferred with its trigger recorded.
- Julia reference implementations: same status.
- A literature pass: done on 2026-10-06, and published as
  [`prior-work.md`](prior-work.md). It removed four claims this repository had been making about
  itself and replaced the research question with two narrower ones. What it did *not* do is produce a
  comparison against any named tool: no experiment against an adaptive-learning baseline has been run,
  and the pass is a positioning of the question, not an answer to it.
- CI covers builds and tests, not measurements. `.github/workflows/ci.yml` runs the developer guide's gates
  on Linux, macOS and Windows and the 1.88 compile check, and no ladder; see
  [portability.md](portability.md#what-ci-does-not-do). The HTTPS provider's contract tests run on all three,
  against a local TLS server with a test-only certificate. (This page used to
  say no workflow existed; the first runs found a lint-set difference and unused dependencies on current clippy, a replay
  failure on Arm and Windows environment-name case, none of which a run on the author's machine could show.)

Known defects still open, each recorded with how it was found:

1. One silent default is kept on purpose. A numerical disagreement between precisions belongs to an
   output as a whole, so its subject carries `param = u16::MAX` (now the named constant
   `aporia_evidence::ALL_PARAMS`), which reads `p65535` in a report key. It is harmless to calibration,
   which cannot collide with 65,535 parameters, and unreadable to a human, but the key is stored in
   every archive that holds such a finding, so changing the text would change those archives.
2. `bench verify` still disagrees with two committed entries on grids other than the documented ones.
   The gate passes at the grids the guides name (33, 40, 41, 64 are tested) and at every size from 5
   to 120 except these: `granular/semantic_step` declares its failing box as `duty` in [0.58, 1] with
   the rule `response >= 0.71`, so at exactly 0.58 the rule holds and the closed edge is wrong (grids
   51 and 101), and `ode/euler_decay_2d`'s boxes are an inner approximation of a curved region that
   points just outside them still violate (on some grids of 79 points per axis and up). Changing either entry changes a
   corpus identity that published results cite, so they are left as measured and not edited to quiet
   the check.

Closed since, each with its own commit and its own test: the batch evaluator (`run_batch`), which had no caller, zero-seeded the nodes it never computed and padded lanes with a literal NaN, is deleted (#88); a `truth.json` without `method` is refused instead of being read as `"analytic"`, and a manifest calibration scale that is not a number is refused by channel name instead of reading as `0.0` (#88); the minimiser now asks the execution path that
produced the finding rather than the interpreter, and a program's finding is verified by that program
end to end; a risk scorer inherits the channels its path can measure and *refuses* rather than answers
less when it cannot; the observation header is parsed once and checked against the records it
summarises; a finding block missing an identity field is refused by name; the public functions nothing
in production called have been removed; and the reference evaluator's `budget_exceeded` / `non_finite`
flags are now read by the channel that consumes its answer — an unfinished reference is reported as
*not compared* rather than as agreement, and a reference that leaves the real numbers where the runtime
does not is named as a divergence instead of being skipped.

## The agent workflow (first slice)

`aporia investigate` is the product's first workflow, not its finished form. These are its limits, in the
same spirit as the rest of this page. The iterative workbench (`aporia agent`) superseded several of
them; its own limits are in the next section, and the first slice keeps working unchanged.

- **The workspace copy is not isolation; the execution view is.** The copy is path
  containment for the host's own tools. What confines an approved program is the view the launcher builds
  (a private root, the workspace writable, system and toolchain directories read-only, a private home and
  `/tmp`, no network, no capabilities, its own PID namespace), which `aporia investigate` and `aporia agent`
  now share and which is measured and reported on every command, protection by protection as
  `enforced`, `unsupported`, `degraded` or `refused`; see "The sandbox, honestly" in
  [`agent-workbench.md`](agent-workbench.md). Where the view cannot be built (a Windows toolchain that does not run in the container, a Linux kernel
  that refuses unprivileged user namespaces, a macOS whose Seatbelt profile does not apply) the program is **not run** unless the person started with
  `--allow-degraded-sandbox`, and then every result says `DEGRADED`. On top of the view, and alone where
  it is degraded, are the kernel resource limits (CPU time, memory, tasks, one file's size), applied by the
  launcher and recorded per command. What the view does **not** do is listed in the workbench section
  below: a seccomp denylist by default and an allowlist on request, and a Landlock ruleset, not a virtual machine (the kernel is shared); per-tree memory and task limits only where a cgroup v2 is delegated to the user; no
  protection from a toolchain directory that holds a secret; and a granted network is the host's.

- **What else a change alters is tried for Python functions only**, with arguments that can be written as literals, and when the
  model asks for it. Methods of an object, functions that take files, arrays or objects, and other languages are not
  covered. It is tested on Linux and macOS, and not on Windows. And 15 of 59 defects
  of the [trial](../software/research/change-sweep/README.md#the-driver-that-was-built) stay hidden.
- **A secret in an ordinary file is not noticed.** Files that hold credentials are told by their name, and a few ambiguous
  ones (`.pem`, `.key`, `.json`, `.npmrc`) by a mark inside ([which](agent-workbench.md#files-that-hold-credentials)). A
  password in `config.py`, in a notebook's output or in test data is copied, the model can read it, and it is in the
  record. With a model server on your own machine it stays there; with a hosted model it does not. A file that was put
  in with `--include-file` is shown by no tool, but a program that prints it shows it to the model. What a package
  under `node_modules` holds is not looked at. A project can name such files itself in
  [`.aporiaignore`](agent-workbench.md#what-a-project-keeps-to-itself).

- **On macOS or Unix degraded, a timeout or cancellation ends the process group, not every descendant.**
  (Under an enforced Linux view the kernel ends the whole PID namespace with it, and on Windows a job
  object ends the whole tree, so nothing outlives the command.) On Unix the child leads a
  process group of its own and the whole group is killed when the command times out, is cancelled, or
  exits (so a background worker it left behind does not keep writing into the workspace). A process that
  starts a new session or group (`setsid`, a daemonising server) is outside the group and survives. On
  Windows the command is started suspended, placed in a job object and then resumed, and the timeout
  terminates the job (tested natively on the Windows runner). Because the child is
  in its own group, a Ctrl-C at the terminal reaches `aporia` but not the command; the command ends at its
  own timeout. Draining still stops after a two-second grace and the outcome records whether both
  streams reached EOF.
- **The environment scrub is a name policy.** Names that contain the words KEY, TOKEN, SECRET, PASSWORD,
  CREDENTIAL or DSN (read as words, so `MONKEY_PATCH` is kept and `APIKEY` is not), well-known credential
  carriers (`DATABASE_URL`, `KUBECONFIG`, `PGPASSFILE`, `SSH_AUTH_SOCK`, ...), the `GIT_CONFIG_*` family and
  vendor prefixes are not inherited, and commands the agent starts receive only a short allowlist
  (`PATH`, `HOME`, `LANG`, ...). A secret under another name is inherited if the name is on the list, and
  `HOME` is, so an approved interpreter run *without* the view can read the user's home directory. Under
  an enforced view `HOME` is a private directory, and `aporia agent --private-home` gives degraded-mode
  programs an empty `HOME` instead (opt-in; `investigate` has no such option).
- **The copy says what it does not have.** A link inside the project is a link in the copy. A link out of it, a
  file over 64 MiB, a socket or a pipe is left out and named to the person, the model and the report. More than
  20,000 files or 512 MiB in total stops the copy. Caches, build output, virtual environments and version control
  are omitted. On Windows a link needs a privilege; without it the link is one of the things left out.
  The source itself is never written.
- **The inspection is bounded.** Five thousand entries, four levels, and 4 KiB per manifest or model and
  2 KiB per README. The summary says when it truncated; facts are not a claim that an absent thing is
  missing.
- **Approval is one-shot.** The model cannot add or change a task afterwards. A follow-up it suggests is
  recorded and reported, not executed. `aporia investigate` cannot resume an interrupted investigation
  (`aporia agent resume` can).
- **Live language models have been tried on local servers only**, in forty runs: twenty-seven on the demonstration
  projects and thirteen on published packages. Of the six cases of the
  [field trial](field-trial.md), four were fixed and two were broken while the model reported a success
  ([live-model.md](live-model.md)). The automated tests use a mock server and human-authored scripted
  transcripts, and a record labels a scripted provider as one. No claim is made about how often a model succeeds.
- **A finding's number can be the number of something else.** The check asks whether a quantity occurs in the evidence
  the finding cites, not whether it is said of the right thing. In a [published measurement](related-research.md) a check
  that a value occurs anywhere let 87 to 95% of misattributed numbers through; ours looks in the cited evidence only,
  and how much that helps has not been measured ([#174](https://github.com/bhogesararam23/aporia-engine/issues/174)).
- **The report does not say what was read.** It has what ran and what changed. Which files the model opened, and how
  much of them, is in the journal only ([#172](https://github.com/bhogesararam23/aporia-engine/issues/172)).
- **There is no success rate, and no result on a public benchmark.** Forty runs on cases chosen here are observations
  ([#175](https://github.com/bhogesararam23/aporia-engine/issues/175)).
- **The documentation quoted for a change is found by name.** `aporia agent` looks for the names in the changed lines in
  the project's documentation files. A rule stated without the name, one that only a docstring or a website has, and
  a name that is an ordinary word are missed, and a passage can be beside the point. It is quoted, not enforced, and a model
  can disagree with it: the one that this was written for did (run 39). Whether the change agrees is the reader's to judge.
- **`aporia investigate` and `aporia agent` share one provider, and there is no vendor adapter.** `--provider`,
  `--model`, `--api-key-env` and `--ca-file` are parsed, checked and opened by one `ProviderSpec`, so the two
  commands cannot disagree about them: plain HTTP to a local endpoint, or HTTPS with a bearer key read from a
  named environment variable, through an HTTP `CONNECT` proxy when `https_proxy` is set (see the workbench section below). Only HTTP proxies are supported (no `https://` or SOCKS proxy URLs), and only `Basic` proxy authentication. Content-part responses are refused rather
  than guessed, and nothing is specific to a vendor's API.
- **`aporia investigate` has no patch-and-verify stage.** Its tasks are observations: the instrument run
  and `exec`. It does not edit the project, compare a modified version, or run regression tests for a
  change. `aporia agent` does edit the workspace copy, compare results and export a patch (see the
  workbench section below); the charter's stage 7 is future work for `investigate`.
- **Follow-ups are a list, not a ranked backlog.** `suggest_experiment` records a question, rationale,
  method and cost; the report prints the list. It is not ranked against the remaining gaps, and the
  agent cannot start one without a new investigation.
- **The instrument is demonstrated; `exec` is exercised only with a fixture.** The committed corpus run
  is a real instrument run with a real archive. `exec` is implemented and tested; no project build is part of
  *that* demonstration. The agent workbench demonstrates real project commands (Python, Node.js and `cargo`;
  see the end of the workbench section below).
- **The journal is tamper-evident, not tamper-proof.** Editing a line breaks the next line's `prev`;
  editing the last line breaks the manifest's head. Anyone who rewrites the whole chain and the manifest
  can produce a record that verifies. Others sign the head or leave it with a witness ([the field](landscape.md)), and
  APORIA does not ([#173](https://github.com/bhogesararam23/aporia-engine/issues/173)). The claim is "these are the bytes that were written", not
  authorship. `report.md` and `investigation.json` are derived from the journal; the manifest of a
  workbench record carries their digests and `agent report` checks `report.md` against it (a mismatch is
  an integrity failure, exit 5), and says so on a line of its own. A record written before the manifest
  carried them is printed with `NOT verified: report.md`. The workspace is only cross-checked against the
  journal: `agent report` compares each path an edit tool changed with the last digest the journal
  recorded for it and prints how many match, naming any that do not. It cannot make that a verification
  (only the edit tools record digests, so a command the investigation ran may legitimately change a file
  afterwards, and a file no edit tool touched is not covered), so a difference is printed, not failed.
- **Evidence existence is not truth.** The host checks that a finding's evidence ids were recorded, and
  records the finding's kind (`observation`, `interpretation`, `hypothesis`), severity and stated
  uncertainty. It cannot check that the interpretation is right. A finding's severity is the model's
  assessment; exit status `1` means "completed with a critical/high finding", not "the finding is
  correct".
- **The terminal is the workbench.** There is no GUI, no live tool-activity surface beyond the console
  lines, and no experiment backlog UI. The record is the persistent surface.
- **No command replay.** The instrument's archive remains replayable with `aporia replay`; the journal
  can be re-read and verified. Arbitrary `exec` commands are not re-executed from the record.

## The iterative workbench (`aporia agent`)

What the workbench does not claim, in the same spirit. Its contract is
[`agent-workbench.md`](agent-workbench.md).

- **The sandbox is a Linux user-namespace view, a macOS Seatbelt profile or a Windows AppContainer, not a virtual
  machine, and on Windows the usual toolchains do not run in it.** On Linux the program runs as the user's own uid inside user, mount, PID, IPC, UTS and network namespaces with every
  capability dropped. The kernel is shared: a seccomp filter and a Landlock ruleset narrow what it
  will do for the program, but under the default **denylist** every system call it does not name
  (`ptrace` and the socket interface among them) still reaches the kernel, so a kernel bug there is an
  escape; `--seccomp-profile allowlist` narrows that to the 215 calls (251 on x86-64) that `cargo`, `node`,
  `python` and `git` were measured to need, and is still the same kernel; where the kernel lacks
  Landlock or the filter, the report says so and the command runs without it unless the caller required it.
  A host that disables unprivileged user
  namespaces gets no view at all (the command is then refused, never run unisolated, unless
  `--allow-degraded-sandbox`). The paths exposed read-only are readable, and anything the program writes to
  the workspace or the private home persists for the next command. `--allow-network` is all or nothing for
  the session and hands the program the host's network, including loopback services (and abstract Unix
  sockets, on a kernel whose Landlock is older than ABI 6). `--allow-host` narrows the grant to named hosts on Linux and macOS, through a proxy that judges the name in a `CONNECT` request and does not inspect the tunnel; there is none on Windows, where the choices are no network or the whole of it. The environment is still a name policy plus a short allowlist
  (`PATH`, `HOME`, `LANG`, `LC_ALL`, `TMPDIR`, `TEMP`, `TMP`, `SYSTEMROOT`, `COMSPEC`, and on Windows
  `ProgramData`), and credential-shaped names are refused even when the model asks for them; a secret under
  an unrecognised name in the parent environment is a name-policy question, not a boundary.
  macOS has a Seatbelt view that is probed before each command, shares the host's PID space and has no
  private `/tmp`; Windows has an AppContainer (access granted per path to the container's package SID, no
  network capability, probed from inside before each command) inside a job object (tree teardown and
  tree-wide memory and process limits). The container is a boundary over ordinary access lists on a shared
  kernel: names and attributes of files outside the view may still be visible, access is granted by editing
  the host's DACLs temporarily (a host killed mid-command leaves access entries for a profile that is
  gone; the next command by the same user revokes them from a journal in that user's temporary directory,
  so until one runs they remain), and a program that opens the NUL device for a child's input (cargo starting rustc) is refused inside
  it (measured), so the container is built only in the strict mode: `--allow-degraded-sandbox` on Windows
  runs the command unboxed and the record says why. Every Landlock ABI from 1 to 7 is tested by capping the ruleset
  (`landlock_abi_cap`) on the one kernel the test runs on; that is the same code with a lowered ceiling,
  not an older kernel, and a kernel older than 5.13 has not been run at all.
- **Dependencies have to be installed already.** The host gives programs what it finds: a Python environment,
  `node_modules`, downloaded crates and Go modules ([how](agent-workbench.md#what-is-installed-for-the-project)).
  It installs nothing. Crates that come from a git repository, Ruby gems, Maven and Gradle caches and conda
  environments that are not activated are not looked for. A Python environment is read-only, so a program that
  installs into it fails. An editable install whose build moves files about, or that has compiled parts, runs the
  parts that were built before. To download inside a session, grant the network: `--allow-network`, `--ask-network`
  (the plan asks and you approve), or, on Linux and macOS, `--allow-host crates.io`.
- **Resume is journal replay, not process resurrection.** A call that started but never completed is
  reported as interrupted and never re-run; the side effects it may have had before the crash are not
  undone. A resume continues the conversation and the budgets, not the exact process state. The
  wall-clock budget restarts for the continuation; turn and call budgets count the whole investigation.
- **The export is a text patch.** Binary changes are named as not representable and are not in the
  patch. The export covers the net effect of the recorded edits; files a program wrote inside the
  workspace are artefacts, not part of the changeset. A patch that conflicts with a moved-on target is
  refused by `git apply`, not merged.
- **HTTPS is tested against a local TLS endpoint, not a live vendor.** The provider uses the platform
  trust store (`native-tls`), retries only connection failures, timeouts and 429/5xx statuses (three
  attempts), and redacts the bearer key from echoed error bodies. One request has one deadline,
  `--provider-timeout MS` (default 120 000), covering name lookup, connection, TLS handshake, request,
  response and the retries together; a server that trickles bytes cannot extend it. A name lookup that
  blocks past the deadline is abandoned, not interrupted: its helper thread lives until the system
  resolver returns. Live models have been used only
  on local servers over plain HTTP (`live-model.md`): three blind runs each found and fixed one planted defect,
  and the field trial has more; each is an observation and not a claim about how often a model succeeds. The tests' demonstrations remain
  scripted transcripts.
- **The conversation is bounded, the record is not.** Past 256 KiB of tool output the oldest results
  are elided from the conversation with a notice; the model re-reads them with the tools if it needs
  them. An elided output is a summary of what was seen, not a claim that nothing else happened.
- **Grounding is existence, not truth.** A finished experiment must cite a recorded evidence id, and a
  finding must cite recorded ids — but the host cannot check that the interpretation is right. The
  repetition guard refuses a third identical failing call; it cannot recognise a *rephrased* repetition.
- **Three project types are demonstrated, not every language.** The Python numerical demo, the Node.js
  pipeline demo and the Rust crate demo (`cargo test` and `cargo run --example` inside the sandbox) run end
  to end; the Rust one through the real binary, under the sandbox's default resource limits. They are small
  and dependency-free on purpose.
  Where `cargo` is not on the machine the Rust test skips itself and says so. On Windows the build used
  not to link inside the sandbox (#118); the cause was measured on a runner (`rustc` finds `link.exe`
  through `%ProgramData%`, which the allowlist did not pass, so Git's `link` ran instead) and
  `ProgramData` alone is now on the Windows allowlist. Windows runs the demonstrations degraded, with
  `--allow-degraded-sandbox`, because toolchains do not run inside its container yet.

## Questions that come up

**Why not just fuzz it?** Random search is in the comparison as a baseline (the Random family), and the
measured result is that it is sometimes better. Fuzzing asks "does it break anywhere"; APORIA's output is
a map with a sharpness and a coverage statement, so the budget is spent on boundaries, and the
difference between "we found one bad point" and "trust ends here" is the whole instrument.

**Why five channels instead of one score?** Because one score cannot say what kind of wrong it is. A
NaN, a violated `require`, a precision-dependent answer, a disagreement between two implementations and
an implausible slope are different facts, and fusing them without measuring their correlation
double-counts one measurement as several findings.

**Why does an archive distinguish integrity from reproduction?** They are different conclusions with
different remedies: a digest mismatch means these bytes are not the ones that were written; a
reproduction failure with every digest matching means the arithmetic moved. Collapsing them turns a
build regression into a file-corruption story.

**Why is `wall_ms` in the results at all, if it is not comparable?** Because it is what happened, and
omitting a measured field while keeping a table of timings would be a cleaner-looking document with the
same content. It is labelled non-comparable in the results README, and 627 of 945 rows moved in a run
that changed no measurement.

**Why does the instrument have no LLM, no cloud and no API in its reasoning loop?** Not ideology: a
component whose behaviour is not specified cannot be replayed bit-for-bit, and the instrument's whole
claim is that a trust map can be re-executed and checked. Everything that reasons inside it — language,
IR, interpreters, evidence model, search, minimiser, archive, replay — is in this repository. The agent
layer is separate: it is model-backed behind a provider boundary, it names the provider in its record,
and it calls the instrument as a deterministic tool.

**Does APORIA use a language model?** The agent layer does. The instrument does not. In this slice the
model proposes a plan and interprets recorded results; the host executes only what a person approved and
checks every evidence id. The committed demonstration uses a scripted transcript, not a model.

**Can I trust a number in this repository?** Every number in `software/benchmarks/results/README.md` is
derived from a committed JSON file in the same directory, and the file that produced it is named in the
text. That README opens by saying it records the places where an earlier version of itself said something
the data does not support. Where a number cannot be derived, it does not appear.
