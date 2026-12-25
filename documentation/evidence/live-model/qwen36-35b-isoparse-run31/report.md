# Investigation report

Objective: timeutils.isoparse('2020-01-02T03:04:05.851') returns a datetime with 851 microseconds and not 851000. Find out why, fix it, and check the fix.
Status: failed
Provider: openai-compatible http://127.0.0.1:8081/v1/chat/completions model qwen3.6-35b-a3b (timeout 1500000 ms)
Turns: 6, tool calls: 6

**The investigation is incomplete: the provider did not answer: the provider did not answer in time; 4702 bytes of a reply had come, so the server works and needs more time (--provider-timeout)**

## What the host recorded

- tool calls: 6
- findings accepted: 2
- backlog items: 0 (0 with an outcome)
- approvals asked: 1
- artefacts registered: 0
- workspace files changed: 0

## Findings

- [observation / critical] The isoparse function in boltons/timeutils.py splits the ISO string on non-digit characters and passes the resulting integers to datetime(). For '2020-01-02T03:04:05.851', this produces [2020, 1, 2, 3, 4, 5, 851], where 851 is passed as microseconds. The fractional seconds '.851' represents 851 milliseconds (851000 microseconds), but the function treats it as 851 microseconds. The bug is that the fractional seconds digits are not multiplied by the appropriate power of 10 to convert to microseconds. (evidence: I2)
  uncertainty: The fix needs to detect when a field is the fractional part of seconds and scale it to microseconds (multiply by 10^(6 - len(fraction_digits))).
- [interpretation / critical] The root cause is that isoparse uses a simple regex split on non-digit characters, which loses the decimal point context. The fractional seconds part '.851' becomes '851' and is passed directly as the microseconds argument to datetime(). The fix needs to handle the fractional seconds by detecting the decimal point and scaling the fractional digits to the correct number of microseconds. (evidence: I2)
  uncertainty: Need to verify what the correct fix looks like and ensure it handles edge cases like '.0', '.1', '.12', '.123', '.1234', '.12345', '.123456'.

## Experiment backlog

The backlog is empty.

## The project as it was run

The project has a Python manifest and no virtual environment was found, so Python programs see the packages of this machine.

## Changes in the workspace

The workspace copy is unchanged.

## Approvals

- plan: approve

## Artefacts

No artefact was registered.

## Delivery (the model's own closing summary)

The model did not deliver a closing summary.

## Record

Investigation directory: /home/user/aporia-engine/software/target/field-trial/runs/boltons-isoparse-20261225-060112/investigations/inv-1798178472
Journal: 40 events, head `43b42785806685b36175039fdb9e1a97c8b21f722da0cb11ff0ed9c5be9922cf`
The journal, the plan and the artefacts are in that directory. The report is generated from them; the model's own words appear only in the section headed Delivery, and are not the source of any fact in the others.

To inspect this record without executing anything:
- `aporia agent report <this-directory>` prints this report after verifying the journal.
- `aporia agent status <this-directory>` prints the session checkpoint.
- The workspace copy is `workspace/` inside the directory; `sandbox.json` lists every copied file with its digest.
