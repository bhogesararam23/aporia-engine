#!/usr/bin/env python3
"""Three ways of timing an old against a new program on a computer that is busy with other things.

- `one after the other`: all runs of the old, then all of the new;
- `in turn`: old, new, new, old, ...;
- `at the same time`: both at once on two cores (duet benchmarking, Bulej and others, arXiv:2001.05811), so that a
  disturbance hits both.

Old and new are the same loop, so that every difference that is measured is wrong. In a second round the new one does
5% less work. Meanwhile other processes start and stop at random. The order of the three ways is shuffled.

    python3 duet.py SEED > results/duet-seed-SEED.json
"""

import json
import multiprocessing
import os
import random
import statistics
import subprocess
import sys
import time

WORK = 400_000
PAIRS = 8
ROUNDS = 12
PROGRAM = "import sys\nn = int(sys.argv[1])\ns = 0\nfor i in range(n):\n    s += i * i % 7\n"


def disturb(seed):
    rng = random.Random(str(seed))
    while True:
        end = time.monotonic() + rng.uniform(0.05, 0.8)
        while time.monotonic() < end:
            pass
        time.sleep(rng.uniform(0.05, 1.6))


def start(work):
    return subprocess.Popen([sys.executable, "-I", "-c", PROGRAM, str(work)]), time.perf_counter()


def finish(run):
    """The time until the process ended, seen by its own thread of waiting and not after the other one's."""
    process, begun = run
    os.waitpid(process.pid, 0)
    process.returncode = 0
    return time.perf_counter() - begun


def one(work):
    return finish(start(work))


def both(first, second):
    """Both at once. Whoever ends first is seen first."""
    runs = [start(first), start(second)]
    took = {}
    pids = {run[0].pid: at for at, run in enumerate(runs)}
    while len(took) < 2:
        pid, _ = os.waitpid(-1, 0) if len(took) == 0 else os.waitpid(next(p for p in pids if pids[p] not in took), 0)
        if pid in pids:
            took[pids[pid]] = time.perf_counter() - runs[pids[pid]][1]
            runs[pids[pid]][0].returncode = 0
    return took[0], took[1]


def measure(way, new):
    """How much faster the new one seems, as a share of the old time: the median over the pairs."""
    old = WORK
    if way == "one after the other":
        a = [one(old) for _ in range(PAIRS)]
        b = [one(new) for _ in range(PAIRS)]
        return 1 - statistics.median(b) / statistics.median(a)
    ratios = []
    for i in range(PAIRS):
        if way == "in turn":
            if i % 2:
                b, a = one(new), one(old)
            else:
                a, b = one(old), one(new)
        elif i % 2:
            b, a = both(new, old)
        else:
            a, b = both(old, new)
        ratios.append(b / a)
    return 1 - statistics.median(ratios)


def main():
    seed = int(sys.argv[1]) if sys.argv[1:] else 1
    rng = random.Random(str(seed))
    context = multiprocessing.get_context("fork")
    ways = ["one after the other", "in turn", "at the same time"]
    found = {(way, less): [] for way in ways for less in (0.0, 0.05)}
    others = [context.Process(target=disturb, args=((seed, at),), daemon=True) for at in range(3)]
    # The disturbing processes are not waited for by `both`, because they never end.
    for process in others:
        process.start()
    try:
        for _ in range(ROUNDS):
            jobs = list(found)
            rng.shuffle(jobs)
            for way, less in jobs:
                found[way, less].append(measure(way, round(WORK * (1 - less))))
    finally:
        for process in others:
            process.terminate()
    rows = []
    for way in ways:
        same, less = found[way, 0.0], found[way, 0.05]
        rows.append({
            "way": way, "pairs": PAIRS, "rounds": ROUNDS,
            "same program: typical error": round(statistics.median(map(abs, same)), 4),
            "same program: largest error": round(max(map(abs, same)), 4),
            "5% less work: median found": round(statistics.median(less), 4),
            "5% less work: range found": [round(min(less), 4), round(max(less), 4)],
        })
    rows.insert(0, {"seed": seed, "cores": os.cpu_count(), "work": WORK})
    print("[\n" + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]")


if __name__ == "__main__":
    main()
