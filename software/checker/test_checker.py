#!/usr/bin/env python3
"""Tests of the checker on its own: python3 test_checker.py"""
import decimal
import json
import math
import random
import unittest
from fractions import Fraction

import aporia_check as c

decimal.getcontext().prec = 60


def bounds_of(v):
    return tuple(decimal.Decimal(x) / decimal.Decimal(c.ONE) for x in v)


def certificate(text, *rules):
    return {"schema": "aporia.certificate/1", "reading": "real", "model": text,
            "rules": [{"rule": i, **r} for i, r in enumerate(rules)]}


def accepted(cert):
    return c.check(cert, lambda _: None)


class Functions(unittest.TestCase):
    def test_exp_and_ln_to_55_digits(self):
        rng = random.Random(1)
        tiny = decimal.Decimal(10) ** -55
        self.assertLess(bounds_of(c.ln2())[0] - decimal.Decimal(2).ln(), tiny)
        for _ in range(200):
            x = rng.choice([rng.uniform(-40, 40), rng.uniform(-1, 1), rng.uniform(0, 600)])
            low, high = bounds_of(c.exp(c.exact(x)))
            real = decimal.Decimal(x).exp()
            self.assertTrue(low <= real * (1 + tiny) and real * (1 - tiny) <= high, x)
            self.assertLess(high - low, real * tiny + tiny)
            if x > 0:
                low, high = bounds_of(c.ln(c.exact(x)))
                self.assertTrue(abs(low - decimal.Decimal(x).ln()) < tiny and high - low < tiny, x)

    def test_the_circular_functions(self):
        rng = random.Random(2)
        for _ in range(300):
            x = rng.uniform(-50, 50)
            v = c.exact(x)
            for found, real in ((c.wave(v, 0), math.sin(x)), (c.wave(v, 1), math.cos(x)), (c.atan(v), math.atan(x))):
                self.assertLess(abs(float(Fraction(found[0], c.ONE)) - real), 3e-16 * 50)
                self.assertLess(found[1] - found[0], 1 << 40)
            one = c.add(c.square(c.wave(v, 0)), c.square(c.wave(v, 1)))
            self.assertTrue(one[0] <= c.ONE <= one[1])

    def test_a_wide_range_holds_every_value(self):
        rng = random.Random(3)
        a = c.Bounds([])
        functions = {"sin": math.sin, "cos": math.cos, "exp": math.exp, "atan": math.atan, "tanh": math.tanh,
                     "sinh": math.sinh, "cosh": math.cosh, "abs": abs, "sqrt": math.sqrt, "ln": math.log,
                     "log2": math.log2, "log10": math.log10, "asin": math.asin, "acos": math.acos, "tan": math.tan}
        for name, f in functions.items():
            for _ in range(60):
                lo = rng.uniform(0.01, 0.9) if name in ("sqrt", "ln", "log2", "log10", "asin", "acos") else rng.uniform(-9, 9)
                hi = min(lo + rng.uniform(0, 3), 0.99 if name in ("asin", "acos") else 99)
                hi = max(lo, hi)
                try:
                    v = a.call(name, [c.Value((c.exact(lo)[0], c.exact(hi)[1]), [])]).v
                except c.Unknown:
                    self.assertEqual(name, "tan")
                    continue
                for _ in range(20):
                    y = f(rng.uniform(lo, hi))
                    self.assertTrue(float(Fraction(v[0], c.ONE)) - 1e-9 <= y <= float(Fraction(v[1], c.ONE)) + 1e-9, name)


class Arithmetic(unittest.TestCase):
    def test_what_is_rounded_is_rounded_outwards(self):
        rng = random.Random(5)
        for _ in range(500):
            a, b = (tuple(sorted(rng.randrange(-(1 << 300), 1 << 300) >> rng.randrange(300) for _ in "ab")) for _ in "xy")
            for x in a:
                for y in b:
                    real = Fraction(x * y, c.ONE)
                    self.assertTrue(c.mul(a, b)[0] <= real <= c.mul(a, b)[1])
                    if not b[0] <= 0 <= b[1]:
                        real = Fraction(x * c.ONE, y)
                        self.assertTrue(c.div(a, b)[0] <= real <= c.div(a, b)[1])
                self.assertTrue(c.square(a)[0] <= Fraction(x * x, c.ONE) <= c.square(a)[1])
        low, high = c.root(c.exact(2))
        self.assertTrue(low * low < 2 << 2 * c.BITS < high * high and high - low == 1)


