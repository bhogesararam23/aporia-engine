# Troubleshooting and questions

Start with `aporia doctor`: it names most of what follows. Error messages are quoted as the program prints them.

- [The machine](#the-machine)
- [The model](#the-model)
- [During an investigation](#during-an-investigation)
- [Afterwards](#afterwards)
- [Questions](#questions)
- [Asking for help](#asking-for-help)

## The machine

### The private view cannot be built

The programs a plan runs are started in a sandbox, and where it cannot be built they are **not started**.

- **Ubuntu 24.04 and later** restrict the unprivileged user namespaces that it needs. An administrator can allow
  them until the next restart:

  ```sh
  sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0
  ```

  This lifts the restriction for every program on the machine, not only for APORIA.
- **In a container**, the runtime often forbids namespaces. Run APORIA outside it, or allow them for that container.
- **On Windows**, toolchains such as `cargo` and `node` do not run inside the sandbox yet.
- **Otherwise**, `--allow-degraded-sandbox` runs programs with resource limits only. They can then read your files
  and use the network. Every result says `DEGRADED`. Use it on projects you trust.

### Building from source fails at `openssl-sys`

Linux needs OpenSSL's development files: `sudo apt install pkg-config libssl-dev`, or your distribution's packages
for them.

### Windows says that `python3` was not found

`python3` may be a link to the Microsoft Store. Use `python`: `--allow-exec python`.

## The model

### `--provider is required (or set APORIA_PROVIDER)`

Say which server to use, with the flag or once per shell with the variable:
[connect a model](getting-started.md#3-connect-a-model).

### `the provider endpoint is unreachable`

Nothing listens at that address. Is the server running, is the port right, and does the address end in `/v1`? The
session is kept: start the server and use the `aporia agent resume` line that was printed.

### `the environment variable ... does not hold an API key`

`--api-key-env` takes the *name* of a variable, not the key, and the variable has to be exported in this shell.

### The model answers with text and never calls a tool

`aporia doctor --provider URL --model NAME` shows this in one request. Use a model that was trained for tool calls.
llama.cpp's server also needs `--jinja`.

### `the provider did not answer in time`

One reply may take two minutes. A model on a CPU often needs more: `--provider-timeout 1800000` allows half an hour,
and `--timeout` raises the limit for the whole investigation, which is two hours.

If part of a reply had come, the record has the start of it. Look at it before you allow more time: a model that
writes the same thing over and over will use any amount.

```bash
grep model.unfinished PATH_OF_THE_RECORD/journal.jsonl
```

### The model forgets what it read, or the server says that a request is too long

The model's window is smaller than the conversation.

- Start the server with a larger one. The runs written up here had 16,000 to 18,000 tokens, which was tight; a server's own default
  is often much less, and some servers cut the beginning off without saying so.
- Tell APORIA the size with `--context-limit-kb`. Count four KiB for every thousand tokens and leave a third free: 40
  for a window of 16,000 tokens.

When the server refuses a request as too long, older tool output is left out and the request is sent again.

### `the reply was cut off: after ... bytes it was repeating itself`

Small models can get stuck in a loop. APORIA reads the reply while it is written, stops it, and tells the model to go on
in smaller steps. If it happens again and again, stop with Ctrl-C and ask for something smaller, or use a stronger
model.

`the server ended it at its limit on tokens or at the end of the model's window` is the other reason: start the server
with a larger window.

## During an investigation

### `turn 1` stays on the screen and nothing happens

It is waiting for the model. A model on a CPU can take minutes for each turn, and the first is the slowest because
it reads the whole prompt. Once the model writes, a long reply is announced every half minute: `the model is writing:
2310 bytes after 61 s`.

### A program cannot find a package that is installed

What is found: a virtual environment in the project or active in your shell, `node_modules`, and crates and Go
modules that were already downloaded. At its start the session says what it found. For anything else, make its
directory readable with `--expose-ro DIR`. [The full table](agent-workbench.md#what-is-installed-for-the-project).

### A program has no network

That is the default. `--allow-host HOST` opens one host (Linux and macOS), and `--allow-network` everything.

### A program was refused

A plan may only use programs named with `--allow-exec`. The names are bare: `python3`, not `/usr/bin/python3` or
`python3 test.py`.

### It wants to do something I do not want

At the approval, type what should change instead of `y` or `n`. Later, type a message; it is read before the next
turn. `/cancel` ends the investigation and still writes its report.

## Afterwards

### Where is my fix?

In the investigation's copy. Your project was not changed. `aporia agent diff` shows it, and `aporia agent export
latest --out ../fix.patch` writes a patch for `git apply`.

### `git apply` says that the patch does not apply

The project changed since the investigation copied it. `aporia agent diff` names the files. Try `git apply --3way`, or
apply the few lines by hand.

### `it was changed after the investigation wrote it`

A file of the record is not the one that was written, so it is refused with status 5. If you edited it yourself, make
a copy to edit and keep the record as it was.

### `the original of ... is not available`

The record is from a build that did not keep originals yet, and the project's file has changed since or is gone. The files the agent
left are in `workspace/` inside the record.

### Records take up space

Each is a directory in `.aporia/investigations` with a copy of the project in it. Delete the ones you do not need;
nothing else refers to them. You may want `.aporia/` in your `.gitignore`.

## Questions

**Does it change my project?** No. It works in a copy, and `export` writes one patch file where you tell it to.

**Does my code leave my machine?** What the agent reads is sent to the model server you name, and nowhere else. With a
server on your own machine nothing leaves it. APORIA sends no telemetry.

**Can I trust the fix?** Read it like a patch from somebody you do not know. The report tells you which programs ran
after the change and how they ended, and that is all it establishes.

**How is this different from a coding agent?** It is built around finding out rather than writing code. A claim must
cite a recorded result, the report is not written by the model, a change nobody ran is reported as not run, and the
record can be checked later. It does less, too: no editor integration, no web access for the model, one session at a
time.

**Does it work well?** With a strong model, nobody has measured it. With a 30B model on a CPU it fixed two small
planted defects and failed on a real package. [Every run is written up](live-model.md).

**What does the instrument have to do with the agent?** It is one of the agent's tools and works without it. It is
also the older half of the project, and the only half with a [measured research result](instrument.md#the-research-question).

**Why is it called APORIA?** An aporia is a point where an argument can no longer go on, and you know that you do not
know. The program is meant to say so instead of guessing.

## Asking for help

[Open an issue](https://github.com/bhogesararam23/aporia-engine/issues/new/choose) with the command, what it
printed, `aporia --version` and the output of `aporia doctor`. For an investigation, `manifest.json` and the last
lines of `journal.jsonl` usually suffice. **They contain what the agent read from your project**, so look at them
before you post them. For a security problem, see [SECURITY.md](../SECURITY.md).
