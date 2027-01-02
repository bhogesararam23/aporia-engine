#!/usr/bin/env python3
"""Tests of the checker on its own: python3 test_checker.py"""
import decimal
import itertools
import json
import math
import pathlib
import random
import types
import unittest
from fractions import Fraction

import aporia_check as c

decimal.getcontext().prec = 60


# A model with vectors, matrices or complex numbers, and the same model written by hand. The checker works out both
# on its own, and in the same order as APORIA, so that the rounding of each operation is the same.
XY = "input x : vector 2 in [-1, 1]\ninput y : vector 2 in [-1, 1]\n"
H = "input x_1 in [-1, 1]\ninput x_2 in [-1, 1]\ninput y_1 in [-1, 1]\ninput y_2 in [-1, 1]\n"
A = "input a : matrix 2 by 2 in [-1, 1]\ninput v : vector 2 in [-1, 1]\n"
AH = "".join(f"input {n} in [-1, 1]\n" for n in "a_1_1 a_1_2 a_2_1 a_2_2 v_1 v_2".split())
Z = "input z : complex in [-1, 1]\ninput w : complex in [-1, 1]\n"
ZH = "".join(f"input {n} in [-1, 1]\n" for n in "z_re z_im w_re w_im".split())
S2 = "input s : symmetric 2 in [-1, 1]\n"
S2H = "".join(f"input {n} in [-1, 1]\n" for n in "s_1_1 s_1_2 s_2_2".split())
SHAPED_AND_BY_HAND = [
    (XY + "let s = dot(x, y)", H + "let s = x_1 * y_1 + x_2 * y_2"),
    (XY + "let n = norm(x)", H + "let n = sqrt(x_1 * x_1 + x_2 * x_2)"),
    (XY + "let z = 2 * x - y / 4", H + "let z_1 = 2 * x_1 - y_1 / 4\nlet z_2 = 2 * x_2 - y_2 / 4"),
    (XY + "let z = [x[1] + y[1], 0]", H + "let z_1 = x_1 + y_1\nlet z_2 = 0"),
    (XY + "let s = sum(k in 1..2 : x[k]^2)", H + "let s = x_1^2 + x_2^2"),
    (XY + "require x == x", H + "require x_1 == x_1\nrequire x_2 == x_2"),
    (XY + "require x in [-1, 1]", H + "require x_1 in [-1, 1]\nrequire x_2 in [-1, 1]"),
    (XY + "require finite(x + y)", H + "require finite(x_1 + y_1)\nrequire finite(x_2 + y_2)"),
    (XY + "require x != y", H + "require x_1 != y_1 or x_2 != y_2"),
    (XY + "require x == y within 1e-6", H + "require x_1 == y_1 within 1e-6\nrequire x_2 == y_2 within 1e-6"),
    (XY + "require dot(x, y)^2 <= dot(x, x) * dot(y, y)",
     H + "require (x_1*y_1 + x_2*y_2)^2 <= (x_1*x_1 + x_2*x_2) * (y_1*y_1 + y_2*y_2)"),
    (A + "let w = a * v", AH + "let w_1 = a_1_1*v_1 + a_1_2*v_2\nlet w_2 = a_2_1*v_1 + a_2_2*v_2"),
    (A + "let b = transpose(a) * [[1, 0], [0, 1]]",
     AH + "let b_1_1 = a_1_1*1 + a_2_1*0\nlet b_1_2 = a_1_1*0 + a_2_1*1\nlet b_2_1 = a_1_2*1 + a_2_2*0\nlet b_2_2 = a_1_2*0 + a_2_2*1"),
    (A + "let d = det(a)", AH + "let d = a_1_1*a_2_2 - a_1_2*a_2_1"),
    (A + "let t = trace(a)", AH + "let t = a_1_1 + a_2_2"),
    (A + "let t = a[2, 1]", AH + "let t = a_2_1"),
    (A + "let w = a^2 * v", AH + "let w_1 = (a_1_1*a_1_1 + a_1_2*a_2_1)*v_1 + (a_1_1*a_1_2 + a_1_2*a_2_2)*v_2\nlet w_2 = (a_2_1*a_1_1 + a_2_2*a_2_1)*v_1 + (a_2_1*a_1_2 + a_2_2*a_2_2)*v_2"),
    (S2 + "assume positive_definite(s)\nrequire det(s) > 0",
     S2H + "assume s_1_1 > 0\nassume s_1_1*s_2_2 - s_1_2*s_1_2 > 0\nrequire s_1_1*s_2_2 - s_1_2*s_1_2 > 0"),
    (S2 + "assume positive_semidefinite(s)\nrequire s[1, 2] == s[2, 1]",
     S2H + "assume s_1_1 >= 0\nassume s_2_2 >= 0\nassume s_1_1*s_2_2 - s_1_2*s_1_2 >= 0\nrequire s_1_2 == s_1_2"),
    (Z + "let p = z * w", ZH + "let p_re = z_re*w_re - z_im*w_im\nlet p_im = z_re*w_im + z_im*w_re"),
    (Z + "let m = abs(z)", ZH + "let m = hypot(z_re, z_im)"),
    (Z + "let c = conj(z)", ZH + "let c_re = z_re\nlet c_im = -z_im"),
    (Z + "let r = re(z) + im(w)", ZH + "let r = z_re + w_im"),
    (Z + "let s = z + 1", ZH + "let s_re = z_re + 1\nlet s_im = z_im + 0"),
    (Z + "let q = z / w", ZH + "let q_re = (z_re*w_re - z_im*(-w_im)) / (w_re*w_re + w_im*w_im)\nlet q_im = (z_re*(-w_im) + z_im*w_re) / (w_re*w_re + w_im*w_im)"),
    ("state v : vector 2 = [1.0, 0.0]\nloop 3 {\n advance v = [[0, 1], [1, 0]] * v\n}\nlet a = v[1]",
     "state v_1 = 1.0\nstate v_2 = 0.0\nloop 3 {\n let v_1_new = 0*v_1 + 1*v_2\n let v_2_new = 1*v_1 + 0*v_2\n advance v_1 = v_1_new\n advance v_2 = v_2_new\n}\nlet a = v_1"),
    ("state v : vector 2 = 1.0\nloop 3 {\n advance v = 2 * v\n}\nlet a = v[2]",
     "state v_1 = 1.0\nstate v_2 = 1.0\nloop 3 {\n advance v_1 = 2 * v_1\n advance v_2 = 2 * v_2\n}\nlet a = v_2"),
    ("input f : vector 2 of N in [0, 1]\ninput d : vector 2 of m in [0, 1]\nlet w : J = dot(f, d)",
     "input f_1 : N in [0, 1]\ninput f_2 : N in [0, 1]\ninput d_1 : m in [0, 1]\ninput d_2 : m in [0, 1]\nlet w : J = f_1*d_1 + f_2*d_2"),
    ("fn twice(v : vector 2) : vector 2 = 2 * v\n" + XY + "let s = dot(twice(x), y)", H + "let s = (2*x_1)*y_1 + (2*x_2)*y_2"),
]


