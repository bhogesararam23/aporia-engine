# Documentation

Everything here describes the code as it is now. Where something is unmeasured, unfinished or refused, the page says
so. New here? Read [getting started](getting-started.md); it has pictures.

## Use it

| page | what it answers |
|---|---|
| [Getting started](getting-started.md) | from nothing to a fix you can apply: install, the demonstration, a model, your own project, the instrument |
| [The model language](language.md) | all of it on one page, with a first model in five minutes; a test runs every example |
| [In a browser](browser.md) | try it without installing anything: the whole prover in one file |
| [Editors](editors.md) | messages, proofs while you type, colours and formatting in VS Code and others |
| [The command line](cli.md) | every command, flag, variable and exit status |
| [From a model to C](compile.md) | a model as C with the same bits, and which compiler flag changes the answer |
| [Troubleshooting and questions](troubleshooting.md) | what an error means and what to do; what people ask |
| [Examples](../software/examples/README.md) | the demonstration projects, and programs in other languages |
| [Glossary](glossary.md) | words that mean something particular here |

## Understand it

| page | what it answers |
|---|---|
| [The agent workbench](agent-workbench.md) | the session, the tools, permissions, the sandbox, the record |
| [From a guess to a theorem](discovery.md) | the condition under which a rule holds, as a Lean theorem; finite problems with checked proofs; naming a number; checking a closed form |
| [The instrument](instrument.md) | `run`, `prove`, `replay`, `report`, `compare` and `bench`, the research question and its measured answer |
| [Mathematics and proofs](mathematics.md) | why mathematics comes first, what can be proven here today, what Lean gives and leaves open, and 53 papers |
| [Fields and laws](domains.md) | 153 laws with a proper name in 54 fields, mathematics first, each proven for every input of its range |
| [The adapter protocol](adapter-protocol.md) | what a program of yours has to answer, one line of JSON each way, and what every failure means |
| [Architecture](architecture.md) | how the agent, the instrument and the crates fit together, with diagrams |
| [Archives and reproducibility](reproducibility.md) | what an archive holds, integrity versus reproduction, how a measurement is named |
| [Decisions](decisions.md) | why things are the way they are, each with its evidence |

## Judge it

| page | what it answers |
|---|---|
| [What a verdict rests on](trust.md) | the parts behind the word *proven*, what checks each, which programs could, and why some code is in other languages than Rust |
| [Limitations](limitations.md) | what APORIA does not do, does not know and has not measured |
| [The agent against a real model](live-model.md) | forty runs: what each showed, what was fixed, what is established and what is not |
| [The field trial](field-trial.md) | real defects in four published packages, how a fix is graded without the model, and how to repeat it with yours |
| [The measurements](../software/benchmarks/results/README.md) | the instrument's results, where it loses, and earlier claims that were corrected |
| [The field](landscape.md) | the other agents, sandboxes, record keepers and numerical tools: what they do, what they do better, what we take from them, and what we must not claim |
| [The frontier](frontier.md) | new ideas, and old results that hardly anybody uses, with the nearest thing that exists, the searches, what was tried, and what speaks against them |
| [Related research](related-research.md) | 111 papers near the agent and what follows from each, and the datasets that could measure it |
| [Prior work](prior-work.md) | the published literature nearest to the instrument, and the claims that this removed |
| [Portability](portability.md) | which platforms have been measured and which are only expected |
| [Performance](performance.md) | where the time goes, what was changed, and what was measured and not built |

## Change it

| page | what it answers |
|---|---|
| [CONTRIBUTING](../CONTRIBUTING.md) | the short version: set up, check, open a pull request |
| [Developer guide](developer-guide.md) | layout, crate edges, checks, how to add things, how these pages and pictures are made |
| [What works today](status.md) | what is finished, with its evidence, and what the sandbox enforces on each system |
| [Roadmap](roadmap.md) | what comes next, in order: a usable language, trust in our own code, mathematics and the sciences, the agent; and what is left out on purpose |
| [CHANGELOG](../CHANGELOG.md) | what changed for a user, and the version of every file format |
| [SECURITY](../SECURITY.md) | what to report privately, and how |

## Where it came from

These two set the goals and are kept as they were adopted. For what the program does today, use the pages above.

| page | what it is |
|---|---|
| [Product charter](product-charter.md) | who APORIA serves, the eight stages, the principles, what a complete first version must do |
| [The iterative agent, specified](iterative-agent-spec.md) | the contract `aporia agent` was built against, with a table of what is implemented |
| [The agent workflow](agent-workflow.md) | the first form of the agent, `aporia investigate`, which still works |

---

`docs/` at the repository root is something else: internal notes that are never published. `.gitignore` keeps it out,
and `git ls-files | grep -c "^docs/"` must print `0`.
