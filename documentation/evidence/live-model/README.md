# Live-model evidence

Records of the agent run against a real model server, kept so that what `documentation/live-model.md`
says can be checked and not only read.

| directory | what it is |
|---|---|
| `qwen3-4b-run6/` | the sixth run against Qwen3-4B-Instruct-2507 (Q4_K_M, `llama-cpp-python`, CPU) on `examples/agent-demo`: 30 turns, 24 tool calls, 2 refused plan attempts, 2 recorded findings, budget exhausted. No plan was approved. |
| `qwen3-4b-run15/` | the fifteenth run, same model and project, after the plan deadline: 23 turns, 21 tool calls, **one plan proposed and approved**, 3 findings (2 flagged by the quantity check), `python3 experiment.py` run twice in the sandbox, `rule.py` rewritten (and the experiment then failing), closed by the model. Not a verified fix. Includes the workspace (the model's `rule.py`), so the change verifies too. |
| `qwen3-4b-node-run17/`, `qwen3-4b-rust-run18/` | the first runs of the Node.js and Rust demonstrations under a live model, with the plan deadline: both got a plan approved and ran, then ended on the server's 8 192-token window (HTTP 400), not on the model. Neither is a fix. Without the workspace copy. |
| `qwen3-30b-run22/` | Qwen3-30B-A3B (2-bit) on llama.cpp's own server, same project: 30 turns over 93 minutes, **killed mid-request and resumed from its journal**, the right two-line fix to `rule.py` made with `edit_file` and measured, and a test added that nothing ran and that fails. The host now reports it as `TEST NOT RUN`. With its workspace. |
| `qwen3-30b-run23/` | the same model from a fresh start: the same fix, a provider timeout that sealed the record, the record resumed, `finish` refused over a test nobody had run, the test run and found wrong, and then the project's own suite failing because the demonstration was broken (#134). Out of turns. With its workspace. |
| `qwen3-30b-run24/` | the same model on the project with its test corrected: the right fix again, `finish` refused twice (an unrun test, which then failed; nothing run since it was put back), and the server's context window exceeded one step from the end. With its workspace. |
| `qwen3-30b-run25/` | **the first blind run, and the first verified fix by a live model**: the project no longer says what is wrong; the model ruled out the sampler and the exact integral by running them, found the closing segment, fixed it in two lines and measured second-order convergence. 85 minutes, 37 calls, none refused. With its workspace. |
| `qwen3-30b-run26/` | **the second blind run**, on the Node.js project and in a terminal: the divisor found, fixed in one line and measured, across a server that was killed and a resume. It also edited a recorded result by hand and left it inconsistent. 35 minutes, 40 calls. With its workspace. |
| `qwen3-30b-run28/` | the same model, blind, on a published package (`simple-statistics` 7.9.3 from npm): **two findings that are false and were accepted**, about scripts it wrote and never ran (#148). 27 turns, no fix. With the scripts, without the package's own files. |
| `qwen3-30b-run29/` | the same again after two fixes to the host: it ran its script seven times and never got it to import the function. Resumed four times, after a killed server, a request too long for the window (#149) and a reply cut off inside a call (#150). 31 turns, no fix. With the scripts, without the package's own files. |
| `qwen36-35b-isoparse-run31/` | [the field trial](../../field-trial.md), `boltons-isoparse`: **not fixed**. The last reply repeated itself until the time limit and left no trace (#160, #161). These records are without the package's own files; `result.json` is the grade. |
| `qwen36-35b-isoparse-run32/` | the same case again: **broke something**. Leading zeros of a fraction are stripped; the finding claims every length is right. |
| `qwen36-35b-indexedset-run33/` | `boltons-indexedset`: **fixed**, in one line, after a first explanation that was wrong. |
| `qwen36-35b-xfrange-run34/` | `boltons-xfrange`: **fixed**, in one line. |
| `qwen36-35b-humanize-run35/` | `humanize-duration`: **broke something**. 82 inputs put right and 4,965 made wrong, one of which the model printed and called correct. |
| `qwen36-35b-statistics-run36/` | `simple-statistics`: **fixed**, after runs 28 and 29 could not. It says "NOT RUN", because the model deleted its test scripts at the end (#164). Resumed once. |
| `qwen36-35b-bytesize-run37/` | `bytesize`: **fixed**, in one line. The first fix in Rust. |
| `qwen36-35b-humanize-run38/` | `humanize-duration` once more, with the original output shown next to the new one (#162): **broke something**, the same way. The model saw the difference and explained it away. |
| `qwen36-35b-humanize-run39/` | `humanize-duration` a third time, with the README's sentence about the option quoted in the answer to the edit (#166): **broke something**, the same way. The model quoted the sentence itself, disagreed with it and kept its change. |
| `qwen36-35b-rust-run40/` | The Rust demonstration, **blind**: fixed at the first attempt, with a test, in 21 turns and 21 minutes. |

**Runs 1 to 24 were not blind**: the project's own README named the defect and the remedy. Read them as evidence
about the host and about carrying out a fix, not about finding one (`documentation/live-model.md`).

Each directory is a record as `aporia agent` wrote it (run 6 without the workspace copy, run 15 with it). It verifies with

```sh
aporia agent report documentation/evidence/live-model/qwen3-4b-run6
```

(`verified journal chain, manifest head and event count, report.md, ...`), and
`software/scripts/live_summary.py` summarises one. Nothing in them is edited: a transcript that was tidied
would be evidence of the tidying.
