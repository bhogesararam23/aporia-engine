# The agent workbench: `aporia agent`

The full description of the session, the tools, the sandbox and the record, as they are today. If you have not used it
yet, begin with [getting started](getting-started.md); for one flag, see [the command line](cli.md).

- [What it is](#what-it-is) and [the conversation](#the-conversation)
- [The tools](#the-tools) and [permissions](#permissions)
- [What the host does when a model misbehaves](#what-the-host-does-when-a-model-misbehaves) and
  [how the loop is kept honest](#keeping-the-loop-honest)
- [The record](#the-record): [resume](#resume), [export](#export), [the backlog](#the-experiment-backlog)
- [The sandbox, honestly](#the-sandbox-honestly): [what a program sees](#what-a-program-sees-on-linux),
  [macOS](#macos-a-seatbelt-view), [Windows](#windows-an-appcontainer-inside-a-job-object),
  [permissions you can grant](#permissions-you-can-grant), [what is not enforced](#what-is-still-not-enforced)

The contract it was built against is [iterative-agent-spec.md](iterative-agent-spec.md); the first form, `aporia
investigate`, still works unchanged and is described in [agent-workflow.md](agent-workflow.md).

## What it is

`aporia agent <project-dir>` opens a persistent investigation of a project and lets a person work
with it in a terminal:

```sh
aporia agent <project-dir> --objective TEXT --provider PROVIDER \
    [--model NAME] [--api-key-env VAR] [--ca-file FILE] [--workdir DIR] \
    [--allow-exec PROGRAM]... [--allow-write] [--private-home] \
    [--allow-network | --ask-network | --allow-host HOST...] [--allow-degraded-sandbox] [--require-hardening] [--seccomp-profile denylist|allowlist] [--expose-ro DIR]... [--no-dependencies] \
    [--max-turns N] [--max-tool-calls N] [--timeout MS] [--provider-timeout MS] [--batch | --step]

aporia agent list
aporia agent report [RECORD]
aporia agent status [RECORD]
aporia agent diff [RECORD]
aporia agent export RECORD --out FILE [--yes] [--force]
aporia agent resume RECORD --provider PROVIDER [--model NAME] \
    [--provider-timeout MS] [--batch | --step]
```

RECORD is an id from `agent list`, a directory, or `latest`; `report`, `status` and `diff` take the newest
when none is given. Each of these takes `--workdir DIR`. `aporia doctor` checks the machine and the model
first, and `aporia demo` runs a scripted investigation without one.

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
When `--provider` is not given, `APORIA_PROVIDER`, `APORIA_MODEL` and `APORIA_API_KEY_ENV` (the *name* of the
variable that holds the key) are used. When it is given none of them is read, so that a key meant for one
endpoint cannot reach another.
`--batch` runs without asking: every approval inside the ceilings is granted automatically.
Without it, the session asks, and the approval prompt shows the plan's gaps, tasks and scope.

Exit statuses follow the existing list: `0` finished, `1` finished with a critical or high
finding, `2` usage, `3` the project or workspace is unusable, `5` the record failed its integrity
check, `10` the plan was refused, `11` provider failure, `12` budget exhausted (the record is
incomplete), `13` the record could not be written.

## The conversation

At a terminal the session goes on by itself and stops only for an approval. A line typed meanwhile is taken
before the next turn, so a slow model finishes its reply first. `--step` stops after every turn instead, and
so does a session whose input is a pipe: it reads one line per question, which is what scripts rely on.

At an approval, `y` approves and `n` refuses (refusing the plan ends the investigation). Anything longer sends a
plan back: that version is recorded as refused, the model is told what should change, and its next plan is asked
about in turn. An empty line or a slip is asked about again, a `/command` can be used first, what was typed before
the question appeared is a message and never its answer, and closing the terminal leaves the question for a
resume. From a pipe, anything but a yes is a refusal, the end of the input included.

What the model or the project wrote is printed as one line with control, bidirectional and zero-width characters
spelled out, so that a plan cannot add a line to the prompt or hide one.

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
| `/diff` | those changes, line by line |
| `/cancel` | end the investigation and write its report |
| `/pause` | leave the session open; resume it later from its journal |
| `/quit` | leave; the record stays open |

Anything else is a message to the agent, added to the conversation and seen by the model on its
next turn.

## What the host does when a model misbehaves

These come from running the agent against a real model ([live-model.md](live-model.md)), and each is a pure
function of the conversation, so a resume reaches the same verdict:

- **A path reported missing twice is refused** (the third attempt is not made), whatever else in the call
  differs; success clears the count. The first failure already says paths are relative to the workspace
  root and names the file that was probably meant.
- **Reading past the end of a file is an empty page** that says where the file ends, not an error.
- **Six turns of one tool and nothing else** earn a progress notice (use what it returned, use another
  tool, or propose the plan); **eight** take that tool out of the next request until the model makes a
  different call.
- **A reply that does not end is cut off.** Replies are read while they are written. One that repeats itself (4 KiB
  of which 98% occurred before in it, numbers aside) is stopped by closing the connection, and so is one of more than
  a MiB. What was cut off is not run, the journal keeps what came, and the model is told once to take smaller steps.
  A server that cannot stream is asked for the whole reply instead, and then nothing can be seen before it ends.
- **An unknown field** in a tool's arguments is refused with the list of fields the object takes.
- **An exact call that already failed twice** is refused (older than the rest).
- The objective prompt does not give the model the project's location on the host: the project is a copy in
  the workspace and file names are relative to its root.
- `--context-limit-kb N` (8 to 4096; default 256) bounds the conversation for a model with a small window;
  it is recorded in `session.started` when set and a resume reads it back. When it is passed, the oldest tool
  output is shortened first and then the long arguments of old calls. It need not be exact: when the server answers
  that a request does not fit, the host shortens the conversation further and sends it again.

## The tools

Every capability is a registered tool with a stable name, a typed argument schema, a risk class
and an execution limit. The model is offered the schemas of the tools the current scope permits,
and every call passes host validation before anything runs.

| group | tools |
|---|---|
| inspection | `list_files`, `search_files`, `search_text`, `read_file`, `read_file_range` |
| discovery | `inspect_project`, `inspect_dependencies`, `inspect_configuration`, `inspect_test_structure`, `inspect_experiment_files` |
| source | `source_git` — head, status, diff and log from the original project, with fixed read-only commands |
| change | `write_file`, `edit_file`, `delete_file`, `revert_file` — in the workspace copy only, and only when the approved scope allows writing |
| execution | `run_command` — an approved program, by bare name, in the workspace, with a timeout, a minimal environment, bounded output and declared artefacts |
| other inputs | `try_inputs` — the original and the changed version of a Python function on a thousand inputs made from an example, [below](#what-else-a-change-alters) |
| instrument | `instrument_run` — the Trust Atlas, still a separate process with its archive contract; `prove_model` — [decides a model's rules for every input](instrument.md#proofs-instead-of-samples), and counts as passed only when all are proven |
| proofs in Lean | `check_proof` — builds a module of a Lean project and says [what a theorem rests on](#proofs-in-lean); `find_theorem` — looks in the project's packages, Mathlib for example, whether it is known already |
| results | `read_results`, `compare_results` — a result file, and the differences between two of them |
| control | `propose_plan`, `revise_plan`, `record_finding`, `propose_experiment`, `update_experiment`, `update_task`, `finish` |
| export | `export_changeset` — prepares the workspace's net changes as a unified diff inside the record and asks permission to write it to a destination outside the sandbox; the write happens only after the recorded approval |

Read-only tools never ask for approval. `run_command` and `try_inputs` need their program named in the approved
scope; the plan asks for that, and the person approves the plan.

## Proofs in Lean

A project in [Lean](https://lean-lang.org) that builds is taken for a proof. It builds as well when a lemma is admitted with
`sorry`, when a new axiom says what should be shown, when a calculation is believed to the compiler, and when the statement was
made weaker on the way. `check_proof` builds the module, asks Lean about one theorem, asks the same about the original
files, and puts what is wrong first:

```text
double_le: THE STATEMENT WAS CHANGED. In the original files it is: double_le (n : Nat) : n ≤ double n
statement: double_le (n : Nat) : n ≤ n + n + 1
axioms: propext, Quot.sound
```

- **It passes only** for a complete proof whose statement, and every definition of the project under it, is that of the
  original files. It rests on `propext`, `Classical.choice` and `Quot.sound` at the most, which are Lean's own.
- **A new theorem** is called new: nobody has approved its statement yet.
- **What it cannot see:** whether the statement says what was meant. For models, `aporia examine` helps with that. And it
  believes what Lean has built; a module that tampers with Lean itself while it is compiled is not found out.

`find_theorem` asks whether it is known already. By words it searches the sources of the packages that Lake has fetched,
and Lean confirms each name before it is said. By the statement it asks Lean's `exact?`. Nothing leaves the computer,
because a question can say what somebody is working on. In CI it is asked for twenty things that Mathlib has, and finds 19.

Both need `lake` in the approved scope. The packages in `.lake/packages` are readable in the box and not copied, so fetch them
before (`lake exe cache get`). Both are tested with the real Lean on Linux; on Windows the packages are not linked into the
box, so they work only for projects without any.

## What else a change alters

A model tries what it thinks of. In the [field trial](field-trial.md) two of six repairs changed results that had been
right, and the report called both a success. `try_inputs` makes the inputs that nobody thought of. The model names a Python
function and a few calls of it; the host makes a thousand inputs like these, calls the original and the changed function
with each, and says what differs. The answer goes to the model, to the screen and into the report.

This is what it says about the repair of live run 32, which the model had called a success. `.851` seconds were read as
851 microseconds, and that was to be put right:

```text
`isoparse` in `boltons/timeutils.py`: 240 of 1000 inputs made from one example give another result than with the original files, in 13 ways
- 29 times another value near an example that gives the same as before, for example isoparse('2020-01-02T03:04:05.000052'):
  `datetime.datetime(2020, 1, 2, 3, 4, 5, 52)` before, `datetime.datetime(2020, 1, 2, 3, 4, 5, 520000)` now
```

- **It does not judge.** A right repair changes results as well. The differences are grouped by what happened (longer, an
  error, another order, ...) and by the lines that ran, and one input of each of the first five kinds is shown.
- **What comes first.** A result can only have been broken where there was one, so errors that became other errors come
  last. And near an example that still gives the same, nothing was meant to change, so what changed there comes first.
  That is why a good example is one that was *right* before.
- **When nothing differs** it says what that is worth: fewer than 0.3% of inputs like these do, and inputs of a kind no example
  has were not tried. When Python files were changed and nobody tried, the report says so.
- **In the box, and read-only.** The function may do anything with a name that was made up, so both versions run in the
  full sandbox, without a network, and cannot write to the project's files. Where the sandbox cannot be built, nothing is tried.
- **What counts as the same:** the result, the kind of error, the arguments afterwards and what was printed. An input for
  which a version does not agree with itself, or takes longer than a quarter of a second, is left out and counted.

It finds [44 of 59 defects](../software/research/change-sweep/README.md#the-driver-that-was-built) that one documented example
does not show. It does not find what needs an input unlike all examples, cannot make objects, files or arrays, and does not
know other languages yet (#230).

## What the model read

Agents that are told to read everything often do not, and their reports do not say so. Here the host counts. The report has
a section with each file the model opened and how many of its lines it was shown, and a file that was changed without being
read to the end comes first, also on the screen:

```text
changed without reading all of it:
- `long.py`: changed, and the model read 10 of 200 lines
```

That is no reproach. Ten lines of a long file can be enough, and only a person can say whether they were. What a search, a
command or an edit showed of a file is not counted, and line numbers are those at the time of the read.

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
  oldest are elided from the conversation with a notice; the journal keeps every byte. Room is made in steps of a
  quarter of the limit, so that a server with a prompt cache does not read everything again on each turn. The rule is
  a pure function of the messages, so a resume reconstructs the same bounded transcript.
- **A change is held against the original files.** After the agent changed a file of the project, the host runs
  each command a second time on a copy that has the original files, and tells the model, and you in the report,
  what differs:

  ```
  with the original files: the output differs (`-` original, `+` now); make sure that you want every difference
  - 1.09 seconds
  + 1.1 seconds
  ```

  It also says when nothing differs, because such a run shows no effect of the change, and when the command ended
  in another way before, which is how a test shows that it covers the defect. A model in the
  [field trial](field-trial.md) printed that `1.1` itself and called it correct. Shown such a difference, it explained
  it away, so read the list in the report yourself.

  This is done only where a second run can have no effect outside: in the full box, without a network. A command that
  took over 20 seconds, or a project over 10,000 files or 128 MB, is not compared, and neither is output that changes
  from run to run. `--no-comparison` leaves it out.
- **A change is held against the project's own documentation.** When an edit touches a name that the documentation has
  something to say about, the answer to the edit quotes it, and so does the report:

  ```
  README.md:210, on `maxDecimalPoints`:
  > Integer that defines the maximum number of decimal points to show, if relevant. ...
  > This does not round any numbers. See the `round` option.
  ```

  Looked at are Markdown, reStructuredText and AsciiDoc files and a plain `README`, and not changelogs or licences. A name
  is one that cannot be an ordinary word, such as an option, or the function around the change. At most three passages
  are quoted for an edit, and each only once in a session. Comments and docstrings are not searched: the model reads
  those with the code. The quote is there for you as much as for the model: a real one read it, disagreed and kept its
  change.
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
  originals/           the project's version of each file the agent changed, named by its digest
  before/              while the session is open: a copy with the original files, to run commands on for comparison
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

`aporia agent export <dir> --out FILE` computes the workspace's net changes against the files the investigation
copied, as a unified diff, shows the files and the patch's digest, and writes only after the person
answers yes (`--yes` for scripts). The export is journalled (`changeset.exported`, `by: cli`), and a
finished record's manifest is refreshed so its integrity check still passes. The destination may
not be inside the source project or the workspace, an existing file is refused unless `--force` is
given, and a link is always refused: export never writes through one, because it could point back into
the source. What you changed in the project since is not part of the patch: the originals come from the record
(`originals/`), a changed file is named, and `git apply` refuses the patch if the two do not fit. A record from
before originals were kept uses the project's file while it still has the digest `sandbox.json` lists, and is
refused by name (status `3`) when it does not. Binary changes are named as not representable,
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

Two different things are called "the sandbox" in this project, and they must not be confused.

**The workspace copy** is path containment. The project is copied into the investigation record and the
original is only read. Paths a *tool* names are resolved inside the copy; a parent component, an absolute
path or a link that points out is refused. That governs what the host itself does for the model. It says
nothing about what a program the model started can do, and **a copy is not security isolation**.

**The execution view** is what confines the programs. It is enforced by the kernel, not requested of the
program, and it exists on **Linux** (namespaces, Landlock, seccomp, optionally a cgroup) and **macOS**
(a Seatbelt profile). On **Windows** it is an AppContainer (granted only the exposed paths, no network
capability, probed from inside) in a job object that bounds and ends the process tree; where the container
cannot be built, or a toolchain is not exposed, the view is refused unless `--allow-degraded-sandbox` is given. Every command's record says, per protection, whether it was
**enforced**, **unsupported**, **degraded** or **refused** (next section).

### Four words, used the same way everywhere

Each protection a command is meant to have is reported on its own, in the result and in the journal
(`isolation.protections`, an array of `{name, state, detail}`), in exactly one of four states:

| state | means |
|---|---|
| `enforced` | the launcher applied it **and the command's own process measured the effect** from inside (a failed read of a file it must not see, a rejected syscall, a membership file that names the cgroup). Nothing is `enforced` because it was asked for |
| `unsupported` | this kernel or platform does not have the mechanism (Landlock on a kernel without it, a cgroup that is not delegated). The view around it still holds, and the record says what is missing; `--require-hardening` turns the absence into a refusal |
| `degraded` | the person passed `--allow-degraded-sandbox` and the command ran **without the view at all**; every protection says so, with the reason the view could not be built |
| `refused` | the view could not be built (or a layer that is present failed to apply) and the command **was not run** |

A protection that cannot be proven is never reported as `enforced`, and a mechanism that is a denylist is
never described as a sandbox: the whole report is described as `protections: N enforced, …`.

### What a program sees on Linux

Every program the agent starts for the project (`run_command`, the `instrument_run`, `prove_model`, `check_proof` and `find_theorem` tools and the first
slice's tasks) and the `git` commands the host runs on your source are started through the launcher (the
`aporia` binary's own hidden `__sandbox-launch` mode), which builds a private view with unprivileged
user, mount, PID, IPC, UTS and (unless granted) network namespaces, from `forbid(unsafe_code)` code
(`rustix`'s safe wrappers; no `unshare`, `bwrap` or other helper binary). The two kernel layers applied
last, a Landlock ruleset and a seccomp filter, need raw system calls and live in `aporia-hardening`, the
one crate in the workspace that may use `unsafe`:

| | what the program has |
|---|---|
| root | a fresh `tmpfs` that is then mounted read-only; nothing of the host's tree is in it unless exposed below |
| workspace | the investigation's copy, **writable**, at its own absolute path |
| system and toolchain | `/usr`, `/bin`, `/sbin`, `/lib*`, plus the directories `PATH` names outside them and `RUSTUP_HOME`, **read-only** |
| `HOME` | `/home/aporia`, a private directory that is the record's `home/`: it persists across the session's commands and is not yours |
| `/tmp`, `TMPDIR` | a private `tmpfs`, 256 MiB, gone when the command ends |
| `/dev` | `null`, `zero`, `full`, `random`, `urandom`, `/dev/fd` and the standard descriptors, a private `/dev/shm`; no devices |
| `/etc` | only `passwd`, `group`, `nsswitch.conf`, `localtime`, the dynamic-linker cache and the CA bundle (and `resolv.conf`/`hosts` when the network is granted) |
| `/proc` | the new PID namespace's: the program sees itself, what it starts and process 1, and no host process; **read-only** (Landlock) |
| process 1 | the launcher, which waits for the program and passes on its status or signal. It is confined like the program, and the kernel refuses the program its memory, environment and open files |
| network | **none** (a network namespace with only loopback up) unless the session was started with `--allow-network` (the host's whole network) or `--allow-host` (named hosts only, below) |
| privilege | every capability dropped (bounding, ambient, effective, permitted), `no_new_privs` set |
| file access | a Landlock ruleset with the same paths the mounts expose and the same access; the directories above them can be walked through, not listed. Where the kernel has ABI 6, abstract Unix sockets and signals outside the program's own domain are out of reach, and the report says which ABI was in force |
| system calls | by default a seccomp **denylist**: mounting and the new mount API, `setns`, nested user namespaces (`unshare` and `clone` with `CLONE_NEWUSER`; `clone3` answers `ENOSYS`), `bpf`, `perf_event_open`, `userfaultfd`, `io_uring`, keyrings, module loading, `kexec`, cross-process memory access, clock and hostname changes. With `--seccomp-profile allowlist` a default-deny filter of 215 calls (251 on x86-64) that answers `ENOSYS` to anything else. A foreign or x32 ABI kills the process in both |
| descriptors | every descriptor the host left open above 2 is closed before the launcher does anything else; the program's own count is measured (`inherited_descriptors=0`) because an inherited descriptor is a capability that a path check does not see |
| process tree | where a cgroup v2 subtree is delegated to the user: a private cgroup with `memory.max`, `memory.swap.max`, `pids.max` and `memory.oom.group`, joined before the view is built, read back, and killed through `cgroup.kill` when the command ends. Otherwise `unsupported`, with the reason |

Nothing else of the machine is in the view: not `~/.ssh`, `~/.aws`, `~/.cargo`, other projects, the
investigation records, the source project, `/root`, `/var`, `/run` or host sockets. `CARGO_HOME` is never
exposed because it holds registry credentials; `cargo` runs with a private one. The view refuses to be built over the filesystem root, your home directory itself, or a
credential directory (`.ssh`, `.aws`, `.gnupg`, `.kube`, `.docker`, `.netrc`, `.npmrc`, `.pypirc`,
`.git-credentials`, `.azure`, `gcloud`, `.gh`, `.password-store`, `.config/gh`, `.cargo/credentials*`):
`--expose-ro` on one of those is a usage error at the command line, before anything starts.

#### What is installed for the project

A project is measured with its own dependencies, not with whatever this machine has. At the start the host
looks for what you have already installed, says what it found, says it again with the plan approval, and
downloads nothing. It does this only when you allowed at least one program:

| Found | What a program gets |
|---|---|
| a Python environment: the one your shell activated, else `.venv`, `venv` or `env` in the project, else the only one in it | the environment read-only, first on `PATH`. Packages installed from the project itself (`pip install -e .`) are imported from the **workspace**, through `PYTHONPATH`, so a change the agent makes is what gets tested |
| `node_modules` | a copy in the workspace, made when a plan that runs programs is approved. Programs may write to it. It is removed when the investigation ends and copied again on resume |
| a `Cargo.toml`, and crates already downloaded | the `cache` and `index` of the cargo registry, read-only, and `CARGO_NET_OFFLINE` when there is no network. Not the rest of `CARGO_HOME` |
| a `go.mod`, and modules already downloaded | Go's download cache, read-only, as its `GOPROXY` |
| `node`, `python` and others from a version manager in your home directory | the installation that is on your `PATH`, read-only |

The project may be somebody else's, so its files do not decide what becomes readable: a `node_modules` that is a
link out of the project is not copied, and the interpreter an environment names is exposed only when it is one.
An environment inside the project does decide which `python` runs, because its programs come first on `PATH`.

If the project names dependencies and nothing is installed, the session says so and goes on; install them
first, the way you normally would. `--no-dependencies` turns all of this off except the last row, for a
project whose environment you do not want a program to read. For anything else, `--expose-ro DIR`.

The `instrument` role gets the workspace and the `aporia` binary only, and never the network. The
`git` role gets the source read-only and never the network, because `git` executes configuration the
project controls.

### Measured, not assumed

The last thing the launcher does, still as root of the new namespaces and before the program's first
instruction, is **look at itself**: it reads `/proc` and checks that it is process 1, holds no capability,
has `no_new_privs`, sees a read-only root, and (when denied) has no network interface but `lo`. If any
check fails it exits 125 with a message and the program is never started. What it saw is written to a file
the program cannot see and attached to the result: `isolation: isolation enforced (private root; network
denied; 28 mounts; no new privileges)`. The structured result carries every measured fact and a
`not_enforced` list (below). The text is in the journal, so a reader of the record sees the level of every
command and never has to trust that it was asked for.

### What happens when the view cannot be built

There are exactly two behaviours, and no third:

- **Default (`Enforce`): the program is not run.** The result is `launch_failed`, the level is `REFUSED`,
  and the reason is stated. This is what a platform without a view, a Windows toolchain that is not exposed, a Linux
  kernel without unprivileged user namespaces, a host that restricts them (Ubuntu 24.04's AppArmor
  profile does by default), and a macOS whose `sandbox-exec` rejects the profile all get.
- **`--allow-degraded-sandbox`: the person asked for it, in writing, on the command line.** The program
  then runs with resource limits only, exactly as before this feature, and **every result is labelled
  `DEGRADED`** with the reason. The choice is written into `session.started` and kept by `resume`.

A record written before this feature (no `isolation` field) resumes under the strict default.

### Permissions you can grant

- `--ask-network` lets a *plan* ask for the network, and a person decide: either the host's whole network
  (`scope.allow_network: true`) or, narrower and preferred, only the hosts it names
  (`scope.network_hosts: ["crates.io", "*.crates.io"]`, the grammar of `--allow-host`; the two cannot be
  asked together, and a rule the grammar refuses is sent back to the model with the reason). The approval
  prompt prints "NETWORK to only these hosts for those programs: ..."; a revision that adds a host the
  approved list does not already cover (a wildcard covers what is under it, not its apex) is a scope
  expansion and is put to the person again, and giving one back never is. The rest below is about the
  whole-network form.
- The whole-network form of `--ask-network`: a *plan* asks for the host's network, and a person decides. It is a ceiling, not a
  grant: nothing reaches the network unless the plan's `scope.allow_network` is true **and** the plan is
  approved (the approval prompt then says "HOST NETWORK for those programs: asked for"). A plan that does
  not ask, or a session that was not started with the flag (a plan that asks then is refused, naming
  the flag), gets none. A revision that newly asks is a scope expansion and is put to the person again;
  giving it back never needs asking. The flag is for `agent`; `investigate` has no approved scope to read
  the request from and refuses it, and it excludes `--allow-network`. The grant is still the host's whole
  network for every program of the plan, with the consequences listed next: what it adds is that the
  decision is made per plan, in the open, instead of by a flag at the start.
- `--allow-host HOST` (repeatable) gives *project programs* only the hosts named, and nothing else
  ("this build may fetch from `crates.io` and nowhere else"). A rule is `host`, `*.host` (subdomains, not
  the apex) or either with `:port` (default 443), or an IPv4 address; `localhost`, a bare label, an IPv6
  literal and an empty list are usage errors. `@rust`, `@python`, `@node` and `@go` stand for the hosts of that
  toolchain's default registry (`index.crates.io` and `static.crates.io`; `pypi.org` and `files.pythonhosted.org`;
  `registry.npmjs.org`; `proxy.golang.org` and `sum.golang.org`): each was measured with the real toolchain
  fetching a real package from inside the view (`aporia-cli/tests/real_network.rs`, by hand, it needs the
  internet), succeeding with exactly those hosts and failing, with the report naming the host, when any one
  was left out. They name public registries only: a git dependency, a private registry or a mirror needs its
  own host. The record and the report hold the hosts, not the preset's name. It excludes `--allow-network` and `--ask-network`. **How it is
  enforced (Linux):** the view keeps its empty network namespace, and the one way out is
  `127.0.0.1:3128` inside it, which the launcher relays to a Unix socket where the host runs a `CONNECT`
  proxy. The proxy judges the *name* in the request against the list before anything is looked up, resolves
  it itself (the program has no resolver and no route, so a program that ignores `HTTPS_PROXY` has no
  network at all), and refuses an address that is not on the public internet (loopback, private ranges,
  link-local including the cloud metadata address, and the IPv6 forms that embed them) unless
  `--allow-private-addresses` is given and the report says so. Where the host itself reaches the internet
  through an `http://` proxy (`HTTPS_PROXY`), the filter's proxy goes through it, with its credentials held in
  the host process only; the upstream then resolves the names, which the report states. Every result
  names the rules and counts the connections allowed and denied; the denied hosts are listed.
  **Programs that take their proxy from their own configuration** are pointed at it by their own variables as
  well (`npm_config_proxy`, `npm_config_https_proxy`, `CARGO_HTTP_PROXY`, `PIP_PROXY`), because a global `npmrc`
  that names another proxy outranks `HTTPS_PROXY` (found with `npm view`); `NO_PROXY` is a name no host has,
  not empty, because npm reads an empty entry as every host. A tool configured through a file the view can
  read and no variable (a project `.npmrc`, a `.cargo/config.toml` with `http.proxy`) still follows its file
  and, if that names another proxy, has no network. A command that fails because the list refused a host says
  which, in the failure the model reads.
  **What it does not do:** it does not look inside the tunnel (an allowed host receives whatever the program
  can read, and a host that relays for others is a way out), it serves `CONNECT` only (a plain-HTTP request
  is refused), it is never degraded: where it cannot be enforced the program is refused even under `--allow-degraded-sandbox`, because a degraded run has the host's whole network; and it exists on Linux and macOS only (on macOS the profile's one network rule is a loopback port that any
  process of the host can reach, judged by the same list): on Windows a program that asks for it is refused
  with that reason, not run with more network.
- `--allow-network` gives *project programs* the host's network. It is all or nothing for the session
  (it is not per command or per host), it is recorded in `session.started`, the plan approval says so, and
  the model cannot widen it. With a network the program can send anything it can read to anywhere, and
  because the network namespace is then shared, it can also reach services listening on loopback of the
  host, and, on a kernel whose Landlock is older than ABI 6, abstract Unix sockets of the host (from ABI 6
  the ruleset refuses them, and the report records which case applied). The instrument and `git` roles never receive it.
- `--expose-ro DIR` makes one more directory readable at its own path (a dependency cache). It is
  canonicalised and checked against the credential list above.
- `--allow-degraded-sandbox` as described.
- `--private-home` is implied by an enforced view (`HOME` is already private); it only matters in
  degraded mode.

### What is still not enforced

The record says this too (`not_enforced`), because a claim of isolation that omits its limits is a
false one:

- **The kernel is shared.** The default filter is a denylist: it refuses the calls above and allows
  every call it does not name, among them `ptrace` and the whole socket interface, so a kernel
  vulnerability reachable through any of those is still an escape. `--seccomp-profile allowlist` is the
  stricter profile (see below); even it narrows the kernel's surface and does not remove the sharing.
  User namespaces are themselves a recurring source of kernel bugs, which is why some hosts disable
  them, and both filters block a command from creating a further one.
- **Both kernel layers depend on the kernel having them.** Landlock needs Linux 5.13 and a kernel built
  with it (its ABI, 1 to 7 at the time of writing, decides which rights are enforced: abstract-socket and
  signal scoping need ABI 6); the seccomp filter is written for x86-64 and aarch64. Where one is absent
  the report says `unsupported: <why>` and lists it here, and the command still runs, because the view
  around it is still enforced; `IsolationPolicy::require_hardening()` makes the absence a refusal. A layer
  that is present and fails to apply is always a refusal.
- **Landlock does not filter the network.** Network rights (ABI 4) are not handled: loopback inside the view
  and the host's network when it is granted are decided by the namespace, not by Landlock.
- **Exposed paths are readable.** The system and toolchain directories and anything in `--expose-ro` can
  be read, and a toolchain directory on `PATH` that happens to hold a secret exposes it. The workspace is
  writable and the private home persists, so a program can leave anything there for the next command.
- **Limits are per process unless a cgroup is delegated.** The `setrlimit` limits below bind each
  process; a program that forks many can use many times its CPU and memory allowance. Where a cgroup v2
  subtree is delegated to the user the memory and task limits bind the whole tree (see below); CPU time
  is still per process, because a cgroup's CPU control is a share, not a ceiling the way `RLIMIT_CPU` is.
- **The granted network is the host's network**, not a filtered one.
- **It is not a virtual machine.** Timing, CPU-cache and other side channels of a shared machine are out
  of scope.
- **The Windows view is an AppContainer, first slice.** It denies reads and writes outside the exposures,
  the real profile directory and all network (loopback included) as measured from inside before each
  command; it is a boundary of access lists on a shared kernel, with no system-call filter and no private
  root. The container is built only in the strict mode: with `--allow-degraded-sandbox` a Windows command
  runs unboxed (and says why), because `cargo` was measured to fail inside it. See "Windows" below.
- **The macOS view is a profile, not a namespace.** Seatbelt (`sandbox-exec`, which Apple has marked
  deprecated for years and still ships) denies by default and allows the paths and the network the policy
  names, and the launcher probes it before the command runs. A profile cannot give the program a private
  PID space, `/tmp` or root: it sees the host's processes and the host's paths that the profile allows.

`documentation/limitations.md` repeats this in its own words; `software/crates/aporia-sandbox/tests/isolation.rs`
is the suite that attacks each row of the table and each item above from inside a running view.

### Files that hold credentials

What a tool reads is sent to the model. So a file that holds credentials does not come into the copy:

- `.env`, `.env.local`, `prod.env` and the like, but not `.env.example`, `.sample`, `.template`
- `id_rsa` and its siblings, key stores (`.p12`, `.pfx`, `.jks`), and a `.pem` or `.key` with a private key inside
- `.netrc`, `.pgpass`, `.git-credentials`, `.pypirc`, an `.npmrc` with a token inside, a JSON file with a `private_key` or
  a `client_secret`
- `credentials` in `.aws`, `config.json` in `.docker`, `config` in `.kube`

Each is named at the start and in the report, with the reason. A link to one is left out as well. The file tools refuse to
read or to write such a file, and a search passes over it, also when a program of the session made it.

A project that does not run without its `.env` gets it with `--include-file .env`. Its programs can then use it, and no tool
shows it. A program that prints it does, because what a program prints is what the model reads.

This is a list of names and not a search for secrets. [What it does not see](limitations.md) is on the list of limits.

### What a project keeps to itself

A project knows better than any list of names what a model must not see. It says so in a file `.aporiaignore` in its root:

```text
# who is ill
patients.csv
*.sql.gz
raw/
config/customer-*.toml
```

A line without another `/` is a name at any depth; any other line is a path from the root. `*` stands for any part of a
name, a `/` at the end means a directory with all that is in it, and capitals do not matter. What a line names is not copied,
not inspected, and not read, searched or written by any tool. It is named at the start and in the report.

- **A line that finds nothing is mentioned**, because a mistyped name there is a leak.
- **A line that is not understood stops the session** before anything is read. `!`, `**` and `\` mean something in `.gitignore`
  and nothing here. `.gitignore` itself is not read: what Git ignores is often what a program needs.
- **`--include-file patients.csv`** puts one file into the copy for the programs. No tool shows it, and a program that prints it does.
- The names of these files are not secret. The model can see them in the output of Git.

### The environment

Every command the agent starts also gets the same short environment list
(`aporia_sandbox::minimal_environment()`: `PATH`, `HOME`, `LANG`, `LC_ALL`, `TMPDIR`, `TEMP`, `TMP`,
`SYSTEMROOT`, `COMSPEC`, plus `ProgramData` on Windows), including the first-slice `investigate` commands
and the instrument runs; credential-shaped names (whole words such as `KEY`, `TOKEN`, `SECRET`, `PASSWORD`,
`DSN`; well-known names such as `DATABASE_URL`, `KUBECONFIG`, `PGPASSFILE`; the `GIT_CONFIG_*` family;
vendor prefixes) are refused even when listed. That is a name policy and cannot see a secret in a file.
Under an enforced view `HOME` is the private directory, so the policy matters mostly for variables.

`ProgramData` is on the Windows list because it was measured to be needed (#118): `rustc` finds the MSVC
linker through Visual Studio's instance registry under `%ProgramData%`, and without it a machine with Git
for Windows runs Git's `link` instead of `link.exe`. It names a machine-wide directory; `USERPROFILE`,
`APPDATA` and the Visual Studio and SDK variables stay out, and the test suite pins that.

`aporia agent --private-home` is the opt-in for *degraded* mode: every program gets an empty `HOME` (the
directory `home/` inside the record) instead of yours. The host sets `HOME` after the model's own `env`
argument, so a program cannot undo it. It is not a jail; the choice is written into `session.started`
(`"private_home"`) and `resume` keeps it. Both approvals list the variable names a program inherits and
say whether `HOME` is "yours" or "private", and the plan approval states the isolation of the session.

### Resource limits

Every program the agent runs for the project is started through the same launcher, which sets kernel
limits on itself with `setrlimit` and then becomes the command, so the limits bind each process of the
command from its first instruction and the timeout's process-group kill still reaches it. The defaults are
ceilings for a runaway, not budgets for a build: CPU time per process of a second more than the timeout, times the number of cores
(`SIGXCPU`, then `SIGKILL`), memory of half of physical memory and at most 16 GiB (Linux only,
`RLIMIT_DATA`: macOS rejects `RLIMIT_AS` outright and does not enforce `RLIMIT_DATA`, so it is not
requested there), one written file of at most 4 GiB, and on Linux at most 1024 more tasks than the user
already runs (`RLIMIT_NPROC`, a per-user count measured when the command starts). They are fixed, not yet
options. Each `exec` result records its limits: what was requested, whether the launcher applied them, and
what is known not to be enforced. The journal keeps a result's text, so the text carries a `limits:` line
(and a failure's carries `[limits: …]` when a limit was not applied or is what ended the command). If a
limit cannot be applied the command still runs and the record says `applied: false` with the reason; a
limit is never reported as applied when it was not. Known gaps: the kernel does not bind a superuser to the
task limit; a limit the platform cannot apply (memory off Linux, tasks where `/proc` cannot be read) is not
in `requested`; on Windows there are no per-process limits and the job object's three (below) stand in. A CPU or file-size stop is
named in the failure; a memory or task stop appears as a failed allocation or `fork` inside the program
and is not attributed.

Under an enforced view the timeout also ends the program's whole PID namespace: when the launcher's
parent dies, process 1 of the namespace is killed by the kernel and every process in it with it, so a
worker that started its own session or group no longer outlives the command (it did before the view
existed). On macOS and when degraded on Unix the timeout ends the process group; a worker that
started a session of its own is outside it, which is a stated limit of those views. On Windows the
command is always in a job object (below), so the whole tree ends.

### The system-call filter: a denylist, and an allowlist measured from real toolchains

`--seccomp-profile denylist` (the default) keeps working with anything a program might already do. 
`--seccomp-profile allowlist` is a default-deny filter. Its table was **measured, not guessed**:
`strace -f` of `cargo build` and `cargo test`, `rustc`, `node` (including `--test`), `python3`, `git` and
`cc` produced `tests/measured_syscalls.txt` in `aporia-hardening`, and a test fails if a measured call is
missing from the table or if a call the table lists is one the denylist already forbids. A call outside the
table answers `ENOSYS`, so a program that probes for a newer one (`clone3`, `io_uring_setup`, …) falls
back as it would on an old kernel, instead of being killed. The table has 215 calls on aarch64 and 251
on x86-64 (36 legacy calls that aarch64 never had), and the three demonstrations (Python, Node.js and a
Rust crate) run to completion under it in CI on x86-64 and on aarch64. (The `strace` measurement was made on
x86-64; on aarch64 the same workflows are run under the filter and pass, but nothing was traced there.) Its cost is measured too: a trivial call goes from 82 ns
unfiltered to about 100 ns under either filter on the machine the test ran on. It is a measurement of
what the toolchains this project uses call, not a proof that no other program will; a program that needs
a call outside it fails with `ENOSYS`, and the answer is to say so, not to widen it silently.

The filter checks `AUDIT_ARCH` first. x86-64 and aarch64 are supported; **x32 is killed**; any other
architecture is refused (`unsupported: …`) rather than given a table written for another one.

### A cgroup for the whole tree (Linux)

`setrlimit` binds a process; a build that forks many compilers is a tree. Where the launcher can create
a cgroup v2 (the user has a delegated subtree: `systemd --user` with `Delegate=yes`, a container
runtime, or the CI step this repository uses) it creates one per command, sets `memory.max` and `pids.max` (and asks for
`memory.swap.max=0` and `memory.oom.group=1`), moves the launcher into it **before** it
creates any namespace (so no descendant can be outside it), reads the limits back, and kills the whole
subtree with `cgroup.kill` when the command ends. The report says `cgroup_status=enforced` only when the
program, from inside, reads its own `/proc/self/cgroup` and finds the cgroup. Otherwise
`unsupported: <why>` (no cgroup v2, controllers not delegated, a "no internal processes" refusal) and
the `setrlimit` limits are what bind. The kernel's `memory.events` (`oom_kill`) and `pids.events`
(`max`) counters are read back and put in the record (`cgroup_oom_kills`, `cgroup_pids_limit_hits`), so
a reader can see that a limit was reached, which a bare `setrlimit` does not tell anyone. Swap and group-kill
are requested best effort; a kernel that refuses either leaves the other limits in force.

### macOS: a Seatbelt view

On macOS the launcher builds a profile (`(version 1) (deny default)`, import of `bsd.sb`) that allows
reading and executing the exposed system and toolchain paths, reading and writing the workspace, the
private `HOME` and the temporary directory, and **no network rule at all** unless the session granted one.
Before the command, `sandbox-exec` runs the launcher's own probe under that profile, and the probe
**tries** the things the view exists to stop: reading a canary file outside the view, reading the real
home directory, writing outside the workspace, and connecting to a loopback listener the host opened.
`seatbelt_filesystem` and `seatbelt_network` are `enforced` only if every attempt was refused and the
allowed ones worked; a profile `sandbox-exec` rejects, or a probe that gets through, is a refusal.
A program that links (`cargo test` on the Rust demonstration) also needs the system compiler shims, so
the profile reads the command-line tools and the selected Xcode bundle (found from `DEVELOPER_DIR` or the
link `xcode-select` writes, read-only), one preference file for the Xcode licence check, and may create
`xcrun`'s own cache file in the per-user temporary directory; these were found by running the Rust demonstration
on the macOS runner and are the one write outside the view that the profile allows. The profile and its probe,
and the Python, Node.js and Rust demonstrations inside it, run natively on the macOS CI runner.

### Windows: an AppContainer inside a job object

Each command gets its own **AppContainer profile** (`CreateAppContainerProfile`). The host grants the
profile's package SID access, path by path, to the policy's exposures (read-only exposures read and
execute, read-write ones also write and delete), to the view's private home and temporary directory and to
the launcher; `C:\Windows` and Program Files are readable already by `ALL APPLICATION PACKAGES` and are
never edited. The grants are made under a machine-wide mutex, inherit down directories, and are revoked
when the command's outcome has been read (a test lists the access list afterwards and finds no package
SID). Before each grant the view writes a journal (the container's name and SID, then the path) in the
user's temporary directory, and removes it after everything is revoked; the next command by the same user
revokes what the journals of ended processes list and deletes their profiles (tested by granting as a
process that then ended, and finding the entry gone after the next command). Until one runs, a host killed
mid-command leaves its entries, which is a stated limit. The container holds **no capability**, so it has no network at all, the host's loopback
included; `--allow-network` adds the `internetClient` capability and the report says `degraded`.

The launcher (the same binary as on the other platforms) is what starts the command: it calls
`CreateProcessW` with the container's security capabilities and an explicit handle list of only its own
three standard handles, so a handle the host left inheritable does not reach the command. Windows will not
start a container process without `%LOCALAPPDATA%`, so `USERPROFILE`, `LOCALAPPDATA` and `APPDATA` name
the view's private home.

**Probed before the command.** The launcher starts itself in the same container and tries what the
command must not be able to do: read and append to a file outside every exposure, list the real profile
directory, connect to a non-loopback address and to a listener on the host's loopback, and (in a second
contained command, because using a handle that is not there kills the process with `STATUS_INVALID_HANDLE`)
read through a handle value the host held open and inheritable; and what it must: write in the workspace
and carry an AppContainer token. Any wrong answer, or a probe that cannot run, refuses the command (or, by
permission, runs it `degraded`). The protections are `appcontainer_token`, `appcontainer_filesystem`,
`appcontainer_network`, `inherited_handles`, `job_limits`, `process_tree_kill` and `environment`.

Around it, as before, the command is started suspended, put in a job object and resumed: `KILL_ON_JOB_CLOSE`,
no breakaway, tree-wide committed-memory and active-process limits, the UI restrictions, and a read-back
from the kernel in the report. A timeout or cancel terminates the job. `file_bytes` and `open_files` have no
Windows equivalent and are reported as not enforced if asked for.

What is not claimed: names and attributes of files outside the view may be visible where an ancestor's
access list lets them through; there is no system-call filter, no PID namespace and no private root;
Windows versions other than the CI runner's have not been run; **a program that opens the NUL device for
a child's standard input is refused inside the container** ("Access is denied": measured, and pinned by a
test, for every spelling of the device and for both reading and writing), which is what cargo does to
start rustc, and the Node.js demonstration failed under it too, so the
three demonstrations are not run under this view and the container is built only in the strict mode
(`--allow-degraded-sandbox` runs the command unboxed and the record says why). The `internetClient`
grant is measured: a container granted the network connected to a public address that the host itself
could reach (compared with the host, so a runner without a route skips rather than passes), and the same
container without the grant could not reach even the host's loopback.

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
  binary, not the command in-process, because the isolation and the resource limits are applied by that
  binary's own launcher: it asserts that a real `cargo` build and test ran, that the journal says they ran
  inside the enforced view (on Linux and macOS) and under the default limits, plus the before (`median_error` 0.5)
  and after (0) measurements. On Windows it runs degraded (`--allow-degraded-sandbox`, because `cargo` does not
  run inside the view there) and links, since `ProgramData` joined the allowlist (#118).

On Linux and macOS all three demonstrations assert that their programs ran inside the enforced view and not
degraded (`assert_programs_were_isolated`); on Windows they assert the opposite, that every result says
`DEGRADED`, so it cannot pass while claiming a boundary it does not have.

All three demonstrations are offline: the provider is a committed transcript, and no claim is made that
a live model was consulted. The adversarial suite (`agent_adversarial`) and the definition-of-done
chain (`agent_definition_of_done`) exercise interruption, resume, refusal, exhaustion, timeout,
rollback, credential canaries and the authorised export round-trip through the real binary.
