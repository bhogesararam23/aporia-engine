# Investigation report

Objective: find out why the estimate is wrong, fix it, and check the fix
Status: failed
Provider: openai-compatible http://127.0.0.1:8081/v1/chat/completions model qwen3-4b (timeout 600000 ms)
Turns: 14, tool calls: 13

**The investigation is incomplete: the provider did not answer: the provider answered 400: {"error":{"message":"This model's maximum context length is 8192 tokens. However, you requested 8193 tokens (8193 in the messages, None in the completion). Please reduce the length of the messages or completion.","type":"invalid_request_error","param":"messages","code":"context_length_exceeded"}}**

## What the host recorded

- tool calls: 13
- findings accepted: 0
- backlog items: 0 (0 with an outcome)
- approvals asked: 1
- artefacts registered: 0
- workspace files changed: 0

## Findings

No findings were recorded.

## Experiment backlog

The backlog is empty.

## Changes in the workspace

The workspace copy is unchanged.

## Approvals

- plan: approve

## Artefacts

No artefact was registered.

## Delivery (the model's own closing summary)

The model did not deliver a closing summary.

## Record

Investigation directory: /home/user/aporia-engine/software/target/live-model/20261223-052728/inv/inv-1798003648
Journal: 74 events, head `3eb39e23358ad2d95e0fe29543d724b48c553603baa68fb2494229482751a556`
The journal, the plan and the artefacts are in that directory. The report is generated from them; the model's own words appear only in the section headed Delivery, and are not the source of any fact in the others.

To inspect this record without executing anything:
- `aporia agent report <this-directory>` prints this report after verifying the journal.
- `aporia agent status <this-directory>` prints the session checkpoint.
- The workspace copy is `workspace/` inside the directory; `sandbox.json` lists every copied file with its digest.
