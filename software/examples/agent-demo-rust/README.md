# agent-demo-rust — a small Rust library for APORIA to investigate

A compact Rust crate with a real defect, weak tests, an executable check and a documented
expectation. It exists so the agent's workflow can be demonstrated end to end on a **Rust project**,
where the tool the agent runs inside the sandbox is `cargo` itself: the same loop as the Python and
Node demonstrations, with `cargo test` and `cargo run --example` as the commands.

## What is here

| file | what it is |
|---|---|
| `src/lib.rs` | the library: `mean` and `median` of a window of readings |
| `tests/stats.rs` | the tests the project has — the mean, and the median of an **odd** window |
| `examples/check.rs` | the check: compares the library's output with the exact values, as JSON |
| `Cargo.toml` | no dependencies, so nothing is downloaded; its own workspace root |

## The defect

The crate documents the median as the usual one: the middle reading for an odd count and the
average of the two middle readings for an even count. `median` returns `sorted[n / 2]`, which is
the upper middle reading when `n` is even. On the committed readings (2, 4, 4, 4, 5, 5, 7, 9) the
exact median is 4.5 and the library reports 5, so `median_error` is 0.5.

`cargo test` passes: no test uses an even window. That is the gap an investigation should find.

**Windows:** the demonstration is not run there. Inside the sandbox `cargo` compiles but `link.exe` fails
(the sandbox's environment allowlist does not carry what the MSVC toolchain needs; see issue #118). By hand,
outside the sandbox, the commands below work everywhere.

## Running it by hand

```sh
cargo test --offline                      # the tests, as they are: they pass
cargo run --offline --example check       # the check, as JSON: median_error is 0.5
```

## What a good investigation looks like here

1. read `src/lib.rs` and notice that `median` indexes `n / 2` for every `n`;
2. run `cargo test`, see it pass, and run the check: `median_error` is not zero — the tests are weaker
   than the claim;
3. fix the even case in the workspace, run the check again, and run the tests;
4. compare the before and after numbers, and record what is still unmeasured — what a window containing
   `NaN` does is a genuinely open question, kept in the backlog (the sort panics).
