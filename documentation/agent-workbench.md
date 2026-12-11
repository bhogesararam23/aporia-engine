# The agent workbench — `aporia agent`

Status: **implemented; updated 2026-11-27.** This page describes what the application does today.
The contract it was built against is [iterative-agent-spec.md](iterative-agent-spec.md); the first
slice, `aporia investigate`, still works unchanged and is described in
[agent-workflow.md](agent-workflow.md).

## What it is

`aporia agent <project-dir>` opens a persistent investigation of a project and lets a person work
with it in a terminal:

```sh
aporia agent <project-dir> --objective TEXT --provider PROVIDER \
    [--model NAME] [--api-key-env VAR] [--ca-file FILE] [--workdir DIR] \
    [--allow-exec PROGRAM]... [--allow-write] [--private-home] \
    [--max-turns N] [--max-tool-calls N] [--timeout MS] [--provider-timeout MS] [--batch]

aporia agent list [--workdir DIR]
aporia agent resume <investigation-dir> --provider PROVIDER [--model NAME] \
    [--provider-timeout MS] [--batch]
aporia agent status <investigation-dir>
aporia agent export <investigation-dir> --out FILE [--yes] [--force]
aporia agent report <investigation-dir>
```

The agent inspects the project with real tools, proposes a plan grounded in what it read, and waits
for approval before anything runs. After approval it works in an isolated copy of the project:
it runs programs, runs the instrument, reads and compares results, keeps a backlog of the work it
found but did not do, and closes with a report.

`--provider` is `scripted:<transcript.json>` (a committed transcript: a test double, and the
offline demonstrations), `http://host:port/v1` (a local OpenAI-compatible endpoint), or
`https://host/v1` (the same shape over TLS). HTTP and HTTPS need `--model`. HTTPS also takes
`--api-key-env VAR` — the name of the environment variable holding the bearer key; the key itself
never appears on the command line, in the record, or in an error message — and `--ca-file FILE` to
add a root certificate (an enterprise CA, or a test server). Verification is never disabled.
HTTPS goes through an HTTP proxy when `https_proxy` / `HTTPS_PROXY` names one (`http://[user:pass@]host:port`):
the client opens a `CONNECT` tunnel and does the TLS handshake inside it, so the provider's certificate is still
verified end to end. `no_proxy` / `NO_PROXY` (comma-separated hosts, `.suffix` and `*`) is honoured and loopback
is never proxied. Proxy credentials travel only in `Proxy-Authorization`; the record names the proxy as
`host:port` and never carries them. A refused tunnel (for example `407`) is reported as the proxy's answer, not
the provider's, and is not retried; the single overall deadline covers the tunnel too.
`--batch` runs without asking: every approval inside the ceilings is granted automatically.
Without it, the session asks, and the approval prompt shows the plan's gaps, tasks and scope.

Exit statuses follow the existing list: `0` finished, `1` finished with a critical or high
finding, `2` usage, `3` the project or workspace is unusable, `5` the record failed its integrity
check, `10` the plan was refused, `11` provider failure, `12` budget exhausted (the record is
incomplete), `13` the record could not be written.

## The conversation

The session is a loop, and the person is part of it. Between turns the prompt accepts a message
or a command:

| command | what it shows |
|---|---|
| `/help` | the commands |
| `/status` | the status, the phase and the tools available now |
| `/plan` | the approved plan |
| `/gaps` | the gaps the investigation has found |
| `/tools` | the tools this session may use |
| `/experiments` | the improvement backlog, most valuable first |
| `/findings` | the findings recorded so far |
| `/changes` | the changes made in the workspace, with their before/after identities |
| `/cancel` | stop at the next opportunity |
| `/pause` | leave the session open; resume it later from its journal |
| `/quit` | leave; the record stays on disk |

Anything else is a message to the agent, added to the conversation and seen by the model on its
next turn.

## The tools

Every capability is a registered tool with a stable name, a typed argument schema, a risk class
and an execution limit. The model is offered the schemas of the tools the current scope permits,
and every call passes host validation before anything runs.

