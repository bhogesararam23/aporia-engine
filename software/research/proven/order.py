#!/usr/bin/env python3
"""A solver has a small mistake. Which check notices?

The solver is a dozen lines: u_t = u_xx + f on [0, 1] with Crank-Nicolson, which is of second order in space and time.
Each planted mistake is one that people make. Three checks:

- `settles`: the answer changes less and less when the grid is refined, which is what one sees without knowing the answer;
- `one grid`: on one ordinary grid the answer is within 1% of a known solution;
- `order`: a solution is made up, the source term that belongs to it is worked out (the method of manufactured
  solutions, Salari and Knupp 2000), and the error has to fall by four when the grid is halved.

    python3 order.py > results/order.json
"""

import json
import math

PI = math.pi


def exact(x, t):
    return math.exp(-t) * math.sin(PI * x) + x * x * (1 + t)


def source(x, t):
    """u_t - u_xx of the solution that was made up."""
    return -math.exp(-t) * math.sin(PI * x) + x * x + PI * PI * math.exp(-t) * math.sin(PI * x) - 2 * (1 + t)


def solve(n, wrong=""):
    """The largest error at t = 0.5, and the value in the middle, with n intervals and n steps."""
    h, k, end = 1 / n, 0.5 / n, 0.5
    r = k / (2 * h * h)
    x = [i * h for i in range(n + 1)]
    if wrong == "x is off by half a cell":
        x = [(i + 0.5) * h for i in range(n + 1)]
    u = [exact(v, 0) for v in x]
    left, right = r, r
    if wrong == "one factor of two is missing":
        left = 2 * r
    if wrong == "h where h squared belongs":
        left = right = k / (2 * h)
    for step in range(n):
        t, new = step * k, (step + 1) * k
        middle = t + k / 2
        if wrong == "the source is taken at the old time":
            middle = t
        if wrong == "the source has the wrong sign":
            f = [-source(v, middle) for v in x]
        elif wrong == "the source is averaged with a weight of 0.6":
            f = [0.4 * source(v, t) + 0.6 * source(v, new) for v in x]
        else:
            f = [source(v, middle) for v in x]
        bound = t if wrong == "the boundary is a step behind" else new
        rhs = [u[i] + right * (u[i - 1] - 2 * u[i] + u[i + 1]) + k * f[i] for i in range(1, n)]
        if wrong == "a neighbour is taken twice":
            rhs = [u[i] + right * (2 * u[i - 1] - 2 * u[i]) + k * f[i] for i in range(1, n)]
        low = exact(x[0], bound)
        high = exact(x[1], bound) if wrong == "the wrong end at the left" else low
        rhs[0] += left * high
        rhs[-1] += left * exact(x[n], bound)
        if wrong == "the last equation is forgotten":
            rhs[-1] = u[n - 1]
        diagonal = 1 + 2 * left
        if wrong == "diagonal with one neighbour":
            diagonal = 1 + left
        # Thomas's algorithm
        c, d = [0.0] * (n - 1), [0.0] * (n - 1)
        for i in range(n - 1):
            below = diagonal + (left * c[i - 1] if i else 0)
            c[i] = -left / below
            d[i] = (rhs[i] + (left * d[i - 1] if i else 0)) / below
        inner = [0.0] * (n - 1)
        for i in reversed(range(n - 1)):
            inner[i] = d[i] - (c[i] * inner[i + 1] if i < n - 2 else 0)
        u = [low, *inner, exact(x[n], bound)]
    if wrong == "the time is off by one step at the end":
        end += k
    true = [exact(i * h, end) for i in range(n + 1)]
    return max(abs(a - b) for a, b in zip(u, true, strict=True)), u[n // 2]


MISTAKES = ["", "one factor of two is missing", "h where h squared belongs", "x is off by half a cell",
            "the source is taken at the old time", "the source has the wrong sign",
            "the source is averaged with a weight of 0.6", "the boundary is a step behind", "a neighbour is taken twice",
            "the wrong end at the left", "the last equation is forgotten", "diagonal with one neighbour",
            "the time is off by one step at the end"]


def main():
    rows = []
    for wrong in MISTAKES:
        errors, middles = zip(*(solve(n, wrong) for n in (20, 40, 80, 160)), strict=True)
        steps = [abs(a - b) for a, b in zip(middles, middles[1:], strict=False)]
        fine = all(math.isfinite(e) for e in errors)
        order = math.log2(errors[-2] / errors[-1]) if fine else float("nan")
        rows.append({
            "mistake": wrong or "none",
            "settles": fine and steps[0] > 1.5 * steps[1] and steps[1] > 1.5 * steps[2],
            "one grid": fine and errors[2] < 0.01 * exact(1, 0.5),
            "error with 80 intervals": float(f"{errors[2]:.3g}"),
            "observed order": round(order, 2),
            "order": fine and abs(order - 2) < 0.2,
        })
    print("[\n" + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]")


if __name__ == "__main__":
    main()
