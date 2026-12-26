# Three ideas, tried before they are planned

The [frontier](../../../documentation/frontier.md) lists things no product was found to do. Three of them could be tried
cheaply, without a model and without changing APORIA. This is what came out, including one that did not do well and one
that a simpler method does better.

## 1. Can a change be described by a short rule?

`defects.py` takes the 164 defects of [`../change-sweep`](../change-sweep/README.md) (HumanEvalPack, MIT). For each, up to
1,000 inputs are made from the documented examples, and both versions are run on them. From facts about each input
(length, sign, order, repeated values, the old result) the script chooses a rule of at most two conditions on half of the
inputs. It is scored on the other half: how often it is right, and how much of what changed it finds.

| seed | changes with enough changed inputs | of those, alter only some results | a rule right on 90% and finding 90% | on 99% and 99% |
|---|---|---|---|---|
| 0 | 145 | 101 | 48 | 30 |
| 1 | 148 | 99 | 47 | 33 |
| 2 | 145 | 99 | 47 | 36 |

*Alter only some*: fewer than 90% of the unseen inputs give another result. For the others "nearly everything" is the
description. Examples of rules, from seed 0: `repeats in argument 1 > 0` for a function that lists distinct values (right on all
unseen inputs), and `argument 1 % 2 == 1 and argument 1 > 2` for another, which is right on only 59% and must not be shown
as an answer.

**What follows:** worth building (#200), if the rule is shown with its two scores and is left out when they are low, which
is about every second time.

## 2. Does it help to know how strong a check is?

The same script changes the defective function again in up to 40 small ways (a `<` for a `<=`, a number one higher, `and`
for `or`). Mutants that behave like it on 200 inputs are dropped, and 124 functions with at least three others are left.
The strength of a set of examples is the share of mutants for which some example gives another result. No knowledge of what
is right is needed. If the number is good, examples that show the planted defect should be stronger than those that do not.

| examples | show the defect | ranked right by strength | ranked right by lines run |
|---|---|---|---|
| the first one | 77 of 124 | 73 to 74% | 68% |
| all of them | 113 of 124 | 62 to 67% | 64% |

*Ranked right*: of a pair, one that shows the defect and one that does not, how often the first has the higher number. A
coin gives 50%. With the first example, 7 functions had a strength of 0.8 or more and the defect was not shown.

**What follows:** not worth a line in the report. It is hardly better than counting the lines that ran, and a high number
would calm people who should not be calm. It can be one signal among others for #210.

## 3. Can the region be drawn in which a change alters a number?

`changes.py` has three small changes to numerical code that look harmless, and answers each request with the relative
difference between old and new. `aporia run` then looks for the region where that difference is larger than allowed. No
line of APORIA was changed for it.

```bash
aporia run drag.ap --program "python3 changes.py drag" --budget 300
```

`map.py` holds the atlas against the truth on a grid of 200 by 200, and against a plain rival: points at random, and every
place gets the answer of the nearest one (ten seeds, on 50 by 50 places).

| change | evaluations | called suspicious: had changed | of what changed: suspicious / unknown / trusted | undecided, of the whole area | rival: right, of the whole area |
|---|---|---|---|---|---|
| textbook root | 100 | 96.9% | 83.4 / 16.6 / 0 % | 17% | 95 to 98% |
| | 300 | 97.6% | 78.3 / 21.7 / 0 % | 22% | 97% |
| | 1,000 | 97.4% | 76.5 / 23.5 / 0 % | 24% | 97 to 98% |
| turbulent branch removed | 100 | 89.8% | 84.6 / 15.4 / 0 % | 42% | 94 to 97% |
| | 300 | 93.6% | 64.8 / 35.2 / 0 % | 49% | 97 to 98% |
| | 1,000 | 97.5% | 76.7 / 23.3 / 0.02 % | 28% | 98 to 99% |
| continuous for yearly interest | 100 | 91.6% | 82.2 / 17.8 / 0 % | 45% | 94 to 96% |
| | 300 | 95.7% | 75.3 / 24.7 / 0 % | 42% | 96 to 98% |
| | 1,000 | 97.5% | 67.0 / 32.9 / 0.1 % | 34% | 98 to 99% |

- **The question is a good one, and it can be answered.** What the instrument calls suspicious mostly is, and it hardly ever
  calls a changed place trusted.
- **Its map is not the best one.** It leaves 17 to 49% open, and more evaluations do not reliably shrink that. Between 21 and
  28% of its leaves have no evaluation in them. The rival has an answer everywhere and is right on 94 to 99%.
- **What the rival lacks** is a way to say where it does not know.

**What follows:** the map is worth having (#201). Before the instrument draws it, it has to beat the rival.

## What this does not show

The defects were put in by people into small functions, and the three numerical changes were written by us, with two inputs
each. Nothing here was tried on a model's changes or on a real project. The inputs for all measures come from documented
examples, and where there is none, nothing was measured.

## Running it

```bash
python3 defects.py --seed 0 > results/defects-seed-0.json
```

```bash
python3 map.py PATH/TO/aporia > results/map.json
```

The first takes about a minute and a half on four cores, the second half a minute. Measured on 26 December 2026 with Python
3.13. Each function runs in a process of its own with limits on time and memory. That is not a sandbox: read the data first.