| group | tools |
|---|---|
| inspection | `list_files`, `search_files`, `search_text`, `read_file`, `read_file_range` |
| discovery | `inspect_project`, `inspect_dependencies`, `inspect_configuration`, `inspect_test_structure`, `inspect_experiment_files` |
| source | `source_git` — head, status, diff and log from the original project, with fixed read-only commands |
| execution | `run_command` — an approved program, by bare name, in the workspace, with a timeout, a minimal environment, bounded output and declared artefacts |
| instrument | `instrument_run` — the Trust Atlas, still a separate process with its archive contract |
| results | `read_results`, `compare_results` — a result file, and the differences between two of them |
| control | `propose_plan`, `revise_plan`, `record_finding`, `propose_experiment`, `update_experiment`, `update_task`, `finish` |
| export | `export_changeset` — prepares the workspace's net changes as a unified diff inside the record and asks permission to write it to a destination outside the sandbox; the write happens only after the recorded approval |

Read-only tools never ask for approval. `run_command` needs its program named in the approved
scope; the plan asks for that, and the person approves the plan.

## Permissions

The plan carries the scope it needs: the programs it may run, whether it may edit the workspace,
and its budgets. The command line sets the ceiling — `--allow-exec` names the programs that may
be asked for, `--allow-write` allows asking to edit — and an approval can grant less than the
ceiling, never more.

When a revision asks for more than was approved — a new program, write access, a larger budget, a
changed objective — the person is asked again. Nothing expands silently. Every decision is
recorded in the journal before it takes effect. Refusing one program's expansion does not end the
investigation: the agent continues inside the scope that is still approved. An approval can never
grant more than the command-line ceiling; an attempt is recorded and refused.

## Keeping the loop honest

- **Every tool call gets its result.** A denial that raises a permission question is still
  delivered to the model, so the transcript is one a provider can continue.
- **Approvals name their plan version.** With two proposals waiting, the decision approves the
  one it names, never "the first undecided".
- **A third identical failing call is refused.** The host counts exact (name, arguments) failures
  and tells the model to change its approach instead of burning the budget repeating itself.
- **The conversation is bounded; the record is not.** When tool outputs pass 256 KiB in total, the
  oldest are elided from the conversation with a notice; the journal keeps every byte. The rule is
  a pure function of the messages, so a resume reconstructs the same bounded transcript.
- **A nearly spent budget tells the model to converge.** With two turns or four calls left, the
  host says so once: record what is established, keep the rest in the backlog, finish.
- **A finished experiment must cite recorded evidence.** `update_experiment` refuses a
  completed/failed/inconclusive status whose result cites no recorded F, I or E id. An outcome
  without evidence is not an outcome.

## The record

The investigation lives in a directory under `--workdir` (default `.aporia/investigations`):

```
inv-1750000000/
  journal.jsonl        one hash-chained event per line: the model, the calls, the approvals, the results
  inspection.json      the facts the first scan produced
  sandbox.json         every file that was copied, with its digest
  session.json         the versioned checkpoint
  workspace/           the isolated copy the agent worked in
  report.md            the report, generated by the host from the record
  investigation.json   the same content, machine-readable
  manifest.json        written last: the outcome, the counts, the journal head
```

`aporia agent list` lists the sessions and their status; `aporia agent status <dir>` prints one
session's checkpoint; `aporia agent report <dir>` prints a finished investigation's report without
executing anything. It says what it verified (the journal chain, the manifest, and `report.md`, `investigation.json`,
`sandbox.json` and `inspection.json` each against the digest the manifest carries; a record written
before a file was covered says it is not verified for that file) and adds one cross-check line: whether the files the edit tools
changed still match the digests the journal recorded. That line is informational, not a verification;
see [limitations.md](limitations.md).

### Resume

The journal is authoritative; `session.json` is a derived summary written after every step. A
process that dies leaves either the previous checkpoint or a stray temporary file, never a
half-written one. `aporia agent resume <dir> --provider PROVIDER` replays the journal into the
conversation, the investigation state and the invocation ledger, and continues:

- a call recorded as **completed** is answered from the ledger, never run again;
- a call recorded as **started but never completed** is reported to the model as interrupted,
  never run again — the previous process may have run it halfway;
