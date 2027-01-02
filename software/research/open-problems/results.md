# Results

**Of fifty open problems drawn at random, none was settled.** That is what was [predicted](predictions.md). For seven, APORIA
decided a finite part; for the other 43 it could not even state one. Nothing below is claimed to be new mathematics.

## The seven finite parts

Every answer is from `aporia decide`. "Found" means the values were put back into the model; "none" means a refutation that
the separate checker accepts. The numbers are in [`results.jsonl`](results.jsonl).

| # | problem | what was decided | what it says about the problem | time |
|---|---|---|---|---|
| 3 | Untouchable numbers | each odd n from 7 to 57 is the sum of the proper divisors of a number below 256; 59 is of none below 256 | nothing: 59 only needs a larger number than an input may have | 2 s |
| 16 | Green 62, products of two primes | for the 23 odd primes up to 251 listed in the results, every residue is such a product; for the others up to 191 some are not (a brute force gives the same list) | nothing: the question is about all large p | 45 s |
| 29 | Green 72, no three in a line | 2N points for each N from 3 to 14; N = 15 was not decided in the time | nothing: the question is whether some larger N fails | 15 min |
| 35 | OEIS A262824 | every n up to 2000 is w² + x³ + 2y³ + mz³, for m = 3, 4, 5, 6 | nothing: the question is about every n | 11 min |
| 42 | W(3, 22) = 464 | W(3, k) for k = 3 to 11: 9, 18, 22, 32, 46, 58, 77, 97, 114, each with a colouring one short of it and a refutation at it; k = 12 was not finished | nothing about k = 22. The nine values are the ones [Wikipedia](https://en.wikipedia.org/wiki/Van_der_Waerden_number) lists | 15 min |
| 45 | Consecutive primes in progression | 3, 5, 7 and 251, 257, 263, 269 are such runs; no five consecutive primes below 500 are, with a difference of 2, 4, 6, 12 or 30 | nothing: such runs are long known | 4 s |
| 47 | An odd covering system | no covering with distinct odd moduli that divide 45, 105 or 225; not decided for the divisors of 315 up to 255 | nothing. In all four cases the reciprocals of the moduli add up to less than 1, so that no residues can cover: one line of counting, which the solver cannot do | 5 min |

## The other 43

| why not even a finite part | how many |
|---|---|
| about all sets, graphs, spaces or theories of a kind, which the language has no values for | 16 |
| about a limit, a growth rate or all large numbers | 10 |
| needs analysis or complex vector spaces | 7 |
| a definition that the statement does not give, not looked up | 4 |
| a best value over infinitely many arrangements | 2 |
| whole numbers beyond 2^53 | 2 |
| says there are infinitely many, or needs all expressions of a size | 2 |

These reasons were judged from the statement, before anything was tried, and were not tested.

## What the run says about the tool

- **The language is the limit, before any solver.** 43 of 50 cannot be entered. Sets, graphs of every size, functions and
  quantifiers over all numbers are what open problems are made of.
- **`decide` cannot count.** It gave up on a covering that the sum of the reciprocals rules out at once. A solver that reasons
  clause by clause needs exponentially long proofs for such things ([Haken 1985](https://doi.org/10.1016/0304-3975(85)90144-6),
  for pigeons and holes).
- **Small values of finite questions come out quickly**, with proofs: nine van der Waerden numbers, all but the last in under
  5 seconds each.

## How the run went, including what does not flatter it

- **The tool changed during the run, twice**, and the seven were then run again on one binary (commit `181f50c`):
  `decide` learned to take an `or` over many inputs (which #47 needs, as predicted), and to evaluate only the part of a model
  that a rule is made of (#45 and #47 did not finish without it).
- **The script was wrong twice.** It wrote inputs with one value, which the language refuses, for #16 and #35; both were run
  again after the script was corrected. For #45 it first used loops, which was too slow, and was rewritten with plain rules.
- **A prediction was wrong in the cautious direction:** for #45, runs of three were expected and no more.
- **The same agent** built the tools, predicted and attempted. It is not an independent judge of what "cannot be written".
- **Time:** at most 15 minutes of machine time each, on 4 cores, one solver thread.

```bash
python3 -I attempt.py ../../target/release/aporia 3 16 29 35 42 45 47
```
