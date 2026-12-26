# The frontier: on paper, and hardly anywhere else

Things that would make an answer worth more than it is today, and that we found in no product as they are described
here: [new ideas](#the-ideas), and [old results that hardly anybody uses](#proven-and-hardly-used). What the tools *do*
have is in [the field](landscape.md); the papers are in [related research](related-research.md#papers).

**How to read "not found".** It means: not found by the searches at the end of this page, made on 26 December 2026. It does
not mean that nobody has it. Products change weekly, we did not install them, and an idea can have a name we did not search
for. The table names the nearest thing we did find. If you know a nearer one, an issue is welcome and the page will be
corrected.

## In short

1. **Say where, and not only that.** Reviewers get a list of differences today, or a verdict. What helps is a sentence
   ("every list with a repeated value") or, for numbers, a map.
2. **Let the host hold what a model can bend.** The expected result before the experiment, the problem that was seen before
   the repair, the planted mistakes a second reader should find. As instructions to a model, the first changed no
   result in the studies we read, and the second helped in part.
3. **Ask people things they can answer.** One input and what the change does with it, and not "is this right?".
4. **Keep what was learned.** A valid range beside the code, an answer that has become a test, a report that its reader can
   run again.
5. **Use what was proved.** An agent looks at noisy numbers again and again, asks the same test data hundreds of times and
   says "it converges". For each of these somebody showed long ago how one is fooled, and how not.

The combination of an agent with a comparison of two versions *and* an instrument for boundaries is what makes the first
and the last of these natural here.

## The ideas

<!-- table: ideas: new -->

| idea | on paper | nearest that exists | measured here | next |
|---|---|---|---|---|
| Say in words where a change alters the result | regions of input for two versions of a program (2013); what stays true before and after a change (2025) ([1](https://mboehme.github.io/paper/ICSE13.pdf), [2](https://arxiv.org/abs/2510.15512)) | none found in a product; research prototypes list the differing tests | for about half of the changes that alter only some results, a rule of two conditions is at least 90% right and finds at least 90% | 1: [#200](https://github.com/bhogesararam23/aporia-engine/issues/200) |
| No repair without a problem that was seen | agents change code that needs no change, and being told to reproduce first helps in part (2026) ([1](https://arxiv.org/abs/2605.07769), [2](https://dev.to/yureki_lab/how-i-taught-my-ai-coding-agent-to-reproduce-bugs-before-fixing-them-594g), [3](https://dev.to/diegoprieri/nothing-gets-committed-on-the-agents-word-re-running-typecheck-and-tests-as-a-gate-2oaj)) | rules people add to an agent themselves, by a hook that refuses edits before a failing reproduction (2026) | no | 1: [#202](https://github.com/bhogesararam23/aporia-engine/issues/202) |
| One question with a concrete input, and the answer kept as a test | a question when candidates disagree (2023); choices kept as records that run (2026) ([1](https://arxiv.org/abs/2610.03237), [2](https://arxiv.org/abs/2310.10996), [3](https://arxiv.org/abs/2612.17115)) | none found | no | 3: [#203](https://github.com/bhogesararam23/aporia-engine/issues/203) |
| What the model had read when it asks for more | labels that follow data through an agent (2025) ([1](https://arxiv.org/abs/2505.23643), [2](https://arxiv.org/abs/2606.02668)) | none found | no | 3: [#204](https://github.com/bhogesararam23/aporia-engine/issues/204) |
| One question to a stronger model, and the text that leaves is shown | models that cut a request down to what is needed (2026) ([1](https://arxiv.org/abs/2605.16630), [2](https://arxiv.org/abs/2606.04067)) | none found that shows the text | no; to be measured before it is built | 3: [#205](https://github.com/bhogesararam23/aporia-engine/issues/205) |
| The expected result is written down before the experiment, and the host keeps it | falsification with error control (2025); pre-registration as instructions for agents (2026), without a measured effect on wrong headlines ([1](https://arxiv.org/abs/2612.15554), [2](https://neurips.cc/virtual/2026/156477), [3](https://neurips.cc/virtual/2026/156509)) | a plugin for Claude Code that freezes a plan before the run (2026) | no | 4: [#206](https://github.com/bhogesararam23/aporia-engine/issues/206) |
| A second reader whose hit rate is known | advice to test a reviewer on planted defects (2026) ([1](https://www.infoworld.com/article/4255140/plant-a-bug-before-you-trust-an-ai-code-reviewer.html)) | done by hand: a set of planted defects, scored once | no; to be measured before it is built | 4: [#207](https://github.com/bhogesararam23/aporia-engine/issues/207) |
| A map of where a change alters a numerical result | the region around a failing input (2020), not for a change ([1](https://arxiv.org/abs/2007.15231)) | none found | it can be drawn; random points and the nearest one are right on 94 to 99% of the area, and today's instrument leaves more than a quarter of it undecided in most runs | 5: [#201](https://github.com/bhogesararam23/aporia-engine/issues/201) |
| A valid range that is kept with the code and checked when it changes | contracts that state where a simulation model is valid (2024) ([1](https://arxiv.org/abs/2404.19356), [2](https://pypi.org/project/phaseprobe/)) | PhaseProbe: finds a boundary along one parameter and keeps it as a test; it passes or fails, and does not say that a range has shrunk | no | 5: [#209](https://github.com/bhogesararam23/aporia-engine/issues/209) |
| A report that its reader can run again | numbers of a manuscript bound to their runs (2026, a plugin for one agent); agents that repeat papers (2026) ([1](https://neurips.cc/virtual/2026/156509), [2](https://neurips.cc/virtual/2026/156477), [3](https://neurips.cc/virtual/2026/171439), [4](https://arxiv.org/abs/2607.02134)) | the same plugin, for manuscripts; PhaseProbe replays its own findings | no | 5: [#208](https://github.com/bhogesararam23/aporia-engine/issues/208) |
| A probability that was counted | rules for not answering, with a guarantee (2026); filters for hopeless patches (2025) ([1](https://arxiv.org/abs/2602.06948), [2](https://arxiv.org/abs/2605.17029), [3](https://arxiv.org/abs/2510.03217)) | none found | one candidate signal was tried and is weak, see below | 5: [#210](https://github.com/bhogesararam23/aporia-engine/issues/210) |
| How many small mistakes would this check have noticed? | planted faults to find weak tests (2025), and to reject wrong patches of a benchmark (2026) ([1](https://arxiv.org/abs/2501.12862), [2](https://arxiv.org/abs/2603.00520)) | tools for mutation testing grade the tests of a project | hardly better than counting the lines that ran | left out: the number does not say enough |
| Which step of the session went wrong? | repeat a run with one step changed (2026, open source) ([1](https://arxiv.org/abs/2606.08275)) | an open-source research tool | no | left out: needs many runs of a session, and one takes minutes to hours with a local model; going back a step (#185) helps sooner |

<!-- end of table -->

*Next* is the milestone of the [roadmap](roadmap.md) and the issue with the design. The table is made from
[`data/ideas.json`](data/ideas.json), where each idea has its sources.

## Proven, and hardly used

These have a proof or decades of evidence behind them. What is new is only the place: a host that runs every command
itself can apply them each time, where a person would have to remember to. Eight were [tried
here](../software/research/proven/README.md) before anything was planned, and not all of them did well.

<!-- table: ideas: proven -->

| idea | on paper | nearest that exists | measured here | next |
|---|---|---|---|---|
| A solver looks for the input that differs, or says there is none | symbolic execution, 1970s; for two versions of a function, a free tool ([1](https://crosshair.readthedocs.io/en/latest/diff_behavior.html), [2](https://crosshair.readthedocs.io/en/latest/limitations.html), [3](https://arxiv.org/abs/2602.15761)) | CrossHair has the command for Python; no agent was found that runs it on its own change | finds 139 of 153 defects; with the sweep 53 or 54 of the 57 that one example does not show, where the sweep alone finds 43 or 44 | 1: [#218](https://github.com/bhogesararam23/aporia-engine/issues/218) |
| What "no difference in 1,000 inputs" is worth | the rule of three (1983); testing as discovery of species (2018) ([1](https://arxiv.org/abs/1803.02130), [2](https://conf.researchr.org/details/icse-2026/icse-2026-research-track/138/Dependency-aware-Residual-Risk-Analysis), [3](https://www.nist.gov/node/785616)) | research on fuzzers; none found in an agent | broken by 2 to 6 of about 860 changes, so it holds; it speaks of the inputs that were made and not of all, and 33 times a defect stayed silent to the end | 1: [#212](https://github.com/bhogesararam23/aporia-engine/issues/212) |
| Which edits does the change need, and which would no check miss? | delta debugging (1999); by whole attempts of a session (2026) ([1](https://arxiv.org/abs/2607.18161), [2](https://pypi.org/project/slopcut/)) | slopcut (MIT), a command for sessions of Claude Code and others | no; the tool reports its own measurements | 1: [#213](https://github.com/bhogesararam23/aporia-engine/issues/213) |
| Measure until it is clear, and be allowed to look | betting on the result (Ville 1939; e-values, 2019) ([1](https://arxiv.org/abs/1906.07801), [2](https://arxiv.org/abs/1810.08240)) | research on ranking language models; none found for timing programs or in an agent | looking after each of 100 pairs finds a difference that is not there in 24% of the sessions; with the bet in 3% | 4: [#214](https://github.com/bhogesararam23/aporia-engine/issues/214) |
| Test data the model cannot reach, opened once | data that are asked again and again lose their worth (2015); the best of many runs is partly luck (2026) ([1](https://arxiv.org/abs/1506.02629), [2](https://arxiv.org/abs/2604.20200), [3](https://neurips.cc/virtual/2026/157611), [4](https://neurips.cc/virtual/2026/164098)) | benchmarks do it, and people by hand; none found that an agent offers for the person's own data | when nothing can be found, 300 attempts reach 63% on the used data and 50% on sealed ones | 4: [#215](https://github.com/bhogesararam23/aporia-engine/issues/215) |
| Check a solver against a solution that was made up | the method of manufactured solutions (2000) ([1](https://www.osti.gov/biblio/759450), [2](https://arxiv.org/abs/1602.06747), [3](https://arxiv.org/abs/2608.03600)) | in the procedures of some simulation groups, and agents that write the test; none found where the host judges the result | of 12 planted mistakes the order finds 12, one ordinary grid 6, "it settles" 3 | 4: [#216](https://github.com/bhogesararam23/aporia-engine/issues/216) |
| A prediction with a date that nobody can move back | linking hashes so that a date can be checked (1991); signed time stamps (2001) ([1](https://pypi.org/project/opentimestamps-client/), [2](https://datatracker.ietf.org/doc/html/draft-fassbender-scitt-time-anchor-07)) | OpenTimestamps and time-stamping services, used by hand; none found in an agent | no | 5: [#217](https://github.com/bhogesararam23/aporia-engine/issues/217) |
| Properties that must stay true though results may change | metamorphic testing (1998) ([1](https://arxiv.org/abs/2612.00686)) | for scientific kernels, in a project of December 2026 | a fixed list of 21 properties: 15% of the defects break one | left out: a general list finds too little; relations for one field, written down in a procedure (#199), may do better |
| A score that only moves for a real step | the ladder, with proof (2015) ([1](https://arxiv.org/abs/1502.04585), [2](https://arxiv.org/abs/2606.11045)) | none found in an agent | protects, and stops real progress at 63% where the plain score gets to 76% | left out: sealed data give the honest number without that price |
| Old and new at the same time | duet benchmarking (2020) ([1](https://arxiv.org/abs/2001.05811), [2](https://arxiv.org/abs/2511.03533)) | none found in an agent | not confirmed on this machine: no better than taking turns, in three runs | left out: taking turns (#190) is simpler; to be tried again in a cloud, where the gains were found |
| Point the model at the lines that failing tests run | fault localization by coverage (2002 and later) ([1](https://arxiv.org/abs/2609.00854)) | research tools | no; there is a study with a placebo | left out: rewriting just those lines lost to a fresh attempt, 3 to 40, and few failures point anywhere; a hint alone was not studied |
| Know when to give up and start again | the best schedule of restarts (1993); for a list of tasks (2026) ([1](https://arxiv.org/abs/2608.03222), [2](https://arxiv.org/abs/2610.35971), [3](https://arxiv.org/abs/2601.21522)) | research prototypes | no | left out: the two newest studies measure differently and point in opposite directions |
| Check that metres are not added to seconds | units as types (1990s and later) ([1](https://arxiv.org/abs/2406.02174)) | CamFort for Fortran; our own models state their units | no | left out: for a program somebody has to write the units down first |

<!-- end of table -->

## What it would look like

These are sketches of a report. **None of this exists yet**, and the numbers in it are invented.

```text
What else did the change alter?
  310 of 1,000 inputs give another result: every list with a repeated value.
  (chosen on 500 inputs; on the other 500 right for 100%, finds 100%)
  for example  unique([5, 3, 5])   before [3, 5]   after [3, 5, 5]

  A solver looked too: unique([0, 0]) differs. It cannot say more about lists of whole numbers.

One question for you
  unique([5, 3, 5]) gives [3, 5, 5] after the change. Is that what you want?
  Your answer is kept as a test in tests/decisions, and later changes are held against it.
```

```text
Experiment 3 of 4   expected before it ran, and kept by the host
  "the step size causes the drift"     error falls by a factor of 3.5 to 4.5
  "the solver tolerance causes it"     error stays within 10%
  measured                             error falls by 4.02       the second is refuted
  control: a constant answer           reaches 0.91 of the score you want to improve. Is it the right score?

Old and new timed in turn            different, after 31 pairs; the new one is 3 to 7% faster
Score on the test data               0.84, asked 212 times
Score on the sealed data             0.79, opened once
Order of the solver                  1.02 where 2 was expected. The error does not fall as fast as it must.
```

```text
After a commit, in CI: the valid range of drag()
  valid before   Reynolds number below 1,000,000
  valid now      Reynolds number below 1,000        SHRUNK, first seen at v = 1.6, d = 0.0096
```

## What was tried already

Of the new ideas three could be tried without a model ([scripts and results](../software/research/frontier/README.md)):

- **A rule in words** exists for about half of the changes that alter only some results. For the others the report has to
  say that there is none.
- **A map** of a change can be drawn. But points at random with the answer of the nearest one are right on 94 to 99% of the
  area, and our own instrument leaves 17 to 49% of it undecided. It has to get better before it is used for this.
- **How strong a check is**, counted by planted mistakes, ranks checks hardly better than the number of lines they run. It
  was planned as a line of the report and is left out.

Of the proven ones ([scripts and results](../software/research/proven/README.md)):

- **A solver beside the sweep** shows 53 or 54 of 57 defects that one example does not, where the sweep alone shows 43 or
  44. It said "the same" about a defect once, because it had been told the wrong type.
- **Stopping when it looks good** finds a difference between equal programs in 24% of the sessions, and in 3% with a rule
  that was made for looking.
- **Test data that are asked 300 times** say 63% where 50% is true. Sealed data say 50%.
- **A made-up solution** finds all of twelve planted mistakes in a solver; the two usual checks find six and three.
- **Three disappointed**: general properties of functions, a score that only moves for a real step, and running old and new at the
  same moment.

## What speaks against all this

- **A checkable report is not a right one.** A study of an agent with pre-registration found that 86% and more of its
  numbers could be traced, where it had been 22%, and no measurable change in wrong headlines
  ([source](https://arxiv.org/abs/2612.15554)). A wrong experiment can be repeated perfectly
  ([source](https://neurips.cc/virtual/2026/156477)).
- **Reading has a price.** Each line in the report takes attention from the others. A new one has to replace something or
  earn its place on the set of #175.
- **Most of it is unmeasured.** The column says so. An idea on this page is a reason to measure and not a promise.

## The searches

<!-- table: searches -->

| search | for |
|---|---|
| coding agent patch shows region of inputs where behavior changed, summarize behavioral difference as a condition on inputs, semantic differencing LLM 2026 | Say in words where a change alters the result |
| differential testing partition input space where two program versions differ decision tree rule explain "behavioral differences" learned predicate paper | Say in words where a change alters the result; A map of where a change alters a numerical result |
| likely invariants old function satisfied broken by patch Daikon invariants LLM patch review explain behavior change "invariant" regression 2025 2026 arXiv | Say in words where a change alters the result |
| product pull request behavioral diff runs old and new version of code on generated inputs shows changed outputs AI code review tool | Say in words where a change alters the result |
| calibrated success prediction coding agent local model learns from user's accept reject history "abstain" product shows probability patch is correct reliability diagram 2026 | No repair without a problem that was seen; A probability that was counted |
| coding agent refuses to submit fix until bug reproduced fail-to-pass gate enforced by harness "reproduce first" test must fail before patch product agent hook 2026 | No repair without a problem that was seen |
| distinguishing input clarification question user intent candidate programs disagree code generation interactive arXiv | One question with a concrete input, and the answer kept as a test |
| coding agent asks user to choose expected output for a concrete input where candidate implementations disagree product feature IDE 2026 | One question with a concrete input, and the answer kept as a test |
| information flow control taint tracking LLM agents prompt injection secure by design capabilities CaMeL FIDES coding agent 2026 | What the model had read when it asks for more |
| coding agent marks permission request with provenance "influenced by untrusted content" taint label shown to user approval prompt injection product 2026 | What the model had read when it asks for more |
| local small model agent asks stronger cloud model only minimal redacted question privacy delegation coding "minimal disclosure" 2026 | One question to a stronger model, and the text that leaves is shown |
| coding agent that runs locally and consults cloud model showing exactly what text leaves the machine approval hybrid local frontier "advisor" open source agent 2026 | One question to a stronger model, and the text that leaves is shown |
| pre-registration for AI agents hypothesis prediction before experiment falsification agent framework arXiv 2026 | The expected result is written down before the experiment, and the host keeps it |
| LLM agent expected information gain choose next experiment discriminate hypotheses debugging Bayesian experimental design arXiv 2026 | The expected result is written down before the experiment, and the host keeps it |
| agent harness enforces prediction before running experiment host records expected outcome then compares surprise score coding agent tool "expected outcome" | The expected result is written down before the experiment, and the host keeps it |
| inject known bugs to test AI code reviewer attention seeded defects canary measure reviewer reliability per session agent 2026 | A second reader whose hit rate is known |
| AI coding agents silently change numerical results scientific code floating point regression agent 2026 | A map of where a change alters a numerical result |
| domain of validity of scientific software automatically determined "validity region" simulation code certificate card trust region where results can be trusted tool | A valid range that is kept with the code and checked when it changes |
| continuous integration check that validity domain or failure region of a simulation shrank after code change regression of failure boundary numerical software | A valid range that is kept with the code and checked when it changes |
| performance or accuracy "operating envelope" OR "validity envelope" regression test numerical simulation CI tool tracks boundary shift between code versions | A valid range that is kept with the code and checked when it changes |
| report whose claims can be re-executed by the reader agent "claim" verification re-run evidence executable report AI scientist reproducibility 2026 arXiv | A report that its reader can run again |
| proof-carrying code changes AI agent patch comes with checkable certificate reviewer verifies cheaply 2026 arXiv | A report that its reader can run again |
| tool re-runs all measurements in a computational notebook or report and verifies each stated number "executable paper" continuous verification of claims open source Quarto ReproZip 2026 | A report that its reader can run again |
| conformal prediction abstention coding agent patch correctness guarantee risk control selective acceptance arXiv 2026 | A probability that was counted |
| mutation testing measures strength of evidence for an AI agent's patch verification mutate the fix arXiv 2026 | How many small mistakes would this check have noticed? |
| mutation testing product for AI generated code pull request "mutation score" of changed lines agent verifies tests would catch wrong fix tool 2026 | How many small mistakes would this check have noticed? |
| deterministic replay of LLM agent session counterfactual replay change one step what would have happened time-travel debugging agents 2026 | Which step of the session went wrong? |
| coding agent refactoring equivalence proof SMT symbolic execution proves old and new function equivalent product tool 2026 Python CrossHair diffbehavior agent | A solver looks for the input that differs, or says there is none |
| AI coding agent uses SMT solver or symbolic execution counterexample old vs new function behavior difference built in "CrossHair" agent skill MCP 2026 | A solver looks for the input that differs, or says there is none |
| residual risk fuzzing Good-Turing estimator STADS probability of discovering new behavior after campaign without bug applied to LLM generated code testing 2026 | What "no difference in 1,000 inputs" is worth |
| covering arrays combinatorial interaction testing options configuration scientific experiments agent pairwise most failures triggered by few parameters NIST 2026 LLM | What "no difference in 1,000 inputs" is worth |
| delta debugging minimize AI agent patch remove unnecessary edits keep tests passing minimal patch tool 2026 | Which edits does the change need, and which would no check miss? |
| anytime-valid inference e-values confidence sequences benchmarking tool software performance stop when significant coding agent LLM evaluation implementation 2026 | Measure until it is clear, and be allowed to look |
| benchmark tool command line A/B compare two binaries sequential test optional stopping valid confidence sequence hyperfine criterion tango paired interleaved noise | Measure until it is clear, and be allowed to look |
| AI agent autonomous experiments repeated peeking validation set overfitting adaptive data analysis reusable holdout Thresholdout agent implementation 2026 | Test data the model cannot reach, opened once; A score that only moves for a real step |
| autoresearch agent runs many experiments keeps best result winner's curse false improvements noise fresh seeds confirmation multiple comparisons tool 2026 | Test data the model cannot reach, opened once |
| coding agent "one-bit feedback" OR "holdout" hidden validation harness withholds score from agent prevents overfitting tool autoresearch 2026 | Test data the model cannot reach, opened once |
| coding agent hidden test set sealed evaluation file inaccessible to agent opened once at end product feature machine learning agent Kaggle-style holdout sandbox tool | Test data the model cannot reach, opened once |
| method of manufactured solutions observed order of accuracy automatically LLM agent verify PDE solver code verification rarely used in practice 2026 | Check a solver against a solution that was made up |
| trusted timestamp RFC 3161 OpenTimestamps preregistration AI agent experiment log anchored before run proof of time 2026 | A prediction with a date that nobody can move back |
| metamorphic testing scientific software LLM infers metamorphic relations agent coding assistant oracle problem 2026 tool | Properties that must stay true though results may change |
| duet benchmarking parallel execution cloud noise "Producing wrong data without doing anything obviously wrong" measurement bias environment size layout randomization arXiv performance regression | Old and new at the same time |
| spectrum-based fault localization Ochiai given to LLM coding agent small local model improves repair 2026 hints tool | Point the model at the lines that failing tests run |
| when to stop retrying LLM coding agent optimal stopping restart strategy Luby universal restarts heavy-tailed agent runs budget 2026 arXiv | Know when to give up and start again |
| units of measure inference scientific code CamFort dimensional analysis checker Python agent LLM detects unit mismatch bugs 2026 tool | Check that metres are not added to seconds |

<!-- end of table -->

The searches for the [comparison](landscape.md) were made on the same day.
