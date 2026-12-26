#!/usr/bin/env python3
"""Can the overlap of what two methods find say how much both have missed?

Ecologists count animals that way: catch, mark, catch again (Lincoln and Petersen, in Chapman's form). Here the
animals are the planted defects, and the catches are what the made inputs and the solver show, from the results of
../change-sweep and ../proven. The true number is known.

    python3 overlap.py > results/overlap.json
"""

import json
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))


def read(*parts):
    with open(os.path.join(HERE, "..", *parts), encoding="utf-8") as file:
        return json.load(file)["tasks"]


def estimate(first, second):
    return (len(first) + 1) * (len(second) + 1) / (len(first & second) + 1) - 1


def main():
    solver = {t["task"] for t in read("proven", "results", "solver.json") if t.get("defect") == "differs"}
    rows = read("change-sweep", "results", "examples-1-seed-0.json")
    hidden = [t for t in rows if t.get("data_ok") and t.get("examples") and t.get("shown_by_example") is False]
    everything = {t["task"] for t in hidden}
    sweep = {t["task"] for t in hidden if t.get("different")}
    out = {
        "defects": len(everything),
        "sweep": len(sweep),
        "solver": len(solver & everything),
        "both": len(sweep & solver),
        "either": len((sweep | solver) & everything),
        "estimate from the overlap": round(estimate(sweep, solver & everything), 1),
        "small groups": {},
    }
    rng = random.Random(0)
    for size in (5, 10, 20):
        low = high = near = 0
        for _ in range(10_000):
            group = set(rng.sample(sorted(everything), size))
            a, b = sweep & group, solver & group
            missed, said = size - len(a | b), round(estimate(a, b)) - len(a | b)
            low += said < missed
            high += said > missed
            near += said == missed
        out["small groups"][size] = {
            "says too few are missing": low / 10_000,
            "right": near / 10_000,
            "says too many": high / 10_000,
        }
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
