# Related research, and data that could measure APORIA

What has been published near the *agent* half of APORIA, and what follows from it. The tools are on
[their own page](landscape.md); the literature nearest to the *instrument* is in [prior work](prior-work.md).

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
