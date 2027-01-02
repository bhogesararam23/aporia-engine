# APORIA

[![CI](https://github.com/bhogesararam23/aporia-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/bhogesararam23/aporia-engine/actions/workflows/ci.yml)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://rustup.rs)

**A workbench for investigating code that computes something.** Give it a project and a question. A language
model reads the project, proposes experiments, and, once you approve the plan, runs them in a copy, changes the
copy, measures again, and leaves a record that anybody can check without trusting the model.

![A recording of aporia demo: it reads a file, proposes a plan and waits; after a "y" it runs an experiment, corrects two lines, runs the experiment again and shows the diff](documentation/media/demo.gif)

<sub>`aporia demo`, slowed down so that it can be read. No model is running here: its replies are a script. The plan,
the sandbox, the measurements and the fix are real.</sub>

- **Your project is never touched.** Work happens in a copy; you take a change home as a patch, or not at all.
- **Nothing runs before you say yes.** Programs you allowed run in a private view: no network, no access to the
  rest of your files.
- **The report is written by the program and not by the model.** Findings cite recorded results, numbers that
  appear in none of them are flagged, and a change is reported with what happened when it was run.

- **What can be proven is proven.** For a formula with a range, `aporia prove` says for *every* input where a rule holds and
  where it breaks. [153 laws](documentation/domains.md) from number theory to economics are ready to start from.

You bring the model: a server that speaks the OpenAI chat API and supports tool calls, on your own machine
(llama.cpp, Ollama, LM Studio) or hosted.

**[Getting started](documentation/getting-started.md)** ·
[Command line](documentation/cli.md) ·
[Troubleshooting](documentation/troubleshooting.md) ·
[All documentation](documentation/README.md)

## Is it true for every input?

```aporia
model stop "a car that reacts in one second stops within 50 m" {
  const gravity = 9.81 m/s^2
  input speed : km/h in [10, 120]
  input grip in [0.6, 0.8]
  let v = speed to m/s
  let distance = v * 1 s + v^2 / (2 * grip * gravity)
  require distance <= 50 m
}
```

`aporia prove` answers for every speed and every grip between these ends, and not for samples: it is false, for example at 108 km/h, and
from 10 to 68 km/h it is proven. It also says exactly when the rule holds, here as the grip that is needed at each speed:
`grip >= (speed * 5 / 18)^2 / (50 - speed * 5 / 18) / 9.81 / 2` ([from a guess to a theorem](documentation/discovery.md)).
[The language is on one page](documentation/language.md).

**You can try this without installing anything**: [one file, in your browser](documentation/browser.md), from which nothing is sent.

[![The model on the left; on the right the rule is false for some input, with an example, and a picture of where it holds](documentation/media/browser.png)](documentation/browser.md)

[In your editor](documentation/editors.md) the same answer appears while you type.

## Install

With [Rust](https://rustup.rs) 1.88 or newer. Linux also needs a C compiler and OpenSSL's development files
(`sudo apt install build-essential pkg-config libssl-dev`):

```sh
cargo install --locked --git https://github.com/bhogesararam23/aporia-engine aporia-cli --bin aporia
aporia doctor
```

`doctor` says whether this machine is ready. There are no
[released binaries](https://github.com/bhogesararam23/aporia-engine/releases) yet.

## Try it, without a model

```sh
aporia demo            # needs Python or Node.js; approve the plan with y
aporia agent diff      # what it changed
aporia agent report    # the record, verified, and its report
```

## Use it on your project

```sh
export APORIA_PROVIDER=http://127.0.0.1:8080/v1     # your model server
export APORIA_MODEL=qwen3

cd my-project
aporia agent . --objective "find out why the totals drift after a restart" \
    --allow-exec python3 --allow-write
```

`--allow-exec` names the programs a plan may run and `--allow-write` lets it edit its copy; without them it can only
read. It reads, then shows you a plan and waits:

![The approval prompt: one gap with the evidence it cites, two tasks, the programs it may run, and "approve? y/n, or say what to change"](documentation/media/plan.png)

Answer `y`, `n`, or say what to change. After that it works by itself; type a message whenever you like, or `/help`.
Leaving loses nothing: `aporia agent resume latest` goes on. When it is done:

```sh
aporia agent report                             # findings, evidence, what is still open
aporia agent export latest --out ../fix.patch   # asks first; never writes into the project
git apply ../fix.patch
```

[Getting started](documentation/getting-started.md) goes through this step by step, with a hosted model too.

## How it works

```mermaid
flowchart LR
    read[Read the project] --> plan[Propose a plan]
    plan --> ask{You approve?}
    ask -->|say what to change| plan
    ask -->|no| stop[Nothing ran]
    ask -->|yes| run[Run experiments in the sandbox]
    run --> change[Change the copy]
    change --> run
    run --> report[Report, record and patch]
```

The model only asks. The program around it, the host, checks every request against what you approved, runs it, and
writes it into a journal in which each entry holds the hash of the one before. Alter a finished record and it is no
longer accepted:

![A recording: a report is verified, one word in it is replaced with sed, and aporia agent report refuses it because its hash is not the recorded one](documentation/media/tamper.gif)

[Architecture](documentation/architecture.md) ·
[what the sandbox enforces on each system](documentation/status.md#execution-security-what-a-program-the-model-starts-can-and-cannot-do)

## What to expect

- **It is early.** Version 0.1, one author.
- **A live model can do this, and can also get it wrong and say it is right.** In the
  [field trial](documentation/field-trial.md) a 35B model on four CPU cores got a one-sentence report about a real defect
  in a published package, and a check it never sees graded the result. Of the six defects it fixed
  four. The other two changes broke something else, and the model reported both as successes. That is one or two runs of
  each, not a success rate, and each took from 44 minutes to four hours.
  [Every run is written up](documentation/live-model.md), the failures too.
- **There are bigger tools for most of this.** [The field](documentation/landscape.md) compares APORIA with thirty-four
  others: what they do better, and what we found nowhere else. Where it wants to go beyond them is on
  [the frontier](documentation/frontier.md) and the [roadmap](documentation/roadmap.md).
- **"Exited 0" is not "correct".** The host says what was run after a change, how it ended, and what the same command did
  with the original files. Read the diff.
- **The sandbox is strongest on Linux.** macOS has a narrower one. On Windows, toolchains do not run inside it
  yet: `--allow-degraded-sandbox` runs them with resource limits only, so use it on projects you trust.
- **With a hosted model, what the agent reads is sent to that host.** Nothing else is sent anywhere.

## The instrument

APORIA also contains a deterministic instrument with no model in it. Describe a computation, its inputs and a rule its
result must obey, and it maps where the results can be trusted:

```
model euler_decay_2d "explicit Euler with both the rate and the step free" {
  input k in [0.5, 5]
  input dt in [0.001, 0.6]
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
aporia replay run-1                    # the same run again, bit for bit
```

![The map of that model: blue trusted regions at the lower left, orange suspicious ones at the upper right, grey unknown ones between, and a black curve along the change](documentation/media/atlas.svg)

The black curve is the exact boundary, worked out by hand and drawn on top; the instrument was not told. Grey is where
640 evaluations were not enough to decide.

Samples can miss something. Where the instrument can read the formulas, it can also *prove* the rule, for every input at
once and without sampling:

```console
$ aporia domains show forward-euler-stability > step.ap
$ aporia prove step.ap
rule   growth <= 1
  in the real numbers     proven for 50%, broken for 50%, undecided for less than 0.0001%
                          holds      step in [0, 0.039999961853027344]
                          undecided  step in [0.039999961853027344, 0.04000002145767212]
                          broken     step in [0.04000002145767212, 0.08]
```

That is the stability limit of Euler's method, 2/λ, found by a program that was not told. The same command settles
inequalities whose two sides touch, sums for every n by induction, how many solutions an equation has, and what a
differential equation does, and it bounds the rounding errors of the machine. `aporia domains` lists the other laws.
Nobody has to believe this prover: a second program checks its proofs, and [Lean's kernel](software/lean/README.md) has
confirmed 150 of the 153 laws. [Mathematics and proofs](documentation/mathematics.md) says how far this goes.

What runs in the end is C or C++ after a compiler. `aporia compile` writes a model as C that gives the same bits, and
`aporia flags` says which compiler flag breaks a rule. Young's inequality, proven for every real number of its range, is false
at one point once `a * b` is fused with a subtraction, which GCC does on AArch64 with nothing more than `-O2`:

```console
$ aporia domains show young-inequality > young.ap
$ aporia flags young.ap
First to change a verdict: gcc -O2 -ffp-contract=fast -march=native
  `gap >= 0` holds in the model and not in this build, at 1 of 2926 inputs
    for example a = 1.9999999999999998, b = 3.9999999999999996
```

[From a model to C](documentation/compile.md) has the whole table and what it does not show.

The computation can also be a program of yours, in any language, that answers one JSON line per question. The
agent uses the instrument as one of its tools. Measured against simpler searches it is **not** better at finding
bad regions on this repository's corpus; what it offers is the evidence attached to each one.
[The instrument](documentation/instrument.md) has the commands, the research question and that result.

## Contributing

Reports of what went wrong on your machine are the most useful thing at this stage:
[open an issue](https://github.com/bhogesararam23/aporia-engine/issues/new/choose).
[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and change it, [SECURITY.md](SECURITY.md) how to report a
security problem, and [CHANGELOG.md](CHANGELOG.md) what changed.

MIT licensed, see [LICENSE](LICENSE).
