#!/usr/bin/env python3
"""Does the instrument, as it is, draw the region in which a change alters the answer?

    python3 map.py APORIA_BINARY > results/map.json

For each change in `changes.py` the atlas of `aporia run` is held against the truth on a fine grid, which
is cheap here because the functions are. Nothing of the grid is known to the instrument.
"""

import concurrent.futures
import csv
import itertools
import json
import os
import random
import subprocess
import sys
import tempfile

from changes import CHANGES, change

HERE = os.path.dirname(os.path.abspath(__file__))
LIMIT = {"root": 1e-9, "drag": 0.01, "growth": 0.01}
RANGE = {
    "root": ((1, 100000), (0.01, 0.2)),
    "drag": ((0.01, 10), (0.0001, 0.01)),
    "growth": ((0, 0.1), (1, 40)),
}
GRID = 200
COARSE = 50  # for the rival, which has to be asked ten times


def leaves(name, budget, binary):
    with tempfile.TemporaryDirectory() as box:
        archive = os.path.join(box, "archive")
        program = f"{sys.executable} {os.path.join(HERE, 'changes.py')} {name}"
        done = subprocess.run(
            [binary, "run", os.path.join(HERE, f"{name}.ap"), "--program", program,
             "--budget", str(budget), "--archive", archive],
            capture_output=True, text=True, timeout=300, check=False,
        )
        if done.returncode not in (0, 1):
            sys.exit(f"{name}: {done.returncode} {done.stderr}")
        with open(os.path.join(archive, "atlas.csv"), encoding="utf-8") as file:
            return list(csv.DictReader(file))


def scored(name, budget, binary):
    rows = leaves(name, budget, binary)
    sides = range(len(RANGE[name]))
    boxes = [([(float(r[f"lo{i}"]), float(r[f"hi{i}"])) for i in sides], r["label"]) for r in rows]
    axes = [[lo + (hi - lo) * (i + 0.5) / GRID for i in range(GRID)] for lo, hi in RANGE[name]]
    seen = {}
    for x in itertools.product(*axes):
        inside = [label for box, label in boxes if all(lo <= v <= hi for v, (lo, hi) in zip(x, box, strict=True))]
        # A point lies in one leaf, or on the border between some. In none, or in many, the file was misread.
        if not 1 <= len(inside) <= 2 ** len(sides):
            sys.exit(f"{name}: {x} is in {len(inside)} leaves")
        label = inside[0]
        key = ("changed" if change(name, x) > LIMIT[name] else "same", label)
        seen[key] = seen.get(key, 0) + 1
    total = GRID**2
    empty = [r for r in rows if r["samples"] == "0"]
    return {
        "change": name, "limit": LIMIT[name], "budget": budget, "leaves": len(rows),
        "leaves_without_an_evaluation": len(empty),
        "their_area": round(sum(float(r["relative_size"]) for r in empty), 4),
        "area": {f"{truth} {label}": round(n / total, 4) for (truth, label), n in sorted(seen.items())},
    }


def simple(name, budget, seeds=10):
    """The plainest rival: points at random, and every place gets the answer of the nearest one."""
    sides = RANGE[name]
    shares = []
    for seed in range(seeds):
        rng = random.Random(f"{name}/{budget}/{seed}")
        points = []
        for _ in range(budget):
            unit = tuple(rng.random() for _ in sides)
            x = [lo + (hi - lo) * u for u, (lo, hi) in zip(unit, sides, strict=True)]
            points.append((unit, change(name, x) > LIMIT[name]))
        steps = [(i + 0.5) / COARSE for i in range(COARSE)]
        right = 0
        for place in itertools.product(steps, repeat=len(sides)):
            near = min(points, key=lambda p: sum((a - b) ** 2 for a, b in zip(p[0], place, strict=True)))
            x = [lo + (hi - lo) * u for u, (lo, hi) in zip(place, sides, strict=True)]
            right += near[1] == (change(name, x) > LIMIT[name])
        shares.append(right / COARSE ** len(sides))
    return {"change": name, "budget": budget, "seeds": seeds,
            "nearest_point_is_right": [round(min(shares), 4), round(max(shares), 4)]}


def main():
    binary = os.path.abspath(sys.argv[1])
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        jobs = [pool.submit(scored, name, budget, binary) for name in CHANGES for budget in (100, 300, 1000)]
        jobs += [pool.submit(simple, name, budget) for name in CHANGES for budget in (100, 300, 1000)]
        result = [job.result() for job in jobs]
    print("[\n" + ",\n".join(" " + json.dumps(row) for row in result) + "\n]")


if __name__ == "__main__":
    main()
