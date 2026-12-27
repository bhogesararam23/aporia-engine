#!/usr/bin/env python3
"""Models put together at random, before three judges: `aporia prove`, the checker beside this file, and the points.

usage: random_models.py APORIA [HOW_MANY [THE_FIRST]]

What the prover claims about a part of a domain is tried at points of that part, with the plain arithmetic of Python,
and the checker reads the certificate. A claim that a point speaks against fails, whether the checker accepted it or
not. A certificate that the checker refuses does not: it may only know less. How many it refuses is printed.

This is how a false proof was looked for after one had been found by accident (#296).
"""
import json
import math
import os
import pathlib
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from fractions import Fraction

import aporia_check as c

FUNCTIONS = ["sqrt", "exp", "ln", "sin", "cos", "atan", "abs", "tanh", "sinh", "log10"]
RANGES = ["[0.5, 2]", "[-1, 2]", "(0, 2]", "[1, 3]", "[0.9, 1.4]", "[0.2, 0.8]", "[0, inf)", "(0, 1)", "(-inf, 1]"]
PLAIN = {"ln": math.log, "abs": abs}
POINTS = 6


def term(rng, depth):
    if depth == 0:
        return rng.choice(["x", "y", "x", "y", "(x - y)", "(x + y)", f"{rng.random() * 3:.1f}"])
    a = term(rng, depth - 1)
    if rng.random() < 0.35:
        return f"{rng.choice(FUNCTIONS)}({a})"
    return f"({a} {rng.choice('+-*/*/')} {term(rng, rng.choice([0, depth - 1]))})"


def model(seed):
    rng = random.Random(seed)

    def compared(depth):
        return f"{term(rng, depth)} {rng.choice(['<', '<=', '>', '>='])} {term(rng, rng.choice([0, 1]))}"

    kind = rng.randrange(4)
    rule = compared(2) if kind < 2 else compared(1) + rng.choice([" implies ", " or "]) + compared(kind - 1)
    given = rng.choice(["", "", "assume x <= y\n", "assume x + y < 2\n", f"assume {compared(1)}\n"])
    return f'model m "" {{\ninput x in {rng.choice(RANGES)}\ninput y in {rng.choice(RANGES)}\n{given}require {rule}\n}}\n'


class TooClose(Exception):
    """Binary64 cannot say what the real numbers do."""


def value(e, at):
    kind = e[0]
    if kind == "number":
        return e[1]
    if kind == "name":
        return at[e[1]]
    if kind == "minus":
        return -value(e[1], at)
    if kind == "call":
        out = PLAIN.get(e[1], getattr(math, e[1], None))(value(e[2][0], at))
        if out == 0 and e[1] == "exp":
            raise TooClose
        return out
    a, b = value(e[1], at), value(e[2], at)
    if kind in "+-" and a and b and abs(a) == abs(b) != 1 and (a == -b if kind == "+" else a == b):
        raise TooClose
    return {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: a / b}[kind]()


def holds(op, left, right, at):
    """Whether a comparison is true at a point. With a value that does not exist it is not."""
    try:
        a, b = value(left, at), value(right, at)
    except (ValueError, ZeroDivisionError):
        return False
    if not (math.isfinite(a) and math.isfinite(b)) or abs(a - b) <= 1e-7 * max(1e-3, abs(a), abs(b)):
        raise TooClose
    return a < b if op[0] == "<" else a > b


def somewhere(low, high, rng):
    if isinstance(low, c.Far) or isinstance(high, c.Far):
        far = math.exp(rng.random() * 12) - 1
        return float(Fraction(low, c.ONE)) + far if isinstance(high, c.Far) else float(Fraction(high, c.ONE)) - far
    low, high = (float(Fraction(v, c.ONE)) for v in (low, high))
    return low + (high - low) * rng.random()


def contradicted(certificate, rng):
    """A claim of the certificate that a point speaks against, or None."""
    read = c.Reader(certificate["model"]).models()
    names = [row[0] for row in read["inputs"]]
    for entry in certificate["rules"]:
        goals = c.goals_of(read, entry["rule"])
        for start, box in zip(entry.get("starts", []), c.start_boxes(read)):
            for leaf, part, _ in c.walk(read, start, box):
                for _ in range(POINTS if leaf["holds"] is not None else 0):
                    at = {n: somewhere(*x, rng) for n, x in zip(names, part)}
                    try:
                        seen = [(holds(op, a, b, at) != denied, outside) for denied, op, a, b, _, outside in goals]
                    except (TooClose, OverflowError):
                        continue
                    if not leaf["holds"] and any(v for v, outside in seen if outside):
                        continue  # Broken for every input that the model is about, and this is none of them.
                    if any(v for v, _ in seen) != leaf["holds"]:
                        return f"rule {entry['rule'] + 1}: {'holds' if leaf['holds'] else 'is broken'} was claimed at {at}"
    return None


def tried(job):
    aporia, seed = job
    text = model(seed)
    with tempfile.TemporaryDirectory() as folder:
        file, proof = pathlib.Path(folder, "m.ap"), pathlib.Path(folder, "m.json")
        file.write_text(text, encoding="utf-8")
        words = [aporia, "prove", file, "--reading", "real", "--boxes", "40", "--certificate", proof]
        subprocess.run(words, capture_output=True, timeout=120, check=False)
        if not proof.exists():
            return seed, "not proven or not a model", text
        certificate = json.loads(proof.read_text(encoding="utf-8"))
    against = contradicted(certificate, random.Random(seed))
    if against:
        return seed, "CONTRADICTED", f"{against}\n{text}"
    try:
        return seed, "accepted" if c.check(certificate, lambda _: None) else "refused", text
    except Exception as error:  # A checker that stops says nothing, but it should not stop.
        return seed, "CRASHED", f"{type(error).__name__}: {error}\n{text}"


def main(words):
    if not words:
        print(__doc__)
        return 2
    many, first = (int(words[i]) if len(words) > i else other for i, other in ((1, 2000), (2, 0)))
    counts, wrong = {}, []
    with ProcessPoolExecutor(os.cpu_count()) as pool:
        for seed, what, text in pool.map(tried, [(words[0], first + i) for i in range(many)], chunksize=8):
            counts[what] = counts.get(what, 0) + 1
            if what.isupper():
                wrong.append(f"model number {seed}: {what}\n{text}")
    print(", ".join(f"{n} {what}" for what, n in sorted(counts.items())))
    print("\n".join(wrong))
    return 1 if wrong or not counts.get("accepted") else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
