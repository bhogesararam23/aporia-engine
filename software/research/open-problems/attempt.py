#!/usr/bin/env python3
"""Try the finite parts named in predictions.md. The script writes models; only `aporia` answers.

usage: python3 -I attempt.py <aporia binary> <problem number> [...]

Prints one JSON line per thing tried. Each problem gets at most LIMIT seconds.
"""
import json
import os
import subprocess
import sys
import tempfile
import time
from itertools import combinations
from math import gcd, isqrt

LIMIT = 900


class Run:
    def __init__(self, binary, folder):
        self.binary, self.folder, self.end = binary, folder, time.monotonic() + LIMIT

    def left(self):
        return max(1.0, self.end - time.monotonic())

    def decide(self, lines):
        """("found", values) or ("none", proof steps) or ("gave up", why)."""
        path = os.path.join(self.folder, "m.ap")
        with open(path, "w", encoding="utf-8") as f:
            f.write('model m "tried" {\n' + "".join(f"  {line}\n" for line in lines) + "}\n")
        try:
            out = subprocess.run([self.binary, "decide", path, "--json"], capture_output=True, text=True,
                                 timeout=self.left())
        except subprocess.TimeoutExpired:
            return "gave up", "out of time"
        if out.returncode not in (0, 1):
            return "gave up", out.stderr.strip().splitlines()[0][:200]
        answer = json.loads(out.stdout)
        if answer["answer"] == "found":
            return "found", answer["values"]
        return "none", answer["proof_steps"]


def primes(below):
    return [n for n in range(2, below) if all(n % d for d in range(2, isqrt(n) + 1))]


def p3(run):
    """Untouchable numbers: for each odd n, a number whose proper divisors add up to it."""
    tried, n = [], 7
    while run.left() > 1:
        answer, detail = run.decide([
            "input m : count in [2, 255]",
            "state s = 0.0",
            "loop d in 1 .. m - 1 {",
            "  let r = m - d * floor(m / d)",
            "  advance s = s + d * (1 - min(1, r))",
            "}",
            f"require s == {n}",
        ])
        if answer != "found":
            return {"odd numbers from 7 with a preimage below 256": tried, "first without": n, "answer": answer,
                    "detail": detail}
        tried.append((n, detail["m"]))
        n += 2


def p16(run):
    """Every residue modulo p a product of two primes below p."""
    out = {"primes p with every residue": [], "primes p with a residue that is not": {}, "largest p tried": 0}
    for p in primes(252)[1:]:
        # An input needs two values at least: below 3 there is one prime, which is a constant.
        factors = primes(p)
        if len(factors) > 1:
            listed = ", ".join(map(str, factors))
            lines = [f"input a in {{{listed}}}", f"input b in {{{listed}}}"]
        else:
            lines = ["const a = 2", "const b = 2"]
        missing = []
        for x in range(1, p):
            answer, detail = run.decide(lines + [
                f"let r = a * b - {x} - {p} * floor((a * b - {x}) / {p})",
                "require r <= 0",
            ])
            if answer == "gave up":
                out["stopped"] = f"p = {p}: {detail}"
                return out
            if answer == "none":
                missing.append(x)
        if missing:
            out["primes p with a residue that is not"][p] = missing
        else:
            out["primes p with every residue"].append(p)
        out["largest p tried"] = p
    return out


def lines_of(n):
    """The lines of an n by n grid with three points or more, each once."""
    found = {}
    for (x1, y1), (x2, y2) in combinations([(x, y) for x in range(n) for y in range(n)], 2):
        a, b = y2 - y1, x1 - x2
        g = gcd(a, b)
        a, b = a // g, b // g
        if a < 0 or (a == 0 and b < 0):
            a, b = -a, -b
        found.setdefault((a, b, a * x1 + b * y1), set()).update([(x1, y1), (x2, y2)])
    return [sorted(points) for points in found.values() if len(points) >= 3]


def p29(run):
    """2n points with no three in a line."""
    out = {}
    for n in range(3, 17):
        cells = [f"input c{x}_{y} : count in [0, 1]" for x in range(n) for y in range(n)]
        rows = [f"require {' + '.join(f'c{x}_{y}' for x in range(n))} == 2" for y in range(n)]
        columns = [f"require {' + '.join(f'c{x}_{y}' for y in range(n))} == 2" for x in range(n)]
        triples = [f"require {' + '.join(f'c{x}_{y}' for x, y in three)} <= 2"
                   for line in lines_of(n) for three in combinations(line, 3)]
        started = time.monotonic()
        answer, detail = run.decide(cells + rows + columns + triples)
        seconds = round(time.monotonic() - started, 1)
        if answer == "found":
            points = [(x, y) for x in range(n) for y in range(n) if detail[f"c{x}_{y}"] == 1]
            out[n] = {"answer": answer, "points": points, "seconds": seconds}
        else:
            out[n] = {"answer": answer, "detail": detail, "seconds": seconds}
            return out
    return out


