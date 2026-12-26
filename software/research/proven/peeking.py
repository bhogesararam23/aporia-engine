#!/usr/bin/env python3
"""Looking after every run and stopping when it looks good: how often does that find a difference that is not there?

Old and new are run in pairs. After each pair somebody looks. Two rules decide when to stop:

- `p below 0.05`: the usual t-test on the differences so far, as a script would do it;
- `bet`: a test that may be looked at after every pair (Ville 1939; Grünwald and others, arXiv:1906.07801). It only
  uses which of the two was faster, and says "different" when a fair game would have paid 20 for 1.

    python3 peeking.py > results/peeking.json
"""

import json
import math
import random
import statistics

MOST = 100  # pairs
FIRST_LOOK = 5
REPEATS = 2000
# Two-sided 5% points of Student's t for n - 1 degrees of freedom.
T05 = {5: 2.776, 10: 2.262, 20: 2.093, 50: 2.010, 100: 1.984}


def t05(n):
    known = sorted(T05)
    if n >= known[-1]:
        return T05[known[-1]]
    low = max(k for k in known if k <= n)
    high = min(k for k in known if k >= n)
    if low == high:
        return T05[low]
    # Between two rows 1/n is nearly linear.
    share = (1 / low - 1 / n) / (1 / low - 1 / high)
    return T05[low] + share * (T05[high] - T05[low])


def difference(effect, noise, rng):
    """New minus old, in shares of the old time. Now and then a run is disturbed and takes much longer."""

    def run(mean):
        return mean * (1 + rng.gauss(0, noise)) * (1 + (rng.random() < 0.05) * rng.random())

    return run(1 - effect) - run(1)


def session(effect, noise, rng):
    """After how many pairs each rule stops, or None."""
    stop = {"p below 0.05": None, "bet": None}
    seen, faster, fixed = [], 0, False
    for n in range(1, MOST + 1):
        d = difference(effect, noise, rng)
        seen.append(d)
        faster += d < 0
        if n < FIRST_LOOK:
            continue
        spread = statistics.stdev(seen) / math.sqrt(n)
        significant = abs(statistics.fmean(seen)) > t05(n) * spread
        if significant and stop["p below 0.05"] is None:
            stop["p below 0.05"] = n
        # The pay-out of betting on every share of wins alike: 2^n k!(n-k)!/(n+1)!
        pay = n * math.log(2) + math.lgamma(faster + 1) + math.lgamma(n - faster + 1) - math.lgamma(n + 2)
        if pay >= math.log(20) and stop["bet"] is None:
            stop["bet"] = n
        fixed = significant
    return stop, fixed


def main():
    rows = []
    for effect in (0.0, 0.02, 0.05, 0.10):
        rng = random.Random(f"peeking/{effect}")
        runs = [session(effect, 0.05, rng) for _ in range(REPEATS)]
        row = {"new is faster by": effect, "noise of a run": 0.05, "repeats": REPEATS}
        for rule in ("p below 0.05", "bet"):
            stops = [stop[rule] for stop, _ in runs if stop[rule]]
            row[rule] = {"says different": round(len(stops) / REPEATS, 4),
                         "pairs until then, median": statistics.median(stops) if stops else None}
        row["one look after 100 pairs"] = {"says different": round(sum(f for _, f in runs) / REPEATS, 4)}
        rows.append(row)
    print("[\n" + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]")


if __name__ == "__main__":
    main()
