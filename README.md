# APORIA

**A workbench for investigating code that computes something.** Give it a project and a question. A language
model reads the project, proposes experiments, and, once you approve the plan, runs them in a copy, changes the
copy, measures again, and leaves a record that anybody can check without trusting the model.

- **Your project is never touched.** Work happens in a copy; you take a change home as a patch, or not at all.
- **Nothing runs before you say yes.** Programs you allowed run in a private view: no network, no access to the
  rest of your files.
- **The report is written by the program and not by the model.** Findings cite recorded results, numbers that
  appear in none of them are flagged, and a change is reported with what happened when it was run.

You bring the model: any server that speaks the OpenAI chat API and supports tool calls, on your machine (Ollama,
LM Studio, llama.cpp) or hosted.

## Install

Download the archive for your platform from [releases](https://github.com/bhogesararam23/aporia-engine/releases)
once one is published, unpack it, and put `aporia` on your PATH. On Linux the binary needs glibc 2.35 and
OpenSSL 3, which Ubuntu 22.04 and Debian 12 have.

Or build it with [Rust](https://rustup.rs) 1.88 or newer. Linux also needs a C compiler and OpenSSL's development
files (`sudo apt install build-essential pkg-config libssl-dev`):

```sh
cargo install --locked --git https://github.com/bhogesararam23/aporia-engine aporia-cli --bin aporia
```

## Try it, without a model

```sh
aporia demo
```

This investigates a small project with a real defect. The model's side is a recording; the plan you approve, the
sandbox, the measurements, the fix and the record are real. It needs Python or Node.js. Afterwards:

```sh
aporia agent diff      # what it changed
aporia agent report    # the record, verified, and its report
```

## Use it on your project

**1. Check the machine and the model.** `aporia doctor` runs your toolchains inside the sandbox, finds model
servers on this machine, and asks the model you name for a tool call:

```sh
aporia doctor
aporia doctor --provider http://127.0.0.1:11434/v1 --model qwen3
```

**2. Say which model to use**, once per shell. For a hosted endpoint, `APORIA_API_KEY_ENV` holds the *name* of the
variable with the key:

```sh
export APORIA_PROVIDER=http://127.0.0.1:11434/v1
export APORIA_MODEL=qwen3
```

**3. Ask.** `--allow-exec` names the programs a plan may run and `--allow-write` lets it edit its copy; without
them it can only read:

```sh
cd my-project
aporia agent . --objective "find out why the totals drift after a restart" \
    --allow-exec python3 --allow-write
```

Install what the project needs first, as you normally do: its virtual environment, `node_modules` and downloaded
crates are found and used, and nothing is installed for you
([how](documentation/agent-workbench.md#what-is-installed-for-the-project)).

It reads, then shows you a plan. Answer `y`, `n`, or say what to change. After that it works by itself; type a
message whenever you like, or `/help`. Leaving loses nothing: `aporia agent resume latest` goes on.

**4. Take the result.**

```sh
aporia agent report                             # findings, evidence, what is still open
aporia agent export latest --out ../fix.patch   # asks first; never writes into the project
git apply ../fix.patch
```

A model on your own machine is slow, and has a small context window. If replies time out, raise
`--provider-timeout` and `--timeout` (milliseconds). When the server says that a request is too long, older tool
output is left out and it is sent again. `aporia agent --help` lists everything.

## What to expect

- **It is early.** Version 0.1, one author.
- **The evidence that a live model can do this is thin.** A 30B model on four CPU cores, not told what was wrong,
  found the defect in the Python demonstration in 85 minutes and in the Node.js one in 35, fixed both and measured
  the fixes. That is one run on each of two small projects, not a success rate. On a published npm package with a real
  defect the same model failed three times: its best attempt planned the right fix and never got a test script to
  run. Runs 1 to 24 were on projects whose text gave the defect away. [All of them are written up](documentation/live-model.md).
- **"Exited 0" is not "correct".** The host says what was run after a change and how it ended. Read the diff.
- **The sandbox is strongest on Linux.** macOS has a narrower one. On Windows, toolchains do not run inside it
  yet: `--allow-degraded-sandbox` runs them with resource limits only, so use it on projects you trust.
  [What each platform enforces](documentation/roadmap.md#2-execution-security-what-a-program-the-model-starts-can-and-cannot-do).
- **With a hosted model, what the agent reads is sent to that host.**

## The instrument

APORIA also contains a deterministic instrument with no model in it. Describe a computation, its input domain and
the rules it must obey, and it maps where the results can be trusted, with a replayable proof for every region:

```
model euler_decay "explicit Euler on exponential decay, one free step size" {
  input dt in [0.001, 0.6]
  let k = 2
  state e = 1.0
  loop 41 {
    advance e = e - k * e * dt
    watch e
  }
  let final = e
  require final > 0
}
```

```sh
aporia run model.ap
```

The computation can also be a program of yours, in any language, that answers one JSON line per question. The
agent uses the instrument as one of its tools. Measured against simpler searches it is **not** better at finding
bad regions on this repository's corpus; what it offers is the evidence attached to each one.
[The instrument](documentation/instrument.md) has the commands, the research question and that result.

## More

| | |
|---|---|
| [The agent workbench](documentation/agent-workbench.md) | the session, the tools, permissions, the record |
| [The instrument](documentation/instrument.md) | `run`, `replay`, `compare`, `bench`, and what was measured |
| [Examples](software/examples/README.md) | the demonstration projects, and programs in other languages |
| [Limitations](documentation/limitations.md) | what this does not do and has not shown |
| [Roadmap](documentation/roadmap.md) | what is done, with its evidence, and what is next |
| [All documentation](documentation/README.md) | architecture, protocols, decisions |

To contribute, see [CONTRIBUTING.md](CONTRIBUTING.md); to report a security problem, [SECURITY.md](SECURITY.md);
for what changed, [CHANGELOG.md](CHANGELOG.md). MIT licensed, see [LICENSE](LICENSE).