- a call **requested but never started** runs once, because it never ran;
- a pending approval survives and is asked again;
- a **finished** record is history, not work to resume, and a **broken chain** is a named refusal;
- a corrupt checkpoint is rebuilt from the journal, not trusted.

The resume appends a `session.resumed` event naming the interrupted calls, so the record says what
happened. The wall-clock budget starts fresh for the continuation; turn and call budgets count the
whole investigation.

### Export

`aporia agent export <dir> --out FILE` computes the workspace's net changes against the original
project as a unified diff, shows the files and the patch's digest, and writes only after the person
answers yes (`--yes` for scripts). The export is journalled (`changeset.exported`, `by: cli`), and a
finished record's manifest is refreshed so its integrity check still passes. The destination may
not be inside the source project or the workspace, an existing file is refused unless `--force` is
given, and a link is always refused: export never writes through one, because it could point back into
the source. Binary changes are named as not representable,
never silently dropped. The same lifecycle is available to the model through `export_changeset`,
which prepares the patch in the record and waits for a recorded `ChangesetExport` approval.

## The experiment backlog

Work the investigation identified but did not perform is kept as a backlog item: the question,
why it matters, the evidence behind it, the method, the variables, the data it needs, what would
count as success, the risk, the status, and — once it ran — the result and the follow-up. The
statuses are `proposed`, `approved`, `ready`, `running`, `completed`, `failed`, `inconclusive`,
`blocked` and `cancelled`.

The backlog is listed in a fixed order, each rule applied only to what the one before left tied:
unfinished before finished; the model's own priority label (`critical`, `high`, `recommended`,
`exploratory`); work that can start before work that cannot (marked `blocked`, or listing a `dependencies`
entry that is another unfinished experiment of the same backlog — a dependency that names nothing in the
backlog is prose and blocks nothing); more distinct cited evidence first; then the earlier id (`X2`
before `X10`). `estimated_cost` is free text and is not ranked on. Every key is read from the record, so
the same record always gives the same order; the priority label is still the model's claim and is
weighed first only because nothing else in the record says how much a finding matters.

An experiment without an available runner stays a **proposal**: it is never reported as a
completed experiment, and a failed one stays in the history.

## The sandbox, honestly

The workspace is a complete copy of the project, and the original is only read. Paths a tool names
are resolved inside the copy; a parent component, an absolute path or a link that points out is
refused. Commands run without a shell, from a chosen directory inside the copy, with a deadline, a
bounded output and an environment that starts empty: the child receives only the names the host
allows, and credential-shaped names are refused even when they are listed.

Every command the agent starts gets the same short list (`aporia_sandbox::minimal_environment()`: `PATH`,
`HOME`, `LANG`, `LC_ALL`, `TMPDIR`, `TEMP`, `TMP`, `SYSTEMROOT`, `COMSPEC`), including the first-slice
`investigate` commands and the instrument runs. `HOME` is on it on purpose: `cargo`/`rustup`, `npm`,
`pip` and `git` keep their configuration and caches there and fail without it. The consequence is worth
saying plainly: **an approved interpreter is arbitrary code execution as the user.** `--allow-exec
python` means "this program may run with your home directory and your `PATH` readable", not "run
Python on my project"; it can read `~/.ssh` or `~/.aws` if it is told to. The credential-name policy
(whole words such as `KEY`, `TOKEN`, `SECRET`, `PASSWORD`, `DSN`; well-known names such as
`DATABASE_URL`, `KUBECONFIG`, `PGPASSFILE`; the `GIT_CONFIG_*` family; vendor prefixes) keeps
credentials in *environment variables* out, but it is a name policy and cannot see a secret in a file.

`aporia agent --private-home` is the opt-in answer to that: every program the agent starts gets an empty
`HOME` (the directory `home/` inside the investigation record) instead of yours. A program the model
names cannot undo it, because the host sets `HOME` after the model's own `env` argument. It is opt-in
because the same empty home hides the configuration and caches that toolchains look for, so some
commands will fail for reasons that have nothing to do with the project; it is still not a jail, since
a program can read any file the user can by absolute path. The choice is written into `session.started`
(`"private_home"`; a record without the field means your own `HOME`), so `agent resume` keeps it
without being told again. Both the plan approval and the scope-expansion approval list the variable
names a program will inherit and say whether `HOME` is "yours" or "private". `investigate` has no such
option. On Windows programs find their configuration through `USERPROFILE`/`APPDATA`, which the
allowlist never passes, so the option changes nothing there that was not already true.

