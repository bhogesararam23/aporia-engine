# Two or three results, put together

Results from fields that do not read each other, combined and tried on our own ground before anything was planned. The
[frontier](../../../documentation/frontier.md#put-together) has all of the ideas, with what comes nearest to each. All
numbers are from 26 December 2026, Python 3.13, four cores.

| what was put together | script | what came out | then |
|---|---|---|---|
| a list of differences + the way fuzzers group crashes | `kinds.py` | five examples show a broken result in 77 to 80% of the hard cases, and in 12 to 30% in any order | [built](../../../documentation/agent-workbench.md#what-else-a-change-alters) (#222) |
| old against new + rounding each operation a little differently | `noise.py` | finds 12 of 12 mistakes, calls 2 of 13 harmless rewrites different, and nobody chose a tolerance | planned (#223) |
| several attempts + an input that splits them + one question | `question.py` | one question is enough in 47 to 48% of the cases, and in 27 to 28% with any input | planned (#224) |
| every way to analyse + a conclusion in words | `forks.py` | the best of 24 ways finds something in 19% of the studies where there is nothing | planned (#225) |
| two reviewers + counting animals | `overlap.py` | right for 57 defects, wrong in half of the draws of ten | left out |
| a judge who does not know whose work it is | `blind.py` | fewer false claims (1 instead of 10 of 30) and fewer true ones (9 instead of 29); a t-test beats both | left out |

## The broken one among the wanted ones

Take a function with a defect as *old* and as *new* the right function with another small mistake in it. That is a common
kind of bad repair: it does what was asked and breaks something else. The two differ on many inputs, and most of these
differences are wanted. A person looks at a few. Do they see a broken one?

There are 181 and 186 such changes, with two seeds, from the 164 functions of [`../change-sweep`](../change-sweep/README.md). The chance
that one of the first N examples is a broken result:

| order | N = 1 | 3 | 5 | 10 |
|---|---|---|---|---|
| any | 26, 22% | 48, 50% | 68, 60% | 80, 73% |
| shortest first | **41, 39%** | 60, 60% | 66, 70% | 75, 76% |
| one of each kind of result | 18, 14% | 74, 76% | 87, 83% | 92, 91% |
| one of each path | 13, 17% | **76, 78%** | **88, 88%** | **95, 95%** |
| one of each pair of both | 14, 14% | 73, 77% | 79, 86% | 88, 92% |

And for the third of them in which at most a tenth of the changed results are broken:

| order | N = 1 | 3 | 5 | 10 |
|---|---|---|---|---|
| any | 7, 2% | 16, 10% | 30, 12% | 41, 23% |
| shortest first | **48, 38%** | 64, 57% | 71, 70% | 71, 73% |
| one of each kind of result | 5, 2% | 66, 63% | 75, 68% | 80, 77% |
| one of each path | 0, 0% | 61, 62% | **80**, 78% | **89**, 87% |
| one of each pair of both | 5, 2% | **66, 67%** | 77, **80%** | 89, **92%** |

The first group is the largest, and that is what the change was meant to do. So a single example must not come from the largest
group, and with three or more the groups win.

## The tolerance nobody has to choose

Thirteen rewrites that change nothing but the rounding, and twelve small mistakes, on 100 inputs each. The floor is how far
a result moves when each operation is rounded a little differently, twenty times. A difference counts when it is ten times
as large as the floors of old and new together.

| a difference counts when it is | harmless rewrites called different, of 13 | mistakes found, of 12 |
|---|---|---|
| more than 0 | 13 | 12 |
| more than 1e-12 | 6 | 11 |
| more than 1e-9 | 2 | 9 |
| more than 1e-6 | 1 | 8 |
| above the floor, moving only the inputs | 4 | 12 |
| above the floor, moving every operation | **2** | **12** |

The two are rewrites of a chaotic map, where every rounding leads somewhere else. This works for numbers of plain Python. For
compiled code the operations have to be moved by a compiler such as Verificarlo.

## One question for up to eight attempts

Eight versions of a function that all behave differently. Each of them is the wanted one in turn, and a person who always knows
the right answer is asked "what should `f(x)` give?" until one is left. 82 functions in both seeds.

| the input is | questions needed | one is enough |
|---|---|---|
| any on which some differ | 2.5, 2.4 | 28, 27% |
| the one whose answers split the attempts best | **1.9, 1.9** | **47, 48%** |

## The best of 24 ways

Simulated studies with two groups, and 24 ways to compare them: what counts as an outlier, mean or median, logarithm or
not. 2,000 studies each.

| the groups differ by | one way, fixed before | the best of all ways | more than half of the ways |
|---|---|---|---|
| nothing | 4.6% | **19.4%** | 4.7% |
| 10% | 35% | 60% | 36% |
| 20% | 86% | 96% | 86% |

## Counting what is left

From how many defects two reviewers find both, one can estimate how many there are. The sweep finds 44 of 57 and the solver
47, both find 37: estimate 55.8, truth 57. That is good. But a change has a handful of defects and not 57. Drawn in groups of
ten, the estimate says that too few are missing in 35% of the draws and too many in 14%.

## A judge who does not know whose work it is

Qwen3-4B (Q4_K_M) on this computer, one word per answer, without thinking first. It sees five runs before and five after a
change, in percent. In 30 cases nothing had changed, in 30 the new version is really better by two standard deviations.

| | nothing changed, says "better" | really better, says so |
|---|---|---|
| told that it is its own change | **10 of 30** | 29 of 30 |
| told only P and Q | 1 of 30 | **9 of 30** |
| a t-test | 0 of 30 | 25 of 30 |

Knowing makes the model bold and not knowing makes it timid. Neither is a measurement, and the t-test is one line. So the
host works out whether two sets of runs differ, and nobody is asked.

The second trial: is this function right? 60 right and 60 defective ones, once alone and once with a note in which the author
says that everything was checked.

| | defective ones called wrong | right ones called wrong | told apart (0.5 is chance) |
|---|---|---|---|
| alone | 55 of 60 | 23 of 60 | 0.84 |
| with the note | 53 of 60 | 21 of 60 | 0.86 |

The note did nothing measurable. A published study with six models found that the description of a change does sway reviewers
([arXiv:2603.18740](https://arxiv.org/abs/2603.18740)), so this is about one small model and not about reviewers.

## What this does not show

The changes of `kinds.py` were put together by a program from planted defects in functions of a few lines, and they may
be easier or harder than a model's. The pairs of `noise.py` were chosen by us. `question.py` has a person who is never wrong and
never unsure. `forks.py` is a simulation whose world we wrote. `blind.py` asked one small model.

## Running it

```bash
python3 kinds.py 0 > results/kinds-seed-0.json
```

```bash
python3 noise.py > results/noise.json
```

`noise.py`, `forks.py` and `overlap.py` take seconds, `question.py SEED` three minutes, `kinds.py SEED` four. `blind.py` needs a model server and takes a
quarter of an hour. The functions
come from the data set of `../change-sweep` and run in processes of their own with limits. That is not a sandbox: read the
data first.
