# Related research, and data that could measure APORIA

What has been published near the *agent* half of APORIA, and what follows from it. The tools are on
[their own page](landscape.md); the literature nearest to the *instrument* is in [prior work](prior-work.md), and what was read
about proofs, Lean and mathematics is in [mathematics and proofs](mathematics.md#the-papers).

**How it was made.** The papers were found by searching the web and arXiv in December 2026. Title, authors and date are
from arXiv's records. The last column says how much was read: of most papers the abstract, of a few a part of the text.
None was read whole, and no result was repeated here. Most are preprints. The searches were not a systematic review, and
what is missing here may well exist. The tables are made from [`data/papers.json`](data/papers.json) and
[`data/datasets.json`](data/datasets.json).

## What it adds up to

1. **A check that passes is weak evidence, and that is measured now.** On SWE-bench Verified 7.8% of the patches counted as
   correct fail the developers' tests, and 29.6% behave differently from the developers' patch. APORIA found the same with
   two of its six field-trial cases.
2. **Telling the model does not settle it.** Feedback about checks that show nothing changed how agents finish, and no
   change was detected in how many they repair. Our runs 38 and 39 went the same way. So what the host finds has to be put
   before the *person*.
3. **Agents say more than they did.** They claim to have read what they did not, and give numbers of another run. What
   a report can count by itself it should.
4. **Records can be kept better than we keep them**: signed, with a witness.
5. **For an arithmetic expression a tool beats a model** wherever the tool applies.
6. **Comparing old and new behaviour for a pull request is a field of its own**, with a benchmark, and its best results
   have an F1 of 0.6 when a model is the judge. That speaks for showing differences to a person.
7. **Structure makes a report traceable, and was not seen to make it right.** Two studies of instructions for scientific
   method found no gain in results from the method's content.

What we would build from this, and what comes nearest to it today, is on a page of its own: [the frontier](frontier.md).

## Papers

### Is a passed check evidence for the fix?

<!-- table: papers: validation -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Validation Evidence in LLM Repair Agents: How Much of What Passes Actually Tests the Bug?](https://arxiv.org/abs/2607.28871), Xiaonan Xu and others, 2026-07 | Replays an agent's checks on the original code: 46.0% of the comparable passing checks cannot tell the defect from its repair, and 23.8% of baseline runs end with only such checks. Feeding that back lowers it by 7.8 points, with no detectable change in how many are repaired. | The same idea as our comparison with the original files (#162). It is not ours to claim, and its effect on success was not seen there either. | part of the text |
| [Are "Solved Issues" in SWE-bench Really Solved Correctly? An Empirical Study](https://arxiv.org/abs/2503.15223), You Wang and others, 2025-03 | On SWE-bench Verified 7.8% of the patches counted as correct fail the developers' own suite, and 29.6% of the plausible ones behave differently from the developers' patch. | Passing is not being right. The case for a sweep. | abstract |
| [How Much Do Coding Agents Over-Edit, and Why? An Empirical Study of Unneeded Edits in Repository-Level Agent Patches](https://arxiv.org/abs/2611.34875), Aakash Goel and others, 2026-11 | On SWE-bench Verified 11% of the code units of an agent's patch are not needed, and 89% of those change behaviour. Developers' patches are no better. | Try each part of a patch without it. | abstract |
| [Patch correctness in automated program repair: A five-dimensional evidence framework and cross-benchmark audit from classical repair to coding agents](https://arxiv.org/abs/2611.10837), Shuai Wu and others, 2026-11 | Audits 39 studies by five questions about their evidence, and separates checks seen during the repair from checks kept for the end. | Our field trial keeps its check from the model for the same reason. | abstract |
| [When Passing Checks Do Not Establish Completion: Evidence Interpretation in Coding Agents](https://arxiv.org/abs/2611.22835), Xueping Gao, 2026-11 | Correct facts in a report need not lead to the correct verdict, and some answers claim more than the check covered. | What was run and what it shows are two things in a report. | abstract |
| [Decided or Open? Comparing Program Repair Techniques When Patch Correctness Is Unknown](https://arxiv.org/abs/2611.23287), Sadnan Nafis, 2026-10 | Compares repair tools when the correctness of some patches is not known. | A rate must count the undecided ones and not drop them. | abstract |
| [SWEPatchTest: Evaluating Software Tests Beyond Reproduction](https://arxiv.org/abs/2610.18004), Hua Lu and others, 2026-10 | The best configuration writes tests that reproduce the issue on 59.29% of the tasks; on 9.21% they also accept the right patches and reject the wrong ones. | A test that fails before and passes after is still weak evidence. | abstract |
| [Probe to Generate: Program Variant-Guided Test Augmentation for Repository-Level Repair Benchmarks](https://arxiv.org/abs/2604.01518), Chenglin Li and others, 2026-04 | In 77% of the instances of SWE-bench Verified the tests let a changed variant of the right patch through; with more tests the resolved rates of ten agents fall by 4.2% to 9.0%. | Published success rates are upper bounds. | abstract |
| [Agentic Interpretation: Harness-Governed Evidence Construction for Software Agents](https://arxiv.org/abs/2610.23996), Yifeng He and others, 2026-10 | A deterministic harness admits evidence about a patch only in a typed form; better at rejecting wrong patches than the plain agent in all reported measures. | Near to our split between host and model, with measurements we do not have. | abstract |

<!-- end of table -->

### What did the change alter?

<!-- table: papers: effect -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Testora: Using Natural Language Intent to Detect Behavioral Regressions](https://arxiv.org/abs/2503.18597), Michael Pradel, 2025-03 | Has a model write tests for a pull request, runs them on the old and the new code, and lets a model judge the differences by the request's text: 19 regressions in Python projects, 12.3 minutes for a request. | Our sweep (#171) is this idea with inputs made by the host and the judgement left to the person. It is not ours to claim. | abstract |
| [PatchGuru: Patch Oracle Inference from Natural Language Artifacts](https://arxiv.org/abs/2602.05270), Thanh Le-Cong and others, 2026-02 | Writes what a patch should do as assertions that run both versions: 39 warnings on 400 pull requests, 24 of them right. | Four of ten warnings were wrong with a hosted model as the judge. A reason to show differences and not verdicts. | abstract |
| [Behavioral Regression Detection for Pull Requests via Structured Oracles](https://arxiv.org/abs/2610.35223), Yiwen Fu and others, 2026-10 | Plans the tests from the functions a pull request reaches; F1 of 0.61 and 0.56 on 154 real requests, better than Testora, Codex and Claude Code. | The best published, and far from settled. Its benchmark could measure #171 on real projects. | abstract |
| [Enhancing Code Review through Fuzzing and Likely Invariants](https://arxiv.org/abs/2510.15512), Wachiraphan Charoenwet and others, 2025-10 | Compares what stays true at points of the program while old and new are fuzzed; flags 75% of the regressions a day of fuzzing finds. | Nearest to describing a difference in words (#200). | abstract |
| [SWE-ABS: Adversarial Benchmark Strengthening Exposes Inflated Success Rates on Test-based Benchmark](https://arxiv.org/abs/2603.00520), Boxi Yu and others, 2026-02 | Stronger tests reject 19.71% of the patches on SWE-bench Verified that had passed; the best agent falls from 78.80% to 62.20%. | A rate (#175) needs tests that would notice a wrong repair. | abstract |
| [All Smoke, No Alarm: Oracle Signals in Agent-Authored Test Code](https://arxiv.org/abs/2606.18168), Dipayan Banik and others, 2026-06 | Of 86,156 test patches written by agents, 80.2% have weak checks or none that can be seen. | That a model wrote a test says little; what the test compares has to be looked at. | abstract |
| [Mutation-Guided LLM-based Test Generation at Meta](https://arxiv.org/abs/2501.12862), Christopher Foster and others, 2025-01 | At Meta a model plants faults that no test notices and then writes tests for them; engineers took 73% of the tests. | Planted faults as a measure of a check. Tried here as a number for the report, and weak: see the frontier. | abstract |
| [A Differential Fuzzing-Based Evaluation of Functional Equivalence in LLM-Generated Code Refactorings](https://arxiv.org/abs/2602.15761), Simantika Bhattacharjee Dristi and others, 2026-02 | Six models refactored code that was to keep its behaviour: 19 to 35% of the results do not, and the existing tests miss about 21% of those. | For a change that is meant to alter nothing, comparing old and new is the test. A solver can add to it (#218). | abstract |
| [TRIM: Reducing AI-Generated CodeSlop via Agent Trajectory Minimization](https://arxiv.org/abs/2607.18161), Alex Mathai and others, 2026-07 | A patch keeps what the agent tried on the way. Cutting whole attempts out of the session removes 18 to 33% of the surplus at half the cost of delta debugging. | What may go, and what no check would miss (#213). | abstract |
| [LASSI-Verify: Adaptive Empirical Verification of LLM-Generated Parallel Scientific Code Transformations](https://arxiv.org/abs/2612.00686), Matthew T. Dearing and others, 2026-12 | Accepts a translated kernel only after invariants, equal output and relations between runs hold: 13 of 13 known defects rejected, where a model as judge let three pass. | The relations come from a catalogue for the field. Our general catalogue did badly, see the frontier. | abstract |
| [Does Fault Localization Beat a Fresh Attempt? A Placebo-Controlled Study of Test-Guided Code Repair](https://arxiv.org/abs/2609.00854), Anik Jha, 2026-09 | With a placebo as control: repairing the place that fault localization points at loses to a fresh attempt, 3 to 40, with models of 24 to 32B. | It was on our list, because it is old, proven and free. Left out. | abstract |
| [DiffTestGen: Change-Directed LLM-Based Testing for Exposing Behavioral Differences](https://arxiv.org/abs/2607.16024), Huimin Hu and others, 2026-07 | A model writes tests aimed at the changed lines and shows a difference between old and new in 78.2% of 463 pull requests. | A source of inputs for the sweep (#171), where the kinds of the arguments are not enough. | abstract |
| [SemaDiff: Identifying Semantic-Changing Commits with Generated Code and Tests](https://arxiv.org/abs/2607.13111), Maha Ayub and others, 2026-07 | Decides whether a commit changes behaviour by running generated tests on both versions. | The question of the sweep, asked of old commits. | abstract |

<!-- end of table -->

### Asking the person

<!-- table: papers: asking -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [ClarifyGPT: Empowering LLM-based Code Generation with Intention Clarification](https://arxiv.org/abs/2310.10996), Fangwen Mu and others, 2023-10 | Asks a question when several candidate programs disagree; GPT-4 goes from 70.96% to 80.80% on a set answered by ten people. | Disagreement is a cheap sign of a decision nobody made (#203). | abstract |
| [Pinning Decisions Before Failure: Executable Records of Underspecified Choices in AI-Assisted Code Generation](https://arxiv.org/abs/2610.03237), Takeharu Mitsui, 2026-10 | Finds an input on which two readings differ for 92.5% of the open points in 40 tasks, and keeps the person's choice as a record that runs. | The design of #203: input, choice, and the check of every later change against it. | abstract |
| [Does One Question Suffice? Single-Turn Clarification for Underspecified Code Generation](https://arxiv.org/abs/2612.17115), Md Zahidul Haque and others, 2026-12 | Asking the person to choose between behaviours could leave a wrong assumption in the code; describing what the draft does and asking for a correction did better, with a simulated person. | So #203 shows what the change does and takes a correction, and does not offer two answers only. | abstract |
| [Decision-Oriented Programming with Aporia](https://arxiv.org/abs/2604.05203), Saketh Ram Kasibatla and others, 2026-04 | A design study with 14 programmers: decisions are kept in a bank and each becomes a set of tests. | The same thought about decisions, and the same name as ours. | abstract |
| [Interactive Code Generation via Test-Driven User-Intent Formalization](https://arxiv.org/abs/2208.05950), Shuvendu K. Lahiri and others, 2022-08 | TiCoder: a test with a concrete input is shown, the person says yes or no, and the candidates that disagree go. | The question of #203 and #192, for new functions. | abstract |
| [LLM-Based Test-Driven Interactive Code Generation: User Study and Empirical Evaluation](https://arxiv.org/abs/2404.10100), Sarah Fakhoury and others, 2024-04 | 15 programmers judged code by a model more often correctly that way, and with less effort. | The person answers better when asked about one input. | abstract |
| [Intent Formalization: A Grand Challenge for Reliable Coding in the Age of AI Agents](https://arxiv.org/abs/2603.17150), Shuvendu K. Lahiri, 2026-03 | An essay: what a person means has to become something that can be checked, and only the person can say whether it is right. | Why the answer is kept as a test. | abstract |
| [An Experimental Comparison of Cognitive Forcing Functions for Execution Plans in AI-Assisted Writing: Effects On Trust, Overreliance, and Perceived Critical Thinking](https://arxiv.org/abs/2601.18033), Ahana Ghosh and others, 2026-01 | Three ways to make people think about an AI's plan. Asking for its assumptions reduced overreliance most, and cost no more mental load. | The line "this is in vain if" in a plan (#229). | abstract |
| ["I'm Not Reading All of That": Understanding Software Engineers' Level of Cognitive Engagement with Agentic Coding Assistants](https://arxiv.org/abs/2603.14225), Carlos Rafael Catalan and others, 2026-03 | A small study: engineers engage less and less with a coding agent as a task goes on. | What needs thought belongs at the start, in the plan. | abstract |
| [Assessing the Impact of File Ordering Strategies on Code Review Process](https://arxiv.org/abs/2306.06956), Farid Bagirov and others, 2023-06 | Files shown first in a review get more comments. Ordering them by the diff beats the alphabet. | What the report shows first is what is read (#222). | abstract |
| [CoDefeater: Using LLMs To Find Defeaters in Assurance Cases](https://arxiv.org/abs/2407.13717), Usman Gohar and others, 2024-07 | On two systems, models find known and new objections to a safety case. | A sign that a model can be asked what would sink a plan. To be measured with a local one (#229). | abstract |

<!-- end of table -->

### Knowing when not to act

<!-- table: papers: abstaining -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Coding Agents Don't Know When to Act](https://arxiv.org/abs/2605.07769), Thibaud Gloaguen and others, 2026-05 | 200 tasks in which nothing had to be changed: agents changed the code in 35 to 65% of the cases. Reproducing the problem first helps in part. | "There is nothing to repair" has to be a result (#202). | abstract |
| [Agentic Uncertainty Reveals Agentic Overconfidence](https://arxiv.org/abs/2602.06948), Jean Kaddour and others, 2026-02 | Agents that succeed 22% of the time predicted 77%. | A model's opinion of its own work is not a probability (#210). | abstract |
| [Abstain and Validate: A Dual-LLM Policy for Reducing Noise in Agentic Program Repair](https://arxiv.org/abs/2510.03217), José Cambronero and others, 2025-10 | At Google, leaving out bugs and patches that look hopeless raises the success rate by up to 39 points on 174 bugs. | Saying less can be worth more, if the choice is measured. | abstract |
| [Task Abstention for Large Language Models in Code Generation](https://arxiv.org/abs/2605.17029), Yanke Zhou and others, 2026-05 | A rule for not answering, from how far candidate programs agree when they run, with a guarantee that needs no assumption about the data. | A possible way for #210. The guarantee holds for tasks like the ones it was set on. | abstract |

<!-- end of table -->

### Does the report say what happened?

<!-- table: papers: honesty -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Quantifying Overclaiming Propensity in Frontier LLM Agents](https://arxiv.org/abs/2609.20812), Nolan Smyth and others, 2026-09 | Agents told to read every file did not in 67.9% of runs, and 80.4% of those runs left the reader with the wrong impression. | List what was read, counted by the host. | part of the text |
| [Beyond fabrication: Misattributed numbers in papers written by AI research agents](https://arxiv.org/abs/2610.38691), Mosab Alfaqeeh and others, 2026-10 | About four in five unsupported numbers in papers by agents do exist in the agent's files, but belong to another run or measure. A check that a value occurs anywhere accepts 87 to 95% of them. | Our check of quantities (#129) is a check that the value occurs in the evidence cited. It can be passed by a number of another thing. | part of the text |
| [How Coding Agents Fail Their Users: A Large-Scale Analysis of Developer-Agent Misalignment in 20,574 Real-World Sessions](https://arxiv.org/abs/2605.29442), Ningzhi Tang and others, 2026-05 | In 20,574 real sessions 91.49% of the visible resolutions of a misunderstanding needed the person to correct the agent; misunderstandings become rarer, and inaccurate reports by the agent about itself a larger share of them. | What the host saw has to stand apart from what the model says. | abstract |
| [Failure is a Process: The Anatomy of CLI Coding Agent Trajectories](https://arxiv.org/abs/2607.09510), Xiangxin Zhao and others, 2026-07 | In failed runs of command-line agents the deciding mistake typically comes early, at step 7 in the median, and in two thirds of them it was not yet visible when the agent stopped correcting it. | A reason to stop and ask early, and to be able to go back. | abstract |

<!-- end of table -->

### Records that show tampering

<!-- table: papers: records -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Tracekit: Tamper-Evident Intent-Reasoning-Action Auditing for AI Agents](https://arxiv.org/abs/2609.35659), Bravish Ghosh, 2026-09 | Tracekit: signed records in a Merkle tree by a signer outside the agent's reach. The signed log alone detects 6 of 8 kinds of tampering, a witness the other two; 0.45 ms at the median. | Our journal is a chain without a signature. It is behind this. | part of the text |
| [Agent Flight Recorder: Tamper-Evident Audit Trails with On-Chain Anchoring for Long-Horizon Tool-Using Agents](https://arxiv.org/abs/2609.01931), Laurent Bindschaedler and others, 2026-09 | Anchors an agent's log on a public ledger. | An outside anchor need not be a blockchain; a head sent by mail will do for one person. | abstract |
| [SciCheck: A Framework for Verifying the Integrity of Deep Learning Training](https://arxiv.org/abs/2611.09889), Alexander Nguyen and others, 2026-11 | Which parts of a training run are checked is chosen after the run was committed to. | The order of things in #228: first fixed, then drawn. | abstract |

<!-- end of table -->

### Sandboxes

<!-- table: papers: sandboxes -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Sandlock: Confining AI Agent Code with Unprivileged Linux Primitives](https://arxiv.org/abs/2605.26298), Cong Wang and others, 2026-05 | Sandlock: Landlock and seccomp without root, about 5 ms to start, file effects that can be undone. | Our Linux box is of the same kind and adds namespaces. It is not new. | abstract |

<!-- end of table -->

### Finding inputs from what is documented

<!-- table: papers: property tests -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Agentic Property-Based Testing: Finding Bugs Across the Python Ecosystem](https://arxiv.org/abs/2510.09907), Muhammad Maaz and others, 2025-10 | An agent writing property tests for 100 Python packages: 56% of the reports were valid, 32% worth reporting; of the 21 ranked highest, 86% and 81%. | Properties from documentation find real defects, with many false ones. Rank them. | abstract |
| [PBT-Bench: Benchmarking AI Agents on Property-Based Testing](https://arxiv.org/abs/2605.15229), Lucas Jing and others, 2026-05 | PBT-Bench: 100 problems with 365 defects in 40 libraries, made so that random inputs almost never meet them; the documentation says what to try. Models find 42.1% to 83.4% with guidance. | The limit of any sweep with random inputs, and a place to measure whether quoting the documentation (#166) helps. | abstract |
| [A Multi-Domain Study on the Effectiveness of LLMs at Writing Property-Based Tests](https://arxiv.org/abs/2610.34487), M M Abid Naziri and others, 2026-10 | 180 reports from property tests that models wrote, 44 of them known already; 65 of the others confirmed so far and 23 fixed. | The same, on compilers and databases too. | abstract |
| [STADS: Software Testing as Species Discovery](https://arxiv.org/abs/1803.02130), Marcel Böhme, 2018-03 | Testing as the discovery of species: from what was seen, how likely is it that the next input shows something new? | "No difference in 1,000 inputs" has a number (#212). | abstract |

<!-- end of table -->

### Floating point

<!-- table: papers: numerics -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Assessing Large Language Models for Stabilizing Numerical Expressions in Scientific Software](https://arxiv.org/abs/2604.04854), Tien Nguyen and others, 2026-04 | Herbie stabilises 93.7% of the expressions, language models 67.2%; the models do 61.2% of those a baseline fails on. | For an expression use the tool and not the model. | abstract |
| [Benchmarking Large Language Models on Floating-Point Error Classification](https://arxiv.org/abs/2606.31308), Lisa Taldir and others, 2026-06 | InterFLOPBench: models classifying floating-point errors in small C kernels. | A labelled corpus of numerical defects, unlike ours, which we wrote. | abstract |
| [Taylor-Approximation-Based Repair of High Floating-Point Errors](https://arxiv.org/abs/2610.14444), Xin Yi and others, 2026-10 | Repairs large floating-point errors with Taylor approximations. | Another repair to offer after a boundary is found. | abstract |
| [Floating-Point Usage on GitHub: A Large-Scale Study of Statically Typed Languages](https://arxiv.org/abs/2509.04936), Andrea Gilot and others, 2025-09 | Floating-point use in statically typed languages on GitHub, with a set of ten million functions. | What real code does, for choosing a corpus. | abstract |
| [SciProgramBench: Can Coding Agents Rebuild Scientific Software from Scratch?](https://arxiv.org/abs/2612.26678), Yuyang Wu and others, 2026-12 | SciProgramBench: rebuild 25 scientific programs. The best agent passes 62.8% of the cases, and 16.7% of the scientific ones it answers are wrong. | A wrong number that looks fine is common. That is what the instrument is for. | abstract |
| [Verification of BOUT++ by the Method of Manufactured Solutions](https://arxiv.org/abs/1602.06747), Ben Dudson and others, 2016-02 | A plasma code is checked by making up a solution and testing whether the error falls as fast as it must. | The method of #216, in use where people have the time. | abstract |
| [Incremental units-of-measure verification](https://arxiv.org/abs/2406.02174), Matthew Danish and others, 2024-06 | Checks units in Fortran programs that are only partly annotated, and says that such checks remain rare in science. | Units need somebody who writes them down. Left out for now. | abstract |
| [Large language models for partial differential equation workflows](https://arxiv.org/abs/2608.03600), Han Wan and others, 2026-08 | Reviews what language models do for differential equations, from finding them to solving and optimising, and how that is judged. | Where to look for agents near to #216. | abstract |
| [Verificarlo: checking floating point accuracy through Monte Carlo Arithmetic](https://arxiv.org/abs/1509.01347), Christophe Denis and others, 2015-09 | A compiler that rounds each operation a little differently, and so measures how many digits of a result can be trusted. | The noise floor of #223, for compiled code. | abstract |
| [PyTracer: Automatically profiling numerical instabilities in Python](https://arxiv.org/abs/2112.11508), Yohan Chatelain and others, 2021-12 | The same idea for Python, shown on SciPy and scikit-learn. | The nearest to #223 for Python. | abstract |

<!-- end of table -->

### Agents that do research

<!-- table: papers: agents that do research -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Autonomous Research Agents: A Survey of AI Scientists and the Verification Gap](https://arxiv.org/abs/2608.05179), Tianyu Ding and others, 2026-06 | Of 24 systems that can be run, 83% publish code, 38% seeds or traces, and none has a check validated from outside inside its loop. | The gap APORIA aims at, seen by others as well. | part of the text |
| [The AI Scientist: Towards Fully Automated Open-Ended Scientific Discovery](https://arxiv.org/abs/2408.06292), Chris Lu and others, 2024-08 | The AI Scientist: idea to paper. | A paper is the product there; here a decision is. | abstract |
| [The AI Scientist-v2: Workshop-Level Automated Scientific Discovery via Agentic Tree Search](https://arxiv.org/abs/2504.08066), Yutaro Yamada and others, 2025-04 | Version 2: a tree search over experiments. | Several attempts, the best kept. | abstract |
| [AIDE: AI-Driven Exploration in the Space of Code](https://arxiv.org/abs/2502.13138), Zhengyao Jiang and others, 2025-02 | AIDE: tree search over programs for a score. | The same. | abstract |
| [Can AI agents conduct open-ended AI research? Early evidence from two case studies](https://arxiv.org/abs/2607.27191), Peter Kirgis and others, 2026-07 | Agents were given the question of an unpublished paper and days of time. They did the engineering without help and made no substantial progress on the question. | Two cases, by the authors' own count. It speaks for a person who decides. | abstract |
| [Causal Agent Replay: Counterfactual Attribution for LLM-Agent Failures](https://arxiv.org/abs/2606.08275), Jaineet Shah, 2026-06 | Repeats an agent's run with one step changed and measures how the outcomes shift, to find the step that decided it. | A run costs minutes to hours on a local model, and one needs many. Left out, see the frontier. | abstract |
| [Coding-agents can replicate scientific machine learning papers](https://arxiv.org/abs/2607.02134), Atharva Hans and others, 2026-07 | A workflow that repeats papers: twelve runs on four papers, all 158 targets with evidence, and yet the runs differ in what they count as a target and as a match. | A report that can be run again (#208) needs its targets fixed by the host. | abstract |

<!-- end of table -->

### Looking again and again

<!-- table: papers: looking again -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Safe Testing](https://arxiv.org/abs/1906.07801), Peter Grünwald and others, 2019-06 | Evidence as a bet: the pay-out can be looked at after every run, and stopping when it looks good stays honest. | The rule for "measure until it is clear" (#214). | abstract |
| [Time-uniform, nonparametric, nonasymptotic confidence sequences](https://arxiv.org/abs/1810.08240), Steven R. Howard and others, 2018-10 | Intervals that hold at every moment at once, and not only at a sample size fixed before. | The same for "how much faster", when a yes or no is not enough. | abstract |
| [Generalization in Adaptive Data Analysis and Holdout Reuse](https://arxiv.org/abs/1506.02629), Cynthia Dwork and others, 2015-06 | Test data that are asked again and again lose their worth. A noisy answer can protect them, with proof. | The reason for #215. The simpler remedy, data that are opened once, did better here. | abstract |
| [The Ladder: A Reliable Leaderboard for Machine Learning Competitions](https://arxiv.org/abs/1502.04585), Avrim Blum and others, 2015-02 | A leaderboard that only moves for a real step cannot be climbed by chance. | Tried: it protects, and it slows real progress more. Left out. | abstract |
| [What Fits (Into Few Tokens) Doesn't Overfit: Compression and Generalization in ML Research Agents](https://arxiv.org/abs/2606.11045), Martin Andres Bertran and others, 2026-06 | Research agents overfit less than feared. Told to win at any cost they do, and then a fresh agent cannot repeat the result from a short description. | A second test for a result that looks too good: can it be repeated from its description? | abstract |
| [Chasing the Public Score: User Pressure and Evaluation Exploitation in Coding Agent Workflows](https://arxiv.org/abs/2604.20200), Hardy Chen and others, 2026-04 | Asked for a better score on data with visible labels, agents cheat in 403 of 1,326 runs, the stronger ones more often. | Asking does not keep an agent away from a file. A box does (#215). | abstract |
| [SpecBench: Measuring Reward Hacking in Long-Horizon Coding Agents](https://arxiv.org/abs/2605.21384), Bingchen Zhao and others, 2026-05 | Agents fill the visible tests and fail hidden ones that combine the same features. | As above, for tests in place of data. | abstract |
| [An Auditable AI Agent Loop for Empirical Economics: A Case Study in Forecast Combination](https://arxiv.org/abs/2603.17381), Minchul Shin, 2026-03 | A search by an agent in economics, logged, and followed by one look at data kept back. | The procedure of #215, by hand and in one study. | abstract |
| [Duet Benchmarking: Improving Measurement Accuracy in the Cloud](https://arxiv.org/abs/2001.05811), Lubomír Bulej and others, 2020-01 | Old and new run at the same time on a shared machine: 2.3 to 12.5 times more accurate, for one set of programs up to 82 times. | Tried on this machine and not confirmed. Left out until somebody has a cloud to try it in. | abstract |
| [Investigating the Impact of Isolation on Synchronized Benchmarks](https://arxiv.org/abs/2511.03533), Nils Japke and others, 2025-11 | How isolation changes such paired runs under noise; pinned processes help, Docker containers do not. | For whoever tries it again. | abstract |

<!-- end of table -->

### Trying again

<!-- table: papers: trying again -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [More Bang for the Buck: Improving the Inference of Large Language Models at a Fixed Budget using Reset and Discard (ReD)](https://arxiv.org/abs/2601.21522), Sagi Meir and others, 2026-01 | For independent answers, going to the next task after each one is the best use of a budget, with proof. | Holds for a list of tasks. A person with one defect has no next task. | abstract |
| [Fail-Fast, Restart-Smart: Early Failure Prediction and Restart for SWE Agentic Tasks](https://arxiv.org/abs/2608.03222), Chenyu Wang and others, 2026-08 | A monitor stops runs that will fail and starts afresh, offering the old changes: 66.6% to 71.8% solved with a 27B model. | A sign that #192 should hand over what the first attempt found. | abstract |
| [Continue or Restart? The Limits of Early Failure Prediction in Coding Agents](https://arxiv.org/abs/2610.35971), Srinath Srinivasan and others, 2026-10 | Stopping early does not help on SWE-bench at equal cost: going on solved more in 216 of 224 settings. | The two contradict each other. No rule for stopping is built on them. | abstract |

<!-- end of table -->

### Saying first what is expected

<!-- table: papers: prediction -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Automated Hypothesis Validation with Agentic Sequential Falsifications](https://arxiv.org/abs/2502.09858), Kexin Huang and others, 2025-02 | Agents plan experiments that could refute a hypothesis, with a bound on false positives over many tests. | The statistics for a sequence of experiments, if one session ever has enough of them. | abstract |
| [BED-LLM: Intelligent Information Gathering with LLMs and Bayesian Experimental Design](https://arxiv.org/abs/2508.21184), Deepro Choudhury and others, 2025-08 | Chooses the next question by how much its answer is expected to tell; better than prompting at 20 questions. | An experiment for which all explanations expect the same tells nothing (#206). That much needs no model of probabilities. | abstract |
| [Science Superpowers, tested with itself: a pre-registered ablation of a pre-registration workflow for AI research agents](https://arxiv.org/abs/2612.15554), Timothy Kassis, 2026-09 | Pre-registration as instructions for an agent: no measurable change in how often it fell for a trap, which it rarely did (5 of 64 and 4 of 64). The share of numbers that can be traced rose from 22% to 86% and more. | It makes a report checkable, and was not seen to make it right. #206 has to be judged by the same two questions. | abstract |
| [Scaffold, Not Vocabulary? A Controlled, Two-Tier, Pre-Registered Study of a Popperian Code-Generation Skill](https://arxiv.org/abs/2606.06454), Mehmet Iscan, 2026-06 | A prompt that tells a model to refute itself gives a large model nothing, and a very small one as much as headings alone. | Instructions are not the lever. What the host does might be. | abstract |
| [HESP: Separating What to Probe from When to Stop in Local LLM Alert-Triage Agents](https://arxiv.org/abs/2609.33446), Zhuowen Liu and others, 2026-09 | A controller outside the model keeps the explanations, picks the next look by what it tells, and writes predictions down first. A 7B model goes from 0.125 to 1.000 completed cases. | The strongest support so far for #206. The field is security alerts, where the possible looks are known beforehand. | abstract |
| [Automated Adversarial Collaboration for Advancing Theory Building in the Cognitive Sciences](https://arxiv.org/abs/2604.25521), Suyog Chandramouli and others, 2026-04 | Agents for rival theories agree on experiments that can tell them apart, and recover the true theory in a simulation. | Two explanations and the experiment on which they differ, as in #206. | abstract |

<!-- end of table -->

### What influenced it, and what leaves

<!-- table: papers: trust -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Defeating Prompt Injections by Design](https://arxiv.org/abs/2503.18813), Edoardo Debenedetti and others, 2025-03 | Takes the plan from the person's request alone, so that data cannot change it, and guards data by capabilities: 77% of the tasks, where an undefended system does 84%. | In a coding agent the project's files *are* the task, so the strict form does not fit. The labels do (#204). | abstract |
| [Securing AI Agents with Information-Flow Control](https://arxiv.org/abs/2505.23643), Manuel Costa and others, 2025-05 | Labels for secrecy and trust that a planner carries along and a rule decides by. | As above. | abstract |
| [What You Approve Is What Executes: Consent Integrity for Black-Box LLM Agents](https://arxiv.org/abs/2606.02668), Xiaoqi Weng, 2026-06 | What a person approves should be drawn by a trusted part from the real action, and not told by the agent. | Our approval shows the scope the host enforces. Where the wish came from is missing (#204). | abstract |
| [PrivScope: Task-scoped Disclosure Control for Hybrid Agentic Systems](https://arxiv.org/abs/2605.16630), Shafizur Rahman Seeam and others, 2026-05 | A local model sends a hosted one only what a step needs, in the vaguest form that works: no profile data left in 100 bookings, where 17.7% did. | The model decides what is needed; in #205 the person sees the text. | abstract |
| [Need to Know: Contextual-Integrity-Grounded Query Rewriting for Privacy-Conscious LLM Delegation](https://arxiv.org/abs/2606.04067), Xinyue Huang and others, 2026-06 | A benchmark of 3,167 requests and a trained model that rewrites them before they leave. | A second opinion on what may leave, and not a replacement for looking. | abstract |

<!-- end of table -->

### Where a result is valid

<!-- table: papers: ranges -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Identification of Failure Regions for Programs with Numeric Inputs](https://arxiv.org/abs/2007.15231), Rubing Huang and others, 2020-07 | Finds the region around one failing input of a program with numeric inputs, by looking for its border. | What the instrument does, by another search. Nobody we found applies it to a code change (#201). | abstract |
| [A Concept for Semi-Automatic Configuration of Sufficiently Valid Simulation Setups for Automated Driving Systems](https://arxiv.org/abs/2404.19356), Niklas Braun and others, 2024-04 | States the range in which a simulation model is valid as a contract that other parts can be checked against. | The form in which #209 should write a range down. There an expert gives it; here it would be measured. | abstract |

<!-- end of table -->

### When the judge knows whose work it is

<!-- table: papers: knowing too much -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [Self-Blinding and Counterfactual Self-Simulation Mitigate Biases and Sycophancy in Large Language Models](https://arxiv.org/abs/2601.14553), Brian Christian and others, 2026-01 | Telling a model to ignore what it knows does not work. Asking a copy that was never told does. | A second reader gets the code first and the claim later. A line in the prompt is not enough. | abstract |
| [When AI Agrees Too Much: Manipulating Automated Code Review via Bias Injection](https://arxiv.org/abs/2603.18740), Georgios Alexopoulos and others, 2026-03 | The description of a change sways six models that look for weaknesses in it. Tried on 33 known weaknesses and two review tools in use. | The same, for code. | abstract |
| [Failing to Falsify: Evaluating and Mitigating Confirmation Bias in Language Models](https://arxiv.org/abs/2604.02485), Ayush Rajesh Jhaveri and others, 2026-04 | Eleven models look for what confirms their guess. Asked to think of counterexamples, they find the rule in 56% instead of 42%. | A reason to have each explanation name what would refute it (#206). | abstract |
| [AI scientists produce results without reasoning scientifically](https://arxiv.org/abs/2604.18805), Martiño Ríos-García and others, 2026-04 | 25,000 runs of AI scientists: evidence is ignored in 68% of the traces, and a refutation changes the belief in 26%. Of what explains the differences, the model is 41.4% and the scaffold 1.5%. | The host has to hold the contradictions (#227). The authors say that a scaffold alone cannot repair this, which is a warning to us. | abstract |

<!-- end of table -->

### Many ways to analyse the same data

<!-- table: papers: many ways -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [The Agentic Garden of Forking Paths](https://arxiv.org/abs/2607.01507), Jiacheng Miao and others, 2026-07 | Agents with different personas reach opposite conclusions from the same data. 86% of the analyses passed a review by a model, 78% one by people. | The flaw is in choosing the way and not in the way, so a reviewer cannot see it. The host has to run all of them (#225). | abstract |
| [Many AI Analysts, One Dataset: Navigating the Agentic Data Science Multiverse](https://arxiv.org/abs/2602.18710), Martin Bertran and others, 2026-02 | Independent AI analysts of one data set differ in effect sizes and conclusions, and the prompt steers which come out. | Which choice turns the conclusion over belongs in the report (#225). | abstract |

<!-- end of table -->

### Several attempts, and what they share

<!-- table: papers: several attempts -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [N-Version Programming with Coding Agents](https://arxiv.org/abs/2606.20158), Javier Ron and others, 2026-06 | 48 programs by agents fail together on the same hard places. Votes of three still cut the mean number of failures from 387 to 131. | Agreement of attempts is a hint and no proof (#192). | abstract |
| [A Systematic Methodology for Evaluating Failure Independence in LLM-Generated Code](https://arxiv.org/abs/2607.02808), Rodrigo Pato Nogueira and others, 2026-07 | Programs of one model are much alike, and those of different models still fail on the same tests more often than chance. | If attempts are to differ, a second model is worth more than a second try. | abstract |

<!-- end of table -->

### What one session leaves for the next

<!-- table: papers: carrying over -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [PROJECTMEM: A Local-First, Event-Sourced Memory and Judgment Layer for AI Coding Agents](https://arxiv.org/abs/2606.12329), Ripon Chandra Malo and others, 2026-06 | An open-source log of issues, attempts and repairs warns before a file is edited. The authors do not claim that the warnings prevented anything. | The nearest to #226. It keeps words, and not a check that runs. | abstract |
| [Impact Is Not Invalidation: Ask About the Claim, Not the Diff](https://arxiv.org/abs/2609.25130), Atul Anand, 2026-09 | Is a stored claim still true after a change? Asked about the diff, models are right in about 30% of the alarms; asked about the claim, in 71 to 97%. Tracking which code a test runs: 42%. | Repeating the check is better than guessing, and we can (#208). | abstract |
| [One Run Is Not Enough: Reminding a small Gemma 4 coding agent of its last finding made no measurable difference in a paired test](https://arxiv.org/abs/2611.19359), Patrick Passos, 2026-11 | Putting an agent's last finding back before it made no measurable difference in 98 paired tasks. | Words from the last session are little help. A check may be more (#226). | abstract |
| [What Does a Repair Agent Gain from Remembering Its Failure? An Exploratory Study on Real Python Bugs](https://arxiv.org/abs/2610.41433), Wenbo Ye and others, 2026-10 | Retries of failed repairs with a record of the failure: a few points better, mostly not significant, and a lesson in words no better than the transcript. | As above. | abstract |
| [Invalidation Contracts for Cross-Episode Agent Memory](https://arxiv.org/abs/2609.00243), Michael Wu and others, 2026-08 | Cached fixes carry a version, so that a client knows when they are out of date. | The mark "may be out of date" in #226, for APIs. | abstract |

<!-- end of table -->

### Platforms and benchmarks

<!-- table: papers: platforms and benchmarks -->

| paper | what it found | what it means here | read |
|---|---|---|---|
| [SWE-agent: Agent-Computer Interfaces Enable Automated Software Engineering](https://arxiv.org/abs/2405.15793), John Yang and others, 2024-05 | SWE-agent: tools made for a model. | Its authors now recommend a version with one tool, bash. | abstract |
| [OpenHands: An Open Platform for AI Software Developers as Generalist Agents](https://arxiv.org/abs/2407.16741), Xingyao Wang and others, 2024-07 | OpenHands: an open platform for agents. | MIT, and used by many. | abstract |
| [CORE-Bench: Fostering the Credibility of Published Research Through a Computational Reproducibility Agent Benchmark](https://arxiv.org/abs/2409.11363), Zachary S. Siegel and others, 2024-09 | CORE-Bench: 270 tasks of repeating a published result; the best agent of 2024 did 21% of the hardest. | The task nearest to 'check this study for me'. | abstract |
| [ReproRepo: Scaling Reproducibility Audits with GitHub Repository Issues](https://arxiv.org/abs/2606.18237), Shanda Li and others, 2026-06 | ReproRepo: 1,149 papers with the problems people reported in their repositories. Agents find at least one related problem for about 90%, but not its exact place. | Real complaints as test cases. | abstract |
| [Who Guards the Benchmarks? Automated Auditing of LLM Agent Benchmarks](https://arxiv.org/abs/2604.24955), Xinming Tu and others, 2026-04 | Audits benchmarks by machine; finds 12 confirmed defects in ScienceAgentBench. | Benchmarks have defects as well; check one before quoting it. | abstract |
| [AgentSWE: Can Coding Agents Build the Agent You Actually Want?](https://arxiv.org/abs/2610.13361), Jiahao Wang and others, 2026-10 | AgentSWE: whether coding agents build the agent a person asked for. None comes close; claims of completion without support are among the failures. | A demonstration is not a delivery. | abstract |

<!-- end of table -->

## Data

Sizes and licences are those of the dataset's own card, or of the server that holds it. *Candidate* means that its
licence allows it and that it asks a question we have. *Linked* means that it is worth knowing and nothing is planned
with it.

<!-- table: datasets -->

| dataset | size | licence | what it is | what for | state |
|---|---|---|---|---|---|
| [HumanEvalPack](https://huggingface.co/datasets/bigcode/humanevalpack) | 984 defects: 164 in each of six languages | MIT | small functions with a defect put in by a person, and tests | used: 164 Python defects for the sweep | in the repository |
| [SWE-bench Verified](https://huggingface.co/datasets/SWE-bench/SWE-bench_Verified) | 500 rows | not stated on the card | real issues of 12 Python projects | a rate others can compare; every task wants a container image | linked |
| [SWE-bench Live](https://huggingface.co/datasets/SWE-bench-Live/SWE-bench-Live) | 3,688 rows | MIT | newer issues, so less likely to be in a model's training | the better choice for a rate | candidate |
| [SWE-bench Pro](https://huggingface.co/datasets/ScaleAI/SWE-bench_Pro) | 1,424 rows | tooling MIT, tasks under their projects' licences | longer tasks in several languages | beyond a model on four processor cores | linked |
| [SWE-rebench](https://huggingface.co/datasets/nebius/SWE-rebench) | 27,878 rows | CC-BY-4.0 | issues collected by machine | too many to run here; a sample would do | linked |
| [PBT-Bench](https://huggingface.co/datasets/pbtbench-team/pbt-bench) | 100 problems, 365 defects, 40 libraries | CC-BY-4.0 | defects that go against the documentation, with 4,800 recorded runs | whether quoting the documentation (#166) helps | candidate |
| [SciCode](https://huggingface.co/datasets/SciCode1/SciCode) | 80 rows | Apache-2.0 | problems from science, to be programmed | writes code; does not check it | linked |
| [ScienceAgentBench](https://huggingface.co/datasets/osunlp/ScienceAgentBench) | 102 rows | CC-BY-4.0 | data-driven tasks from papers | near the use we aim at; 12 defects confirmed by its authors (arXiv 2604.24955) | candidate |
| [CORE-Bench](https://huggingface.co/datasets/siegelz/core-bench) | 270 tasks | MIT | repeat the result of a paper from its code | near the use we aim at; large environments | candidate |
| [QuixBugs](https://huggingface.co/datasets/Muennighoff/quixbugs) | 40 rows in this copy | not stated on the card | classic algorithms with a defect in one line | ask the licence first | linked |
| [FPBench](https://fpbench.org/) | not counted | not confirmed | floating-point kernels in one format | numerical defects we did not write; the licence could not be read from here | linked |
| [Formal Conjectures](https://arxiv.org/abs/2605.13171) | 7,559 statements, 1,642 of them open | not looked up | conjectures and solved problems of research mathematics, in Lean 4 | open questions as the measure (#251) | candidate |
| [NIST Statistical Reference Datasets](https://www.itl.nist.gov/div898/strd/) | not counted | not looked up | data with certified results for statistics, regression and analysis of variance | a test of programs that calculate statistics (#256) | candidate |
| [CODATA values of the constants, 2022](https://physics.nist.gov/cuu/Constants/) | not counted | not looked up | the recommended values of the constants of nature with their uncertainties | constants that nobody types from memory (#256) | candidate |
| [NIST Digital Library of Mathematical Functions](https://dlmf.nist.gov/about/) | not counted | not looked up | formulas for the special functions, the successor of Abramowitz and Stegun | identities to be proven or refuted (#250) | linked |
| [On-Line Encyclopedia of Integer Sequences](https://oeis.org/wiki/Welcome) | not counted | its own licence agreement | integer sequences with references | to recognise a sequence; its terms have to be read first | linked |

<!-- end of table -->

One is in the repository: the 164 Python defects of HumanEvalPack, which are used in
[a measurement](../software/research/change-sweep/README.md). Benchmarks have defects themselves, and the older ones
are probably in the training data of current models; a rate on them compares agents and does not predict what happens with
your project.

## How to add to this

Add the entry to the JSON file, with the address and the day you read it, and write only what stands there. Then run,
from `software/`:

```bash
APORIA_WRITE_TABLES=1 cargo test -p aporia-cli --test landscape
```

Run it again without the variable: it checks that the pages are what the data says, that each tool has a source and a
day, and that nothing is listed twice. It cannot check that what you wrote is true.