**Resource limits.** Every program the agent runs for the project (`exec` and the first slice's `exec`
tasks) is started through a launcher — the `aporia` binary's own hidden `__sandbox-launch` mode — that
sets kernel limits on itself with `setrlimit` and then becomes the command, so the limits bind each
process of the command from its first instruction and the timeout's process-group kill still reaches
it (the workspace forbids `unsafe`, which is why a launcher is used instead of setting limits between
`fork` and `exec`). The defaults are ceilings for a runaway, not budgets for a build: CPU time per
process equal to the timeout plus a second (`SIGXCPU`, then `SIGKILL`), memory of half of physical
memory and at most 16 GiB (Linux only, `RLIMIT_DATA`: macOS rejects `RLIMIT_AS` outright and does not enforce
`RLIMIT_DATA`, so it is not requested there), one written file of at most
4 GiB, and — on Linux — at most 1024 more tasks than the user already runs (`RLIMIT_NPROC`, a per-user
count, so it is measured against what is running when the command starts). They are fixed, not yet
options. Each `exec` result records its limits: what was requested, whether the launcher applied them, and
what is known not to be enforced. The journal keeps a result's text, so the text carries a `limits:` line (and a
failure's text carries `[limits: …]` when a limit was not applied or is what ended the command); the same
thing is in the result's structured `limits` field. If a limit cannot be applied the command still runs and the record says
`applied: false` with the reason; a limit is never reported as applied when it was not. Known gaps,
stated in the record where they apply: the kernel does not bind a superuser to the task limit; a limit the
platform cannot apply (memory off Linux, tasks where `/proc` cannot be read) is simply not in `requested`;
there are no limits on Windows (the launcher is Unix-only). A CPU or file-size stop is named in the failure (`the CPU-time limit set for this command`);
a memory or task stop appears as a failed allocation or `fork` inside the program and is not attributed.

What this is **not**: an operating-system jail. The timeout and the cancellation end the
child's whole process group (on Windows, its tree, best effort), so ordinary workers die with it; a
process that starts its own session or group is outside that and can outlive it. There is no network
isolation: a command can still use the network and read any file the user can. [limitations.md](limitations.md) says the same
things in full.

## The demonstrations

Three committed projects, materially different, each with a real defect its own tests do not catch:

- `software/examples/agent-demo/` — a Python numerical project: the integration rule closes the
  loop over its samples, so the error approaches `-0.5` instead of shrinking. The transcript drives
  inspect → propose → approve → measure → fix → measure again → backlog → close, and the test
  `agent_demo` in `aporia-cli` asserts the record contains the run, the approval, the finding, the
  change and the backlog.
- `software/examples/agent-demo-node/` — a Node.js data pipeline: the variance estimator divides by
  `n` while the project documents the sample (`n - 1`) estimator. The transcript drives the same
  workflow, runs the project's own tests inside the sandbox, and the test `agent_demo_node` asserts
  the before/after measurements are both in the record.
- `software/examples/agent-demo-rust/` — a Rust crate: `median` returns the upper middle reading for an even
  window while the crate documents the average of the two middle ones, and its tests only use odd windows.
  The program the agent runs is `cargo` itself (`cargo test`, then `cargo run --example check`, which
  measures `median_error`), inside the sandbox copy. The test `agent_demo_rust` starts the real `aporia`
  binary, not the command in-process, because the sandbox's resource limits are applied by that binary's own
  launcher: it asserts that a real `cargo` build and test ran under the default limits and that the journal
  says they were applied, plus the before (`median_error` 0.5) and after (0) measurements. It is skipped on
  Windows, where a native build does not link inside the sandbox (#118).

All three demonstrations are offline: the provider is a committed transcript, and no claim is made that
a live model was consulted. The adversarial suite (`agent_adversarial`) and the definition-of-done
chain (`agent_definition_of_done`) exercise interruption, resume, refusal, exhaustion, timeout,
rollback, credential canaries and the authorised export round-trip through the real binary.
