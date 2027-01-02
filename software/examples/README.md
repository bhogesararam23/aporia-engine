# Examples

Two kinds: small projects for the agent to investigate, and programs for the instrument to question. To see the first
kind at work without setting anything up, run `aporia demo`.

- [Projects for the agent](#the-agents-demonstrations)
- [Programs for the instrument](#programs-for-the-instrument)

## Programs for the instrument

These files are **not** part of APORIA. They are the other side of a boundary: programs that answer
what APORIA asks and know nothing about why it asked. Each one demonstrates a different property of
that boundary, which is the only reason to add a language to this repository.

| file | language | what it demonstrates |
|---|---|---|
| `beam.py` | Python 3, standard library only | a program that shares no code with APORIA still satisfies the protocol, including the number encoding APORIA's own Rust example gets for free |
| `beam.ap` | Aporia DSL | a model whose output has no computing instruction — the declaration the programs above answer |
| `cpp-solver/solver.cpp` | C++17, standard library only | three things only native code has: the compiler is part of the arithmetic (the same source, built with and without fused multiply-add, answers differently and gets the opposite verdict), a native program can die by signal, and a program that honours the user's locale can write `1,25` where JSON needs `1.25` |
| `cpp-solver/fma.ap` | Aporia DSL | the model `solver.cpp` answers: `require y >= 0` holds for the strict build and fails for the fused one |

The Rust example program lives with the crate that owns the boundary,
`software/crates/aporia-adapter/src/bin/example_solver.rs`, because it is also the fixture that
crate's tests drive.

## The agent's demonstrations

`agent-demo/` (Python), `agent-demo-node/` and `agent-demo-rust/` are small projects for `aporia agent` to
investigate. Each has a real defect that its own tests pass over. **What the defect is stands here and in
`transcripts/`, never inside the projects**: an agent reads everything in the project it is given, and until
run 25 (`documentation/live-model.md`) each README, a comment and a scripted transcript told it the answer.
A test, `the_demonstrations_do_not_give_their_defect_away`, keeps it that way.

| project | the defect | how it shows |
|---|---|---|
| `agent-demo` | `integrate` continues from the last sample back to the first, which adds a closing segment of -0.5 on `x^2` over `[0, 1]` | the error goes to -0.5 and does not shrink. Corrected, it is 0.0026 at `n = 9` and 0.00016 at `n = 33`, and `observed_order` is 2 |
| `agent-demo-node` | `summarize` divides by `n` (the population variance) where the README promises the sample variance | `variance_error` is -0.571: the pipeline says 4, the sample variance is 32/7 |
| `agent-demo-rust` | `median` returns `sorted[n / 2]` for every `n`, the upper middle reading of an even window | `median_error` is 0.5: the exact median is 4.5 and the library says 5 |

`transcripts/<project>.json` is the scripted session the tests replay with `--provider scripted:PATH`; it is a
test double, not a model. What each leaves open for the backlog: non-uniform grids; how the two estimators
differ as the sample grows; a window that contains `NaN` (the sort panics).

**Windows:** the demonstrations run there with `--allow-degraded-sandbox`, because toolchains such as `cargo` and `node` do not run
inside the Windows container yet ([what works today](../../documentation/status.md)).

## Finite problems

The models in `finite/` are for [`aporia decide`](../../documentation/cli.md#aporia-decide): the Ramsey number R(3,3), the
largest binary code of length 5 and distance 3, and the pigeonhole principle.

## Running one

```sh
cargo build --release -p aporia-cli
./software/target/release/aporia run software/examples/beam.ap \
    --program "python3 software/examples/beam.py" --budget 60
```

On Windows, `python3` may be a Store alias that does not execute; `python` or `py -3` will. Replace
the program with the Rust one to compare the two answers:

```sh
aporia run software/examples/beam.ap \
    --program "target/release/aporia-example-solver.exe" --budget 60
```

Both produce the same Trust Atlas, because both produce the same bytes. That is the property
`software/crates/aporia-adapter/tests/python_program.rs` asserts, and the contract behind it is
[`../../documentation/adapter-protocol.md`](../../documentation/adapter-protocol.md).

### The C++ example, run

```sh
c++ -O2 -ffp-contract=off  -o solver-strict software/examples/cpp-solver/solver.cpp
c++ -O2 -ffp-contract=fast -march=native -o solver-fused software/examples/cpp-solver/solver.cpp
aporia run software/examples/cpp-solver/fma.ap --program ./solver-strict --budget 400   # nothing suspicious
aporia run software/examples/cpp-solver/fma.ap --program ./solver-fused  --budget 400   # SUSPICIOUS regions
```

Same source, same model, one compiler flag, opposite verdicts. Note what the instrument says about the
first run: the numerical and differential channels did not run (they compare the model's own evaluations,
and an external program has none), so "nothing suspicious" is stated as limited to what ran. On AArch64
GCC contracts by default, so the "same" build differs between an x86-64 and an ARM machine. The tests are
`software/crates/aporia-adapter/tests/cpp_program.rs`: each build agrees with Rust's own arithmetic
(`a * b - 1.0`, and `mul_add`) to the last bit.

## What an example program has to get right

Nothing here is APORIA-specific plumbing. It is one line in, one line out, and four rules:

1. Read a JSON object per request, answer with one per response, **flush after every answer**.
   A pipe is block-buffered, so an unflushed answer is indistinguishable from a hang.
2. One value per declared output, in declaration order. A wrong count is a protocol error, and the
   run stops rather than guessing which value was meant.
3. A value that left the reals is the **string** `"NaN"`, `"Infinity"` or `"-Infinity"`. The bare JSON
   tokens are not the protocol, and a refusal (`{"error": …}`) is not a NaN either — a refusal voids
   the run.
4. Report your own work as `steps` if you know it. Absent means 0, and 0 is not nothing: it is what
   the program said.
