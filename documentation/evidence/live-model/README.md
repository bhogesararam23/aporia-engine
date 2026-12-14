# Live-model evidence

Records of the agent run against a real model server, kept so that what `documentation/live-model.md`
says can be checked and not only read.

| directory | what it is |
|---|---|
| `qwen3-4b-run6/` | the sixth run against Qwen3-4B-Instruct-2507 (Q4_K_M, `llama-cpp-python`, CPU) on `examples/agent-demo`: 30 turns, 24 tool calls, 2 refused plan attempts, 2 recorded findings, budget exhausted. No plan was approved. |

Each directory is a record as `aporia agent` wrote it, without the workspace copy. It verifies with

```sh
aporia agent report documentation/evidence/live-model/qwen3-4b-run6
```

(`verified journal chain, manifest head and event count, report.md, ...`), and
`software/scripts/live_summary.py` summarises one. Nothing in them is edited: a transcript that was tidied
would be evidence of the tidying.
