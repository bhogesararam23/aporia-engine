#!/usr/bin/env python3
"""An agent improves something against the same test data again and again. What may it be told?

The test data are N yes-or-no questions. `told` is what comes back after an attempt:

- `the score`: the exact share of right answers;
- `the ladder`: the best score so far, and it only moves when an attempt beats it by a step (Blum and Hardt,
  arXiv:1502.04585). The step is one standard error of a difference between two attempts.

Two worlds. In `nothing to find` every attempt is a coin, so the true score is 0.5 whatever is done; the agent keeps
the attempts that looked good and lets them vote. In `real progress` one attempt in ten is truly better by 0.02 and the
others are no better or a little worse; the agent builds on the best it knows.

Both are also scored once, at the end, on a sealed set of the same size.

    python3 feedback.py > results/feedback.json
"""

import json
import math
import random
import statistics

N = 1000
ATTEMPTS = 300
REPEATS = 40


class Told:
    def __init__(self, rule):
        self.rule, self.best = rule, 0.5

    def __call__(self, score):
        """What the agent hears, and whether it was told that this is better."""
        if self.rule == "the score":
            better = score > self.best
            self.best = max(self.best, score)
            return score, better
        step = math.sqrt(2 * 0.25 / N)
        if score > self.best + step:
            self.best = score
            return round(score, 2), True
        return self.best, False


def sealed(truth, rng):
    """The score on as many questions that nobody has used before."""
    return sum(rng.random() < truth for _ in range(N)) / N


def nothing_to_find(rule, rng):
    told = Told(rule)
    votes = [0] * N
    for _ in range(ATTEMPTS):
        bits = rng.getrandbits(N)
        right = [bits >> i & 1 for i in range(N)]
        heard, better = told(sum(right) / N)
        # With the exact score every attempt above one half is a small gain. The ladder says so only for a step.
        if heard > 0.5 if rule == "the score" else better:
            votes = [v + (1 if r else -1) for v, r in zip(votes, right, strict=True)]
    # A tie among the votes is a coin.
    apparent = sum((v > 0) + 0.5 * (v == 0) for v in votes) / N
    return {"score on the test data": apparent, "on a sealed set, opened once": sealed(0.5, rng), "true score": 0.5}


def real_progress(rule, rng):
    told = Told(rule)
    truth, apparent, wrongly = 0.6, 0.0, 0
    told.best = sum(rng.random() < truth for _ in range(N)) / N
    for _ in range(ATTEMPTS):
        candidate = truth + (0.02 if rng.random() < 0.1 else rng.choice((0.0, -0.005, -0.01, -0.02)))
        candidate = min(candidate, 0.95)
        _, better = told(sum(rng.random() < candidate for _ in range(N)) / N)
        if better:
            wrongly += candidate <= truth
            truth, apparent = candidate, told.best
    return {"score on the test data": apparent, "on a sealed set, opened once": sealed(truth, rng), "true score": truth,
            "changes kept that are no better": wrongly}


def main():
    rows = []
    for world in (nothing_to_find, real_progress):
        for rule in ("the score", "the ladder"):
            runs = [world(rule, random.Random(f"{world.__name__}/{seed}")) for seed in range(REPEATS)]
            rows.append({"world": world.__name__, "told": rule, "questions": N, "attempts": ATTEMPTS, "repeats": REPEATS,
                         **{key: round(statistics.fmean(run[key] for run in runs), 3) for key in runs[0]}})
    print("[\n" + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]")


if __name__ == "__main__":
    main()
