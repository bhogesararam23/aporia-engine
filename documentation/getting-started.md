# Getting started

This page takes you from nothing to a fix you can apply: first with the built-in demonstration, which needs no
model, then on your own project. The [last part](#5-the-instrument) does the same for the instrument, which needs
no model at all. Allow ten minutes for the first two sections.

The pictures are real output, made by
[a script in this repository](developer-guide.md#pictures-and-recordings). Yours will differ in ids and times.

- [1. Install](#1-install)
- [2. Watch one investigation](#2-watch-one-investigation)
- [3. Connect a model](#3-connect-a-model)
- [4. Your own project](#4-your-own-project)
- [5. The instrument](#5-the-instrument)

## 1. Install

**Only want to see whether a formula is always right?** [Open it in a browser](browser.md), and install nothing.

There is no published release yet, so build it with [Rust](https://rustup.rs) 1.88 or newer:

```sh
cargo install --locked --git https://github.com/bhogesararam23/aporia-engine aporia-cli --bin aporia
```

| system | install first |
|---|---|
| Ubuntu, Debian | `sudo apt install build-essential pkg-config libssl-dev` |
| macOS | the Xcode command line tools: `xcode-select --install` |
| Windows | the Visual Studio build tools with the C++ workload |

<details>
<summary>From the first release on</summary>

These do not work before there is one. Linux and macOS, without administrator rights, into `~/.local/bin`:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/bhogesararam23/aporia-engine/releases/latest/download/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://github.com/bhogesararam23/aporia-engine/releases/latest/download/install.ps1 | iex
```

Each compares what it downloads with the published SHA-256, and installs nothing if they differ. You can read
[the](../software/install/install.sh) [scripts](../software/install/install.ps1) first. That a file was built by this repository's workflow, and not by
somebody else, is a signed statement which GitHub's own tool checks:

```sh
gh attestation verify aporia-x86_64-unknown-linux-gnu.tar.gz -R bhogesararam23/aporia-engine
```

The archives are for Linux with glibc 2.35 or newer and OpenSSL 3 (Ubuntu 22.04, Debian 12, a current Fedora) on Intel and ARM, macOS 11 or
newer on Apple's processors, and Windows on Intel.

</details>

Then ask it whether this machine is ready:

```sh
aporia doctor
```

![The output of aporia doctor: python3, node, cargo, go, cc, make and git each say ok, no model server is found, and the last line says that aporia demo runs without a model](media/doctor.png)

It starts each toolchain **inside the sandbox**, so an `ok` here means that an investigation can use it. "Not ready"
because there is no model is fine for now. If it says that the private view cannot be built, see
[troubleshooting](troubleshooting.md#the-private-view-cannot-be-built).

## 2. Watch one investigation

Go to any directory and start the demonstration. It needs Python or Node.js.

```sh
aporia demo
```

It writes a small project to `.aporia/demo/`. The project integrates `x²` with the trapezoid rule, its tests pass,
and its answer is wrong. **No model is running here**: the model's replies are a script. Everything the program does
with them is real.

### It reads, then asks

![An approval prompt. It lists one gap, two tasks, the scope "run python3, edit workspace: true", the environment variables a program inherits, and ends with "approve? y/n, or say what to change"](media/plan.png)

Nothing has run yet. What to look at before you answer:

- **gaps**: what it thinks is wrong or unknown. `evidence: F1` is a fact the program recorded, not something the
  model said. A gap that cites nothing is refused before you see it.
- **scope**: the programs it may run and whether it may edit its copy. An approval can never give more than the
  command line allowed.

Type `y`. (`n` ends it, and anything longer goes back to the model as a request to change the plan. The
demonstration is a script, so it cannot react to one.)

### It measures, changes, and measures again

![A recording of the whole demonstration: the plan is approved, an experiment runs, a finding is recorded, rule.py is written, the experiment runs again, and aporia agent diff shows a change of two lines](media/demo.gif)

`turn 3` runs the project's own experiment in the sandbox and finds an error that does not shrink. `turn 5`
corrects `rule.py` in the copy, and `turn 6` runs the same experiment again. The project in `.aporia/demo` has not
changed; compare the two if you like.

### What it leaves

```sh
aporia agent diff      # what it changed
aporia agent report    # the record, checked, and its report
```

![The start of a report: the journal and four files are verified, then the objective, what the host recorded, two findings with the evidence they cite and their uncertainty, and one proposed experiment](media/report.png)

The program writes this report from what it recorded. The findings are the model's sentences, and each one names the
run it rests on. "Checked by the host" is what happened when programs ran after the last change: **an exit status,
not a proof that the fix is right**.

The record can be checked by somebody who trusts neither you nor the model. Change one word of it, and it is refused:

![A recording: a report is verified, sed replaces "critical" with "minor" in the report file, and aporia agent report then refuses it because the file's hash is not the one in the manifest](media/tamper.gif)

This shows that a record was altered by accident or by somebody careless. Somebody who rewrites every file and every
hash in it can still make a record that passes; [limitations](limitations.md#the-agent-workflow-first-slice) says
what it does and does not prove.

## 3. Connect a model

APORIA speaks the OpenAI chat API with tool calls. The model has to support **tool calls**; many small models do not.

| where it runs | `APORIA_PROVIDER` | |
|---|---|---|
| llama.cpp (`llama-server --jinja`) | `http://127.0.0.1:8080/v1` | what the runs in [live-model.md](live-model.md) used |
| Ollama | `http://127.0.0.1:11434/v1` | the same API; not tried in this repository |
| LM Studio | `http://127.0.0.1:1234/v1` | the same API; not tried in this repository |
| a hosted service | `https://HOST/v1` | needs a key; **what the agent reads is sent there** |

On your machine:

```sh
export APORIA_PROVIDER=http://127.0.0.1:8080/v1
export APORIA_MODEL=qwen3
aporia doctor --provider "$APORIA_PROVIDER" --model "$APORIA_MODEL"
```

With a hosted service, give the *name* of the variable that holds the key. The key itself is never on the command
line or in the record:

```sh
export APORIA_PROVIDER=https://HOST/v1
export APORIA_MODEL=NAME
export APORIA_API_KEY_ENV=MY_SERVICE_KEY
```

With `--model`, `doctor` asks for one tool call and says whether it got one. Do not go on until it does.

**How good must the model be?** The evidence is thin. A 30B model, compressed to 2 bits and running on four CPU
cores, found and fixed the defect in two small demonstrations without being told what it was. On a published package
it failed three times. This is what it changed in the first one:

![The output of aporia agent diff for run 25: two lines of rule.py changed, so that the loop stops one sample earlier and no longer wraps around](media/live-diff.png)

You can check that record yourself; it is
[in the repository](evidence/live-model/qwen3-30b-run25/):

```sh
aporia agent report documentation/evidence/live-model/qwen3-30b-run25
```

## 4. Your own project

Install what the project needs first, as you normally do. The project's virtual environment, `node_modules`, or
downloaded crates and Go modules are found and used, and nothing is installed for you.

```sh
cd my-project
aporia agent . --objective "find out why the totals drift after a restart" \
    --allow-exec python3 --allow-write
```

- **Say what is wrong and how you would notice**, not only "fix it". "`variance_error` in `baseline.json` should be
  0" gives it something to measure.
- `--allow-exec` names a program a plan may run; repeat it for more. Without any it can only read.
- `--allow-write` lets it edit **its copy**. Your project is never written.
- Programs have no network. If a test needs one host, `--allow-host api.example.com` lets them reach only that host
  (Linux and macOS).

While it works, type a message whenever you like. It is read before the next turn. Useful commands: `/plan`,
`/findings`, `/diff`, `/status`, `/pause`, and `/help` for the rest. To leave, use `/quit` or Ctrl-C, and later:

```sh
aporia agent list
aporia agent resume latest
```

When it is done, read the diff before you take it:

```sh
aporia agent diff
aporia agent export latest --out ../fix.patch
git apply ../fix.patch
```

If you changed the same file in the meantime, `diff` and `export` say so, and `git apply` refuses a patch that no
longer fits.

## 5. The instrument

No language model is needed for this part. The shortest way to see it:

```sh
aporia new stopping
aporia prove stopping.ap
```

The first command writes a small commented model: a car that reacts in one second stops within 50 m, for every speed from 10 to 60 km/h
and every grip from 0.6 to 0.8. The second proves it, for every input and not for samples. Open the file, change 60 to 90 as
its last comment invites, and prove again: now it says for which part the rule is false, and names an example. Everything
one can write in such a file is on [one page](language.md).

Not everything can be proven, and `aporia run` works for the rest. You describe a computation, the range of its inputs and a rule its result must
obey, and it looks for where the rule, or the arithmetic, breaks down. Save this as `model.ap`. It is a numerical
method for a decaying quantity, which can never be negative:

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
aporia run model.ap --archive run-1
aporia replay run-1
```

![A recording: the model is printed, aporia run reports 25 suspicious regions starting with dt above 0.5, and aporia replay reproduces all 551 executions of the archive identically](media/instrument.gif)

It spent 640 evaluations and found that the model goes wrong above `dt = 0.5`, which nobody told it. 551 of them ran the
model; the other 89 repeated some of those in lower and higher precision, to see whether the arithmetic can be trusted.
Then `replay` repeated the 551 from the archive and got the same bits.

With two inputs the result is a map. Here the decay rate `k` is free as well:

![A map with k from 0.5 to 5 across and dt from 0.001 to 0.6 upwards. The lower left is blue for trusted, the upper right orange for suspicious, with grey unknown regions between them. A black curve, k times dt equals 1, runs along the change from blue to orange](media/atlas.svg)

The black line was worked out by hand and drawn on top: beyond it the exact result of the method is negative. The
instrument did not have it. Two things to notice:

- **Grey is an answer.** Where 640 evaluations were not enough to decide, it says so.
- **One orange region lies on the good side of the line** (top left). It is flagged for another reason: in 32-bit
  arithmetic the answer there moves by a few millionths, more than it usually does for this model.

`TRUSTED` means that no evidence of a problem was found with these runs. It does not mean proven correct.

The computation can also be a program of yours, in any language, that answers one line of JSON per question. This
repository has a small one to copy:

```sh
aporia run software/examples/beam.ap --program "python3 software/examples/beam.py"
```

## Where to go next

| you want to | read |
|---|---|
| look up a command or a flag | [the command line](cli.md) |
| know what a program can reach | [the sandbox](agent-workbench.md#the-sandbox-honestly) |
| understand an error | [troubleshooting](troubleshooting.md) |
| write a model | [the model language](language.md) |
| connect a program of yours | [the adapter protocol](adapter-protocol.md) |
| know how far to trust any of it | [limitations](limitations.md) |
