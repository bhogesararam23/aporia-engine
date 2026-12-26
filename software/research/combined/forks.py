#!/usr/bin/env python3
"""A result depends on choices: which values are outliers, which scale, which part of the data. What if one tries them all?

Two groups of 60 measurements each, and 24 defensible ways to compare them. Three habits:

    one          the way is chosen before the data are seen
    best         all are tried, and the best one is told
    most         all are tried, and it counts as a difference if it is one in more than half of them

    python3 forks.py > results/forks.json
"""

import json
import math
import random
import statistics

SESSIONS = 2000
N = 60


def ways():
    for cut in (None, 3.0, 2.0):
        for scale in ("plain", "log"):
            for part in ("all", "without the first ten"):
                for middle in ("mean", "trimmed"):
                    yield cut, scale, part, middle


def differs(a, b, way):
    cut, scale, part, middle = way
    groups = []
    for values in (a, b):
        v = list(values if part == "all" else values[10:])
        if scale == "log":
            v = [math.log(x) for x in v]
        if cut:
            m, s = statistics.fmean(v), statistics.stdev(v)
            v = [x for x in v if abs(x - m) <= cut * s]
        v.sort()
        g = len(v) // 10 if middle == "trimmed" else 0
        kept = v[g : len(v) - g]
        # The spread of a trimmed mean comes from the values pulled in to the cuts (Yuen).
        pulled = [kept[0]] * g + kept + [kept[-1]] * g
        groups.append((statistics.fmean(kept), statistics.variance(pulled) * (len(v) - 1) / (len(kept) * (len(kept) - 1))))
    (m1, e1), (m2, e2) = groups
    return abs(m1 - m2) / math.sqrt(e1 + e2) > 1.99


def main():
    rng, all_ways = random.Random(0), list(ways())
    out = {"ways": len(all_ways), "sessions": SESSIONS, "found a difference": {}}
    for gain in (0.0, 0.1, 0.2):
        count = {"one": 0, "best": 0, "most": 0}
        for _ in range(SESSIONS):
            a, b = (
                [math.exp(rng.gauss(shift, 0.3)) * (rng.choice((1, 1.8)) if rng.random() < 0.05 else 1) for _ in range(N)]
                for shift in (0.0, math.log(1 + gain))
            )
            said = [differs(a, b, way) for way in all_ways]
            count["one"] += said[0]
            count["best"] += any(said)
            count["most"] += sum(said) * 2 > len(said)
        out["found a difference"][f"really larger by {gain:.0%}"] = {k: round(v / SESSIONS, 4) for k, v in count.items()}
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