class Shapes(unittest.TestCase):
    def test_a_shaped_model_is_the_model_written_by_hand(self):
        def meant(body):
            return c.Reader(f'model m "" {{\n{body}\n}}\n').models()

        for shaped, written in SHAPED_AND_BY_HAND:
            self.assertEqual(meant(shaped), meant(written), shaped)

    def test_what_does_not_go_together_is_refused(self):
        for body in ("let s = x * y", "let s = x + [1, 2, 3]", "let s = x[3]", "require x <= y", "let s = sqrt(x)"):
            with self.assertRaises(ValueError, msg=body):
                c.Reader(f'model m "" {{\n{XY}{body}\n}}\n').models()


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
        run = c.Run(c.Reader("model m {\n state x = 1.0\n state v = 0.0\n" + text + "\n}\n").models(), a)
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


class Solutions(unittest.TestCase):
    KEPLER = ("model m {\n input mean in [0, 3.14159265]\n input e in [0, 0.99]\n"
              " solve x in [0, 3.141592653589793] : x - e * sin(x) = mean\n require RULE\n}\n")

    def judged(self, text):
        return accepted(certificate(text, {"starts": [{"holds": True, "by": "stretches",
                                                      "stretches": [[3.141592653589793, "slope"]]}]},
                                    {"starts": [{"holds": True, "by": "slopes"}]}))

    def test_a_rule_about_the_one_solution(self):
        # The anomaly minus the mean anomaly is e sin x, which is seen once `mean` is read as the left side.
        self.assertTrue(self.judged(self.KEPLER.replace("RULE", "x >= mean")))
        for wrong in ("x <= mean", "x >= mean + 0.001", "x >= 1.5 * mean"):
            self.assertFalse(self.judged(self.KEPLER.replace("RULE", wrong)), wrong)

    def test_the_solution_is_enclosed_to_many_digits(self):
        text = "model m {\n input p in [1, 4]\n solve x in [0, 3] : x * x = p\n require x > 0\n}\n"
        model = c.Reader(text).models()
        low, high = c.the_solution(model, 0, [c.exact(2)])[0]
        real = c.root(c.exact(2))
        self.assertTrue(low <= real[1] and real[0] <= high)
        self.assertLess(high - low, c.ONE >> 40)

    def test_no_value_where_there_are_two(self):
        text = "model m {\n input p in [1, 4]\n solve x in [-3, 3] : x * x = p\n require x <= 5\n}\n"
        with self.assertRaises(c.Unknown):
            c.the_solution(c.Reader(text).models(), 0, [c.exact(2)])


