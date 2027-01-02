# From a guess to a theorem

"False at step = 0.07125" ends a conversation. "True exactly up to 0.04" is something to work with. This page is about the
second kind of answer: the condition under which a rule holds, a finite problem decided, the name of a number, and whether a closed
form is right.

## One investigation, from the guess to Lean

The guess: Euler's method on u' = -50u stays bounded for every step up to 0.08.

```
model euler_guess "Euler's method on u' = -50u stays bounded for every step up to 0.08" {
  input step in [0, 0.08]
  let growth = abs(1 - 50 * step)
  require growth <= 1
}
```

```sh
aporia prove euler.ap --lean euler.lean
```

```
rule   growth <= 1
  in the real numbers     proven for 50%, broken for 50%, undecided for less than 0.0001%
                          holds      step in [0, 0.039999961853027344]
                          undecided  step in [0.039999961853027344, 0.04000002145767212]
                          broken     step in [0.04000002145767212, 0.08]
                          exactly when  step <= 0.04
```

The guess is refuted, and what comes back with it is the right statement. `--lean` writes it as a theorem:

```
theorem exactly1 : ∀ step ∈ Set.Icc (0 : ℝ) 0.08, (Rule1 step ↔ step ≤ 0.04) := by
```

Lean proves it by linear arithmetic and takes nothing on trust from how the condition was found. The catalogue's own form of
this law, [`ForwardEulerStability`](../software/lean/Laws/ForwardEulerStability.lean), is built with all the others whenever
they change.

## Exactly when

Where a rule is false for some input, `aporia prove` looks for the condition under which it holds, in the real numbers:

| rule | over | exactly when |
|---|---|---|
| `a * 4 - gain > 0` (Routh and Hurwitz) | `a` in [0, 1], `gain` in [0, 4] | `gain < a * 4` |
| `b*b - 4*c >= 0` | `b` in [-2, 2], `c` in [0, 1] | `c <= b^2 / 4` |
| the chance of illness after a positive test is a half or more (Bayes) | prevalence in [0, 0.2] | `prevalence >= 0.5 * 0.05 / (0.99 - 0.5 * (0.99 - 0.05))`, about 0.048 |
| `n*n - 7*n + 10 > 0` | `n` a count up to 10 | `n <= 1 or n >= 6` |

- **Whole numbers and choices** are decided one by one, every one of them.
- **Otherwise the rule is solved for one input**, as on paper: sums, products and quotients by factors whose sign is shown,
  functions that rise or fall where their argument is, powers, minima and maxima, a quadratic by its two roots, and fractions
  over a shared denominator. Each step is an equivalence, and what a step needs, such as the sign of a factor that is divided
  by, is shown by interval arithmetic over the whole domain. A step whose condition cannot be shown is not taken.
- As a last guard the condition is tried against the rule at 2000 points, and dropped if they ever differ.

Of the catalogue's rules that are broken somewhere and have one or two inputs, 78 of 92 come back with a condition. A test
reads every condition of the catalogue back with the language's compiler and compares it with its law at some 50 000 points,
thousands of them next to the border.

What it does not do: a condition is only said where solving for **one** input reaches it, so a border such as the triangle
inequality, which is three conditions at once, is not found. It is about the real numbers: in binary64 arithmetic the border
can lie a rounding away. And it is checked by Lean only where both the rule and the condition are **linear** in the inputs,
which is 13 laws of the catalogue; elsewhere its ground is the steps that were taken, and the points that were tried.

In `--json` it is `holds_exactly_when`, with the `condition` and whether it was `shown_by` `solving` or `every value`.

## A finite problem, decided completely

Two colours on the lines between 6 points: is there a colouring without a triangle in one colour? The model says each
triangle as one rule ([the file](../software/examples/finite/ramsey-3-3-on-6.ap)):

```
  require e12 != e13 or e13 != e23
```

```
none: there are no values of the 15 inputs at which every rule holds
  proven: 40 clauses, refuted in 20 steps that a checker which shares nothing with the solver accepts
```

On [5 points](../software/examples/finite/ramsey-3-3-on-5.ap) a colouring is found, and with that the Ramsey number
R(3,3) is 6. The [examples](../software/examples/finite) also show that a binary code of length 5 in which every two words
differ in 3 places has 4 words and no more, and that 7 pigeons do not fit into 6 holes. [How to use it](cli.md#aporia-decide).

How far it goes, measured on this machine: R(3,4) = 9 and 10 pigeons in 9 holes are refuted (13 s for the pigeons);
R(3,5) = 14 is not, and the command says that it gave up. The clauses can then be written out for a stronger solver, and
its proof checked here if it uses no deletion lines and no resolution asymmetric tautology steps.

There is no Lean theorem for these yet.

## A number is recognised

```sh
aporia recognise 1.6449340668482264365
```

```
1.6449340668482264365 = pi^2 / 6
  a conjecture: it agrees to all 20 digits given. 4.5 of them are what the whole numbers in it take,
  2.2 what choosing it among the 158 forms tried takes, and 13.3 are left over.
```

A thousand random numbers of twenty digits were given to it, and none was recognised. [How to use it](cli.md#aporia-recognise).

## A closed form is checked

```sh
aporia antiderivative "2 / sqrt(3) * atan(tan(x / 2) / sqrt(3))" --of "1 / (2 + cos(x))" --from 0 --to 6
```

```
wrong: 2 / sqrt(3) * atan(tan(x / 2) / sqrt(3)) is not an antiderivative of 1 / (2 + cos(x)) for x from 0 to 6
  it breaks near x = 3.14159265: it is not shown to be defined there, and may jump
  right from 0 to 3.14159265 and from 3.14159266 to 6, with a constant that may differ from one part to the next
```

[How to use it](cli.md#aporia-antiderivative). Derivatives are what is checked; sums and limits in closed form are not yet.

## And open problems

The measure of all this is [fifty open problems drawn at random](../software/research/open-problems/results.md), with the
prediction written down before anything was tried. None was settled.
