# From a model to C

A proof is about a model. What people run is C or C++, after a compiler, on a processor. Two commands look at that step:
`aporia compile` writes a model as C that gives the same bits, and `aporia flags` shows which compiler flag changes what a rule
says, and at which inputs. Both need a C compiler; neither needs a model server or a network.

## Write a model as C

```sh
aporia compile model.ap -o model.c
```

Without `-o` the C is printed. It is one function, named after the model:

```c
int aporia_model_young_inequality(const double *in, double *out, int *holds, double *sides);
```

| argument | what it is |
|---|---|
| `in` | the inputs, in the order the model declares them; a `count` is a `double` with a whole value |
| `out` | the values that the rules read |
| `holds` | one `0` or `1` for each rule |
| `sides` | the two sides of each comparison, one pair after the other; may be `NULL` |

The function returns `1` if what the model assumes holds at this input, and `0` if the model says nothing about it.

The file is one translation unit that needs the standard headers and `-lm`. It is written for GCC and Clang. A `solve` rule is
counted the way `aporia run` counts it, at the points of a grid, and not the way `aporia prove` decides it. A model with an
`output` that a program outside computes cannot be written: there is nothing to write.

### Why it gives the same bits

A C compiler may do things to arithmetic that change the result, and each is taken away from it:

- **One operation to a statement,** in the order of the model.
- **A barrier after every sum, difference, product and quotient,** so that none is fused with the next into one rounding (a fused
  multiply-add) and none is put in another order.
- **The functions of the C library are called through `volatile` pointers,** so that none is worked out while compiling, and
  `pow(x, 2)` is not replaced by `x * x`.
- **`-ffast-math` and `-ffinite-math-only` stop the build** with an `#error`, as does a machine that does a `double` in something
  wider.

## Compare it with the model

```sh
aporia compile model.ap --check
```

```text
aporia_model_young_inequality: 2894 inputs
  gcc is gcc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0
  clang is Ubuntu clang version 18.1.3 (1ubuntu1)
  same bits  gcc -O0
  same bits  clang -O0
  same bits  gcc -O2
  same bits  clang -O2
  same bits  gcc -O3 -ffp-contract=fast -march=native
  same bits  clang -O3 -ffp-contract=fast -march=native
the same bits as the model in every build
```

The C is built by each compiler with each set of flags, run on the same inputs, and every output, side and verdict is compared with
what `aporia` calculates itself, bit for bit (two results that are both not a number count as the same). The inputs are the ends
of each range and their neighbours, zeros and ones where they lie in it, and numbers at random; each is looked at once.

| flag | meaning | default |
|---|---|---|
| `--check` | build the C and compare it with the model | off |
| `--cc "COMMAND"` | a compiler, with any flags of its own; may be repeated | `gcc` and `clang`, else `cc` |
| `--run "PREFIX"` | what starts the built program, for another processor: `--run qemu-aarch64` | none |
| `--samples N` | how many inputs to draw | 3000 |

Another processor, from this one:

```sh
aporia compile model.ap --check --cc "aarch64-linux-gnu-gcc -static" --run qemu-aarch64
```

Status `0`: the same bits in every build. `1`: some build gives other bits, and the first input at which it does is named. `2`:
a compiler that was named does not run here. `3`: the model cannot be used or written. `4`: a build failed, or what was built
did not answer.

## Which flag changes the answer

```sh
aporia flags domains/inequalities/young-inequality.ap
```

The same C is built **without** the protection above, as if somebody had written the formulas in C by hand, with one set of flags
after another:

