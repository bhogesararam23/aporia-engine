# APORIA in Lean

A project for [Lean](https://lean-lang.org) 4.37.0 with Mathlib of the same version. It holds

- **a checker** for rules about real numbers, written in Lean and proven there (`Aporia/`),
- **the 151 laws** of the [catalogue](../../documentation/domains.md) as statements in Lean, with their theorems (`Laws/`, written by
  `aporia prove --lean`), and
- **proofs by hand** for the laws that bounds cannot decide (`Proofs/`).

[LAWS.md](LAWS.md) says for each law what is proven and by what. What Lean's kernel accepts depends on Lean and on the statement.
It does not depend on APORIA, on this checker's author, or on a compiler: `Audit.lean` fails if a theorem rests on any other
axiom than Lean's own three (`propext`, `Classical.choice`, `Quot.sound`). On 27 December 2026 it counted 1762 theorems.

## Checked by other checkers than Lean's own

Lean ships checkers that read an export of the proofs. A workflow gives every theorem, and all that it rests on, to each of them in a
job of its own (`lean.yml`, started by hand with `kernels`). On 1 January 2027, on a runner of GitHub's with 16 GB:

| checker | result | time | most memory |
|---|---|---|---|
| `con-ron` | accepts, 743,861 declarations | 4 min | 7 GB |
| `con-leche` | accepts, 743,861 declarations | 7 min | 9 GB |
| `nanoda` | accepts | 13 min | 10 GB |
| `leanchecker`, Lean's kernel on the export | accepts | 45 min | 10 GB |

The hardened build of Lean's kernel and `lean4lean` take longer. What they said is recorded in
[#285](https://github.com/bhogesararam23/aporia-engine/issues/285). Every push to this project also shows each of the six an export with
one digit changed, which it has to refuse.

## Check it yourself

You need neither APORIA nor Rust. With Lean's version manager `elan` installed:

```bash
cd software/lean && lake exe cache get
```

```bash
lake build
```

```bash
lake env lean Audit.lean
```

The first command fetches the compiled Mathlib, which is several gigabytes. The second takes about ten minutes on four cores. Without Lean on your computer: the workflow `lean` does the same on
every change, and started by hand on GitHub with a text, it compiles that text against these versions.

## Your own model

`aporia prove model.ap --reading real --lean software/lean/Model.lean` writes one here, and this checks it:

```bash
lake env lean Model.lean
```

Lean says something only when it does not accept a theorem. With `#print axioms Aporia.Name.claim1` at the end of the file it also
says what the theorem rests on.

## How the checker works

| file | what is in it |
|---|---|
| `Aporia/Interval.lean` | bounds of real numbers as whole numbers of units of 2⁻³²⁰, and why they hold |
| `Aporia/Elementary.lean` | `exp`, `log`, `sin`, `cos` and π from Taylor's polynomials with their remainders |
| `Aporia/Decide.lean` | the language `Ex` for formulas, and a search that halves a box until every part is settled |
| `Aporia/Slope.lean` | rules whose sides come close: where their difference only rises or falls, one end is enough |
| `Aporia/Program.lean` | assignments and loops, and a loop with `n` rounds for all `n` in one pass |
| `Aporia/Examples.lean` | rules that it accepts, and false ones that it does not |

A theorem says on which range a rule holds, or is broken, and how often the checker may halve that range. `decide +kernel` has Lean's
kernel carry it out, and `Rule.bySearch` says that what comes out is true. A lemma called `meaning1` says that the checker's formula
is the rule of the statement.

## What a statement says

`Rule1` is the model's text, line by line. In Mathlib every function has a value everywhere: `x / 0`, `√(-1)` and `log 0` are 0. In a
model they have none, and a rule that needs one does not hold. So the statement demands as well that the divisor is not 0, that
nothing negative is under a root, and so on. A loop is an iterate `f^[n]`. A differential equation speaks about every function that
fulfils it, which would be true of an equation without a solution too. Units are not in Lean; APORIA checks them before.

## What is not here

- Three laws are stated and not proven: the cubic with three solutions, the pendulum, and Lotka and Volterra's equations.
- For a law with a border, both sides are proven up to a small distance from it, about a ten-thousandth of the range. With two inputs or
  more, a theorem speaks about the largest box of each kind, and `aporia prove` knows more than that.
- The proofs are about real numbers. What binary64 makes of a rule is not in Lean.