class Systems(unittest.TestCase):
    TEXT = ("model m {\n input p in [1, 1.25]\n solve x in [0, 3], y in [0, 3] : x * x + y * y = p * p, y = x\n"
            " require RULE\n}\n")

    def boxes(self):
        # x = y = p / sqrt(2) lies in [0.70, 0.89].
        return c.sides_of([[0.4, 1.4], [0.4, 1.4]])

    def test_one_solution_for_every_input(self):
        model = c.Reader(self.TEXT.replace("RULE", "x <= p")).models()
        _, roots, wanted = c.counted_in_boxes(model, 0, [c.hull(c.exact(1), c.exact(1.25))], [self.boxes()])
        self.assertEqual((len(roots), wanted), (1, 1))

    def test_boxes_that_do_not_show_it_are_refused(self):
        model = c.Reader(self.TEXT.replace("RULE", "x <= p")).models()
        box = [c.hull(c.exact(1), c.exact(1.25))]
        empty = c.sides_of([[2.0, 2.5], [2.0, 2.5]])
        half = c.sides_of([[0.4, 1.4], [2.0, 2.5]])
        for shut in ([], [empty], [half], [self.boxes(), self.boxes()], [self.boxes()[:1]]):
            with self.assertRaises(c.Refused):
                c.counted_in_boxes(model, 0, box, shut)

    def test_a_rule_about_a_solution_of_two(self):
        solve = {"starts": [{"holds": True, "by": "boxes", "boxes": [[[0.4, 1.4], [0.4, 1.4]]]}]}
        rule = {"starts": [{"holds": True, "by": "slopes"}]}
        self.assertTrue(accepted(certificate(self.TEXT.replace("RULE", "x <= p"), solve, rule)))
        self.assertFalse(accepted(certificate(self.TEXT.replace("RULE", "x >= p"), solve, rule)))
        twice = self.TEXT.replace("y = x\n", "y = x has 2 solutions\n").replace("RULE", "p > 0")
        self.assertFalse(accepted(certificate(twice, solve, rule)))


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


