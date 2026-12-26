# Old results, tried on our own ground

Some things were shown to work years ago and are in hardly any tool that a person uses. The
[frontier](../../../documentation/frontier.md#proven-and-hardly-used) lists the ones near to APORIA. Eight could be
tried here, without a model. Five earned a place on the roadmap, and three did not do what was hoped. All numbers are
from 26 December 2026, Python 3.13, four cores.

| what was tried | script | what came out | then |
|---|---|---|---|
| a solver looks for the input that differs | `solver.py` | 53 or 54 of 57 hidden defects together with the sweep, which alone shows 43 or 44 | planned (#218) |
| the worth of "no difference" | `silence.py` | the rule of three was broken by at most 6 of 864 changes | planned (#212) |
| looking after every pair of runs | `peeking.py` | 24% false alarms with a t-test, 3% with a bet | planned (#214) |
| asking the same test data 300 times | `feedback.py` | 63% where 50% is true; a sealed set says 50% | planned (#215) |
| a solution that was made up | `order.py` | finds 12 of 12 planted mistakes | planned (#216) |
| the ladder | `feedback.py` | protects, and slows real progress | left out |
| old and new at the same time | `duet.py` | no better than taking turns, here | left out |
| 21 general properties | `relations.py` | 15% of the defects break one | left out |

## A solver looks for the input that differs

[CrossHair](https://crosshair.readthedocs.io) (MIT) runs both versions of a function with symbolic values and asks the
solver Z3 for an input on which they differ. Eight seconds each, on the 164 right and defective functions of
[`../change-sweep`](../change-sweep/README.md).

| compared | an input that differs | all paths exhausted | nothing found | no answer | types unknown |
|---|---|---|---|---|---|
| right with defective | **139** | 0 | 9 | 5 | 11 |
| right with itself | 0 | 11 | 140 | 2 | 11 |

Beside the sweep, for the defects that the documented examples do not show:

| examples known | not shown by them | the sweep | the solver | either |
|---|---|---|---|---|
| only the first | 57 | 43 or 44 | 47 | **53 or 54** |
| all | 13 | 12 | 11 | **13** |

They miss different things: the sweep needs an example with something in it to vary, and the solver needs types. It never
called a function different from itself. "The same" it can say rarely. Some of its inputs are ones that nobody would use,
such as a string of zero bytes.

**A proof holds for the types it was given.** In the first run the script called an argument a float because the examples
have `3` and `3.6`. For floats alone the two versions of `Python/92` *are* the same, and the tool said "all paths
exhausted" about a real defect. With `int or float` it finds the difference. So the report must name the types beside the
word "same", and never say "proved" without them.

## The worth of "no difference in N inputs"

If N inputs that were drawn alike show nothing, then with 95% confidence fewer than 3 in N such inputs differ. Held
against the six runs of the sweep: after 10, 30, 100 and 300 silent inputs, more than that differed later in 6 of 864, 3
of 862, 3 of 857 and 2 of 848 changes. So the rule holds. What it does not say: 33 times a defect stayed silent to the
end, because the inputs that are made are not all the inputs there are. The sentence in the report has to have both
halves.

## Looking after every pair of runs

Old and new are timed in pairs, and somebody looks after each pair and stops when it is "significant". 2,000 simulated
sessions of up to 100 pairs, a run varies by 5% and one in twenty is disturbed.

| new is really faster by | t-test after every pair: says different | the bet: says different, after (median) | one look after 100 pairs |
|---|---|---|---|
| 0% | **24%** | 3% | 5% |
| 2% | 51% | 25%, 50 pairs | 19% |
| 5% | 93% | 98%, 31 pairs | 78% |
| 10% | 100% | 100%, 12 pairs | 100% |

The bet uses only which of the two was faster, so a disturbed run does it no harm. For a real 5% it needs 31 pairs and is
right more often than one look after a hundred.

## Asking the same test data again and again

A thousand yes-or-no questions, 300 attempts, 40 repeats.

| world | what the agent is told | on the used data | on sealed data, opened once | truth | useless changes kept |
|---|---|---|---|---|---|
| there is nothing to find | the score | **62.6%** | 50.0% | 50% | |
| | the ladder | 53.4% | 50.0% | 50% | |
| real progress in small steps | the score | 78.9% | 75.8% | **76.0%** | 8.4 |
| | the ladder | 66.2% | 62.6% | 63.0% | 0.5 |

The ladder, a published rule that answers only to a real step, keeps chance out. It also keeps out most of the real
progress. A set that is opened once costs nothing on the way and gives the honest number in both worlds.

## A solution that was made up

A Crank-Nicolson solver of a dozen lines, right, and with twelve mistakes people make. Its error has to fall by four when the
grid is halved.

| check | mistakes found, of 12 |
|---|---|
| the answer settles when the grid is refined | 3 |
| within 1% of a known solution on one ordinary grid | 6 |
| the error falls as fast as it must | **12** |

Five mistakes pass both of the first two: a grid that is off by half a cell, a source or a boundary taken one step too
early, the wrong end at one side, and a time that is off by one step. The right solver passes all three. The mistakes were
chosen by us, before the checks were run and none was taken out.

## What did not work here

- **Old and new at the same time.** Three runs with three busy processes beside them. Typical error for two equal programs:
  4.3, 2.8 and 4.2% at the same time; 2.3, 6.7 and 2.8% in turn; 5.3, 5.6 and 14.2% one after the other. Better than one
  after the other, and no better than taking turns. The paper measured in clouds, which we did not.
- **General properties.** From 21 properties (the order does not matter, the result is sorted, ...) those are taken that a
  right function has on 200 inputs. On other inputs the defective version breaks one in 18 of 119 functions, and the
  right one in 3. With another seed 17 of 117 and 2. Seven functions ran out of time or memory.

## What this does not show

Two of the trials are simulations, whose worlds we wrote ourselves. The defects are small ones that people put into small
functions. The solver has mistakes we thought of. No model took part in any of it.

## Running it

```bash
python3 peeking.py > results/peeking.json
```

```bash
python3 solver.py PATH/TO/crosshair > results/solver.json
```

`peeking.py`, `feedback.py`, `order.py` and `silence.py` take seconds. `duet.py SEED` takes 50 seconds and needs a
machine that does nothing else, `relations.py` two and a half minutes, `solver.py` about a quarter of an hour and `pip
install crosshair-tool` (0.0.118 here). The functions run in processes of their own with limits. That is not a sandbox:
read the data first.