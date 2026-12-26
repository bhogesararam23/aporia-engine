#!/usr/bin/env python3
"""Old and new give 0.30000000000000004 and 0.3. Is that a difference?

A tolerance answers it, and somebody has to choose one. Here it is measured instead: the function runs some twenty times
while something is moved by the smallest step there is. How far its result moves is the noise floor of that input.
A difference counts when it is well above the floors of old and new together. What is moved:

    input        every number of the input
    operations   the input and the result of every addition, multiplication, ... (Monte Carlo arithmetic, Parker 1997)

Pairs of numerical functions: rewrites that are the same in exact arithmetic, and small mistakes.

    python3 noise.py > results/noise.json
"""

import json
import math
import random

INPUTS = 100
MOVES = 20
TIMES = 10
TOLERANCES = (0.0, 1e-12, 1e-9, 1e-6)


def nudged(value):
    return Noisy(math.nextafter(value, Noisy.rng.choice((-math.inf, math.inf))))


class Noisy(float):
    """A number whose every operation is off by the smallest step, up or down."""

    rng = random.Random(0)

    def __neg__(self):
        return Noisy(-float(self))

    def __abs__(self):
        return Noisy(abs(float(self)))


def noisy(name):
    plain = getattr(float, name)

    def operation(self, other):
        value = plain(self, other)
        return value if value is NotImplemented else nudged(value)

    return operation


for _name in ("add", "sub", "mul", "truediv", "pow"):
    for _side in ("__", "__r"):
        setattr(Noisy, f"{_side}{_name}__", noisy(f"{_side}{_name}__"))


def plus(v):
    """Python's own sum corrects its rounding for plain numbers. Most programs do not."""
    total = 0.0
    for x in v:
        total += x
    return total


def variance_two_pass(v):
    m = math.fsum(v) / len(v)
    return math.fsum((x - m) ** 2 for x in v) / (len(v) - 1)


def variance_textbook(v):
    return (plus(x * x for x in v) - plus(v) ** 2 / len(v)) / (len(v) - 1)


def variance_running(v):
    m = s = 0.0
    for n, x in enumerate(v, 1):
        d = x - m
        m += d / n
        s += d * (x - m)
    return s / (len(v) - 1)


def root_school(v):
    b, c = 1e3 * abs(v[0]) + 1, abs(v[1]) + 0.1
    return (-b + math.sqrt(b * b - 4 * c)) / 2 if b * b > 4 * c else 0.0


def root_stable(v):
    b, c = 1e3 * abs(v[0]) + 1, abs(v[1]) + 0.1
    return -2 * c / (b + math.sqrt(b * b - 4 * c)) if b * b > 4 * c else 0.0


def integral(v, rule, steps=200, last=True, step=None):
    a, w = v[0], abs(v[1]) + 0.5
    h = w / steps
    x, total = a, 0.0
    for i in range(steps + (1 if last else 0)):
        x = a + i * h if rule == "index" else x
        total += (0.5 if i in (0, steps) else 1.0) * math.sin(x) * h
        if rule == "add":
            x += step or h
    return total


def solve(v, pivot):
    n = 4
    a = [[v[i * n + j] + (3.0 if i == j else 0.0) for j in range(n)] + [v[16 + i]] for i in range(n)]
    for i in range(n):
        if pivot:
            best = max(range(i, n), key=lambda r: abs(a[r][i]))
            a[i], a[best] = a[best], a[i]
        for r in range(i + 1, n):
            f = a[r][i] / a[i][i]
            a[r] = [x - f * y for x, y in zip(a[r], a[i], strict=True)]
    out = [0.0] * n
    for i in reversed(range(n)):
        out[i] = (a[i][n] - sum(a[i][j] * out[j] for j in range(i + 1, n))) / a[i][i]
    return out[0]


def logistic(v, form, steps):
    r, x = 3.5 + 0.4 * (abs(v[0]) % 1), 0.2 + 0.5 * (abs(v[1]) % 1)
    for _ in range(steps):
        x = r * x * (1 - x) if form == "a" else r * x - r * x * x
    return x


def softplus(v):
    return math.log(sum(math.exp(x) for x in v))


def softplus_shifted(v):
    m = max(v)
    return m + math.log(sum(math.exp(x - m) for x in v))


def power(v):
    return sum(c * v[0] ** i for i, c in enumerate(v))


def horner(v):
    total = 0.0
    for c in reversed(v):
        total = total * v[0] + c
    return total


