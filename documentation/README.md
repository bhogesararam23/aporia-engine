# Documentation

Developer-facing documentation for APORIA, in the repository, tracked, and public. Everything here
describes the code as it is now; where something is unmeasured, unfinished or refused, that is written
as such rather than smoothed over. One page is an adopted specification rather than a description —
it carries an explicit implementation-status table so the two are never confused.

| page | what it answers |
|---|---|
| [product-charter.md](product-charter.md) | the governing product definition: who APORIA serves, the eight stages, the principles, and what a complete first version must do |
| [agent-workflow.md](agent-workflow.md) | the first slice of that product: `aporia investigate`, providers, permissions, the sandbox, exit codes, the record and its limits |
| [agent-workbench.md](agent-workbench.md) | the v0.2 application: `aporia agent`, the interactive session, the tool registry, the approved scope, the experiment backlog, the record and the demonstration |
| [iterative-agent-spec.md](iterative-agent-spec.md) | the v0.2 contract: the gap audit of the first slice, the architecture decisions, the end-to-end workflow specification, the acceptance criteria, and which milestones are implemented |
| [instrument.md](instrument.md) | the instrument by itself: `run`, `replay`, `report`, `compare` and `bench`, the model language, the research question and its measured answer |
| [architecture.md](architecture.md) | how a model becomes a Trust Atlas: A-IR, execution, the five evidence channels, calibration and fusion, the atlas and its labelling policy, the adaptive search, minimisation — and the application layer that calls the instrument |
| [adapter-protocol.md](adapter-protocol.md) | the contract an external program has to satisfy — one JSON object per line each way, and what every kind of failure means |
| [reproducibility.md](reproducibility.md) | the archive as an artifact: what it holds, why each field earns its place, integrity versus reproduction, what `compare` will say, how a measurement is named |
| [roadmap.md](roadmap.md) | the one roadmap: four workstreams (product, execution security, portability, science), what each platform's boundary enforces and where that was tested, and what is next, in order |
| [live-model.md](live-model.md) | the agent against a real model server: setup, twenty-nine runs, what each showed and what was fixed, what is established and what is not (issue #87) |
| [performance.md](performance.md) | where the time goes (a profile), what was changed and the measured effect, and what was measured and not built (assembly, native code, a compiled evaluator) with its Amdahl bound |
| [decisions.md](decisions.md) | why things are the way they are: the Windows boundary's design and its measured limit, the network flags, the robustness tests, the portability stance, each with its evidence |
| [portability.md](portability.md) | which platforms have been measured and which are only expected, prerequisites, and the transcendental-function caveat on cross-platform replay |
| [developer-guide.md](developer-guide.md) | how to change this software: layout, crate edges, gates, adding a DSL construct, an evidence channel, a corpus entry or an external program, recording an experiment, how a milestone is worked, commit style |
| [prior-work.md](prior-work.md) | where APORIA sits in the published literature: the nearest work on evidence, search and output, which of its own claims that removed, and which citations were resolved to a primary record |
| [limitations.md](limitations.md) | what APORIA does not do, does not know, and has not measured — including the questions that come up most often about it |

At the repository root, [`../CONTRIBUTING.md`](../CONTRIBUTING.md) is the short contributor page,
[`../SECURITY.md`](../SECURITY.md) says what to report privately and what the sandbox does not claim,
[`../CODE_OF_CONDUCT.md`](../CODE_OF_CONDUCT.md) is the short conduct policy, and
[`../CHANGELOG.md`](../CHANGELOG.md) lists user-visible changes and the schema each written record carries.

Outside this directory, two documents carry the evidence:

- [`../README.md`](../README.md) — what the project is, how to install it and how to use it on a project.
- [`../software/benchmarks/results/README.md`](../software/benchmarks/results/README.md) — the
  measurements themselves: fifteen runs, what each change did, where the method loses, and the
  places where it corrected an earlier claim of its own against the data.

## Reading order

To use it: the root README, then `agent-workbench.md` for the agent; `instrument.md` for the instrument, and
`adapter-protocol.md` if a program of yours does its arithmetic.

To judge it: `product-charter.md` for what the product claims to be, then `prior-work.md`, then
`limitations.md`, then the results README. The charter decides the product's bar; the literature position
decides which questions are worth asking at all; the research claim is worth nothing except as measured,
and the measurement file is where the negative and inconclusive results are kept.

To change it: `developer-guide.md`, then `architecture.md` for the reasons, then `reproducibility.md`
before touching anything that writes a file — an archive is a byte contract, and the two most painful
defects in this project's history were a checkout rewriting digested bytes and a field whose meaning
changed while its name did not. For the agent layer, `agent-workflow.md` is the contract and
`aporia-agent`'s journal is the byte contract.

## A note on the other documentation directory

`docs/` at the repository root is **internal** and is never published: it holds planning material, the
working canvas, and numbered decision records that explain how each choice above got made, including
the ones that were wrong first. `.gitignore` keeps it out of the repository entirely, and the gate is
one command that must print `0`:

```sh
git ls-files | grep -c "^docs/"
```
