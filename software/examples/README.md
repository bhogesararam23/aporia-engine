# Example programs

Files here are **not** part of APORIA. They are the other side of a boundary: programs that answer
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
