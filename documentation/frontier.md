# The frontier: on paper, and hardly anywhere else

Things that would make an answer worth more than it is today, and that we found in no product as they are described
here: [new ideas](#the-ideas), [old results that hardly anybody uses](#proven-and-hardly-used), and [two or three of them put
together](#put-together). What the tools *do*
have is in [the field](landscape.md); the papers are in [related research](related-research.md#papers).

**How to read "not found".** It means: not found by the searches at the end of this page, made on 26 and 27 December 2026. It does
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
6. **Borrow from people who were fooled before.** Forensic labs, airports, psychology and particle physics each have a
   procedure against fooling oneself. Put beside a program that compares two versions, several become a line in a report.

7. **Say where a statement stops being true.** That repairs a false one and tests a true one, in mathematics as well as in
   an engineer's formula. For Lean, it is a check of what Lean cannot check: whether the statement is the one that was meant.

The combination of an agent with a comparison of two versions *and* an instrument for boundaries is what makes the first
and the fourth of these natural here.

## The ideas

<!-- table: ideas: new -->

| idea | on paper | nearest that exists | measured here | next |
|---|---|---|---|---|
| Say in words where a change alters the result | regions of input for two versions of a program (2013); what stays true before and after a change (2025) ([1](https://mboehme.github.io/paper/ICSE13.pdf), [2](https://arxiv.org/abs/2510.15512)) | none found in a product; research prototypes list the differing tests | for about half of the changes that alter only some results, a rule of two conditions is at least 90% right and finds at least 90% | 9: [#200](https://github.com/bhogesararam23/aporia-engine/issues/200) |
| No repair without a problem that was seen | agents change code that needs no change, and being told to reproduce first helps in part (2026) ([1](https://arxiv.org/abs/2605.07769), [2](https://dev.to/yureki_lab/how-i-taught-my-ai-coding-agent-to-reproduce-bugs-before-fixing-them-594g), [3](https://dev.to/diegoprieri/nothing-gets-committed-on-the-agents-word-re-running-typecheck-and-tests-as-a-gate-2oaj)) | rules people add to an agent themselves, by a hook that refuses edits before a failing reproduction (2026) | no | 9: [#202](https://github.com/bhogesararam23/aporia-engine/issues/202) |
| One question with a concrete input, and the answer kept as a test | a question when candidates disagree (2023); choices kept as records that run (2026) ([1](https://arxiv.org/abs/2610.03237), [2](https://arxiv.org/abs/2310.10996), [3](https://arxiv.org/abs/2612.17115)) | none found | no | 10: [#203](https://github.com/bhogesararam23/aporia-engine/issues/203) |
| What the model had read when it asks for more | labels that follow data through an agent (2025) ([1](https://arxiv.org/abs/2505.23643), [2](https://arxiv.org/abs/2606.02668)) | none found | no | 10: [#204](https://github.com/bhogesararam23/aporia-engine/issues/204) |
| One question to a stronger model, and the text that leaves is shown | models that cut a request down to what is needed (2026) ([1](https://arxiv.org/abs/2605.16630), [2](https://arxiv.org/abs/2606.04067)) | none found that shows the text | no; to be measured before it is built | 10: [#205](https://github.com/bhogesararam23/aporia-engine/issues/205) |
| The expected result is written down before the experiment, and the host keeps it | falsification with error control (2025); pre-registration as instructions for agents (2026), without a measured effect on wrong headlines ([1](https://arxiv.org/abs/2612.15554), [2](https://neurips.cc/virtual/2026/156477), [3](https://neurips.cc/virtual/2026/156509)) | a plugin for Claude Code that freezes a plan before the run (2026) | no | 11: [#206](https://github.com/bhogesararam23/aporia-engine/issues/206) |
| A second reader whose hit rate is known | advice to test a reviewer on planted defects (2026) ([1](https://www.infoworld.com/article/4255140/plant-a-bug-before-you-trust-an-ai-code-reviewer.html)) | done by hand: a set of planted defects, scored once | no; to be measured before it is built | 11: [#193](https://github.com/bhogesararam23/aporia-engine/issues/193) |
| A map of where a change alters a numerical result | the region around a failing input (2020), not for a change ([1](https://arxiv.org/abs/2007.15231)) | none found | it can be drawn; random points and the nearest one are right on 94 to 99% of the area, and today's instrument leaves more than a quarter of it undecided in most runs | 12: [#201](https://github.com/bhogesararam23/aporia-engine/issues/201) |
| A valid range that is kept with the code and checked when it changes | contracts that state where a simulation model is valid (2024) ([1](https://arxiv.org/abs/2404.19356), [2](https://pypi.org/project/phaseprobe/)) | PhaseProbe: finds a boundary along one parameter and keeps it as a test; it passes or fails, and does not say that a range has shrunk | no | 12: [#209](https://github.com/bhogesararam23/aporia-engine/issues/209) |
| A report that its reader can run again | numbers of a manuscript bound to their runs (2026, a plugin for one agent); agents that repeat papers (2026) ([1](https://neurips.cc/virtual/2026/156509), [2](https://neurips.cc/virtual/2026/156477), [3](https://neurips.cc/virtual/2026/171439), [4](https://arxiv.org/abs/2607.02134)) | the same plugin, for manuscripts; PhaseProbe replays its own findings | no | 12: [#208](https://github.com/bhogesararam23/aporia-engine/issues/208) |
| A probability that was counted | rules for not answering, with a guarantee (2026); filters for hopeless patches (2025) ([1](https://arxiv.org/abs/2602.06948), [2](https://arxiv.org/abs/2605.17029), [3](https://arxiv.org/abs/2510.03217)) | none found | one candidate signal was tried and is weak, see below | 12: [#210](https://github.com/bhogesararam23/aporia-engine/issues/210) |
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
| A solver looks for the input that differs, or says there is none | symbolic execution, 1970s; for two versions of a function, a free tool ([1](https://crosshair.readthedocs.io/en/latest/diff_behavior.html), [2](https://crosshair.readthedocs.io/en/latest/limitations.html), [3](https://arxiv.org/abs/2602.15761)) | CrossHair has the command for Python; no agent was found that runs it on its own change | finds 139 of 153 defects; with the sweep 53 or 54 of the 57 that one example does not show, where the sweep alone finds 43 or 44 | 9: [#218](https://github.com/bhogesararam23/aporia-engine/issues/218) |
| What "no difference in 1,000 inputs" is worth | the rule of three (1983); testing as discovery of species (2018) ([1](https://arxiv.org/abs/1803.02130), [2](https://conf.researchr.org/details/icse-2026/icse-2026-research-track/138/Dependency-aware-Residual-Risk-Analysis), [3](https://www.nist.gov/node/785616)) | research on fuzzers; none found in an agent | broken by 2 to 6 of about 860 changes, so it holds; it speaks of the inputs that were made and not of all, and 33 times a defect stayed silent to the end | 9: [#212](https://github.com/bhogesararam23/aporia-engine/issues/212) |
| Which edits does the change need, and which would no check miss? | delta debugging (1999); by whole attempts of a session (2026) ([1](https://arxiv.org/abs/2607.18161), [2](https://pypi.org/project/slopcut/)) | slopcut (MIT), a command for sessions of Claude Code and others | no; the tool reports its own measurements | 9: [#213](https://github.com/bhogesararam23/aporia-engine/issues/213) |
| Measure until it is clear, and be allowed to look | betting on the result (Ville 1939; e-values, 2019) ([1](https://arxiv.org/abs/1906.07801), [2](https://arxiv.org/abs/1810.08240)) | research on ranking language models; none found for timing programs or in an agent | looking after each of 100 pairs finds a difference that is not there in 24% of the sessions; with the bet in 3% | 11: [#214](https://github.com/bhogesararam23/aporia-engine/issues/214) |
| Test data the model cannot reach, opened once | data that are asked again and again lose their worth (2015); the best of many runs is partly luck (2026) ([1](https://arxiv.org/abs/1506.02629), [2](https://arxiv.org/abs/2604.20200), [3](https://neurips.cc/virtual/2026/157611), [4](https://neurips.cc/virtual/2026/164098)) | benchmarks do it, and people by hand; none found that an agent offers for the person's own data | when nothing can be found, 300 attempts reach 63% on the used data and 50% on sealed ones | 11: [#215](https://github.com/bhogesararam23/aporia-engine/issues/215) |
| Check a solver against a solution that was made up | the method of manufactured solutions (2000) ([1](https://www.osti.gov/biblio/759450), [2](https://arxiv.org/abs/1602.06747), [3](https://arxiv.org/abs/2608.03600)) | in the procedures of some simulation groups, and agents that write the test; none found where the host judges the result | of 12 planted mistakes the order finds 12, one ordinary grid 6, "it settles" 3 | 11: [#216](https://github.com/bhogesararam23/aporia-engine/issues/216) |
| A prediction with a date that nobody can move back | linking hashes so that a date can be checked (1991); signed time stamps (2001) ([1](https://pypi.org/project/opentimestamps-client/), [2](https://datatracker.ietf.org/doc/html/draft-fassbender-scitt-time-anchor-07)) | OpenTimestamps and time-stamping services, used by hand; none found in an agent | no | 12: [#217](https://github.com/bhogesararam23/aporia-engine/issues/217) |
| Properties that must stay true though results may change | metamorphic testing (1998) ([1](https://arxiv.org/abs/2612.00686)) | for scientific kernels, in a project of December 2026 | a fixed list of 21 properties: 15% of the defects break one | left out: a general list finds too little; relations for one field, written down in a procedure (#199), may do better |
| A score that only moves for a real step | the ladder, with proof (2015) ([1](https://arxiv.org/abs/1502.04585), [2](https://arxiv.org/abs/2606.11045)) | none found in an agent | protects, and stops real progress at 63% where the plain score gets to 76% | left out: sealed data give the honest number without that price |
| Old and new at the same time | duet benchmarking (2020) ([1](https://arxiv.org/abs/2001.05811), [2](https://arxiv.org/abs/2511.03533)) | none found in an agent | not confirmed on this machine: no better than taking turns, in three runs | left out: taking turns (#190) is simpler; to be tried again in a cloud, where the gains were found |
| Point the model at the lines that failing tests run | fault localization by coverage (2002 and later) ([1](https://arxiv.org/abs/2609.00854)) | research tools | no; there is a study with a placebo | left out: rewriting just those lines lost to a fresh attempt, 3 to 40, and few failures point anywhere; a hint alone was not studied |
| Know when to give up and start again | the best schedule of restarts (1993); for a list of tasks (2026) ([1](https://arxiv.org/abs/2608.03222), [2](https://arxiv.org/abs/2610.35971), [3](https://arxiv.org/abs/2601.21522)) | research prototypes | no | left out: the two newest studies measure differently and point in opposite directions |
| Check that metres are not added to seconds | units as types (1990s and later) ([1](https://arxiv.org/abs/2406.02174)) | CamFort for Fortran; our own models state their units | no | left out: for a program somebody has to write the units down first |
| Certified reference values as a test of every program that calculates statistics | the Statistical Reference Datasets of NIST (1999) ([1](https://www.itl.nist.gov/div898/strd/)) | used by the authors of statistics packages; none found that tries them on code an agent wrote | no | 8: [#256](https://github.com/bhogesararam23/aporia-engine/issues/256) |

<!-- end of table -->

## Put together

Here the parts are known and the combination is what we did not find. The left column says what it is for, the second what
was put together. Six could be [tried here](../software/research/combined/README.md), one of them with two local models.

<!-- table: ideas: combined -->

| idea | on paper | nearest that exists | measured here | next |
|---|---|---|---|---|
| One example of each kind of difference | comparing two versions + grouping crashes by the path that led there ([1](https://arxiv.org/abs/2503.18597), [2](https://arxiv.org/abs/2306.06956)) | Testora asks a model which differences were meant | a person who looks at five examples sees a broken result in 77 to 80% of the hard cases, and in 12 to 30% with examples in any order | done: [#222](https://github.com/bhogesararam23/aporia-engine/issues/222) |
| The program's own rounding decides what counts as a difference | comparing two versions + rounding each operation a little differently (Parker 1997) ([1](https://arxiv.org/abs/1509.01347), [2](https://arxiv.org/abs/2112.11508)) | Verificarlo and PyTracer measure the rounding; none found that uses it to sort the differences a change made | without a tolerance to choose: all of 12 mistakes found, and 2 of 13 harmless rewrites called different; with 1e-9 it is 9 and 2 | 9: [#223](https://github.com/bhogesararam23/aporia-engine/issues/223) |
| A plan names what would sink it, and that is checked first | the premortem + asking for assumptions + cheapest experiment first ([1](https://arxiv.org/abs/2601.18033), [2](https://arxiv.org/abs/2407.13717), [3](https://arxiv.org/abs/2603.14225)) | plans that a person reads and approves | no; to be measured before it is built | 10: [#229](https://github.com/bhogesararam23/aporia-engine/issues/229) |
| A session cannot end quietly on a result that contradicts it | predictions kept by the host + a checklist whose items need an answer ([1](https://arxiv.org/abs/2604.18805), [2](https://arxiv.org/abs/2609.33446), [3](https://arxiv.org/abs/2612.15554)) | HESP, a controller for security alerts that accepts only verdicts backed by evidence | no | 11: [#227](https://github.com/bhogesararam23/aporia-engine/issues/227) |
| A conclusion, with the choices it depends on | multiverse analysis from psychology + a parameter sweep + a rule in words ([1](https://arxiv.org/abs/2607.01507), [2](https://arxiv.org/abs/2602.18710), [3](https://neurips.cc/virtual/2026/156553)) | Branchpoint forks a running analysis; a value for how unusual a path is (2026) | with nothing to find, the best of 24 ways to analyse finds something in 19% of the studies, one way in 5% | 11: [#225](https://github.com/bhogesararam23/aporia-engine/issues/225) |
| One question that decides between several attempts | several attempts + an input on which they differ + a question with a concrete input ([1](https://arxiv.org/abs/2208.05950), [2](https://arxiv.org/abs/2404.10100), [3](https://arxiv.org/abs/2606.20158)) | TiCoder, for writing new functions | one question is enough in 47 to 48% of the cases, and in 27 to 28% with any input that differs | 11: [#192](https://github.com/bhogesararam23/aporia-engine/issues/192) |
| Seeds that nobody chose | a challenge made from a hash of what was fixed (Fiat and Shamir 1986) + predictions kept by the host + sealed data ([1](https://arxiv.org/abs/2611.09889), [2](https://csrc.nist.gov/projects/interoperable-randomness-beacons)) | SciCheck chooses the parts to check after the commitment | no | 11: [#228](https://github.com/bhogesararam23/aporia-engine/issues/228) |
| A failed idea keeps its check, and gets a second chance | dead ends of a lab notebook + measurements that can be repeated + running what a change touches ([1](https://arxiv.org/abs/2606.12329), [2](https://github.blog/ai-and-ml/github-copilot/building-an-agentic-memory-system-for-github-copilot/), [3](https://arxiv.org/abs/2611.19359)) | projectmem warns before a file is edited; Copilot checks the lines a note cites | no | 12: [#226](https://github.com/bhogesararam23/aporia-engine/issues/226) |
| The one who judges is not told whose work it is | blind analysis in physics and medicine + unmasking in steps from forensics + a second reader ([1](https://nij.ojp.gov/library/publications/letter-editor-context-management-toolbox-linear-sequential-unmasking-lsu), [2](https://arxiv.org/abs/2601.14553), [3](https://arxiv.org/abs/2603.18740)) | none found in a coding agent | one small model called its own change better in 10 of 30 cases without a difference, and without the names in 1; but then it missed 21 of 30 real ones. A t-test missed 5 and was never wrong. An author's note about code made no difference | left out: the host works the comparison out (#190), and then nobody has to judge it. For the second reader (#193) it is worth trying again with a larger model |
| How many defects are still in there? | counting animals: caught, marked, caught again (capture and recapture) ([1](https://lup.lub.lu.se/search/publication/282e2518-f7d2-49e0-bd9c-49934bcf9849)) | used for software inspections since 1992 | for all 57 defects the estimate is 55.8, which is good; for ten of them it says too few are missing in 35% of the draws | left out: one change has too few defects to count; at most for the rate over many (#175) |
| Mark a finding as outdated when code it ran has changed | test selection by coverage + memory of an agent ([1](https://arxiv.org/abs/2609.25130)) | test runners do it for tests | no; a study found that 42% of such alarms are right | left out: running the check again (#208) is as cheap and always right |
| Now and then a planted dangerous request, to see whether the person still reads | planted threats in airport screening + approvals of an agent ([1](https://arxiv.org/abs/2603.14225)) | airports; for agents none found | no | left out: it deceives the person who has to trust this program. Fewer and better questions (#203, #229) are the honest way |
| A formal statement is checked by where it stops being true | defects put into a program show a weak specification (2025) + the border of a rule, proven ([1](https://arxiv.org/abs/2511.15403), [2](https://arxiv.org/abs/2611.01357), [3](https://arxiv.org/abs/2610.20573)) | ProofPatch asks Lean whether a hypothesis is needed or a counterexample exists; none found that widens the domain until the statement fails and compares that place with the source | built: `aporia examine`. Of 1317 slips of the pen in 104 laws 29% pass a proof where a law holds for every input, and 9% once its border and the nearest place are looked at | 2: [#245](https://github.com/bhogesararam23/aporia-engine/issues/245) |
| A false statement comes back with the region where it is true, as a hypothesis | lemma incorporation (Lakatos 1976) + interval proofs + units ([1](https://shemesh.larc.nasa.gov/fm/pvs/Bernstein/), [2](https://arxiv.org/abs/2610.33690)) | the Bernstein library for PVS approximates such regions for polynomials; PACE changes a conjecture by reasoning; none found that hands back the missing hypothesis, proven, for calculations with elementary functions and units | the region is there: 59 of the 104 laws have one, and it agrees with the textbook; the sentence is not | 7: [#247](https://github.com/bhogesararam23/aporia-engine/issues/247) |
| One statement, proven for the real numbers and for the machine, and where the two part | proofs over the real numbers + proofs of rounding errors ([1](https://arxiv.org/abs/2001.02981), [2](https://arxiv.org/abs/2609.19352)) | tools that make a program notice an unstable branch, and Lean libraries with both kinds of theorem; none found that shows both regions of one rule side by side | built: `aporia prove` gives both. For 4 of the 104 laws the machine's half leaves more than 5% undecided | 1: [#237](https://github.com/bhogesararam23/aporia-engine/issues/237) |
| The border of a model in its dimensionless groups, proven from the units | the Buckingham Pi theorem (1914) + the region where a rule holds ([1](https://pypi.org/project/pydasa/), [2](https://arxiv.org/abs/2202.04643), [3](https://arxiv.org/abs/2509.13142)) | packages that list the groups for declared units; methods that find them in data; none found that draws where a model fails in them | no | 8: [#254](https://github.com/bhogesararam23/aporia-engine/issues/254) |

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
1,000 inputs   700 as before, 300 differ, of 3 kinds
  212   one element more           unique([5, 3, 5])   [3, 5]  ->  [3, 5, 5]
   85   the same in another order  unique([2, 1])      [1, 2]  ->  [2, 1]
    3   raises an error            unique([])          []      ->  IndexError
  Differences below 3e-14 are this program's own rounding and are not listed.

Loose ends
  the memory grew in run 4, and nobody expected it      explained in words only: "caching"
  the check test_order failed once in 5 runs            not answered

The conclusion holds in 21 of 24 ways to analyse the data. Not when the first 100 samples are kept.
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

Of the combinations ([scripts and results](../software/research/combined/README.md)):

- **One example of each kind** beats the shortest examples from the third one on, and any order by far. A single example is
  better chosen as the shortest.
- **The program's own rounding as the tolerance** finds all of twelve mistakes and calls two of thirteen harmless rewrites
  different. Both are of a chaotic map. No fixed tolerance does as well.
- **The question that splits the attempts best** ends the matter at once in 47 to 48% of the cases, any question in 27 to 28%.
- **The best of 24 ways to analyse** finds something in 19% of the studies in which there is nothing.
- **Counting what is left** from two reviewers who overlap works for 57 defects and not for ten.
- **A judge who is not told whose work it is** claims less that is false, and less that is true. A t-test did better than the
  model with or without the names. So the host has to calculate, and nobody has to judge.

## What speaks against all this

- **Scaffolds may matter less than one hopes.** In 25,000 runs of AI scientists, the model accounted for 41.4% of the explained
  variance and what was built around it for 1.5%. The authors say that no scaffold repairs the reasoning
  ([source](https://arxiv.org/abs/2604.18805)). Another study took a small model from 0.125 to 1.000 with a controller around
  it, in a narrow field ([source](https://arxiv.org/abs/2609.33446)). So the aim here is not a cleverer model. It is a report
  in which a person can see what was passed over.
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
| invariant mining Daikon likely invariants difference between versions behavioral change report agent patch dynamic invariants LLM 2026 | One example of each kind of difference |
| information value of human attention which part of AI diff should reviewer look at first ordering review by risk evidence study order of files bugs missed 2026 | One example of each kind of difference |
| cluster behavioral differences between two program versions show reviewer one representative per kind of difference coverage signature differential testing regression summarization LLM code change 2026 | One example of each kind of difference |
| simplest surrogate baseline "null model" agent proposes complex fix symbolic regression distill program behaviour into simple formula explain change numerics 2026 | One example of each kind of difference |
| test diversity selection show user diverse examples of program behavior by execution path cluster differential testing "path" signature triage unwanted regressions reviewer first examples study | One example of each kind of difference |
| Monte Carlo arithmetic Verificarlo stochastic arithmetic numerical noise floor compare two versions of scientific code regression significant digits CI | The program's own rounding decides what counts as a difference |
| condition number error amplification perturb inputs measure sensitivity automatic Python function numerical stability test "structured perturbation" floating point differences refactoring tolerance choose automatically | The program's own rounding decides what counts as a difference |
| automatic tolerance for floating-point regression tests derived from ulp perturbation of inputs numerical differences after refactoring benign rounding vs bug tool scientific software 2025 2026 | The program's own rounding decides what counts as a difference |
| Python Monte Carlo arithmetic pure Python fuzzy numpy "fuzzy" Verificarlo numpy scipy numerical variability tool pip compare refactoring agent numerics | The program's own rounding decides what counts as a difference |
| cognitive forcing functions reduce overreliance on AI coding assistant approval fatigue experiment developers review agent 2026 | A plan names what would sink it, and that is checked first |
| premortem prospective hindsight improves identifying reasons for failure study LLM agent plan premortem | A plan names what would sink it, and that is checked first |
| optimal experimental design discriminating between hypotheses LLM agent debugging choose most informative experiment expected information gain 2026 arXiv | A session cannot end quietly on a result that contradicts it |
| assurance case safety case generated for AI agent code change claims arguments evidence defeaters automatically 2026 arXiv | A session cannot end quietly on a result that contradicts it |
| severe testing Mayo severity criterion evaluation machine learning claims LLM agent "severity" test would have failed if claim false 2026 | A session cannot end quietly on a result that contradicts it |
| proof-carrying code idea agents "proof-carrying" OR "evidence-carrying" pull request AI agent verifiable report claims machine-checkable 2026 | A session cannot end quietly on a result that contradicts it |
| minimum description length anomaly "surprise" agent notices unexpected result scientific discovery LLM ignore anomalies benchmark 2026 arXiv | A session cannot end quietly on a result that contradicts it |
| AI scientist agents ignore contradictory evidence 68 percent traces chemistry "ignored evidence" arXiv 2026 epistemic agents reasoning traces | A session cannot end quietly on a result that contradicts it |
| adversarial collaboration OR "devil's advocate" two agents agree in advance on experiment that would settle disagreement LLM "crucial experiment" 2026 arXiv | A session cannot end quietly on a result that contradicts it |
| controller outside the LLM keeps ledger of hypotheses selects experiments debugging agent small local models harness predictions journaled before observation 2026 arXiv | A session cannot end quietly on a result that contradicts it |
| multiverse analysis specification curve automated by LLM agent robustness of conclusion across analysis choices 2026 arXiv tool | A conclusion, with the choices it depends on |
| LLM code generation multiple candidates distinguishing input ask user one question to select intended program interactive disambiguation TiCoder 2026 | One question that decides between several attempts |
| interlaboratory comparison N-version programming independent reimplementation LLM agents reproduce result from description disagreement reveals bug scientific code 2026 arXiv | One question that decides between several attempts |
| coding agent several candidate patches ask developer which behavior wanted distinguishing test input choose among patches interactive patch selection 2026 | One question that decides between several attempts |
| seed cherry-picking verifiable randomness seed derived from hash of code commitment Fiat-Shamir experiments machine learning random beacon preregistration | Seeds that nobody chose |
| conclusions go stale when code changes dependency tracking of claims in notebooks incremental recomputation "stale" results provenance LLM agent memory invalidation 2026 | A failed idea keeps its check, and gets a second chance |
| coding agent memory stale facts validation against code change "memory" invalidation verified facts citations repository Copilot memory 2026 | A failed idea keeps its check, and gets a second chance |
| agent repeats failed approaches negative results memory "failed attempts" shared log across sessions coding agent dead ends registry 2026 arXiv | A failed idea keeps its check, and gets a second chance |
| agent memory previously failed idea becomes viable after code change re-test abandoned approaches automatically "negative results" expire revisit | A failed idea keeps its check, and gets a second chance |
| blind analysis hidden offset physics applied to AI agents or LLM data analysis blinding labels to prevent confirmation bias 2026 arXiv | The one who judges is not told whose work it is |
| placebo null comparison A/A test inserted secretly to detect whether LLM agent reports improvement that is not there, blinded labels old new coding agent experiment tool | The one who judges is not told whose work it is |
| linear sequential unmasking forensic examiners order of information bias applied to code review LLM reviewer sees code before author's explanation | The one who judges is not told whose work it is |
| registered report LLM research agent unblinding withheld labels treatment condition agent interprets results before knowing which arm "blinded" autonomous research evaluation 2026 | The one who judges is not told whose work it is |
| Klayman-Ha OR "wisdom of crowds" same LLM asked twice "assume you were wrong" second answer dialectical bootstrapping improves accuracy small language model 2026 | The one who judges is not told whose work it is |
| risk-limiting audit idea applied to code review or AI-generated changes sampling human verification statistical guarantee 2026 arXiv | How many defects are still in there? |
| capture-recapture estimate remaining defects software inspection independent reviewers LLM review agents 2026 | How many defects are still in there? |
| conformal prediction or selective abstention coding agent decide when patch can be trusted guarantee error rate accepted patches 2026 arXiv | How many defects are still in there? |
| pytest-testmon dependency tracking applied to scientific claims or agent memory: re-verify a stored finding only when the lines it depended on change, coverage-based invalidation | Mark a finding as outdated when code it ran has changed |
| data provenance number in paper trace to code run "claim" level verification tool LLM manuscript numbers mismatch computational results 2026 tool scientific integrity | Mark a finding as outdated when code it ran has changed |
| threat image projection airport screening fake threat insertion vigilance applied to human oversight of AI agents approvals catch trials 2026 | Now and then a planted dangerous request, to see whether the person still reads |
| mutation testing of formal specifications or theorem statements detect weak or misformalized statement, "mutate" Lean statement still provable, specification strength 2026 arXiv | A formal statement is checked by where it stops being true |
| natural language physics or engineering formula autoformalization checked by dimensional analysis units and numerical counterexample before Lean proof 2026 | A formal statement is checked by where it stops being true |
| tool finds the exact parameter region where a conjectured inequality holds, "sufficient condition" synthesis quantifier elimination or interval branch and prune, repair false theorem by adding hypotheses | A false statement comes back with the region where it is true, as a hypothesis |
| LLM agent conjecture generation counterexample search interval arithmetic proof valid parameter region theorem hypotheses weakest precondition discovery 2026 arXiv | A false statement comes back with the region where it is true, as a hypothesis |
| interval arithmetic branch and bound certificate checked in Lean 4 nonlinear inequality counterexample region 2026 arXiv | A false statement comes back with the region where it is true, as a hypothesis |
| compare real-number proof and floating-point proof of same property region where rounding changes the decision verified tool "robustness" guard discrepancy real vs float control flow | One statement, proven for the real numbers and for the machine, and where the two part |
| proof-carrying numerical claim scientific paper code machine-checked error bound link real-number theorem to floating-point program end-to-end verified 2026 arXiv | One statement, proven for the real numbers and for the machine, and where the two part |
| automatically find dimensionless groups Buckingham Pi from units in simulation code sensitivity or failure boundary in dimensionless numbers tool Python package | The border of a model in its dimensionless groups, proven from the units |
| NIST Statistical Reference Datasets StRD tested AI generated code or modern statistical packages accuracy 2025 2026 | Certified reference values as a test of every program that calculates statistics |

<!-- end of table -->

The searches for the [comparison](landscape.md) were made on the same day.