class DifferentialEquations(unittest.TestCase):
    def end(self, text, name="x"):
        a = c.Bounds([], 0)
        run = c.Run(c.Reader("model m {\n state x = 1.0\n state v = 0.0\n" + text + "\n}\n").model(), a)
        run.steps(run.model["body"])
        return run.values[name].v

    def test_known_solutions_to_25_digits(self):
        # The bounds are so narrow that a remainder that is left out, or taken in the wrong box, shows.
        circle = "flow 3 {\n x' = v\n v' = -x\n }"
        for text, real in (("flow 3 {\n x' = -x\n }", c.exp(c.exact(-3))), (circle, c.wave(c.exact(3), 1)),
                           ("flow 0.75 {\n x' = x * x\n }", c.exact(4)), ("flow 2 {\n x' = 1 / (2 * x)\n }", c.root(c.exact(3))),
                           ("flow 1 {\n x' = x * cos(v)\n v' = 1\n }", c.exp(c.wave(c.exact(1), 0))),
                           ("flow 1 {\n x' = x ^ 1.5\n }", c.exact(4)), ("flow 1 {\n x' = exp(-x)\n }", c.ln(c.add(c.exp(c.UNIT), c.UNIT))),
                           ("flow 1 {\n x' = sqrt(x)\n }", c.exact(Fraction(9, 4)))):
            low, high = self.end(text)
            self.assertTrue(low <= real[0] and real[1] <= high, text)
            self.assertLess(high - low, c.ONE >> 80, text)

    def test_a_box_is_one_only_if_the_solution_stays_in_it(self):
        # x' = x^2 from 1 is 1/(1 - t), which at t = h has left every box that was guessed too small.
        start = {"x": c.Value(c.UNIT, [])}
        for h in (Fraction(1, 20), Fraction(1, 5), Fraction(1, 2), Fraction(9, 10)):
            step = lambda box: {"x": c.Value(c.add(c.UNIT, c.mul((0, c.exact(h)[1]), c.square(box["x"].v))), [])}
            try:
                low, high = c.picard(step, start)["x"].v
            except c.Unknown:
                self.assertGreater(h, Fraction(1, 5), "a short time is no problem")
                continue
            self.assertTrue(low <= c.ONE and c.exact(1 / (1 - h))[1] <= high, h)

    def test_no_box_that_the_solution_leaves(self):
        # 1/(1 - t) goes to infinity at 1.
        with self.assertRaises(c.Unknown):
            self.end("flow 1 {\n x' = x * x\n }")


class Polynomials(unittest.TestCase):
    def test_a_matrix_with_a_negative_eigenvalue(self):
        q = lambda a, b, d: c.no_negative_eigenvalue([[Fraction(a), Fraction(b)], [Fraction(b), Fraction(d)]])
        self.assertTrue(q(1, 1, 1) and q(2, 1, 1) and q(0, 0, 3) and q(0, 0, 0))
        self.assertFalse(q(1, 2, 1) or q(-1, 0, 1) or q(1, 0, -1) or q(0, 1, 5))

    def test_no_sign_is_given_that_it_does_not_have(self):
        rng = random.Random(4)
        known = 0
        for _ in range(300):
            p = {}
            for _ in range(rng.randrange(1, 6)):
                m = tuple((v, n) for v, n in ((0, rng.randrange(4)), (1, rng.randrange(3))) if n)
                p[m] = Fraction(rng.randrange(-6, 7))
            p = {m: k for m, k in p.items() if k}
            sides = [(Fraction(-1), Fraction(2)), (Fraction(0), Fraction(1))]
            s = c.p_sign(p, sides)
            known += s is not None
            for i in range(13):
                for j in range(9):
                    x, y = Fraction(i, 4) - 1, Fraction(j, 8)
                    v = sum(k * x ** dict(m).get(0, 0) * y ** dict(m).get(1, 0) for m, k in p.items())
                    right = {"+": v > 0, "0+": v >= 0, "0": v == 0, "0-": v <= 0, "-": v < 0, None: True}[s]
                    self.assertTrue(right, (p, s, x, y, v))
        self.assertGreater(known, 40)