def p35(run, most=2000):
    """n = w^2 + x^3 + 2 y^3 + m z^3."""
    def cube(v):
        r = round(v ** (1 / 3))
        return r if r ** 3 <= v else r - 1

    out = {"every n up to": {}, "without": {}}
    for m in (3, 4, 5, 6):
        done = -1
        for n in range(most + 1):
            ranges = {"w": isqrt(n), "x": cube(n), "y": cube(n // 2), "z": cube(n // m)}
            answer, detail = run.decide([
                f"input {v} : count in [0, {most_v}]" if most_v else f"const {v} = 0" for v, most_v in ranges.items()
            ] + [
                f"require w*w + x*x*x + 2*y*y*y + {m}*z*z*z == {n}",
            ])
            if answer == "none":
                out["without"][f"m={m}"] = n
                break
            if answer == "gave up":
                out.setdefault("stopped", {})[f"m={m}"] = f"n = {n}: {detail}"
                break
            done = n
        out["every n up to"][f"m={m}"] = done
    return out


def van_der_waerden(run, k, n):
    bits = [f"input x{i} : count in [0, 1]" for i in range(1, n + 1)]
    zero = [f"require x{a} + x{a + d} + x{a + 2 * d} >= 1"
            for d in range(1, n) for a in range(1, n + 1) if a + 2 * d <= n]
    one = [f"require {' + '.join(f'x{a + j * d}' for j in range(k))} <= {k - 1}"
           for d in range(1, n) for a in range(1, n + 1) if a + (k - 1) * d <= n]
    return run.decide(bits + zero + one)


def p42(run):
    """W(3, k): the first n at which every two-colouring has three in one colour or k in the other, in progression."""
    out = {}
    n = 3
    for k in range(3, 13):
        while True:
            started = time.monotonic()
            answer, detail = van_der_waerden(run, k, n)
            if answer == "gave up":
                out[k] = {"gave up at n": n, "detail": detail}
                return out
            if answer == "none":
                out[k] = {"W": n, "proof steps": detail, "seconds": round(time.monotonic() - started, 1)}
                break
            n += 1
    return out


def p45(run):
    """k consecutive primes in arithmetic progression, among the primes below 500."""
    known = primes(500)
    listed = ", ".join(map(str, known))
    out = {}
    for k in (3, 4, 5):
        lines = [f"input t{i} in {{{listed}}}" for i in range(k)] + ["input d in {2, 4, 6, 12, 30}"]
        for i in range(k - 1):
            lines.append(f"require t{i + 1} - t{i} == d")
            # No prime between one term and the next.
            lines += [f"require {q} <= t{i} or {q} >= t{i + 1}" for q in known]
        started = time.monotonic()
        answer, detail = run.decide(lines)
        out[k] = {"answer": answer, "detail": detail, "seconds": round(time.monotonic() - started, 1)}
    return out


def covering(run, limit):
    moduli = [d for d in range(3, min(limit, 255) + 1, 2) if limit % d == 0]
    lines = [f"input r{d} : count in [0, {d - 1}]" for d in moduli]
    for n in range(limit):
        lines.append("require " + " or ".join(
            f"abs(r{d} - {n % d}) <= 0" for d in moduli))
    return moduli, run.decide(lines)


def p47(run):
    """A covering system with odd moduli that divide L."""
    out = {}
    for limit in (45, 105, 225, 315, 945, 1575):
        started = time.monotonic()
        moduli, (answer, detail) = covering(run, limit)
        out[limit] = {"moduli": moduli, "sum of 1/d": round(sum(1 / d for d in moduli), 3), "answer": answer,
                      "detail": detail, "seconds": round(time.monotonic() - started, 1)}
        if answer != "none":
            break
    return out


PROBLEMS = {3: p3, 16: p16, 29: p29, 35: p35, 42: p42, 45: p45, 47: p47}


def main(binary, numbers):
    for number in numbers:
        with tempfile.TemporaryDirectory() as folder:
            run = Run(os.path.abspath(binary), folder)
            started = time.monotonic()
            found = PROBLEMS[number](run)
            print(json.dumps({"problem": number, "seconds": round(time.monotonic() - started), "found": found}),
                  flush=True)


if __name__ == "__main__":
    main(sys.argv[1], [int(n) for n in sys.argv[2:]])
