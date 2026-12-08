# Contributing

The contributor guide is [`documentation/developer-guide.md`](documentation/developer-guide.md): the
workspace layout, how the crates depend on each other, how a feature is added, and the commit style.
This page is the short version.

## Before you start

- Look through the open issues. Many are small and self-contained; the epic issues group them.
- For anything larger than a fix, open an issue first and say what you intend. The project's claims
  are deliberately narrow (see [`documentation/limitations.md`](documentation/limitations.md)), and a
  change that widens one needs the evidence in the same pull request.

## The gates

Run these from `software/` before opening a pull request. All four must pass:

```sh
cargo check --workspace --all-targets
cargo test --release --workspace
cargo fmt --all --check
cargo clippy --release --workspace --all-targets
```

`git ls-files | grep -c "^docs/"` must print `0` (working notes are not published). If a gate cannot
run on your machine, say which one in the pull request instead of implying it passed.

The Rust toolchain is edition 2024, `rust-version = 1.88`. `unsafe` code is forbidden by the
workspace lints, and clippy runs with the pedantic set; fix the warning or add a narrowly scoped
`#[expect(..., reason = "...")]`.

## What a good change looks like

- **A test that fails without it.** A bug fix includes the regression test; a new command or flag
  includes a test of the command line, not only of the function behind it.
- **The behaviour change is written down where a user reads it:** the usage text in
  `crates/aporia-cli/src/main.rs`, the README, and the relevant page under `documentation/`.
- **Honest wording.** The tool reports evidence, not proof, and says which channels did not run. A
  message or document that overstates what was measured will be asked to change.
- **Record formats are contracts.** Anything written into an archive or an investigation record is
  read later, possibly by another build; see "Record schemas" in [`CHANGELOG.md`](CHANGELOG.md)
  before changing one, and add an entry there.
- **Small, coherent commits** whose messages say why (see the "Commit style" section of the developer
  guide).

## Conduct

Participation is under the short [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Security issues

Do not file those in public: see [`SECURITY.md`](SECURITY.md).