def with_few_digits(bits):
    """The checker with bounds in units of 2^-bits, where a bound that is rounded the wrong way is seen at once."""
    # `mutate.py` puts a text with a mistake here.
    text = getattr(c, "TEXT_OF_THE_CHECKER", None) or pathlib.Path(c.__file__).read_text(encoding="utf-8")
    assert text.count("BITS = 256") == 1
    out = types.ModuleType("few")
    exec(compile(text.replace("BITS = 256", f"BITS = {bits}"), "few", "exec"), out.__dict__)
    return out


class FewDigits(unittest.TestCase):
    """What takes one unit at 256 bits, and is never seen there, is a sixteen-thousandth here."""

    few = with_few_digits(14)

    def holds(self, bounds, value, units, what):
        """The exact value lies between the bounds, and they are at most `units` apart."""
        low, high = (Fraction(b, self.few.ONE) for b in bounds)
        self.assertTrue(low <= value <= high, (what, float(low), float(value), float(high)))
        self.assertLessEqual(bounds[1] - bounds[0], units, what)

    def test_the_basic_operations_are_rounded_outwards(self):
        f, rng = self.few, random.Random(5)
        some = [0, 1, -1, 3, -7] + [rng.randint(-10 * f.ONE, 10 * f.ONE) for _ in range(60)]
        for a in some:
            x = Fraction(a, f.ONE)
            self.holds(f.square((a, a)), x * x, 1, ("square", x))
            if a > 0:
                low, high = (Fraction(b, f.ONE) for b in f.root((a, a)))
                self.assertTrue(low * low <= x <= high * high and high - low <= Fraction(1, f.ONE), x)
            for b in some:
                y = Fraction(b, f.ONE)
                self.holds(f.add((a, a), (b, b)), x + y, 0, ("+", x, y))
                self.holds(f.mul((a, a), (b, b)), x * y, 1, ("*", x, y))
                if b:
                    self.holds(f.div((a, a), (b, b)), x / y, 1, ("/", x, y))
        for v in (Fraction(1, 3), Fraction(-2, 7), Fraction(5), 0.1):
            self.holds(f.exact(v), Fraction(v), 1, v)

    def test_ranges_hold_what_their_ends_give(self):
        f, rng = self.few, random.Random(6)
        for _ in range(300):
            a, b = (tuple(sorted(rng.randint(-3 * f.ONE, 3 * f.ONE) for _ in "ab")) for _ in "ab")
            for x in (a[0], (a[0] + a[1]) // 2, a[1]):
                for y in (b[0], (b[0] + b[1]) // 2, b[1]):
                    p, q = Fraction(x, f.ONE), Fraction(y, f.ONE)
                    found = {"mul": (f.mul(a, b), p * q), "sub": (f.sub(a, b), p - q), "square": (f.square(a), p * p),
                             "cube": (f.whole_power(a, 3), p**3), "fourth": (f.whole_power(a, 4), p**4)}
                    if not b[0] <= 0 <= b[1]:
                        found["div"] = f.div(a, b), p / q
                        found["power -1"] = f.whole_power(b, -1), 1 / q
                    for what, (bounds, value) in found.items():
                        self.holds(bounds, value, 10**9, (what, a, b))

    def test_the_elementary_functions_are_rounded_outwards(self):
        f, rng = self.few, random.Random(7)
        self.holds(f.pi(), Fraction(math.pi), 200, "pi")
        self.holds(f.ln2(), Fraction(math.log(2)), 40, "ln 2")
        for _ in range(400):
            a = rng.randint(-4 * f.ONE, 4 * f.ONE)
            x, at = a / f.ONE, (a, a)
            self.holds(f.exp(at), Fraction(math.exp(x)), 40000, ("exp", x))
            self.holds(f.wave(at, 0), Fraction(math.sin(x)), 900, ("sin", x))
            self.holds(f.wave(at, 1), Fraction(math.cos(x)), 900, ("cos", x))
            self.holds(f.atan(at), Fraction(math.atan(x)), 900, ("atan", x))
            if a > 0:
                self.holds(f.ln(at), Fraction(math.log(x)), 900, ("ln", x))
                self.holds(f.log(at, 2), Fraction(math.log2(x)), 2000, ("log2", x))
                self.holds(f.log(at, 10), Fraction(math.log10(x)), 2000, ("log10", x))


SQUARE = "input x in [0, 10]\ninput y in [0, 10]\n"


class Conditions(unittest.TestCase):
    """Assumptions, rules with `or` and `implies`, and ranges with an end that is left out or missing (#274, #275)."""

    # Each of these is false for some input that it is about.
    FALSE = [
        SQUARE + "require x <= y",
        SQUARE + "assume x <= y\nrequire y <= x",
        SQUARE + "assume x <= y\nrequire x < y",
        SQUARE + "assume x < y\nrequire x + 0.001 <= y",
        SQUARE + "assume x <= y\nrequire y^2 - x^2 > 0",
        SQUARE + "require x <= 5 or x >= 6",
        SQUARE + "require x < y or y < x",
        SQUARE + "require x > 3 implies y > 3",
        SQUARE + "require not (x > 3 and y > 3)",
        "input x in (0, 1]\nrequire 1 / x <= 1e6",
        "input x in (0, 1]\nrequire x >= 1e-9",
        "input x in [0, 1]\nrequire 1 / x >= 1",
        "input x in [0, 1]\nrequire x > 0",
        "input x in [0, inf)\nrequire x <= 1e30",
        "input x in [0, inf)\nrequire x^2 >= x",
        "input x in (-inf, inf)\nrequire x^3 >= -1e40",
        "input x in (-inf, 1]\nrequire x^2 <= 1e9",
        "input x in [0, 1]\nrequire ln(x) <= 0",
        "input x in (0, 1)\nrequire x^2 < x - 1e-9",
        "input x in [0, 1)\nrequire x^2 < x",
        "input x in [0, inf)\nrequire exp(-x) < 1",
        "input x in [1, inf)\nrequire x / (x + 1) <= 0.999",
        "input x in [0, inf)\ninput y in [0, inf)\nrequire (x + y) / 2 >= sqrt(x * y) + 1e-9",
        "input x in [0, inf)\ninput y in [0, inf)\nrequire (x + y) / 2 > sqrt(x * y)",
        SQUARE + "assume x <= y\nassume y <= x\nrequire x < 5",
        "input a in [0, 3]\ninput b in [0, 3]\ninput d in [0, 3]\nassume a <= b + d\nassume b <= a + d\nrequire (a + b - d) * (b + d - a) * (d + a - b) >= 0",
        "input x in [-1, 1]\nrequire x > 0 implies ln(x) <= x - 1.0001",
    ]
    TRUE = [
        SQUARE + "assume x <= y\nrequire y^2 - x^2 >= 0",
        SQUARE + "assume x < y\nrequire atan(x) < atan(y)",
        SQUARE + "require x > y implies x^2 > y^2",
        "input x in (0, 1]\nrequire 1 / x >= 1",
        "input x in (0, 1)\nrequire x^2 < x",
        "input x in [-1, 1]\nrequire x > 0 implies ln(x) <= x - 1",
        "input x in [0, inf)\nrequire exp(-x) <= 1",
        "input x in (-inf, 0]\nrequire x^3 <= x^2",
        "input a in (0, inf)\ninput b in (0, inf)\ninput d in (0, inf)\nassume a < b + d and b < a + d and d < a + b\n"
        "require (a + b - d) * (b + d - a) * (d + a - b) > 0",
    ]

    @staticmethod
    def claim(body, holds, by):
        return accepted(certificate("model m {\n" + body + "\n}\n", {"starts": [{"holds": holds, "by": by}]}))

    def test_what_is_false_somewhere_is_refused(self):
        for body in self.FALSE:
            for by in ("formula", "bounds"):
                self.assertFalse(self.claim(body, True, by), body)

    def test_what_is_true_is_shown_and_not_its_opposite(self):
        for body in self.TRUE:
            self.assertTrue(self.claim(body, True, "formula"), body)
            self.assertFalse(self.claim(body, False, "formula"), body)

    def test_a_formula_as_clauses_says_the_same(self):
        def plain(e, at):
            if e[0] == "not":
                return not plain(e[1], at)
            if e[0] in ("and", "or"):
                both = plain(e[1], at), plain(e[2], at)
                return all(both) if e[0] == "and" else any(both)
            return one(e[1], at[e[2][1]], at[e[3][1]])

        def one(sign, a, b):
            return {"<": a < b, "<=": a <= b, ">": a > b, ">=": a >= b, "==": a == b, "!=": a < b or a > b}[sign]

        rng, names = random.Random(8), "abc"

        def formula(depth):
            if depth == 0:
                signs = ["<", "<=", ">", ">=", "==", "!="]
                return ("compare", rng.choice(signs), *(("name", rng.choice(names)) for _ in "ab"))
            kind = rng.choice(["not", "and", "or", "or"])
            return (kind, *(formula(depth - 1) for _ in range(1 if kind == "not" else 2)))

        for _ in range(60):
            e = formula(rng.choice([1, 2, 3]))
            form = c.clauses(e, False)
            for values in itertools.product((0, 1, math.nan), repeat=3):
                at = dict(zip(names, values))
                written = all(any(one(s, at[x[1]], at[y[1]]) != no for no, s, x, y in row) for row in form)
                self.assertEqual(written, plain(e, at), (e, at))


class LargeNumbers(unittest.TestCase):
    def test_a_number_with_a_million_digits_is_not_written_out(self):
        for x in (10**12, 200_000, -(10**12)):
            low, high = c.exp((x * c.ONE, x * c.ONE))
            self.assertLess(low, high)
            self.assertTrue(low == 0 if x < 0 else high is c.FAR)
        body = "input x in [0, inf)\nrequire exp(exp(x)) >= 1"
        self.assertTrue(Conditions.claim(body, True, "bounds"))
        self.assertFalse(Conditions.claim(body, False, "bounds"))
        with self.assertRaises(c.Unknown):
            c.whole_power((c.ONE << 4000, c.ONE << 4000), 10000)

    def test_what_has_no_end_keeps_its_order(self):
        some = [c.NEAR, -5, 0, 7, c.FAR]
        for i, a in enumerate(some):
            for j, b in enumerate(some):
                self.assertEqual((a < b, a <= b, a > b, a >= b), (i < j, i <= j, i > j, i >= j), (i, j))
        half = (c.ONE // 2, c.FAR)
        self.assertEqual(c.div(c.UNIT, half), (0, 2 * c.ONE))
        self.assertEqual(c.mul((0, c.ONE), half), (0, c.FAR))
        self.assertEqual(c.div(half, half), (0, c.FAR))
        self.assertEqual(c.add(half, c.neg(half)), (c.NEAR, c.FAR))


class OtherModels(unittest.TestCase):
    """`use beam`, where the text of `beam` is behind the model (#276)."""

    BEAM = ("\nmodel beam {\n const k = 2\n input a : mm in [1, 2]\n input b : mm in [1, 2]\n let area = k * a * b\n"
            " let half = area / 2\n fn twice(x) = k * x\n state s = a\n}\n")

    def claim(self, body, behind=BEAM):
        return accepted(certificate("model m {\n use \"parts/beam.ap\"\n" + body + "\n}\n" + behind, {"starts": [{"holds": True}]}))

    def test_a_line_there_is_a_function_here(self):
        self.assertTrue(self.claim("input x : mm in [1, 3]\nrequire beam.area(x, 2 mm) <= 12 mm^2"))
        self.assertFalse(self.claim("input x : mm in [1, 3]\nrequire beam.area(x, 2 mm) <= 11.9 mm^2"))
        self.assertTrue(self.claim("input x : mm in [1, 3]\nrequire beam.half(x, 1 mm) <= 3 mm^2"))
        # `k` is one thing there and another here.
        self.assertTrue(self.claim("const k = 5\ninput x in [1, 3]\nrequire beam.twice(x) + beam.k + k <= 13"))

    def test_what_cannot_be_used_is_refused(self):
        def fine(line, behind=self.BEAM):
            try:
                return self.claim("input x in [1, 3]\n" + line, behind)
            except (ValueError, KeyError):
                return False

        self.assertTrue(fine("require beam.twice(x) <= 6"))
        for line in ("require beam.s <= 9", "let z = 1 m\nrequire beam.area(z, z) <= 9e9 mm^2", "require beam.other(1) <= 9",
                     "use other\nrequire x <= 3", "let a.b = 1\nrequire x <= 3", "require twice(x) <= 6"):
            self.assertFalse(fine(line), line)
        self.assertFalse(fine("require x <= 3", ""))


class Lines(unittest.TestCase):
    def test_a_line_goes_on_in_brackets_and_around_an_operator(self):
        read = lambda body: c.Reader("model m {\n input x in [0, 1]\n" + body + "\n}\n").models()["body"]
        one = read("let a = (x + 1) * 2 - 3\nrequire a > -5 and a < 5\nrequire x > 0 implies a > -9")
        for body in ("let a = (x\n+ 1)\n* 2 - 3\nrequire a > -5\nand a < 5\nrequire x > 0\nimplies a > -9",
                     "let a =\n(x + 1) * # why\n\n2 -\n3\nrequire a > -5 and\na < 5\nrequire x > 0 implies\na > -9",
                     "let a = (x + /* a \" /* in */ a\ncomment */ 1) * 2 - 3 // \"/*\nrequire a > -5 and a < 5\nrequire x > 0 implies a > -9"):
            self.assertEqual(read(body), one, body)
        with self.assertRaises(ValueError):
            read("let a = x\n2")


class Builtins(unittest.TestCase):
    """Every function of the language, said of the numbers from 1 to 2: what is true is shown, and what is false by a
    little is not. The proofs of the catalogue call few of them, so a wrong formula in the checker for one of the rest
    would not have been noticed."""

    # A true claim and a false one about the same, each a condition on x and y between 1 and 2.
    PAIRS = [
        ("hypot(x, y) <= 3", "hypot(x, y) <= 2.8"), ("hypot(x, y) >= x", "hypot(x, y) <= x"),
        ("min(x, y) <= x", "min(x, y) >= x"), ("max(x, y) >= x", "max(x, y) <= x"),
        ("min(x, y) + max(x, y) >= x + y", "min(x, y) + max(x, y) > x + y"),
        ("clamp(x, y, 3) >= y", "clamp(x, y, 3) <= y"), ("clamp(x, 0, y) <= y", "clamp(x, 0, y) >= y"),
        ("lerp(x, y, 0) >= x", "lerp(x, y, 1) >= x"), ("lerp(x, y, 0.5) <= 2", "lerp(x, y, 0.5) <= 1.9"),
        ("fma(x, y, 1) >= x * y + 1", "fma(x, y, 1) > x * y + 1"),
        ("x % 3 <= x", "x % 3 < x"),
        # Steps, said of what they are on all of the box: one box is not cut here.
        ("floor(x) >= 1", "floor(x) >= 2"), ("ceil(x) <= 2", "ceil(x) <= 1"),
        ("round(x) >= 1", "round(x) >= 1.5"), ("trunc(x) <= 2", "trunc(x) <= 1"),
        ("pow(x, 3) >= x", "pow(x, 3) <= x"), ("x^(-2) <= 1", "x^(-2) < 1"),
        ("x^1.5 >= x", "x^1.5 <= x"), ("cbrt(x) <= x", "cbrt(x) >= x"),
        ("atan2(y, x) <= 1.2", "atan2(y, x) <= 0.7"),
        ("log2(x) <= 1", "log2(x) <= 0.9"), ("log10(x) <= 0.4", "log10(x) <= 0.2"),
        ("asin(x / 2) <= 1.6", "asin(x / 2) <= 1.5"), ("acos(x / 2) >= -0.1", "acos(x / 2) >= 0.1"),
        # Up to the ends of their domain, -1 and 1.
        ("asin(x - 1) <= 1.58", "asin(x - 1) <= 1.5"), ("acos(x - 1) <= 1.58", "acos(x - 1) <= 1"),
        ("asin(1 - x) >= -1.58", "asin(1 - x) >= -1.5"),
        # The three places where atan2 cannot jump: to the right of the y axis, above it and below it.
        ("atan2(y - 3, x - 3) <= -1.9", "atan2(y - 3, x - 3) <= -2.5"),
        ("atan2(y, x - 3) >= 1.9", "atan2(y, x - 3) >= 2.5"),
        ("cbrt(x - 1.5) <= 0.8", "cbrt(x - 1.5) <= 0.7"), ("cbrt(0 - x) <= -1", "cbrt(0 - x) <= -1.2"),
        ("sinh(x) >= x", "sinh(x) <= x"), ("cosh(x) >= 1", "cosh(x) <= 2"),
        ("tanh(x) < 1", "tanh(x) < 0.9"), ("tan(x / 2) > 0", "tan(x / 2) < 1"),
        ("abs(x - y) <= 1", "abs(x - y) <= 0.5"),
        ("x > 1.5 and y > 1.5 implies x + y > 3", "x > 1.5 or y > 1.5 implies x + y > 3"),
        ("(if x > y then x else y) >= 1", "(if x > y then x else y) >= 1.5"),
        ("sqrt(x * x) >= x", "sqrt(x * x) > x"),
    ]

    @staticmethod
    def claim(body, by):
        model = "model m {\n input x in [1, 2]\n input y in [1, 2]\n require " + body + "\n}\n"
        return accepted(certificate(model, {"starts": [{"holds": True, "by": by}]}))

    def test_what_is_true_is_shown(self):
        for right, _ in self.PAIRS:
            self.assertTrue(self.claim(right, "formula") or self.claim(right, "bounds"), right)

    def test_what_is_false_somewhere_is_refused(self):
        for _, wrong in self.PAIRS:
            for by in ("formula", "bounds"):
                self.assertFalse(self.claim(wrong, by), f"{by}: {wrong}")


class Induction(unittest.TestCase):
    SUM = ("model m {\n input n : count in [1, 40]\n state k = 0.0\n state sum = 0.0\n loop n {\n advance k = k + 1\n"
           " advance sum = sum + k\n }\n RULE\n}\n")

    def claim(self, rule, closed, start=1):
        """`closed` is what sum is after so many rounds, as a list of [factor, power]."""
        form = lambda parts: [[f, [[1, p]] if p else []] for f, p in parts]
        states = [["k", form([["1", 1]])], ["sum", form(closed)]]
        steps = {"input": 0, "from": start, "rounds": 1, "states": states}
        return accepted(certificate(self.SUM.replace("RULE", rule), {"induction": steps}))

    def test_a_closed_form_has_to_be_right_at_every_step(self):
        right = [["1/2", 2], ["1/2", 1]]
        self.assertTrue(self.claim("require sum <= n * n", right))
        self.assertFalse(self.claim("require sum >= n * n", right))
        # n² is right after no round and after one, and not after two.
        self.assertFalse(self.claim("require sum >= n * n", [["1", 2]]))
        # And this one from the second on, but not at the start.
        self.assertFalse(self.claim("require sum >= n * n / 2 + n / 2 + 1", right + [["1", 0]]))

    def test_a_rule_that_does_not_carry_itself_on_is_refused(self):
        text = ("model m {\n input n : count in [0, 30]\n state x = 1.0\n loop n {\n advance x = x * FACTOR\n }\n"
                " require x >= 0.5\n}\n")
        steps = {"induction": {"input": 0, "from": 0, "rounds": 1, "states": []}}
        self.assertFalse(accepted(certificate(text.replace("FACTOR", "0.5"), steps)))
        self.assertTrue(accepted(certificate(text.replace("FACTOR", "1"), steps)))


if __name__ == "__main__":
    unittest.main()
