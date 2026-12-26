# The field: who else does this, and how APORIA compares

APORIA is two things in one program: an agent that changes a project for a person and proves what it did, and an
instrument that finds where a computation stops being right. This page is about everyone else who does one of them, what
they do better, and what we should take from it. Research papers and datasets have a page of their own,
[related research](related-research.md); the literature nearest to the instrument is in [prior work](prior-work.md).

**How it was made.** On 26 December 2026 each tool's own pages, package data or paper were read, and what they said was
written into [`data/tools.json`](data/tools.json) with the address and the day. The tables below are made from that file,
and a test fails when they differ. Three rules:

- *Not looked up* means what it says. It never means *no*.
- *None on the pages read* means that. It does not mean that there is none.
- Nobody was measured against anybody. This compares what is written down, except for what is said about APORIA, which
  is tested here.

A tool that is described wrongly here is a defect: please open an issue with the page that says so.

## In short

| | |
|---|---|
| **What we did not find elsewhere** | A report made by the host from a record that can be checked: what was planned, approved, run and changed, what each command did on the original files too, and the failures. The others show logs or let a model sum up, as far as we read. And the instrument: no agent on this page has one |
| **What we share** | The sandbox on and the network off from the start: Codex CLI has both. A plan to approve before any change: Jules has it. Work in a copy: hosted agents do that anyway, and Qwen Code can use a Git worktree. A chain of hashes over the record: nono, halo-record and Tracekit have it, and go further. Local models: most have them |
| **What others do better** | The large ones are finished products with many users. nono, halo-record and Tracekit can sign a record or have it witnessed. nono adds a credential outside the box, so that a program can use it and not read it; microsandbox gives each program its own kernel; sandbox-runtime and Codex have an answer for Windows. Others go back to any step, find a local model by themselves, connect to editors and tools, and some have a published success rate |
| **What follows** | [Feature by feature](#feature-by-feature) says where APORIA stands in what a working day needs; the order in which it is built is the [roadmap](roadmap.md) |

## Agents that change code for a person

What each does before you have configured anything.

<!-- table: agent -->

| tool | licence | release | asks first | system sandbox | network of a command |
|---|---|---|---|---|---|
| [APORIA](agent-workbench.md) | MIT | none yet | yes: a plan with its scope, before the first command | on; Linux and macOS, on Windows not for every toolchain | none |
| [Codex CLI](https://learn.chatgpt.com/docs/sandboxing) | Apache-2.0 | 0.180.0, 2026-12-23 | for files outside the folder and for the network | on; macOS Seatbelt, Linux bubblewrap, native Windows | none |
| [Claude Code](https://code.claude.com/docs/en/sandboxing) | its own terms | 2.1.358, 2026-12-24 | starts in auto mode, where a second model reviews actions; Manual mode asks | off until turned on; macOS, Linux, WSL2; its page says it is not a security boundary | any, unless the sandbox is on |
| [GitHub Copilot CLI](https://docs.github.com/en/copilot/concepts/about-cloud-and-local-sandboxes) | its own terms | 1.0.129, 2026-12-18 | yes, unless a tool is allowed in advance | off by default; Linux, macOS, Windows; a hosted one can be bought | any, unless the sandbox is on |
| [Gemini CLI](https://geminicli.com/docs/cli/sandbox) | Apache-2.0 | 0.74.1, 2026-12-17 | yes, in the default approval mode | on request: Seatbelt, Docker, Podman, gVisor, LXC | depends on the sandbox chosen |
| [Qwen Code](https://qwenlm.github.io/qwen-code-docs/en/users/features/sandbox/) | not in the package data | 0.32.0, 2026-12-26 | starts in auto mode, where a second model reviews actions; asks in a folder that is not trusted | on request: bubblewrap or Landlock, Seatbelt, containers | open or closed, by setting |
| [OpenCode](https://opencode.ai/docs/permissions) | MIT | 1.19.6, 2026-11-17 | no: the base policy allows everything but `.env` files | none: the shell has the person's own files, processes and network | any |
| [goose](https://goose-docs.ai/) | Apache-2.0 | not looked up | no: autonomous is the default mode | not looked up | not looked up |
| [Cline](https://docs.cline.bot/core-workflows/checkpoints) | Apache-2.0 | 3.0.77, 2026-12-16 | in a chat; a one-shot run approves every tool | none on the pages read | not looked up |
| [Aider](https://aider.chat/docs/git.html) | Apache-2.0 | 0.86.2, 2026-02-12 | yes, unless `--yes-always` | none on the pages read | not looked up |
| [OpenHands](https://docs.openhands.dev/openhands/usage/sandboxes/overview) | MIT | 1.16.0, 2026-05-08 | a policy: always, never, or for risky actions | a Docker container by default; a plain process can be chosen | not looked up |
| [mini-SWE-agent](https://mini-swe-agent.com/latest/) | MIT | 3.1.0, 2026-12-18 | yes, each command, unless `--yolo` | by choice: Docker, Podman, Apptainer, bubblewrap and others | depends on the environment chosen |

<!-- end of table -->

And afterwards:

<!-- table: agent-more -->

| tool | going back | local model | worth taking |
|---|---|---|---|
| APORIA | works on a copy; a patch leaves when you say so | any OpenAI-compatible server |  |
| Codex CLI | version control; `.git` is read-only to it | Ollama, LM Studio, custom | a sandbox that is on, on native Windows as well |
| Claude Code | checkpoints of its own edits; not of files only a command changed | not stated on the pages read | a page that says plainly what the sandbox does not cover |
| GitHub Copilot CLI | not looked up | any OpenAI-compatible server; finds Ollama by itself | one interface over what each system has |
| Gemini CLI | `/restore` from a shadow Git repository, off by default | only to choose between hosted models, experimental | gVisor as a choice for people who need more than a shared kernel |
| Qwen Code | `/restore` from a shadow Git repository | any OpenAI-compatible server | a project's settings file cannot weaken the sandbox |
| OpenCode | `/undo` and `/redo` | finds Ollama, LM Studio, vLLM by itself | a local model server is found without being configured |
| goose | not looked up | Ollama, LM Studio, Ramalama and others |  |
| Cline | checkpoints in a shadow Git repository, on by default | Ollama, LM Studio, Atomic Chat | a snapshot after every step, to go back to any of them |
| Aider | every edit is a Git commit; `/undo` | Ollama and others | runs the project's linter after every edit |
| OpenHands | not looked up | LM Studio, Ollama, vLLM, SGLang | a library that others build on |
| mini-SWE-agent | not looked up | through litellm | the baseline to measure against: if a hundred lines do as well, our tools earn nothing |

<!-- end of table -->

Two things stand out. **Of the eleven others, two are documented with a system sandbox that is on without asking**: Codex CLI and
OpenHands. In Claude Code and Copilot CLI it is there and off; Gemini CLI, Qwen Code and mini-SWE-agent offer one to
choose. And **the defaults for asking are far apart**: OpenCode allows everything but `.env` files, goose starts autonomous,
a one-shot Cline approves every tool, Claude Code and Qwen Code let a second model decide, and Codex works freely inside its box and
asks at the edge of it. APORIA asks once, for a plan, and then works inside what the plan said. A local model is nothing
special any more: nearly all of them can use one. What APORIA adds there is that its forty runs with small ones are
[written up](live-model.md), the failures too.

Hosted agents are not in the table, because they run on somebody else's computer, which is a different promise.
[Jules](https://jules.google/docs/) shows a plan that you approve before any code is changed.
[Copilot on GitHub](https://docs.github.com/en/copilot/concepts/copilot-surfaces/copilot-on-github) works in a hosted
sandbox or in GitHub Actions and shows logs of the session. [Devin](https://docs.devin.ai/get-started/devin-intro) has a
hosted and a terminal version. Cursor's documentation leads to pages that call the product
[Grok Build](https://docs.grok.com/build/agents-window/agent/security) since; they call its guardrails best effort and
not a hard security boundary. Kilo Code (MIT), Continue (Apache-2.0) and Crush (FSL-1.1-MIT) were found in the registries and not read further.

## Feature by feature

The sandbox and the record are what APORIA was built for. Most of a working day is spent on other things, and there the
others are ahead. The last column is the milestone of the [roadmap](roadmap.md) and the issue with the design, or the
reason why it is left out. Not every agent was looked up for every feature, so a name that is missing means nothing;
the other pages read are in [`data/features.json`](data/features.json).

<!-- table: features -->

| what | who has it | APORIA today | next |
|---|---|---|---|
| Reads the project's instructions for agents | `AGENTS.md`: Codex, Gemini CLI, OpenCode, goose, Aider and others; Claude Code ([source](https://agents.md/)) | no; the model finds the file or does not | 2: [#181](https://github.com/bhogesararam23/aporia-engine/issues/181) |
| Checks each edit with the project's own tools | Aider lints what it edits; OpenCode and Qwen Code can use language servers; Claude Code by hooks ([source](https://aider.chat/docs/usage/lint-test.html)) | says which names an edit took away and what the documentation says about them; runs no checker | 1: [#180](https://github.com/bhogesararam23/aporia-engine/issues/180) |
| A map of the code | Aider: signatures from the whole repository within a token budget ([source](https://aider.chat/docs/repomap.html)) | searches text and reads files; scans top-level definitions for its own warnings only | 2: [#182](https://github.com/bhogesararam23/aporia-engine/issues/182) |
| Notebooks by cell | Cline ([source](https://docs.cline.bot/features/jupyter-notebooks.md)) | reads the file as text, pictures and all | 2: [#183](https://github.com/bhogesararam23/aporia-engine/issues/183) |
| Files the agent must not see | Gemini CLI: `.geminiignore`; OpenCode asks before a `.env`; Claude Code: a hook can refuse edits of named files ([source](https://geminicli.com/docs/cli/gemini-ignore/)) | leaves out caches, environments and, by their name, files that hold credentials, and says so; no list of the project's own yet | 1: [#220](https://github.com/bhogesararam23/aporia-engine/issues/220) |
| What a project's own files may switch on | Gemini CLI: trusted folders, off by default ([source](https://geminicli.com/docs/cli/trusted-folders/)) | a project's files switch nothing on; there is no settings file yet | 2: [#184](https://github.com/bhogesararam23/aporia-engine/issues/184) |
| Goes back to an earlier step | Claude Code, OpenCode, Cline, Gemini CLI, Aider ([source](https://code.claude.com/docs/en/checkpointing.md)) | works in a copy and keeps the originals; no step in between | 3: [#185](https://github.com/bhogesararam23/aporia-engine/issues/185) |
| Shows tokens, cost and context | Claude Code, Copilot CLI, OpenHands ([source](https://code.claude.com/docs/en/headless.md)) | no | 3: [#186](https://github.com/bhogesararam23/aporia-engine/issues/186) |
| Shortens a long conversation without losing the thread | OpenHands and Copilot CLI: a condensed history ([source](https://docs.openhands.dev/sdk/guides/context-condenser.md)) | cuts the oldest outputs; the record keeps everything | 3: [#188](https://github.com/bhogesararam23/aporia-engine/issues/188) |
| Sets up a local model for the person | Cline: recommends, downloads and sets up; OpenCode finds a server ([source](https://docs.cline.bot/running-models-locally/overview.md)) | `aporia doctor` finds servers and lists models; the session has to be told | 2: [#187](https://github.com/bhogesararam23/aporia-engine/issues/187) |
| Leaves the change in Git | Aider: a commit for each edit ([source](https://aider.chat/docs/git.html)) | a patch, after asking; `git apply` is up to the person | 3: [#189](https://github.com/bhogesararam23/aporia-engine/issues/189) |
| A review apart from the author | Codex CLI, Claude Code; OpenHands has a critic (experimental) ([source](https://learn.chatgpt.com/docs/codex/cli)) | no | 4: [#193](https://github.com/bhogesararam23/aporia-engine/issues/193) |
| Several attempts, compared | Qwen Code: Agent Arena (experimental); AIDE ([source](https://qwenlm.github.io/qwen-code-docs/en/users/features/arena/)) | no | 4: [#192](https://github.com/bhogesararam23/aporia-engine/issues/192) |
| Carries something over between sessions | Claude Code: notes it writes itself; Cline: Memory Bank ([source](https://code.claude.com/docs/en/memory.md)) | records stay and can be read; a new session does not use them | 4: [#194](https://github.com/bhogesararam23/aporia-engine/issues/194) |
| Events and results for programs | Codex, Claude Code, Qwen Code ([source](https://learn.chatgpt.com/docs/non-interactive-mode)) | exit statuses, and a JSON file at the end | 6: [#195](https://github.com/bhogesararam23/aporia-engine/issues/195) |
| Works in editors | through the Agent Client Protocol: OpenCode, goose, Gemini CLI, Qwen Code, Cline, OpenHands; Codex and Claude by adapters ([source](https://agentclientprotocol.com/get-started/agents)) | no | 6: [#196](https://github.com/bhogesararam23/aporia-engine/issues/196) |
| Uses tools over MCP | Codex, Claude Code, Gemini CLI, Qwen Code, OpenCode, goose, Cline, OpenHands ([source](https://modelcontextprotocol.io/docs/2026-07-28/getting-started/intro)) | no | 6: [#197](https://github.com/bhogesararam23/aporia-engine/issues/197), [#198](https://github.com/bhogesararam23/aporia-engine/issues/198) |
| Procedures a person can add | `SKILL.md`: Claude Code, Codex, Gemini CLI, Qwen Code, OpenCode, goose, Cline, OpenHands ([source](https://agentskills.io/home)) | no | 6: [#199](https://github.com/bhogesararam23/aporia-engine/issues/199) |
| Searches the web | Codex, Gemini CLI, OpenCode ([source](https://learn.chatgpt.com/docs/codex/cli)) | no; programs can be given named hosts | 6: [#198](https://github.com/bhogesararam23/aporia-engine/issues/198) |
| Agents that hand work to agents | Codex, Claude Code, Qwen Code, Gemini CLI, Cline ([source](https://learn.chatgpt.com/docs/codex/cli)) | no | left out: one local model on one computer gains nothing from it |
| Schedules, chat connectors, control of a browser | Claude Code, Qwen Code, Cline (schedules and connectors) ([source](https://code.claude.com/docs/llms.txt)) | no | left out: does not make an answer easier to check |
| Keeps going until a condition holds | Claude Code: `/goal`, judged by a model ([source](https://code.claude.com/docs/en/goal.md)) | goes on by itself; an experiment can be finished only with recorded evidence | it is there |

<!-- end of table -->

## Sandboxes, records and evaluation

These wrap an agent, or watch it, and do not write code themselves. They are the closest to the half of APORIA that is
about trust.

<!-- table: record -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [nono](https://nono.sh/docs/cli/internals/security-model.md) | Apache-2.0 | 0.84.0, 2026-12-16 | wraps any agent: Landlock and Seatbelt, a sandbox for each tool call, credentials added outside the box; a supervisor writes a Merkle audit log and can sign its root; snapshots to go back to | no native Windows; its own page: without a signature or an outside anchor, who can rewrite session and ledger can forge both | a signature over the record's head, checked against a key the reader already has |
| [halo-record](https://pypi.org/project/halo-record/) | Apache-2.0 | 0.2.47, 2026-11-01 | hash-chained records of an agent's actions, a report that checks the chain in the reader's browser, checkpoints at an outside witness, RFC 3161 timestamps | records what the instrumentation catches; no sandbox | the report checks itself in the browser |
| [Tracekit](https://arxiv.org/abs/2609.35659) | MIT | not looked up | a signer the agent cannot reach, Ed25519 records in a Merkle tree, checkpoints a witness can sign, a portable bundle and two independent verifiers | its own test: a signed log alone finds 6 of 8 kinds of tampering, a witness the other two | a list of the kinds of tampering, and a test for each |
| [Anthropic sandbox-runtime](https://registry.npmjs.org/@anthropic-ai/sandbox-runtime) | Apache-2.0 | 0.0.84, 2026-12-18 | wraps any command: bubblewrap, Seatbelt, and on Windows a separate local account behind a firewall filter; no network but the hosts named | a beta research preview, in its own words; no record | on Windows a separate account and a firewall filter, where our AppContainer stops cargo |
| [Sandlock](https://arxiv.org/abs/2605.26298) | Apache-2.0 | 0.9.3, 2026-12-16 | Landlock, seccomp and seccomp notification without root or containers, about 5 ms to start; file effects can be undone | Linux 6.7 or newer only |  |
| [microsandbox](https://docs.microsandbox.dev/getting-started/introduction) | Apache-2.0 | 0.8.7, 2026-12-19 | a small virtual machine with a kernel of its own for each program, on the person's own computer; installs on Linux, macOS and Windows | no agent and no record | a kernel of its own for people who need that |
| [Inspect AI](https://inspect.aisi.org.uk/sandboxing.html) | MIT | 0.3.298, 2026-12-16 | the UK AI Security Institute's framework for evaluating models: tasks, tools, scorers, logs with a viewer, sandboxes | measures models, does not work for a person; logs can be edited, with provenance for tags and metadata | known log format: a rate measured in it can be read by others |

<!-- end of table -->

**nono is the nearest neighbour, and in keeping a record it is ahead.** It uses the same kernel mechanisms, the log is
kept by a supervisor outside the box, as ours is, and it can be signed. Its page on
[the limits of its audit](https://nono.sh/docs/cli/internals/security-model.md) says what
[ours](limitations.md) says: whoever can rewrite all of it can forge it. It then offers the remedy, and we do not. What
nono cannot know is what the session was *about*: it sees that a program ran, and not that it was the experiment for
hypothesis 2 and spoke against it.

## Agents that do research

<!-- table: research -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [AI Scientist, v1 and v2](https://arxiv.org/abs/2408.06292) | not looked up | not looked up | goes from an idea to a written paper on machine-learning questions; v2 searches over experiments as a tree | aims at a paper, not at a decision a person takes |  |
| [AIDE](https://arxiv.org/abs/2502.13138) | MIT | 0.2.2, 2025-11-05 | tree search in the space of programs to improve one score, for machine-learning tasks | needs a score to climb | tries several repairs and keeps the best by measurement |
| [RD-Agent](https://pypi.org/project/rdagent/) | MIT | 1.0.0, 2026-09-23 | proposes and carries out changes to data-science and trading models in a loop; most scenarios run in Docker | built around scenarios it knows |  |
| [Denario](https://pypi.org/project/denario/) | GPL-3.0 | 1.0.1, 2025-11-04 | several agents that help with an idea, a method, results and a paper | not looked up |  |

<!-- end of table -->

They aim at a paper or at a better score. APORIA aims at a decision that a person takes and can defend. A
[survey](https://arxiv.org/abs/2608.05179) of 24 such systems found none with a check validated from outside in its
loop, and in [one study](https://arxiv.org/abs/2607.27191) agents did all the engineering of a research project and made
no substantial progress on its question. Both speak for keeping a person in it.

## Around the instrument

### Floating-point tools

<!-- table: numerics -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [Herbie](https://herbie.uwplse.org/) | not looked up | not looked up | finds inaccurate floating-point expressions and rewrites them, with the improvement measured on sampled inputs | works on expressions given to it, not on a program it cannot see into | after a boundary is found, offer a better expression |
| [Verrou](https://edf-hpc.github.io/verrou/vr-manual.html) | not looked up | not looked up | runs a compiled program under Valgrind with random rounding, and narrows an instability down to functions and lines by delta debugging | compiled programs under Valgrind; answers for the inputs it was run on | random rounding needs no source: a sixth kind of evidence for external programs |
| [FPChecker](https://hpc.llnl.gov/software/development-environment-software/fpchecker) | Apache-2.0 | not looked up | instruments C and C++ (MPI, OpenMP, CUDA) at compile time and reports infinities, NaN, cancellation and underflow as they happen | for specific inputs, as its page says |  |

<!-- end of table -->

They look inside: at an expression, at instructions, at source. APORIA looks from outside and asks *where in the input
domain* the answer stops being right, for a program in any language, and keeps the evidence for each region. The two fit
together. Someone with one expression should use Herbie and not APORIA.

### Boundaries under a budget

<!-- table: reliability -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [OpenTURNS with ot-AK](https://openturns.github.io/openturns/latest/theory/theory.html) | LGPL | 1.28, 2026-11-19 | reliability methods (FORM, subset simulation and others); ot-AK adds AK-MCS, AK-IS and AK-SS, which spend few evaluations to place a limit state | wants a limit state given as a function; no evidence channels, no replay archive on the pages read | the published method nearest to our search, ready to be run against it |
| [Dakota](https://dakota.sandia.gov/license/) | LGPL | not looked up | Sandia's toolkit for optimisation, calibration and uncertainty around an external simulation | not looked up |  |
| [UQpy](https://pypi.org/project/UQpy/) | MIT | 4.2.1, 2025-08-19 | uncertainty quantification in Python | not looked up |  |
| [SALib](https://pypi.org/project/SALib/) | MIT | 1.6.0, 2026-09-19 | which inputs matter: Sobol, Morris, FAST and other sensitivity measures | says which input matters, not where an answer stops being right | name the input that decides a boundary |
| [PSY-TaLiRo](https://pypi.org/project/psy-taliro/) | not in the package data | 3.2.0, 2026-09-29 | searches for a run of a system that breaks a requirement in temporal logic | needs the requirement written down |  |
| [PhaseProbe](https://pypi.org/project/phaseprobe/) | Apache-2.0 | 0.3.0, 2026-09-02 | scans one parameter of a simulation for a change of behaviour, narrows the boundary down, keeps it as a replay and makes a pytest of it that can fail in CI | one parameter at a time; two sides of a boundary and no region; Windows and Linux, by its page | a boundary that becomes a test in the project, for #209 |

<!-- end of table -->

This is where APORIA's search is **not** new ([prior work](prior-work.md)) and where a comparison is owed. AK-MCS exists
as a program one can run, and we have not run it on our corpus.

### Finding inputs that matter

<!-- table: testing -->

| tool | licence | release | what it does | what it does not | worth taking |
|---|---|---|---|---|---|
| [Hypothesis](https://hypothesis.readthedocs.io/en/latest/reference/integrations.html) | MPL-2.0 | 6.179.0, 2026-12-25 | makes inputs from a description and shrinks a failing one; `hypothesis write --equivalent` writes a test that two functions agree | Python; someone has to state the property | old and new function as the property: the sweep |
| [CrossHair](https://crosshair.readthedocs.io/en/latest/diff_behavior.html) | MIT | 0.0.118, 2026-12-11 | `crosshair diffbehavior` searches symbolically for an input on which two versions of a Python function differ | Python only | one input that separates old from new, already small |
| [cargo-mutants, mutmut](https://crates.io/crates/cargo-mutants) | MIT; BSD-3-Clause | 27.1.0, 2026-06-02 | put defects into code and see whether the tests notice | say something about the tests, not about a change |  |

<!-- end of table -->

## What to take from them

The features above are about daily use. These seven are about whether an answer can be trusted, and each rests on
something that was read or measured. They are in the order of the [roadmap](roadmap.md).

| | what | from whom | why |
|---|---|---|---|
| 1 | [Show what else a change altered](https://github.com/bhogesararam23/aporia-engine/issues/171): run the old and the new function on many inputs and list where they differ. [Done for Python](agent-workbench.md#what-else-a-change-alters) | CrossHair, Hypothesis, PatchDiff | Both failures of the field trial altered results that had been right: in one nobody tried such an input, in the other one of 4,965 was seen and taken for correct. [Measured](../software/research/change-sweep/README.md) on 163 defects: of 57 wrong changes that one documented example does not show, a sweep shows 43 or 44 |
| 2 | [Say what was read](https://github.com/bhogesararam23/aporia-engine/issues/172): the files and how much of each, counted by the host | [OverclaimBench](https://arxiv.org/abs/2609.20812) | Agents told to read everything did not in 67.9% of runs, and most of those reports misled. The host knows, and the report [says it now](agent-workbench.md#what-the-model-read) |
| 3 | [Say where a number came from](https://github.com/bhogesararam23/aporia-engine/issues/174), and not only that it occurs in the evidence | [Misattributed numbers](https://arxiv.org/abs/2610.38691) | A check that a value occurs anywhere accepts 87 to 95% of the misattributed ones. Ours looks only in the evidence cited, which is stricter and has not been measured |
| 4 | [Sign the record, or let it be held to a head you already have](https://github.com/bhogesararam23/aporia-engine/issues/173) | nono, halo-record, Tracekit | Our journal finds an edit. It does not find a record that was rewritten whole |
| 5 | [A success rate on public defects](https://github.com/bhogesararam23/aporia-engine/issues/175) | HumanEvalPack, SWE-bench Live | Forty runs are observations. mini-SWE-agent, a hundred lines, publishes over 74% on SWE-bench Verified. Such rates [are upper bounds](https://arxiv.org/abs/2604.01518), and still more than we have |
| 6 | [Windows: a separate account and a firewall filter](https://github.com/bhogesararam23/aporia-engine/issues/176) instead of an AppContainer | sandbox-runtime | cargo does not start in our container. That design may keep the boundary and the toolchain |
| 7 | [Run AK-MCS on our corpus](https://github.com/bhogesararam23/aporia-engine/issues/177) | OpenTURNS, ot-AK | The comparison that [prior work](prior-work.md) says is missing |

Considered and not planned now: trying each part of a patch without it, which costs a test run per part; and random
rounding of external programs with Verrou, which needs Valgrind.

## What we must not claim

- **That comparing with the original files is our idea.** [Xu and one other author](https://arxiv.org/abs/2607.28871) published it in July
  2026, with measurements: it makes agents stop less often on checks that show nothing, and was not seen to make them
  repair more.
- **That running old and new code on many inputs is our idea** (#171). [Testora](https://arxiv.org/abs/2503.18597),
  [PatchGuru](https://arxiv.org/abs/2602.05270) and [ORION](https://arxiv.org/abs/2610.35223) do it for pull requests, with
  a model that writes the tests and judges the differences, and there is work from before language models
  ([2013](https://mboehme.github.io/paper/ICSE13.pdf)).
- **That a chain of hashes is new, or that it is enough.** Three tools above have one, and go further.
- **That our sandbox is new.** Landlock, seccomp and namespaces are what others use as well.
- **That we are safer than any of these.** We read their pages and did not attack their programs, or ours with theirs.
- **That we are the only one with any single thing on this page.** The searches were not exhaustive.

What can be said is the combination: a session whose record, comparison, sandbox and report are made by one host that the
model cannot reach, for models small enough to run on the person's own computer, together with an instrument for
numerical boundaries. We found nobody else with that combination in these searches.

Ideas that go beyond the tools here, with the searches made, are on [a page of their own](frontier.md).

## The name

*Aporia* is not ours alone. The packages [`aporia` on PyPI](https://pypi.org/project/aporia/) (a client for a service that
watches machine-learning models), [on crates.io](https://crates.io/crates/aporia) (random numbers) and
[on npm](https://www.npmjs.com/package/aporia) (interface components) belong to others, and a study of April 2026 about
programming with agents calls its prototype [Aporia](https://arxiv.org/abs/2604.05203) too. None is related to this
project. The crates here are called `aporia-*` and are not published. A package cannot be published under the bare name on
any of the three.

## What could not be read

The sites of CADNA, Gappa and UQLab did not answer from here, or gave nothing to read; Daisy's, Verificarlo's and the
npm web pages answered with an error, and FPTaylor was not looked for further. Other projects' repositories on GitHub
were not opened. So the licences of Herbie and Verrou are missing, and these tools are named here and judged nowhere.