SAME = [
    ("sum, other direction", plus, lambda v: plus(reversed(v))),
    ("sum, then exact sum", plus, math.fsum),
    ("mean of squares, other order", lambda v: plus(x * x for x in v) / len(v), lambda v: plus(x * x / len(v) for x in v)),
    ("variance, textbook to two passes", variance_textbook, variance_two_pass),
    ("variance, textbook to running", variance_textbook, variance_running),
    ("variance, two passes to running", variance_two_pass, variance_running),
    ("root, school formula to the stable one", root_school, root_stable),
    ("integral, adding steps to counting them", lambda v: integral(v, "add"), lambda v: integral(v, "index")),
    ("linear system, with exchange of rows", lambda v: solve(v, False), lambda v: solve(v, True)),
    ("chaotic map, 20 steps, multiplied out", lambda v: logistic(v, "a", 20), lambda v: logistic(v, "b", 20)),
    ("chaotic map, 200 steps, multiplied out", lambda v: logistic(v, "a", 200), lambda v: logistic(v, "b", 200)),
    ("log of a sum of exponentials, shifted", softplus, softplus_shifted),
    ("polynomial, powers to Horner", power, horner),
]
WRONG = [
    ("sum in single precision of one term", plus, lambda v: plus(v) - v[0] + float(f"{v[0]:.7g}")),
    ("sum leaves out small terms", plus, lambda v: plus(x for x in v if abs(x) > 0.05)),
    (
        "mean of squares, 1e-10 too much",
        lambda v: plus(x * x for x in v) / len(v),
        lambda v: plus(x * x for x in v) / len(v) + 1e-10,
    ),
    ("variance divided by n", variance_two_pass, lambda v: variance_two_pass(v) * (len(v) - 1) / len(v)),
    (
        "variance with a rounded mean",
        variance_two_pass,
        lambda v: sum((x - round(plus(v) / len(v), 6)) ** 2 for x in v) / (len(v) - 1),
    ),
    ("root, one correction left out", root_stable, lambda v: -(abs(v[1]) + 0.1) / (1e3 * abs(v[0]) + 1)),
    ("integral without its last point", lambda v: integral(v, "index"), lambda v: integral(v, "index", last=False)),
    (
        "integral with a step that is 1e-9 too long",
        lambda v: integral(v, "add"),
        lambda v: integral(v, "add", step=(abs(v[1]) + 0.5) / 200 * (1 + 1e-9)),
    ),
    ("linear system, 1e-12 added to a pivot", lambda v: solve(v, True), lambda v: solve([v[0] + 1e-12] + v[1:], True)),
    (
        "chaotic map, 20 steps, constant with 9 digits",
        lambda v: logistic(v, "a", 20),
        lambda v: logistic([float(f"{v[0]:.9g}")] + v[1:], "a", 20),
    ),
    (
        "log of a sum of exponentials, guard of 1e-8",
        softplus_shifted,
        lambda v: math.log(1e-8 + math.exp(softplus_shifted(v))),
    ),
    ("polynomial, pi with 7 digits in one term", horner, lambda v: horner(v) + (3.141593 - math.pi) * v[1]),
]


def off(a, b):
    """How far apart, for the size of the result."""
    if a == b:
        return 0.0
    return abs(a - b) / max(abs(a), abs(b))


def floor(function, x, operations):
    here = function(x)
    moved = [[nudged(v) if operations else float(nudged(v)) for v in x] for _ in range(MOVES)]
    # One rounding of the result itself is noise in any case.
    return max([2.3e-16] + [off(here, float(function(m))) for m in moved])


def main():
    out = {
        "inputs": INPUTS,
        "moves": MOVES,
        "a difference is above the floor": f"{TIMES} times",
        "counts as a difference": {},
        "pairs": [],
    }
    count = {
        name: [0, 0]
        for name in [f"above {t:g}" for t in TOLERANCES] + ["above the floor, input", "above the floor, operations"]
    }
    for wrong, pairs in ((0, SAME), (1, WRONG)):
        for name, old, new in pairs:
            rng = Noisy.rng = random.Random(name)
            inputs = [
                [rng.gauss(middle, 1) for _ in range(20)] for middle in (0, 0, 0, 100, -100) for _ in range(INPUTS // 5)
            ]
            offs = [off(old(x), new(x)) for x in inputs]
            floors = {
                how: [floor(old, x, how == "operations") + floor(new, x, how == "operations") for x in inputs]
                for how in ("input", "operations")
            }
            said = {f"above {t:g}": sum(o > t for o in offs) for t in TOLERANCES}
            said |= {
                f"above the floor, {how}": sum(o > TIMES * at for o, at in zip(offs, some, strict=True))
                for how, some in floors.items()
            }
            for how, hits in said.items():
                count[how][wrong] += hits > 0
            out["pairs"].append(
                {
                    "change": name,
                    "a mistake": bool(wrong),
                    "largest difference": float(f"{max(offs):.2g}"),
                    "floor of the operations, median": float(f"{sorted(floors['operations'])[INPUTS // 2]:.2g}"),
                    "inputs that differ": said,
                }
            )
    out["counts as a difference"] = {
        how: {f"of {len(SAME)} rewrites that are the same": a, f"of {len(WRONG)} mistakes": b}
        for how, (a, b) in count.items()
    }
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
