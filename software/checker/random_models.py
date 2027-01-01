#!/usr/bin/env python3
"""Models put together at random, before three judges: `aporia prove`, the checker beside this file, and the points.

usage: random_models.py APORIA [HOW_MANY [THE_FIRST]] [--keep FOLDER]

With `--keep` the certificates that the checker accepts are written to that folder, for `mutate.py`.

What the prover claims about a part of a domain is tried at points of that part, with the plain arithmetic of Python,
and the checker reads the certificate. A claim that a point speaks against fails, whether the checker accepted it or
not. A certificate that the checker refuses does not: it may only know less. How many it refuses is printed.
The same is done with what it answers when it proves nothing: a point at which the rule is false, and a narrower
range on which it is proven (#281).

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
ANSWERS = ("counterexamples", "too close to try", "narrower ranges")


def term(rng, depth):
    if depth == 0:
        return rng.choice(["x", "y", "x", "y", "(x - y)", "(x + y)", f"{rng.random() * 3:.1f}"])
    a = term(rng, depth - 1)
    if rng.random() < 0.35:
        return f"{rng.choice(FUNCTIONS)}({a})"
    return f"({a} {rng.choice('+-*/*/')} {term(rng, rng.choice([0, depth - 1]))})"


def about_a_condition(rng):
    """A condition that no input is linear in, and a rule about the same formula. What is known on a part of a box only
    may not be used on the way to its end: with that mistake planted, 37 of 9,000 such models were contradicted."""
    of = rng.choice(["x * y", "x^2 + y^2", "x^2 - y", "x * y - x", "y^2 * x"])
    k, sign = rng.choice(["0", "0.5", "1", "2"]), rng.choice(["<", "<=", ">", ">="])
    left = rng.choice([f"sqrt({of} - {k})", f"sqrt({k} - ({of}))", f"ln({of})", f"1 / ({of} - {k})", term(rng, 2)])
    return f"assume {of} {sign} {k}\n", f"{left} {rng.choice(['<', '<=', '>', '>='])} {rng.choice(['0', '1', term(rng, 1)])}"


def model(seed):
    rng = random.Random(seed)

    def compared(depth):
        return f"{term(rng, depth)} {rng.choice(['<', '<=', '>', '>='])} {term(rng, rng.choice([0, 1]))}"

    kind = rng.randrange(4)
    rule = compared(2) if kind < 2 else compared(1) + rng.choice([" implies ", " or "]) + compared(kind - 1)
    if seed % 3 == 2:
        given, rule = about_a_condition(rng)
        return f'model m "" {{\ninput x in {rng.choice(RANGES)}\ninput y in {rng.choice(RANGES)}\n{given}require {rule}\n}}\n'
    given = rng.choice(["", "", "assume x <= y\n", "assume x + y < 2\n", "assume x * y >= 1\n", "assume x^2 + y^2 <= 2\n", f"assume {compared(1)}\n"])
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
    return {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: a / b, "^": lambda: a**b}[kind]()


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


def answer_contradicted(certificate, rules, rng, count):
    """The same for the two answers to a rule that is not proven: a point where it is false, and a range where it holds."""
    read = c.Reader(certificate["model"]).models()
    names = [row[0] for row in read["inputs"]]
    for number, rule in enumerate(rules):
        goals = c.goals_of(read, number)

        def true_at(at, goals=goals):
            return any(holds(op, a, b, at) != denied for denied, op, a, b, *_ in goals)

        try:
            if rule["counterexample"]:
                count["counterexamples"] += 1
                if true_at(rule["counterexample"]):
                    return f"it is not false at {rule['counterexample']}"
        except (TooClose, OverflowError):
            count["too close to try"] += 1
        on = rule["proven_on"]
        if not on:
            continue
        count["narrower ranges"] += 1
        low, high = float(on["lo"]), float(on["hi"])
        endless = math.isinf(low) or math.isinf(high)
        for box in c.start_boxes(read):
            for _ in range(20):
                at = {n: somewhere(*x, rng) for n, x in zip(names, box)}
                if not endless:
                    at[on["input"]] = low + (high - low) * rng.random()
                elif not low <= at[on["input"]] <= high:
                    continue
                try:
                    if not true_at(at):
                        return f"it is false at {at}, and was said to be proven for {on}"
                except (TooClose, OverflowError):
                    continue
    return None


def tried(job):
    aporia, seed, keep = job
    text = model(seed)
    with tempfile.TemporaryDirectory() as folder:
        file, proof = pathlib.Path(folder, "m.ap"), pathlib.Path(folder, "m.json")
        file.write_text(text, encoding="utf-8")
        words = [aporia, "prove", file, "--reading", "real", "--boxes", "40", "--certificate", proof, "--json"]
        said = subprocess.run(words, capture_output=True, timeout=120, check=False).stdout
        count = dict.fromkeys(ANSWERS, 0)
        if not proof.exists():
            return seed, "not proven or not a model", text, count
        certificate = json.loads(proof.read_text(encoding="utf-8"))
    against = contradicted(certificate, random.Random(seed))
    against = against or answer_contradicted(certificate, json.loads(said)["rules"], random.Random(seed), count)
    if against:
        return seed, "CONTRADICTED", f"{against}\n{text}", count
    try:
        accepted = c.check(certificate, lambda _: None)
        if accepted and keep:
            pathlib.Path(keep, f"r{seed}.json").write_text(json.dumps(certificate), encoding="utf-8")
        return seed, "accepted" if accepted else "refused", text, count
    except Exception as error:  # A checker that stops says nothing, but it should not stop.
        return seed, "CRASHED", f"{type(error).__name__}: {error}\n{text}", count


def main(words):
    keep = None
    if "--keep" in words:
        at = words.index("--keep")
        keep, words = words[at + 1], words[:at] + words[at + 2:]
        pathlib.Path(keep).mkdir(parents=True, exist_ok=True)
    if not words:
        print(__doc__)
        return 2
    many, first = (int(words[i]) if len(words) > i else other for i, other in ((1, 2000), (2, 0)))
    counts, wrong, answers = {}, [], dict.fromkeys(ANSWERS, 0)
    with ProcessPoolExecutor(os.cpu_count()) as pool:
        for seed, what, text, count in pool.map(tried, [(words[0], first + i, keep) for i in range(many)], chunksize=8):
            counts[what] = counts.get(what, 0) + 1
            answers = {k: n + count[k] for k, n in answers.items()}
            if what.isupper():
                wrong.append(f"model number {seed}: {what}\n{text}")
    print(", ".join(f"{n} {what}" for what, n in sorted(counts.items())))
    print(", ".join(f"{n} {what}" for what, n in answers.items()))
    print("\n".join(wrong))
    return 1 if wrong or not counts.get("accepted") else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
