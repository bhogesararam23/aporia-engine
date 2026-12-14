# The agent against a real model (issue #87)

Everything else about the provider is tested against a scripted transcript or a local mock, and a scripted
transcript cannot misbehave the way a model does. This page records the first runs against a **real model
server**, what they showed, what was fixed because of it, and what is still not shown.

## Setup

- **Server:** `llama-cpp-python` 0.3.38 (`llama_cpp.server`, OpenAI-compatible, `chatml-function-calling`),
  CPU only, 4 cores, run locally at `http://127.0.0.1:8081/v1`.
- **Model:** Qwen3-4B-Instruct-2507, Q4_K_M GGUF (Apache-2.0), about 2.5 GB.
- **Project:** the committed Python demonstration (`software/examples/agent-demo`), with
  `--allow-exec python3 --allow-write --batch` and tight budgets.
- **Why not a hosted endpoint:** the session's credential covers only `huggingface.co`; the inference
  router (`router.huggingface.co`) answered a chat completion with 401, so a hosted run was not possible
  here (issue #87 records the same). A local server is what the issue named as acceptable.
- **Reproducing it:** `software/scripts/live-model.sh ENDPOINT MODEL [PROJECT]` drives a demonstration with
  any OpenAI-compatible endpoint (a key goes by environment-variable name and is never written) and
  `scripts/live_summary.py RECORD` summarises the record.

## What the runs showed

Eight runs, each started from what the previous one taught. "Run 6" is committed as evidence
(`documentation/evidence/live-model/qwen3-4b-run6/`; it verifies with `aporia agent report`).

| run | what happened | what it led to |
|---|---|---|
| 1 | The first model turn was a valid tool call. The **second request was refused with HTTP 422**: an assistant message that only calls tools was sent with `content: null`, which the OpenAI specification allows and a strict server rejects. | **#128, fixed**: an empty string is sent; a wire-contract test asserts every message carries a string content. No mock could have shown it. |
| 2 | The model re-read `examples/agent-demo/rule.py` (the project's path as typed on the command line, put in front of the file name) **16 times**, every one failing, then **recorded two findings describing the file's contents without ever having read it**. | The objective prompt no longer hands the model the host's project path (it prefixed it; the path is also the user's own); a failed read says paths are relative to the workspace and names the file that was probably meant. |
| 3–4 | It now read the right files, then **paged past the end** of each with ever larger line numbers, to the end of its budget. The exact-repeat guard never fired because the line range changed each time. | A not-found path is counted per path (the third attempt is refused, success clears the count, a resume rebuilds it); reading past the end of a file is an empty page that says where the file ends, not an error. |
| 5 | Zero failed calls, zero invented findings, still no plan: it kept paging through an "end of file" answer and **ignored two progress notices**. | After six consecutive turns of one tool the host adds a notice; after eight it **withholds that tool** from the next request until the model makes a different call. |
| 6 | The model **attempted a plan** for the first time (the withheld tool forced a different move), 2 attempts, both refused: it sent `text` where a gap takes `title`, `why` and `condition`. It recorded two findings, one of which matches the demonstration's planted defect (from the README it had searched: the integration "continues from the last sample back to" the start), with a number ("-0.5 per step") that appears in no evidence. | An unknown-field error now **lists the fields the object takes**, so a model can correct itself. |
| 7, 8 | 5 and 6 plan attempts, all refused on schema; the **local server then closed the connection** (a crash in the server, not the agent, which reported "the provider did not answer"). | `--context-limit-kb`, because a 16 000-token local window is smaller than the agent's default conversation (about 64 000 tokens). |

## What this establishes, and what it does not

**Established:**
- The agent talks to a real OpenAI-compatible server with tool calling, over several dozen turns, and its
  record verifies. (Run 1's refusal was the first thing a real server ever showed us.)
- A real model misbehaves in ways a script cannot: it re-sends a wrong path, pages forever, ignores advice,
  invents a finding, invents a number inside a true finding, and sends a field the schema does not have.
  The host now defends against each of those generically (path counts, empty pages, a stall notice, a
  withheld tool, a useful schema error), with tests and a pure-function design so a resume reaches the same
  verdict.
- **An accepted finding is not a verified claim.** The host checks that the evidence ids a finding cites
  exist, not that the finding's words follow from that evidence. Run 6's "-0.5 per step" passed. This is a
  limit of the grounding check, stated here and in `limitations.md`, and it is the reason "no live-model
  quality claim is made" stays the wording.

**Not established:**
- **No run got a plan approved, so no run changed the project or ran a program.** A 4-billion-parameter
  model on a CPU did not get through `propose_plan`, whose schema is demanding. The issue's acceptance
  (a demonstration driven to a verified fix by a live model) is therefore **not met**, and #87 stays open.
- Nothing is claimed about any hosted or larger model; a stronger one may do better on the very first run,
  and the harness above is what to point at it.
- One model, one project, eight runs, no repetition at temperature 0 beyond what the server does. The
  numbers are observations, not a benchmark.

## Next

A run with a stronger model (any OpenAI-compatible endpoint: `live-model.sh`), the two other
demonstration projects, and a check that is not the model's own words: compare a finding's quantities with
the numbers in the evidence it cites (the "-0.5 per step" case), which would turn a limit of the grounding
check into a refusal.
