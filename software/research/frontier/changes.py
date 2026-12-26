#!/usr/bin/env python3
"""Three small changes to numerical code, each of which looks harmless, as one program for `aporia run`.

The program computes the old and the new form of a function and answers with one number: how far the new
result is from the old one, relative to the old one. A model that says `require change <= 1e-9` then has a
region where the change altered the answer, and the instrument looks for it.

    aporia run root.ap --program "python3 changes.py root" --budget 300
"""

import json
import math
import sys


def old_root(b, c):
    """The small root of x^2 + b x + c, written so that nothing cancels."""
    return c / (-(b + math.sqrt(b * b - 4 * c)) / 2)


def new_root(b, c):
    """The same root as in a textbook."""
    return (-b + math.sqrt(b * b - 4 * c)) / 2


def old_drag(v, d):
    """A sphere's drag coefficient with the change of regime at a Reynolds number of 1000."""
    re = max(v * d / 1.5e-5, 1e-9)
    return 24 / re * (1 + 0.15 * re**0.687) if re < 1000 else 0.44


def new_drag(v, d):
    """The branch "that is never reached" removed."""
    re = max(v * d / 1.5e-5, 1e-9)
    return 24 / re * (1 + 0.15 * re**0.687)


def old_growth(rate, years):
    """Interest on 1000, compounded every year, rounded to cents at the end."""
    return round(1000 * (1 + rate) ** years, 2)


def new_growth(rate, years):
    """The same with exp(rate * years), "which is the same for small rates"."""
    return round(1000 * math.exp(rate * years), 2)


CHANGES = {
    "root": (old_root, new_root),
    "drag": (old_drag, new_drag),
    "growth": (old_growth, new_growth),
}


def change(name, x):
    old, new = CHANGES[name]
    before, after = old(*x), new(*x)
    return abs(after - before) / abs(before) if before else abs(after - before)


def main():
    for line in sys.stdin:
        if line.strip():
            print(json.dumps({"steps": 1, "y": [change(sys.argv[1], json.loads(line)["x"])]}), flush=True)


if __name__ == "__main__":
    main()
