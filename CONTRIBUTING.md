# Contributing

Thank you for looking. The project is early and has one author, so the most useful contributions right now are
small and concrete:

- **Try it and say what went wrong.** `aporia doctor`, then `aporia demo`, on your machine. Systems that differ from
  Ubuntu are the interesting ones.
- **Run it with a model** on a project of yours, and report how it went, badly included.
- **Fix something.** Look for
  [`good first issue`](https://github.com/bhogesararam23/aporia-engine/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22)
  and [`help wanted`](https://github.com/bhogesararam23/aporia-engine/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22),
  or anything that annoyed you. Documentation counts.

For anything larger than a fix, open an issue first and say what you intend. The project's claims are deliberately
narrow ([limitations](documentation/limitations.md)), and a change that widens one needs the evidence in the same
pull request.

## Set up

You need [Rust](https://rustup.rs) 1.88 or newer and a C compiler; on Linux also `pkg-config` and `libssl-dev`.
Python 3, Node.js and git are used by some tests, which say so and skip without them.

```sh
git clone https://github.com/bhogesararam23/aporia-engine
cd aporia-engine/software
cargo build --release
./target/release/aporia demo
```

## Find your way

| to change | look in `software/crates/` |
|---|---|
| a command, a flag, what is printed | `aporia-cli` |
| what the agent may do, its tools, the report | `aporia-agent` |
| what a program can reach | `aporia-sandbox`, `aporia-hardening` |
| the model language | `aporia-dsl`, `aporia-ir` |
| how the instrument searches and labels | `aporia-search`, `aporia-properties`, `aporia-evidence`, `aporia-boundary` |
| the archive format | `aporia-store` |

[Architecture](documentation/architecture.md) has the diagrams, and the
[developer guide](documentation/developer-guide.md) the details: how to add a language construct, an evidence channel, a
corpus entry or an external program.

## Check it

From `software/`. All four must pass; CI runs them on Linux, macOS and Windows:

```sh
cargo check --workspace --all-targets
cargo test --release --workspace
cargo fmt --all --check
cargo clippy --release --workspace --all-targets
```

The whole test suite takes some minutes. While you work, test one crate (`cargo test --release -p aporia-cli`). If a
check cannot run on your machine, say which one in the pull request instead of implying that it passed.

`unsafe` code is forbidden outside `aporia-hardening`, `aporia-kernel` and `aporia-web`, and clippy runs with its pedantic rules; fix the warning or add
a narrow `#[expect(..., reason = "...")]`.

## What a good change looks like

- **A test that fails without it.** A new command or flag also gets a test of the command line, not only of the
  function behind it.
- **It is written down where a user reads it:** the help text, [the command-line page](documentation/cli.md) (a test
  compares the two) and the page about the feature.
- **Honest wording.** The program reports evidence, not proof, and says what did not run.
- **File formats are contracts.** What is written into an archive or a record is read later, perhaps by another
  build. See "Record schemas" in the [CHANGELOG](CHANGELOG.md) before you change one.
- **Small, coherent commits** whose messages say why.

A pull request from a fork needs no special setup. The template asks what changed, how it was checked and what a user
will notice.

## Documentation

Pages are Markdown in `documentation/`. `cargo test -p aporia-cli --test documentation` checks every link, picture and
flag in them. The pictures are made by a script; see
[pictures and recordings](documentation/developer-guide.md#pictures-and-recordings).

## Conduct and security

Everybody here follows the short [code of conduct](CODE_OF_CONDUCT.md). Do not file security problems in public:
[SECURITY.md](SECURITY.md) says how.