TEXT = "model m {\n input x in [0, 2]\n let y = x * x\n require y <= 4\n}\n"


class Certificates(unittest.TestCase):
    def test_claims(self):
        good = {"starts": [{"holds": True}]}
        self.assertTrue(accepted(certificate(TEXT, good)))
        self.assertFalse(accepted(certificate(TEXT.replace("<= 4", "<= 3.9"), good)))
        self.assertFalse(accepted(certificate(TEXT, {"starts": [{"holds": False}]})))
        self.assertFalse(accepted(certificate(TEXT)), "a rule is missing")
        self.assertFalse(accepted(certificate(TEXT, {"starts": []})), "a part of the domain is missing")
        self.assertTrue(accepted(certificate(TEXT, {"starts": [{"holds": None}]})), "nothing is claimed")

    def test_cuts(self):
        text = TEXT.replace("<= 4", "<= 1")
        cut = lambda at, i=0: {"starts": [{"cut": [i, at], "parts": [{"holds": True}, {"holds": False}]}]}
        self.assertFalse(accepted(certificate(text, cut(1.0))), "at x = 1 it holds")
        self.assertFalse(accepted(certificate(text, cut(1.5))))
        self.assertFalse(accepted(certificate(text, cut(3.0))), "outside of the box")
        strict = TEXT.replace("<= 4", "< 1")
        turned = {"starts": [{"cut": [0, 1.0], "parts": [{"holds": None}, {"holds": False}]}]}
        self.assertTrue(accepted(certificate(strict, turned)))

    def test_whole_numbers_are_all_there(self):
        text = "model m {\n input n : count in [1, 4]\n let y = n\n require y != 3\n}\n".replace("y != 3", "y <= 2")
        cut = lambda at: {"starts": [{"cut": [0, at], "parts": [{"holds": True}, {"holds": False}]}]}
        self.assertTrue(accepted(certificate(text, cut(2))))
        self.assertFalse(accepted(certificate(text, cut(3))))
        self.assertFalse(accepted(certificate(text, cut(2.5))))

    def test_none_is_left_out_at_a_cut(self):
        # It is broken for 3 alone, which is the first number of the second part.
        text = "model m {\n input n : count in [1, 4]\n let y = abs(n - 3)\n require y >= 1\n}\n"
        self.assertFalse(accepted(certificate(text, {"starts": [{"cut": [0, 2], "parts": [{"holds": True}] * 2}]})))
        parts = [{"holds": True}, {"cut": [0, 3], "parts": [{"holds": False}, {"holds": True}]}]
        self.assertTrue(accepted(certificate(text, {"starts": [{"cut": [0, 2], "parts": parts}]})))

    def test_a_value_keeps_what_it_was_before_a_loop(self):
        text = ("model m {\n input a in [1, 2]\n state x = a\n let before = x\n loop 3 {\n advance x = x + 1\n }\n"
                " require before <= 2\n require x >= before + 3\n}\n")
        one = {"starts": [{"holds": True}]}
        self.assertTrue(accepted(certificate(text, one, one)))

    def test_a_value_that_does_not_exist_breaks_only_its_own_rule(self):
        text = "model m {\n input v in [-2, -1]\n let l = ln(v)\n let w = v\n require finite(l)\n require w < 0\n}\n"
        no, yes = {"starts": [{"holds": False}]}, {"starts": [{"holds": True}]}
        self.assertTrue(accepted(certificate(text, no, yes)))
        self.assertFalse(accepted(certificate(text, yes, yes)))

    def test_other_text_is_no_certificate(self):
        for wrong in ({}, {"schema": "aporia.certificate/2", "reading": "real"}, json.loads("[]")):
            with self.assertRaises((ValueError, AttributeError)):
                accepted(wrong)


if __name__ == "__main__":
    unittest.main()
