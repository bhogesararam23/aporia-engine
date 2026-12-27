# Glossary

Words that mean something particular in this project.

## The agent

| word | meaning |
|---|---|
| **agent, workbench** | `aporia agent`: the session in which a model investigates a project and a person decides what it may do |
| **approval** | a person's recorded yes to one version of a plan. It can give less than the command line allowed, never more |
| **backlog** | the experiments that were proposed and not done. An experiment that did not run is never reported as done |
| **degraded** | a program ran without the sandbox because the person allowed that with a flag. Every such result says so |
| **evidence id** | the name of something the host recorded: `F1` a fact about the project, `I3` a tool call and its result, `E2` the outcome of an experiment. Findings and plans must cite them |
| **finding** | a sentence of the model's with a kind (observation, interpretation, hypothesis), a severity, the evidence it cites and what is uncertain |
| **gap** | something about the project that is wrong or unknown and that a plan wants to close |
| **host** | the `aporia` program itself, as opposed to the model. "Checked by the host" means that no model was asked |
| **journal** | `journal.jsonl`: every event of an investigation, each holding the hash of the one before |
| **manifest** | `manifest.json`, written last: the outcome and the digests of the other files |
| **original** | the project's version of a file, as it was when it was copied. Changes are shown against it |
| **plan** | gaps, tasks and a scope, proposed by the model. Nothing runs before one is approved |
| **private view, sandbox** | what a program can see and reach while it runs: its workspace, the toolchains, no network |
| **provider** | the server that answers for the model, or a script that stands in for it |
| **record** | the directory an investigation leaves: journal, report, manifest and workspace |
| **scope** | the programs a plan may run, whether it may edit, whether it has a network, and its budgets |
| **scripted** | the model's side is a file written by hand, as in `aporia demo` and the tests |
| **turn** | one request to the model and what it asked for |
| **workspace** | the copy of the project in which everything happens |

## The instrument

| word | meaning |
|---|---|
| **A-IR** | the instructions a model is compiled to; what is executed, archived and replayed |
| **archive** | a run written to a directory, complete enough to be repeated bit for bit |
| **atlas, trust atlas** | the map a run makes: the input domain cut into regions, each with a label |
| **band** | where a label changes, and how sharply |
| **budget** | how many evaluations a run may spend |
| **calibration** | how large a reading has to be, for this model, to count as unusual |
| **campaign** | one run of the search over a model's domain |
| **channel** | one kind of evidence: *physical* (a `require` was violated), *numerical* (32-bit and 64-bit disagree), *differential* (the result differs from a higher-precision evaluation), *behavioural* (a declared relation such as symmetry fails) and *sensitivity* (the result jumps) |
| **corpus** | the models with known answers that the instrument is measured on |
| **integrity, reproduction** | integrity: these are the bytes that were written. Reproduction: running it again gives the same results. `replay` checks both and reports them apart |
| **model** | here, a description of a computation in a `.ap` file; not a language model |
| **TRUSTED** | no evidence of a problem was found with the evaluations spent. It does not mean proven correct |
| **SUSPICIOUS** | there is evidence against the results in this region, and the finding holds it |
| **UNKNOWN** | not enough evidence for either |
| **proven, broken, undecided** | the answers of `aporia prove`, for every input and not for samples: the rule holds, it does not, or the arithmetic was too coarse to say |
| **certificate** | the proof that `aporia prove --certificate` writes down, for a second program to check. It holds nothing that has to be believed |
| **checker, in Lean** | the program in `software/lean/Aporia` that decides a rule on a range. It is proven in Lean, and Lean's kernel carries it out |
| **kernel** | the small part of Lean that checks every proof. A proof is believed because of it and not because of who wrote it |
| **axioms, Lean's own** | `propext`, `Classical.choice` and `Quot.sound`. A theorem that rests on any other rests on somebody's word |
| **reading** | how a proof takes the model: as mathematics with real numbers, or as IEEE 754 binary64 calculates it |
| **law** | an entry of the [catalogue](domains.md): a statement with a name, as a model, with the share of its range for which it holds |
| **border** | where a rule stops being true |
| **interval arithmetic** | calculating with ranges that are rounded outwards, so that the true value cannot fall out |
| **induction** | a rule about a loop that is proven for every number of rounds, and not only for those in the range |
| **`solve`** | a rule of a model that says how many solutions an equation has |
| **`flow`** | a part of a model in which the state follows a differential equation |
| **meaning** | a note beside a loop that says which equation it is about; a proof is about the equation |