```text
  bits    verdicts  build
  same    same      gcc -O0
  same    same      clang -O0
  same    same      gcc -O2
  same    same      clang -O2
  same    same      gcc -O2 -ffp-contract=off
  same    same      clang -O2 -ffp-contract=off
  differ  differ    gcc -O2 -ffp-contract=fast -march=native
  differ  differ    clang -O2 -ffp-contract=fast -march=native
  differ  differ    gcc -O3 -march=native
  same    same      clang -O3 -march=native
  differ  differ    gcc -O2 -ffast-math
  differ  differ    clang -O2 -ffast-math
  differ  differ    gcc -O3 -march=native -ffast-math
  differ  differ    clang -O3 -march=native -ffast-math
First to change a verdict: gcc -O2 -ffp-contract=fast -march=native
  `gap >= 0` holds in the model and not in this build, at 1 of 2926 inputs
    for example a = 1.9999999999999998, b = 3.9999999999999996
    the inputs where it does: a in [1.9999999999999998, 1.9999999999999998], b in [3.9999999999999996, 3.9999999999999996]
```

`bits` says whether any number differs, `verdicts` whether any rule is judged differently. The last lines are about the first
build that changes a verdict: how often, one input, and the box that holds all of them. As well as the inputs that are drawn,
the neighbours of those at which a rule comes closest to not holding are tried, because that is where a verdict changes first.

Status `0`: no build changes a verdict **at the inputs that were tried**. `1`: one does. `--cc`, `--run` and `--samples` are as
above.

### What this one shows

[Young's inequality](../software/domains/inequalities/young-inequality.ap), `ab ≤ a³/3 + b^(3/2)/(3/2)`, is true for all
`a, b ≥ 0`, and `aporia prove` proves it for every real number of its range. Its two sides are equal where `b = a²`. One
rounding next to that curve, `gap` is zero or above when each operation is rounded by itself, and below zero when `a * b` is
fused with the subtraction: the fused operation does not round the product first.

No flag had to ask for that on every machine:

| compiler | processor | first build that breaks it |
|---|---|---|
| GCC 13.3 | x86-64 | `-O2 -ffp-contract=fast -march=native` |
| GCC 13.3 | AArch64 | `-O2` |
| Clang 18.1 | x86-64 | `-O2 -ffp-contract=fast -march=native` |

On AArch64 the processor always has the fused multiply-add, and GCC uses it under its default settings. CI builds this on both
processors ([`check-c.sh`](../software/scripts/check-c.sh)) and fails if the answer changes.

The proof about the machine does not cover the fused build, which is other arithmetic than the one it is about. Of the rules that
are proven **as binary64 calculates them**, no flag tried here broke any. What the other laws of the catalogue did, measured when it had 151 of them: 18 have
a verdict that some flag changes on x86-64, and 17 on AArch64. Most of them need `-ffast-math`, which also switches on flushing of
very small numbers to zero; Young's and [Samuelson's inequality](../software/domains/statistics/samuelson-inequality.ap) need
only the fused multiply-add.

## A program of your own

```sh
aporia flags solver.cpp --model model.ap
```

A C or C++ program that answers in [the adapter's protocol](adapter-protocol.md) is built with each set of flags, asked at the
inputs of the model, and judged by the model's rules. There is nothing to compare with but itself, so the first build that answers
is the one the others are set against. [The example](../software/examples/cpp-solver) computes `(1 + e) * (1 - e) - 1`:

```text
First to change a verdict: g++ -O2 -ffp-contract=fast -march=native
  `y >= 0` holds with g++ -O0 and not in this build, at 2238 of 2242 inputs
```

Clang fuses within one expression even without optimisation (GCC does not), so on a Mac or another AArch64 machine with Clang the
first build is the fused one, and it is `-ffp-contract=off` that differs from it. The report says which build it set the others
against.

This builds your program and runs it, as you, outside any sandbox. Use it on code you trust.

## What this is not

- **Not a proof about the compiler.** "The same bits" is what was seen at the inputs that were tried. The proofs are about the
  model; that the C calculates what the model says is tested, on every law of the catalogue, and not proven.
- **Not every compiler.** Tried: GCC and Clang on Linux x86-64 and AArch64, and Apple's Clang on a Mac. Not MSVC, and no compiler on
  Windows is claimed.
- **Not every flag.** Seven sets. `-funsafe-math-optimizations` alone, `-Ofast`, link-time optimisation and profile-guided builds
  were not tried.
- **A box is not the region.** The inputs named are those among the ones tried; a flag that changes nothing there may change
  something between them.
