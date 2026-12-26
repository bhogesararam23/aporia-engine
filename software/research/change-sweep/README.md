# Would a sweep have shown it?

A model changes a function, runs a command or two, sees nothing wrong, and says it is done. Both failures of the
[field trial](../../../documentation/field-trial.md) altered results that had been right before. In one of them nobody
tried such an input; in the other, one of the 4,965 was on the screen and was taken for correct. The obvious remedy is to run the old and the new function on
many more inputs and to show where they differ. Before building that into the agent this directory asks what it would
be worth.

## The question

Given a change that is wrong, and that the examples in the function's own documentation do not show to be wrong: how
often does running both versions on inputs made from those examples show it?

## The data

`humanevalpack-python.json` is the Python split of [HumanEvalPack](https://huggingface.co/datasets/bigcode/humanevalpack):
164 small functions, each with a version into which a person put a defect, with tests that pass on the one and fail on
the other. Here the right version stands for the code before a change and the defective one for the code after it.

The functions, their documentation and tests are OpenAI's HumanEval (MIT, `LICENSE.HumanEval`, as in its package on
PyPI). The defects come from the OctoPack paper (Muennighoff and others, [arXiv:2308.07124](https://arxiv.org/abs/2308.07124)),
whose dataset card gives the licence as MIT. `fetch.py` wrote the file, with only the fields used here, and checks its
hash.

## What is done

1. The documented examples (`example_test`) are run on both versions. If one of them comes out differently, a person or
   a model who runs the examples sees the change is wrong, and there is nothing to add.
2. For the others, up to 1,000 inputs are made from the examples by one to three small changes of the same type: a number
   a little larger, a letter taken out, a list shortened. Nothing is taken from the hidden tests or from the code.
3. Both versions are run on each input. Different results, different kinds of error or a different effect on the
   arguments count as a difference. If either version is too slow (0.25 s) the input counts for nothing.

As a control the right version is loaded a second time and compared with itself.

## The result

Six runs on 26 December 2026 with Python 3.13, each about a minute on four idle cores. 163 of the 164 defects could be
used; for `Python/75` the time ran out.

| documented examples known | seed | shown by them | not shown by them | of those, shown by 10 more inputs | by 100 | by 1,000 |
|---|---|---|---|---|---|---|
| all | 0 | 143 | 13 | 5 | 10 | 12 |
| all | 1 | 143 | 13 | 7 | 12 | 12 |
| all | 2 | 143 | 13 | 7 | 9 | 12 |
| only the first | 0 | 99 | 57 | 26 | 39 | 44 |
| only the first | 1 | 99 | 57 | 26 | 42 | 43 |
| only the first | 2 | 99 | 57 | 25 | 40 | 43 |

Seven more functions have no example that could be recorded, and nothing was tried for them.

The right version never differed from itself.

- **When the examples say nothing, a sweep mostly does.** With one example known, a thousand inputs show 43 or 44 of
  the 57 wrong changes that the example does not. With all of them known, 12 of 13.
- **What is missed is mostly what there was no example of.** Of the 13 misses with one example and seed 0, 10 had only
  an empty list or an empty string to start from, and there is nothing to vary in those. A sweep needs one example
  with something in it.
- **Some misses are the method's.** `Python/51` goes wrong for `w` and `y` only, and the letters tried are those of the
  example and a few more. The generator was not changed after that was seen.
- **Ten inputs are not enough and a thousand cost nothing** for functions as small as these.

## The driver that was built

The agent has this since then, as the tool `try_inputs`, with a generator of its own. `driver.py` starts that very program on
the same defects, with the first documented example: 98 are shown by the example, and of the other 59 the inputs show **44**.
Of the 15 that stay hidden, eight had fewer than 30 inputs, because there was nothing in the example to vary; the tool then asks
for a better one where it has fewer than 20.

Two things were changed after it had been held against the repair of live run 32, and not on these defects: numbers inside
a text are changed as numbers, and differences near an example that gives the same as before come first. One repair is no
measurement, and the second of the two has not been measured on others.

```bash
python3 driver.py humanevalpack-python.json > results/driver.json
```

## What it does not show

- **A difference is not a mistake.** A right repair changes results as well; that is what it is for. A sweep can only
  put the changed inputs in front of the person, with their number. Whether they are right is still theirs to say.
- These are small functions without state, files or a clock, and the defects were put in by hand and are plain: with all
  the examples known, 143 of 163 are seen without a sweep. Real changes are not like that. In
  [PBT-Bench](https://arxiv.org/abs/2605.15229) the defects are made so that random inputs almost never meet them, and
  a sweep like this one should be expected to do badly there.
- 13 is a small number. The setting with one example has 57 and is the better estimate, for the case where only one
  thing was tried.
- The mutations were written for these types of argument and by the same person who measured them.

## Again

```bash
python3 sweep.py humanevalpack-python.json --examples 1 --seed 0 > mine.json
```

It runs the dataset's code in processes with limits and without a sandbox. The results of the six runs are in
`results/`; `examples-1-seed-0.json` is the command above. How many inputs were compared in the slow tasks depends on the
machine.

Others have built this for a person to use: [CrossHair's `diffbehavior`](https://crosshair.readthedocs.io/en/latest/diff_behavior.html)
looks for a differing input symbolically, and [Hypothesis](https://hypothesis.readthedocs.io/en/latest/reference/integrations.html)
writes a test that two functions are equivalent. PatchDiff ([arXiv:2503.15223](https://arxiv.org/abs/2503.15223)) compares
two patches by generated tests. The idea is theirs. What this adds is a number for how much it gives beyond the examples a
function already has.
