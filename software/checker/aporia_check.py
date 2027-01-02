#!/usr/bin/env python3
"""Check a proof that `aporia prove --certificate FILE` wrote, without believing `aporia`.

usage: aporia_check.py CERTIFICATE [MODEL.ap]

The certificate holds the text of the model, how its domain was cut into boxes, and what was claimed for each
box. This program reads the text itself and shows every claim again, with its own arithmetic. It uses nothing of
APORIA and nothing outside Python's standard library. With MODEL.ap it also checks that the certificate is about
that file.

What is shown is about the model as mathematics, with real numbers. A number in the text stands for the binary64
number nearest to it, as in APORIA.

Exit code 0: every claim is shown. 1: at least one is not. 2: the files cannot be read.

The parts, in this order: reading a model; numbers with their bounds; elementary functions; running a model with
bounds and slopes; polynomials; induction; equations; differential equations; the certificate.
"""
import functools
import itertools
import json
import math
import re
import sys
from fractions import Fraction
from typing import Any, Callable

sys.setrecursionlimit(20000)


class Refused(Exception):
    """The claim is not shown."""


class Unknown(Refused):
    """The model does something that cannot be followed on this box."""


class Nowhere(Unknown):
    """A value that does not exist for any input of the box, such as the logarithm of a negative number."""


# ------------------------------------------------------------------------------------------- reading a model

TOKEN = re.compile(
    r"""(?P<space>[ \t\r]+)|(?P<comment>(?:\#|//)[^\n]*)|(?P<text>"(?:\\.|[^"\\])*")
      |(?P<number>(?:\d[\d_]*(?:\.\d[\d_]*)?|\.\d[\d_]*)(?:[eE][+-]?\d+)?)|(?P<name>[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)
      |(?P<sign><=|>=|==|!=|\*\*|\.\.|[-+*/^%(){}\[\],:;=<>~'])|(?P<line>\n)|(?P<other>.)""",
    re.X,
)

NAMED = {"pi": math.pi, "tau": math.tau, "e": math.e, "sqrt2": math.sqrt(2)}
NATURE = {
    "caesium_frequency": 9192631770.0,
    "speed_of_light": 299792458.0,
    "planck_constant": 6.62607015e-34,
    "elementary_charge": 1.602176634e-19,
    "boltzmann_constant": 1.380649e-23,
    "avogadro_constant": 6.02214076e23,
    "luminous_efficacy": 683.0,
    "reduced_planck_constant": 1.0545718176461565e-34,
    "molar_gas_constant": 8.31446261815324,
    "faraday_constant": 96485.33212331001,
    "stefan_boltzmann_constant": 5.670374419184429e-08,
}


# The units a model may use: the powers of metre, kilogram, second, ampere, kelvin, mole and candela, and the
# scale as a quotient of two numbers.
BASE = {"m": 0, "metre": 0, "meter": 0, "kg": 1, "kilogram": 1, "s": 2, "second": 2, "sec": 2, "A": 3, "ampere": 3,
        "amp": 3, "K": 4, "kelvin": 4, "mol": 5, "mole": 5, "cd": 6, "candela": 6}
DERIVED = """
1 rad radian sr steradian count | 1/s Hz hertz Bq becquerel | kg*m/s^2 N newton | kg/m/s^2 Pa pascal
kg*m^2/s^2 J joule | kg*m^2/s^3 W watt | A*s C coulomb | W/A V volt | C/V F farad | V/A Ohm ohm | A/V S siemens
V*s Wb weber | V*s/m^2 T tesla | V*s/A H henry | cd lm lumen | cd/m^2 lx lux | m^2/s^2 Gy gray Sv sievert | mol/s kat katal
"""
MULTIPLES = """
m km 1e3 cm 1e-2 mm 1e-3 um 1e-6 nm 1e-9 au 149597870700 | kg g 1e-3 gram 1e-3 mg 1e-6 ug 1e-9 t 1e3
s ms 1e-3 us 1e-6 ns 1e-9 min 60 h 3600 hr 3600 hour 3600 day 86400 | m^3 L 1e-3 litre 1e-3 mL 1e-6
Hz kHz 1e3 MHz 1e6 GHz 1e9 | N kN 1e3 MN 1e6 | Pa hPa 1e2 kPa 1e3 MPa 1e6 GPa 1e9 bar 1e5
J kJ 1e3 MJ 1e6 GJ 1e9 kWh 3600000 eV 1.602176634e-19 keV 1.602176634e-16 MeV 1.602176634e-13 GeV 1.602176634e-10
W mW 1e-3 kW 1e3 MW 1e6 GW 1e9 | V mV 1e-3 kV 1e3 | A mA 1e-3 uA 1e-6 kA 1e3 | Ohm kOhm 1e3 MOhm 1e6
F uF 1e-6 nF 1e-9 pF 1e-12 | T mT 1e-3 | mol mmol 1e-3 kmol 1e3 | 1 percent 1e-2 deg 0.017453292519943295
"""
PLAIN = ((0,) * 7, 1.0, 1.0)


def u_times(a, b, sign=1):
    """The product of two units, or with -1 their quotient."""
    up, down = (b[1], b[2]) if sign > 0 else (b[2], b[1])
    return tuple(x + sign * y for x, y in zip(a[0], b[0])), a[1] * up, a[2] * down


def u_power(a, n):
    out = PLAIN
    for _ in range(abs(n)):
        out = u_times(out, a, 1 if n > 0 else -1)
    return out


def u_root(a, n):
    if any(p % n for p in a[0]):
        raise ValueError("the root of a unit that has none")
    of = math.sqrt if n == 2 else lambda v: round(v ** (1 / 3), 12) if v >= 1 else v ** (1 / 3)
    return tuple(p // n for p in a[0]), of(a[1]), of(a[2])


def u_scale(a):
    return a[1] / a[2]


def u_factors(a, b):
    """What a number counted in `a` is multiplied by, and then divided by, to be counted in `b`."""
    if a[0] != b[0]:
        raise ValueError("two different kinds of quantity")
    if abs(u_scale(a) - u_scale(b)) <= 1e-12 * max(u_scale(a), u_scale(b)):
        return 1.0, 1.0
    up, down = a[1] * b[2], a[2] * b[1]
    if up.is_integer() and down.is_integer() and max(up, down) < 9e15:
        common = math.gcd(int(up), int(down))
        return up / common, down / common
    return up, down


def u_table():
    out = {n: (tuple(int(i == k) for i in range(7)), 1.0, 1.0) for n, k in BASE.items()}

    def read(text):
        unit, sign = PLAIN, 1
        for part in re.split(r"([*/])", text):
            if part in "*/":
                sign = 1 if part == "*" else -1
            elif part != "1":
                name, _, power = part.partition("^")
                unit = u_times(unit, u_power(out[name], int(power or 1)), sign)
        return unit

    for row in re.split(r"[|\n]", DERIVED):
        words = row.split()
        for name in words[1:]:
            out[name] = read(words[0])
    for row in re.split(r"[|\n]", MULTIPLES):
        words = row.split()
        for name, factor in zip(words[1::2], words[2::2]):
            base, factor = read(words[0]), float(factor)
            inverse = float(round(1 / factor))
            ratio = (1.0, inverse) if factor < 1 and inverse < 1e15 and 1 / inverse == factor else (factor, 1.0)
            out[name] = (base[0], *ratio)
    return out


UNITS = u_table()
NATURE_UNITS = {
    "caesium_frequency": "1/s", "speed_of_light": "m/s", "planck_constant": "J*s", "elementary_charge": "C",
    "boltzmann_constant": "J/K", "avogadro_constant": "1/mol", "luminous_efficacy": "lm/W",
    "reduced_planck_constant": "J*s", "molar_gas_constant": "J/mol/K", "faraday_constant": "C/mol",
    "stefan_boltzmann_constant": "W/m^2/K^4",
}


GREEK = ("alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma sigma tau "
         "upsilon phi chi psi omega").split()
LETTERS = {chr(0x3B1 + i): w for i, w in enumerate(GREEK)}
LETTERS |= {chr(0x391 + i): w.capitalize() for i, w in enumerate(GREEK) if i != 17}
LETTERS |= {"\xb5": "mu", "\u03d1": "theta", "\u03d5": "phi", "\u03f5": "epsilon"}
SIGNS = {"\u2264": "<=", "\u2265": ">=", "\u2260": "!=", "\u2248": "~", "\xb7": "*", "\xd7": "*", "\u22c5": "*",
         "\xf7": "/", "\u2212": "-", "\u221e": "inf", "\xb2": "^2", "\xb3": "^3"}


def spelled(text):
    """The text with the letters and signs that are on no keyboard spelled out: \u03b8 is `theta`, \u0394t is `Delta_t`."""
    out: list[str] = []
    greek = False
    inside = lambda c: c.isascii() and (c.isalnum() or c == "_")
    for c in text:
        if c in LETTERS:
            if out and inside(out[-1][-1]) and out[-1][-1] != "_":
                out.append("_")
            out.append(LETTERS[c])
        else:
            if greek and inside(c) and c != "_":
                out.append("_")
            out.append(SIGNS.get(c, c))
        greek = c in LETTERS
    return "".join(out)


def without_blocks(text):
    """The text with spaces in the place of `/* comments */`, which may stand in each other."""
    out, depth, at = [], 0, 0
    whole = re.compile(r'"(?:\\.|[^"\\])*"|(?:#|//)[^\n]*')
    while at < len(text):
        two, word = text[at : at + 2], None if depth else whole.match(text, at)
        if word:
            out.append(word.group())
        elif two == "/*" or (two == "*/" and depth):
            depth += 1 if two == "/*" else -1
            out.append("  ")
        else:
            out.append(" " if depth else text[at])
        at += len(out[-1])
    return "".join(out)


def goes_on(kind, word, here=True):
    """Whether a line goes on with this word at its beginning, or after it at its end."""
    if kind == "sign":
        return word in ("+", "-", "*", "/", "^", "**", "%", "<", "<=", ">", ">=", "==", "!=", "~", ",", "=", "..")
    return kind == "name" and word in ("and", "or", "implies", "then", "else") + (() if here else ("not",))


class Reader:
    """Recursive descent over the tokens. An expression is a tuple whose first entry says what it is."""

    def __init__(self, text):
        self.tokens: list[tuple[str, str]] = []
        self.places: list[tuple[int, int]] = []
        depth = 0
        text = without_blocks(spelled(text))
        for m in TOKEN.finditer(text):
            kind, word = m.lastgroup or "", m.group()
            if kind == "other":
                raise ValueError(f"unexpected character {word!r}")
            if kind in ("space", "comment") or (kind == "line" and depth):
                continue
            depth += (word in ("(", "[")) - (word in (")", "]")) if kind == "sign" else 0
            if goes_on(kind, word):
                # A statement does not begin with an operator, so the line before goes on here.
                while self.tokens and self.tokens[-1][0] == "line":
                    self.tokens.pop()
                    self.places.pop()
            if kind == "line" and self.tokens and goes_on(*self.tokens[-1], here=False):
                continue
            self.tokens.append((kind, word if word != "**" else "^"))
            self.places.append(m.span())
        self.tokens.append(("end", ""))
        self.places.append((len(text),) * 2)
        self.at = 0

    def word(self):
        return self.tokens[self.at][1]

    def kind(self):
        return self.tokens[self.at][0]

    def take(self, *wanted):
        word = self.word()
        if wanted and word not in wanted:
            raise ValueError(f"expected {' or '.join(wanted)}, found {word!r}")
        self.at += 1
        return word

    def eat(self, word):
        if self.word() == word and self.kind() != "text":
            self.at += 1
            return True
        return False

    def lines(self):
        while self.kind() == "line":
            self.at += 1

    def name(self):
        if self.kind() != "name":
            raise ValueError(f"expected a name, found {self.word()!r}")
        return self.take()

    def unit(self):
        """What stands behind a colon: a unit, or a shape with or without one."""
        if not self.eat(":"):
            return None
        complex_ = self.eat("complex")
        sides, symmetric = [], False
        if self.eat("vector"):
            sides = [self.atom()]
        elif self.eat("matrix"):
            sides = [self.atom()]
            self.take("by")
            sides.append(self.atom())
        elif self.eat("symmetric"):
            side = self.atom()
            sides, symmetric = [side, side], True
        elif not complex_:
            return self.expression()
        return ("shaped", complex_, tuple(sides), symmetric, self.expression() if self.eat("of") else None)

    def close(self, ahead=0):
        """Does a token follow the one before it without a space?"""
        at = self.at + ahead
        return at + 1 < len(self.places) and self.places[at - 1][1] == self.places[at][0]

    def note(self):
        if self.kind() == "text":
            self.take()

    def model(self):
        self.lines()
        self.take("model")
        name = self.name()
        self.note()
        self.take("{")
        return name, self.block()

    def models(self):
        """The first model of the text, with what it uses of the others behind it."""
        name, lines = self.model()
        others = {}
        self.lines()
        while self.kind() != "end":
            other, body = self.model()
            if other in others or other == name:
                raise ValueError(f"two models are called `{other}`")
            others[other] = body
            self.lines()
        return Meaning(name, lines, others).model

    def block(self):
        """The lines as they are written. What they mean is worked out by `Meaning`."""
        body: list[tuple[Any, ...]] = []
        while True:
            self.lines()
            if self.eat("}"):
                return body
            if self.eat(";"):
                continue
            word = self.name()
            if word == "input":
                name, unit = self.name(), self.unit()
                self.take("in")
                if self.eat("{"):
                    values = [self.expression()]
                    while self.eat(","):
                        values.append(self.expression())
                    self.take("}")
                    body.append((word, name, unit, values, None))
                else:
                    lo, hi, left_out = self.ends()
                    body.append((word, name, unit, [lo, hi], left_out))
                self.note()
            elif word in ("state", "let", "const"):
                name, unit = self.name(), self.unit()
                self.take("=")
                value = self.expression()
                body.append((word, name, unit or self.unit(), value))
            elif word == "fn":
                name = self.name()
                given: list[tuple[str, Any]] = []
                self.take("(")
                while not self.eat(")"):
                    if given:
                        self.take(",")
                    given.append((self.name(), self.unit()))
                unit = self.unit()
                self.take("=")
                value = self.expression()
                body.append((word, name, given, unit or self.unit(), value))
            elif word == "advance":
                name = self.name()
                self.take("=")
                body.append((word, name, self.expression()))
            elif word == "loop":
                index = None
                if self.kind() == "name" and self.tokens[self.at + 1] == ("name", "in"):
                    index = self.take()
                    self.take("in")
                    first, trip = self.range()
                    index = (index, first)
                else:
                    trip = self.expression()
                self.take("{")
                body.append((word, trip, self.block(), index))
            elif word == "use":
                # In quotes a file, whose name is that of its model. Its text is behind this one.
                name = self.take()
                if name[0] == '"':
                    name = re.sub(r"\.ap$", "", re.split(r"[/\\]", name[1:-1])[-1]).replace("-", "_")
                body.append((word, name))
            elif word in ("require", "assume"):
                body.append((word, *self.require()))
            elif word == "solve":
                body.append(self.solve())
            elif word == "flow":
                duration = self.expression()
                if self.eat("in"):
                    self.take()
                    self.take("steps")
                self.take("{")
                body.append((word, duration, self.rates()))
            elif word in ("watch", "check"):
                while self.kind() not in ("line", "end"):
                    self.at += 1
            else:
                raise ValueError(f"`{word}` is not followed here")

    def range(self):
        first = self.sum()
        self.take("..")
        return first, self.sum()

    def ends(self):
        """`[a, b]`, with a round bracket at an end that is left out."""
        below = self.take("[", "(") == "("
        lo = self.expression()
        self.take(",")
        hi = self.expression()
        return lo, hi, (below, self.take("]", ")") == ")")

    def rates(self):
        out: list[tuple[Any, ...]] = []
        while True:
            self.lines()
            if self.eat("}"):
                return out
            word = self.name()
            if word == "let" and self.word() != "'":
                name, unit = self.name(), self.unit()
                self.take("=")
                value = self.expression()
                out.append(("let", name, value, unit or self.unit()))
            else:
                self.take("'")
                self.take("=")
                out.append(("rate", word, self.expression()))

    def require(self) -> tuple[Any, ...]:
        """What is required as it is written. `Meaning` splits it into its rules, once it knows the names."""
        value = self.expression()
        premises = [value]
        while self.kind() == "name" and self.eat("implies"):
            premises.append(self.expression())
        value = premises.pop()
        while premises:
            value = ("or", ("not", premises.pop()), value)
        ends = self.ends() if self.eat("in") else None
        tolerance = self.expression() if ends is None and self.eat("within") else None
        self.note()
        return (value, ends, tolerance)

    def solve(self):
        unknowns = []
        while True:
            name, unit = self.name(), self.unit()
            self.take("in")
            lo, hi, _ = self.ends()
            unknowns.append((name, unit, (lo, hi)))
            if not self.eat(","):
                break
            self.lines()
        self.take(":")
        equations: list[tuple[Any, Any]] = []
        while len(equations) < len(unknowns):
            if equations:
                self.take(",")
            self.lines()
            left = self.expression()
            self.take("=")
            equations.append((left, self.expression()))
        count = 1
        if self.eat("has"):
            count = int(self.take())
            self.take("solution", "solutions")
        self.note()
        if len(unknowns) == 1:
            return ("solve", *unknowns[0], *equations[0], count)
        if len(unknowns) > 3:
            raise ValueError("at most three unknowns are solved for")
        return ("system", unknowns, equations, count)

    def expression(self):
        out = self.either()
        if self.kind() == "name" and self.eat("to"):
            out = ("to", out, self.product())
        return out

    def either(self):
        out = self.conjunction()
        while self.eat("or"):
            out = ("or", out, self.conjunction())
        return out

    def conjunction(self):
        out = self.comparison()
        while self.eat("and"):
            out = ("and", out, self.comparison())
        return out

    def comparison(self):
        """a < b <= c is a < b and b <= c, when both go the same way."""
        left, out = self.sum(), None
        while self.word() in ("<", "<=", ">", ">=", "==", "!=", "~") and self.kind() == "sign":
            sign, right = self.take(), self.sum()
            link = ("compare", sign, left, right)
            if out is not None and (sign[0] != way or sign in ("!=", "~")):
                raise ValueError("two comparisons that do not go the same way")
            both: tuple[Any, ...] = link if out is None else ("and", out, link)
            out, left, way = both, right, sign[0]
        return left if out is None else out

    def sum(self):
        out = self.product()
        while self.kind() == "sign" and self.word() in ("+", "-"):
            out = (self.take(), out, self.product())
        return out

    def product(self):
        out = self.signed()
        while self.kind() == "sign" and self.word() in ("*", "/", "%"):
            out = (self.take(), out, self.signed())
        return out

    def signed(self):
        if self.kind() == "name" and self.word() == "not" and self.tokens[self.at + 1][1] == "(":
            self.take()
            return ("not", self.signed())
        if self.kind() == "sign" and self.eat("-"):
            inner = self.signed()
            return ("quantity", -inner[1], inner[2]) if inner[0] == "quantity" else ("minus", inner)
        base = self.atom()
        while self.kind() == "sign" and self.eat("["):
            at = [self.expression()]
            while self.eat(","):
                at.append(self.expression())
            self.take("]")
            base = ("index", base, *at)
        if self.kind() == "sign" and self.eat("^"):
            return ("^", base, self.signed())
        return base

    def atom(self):
        if self.kind() == "number":
            text = self.take().replace("_", "")
            if self.kind() == "name" and self.word() in UNITS:
                return ("quantity", float(text), self.written_unit())
            if self.word() == "1" and self.tokens[self.at + 1][1] == "/" and self.close(1) and self.close(2) \
                    and self.tokens[self.at + 2][1] in UNITS:
                self.take()
                return ("quantity", float(text), self.written_unit(("number", 1.0)))
            return ("number", float(text))
        if self.eat("("):
            out = self.expression()
            self.take(")")
            return out
        if self.eat("["):
            items = [self.expression()]
            while self.eat(","):
                items.append(self.expression())
            self.take("]")
            return ("list", *items)
        name = self.name()
        if name == "if" and (self.kind() in ("name", "number") or self.word() in ("(", "-")):
            condition = self.either()
            self.take("then")
            self.lines()
            then = self.either()
            self.lines()
            self.take("else")
            self.lines()
            return ("if", condition, then, self.either())
        if name in ("sum", "product") and self.word() == "(" and self.tokens[self.at + 2] == ("name", "in"):
            self.take("(")
            index = self.name()
            self.take("in")
            first, last = self.range()
            self.take(":")
            body = self.expression()
            self.take(")")
            return (name, index, first, last, body)
        if self.eat("("):
            arguments = [self.expression()]
            while self.eat(","):
                arguments.append(self.expression())
            self.take(")")
            return ("call", name, arguments)
        return ("name", name)


    def written_unit(self, first=None):
        """The unit behind a number: `m/s^2`, `J/(mol*K)`, `1/s`. It has no space in it."""
        out = first or self.unit_power()
        while self.word() in ("*", "/") and self.close():
            name, bracket = self.tokens[self.at + 1], self.tokens[self.at + 1][1] == "("
            if (self.tokens[self.at + 2] if bracket else name)[1] not in UNITS or not self.close(1):
                break
            sign = self.take()
            if self.eat("("):
                right = self.product()
                self.take(")")
            else:
                right = self.unit_power()
            out = (sign, out, right)
        return out

    def unit_power(self):
        out: tuple[Any, ...] = ("name", self.name())
        if self.word() == "^" and self.close():
            self.take()
            out = ("^", out, self.signed())
        return out


def endless(e):
    return e == ("name", "inf") or (e[0] == "minus" and endless(e[1]))


def split(value, ends, tolerance) -> list[tuple[Any, ...]]:
    """The rules that one `require` line is: its comparisons."""
    out: list[tuple[Any, ...]] = []
    if ends:
        lo, hi, left_out = ends
        for sign, end, out_of_it in ((">", lo, left_out[0]), ("<", hi, left_out[1])):
            if not endless(end):
                out.append(("require", sign if out_of_it else sign + "=", value, ("end", end), None))
        return out
    parts = [value]
    while parts[0][0] == "and":
        parts[0:1] = parts[0][1:]
    for part in parts:
        if part[0] == "call" and part[1] == "finite":
            out.append(("require", "finite", part[2][0], None, None))
        elif part[0] == "compare" and part[1] != "!=":
            out.append(("require", part[1], part[2], part[3], tolerance or ("number", 0.0)))
        else:
            out.extend(("require", "any", clause, None, None) for clause in clauses(part, False))
    return out


def clauses(e, denied):
    """A formula of comparisons as a list of which each has to be true, and each a list of which one has to be: its
    conjunctive normal form. An entry is (denied, sign, left, right). `a != b` is `a < b or a > b`."""
    kind = e[0]
    if kind == "not":
        return clauses(e[1], not denied)
    if kind in ("and", "or"):
        a, b = clauses(e[1], denied), clauses(e[2], denied)
        return a + b if (kind == "and") != denied else [x + y for x in a for y in b]
    if kind != "compare":
        raise ValueError("a rule is made of comparisons")
    _, sign, left, right = e
    if sign not in ("==", "!="):
        return [[(denied, sign, left, right)]]
    pair = [(denied, x, left, right) for x in (("<=", ">=") if sign == "==" else ("<", ">"))]
    return [pair] if (sign == "!=") != denied else [[x] for x in pair]


def replaced(e, given):
    """The expression with other ones in the place of names."""
    kind = e[0]
    if kind == "name":
        return given.get(e[1], e)
    if kind in ("number", "quantity"):
        return e
    if kind == "call":
        return ("call", e[1], [replaced(x, given) for x in e[2]])
    if kind == "compare":
        return ("compare", e[1], replaced(e[2], given), replaced(e[3], given))
    if kind in ("sum", "product"):
        inside = {n: x for n, x in given.items() if n != e[1]}
        # A name in what is put in must not be taken for the one that counts here.
        index, body = e[1], e[4]
        while any(index in names_of(x) for x in inside.values()):
            body, index = replaced(body, {index: ("name", index + "'")}), index + "'"
        return (kind, index, replaced(e[2], given), replaced(e[3], given), replaced(body, inside))
    if kind in ("to", "in"):
        return (kind, replaced(e[1], given), *e[2:])
    return (kind, *(replaced(x, given) for x in e[1:]))


def names_of(e):
    if e[0] == "name":
        return {e[1]}
    parts = e[2] if e[0] == "call" else e[1:]
    return set().union(*(names_of(x) for x in parts if isinstance(x, tuple)), set())


# The functions of vectors, matrices and complex numbers.
OPERATIONS = {"dot", "cross", "norm", "transpose", "dagger", "det", "trace", "inverse", "identity", "complex", "re",
              "im", "conj", "arg", "positive_definite", "positive_semidefinite"}
ZERO_ = ("number", 0.0)


def each(entries, to):
    return [(to(x), None if im is None else to(im)) for x, im in entries]


def joined(word, parts):
    return functools.reduce(lambda a, b: (word, a, b), parts)


def conjugate(x):
    return (x[0], None if x[1] is None else ("minus", x[1]))


def times(x, y):
    """`(a + bi)(c + di)` is `ac - bd + (ad + bc)i`."""
    (a, b), (c, d) = x, y
    if b is None:
        return ("*", a, c), None if d is None else ("*", a, d)
    if d is None:
        return ("*", a, c), ("*", b, c)
    return ("-", ("*", a, c), ("*", b, d)), ("+", ("*", a, d), ("*", b, c))


def over(x, y):
    """For complex numbers, times the conjugate over the square of the size."""
    c, d = y
    if d is None:
        return ("/", x[0], c), None if x[1] is None else ("/", x[1], c)
    top = times(x, (c, ("minus", d)))
    size = ("+", ("*", c, c), ("*", d, d))
    return ("/", top[0], size), None if top[1] is None else ("/", top[1], size)


def added(sign, x, y):
    (a, b), (c, d) = x, y
    if b is None:
        im = d if d is None or sign == "+" else ("minus", d)
    else:
        im = b if d is None else (sign, b, d)
    return (sign, a, c), im


def total(terms):
    return functools.reduce(lambda a, b: added("+", a, b), terms)


def determinant(a, side, rows, columns):
    """Laplace's expansion along the first row."""
    if len(rows) == 1:
        return a[rows[0] * side + columns[0]]
    out = None
    for at, column in enumerate(columns):
        minor = determinant(a, side, rows[1:], [c for c in columns if c != column])
        term = times(a[rows[0] * side + column], minor)
        out = term if out is None else added("-" if at % 2 else "+", out, term)
    return out


def product(x, y):
    (a_shape, a), (b_shape, b) = x, y
    if not a_shape:
        return b_shape, [times(a[0], v) for v in b]
    if not b_shape:
        return a_shape, [times(v, b[0]) for v in a]
    if len(a_shape) != 2 or a_shape[1] != b_shape[0]:
        raise ValueError("two shapes that are not multiplied")
    rows, inner = a_shape
    columns = b_shape[1] if len(b_shape) == 2 else 1
    out = [total([times(a[i * inner + k], b[k * columns + j]) for k in range(inner)])
           for i in range(rows) for j in range(columns)]
    return (rows, *b_shape[1:]), out


def combined(sign, x, y):
    (a_shape, a), (b_shape, b) = x, y
    real = not a_shape and not b_shape and a[0][1] is None and b[0][1] is None
    if sign in "+-":
        if a_shape != b_shape:
            raise ValueError("two shapes that are not added")
        if any(im is not None for _, im in a + b):
            a = [(v, ZERO_ if im is None else im) for v, im in a]
            b = [(v, ZERO_ if im is None else im) for v, im in b]
        return a_shape, [added(sign, u, v) for u, v in zip(a, b)]
    if sign == "*":
        return product(x, y)
    if sign == "/":
        if b_shape:
            raise ValueError("a division by a vector or a matrix")
        return a_shape, [over(v, b[0]) for v in a]
    if real:
        return (), [(("^", a[0][0], b[0][0]), None)]
    out = x
    for _ in range(1, int(constant(b[0][0]))):
        out = product(out, x)
    return out


class Meaning:
    """What the lines of a model say, with constants, functions, sums, units and the numbers of steps written out.

    It is worked out here once more and not taken from the certificate, so a mistake in APORIA's own reading of a
    unit or a function would be seen.
    """

    def __init__(self, name, lines, others=None, using=()):
        self.constants, self.functions, self.units, self.renamed = {}, {}, {}, {}
        # Names with a shape: the shape, and the names of the parts of each entry.
        self.shaped: dict[str, Any] = {}
        self.temporaries = 0
        self.others, self.using = others or {}, (*using, name)
        self.taken = set(self.declared(lines))
        self.model = {"name": name, "inputs": [], "states": [], "body": [], "assumed": []}
        # What the lines at the top say, in terms of the inputs: an assumption is about these.
        self.lets = {}
        if any("." in x for x in self.taken):
            raise ValueError("a name with a dot in it")
        rest = []
        for line in lines:
            # An input or a state may be used by a line above it, a constant may not.
            word = line[0]
            if word == "const":
                value = self.short(line[3])
                self.constants[line[1]] = value if line[2] is None else self.with_unit(value, line[2])
            elif word == "fn":
                self.functions[line[1]] = line[2:]
            elif word == "use":
                self.borrow(line[1])
            elif word == "input":
                self.input(line)
            elif word == "state":
                self.state(line[1], line[2], self.short(line[3]))
            else:
                rest.append((line, dict(self.constants), dict(self.functions)))
        for line, constants, functions in rest:
            self.constants, self.functions = constants, functions
            self.model["body"].extend(self.line(line, False))

    def borrow(self, name):
        """The constants, the functions and the lines of another model that are formulas of its inputs, with its name in
        front. The formulas are written out there, so that no name here can mean something in them."""
        if name in self.using or name not in self.others:
            raise ValueError(f"there is no model `{name}` to use")
        lines = self.others[name]
        there = Meaning.__new__(Meaning)
        there.others, there.using, there.renamed = self.others, (*self.using, name), {}
        there.constants, there.functions, there.shaped = {}, {}, {}
        inputs = [(line[1], line[2]) for line in lines if line[0] == "input"]
        lets: dict[str, Any] = {}
        meant: set[str] = set()

        def offer(own, given, unit, body):
            aside = {n: ("name", n + "'") for n, _ in given}
            meant.update(x for x in names_of(body) - set(aside))
            self.functions[f"{name}.{own}"] = ([(n + "'", u) for n, u in given], unit, replaced(body, aside))

        for line in lines:
            if line[0] == "use":
                there.borrow(line[1])
            elif line[0] == "const":
                value = there.short(line[3])
                there.constants[line[1]] = value if line[2] is None else self.with_unit(value, line[2])
            elif line[0] == "fn":
                there.functions[line[1]] = line[2:]
            elif line[0] == "let":
                value = replaced(there.short(line[3]), lets)
                if names_of(value) <= {n for n, _ in inputs} | set(NAMED) | set(NATURE):
                    lets[line[1]] = value if line[2] is None else self.with_unit(value, line[2])
                    offer(line[1], inputs, line[2], value)
        for own, (given, unit, body) in there.functions.items():
            if "." not in own:
                aside = {n: ("name", n + "'") for n, _ in given}
                body = there.short(replaced(body, aside), (own,))
                meant.update(x for x in names_of(body) if not x.endswith("'"))
                self.functions[f"{name}.{own}"] = ([(n + "'", u) for n, u in given], unit, body)
        for own, value in there.constants.items():
            if "." not in own:
                meant |= names_of(value)
                self.constants[f"{name}.{own}"] = value
        if meant & (self.taken | set(self.constants)):
            raise ValueError(f"a name that means one thing here and another in `{name}`")

    def declared(self, lines):
        for line in lines:
            if line[0] in ("input", "state", "let"):
                yield line[1]
            elif line[0] == "loop":
                yield from self.declared(line[2])

    # The lines

    def input(self, line):
        _, name, unit, values, ends = line
        if unit and unit[0] == "shaped":
            shape = self.sides(unit)
            places = self.places(name, shape, unit[1])
            columns = shape[1] if len(shape) == 2 else 1
            for at, place in enumerate(places):
                if unit[3] and at // columns > at % columns:
                    places[at] = places[(at % columns) * columns + at // columns]
                    continue
                for part in place:
                    self.input(("input", part, unit[4], values, ends))
            self.shaped[name] = (shape, places)
            return
        own = self.unit(unit) if unit else PLAIN
        whole = unit == ("name", "count")
        values = [self.known(self.short(v), own) for v in values]
        self.units[name] = own
        if ends and whole:
            # The next whole number.
            if ends[0] and math.isfinite(values[0]):
                values[0] = math.floor(values[0]) + 1.0
            if ends[1] and math.isfinite(values[1]):
                values[1] = math.ceil(values[1]) - 1.0
        elif ends:
            for sign, end, left_out in ((">", values[0], ends[0]), ("<", values[1], ends[1])):
                if math.isinf(end) and not left_out:
                    raise ValueError("infinity is no number")
                if left_out and math.isfinite(end):
                    self.model["assumed"].append((False, sign, ("name", name), number(end)))
        row = (name, whole, tuple(values), None) if ends else (name, whole, None, values)
        self.model["inputs"].append(row)

    def state(self, name, unit, value):
        if (unit and unit[0] == "shaped") or self.shapy(value):
            shape, entries = self.fitted(value, unit, broadcast=True)
            base = unit[4] if unit and unit[0] == "shaped" else unit
            complex_ = any(im is not None for _, im in entries)
            places = self.places(name, shape, complex_)
            for place, entry in zip(places, entries):
                for part, value in zip(place, entry):
                    self.state(part, base, value)
            if shape or complex_:
                self.shaped[name] = (shape, places)
            return
        value, own = self.typed(value, self.unit(unit) if unit else None)
        self.units[name] = self.unit(unit) if unit else own
        self.model["states"].append(("state", name, value))

    def let(self, name, unit, value, inside):
        value, own = self.typed(value, self.unit(unit) if unit else None)
        self.units[name] = own
        if not inside:
            self.lets[name] = replaced(value, self.lets)
        return ("let", name, value)

    def advance(self, name, value):
        return ("advance", name, self.typed(value, self.units.get(name))[0])

    def assume(self, line, inside):
        _, op, left, right, _ = self.rule(line)
        all_ = left if op == "any" else [(False, op, left, right)]
        if len(all_) != 1 or all_[0][1] not in ("<", "<=", ">", ">=") or inside:
            raise ValueError("an assumption is one inequality")
        denied, op, left, right = all_[0]
        pair = replaced(left, self.lets), replaced(right, self.lets)
        if any(names_of(x) - {row[0] for row in self.model["inputs"]} - set(NAMED) - set(NATURE) for x in pair):
            raise ValueError("an assumption is about the inputs")
        self.model["assumed"].append((denied, op, *pair))

    def rules(self, value, ends, tolerance):
        """The rules of a `require` or `assume` line. One about vectors is about each of their entries."""
        meant = self.short(value)
        if not self.shapy(meant):
            return split(value, ends, tolerance)
        if ends:
            return [row for re_, _ in self.spread(meant)[1] for row in split(re_, ends, tolerance)]
        parts, out = [self.truth(meant)], []
        while parts:
            part = parts.pop(0)
            if part[0] == "and":
                parts[0:0] = part[1:]
            else:
                out.extend(split(part, None, tolerance))
        return out

    def line(self, line, inside):
        word = line[0]
        if word == "let":
            _, name, unit, value = line
            value = self.short(value)
            if not ((unit and unit[0] == "shaped") or self.shapy(value)):
                return [self.let(name, unit, value, inside)]
            shape, entries = self.fitted(value, unit)
            base = unit[4] if unit and unit[0] == "shaped" else unit
            complex_ = any(im is not None for _, im in entries)
            if not shape and not complex_:
                return [self.let(name, base, entries[0][0], inside)]
            places = self.places(name, shape, complex_)
            out = [self.let(part, base, x, inside)
                   for place, entry in zip(places, entries) for part, x in zip(place, entry)]
            self.shaped[name] = (shape, places)
            return out
        if word in ("require", "assume"):
            rows = [(word, *row[1:]) for row in self.rules(*line[1:])]
            if word == "require":
                return [self.rule(row) for row in rows]
            for row in rows:
                self.assume(row, inside)
            return []
        if word == "advance":
            return self.advanced(line[1], self.short(line[2]))
        if word == "loop":
            return self.loop(line, inside)
        if word == "solve":
            _, name, unit, ends, left, right, count = line
            own = self.unit(unit) if unit else PLAIN
            before = self.units.get(name)
            self.units[name] = own
            left, right, _ = self.pair(self.short(left), self.short(right), None)
            self.units[name] = before
            return [(word, name, tuple(self.known(self.short(e), own) for e in ends), ("-", left, right), count)]
        if word == "system":
            _, unknowns, equations, count = line
            ranges, units = [], []
            for name, unit, ends in unknowns:
                own = self.unit(unit) if unit else PLAIN
                ranges.append((name, tuple(self.known(self.short(e), own) for e in ends)))
                units.append((name, self.units.get(name)))
                self.units[name] = own
            differences = []
            for left, right in equations:
                left, right, _ = self.pair(self.short(left), self.short(right), None)
                differences.append(("-", left, right))
            for name, before in units:
                self.units[name] = before
            return [(word, ranges, differences, count)]
        return [self.flow(line)]

    def loop(self, line, inside):
        _, trip, body, index = line
        trip, out = self.one(self.short(trip)), []
        step = []
        if index:
            name, first = index
            first = self.short(first)
            own, n = name, 2
            while own in self.taken:
                own, n = f"{name}_{n}", n + 1
            self.taken.add(own)
            self.units[own] = PLAIN
            self.model["states"].append(("state", own, first))
            if inside:
                out.append(("advance", own, first))
            step = [("advance", own, ("+", ("name", own), ("number", 1.0)))]
            trip = self.rounds(first, trip)
            before = self.renamed
            self.renamed = {**before, name: ("name", own)}
        lines = [x for row in body for x in self.line(row, True)]
        if index:
            self.renamed = before
        out.append(("loop", self.typed(trip, None)[0], lines + step))
        return out

    @staticmethod
    def rounds(first, last):
        try:
            return ("number", max(constant(last) - constant(first) + 1, 0.0))
        except ValueError:
            return ("+", ("-", last, first), ("number", 1.0))

    def rule(self, line):
        _, op, left, right, tolerance = line
        if op == "any":
            both = [self.pair(self.short(a), self.short(b), None)[:2] for _, _, a, b in left]
            return ("require", op, [(denied, sign, *x) for (denied, sign, _, _), x in zip(left, both)], None, 0.0)
        left = self.short(left)
        if op == "finite":
            return ("require", op, self.typed(left, None)[0], None, 0.0)
        if right[0] == "end":
            left, own = self.typed(left, None)
            return ("require", op, left, ("number", self.known(self.short(right[1]), own)), 0.0)
        left, right, _ = self.pair(left, self.short(right), None)
        within = self.known(self.short(tolerance), PLAIN)
        return ("require", op, left, right, within or 1e-9)

    def advanced(self, name, value):
        """The entries of a state take their new values at once."""
        if name not in self.shaped:
            return [self.advance(name, self.one(value))]
        shape, places = self.shaped[name]
        own, entries = self.spread(value)
        if own != shape:
            raise ValueError(f"`{name}` and its new value have different shapes")
        given: list[tuple[str, tuple]] = []
        for place, (re_, im) in zip(places, entries):
            given.extend(zip(place, (re_, ZERO_ if im is None else im)))
        if not any(earlier in names_of(x) for at, (_, x) in enumerate(given) for earlier, _ in given[:at]):
            return [self.advance(part, x) for part, x in given]
        kept, out = [], []
        for part, x in given:
            self.temporaries += 1
            spare = f"{part}_new"
            while spare in self.taken:
                self.temporaries += 1
                spare = f"{part}_new{self.temporaries}"
            self.taken.add(spare)
            out.append(self.let(spare, None, x, True))
            kept.append((part, spare))
        return out + [self.advance(part, ("name", spare)) for part, spare in kept]

    def flow(self, line):
        _, duration, rows = line
        duration, time = self.typed(self.one(self.short(duration)), None)
        out, before = [], dict(self.units)
        for row in rows:
            if row[0] == "let":
                _, name, value, unit = row
                value = self.short(value)
                if (unit and unit[0] == "shaped") or self.shapy(value):
                    shape, entries = self.fitted(value, unit)
                    unit = unit[4] if unit and unit[0] == "shaped" else unit
                    places = self.places(name, shape, any(im is not None for _, im in entries))
                    self.shaped[name] = (shape, places)
                    given = [(part, x) for place, entry in zip(places, entries) for part, x in zip(place, entry)]
                else:
                    given = [(name, value)]
                for part, x in given:
                    x, self.units[part] = self.typed(x, self.unit(unit) if unit else None)
                    out.append(("let", part, x))
                continue
            _, name, value = row
            value = self.short(value)
            if name in self.shaped:
                _, places = self.shaped[name]
                _, entries = self.spread(value)
                given = [(part, ZERO_ if x is None else x)
                         for place, entry in zip(places, entries) for part, x in zip(place, entry)]
            else:
                given = [(name, self.one(value))]
            for part, x in given:
                state = self.units.get(part)
                expected = u_times(state, time, -1) if state and time else None
                out.append(("rate", part, self.typed(x, expected)[0]))
        self.units = before
        return ("flow", duration, out)

    # Constants, functions and sums

    def short(self, e, open_=()):
        kind = e[0]
        if kind == "name":
            return self.renamed.get(e[1]) or self.constants.get(e[1], e)
        if kind == "as":
            return ("as", self.short(e[1], open_), e[2])
        if kind in ("number", "quantity"):
            return e
        if kind == "call":
            given = [self.short(x, open_) for x in e[2]]
            if e[1] not in self.functions:
                return ("call", e[1], given)
            names, unit, body = self.functions[e[1]]
            if e[1] in open_ or len(names) != len(given):
                raise ValueError(f"the call of `{e[1]}`")
            put = {n: x if u is None else self.with_unit(x, u) for (n, u), x in zip(names, given)}
            body = self.short(replaced(body, put), (*open_, e[1]))
            return body if unit is None else self.with_unit(body, unit)
        if kind == "compare":
            return ("compare", e[1], self.short(e[2], open_), self.short(e[3], open_))
        if kind in ("sum", "product"):
            _, index, first, last, body = e
            first, last = (int(constant(self.short(x, open_))) for x in (first, last))
            if last - first >= 1000:
                raise ValueError("a sum of more than 1000 terms")
            terms = [self.short(replaced(body, {index: number(k)}), open_) for k in range(first, last + 1)]
            if not terms:
                return ("number", float(kind == "product"))
            return functools.reduce(lambda a, b: ("+" if kind == "sum" else "*", a, b), terms)
        if kind in ("to", "in"):
            return (kind, self.short(e[1], open_), e[2])
        return (kind, *(self.short(x, open_) for x in e[1:]))

    # Vectors, matrices and complex numbers. An entry is a pair: its real part, and its imaginary part or None.

    def sides(self, declared):
        return tuple(int(constant(self.short(x))) for x in declared[2])

    def places(self, name, shape, complex_):
        """The names of the parts of the entries of `name`, row by row."""
        if not shape:
            entries = [name]
        elif len(shape) == 1:
            entries = [f"{name}_{i}" for i in range(1, shape[0] + 1)]
        else:
            entries = [f"{name}_{i}_{j}" for i in range(1, shape[0] + 1) for j in range(1, shape[1] + 1)]
        return [[f"{x}_re", f"{x}_im"] if complex_ else [x] for x in entries]

    def shapy(self, e):
        if e[0] in ("list", "index", "as"):
            return True
        if e[0] == "name":
            return e[1] in self.shaped
        if e[0] == "call":
            return e[1] in OPERATIONS or any(self.shapy(x) for x in e[2])
        return any(self.shapy(x) for x in e[1:] if isinstance(x, tuple))

    def fitted(self, value, unit, broadcast=False):
        """The entries of the value of a declaration, which have the declared shape."""
        shape, entries = self.spread(value)
        if not (unit and unit[0] == "shaped"):
            return shape, entries
        wanted = self.sides(unit)
        if broadcast and not shape and entries[0][1] is None and wanted:
            shape, entries = wanted, entries * math.prod(wanted)
        if shape != wanted or (not unit[1] and any(im is not None for _, im in entries)):
            raise ValueError("a value that does not have the declared shape")
        if unit[1]:
            entries = [(x, ZERO_ if im is None else im) for x, im in entries]
        return shape, entries

    def one(self, e):
        """An expression that is one real number."""
        if not self.shapy(e):
            return e
        shape, entries = self.spread(e)
        if shape or entries[0][1] is not None:
            raise ValueError("one real number is needed")
        return entries[0][0]

    def truth(self, e):
        """A condition, with what it says about every entry."""
        if not self.shapy(e):
            return e
        kind = e[0]
        if kind in ("and", "or"):
            return (kind, self.truth(e[1]), self.truth(e[2]))
        if kind == "not":
            return (kind, self.truth(e[1]))
        if kind == "compare":
            _, sign, left, right = e
            (a_shape, a), (b_shape, b) = self.spread(left), self.spread(right)
            complex_ = any(im is not None for _, im in a + b)
            if not a_shape and not b_shape and not complex_:
                return ("compare", sign, a[0][0], b[0][0])
            if a_shape != b_shape or sign not in ("==", "!=", "~"):
                raise ValueError("two shapes that cannot be compared so")
            parts: list[tuple] = []
            for x, y in zip(a, b):
                parts.append(("compare", sign, x[0], y[0]))
                if complex_:
                    parts.append(("compare", sign, ZERO_ if x[1] is None else x[1], ZERO_ if y[1] is None else y[1]))
            return joined("or" if sign == "!=" else "and", parts)
        if kind == "call" and e[1] == "finite":
            parts = [("call", "finite", [x]) for entry in self.spread(e[2][0])[1] for x in entry if x is not None]
            return joined("and", parts)
        if kind == "call" and e[1] in ("positive_definite", "positive_semidefinite"):
            shape, entries = self.spread(e[2][0])
            n = shape[0]
            if e[1] == "positive_definite":
                sets, sign = [list(range(k)) for k in range(1, n + 1)], ">"
            else:
                sets, sign = [[i for i in range(n) if s >> i & 1] for s in range(1, 1 << n)], ">="
            return joined("and", [("compare", sign, determinant(entries, n, r, r)[0], ZERO_) for r in sets])
        return self.one(e)

    def spread(self, e) -> tuple[tuple[int, ...], list[tuple[Any, Any]]]:
        """The shape of an expression, and its entries row by row."""
        if not self.shapy(e):
            return (), [(e, None)]
        kind = e[0]
        if kind == "name":
            shape, places = self.shaped[e[1]]
            return shape, [(("name", p[0]), ("name", p[1]) if len(p) == 2 else None) for p in places]
        if kind == "list":
            parts = [self.spread(x) for x in e[1:]]
            first = parts[0][0]
            if any(shape != first for shape, _ in parts) or len(first) > 1:
                raise ValueError("a list of things of different shapes")
            return (len(parts), *first), [x for _, entries in parts for x in entries]
        if kind == "index":
            shape, entries = self.spread(e[1])
            at = [int(constant(self.short(x))) for x in e[2:]]
            if len(at) != len(shape) or any(not 1 <= i <= n for i, n in zip(at, shape)):
                raise ValueError("no such entry")
            flat = at[0] - 1 if len(at) == 1 else (at[0] - 1) * shape[1] + at[1] - 1
            return (), [entries[flat]]
        if kind == "as":
            declared = e[2]
            shape, entries = self.spread(e[1])
            if shape != self.sides(declared):
                raise ValueError("a value that does not have the declared shape")
            if declared[4] is not None:
                entries = each(entries, lambda x: self.with_unit(x, declared[4]))
            return shape, entries
        if kind in ("in", "to"):
            shape, entries = self.spread(e[1])
            return shape, each(entries, lambda x: self.with_unit(x, e[2]) if kind == "in" else (kind, x, e[2]))
        if kind == "minus":
            shape, entries = self.spread(e[1])
            return shape, each(entries, lambda x: ("minus", x))
        if kind == "if":
            condition = self.truth(e[1])
            (shape, a), (other, b) = self.spread(e[2]), self.spread(e[3])
            if shape != other:
                raise ValueError("the two cases have different shapes")
            complex_ = any(im is not None for _, im in a + b)
            out = []
            for x, y in zip(a, b):
                im = None
                if complex_:
                    im = ("if", condition, ZERO_ if x[1] is None else x[1], ZERO_ if y[1] is None else y[1])
                out.append((("if", condition, x[0], y[0]), im))
            return shape, out
        if kind == "call":
            return self.called(e[1], e[2])
        if kind in ("+", "-", "*", "/", "^"):
            return combined(kind, self.spread(e[1]), self.spread(e[2]))
        shape, entries = self.spread(e[1])
        other, more = self.spread(e[2])
        if shape or other or entries[0][1] is not None or more[0][1] is not None:
            raise ValueError("this is for one real number")
        return (), [((kind, entries[0][0], more[0][0]), None)]

    def called(self, name, given):
        values = [self.spread(x) for x in given]
        if name not in OPERATIONS:
            if all(not shape and entries[0][1] is None for shape, entries in values):
                return (), [(("call", name, [entries[0][0] for _, entries in values]), None)]
            re_, im = values[0][1][0]
            if values[0][0] or len(values) != 1 or im is None or name not in ("abs", "exp"):
                raise ValueError(f"`{name}` is about one real number")
            if name == "abs":
                return (), [(("call", "hypot", [re_, im]), None)]
            return (), [(("*", ("call", "exp", [re_]), ("call", "cos", [im])),
                         ("*", ("call", "exp", [re_]), ("call", "sin", [im])))]
        shape, a = values[0]
        if name == "dot":
            return (), [total([times(conjugate(x), y) for x, y in zip(a, values[1][1])])]
        if name == "norm":
            squares = [("*", x, x) for entry in a for x in entry if x is not None]
            added_up = squares[0]
            for square in squares[1:]:
                added_up = ("+", added_up, square)
            return (), [(("call", "sqrt", [added_up]), None)]
        if name == "cross":
            b = values[1][1]
            return (3,), [added("-", times(a[i], b[j]), times(a[j], b[i])) for i, j in ((1, 2), (2, 0), (0, 1))]
        if name in ("transpose", "dagger"):
            rows, columns = shape
            out = [a[i * columns + j] for j in range(columns) for i in range(rows)]
            return (columns, rows), [conjugate(x) for x in out] if name == "dagger" else out
        if name == "trace":
            return (), [total([a[i * shape[1] + i] for i in range(shape[0])])]
        if name == "det":
            every = list(range(shape[0]))
            return (), [determinant(a, shape[0], every, every)]
        if name == "inverse":
            n = shape[0]
            every, out = list(range(n)), []
            for i in every:
                for j in every:
                    cofactor = (("number", 1.0), None) if n == 1 else determinant(
                        a, n, [r for r in every if r != j], [c for c in every if c != i])
                    if (i + j) % 2:
                        cofactor = each([cofactor], lambda x: ("minus", x))[0]
                    out.append(over(cofactor, determinant(a, n, every, every)))
            return shape, out
        if name == "identity":
            n = int(constant(a[0][0]))
            return (n, n), [(("number", float(i == j)), None) for i in range(n) for j in range(n)]
        if name == "complex":
            return (), [(a[0][0], values[1][1][0][0])]
        if name == "re":
            return shape, [(x, None) for x, _ in a]
        if name == "im":
            return shape, [(ZERO_ if im is None else im, None) for _, im in a]
        if name == "conj":
            return shape, [conjugate(x) for x in a]
        if name == "arg":
            return (), [(("call", "atan2", [ZERO_ if a[0][1] is None else a[0][1], a[0][0]]), None)]
        raise ValueError(f"`{name}` is a condition")

    @staticmethod
    def with_unit(e, unit):
        if unit[0] == "shaped":
            return ("as", e, unit)
        return ("quantity", e[1], unit) if e[0] == "number" else ("in", e, unit)

    # Units

    def unit(self, e):
        if e[0] == "number":
            return (PLAIN[0], e[1], 1.0)
        if e[0] == "name":
            if e[1] not in UNITS:
                raise ValueError(f"`{e[1]}` is not a unit that is known here")
            return UNITS[e[1]]
        if e[0] in "*/":
            return u_times(self.unit(e[1]), self.unit(e[2]), 1 if e[0] == "*" else -1)
        if e[0] == "^":
            return u_power(self.unit(e[1]), int(constant(e[2])))
        if e[0] == "call" and e[1] == "sqrt":
            return u_root(self.unit(e[2][0]), 2)
        raise ValueError("a unit that is not followed here")

    def known(self, e, unit):
        """A constant as a number counted in `unit`."""
        value, own = self.typed(e, None)
        value = constant(value)
        if own is None or own == PLAIN:
            return value
        up, down = u_factors(own, unit)
        return value * up / down

    def pair(self, a, b, expected):
        """Two expressions that are added or compared, both counted in one unit, and that unit."""
        (x, u), (y, v) = self.typed(a, expected), self.typed(b, expected)

        def plain(e: Any) -> Any:
            return e[0] == "number" or (e[0] == "minus" and plain(e[1])) or (e[0] == "name" and e[1] in NAMED)

        if u is None or v is None or plain(a) or plain(b):
            return x, y, (v if plain(a) else u)
        up, down = u_factors(v, u)
        if (up, down) != (1.0, 1.0):
            if b[0] == "quantity":
                return x, ("number", y[1] * up / down), u
            if a[0] == "quantity":
                up, down = u_factors(u, v)
                return ("number", x[1] * up / down), y, v
            raise ValueError("two scales of one kind of quantity are mixed")
        return x, y, u

    def typed(self, e, expected):
        """The expression without units, and the unit it is counted in, or None where that is not known."""
        kind = e[0]
        if kind == "number":
            return e, expected or PLAIN
        if kind == "quantity":
            own = self.unit(e[2])
            if expected and expected[0] == own[0]:
                up, down = u_factors(own, expected)
                return ("number", e[1] * up / down), expected
            return ("number", e[1]), own
        if kind == "name":
            if e[1] not in self.units and e[1] in NATURE:
                unit = functools.reduce(lambda u, w: u_times(u, self.unit(self.word(w[1:])), 1 if w[0] == "*" else -1),
                                        re.findall(r"[*/][^*/]+", "*" + NATURE_UNITS[e[1]]), PLAIN)
                return e, unit
            return e, self.units.get(e[1], PLAIN if e[1] in NAMED else None)
        if kind == "minus":
            inner, unit = self.typed(e[1], expected)
            return ("minus", inner), unit
        if kind == "to":
            inner, own = self.typed(e[1], None)
            unit = self.unit(e[2])
            if own is None:
                raise ValueError("a conversion of what has no known unit")
            for sign, factor in zip("*/", u_factors(own, unit)):
                if factor != 1.0:
                    inner = (sign, inner, ("number", factor))
            return inner, unit
        if kind == "in":
            unit = self.unit(e[2])
            inner, own = self.typed(e[1], unit)
            if own is not None and u_factors(own, unit) != (1.0, 1.0):
                raise ValueError("two scales of one kind of quantity are mixed")
            return inner, unit
        if kind in ("+", "-", "%"):
            a, b, unit = self.pair(e[1], e[2], expected)
            return (kind, a, b), unit
        if kind == "compare":
            a, b, _ = self.pair(e[2], e[3], None)
            return ("compare", e[1], a, b), PLAIN
        if kind == "if":
            a, b, unit = self.pair(e[2], e[3], expected)
            return ("if", self.typed(e[1], None)[0], a, b), unit
        if kind in ("and", "or"):
            return (kind, *(self.typed(x, None)[0] for x in e[1:])), PLAIN
        if kind == "call":
            return self.typed_call(e[1], e[2])
        a, u = self.typed(e[1], None)
        b, v = self.typed(e[2], None)
        if kind == "^":
            whole = b[0] == "number" and b[1].is_integer() or b[0] == "minus" and b[1][0] == "number"
            if u == PLAIN:
                return (kind, a, b), PLAIN
            return (kind, a, b), u_power(u, int(constant(b))) if whole and u else None
        return (kind, a, b), u_times(u, v, 1 if kind == "*" else -1) if u and v else None

    @staticmethod
    def word(text):
        name, _, power = text.partition("^")
        return ("^", ("name", name), ("number", float(power))) if power else ("name", name) if name != "1" else ("number", 1.0)

    def typed_call(self, name, given):
        both = [self.typed(x, None) for x in given]
        values, unit = [v for v, _ in both], both[0][1]
        if name in ("sqrt", "cbrt"):
            return ("call", name, values), unit and u_root(unit, 2 if name == "sqrt" else 3)
        if name in ("min", "max", "hypot", "atan2", "clamp", "lerp"):
            a, b, unit = self.pair(given[0], given[1], None)
            values[:2] = a, b
            if name == "clamp":
                values[2] = self.pair(given[0], given[2], None)[1]
            return ("call", name, values), PLAIN if name == "atan2" else unit
        if name in ("abs", "floor", "ceil", "round", "trunc"):
            return ("call", name, values), unit
        if name == "fma":
            return ("call", name, values), unit and both[1][1] and u_times(unit, both[1][1])
        if name == "pow":
            return self.typed(("^", *given), None)
        return ("call", name, values), PLAIN


def number(k):
    return ("number", float(k)) if k >= 0 else ("minus", ("number", float(-k)))


def constant(e):
    """A bound of a range, worked out in binary64 as APORIA does it."""
    kind = e[0]
    if kind == "number":
        return e[1]
    if e == ("name", "inf"):
        return math.inf
    if kind == "name" and e[1] in NAMED:
        return NAMED[e[1]]
    if kind == "minus":
        return -constant(e[1])
    if kind in "+-*/^%":
        a, b = constant(e[1]), constant(e[2])
        return {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b, "/": lambda: a / b, "^": lambda: a**b,
                "%": lambda: a % abs(b)}[kind]()
    if kind == "call" and e[1] in ("sqrt", "exp", "sin", "cos", "tan", "log2", "log10", "floor", "ceil"):
        return float(getattr(math, e[1])(constant(e[2][0])))
    raise ValueError(f"no constant: {e}")


# --------------------------------------------------------------------------------- numbers with their bounds

# A bound is a whole number of units of 2^-BITS. Below that everything is rounded outwards.
BITS = 256
ONE = 1 << BITS
UNIT = (ONE, ONE)
ZERO = (0, 0)


class Far:
    """The end of a range that has none. It is larger than every number, and its opposite smaller."""

    def __init__(self, sign):
        self.sign = sign

    def __neg__(self):
        return FAR if self.sign < 0 else NEAR

    def __abs__(self):
        return FAR

    def __bool__(self):
        return True

    def _than(self, other):
        return self.sign if self is not other else 0

    __lt__ = lambda self, other: self._than(other) < 0
    __gt__ = lambda self, other: self._than(other) > 0
    __le__ = lambda self, other: self._than(other) <= 0
    __ge__ = lambda self, other: self._than(other) >= 0

    def __add__(self, other):
        if other is -self:
            raise Unknown("infinity minus infinity")
        return self

    __radd__ = __add__

    def __sub__(self, other):
        return self + -other

    def __rsub__(self, other):
        return -self + other

    def __mul__(self, other):
        # The end is never reached, so zero times all that comes before it is zero.
        return 0 if other == 0 else self if other > 0 else -self

    __rmul__ = __mul__

    def __floordiv__(self, other):
        # Two that are both without an end: their ratios are between those with the other ends of their ranges.
        return 0 if isinstance(other, Far) else self if other > 0 else -self

    def __rfloordiv__(self, other):
        return 0 if other == 0 or (other > 0) == (self.sign > 0) else -1

    __rshift__ = __lshift__ = lambda self, _: self


FAR, NEAR = Far(1), Far(-1)


def exact(v):
    """The bounds of a number that is known exactly: a binary64 number or a fraction."""
    if isinstance(v, float) and math.isinf(v):
        return (FAR, FAR) if v > 0 else (NEAR, NEAR)
    v = Fraction(v)
    top = v.numerator << BITS
    low = top // v.denominator
    return (low, low if low * v.denominator == top else low + 1)


def add(a, b):
    return (a[0] + b[0], a[1] + b[1])


def sub(a, b):
    return (a[0] - b[1], a[1] - b[0])


def neg(a):
    return (-a[1], -a[0])


def mul(a, b):
    (p, q), (r, s) = a, b
    if p >= 0 and r >= 0:
        low, high = p * r, q * s
    else:
        all_of = (p * r, p * s, q * r, q * s)
        low, high = min(all_of), max(all_of)
    return (low >> BITS, -(-high >> BITS))


def square(a):
    low, high = abs(a[0]), abs(a[1])
    if low > high:
        low, high = high, low
    if a[0] < 0 < a[1]:
        low = 0
    return (low * low >> BITS, -(-high * high >> BITS))


def div(a, b):
    if b == ZERO:
        raise Nowhere("a division by zero")
    if b[0] <= 0 <= b[1]:
        raise Unknown("a division by what may be zero")
    pairs = [((x << BITS), y) for x in a for y in b]
    return (min(x // y for x, y in pairs), max(-(-x // y) for x, y in pairs))


def scale(a, n):
    return (a[0] * n, a[1] * n) if n >= 0 else (a[1] * n, a[0] * n)


def hull(a, b):
    return (min(a[0], b[0]), max(a[1], b[1]))


def meet(a, b):
    both = (max(a[0], b[0]), min(a[1], b[1]))
    return both if both[0] <= both[1] else a


def middle(a):
    m = (a[0] + a[1]) >> 1
    return (m, m)


def size(a):
    return max(abs(a[0]), abs(a[1]))


def root(a):
    if a[1] < 0:
        raise Nowhere("the square root of a negative number")
    if a[0] < 0:
        raise Unknown("the square root of what may be negative")
    if a[1] is FAR:
        return (0 if a[0] is FAR else math.isqrt(a[0] << BITS), FAR)
    low, high = math.isqrt(a[0] << BITS), math.isqrt(a[1] << BITS)
    return (low, high if high * high == a[1] << BITS else high + 1)


# ------------------------------------------------------------------------------------- elementary functions


def series(terms, rest):
    """The sum of some bounds, and what is left out: at most `rest` to either side."""
    low = sum(t[0] for t in terms) - rest
    return (low, sum(t[1] for t in terms) + rest)


def flat_series(x, first, step):
    """x^first/first - or +: the odd powers of x divided by their exponents, with the signs of `step`."""
    square_of, power, out, k, sign = square(x), x, [], 1, 1
    while size(power) > 1:
        out.append(scale(div(power, (k << BITS, k << BITS)), sign))
        power, k, sign = mul(power, square_of), k + 2, sign * step
    # What follows is smaller than a geometric series with the ratio x^2, which is below 1/2.
    return series(out, 2 * size(power) + first)


@functools.lru_cache(None)
def pi():
    # Machin's formula: pi = 16 arctan(1/5) - 4 arctan(1/239).
    a = flat_series(exact(Fraction(1, 5)), 0, -1)
    b = flat_series(exact(Fraction(1, 239)), 0, -1)
    return sub(scale(a, 16), scale(b, 4))


@functools.lru_cache(None)
def ln2():
    # ln 2 = 2 artanh(1/3)
    return scale(flat_series(exact(Fraction(1, 3)), 0, 1), 2)


# The most binary digits in front of the point that a number is written out with.
LONGEST = 200_000


@functools.lru_cache(200000)
def exp_at(x):
    times = (2 * x + ln2()[0]) // (2 * ln2()[0])
    if abs(times) > LONGEST:
        # So many digits are never needed: more than 2^LONGEST, however large, or less than the smallest unit.
        return (ONE << LONGEST - 1, FAR) if times > 0 else (0, 1)
    r = sub((x, x), scale(ln2(), times))
    terms, power, k = [], UNIT, 0
    while size(power) > 1:
        terms.append(power)
        k += 1
        power = div(mul(power, r), (k << BITS, k << BITS))
    # |r| < 0.4, so the rest is less than twice its first term.
    low, high = series(terms, 2 * size(power))
    if times >= 0:
        return (low << times, high << times)
    return (max(low, 0) >> -times, -(-high >> -times))


@functools.lru_cache(200000)
def ln_at(x):
    if x <= 0:
        raise Unknown("the logarithm of what may not be positive")
    # x = m 2^times with m between 3/4 and 3/2
    times = x.bit_length() - BITS
    m = Fraction(x, ONE) / Fraction(2) ** times
    if m < Fraction(3, 4):
        m, times = 2 * m, times - 1
    s = exact((m - 1) / (m + 1))
    return add(scale(flat_series(s, 0, 1), 2), scale(ln2(), times))


@functools.lru_cache(200000)
def sin_cos_at(x):
    half = scale(pi(), 1)
    half = (half[0] >> 1, (half[1] + 1) >> 1)
    quarters = (2 * x + half[0]) // (2 * half[0])
    r = sub((x, x), scale(half, quarters))
    out = []
    for start in (1, 0):
        terms, power, k = [], r if start else UNIT, start
        while size(power) > 1:
            terms.append(power)
            power = neg(div(mul(power, square(r)), ((k + 1) * (k + 2) << BITS,) * 2))
            k += 2
        out.append(series(terms, 2 * size(power)))
    sine, cosine = out
    turned = [(sine, cosine), (cosine, neg(sine)), (neg(sine), neg(cosine)), (neg(cosine), sine)]
    return turned[quarters % 4]


@functools.lru_cache(200000)
def atan_at(x):
    if x < 0:
        return neg(atan_at(-x))
    v = (x, x)
    if x > ONE:
        half = (pi()[0] >> 1, (pi()[1] + 1) >> 1)
        return sub(half, atan(div(UNIT, v)))
    # arctan x = 2 arctan(x / (1 + sqrt(1 + x^2))), three times
    for _ in range(3):
        v = div(v, add(UNIT, root(add(UNIT, square(v)))))
    return scale(flat_series(v, 0, -1), 8)


def rising(f, a):
    """The bounds of a function that never falls."""
    return (f(a[0])[0], f(a[1])[1])


def exp(a):
    return (0 if a[0] is NEAR else exp_at(a[0])[0], FAR if a[1] is FAR else exp_at(a[1])[1])


def ln(a):
    if a[1] <= 0:
        raise Nowhere("the logarithm of a number that is not positive")
    if a[1] is FAR:
        return (FAR if a[0] is FAR else ln_at(a[0])[0], FAR)
    return rising(ln_at, a)


def atan(a):
    most = (pi()[1] + 1) >> 1
    return (-most if a[0] is NEAR else atan_at(a[0])[0], most if a[1] is FAR else atan_at(a[1])[1])


def wave(a, which):
    """The sine (0) or the cosine (1): the ends, and 1 or -1 when a crest or a trough may lie between them."""
    turn = scale(pi(), 2)
    if a[1] - a[0] >= turn[0]:
        return (-ONE, ONE)
    low, high = hull(sin_cos_at(a[0])[which], sin_cos_at(a[1])[which])
    first = (pi()[0] >> 1, (pi()[1] + 1) >> 1) if which == 0 else ZERO
    for top in (True, False):
        start = first if top else add(first, pi())
        k = (a[0] - start[0]) // turn[0]
        for times in range(k - 1, k + 4):
            place = add(start, scale(turn, times))
            if place[0] <= a[1] and a[0] <= place[1]:
                low, high = (low, ONE) if top else (-ONE, high)
    return (max(low, -ONE), min(high, ONE))


def log(a, base):
    """To the base 2 or 10, and exact for a power of the base."""
    if a[1] <= 0:
        raise Nowhere("the logarithm of a number that is not positive")

    def at(x):
        if x is FAR:
            return (FAR, FAR)
        if x <= 0:
            raise Unknown("the logarithm of what may not be positive")
        v, k = Fraction(x, ONE), 0
        while v > 1 and v.denominator == 1 and v.numerator % base == 0:
            v, k = v / base, k + 1
        while v < 1 and base == 2 and v.numerator == 1:
            v, k = v * base, k - 1
        if v == 1:
            return (k << BITS, k << BITS)
        return div(ln_at(x), ln2() if base == 2 else ln_at(10 << BITS))

    return rising(at, a)


def whole_power(a, n):
    if n < 0:
        return div(UNIT, whole_power(a, -n))

    def at(x):
        out, factor, left = UNIT, (x, x), n
        while left:
            if left % 2:
                out = mul(out, factor)
            left //= 2
            if left:
                factor = square(factor)
        return out

    longest = max((x.bit_length() for x in a if not isinstance(x, Far)), default=0) - BITS
    if n * longest > 4 * LONGEST:
        raise Unknown("a power with too many digits")
    low, high = at(a[0]), at(a[1])
    if n % 2 or a[0] >= 0:
        return (low[0], high[1])
    return (0 if a[1] > 0 else high[0], max(low[1], high[1]))


# --------------------------------------------------------------------- running a model with bounds and slopes


class Value:
    """The bounds of a number for every input of a box, and of its derivative for each input (or None)."""

    __slots__ = ("v", "d", "factors", "open")

    def __init__(self, v, d, open_=(False, False)):
        self.v, self.d = v, d
        # Of each end, that no value reaches it. It is why 1 / x exists for x in (0, 1].
        self.open = open_
        # The values it is the product of, so that e - k e t can be read as e (1 - k t).
        self.factors = (self,)


class Missing:
    """The value of a line that could not be followed. It matters only if a rule needs it."""

    def __init__(self, reason):
        self.reason = reason


class Bounds:
    """Arithmetic with bounds (Moore, 1966), and with slopes when `directions` is not 0."""

    def __init__(self, box, directions=0, left_out=None):
        self.box, self.directions = box, directions
        self.left_out = left_out or [(False, False)] * len(box)
        self.flat = [ZERO] * directions
        # The solutions of the differential equations on the way, and those from the middle of the box.
        self.paths, self.guides = [], []

    def number(self, v):
        return Value(exact(v), self.flat)

    def input(self, i):
        slopes = [UNIT if i == j else ZERO for j in range(self.directions)]
        return Value(self.box[i], slopes, self.left_out[i])

    def count(self, a):
        low, high = (int(Fraction(x, ONE)) for x in a.v)
        if low != high:
            raise Unknown("the number of rounds is not one number on this box")
        return low

    def known(self, a):
        return Fraction(a.v[0], ONE) if a.v[0] == a.v[1] else None

    def through(self, v, *parts):
        """A value whose slopes are the sum of factor times slope over the parts."""
        d = []
        for i in range(self.directions):
            total = ZERO
            for factor, part in parts:
                if part.d is None:
                    return Value(v, None)
                if part.d[i] != ZERO:
                    total = add(total, mul(factor, part.d[i]))
            d.append(total)
        return Value(v, d)

    def minus(self, a):
        out = self.through(neg(a.v), (neg(UNIT), a))
        out.open = a.open[::-1]
        return out

    def binary(self, op, a, b):
        out = self.combined(op, a, b)
        if any(a.open + b.open):
            out.open = ends_kept(op, a, b, out.v)
        return out

    def combined(self, op, a, b):
        x, y = a.v, b.v
        if op in "+-":
            if op == "+":
                out = self.through(add(x, y), (UNIT, a), (UNIT, b))
            else:
                out = self.through(ZERO if a is b else sub(x, y), (UNIT, a), (neg(UNIT), b))
            return self.factored(op, a, b, out)
        if op == "*":
            out = self.through(square(x) if a is b else mul(x, y), (y, a), (x, b))
            if len(a.factors) + len(b.factors) < 8:
                out.factors = a.factors + b.factors
            return out
        if op == "/":
            if y[0] <= 0 <= y[1] and never_zero(b):
                if y[1] <= 0:
                    return self.combined("/", self.minus(a), self.minus(b))
                # By numbers as small as you like. Only the bounds, without slopes.
                low = 0 if x[0] == 0 else NEAR if x[0] < 0 else (x[0] << BITS) // y[1]
                high = 0 if x[1] == 0 else FAR if x[1] > 0 else -((-x[1] << BITS) // y[1])
                return Value((low, high), None)
            q = div(x, y)
            return self.through(q, (div(UNIT, y), a), (neg(div(q, y)), b)) if self.directions else Value(q, a.d)
        if op == "%":
            return self.remainder(a, b)
        return self.power(a, b)

    def factored(self, op, a, b, out):
        """a + b or a - b once more, when one of the two is a factor of the other: the distributive law."""
        for whole, part in ((a, b), (b, a)):
            if len(part.factors) < 2 or not any(f is whole for f in part.factors):
                continue
            rest = list(part.factors)
            rest.pop(next(i for i, f in enumerate(rest) if f is whole))
            other = functools.reduce(lambda p, q: self.binary("*", p, q), rest)
            one = self.number(1)
            pair = (one, other) if whole is a else (other, one)
            again = self.binary("*", whole, self.binary(op, *pair))
            d = out.d if again.d is None or out.d is None else [meet(p, q) for p, q in zip(out.d, again.d)]
            return Value(meet(out.v, again.v), d)
        return out

    def remainder(self, a, b):
        divisor = self.known(b)
        if not divisor:
            raise Unknown("a remainder for a divisor that is not one number")
        d = abs(b.v[0])
        if a.v[0] // d == a.v[1] // d:
            times = a.v[0] // d
            return Value((a.v[0] - times * d, a.v[1] - times * d), a.d)
        return Value((0, d), None)

    def power(self, a, b):
        n = self.known(b)
        if n is not None and n.denominator == 1 and abs(n) <= 10000:
            n = int(n)
            if n < 0 and a.v[0] == 0 and a.open[0]:
                below = Value(whole_power(a.v, -n), None, (True, False))
                return self.combined("/", self.number(1), below)
            slope = scale(whole_power(a.v, n - 1), n) if self.directions and n else ZERO
            return self.through(whole_power(a.v, n), (slope, a))
        if a.v[0] < 0 or (a.v[0] == 0 and b.v[0] <= 0):
            raise Unknown("a power of what may be negative")
        if a.v[0] == 0:
            return Value((0, exp(mul(ln((a.v[1], a.v[1])), b.v))[1] if a.v[1] else 0), None)
        logarithm = ln(a.v)
        out = exp(mul(logarithm, b.v))
        if not self.directions:
            return Value(out, a.d)
        return self.through(out, (div(mul(out, b.v), a.v), a), (mul(out, logarithm), b))

    def extreme(self, a, b, least):
        x, y = a.v, b.v
        if x[1] <= y[0]:
            return a if least else b
        if y[1] <= x[0]:
            return b if least else a
        pick = min if least else max
        d = None
        if a.d is not None and b.d is not None:
            d = [hull(p, q) for p, q in zip(a.d, b.d)]
        return Value((pick(x[0], y[0]), pick(x[1], y[1])), d)

    def call(self, name, a):
        out = self.called(name, a)
        if name in RISING and any(a[0].open):
            out.open = a[0].open
        if name == "exp":
            # However small it is, it is not zero.
            out.open = (a[0].open[0] or out.v[0] == 0, a[0].open[1])
        return out

    def called(self, name, a):
        x = a[0].v
        if name in ("min", "max"):
            return self.extreme(a[0], a[1], name == "min")
        if name == "clamp":
            return self.extreme(self.extreme(a[0], a[1], False), a[2], True)
        if name == "pow":
            return self.power(a[0], a[1])
        if name == "abs":
            if x[0] >= 0:
                return a[0]
            if x[1] <= 0:
                return self.minus(a[0])
            return self.through((0, size(x)), ((-ONE, ONE), a[0]))
        if name == "sqrt":
            r = root(x)
            if r[0] == 0:
                return Value(r, None)
            return self.through(r, (div(UNIT, scale(r, 2)), a[0]))
        if name in ("floor", "ceil", "round", "trunc"):
            step = {"floor": math.floor, "ceil": math.ceil, "trunc": math.trunc, "round": nearest}[name]
            low, high = step(Fraction(x[0], ONE)), step(Fraction(x[1], ONE))  # type: ignore[operator]
            return Value((low << BITS, high << BITS), self.flat if low == high else None)
        if name == "mod_pow":
            base, exponent, modulus = (self.known(v) for v in a)
            return self.number(modular(base, exponent, modulus))
        if name == "hypot":
            both = self.binary("+", self.binary("*", a[0], a[0]), self.binary("*", a[1], a[1]))
            return self.call("sqrt", [both])
        if name == "atan2":
            return self.angle(a[0], a[1])
        if name == "fma":
            return self.binary("+", self.binary("*", a[0], a[1]), a[2])
        if name == "lerp":
            return self.binary("+", a[0], self.binary("*", self.binary("-", a[1], a[0]), a[2]))
        return self.function(name, a[0], x)

    def angle(self, y, x):
        """atan2(y, x), where the angle cannot jump from pi to -pi: to the right of the y axis, above it or below it."""
        quarter = Value((pi()[0] >> 1, (pi()[1] + 1) >> 1), self.flat)
        if x.v[0] > 0:
            return self.call("atan", [self.binary("/", y, x)])
        turned = self.call("atan", [self.binary("/", x, y)]) if y.v[0] > 0 or y.v[1] < 0 else None
        if y.v[0] > 0:
            return self.binary("-", quarter, turned)
        if y.v[1] < 0:
            return self.binary("-", self.minus(quarter), turned)
        raise Unknown("the angle of a point near the half line where it jumps, or near the origin")

    def function(self, name, a, x):
        one_plus_square = lambda: add(UNIT, square(x))
        if name == "exp":
            e = exp(x)
            return self.through(e, (e, a))
        if name in ("ln", "log2", "log10"):
            base = {"ln": 0, "log2": 2, "log10": 10}[name]
            if x[0] == 0 and a.open[0]:
                return Value((NEAR, (log((x[1],) * 2, base) if base else ln((x[1],) * 2))[1]), None)
            out = log(x, base) if base else ln(x)
            slope = ZERO
            if self.directions:
                slope = div(UNIT, mul(x, ln((base << BITS,) * 2)) if base else x)
            return self.through(out, (slope, a))
        if name == "sin":
            return self.through(wave(x, 0), (wave(x, 1), a))
        if name == "cos":
            return self.through(wave(x, 1), (neg(wave(x, 0)), a))
        if name == "tan":
            if size(sub(x, middle(x))) * 2 >= pi()[0] or wave(x, 1)[0] <= 0 <= wave(x, 1)[1]:
                raise Unknown("a tangent near its pole")
            t = hull(*(div(*sin_cos_at(end)) for end in x))
            return self.through(t, (add(UNIT, square(t)), a))
        if name == "atan":
            return self.through(atan(x), (div(UNIT, one_plus_square()), a))
        if name in ("asin", "acos"):
            # asin x = 2 atan(x / (1 + sqrt(1 - x^2))), which divides by nothing that can be zero, also at -1 and 1.
            rest = self.call("sqrt", [self.binary("-", self.number(1), self.binary("*", a, a))])
            half_angle = self.call("atan", [self.binary("/", a, self.binary("+", self.number(1), rest))])
            sine = self.binary("*", self.number(2), half_angle)
            if name == "asin":
                return sine
            half = Value((pi()[0] >> 1, (pi()[1] + 1) >> 1), self.flat)
            return self.binary("-", half, sine)
        if name in ("sinh", "cosh"):
            up, down = exp(x), exp(neg(x))
            def halved(v: Any) -> tuple[int, int]:
                return (v[0] >> 1, (v[1] + 1) >> 1)

            s, c = halved(sub(up, down)), halved(add(up, down))
            c = (max(c[0], ONE), c[1])
            return self.through(s, (c, a)) if name == "sinh" else self.through(c, (s, a))
        if name == "tanh":
            # 1 - 2 / (e^2x + 1) rises everywhere.
            at = lambda v: sub(UNIT, div((2 * ONE,) * 2, add(exp((2 * v,) * 2), UNIT)))
            t = rising(at, x)
            return self.through(t, (sub(UNIT, square(t)), a))
        if name == "cbrt":
            if x[1] < 0:
                return self.minus(self.call("cbrt", [self.minus(a)]))
            if x[0] <= 0:
                # It rises everywhere, and the slope at 0 is not bounded.
                at = lambda end: self.call("cbrt", [Value((end,) * 2, self.flat)]).v if end != 0 else ZERO
                return Value(hull(at(x[0]), at(x[1])), None)
            r = exp(div(ln(x), (3 * ONE,) * 2))
            return self.through(r, (div(r, scale(x, 3)), a))
        raise Unknown(f"`{name}` is not followed here")

    def truth(self, op, a, b):
        gap = self.binary("-", a, b)
        verdict = compared(op, gap.v, gap.open)
        if verdict is None:
            raise Unknown("a comparison that is open on this box")
        return self.number(int(verdict))

    def flow(self, rates, duration, given):
        return followed(self, rates, duration, given)


def nearest(v):
    """To the nearest whole number, and a half away from zero."""
    return -nearest(-v) if v < 0 else math.floor(v + Fraction(1, 2))


def modular(base, exponent, modulus):
    known = None not in (base, exponent, modulus) and all(v.denominator == 1 for v in (base, exponent, modulus))
    if not known or exponent < 0 or modulus < 1:
        raise Unknown("a modular power of what is not known")
    return pow(int(base), int(exponent), int(modulus))


# Functions that rise everywhere, and so keep the ends that they do not reach.
RISING = ("ln", "log2", "log10", "atan", "sinh", "tanh", "cbrt", "sqrt")


def never_zero(a):
    return a.v[0] > 0 or a.v[1] < 0 or (a.v[0] == 0 and a.open[0]) or (a.v[1] == 0 and a.open[1])


def ends_kept(op, a, b, v):
    """Which ends of a + b, a - b, a b or a / b are not reached. Where one is said not to be, it is not."""
    if op == "-":
        return ends_kept("+", a, Value(neg(b.v), None, b.open[::-1]), v)
    if op == "+":
        out = [p or q for p, q in zip(a.open, b.open)]
        # The bounds may be better than the sum of the two, and then nothing is known about them.
        plain = add(a.v, b.v)
        return tuple(o and end == own for o, end, own in zip(out, plain, v))
    if op == "^" and b.v[0] == b.v[1] and b.v[0] > 0 and a.v[0] >= 0:
        return a.open
    if op not in "*/":
        return (False, False)
    if a.v[1] <= 0 and a.v[0] < 0:
        return ends_kept(op, Value(neg(a.v), None, a.open[::-1]), b, neg(v))[::-1]
    if b.v[1] <= 0 and b.v[0] < 0:
        return ends_kept(op, a, Value(neg(b.v), None, b.open[::-1]), neg(v))[::-1]
    if a.v[0] < 0 or b.v[0] < 0:
        return (False, False)
    # Two that are not negative. What is asked of the divisor is its inverse.
    low, high, left_out = (b.v[0], b.v[1], b.open)
    if op == "/":
        low, high, left_out = (0 if b.v[1] is FAR else 1), 1, b.open[::-1]
    least = (a.open[0] and (low > 0 or left_out[0])) or (left_out[0] and (a.v[0] > 0 or a.open[0]))
    most = (a.open[1] and high > 0) or (left_out[1] and a.v[1] > 0)
    return (least, most)


def compared(op, gap, left_out=(False, False)):
    """Whether `gap` compares with zero like that: always (True), never (False), or neither."""
    low, high = gap
    above = low > 0 or (low == 0 and left_out[0])
    below = high < 0 or (high == 0 and left_out[1])
    yes, no = {
        "<": (below, low >= 0),
        "<=": (high <= 0, above),
        ">": (above, high <= 0),
        ">=": (low >= 0, below),
        "==": (low == high == 0, above or below),
        "!=": (above or below, low == high == 0),
    }[op]
    return True if yes else False if no else None


# The lines of a model that are rules.
RULES = ("require", "solve", "system")


class Run:
    """The model from its first line to a rule, in some arithmetic."""

    formulas: dict[str, Any] = {}
    inputs: set[str] = set()
    again = False

    def __init__(self, model, arithmetic):
        self.model, self.a = model, arithmetic
        self.values = {}
        # What a `let` is made of, when it is made of inputs only, for the ones that are looked at again below.
        self.formulas = {}
        # Inputs that the equation of a solution says are something else, `x - sin(x) = p`.
        self.replaced: dict[str, Any] = {}
        self.inputs = {row[0] for row in model["inputs"]}
        for i, row in enumerate(model["inputs"]):
            try:
                self.values[row[0]] = arithmetic.input(i)
            except Unknown:
                pass  # An input that may not be used: a line that needs it fails.
        for _, name, value in model["states"]:
            self.values[name] = self.evaluate(value)

    def evaluate(self, e):
        kind = e[0]
        if kind == "name":
            if self.again and e[1] in self.formulas:
                return self.evaluate(self.formulas[e[1]])
            if e[1] in self.values:
                value = self.values[e[1]]
                if isinstance(value, Missing):
                    raise value.reason
                return value
            if e[1] in NAMED or e[1] in NATURE:
                return self.a.number(NAMED.get(e[1], NATURE.get(e[1])))
            raise Unknown(f"`{e[1]}` has no value here")
        if kind == "number":
            return self.a.number(e[1])
        if kind == "minus":
            return self.a.minus(self.evaluate(e[1]))
        if kind == "call":
            return self.a.call(e[1], [self.evaluate(x) for x in e[2]])
        if kind == "compare":
            return self.a.truth(e[1], self.evaluate(e[2]), self.evaluate(e[3]))
        if kind == "if":
            return self.chosen(*e[1:])
        if kind in ("and", "or"):
            both = [self.a.known(self.evaluate(x)) != 0 for x in e[1:]]
            return self.a.number(int(all(both) if kind == "and" else any(both)))
        return self.a.binary(kind, self.evaluate(e[1]), self.evaluate(e[2]))

    def chosen(self, condition, then, other):
        """The side that is taken. Where that differs on the box, whatever one of the two can be."""
        try:
            return self.evaluate(then if self.a.known(self.evaluate(condition)) else other)
        except Unknown:
            if not isinstance(self.a, Bounds):
                raise
        both = []
        for side, holds in ((then, True), (other, False)):
            place = self.where(condition, holds)
            if place is None:
                both.append(self.evaluate(side))
                continue
            # On `x >= 1` only the x from 1 on matter for the first side. Slopes are of the whole box.
            name, part = place
            before, again = self.values[name], self.again
            self.values[name], self.again = Value(part, None), True
            try:
                both.append(self.evaluate(side))
            finally:
                self.values[name], self.again = before, again
        return Value(hull(both[0].v, both[1].v), None)

    def where(self, condition, holds):
        """The part of an input's range on which a condition about it holds, or does not, and a little more."""
        if condition[0] != "compare" or condition[1] not in ("<", "<=", ">", ">="):
            return None
        _, op, a, b = condition
        if not (a[0] == "name" and a[1] in self.inputs):
            a, b, op = b, a, {"<": ">", ">": "<"}[op[0]]
        if not (a[0] == "name" and a[1] in self.inputs):
            return None
        limit = self.a.known(self.evaluate(b))
        if limit is None:
            return None
        low, high = self.values[a[1]].v
        at = exact(limit)
        if (op[0] == "<") == holds:
            return a[1], (low, max(low, min(high, at[1])))
        return a[1], (min(high, max(low, at[0])), high)

    def steps(self, body, stop=None):
        """Carry out the lines. At rule number `stop` its two sides are returned."""
        rule = 0
        for at, line in enumerate(body):
            word = line[0]
            if word in RULES:
                if rule == stop:
                    return line
                if word == "solve" and isinstance(self.a, Bounds) and read_later(line[1], body[at + 1 :]):
                    try:
                        self.solution(line, rule)
                    except Unknown as reason:
                        self.values[line[1]] = Missing(reason)
                names = [name for name, _ in line[1]] if word == "system" else []
                if isinstance(self.a, Bounds) and any(read_later(n, body[at + 1 :]) for n in names):
                    try:
                        self.system_solution(line, rule)
                    except Unknown as reason:
                        for name in names:
                            self.values[name] = Missing(reason)
                rule += 1
            else:
                self.step(line)
        return None

    def solution(self, line, rule):
        """Give the one solution of an equation its name: the bounds of it for every input of the box."""
        name, residual, count = line[1], line[3], line[4]
        if count != 1:
            raise Unknown("an equation with more than one solution has no value")
        x, moves = the_solution(self.model, rule, self.a.box)
        slopes = self.a.flat
        if self.a.directions:
            slopes = None if moves is None else (moves + [ZERO] * self.a.directions)[: self.a.directions]
        self.values[name] = Value(x, slopes)
        for side, other in ((residual[1], residual[2]), (residual[2], residual[1])):
            if side[0] == "name" and side[1] in self.inputs and side[1] not in self.made_of(other):
                self.replaced.setdefault(side[1], other)
                break

    def system_solution(self, line, rule):
        """The same for several unknowns."""
        unknowns, count = line[1], line[3]
        if count != 1:
            raise Unknown("equations with more than one solution have no value")
        root, moves = the_system(self.model, rule, self.a.box)
        for k, (name, _) in enumerate(unknowns):
            slopes = self.a.flat
            if self.a.directions:
                slopes = None if moves is None else (moves[k] + [ZERO] * self.a.directions)[: self.a.directions]
            self.values[name] = Value(root[k], slopes)

    def made_of(self, e):
        """The names a formula reads, through the lines that are made of inputs."""
        out: set[str] = set()
        waiting = [e]
        while waiting:
            for name in names_of(waiting.pop()) - out:
                out.add(name)
                if name in self.formulas:
                    waiting.append(self.formulas[name])
        return out

    def reduced(self, line):
        """The difference of a goal with the replaced inputs written out, so that what is on both sides cancels."""
        atoms: dict[Any, Any] = {}

        def polynomial(e):
            kind = e[0]
            if kind == "number":
                return p_number(Fraction(e[1]))
            if kind == "name" and e[1] in self.replaced:
                return polynomial(self.replaced[e[1]])
            if kind == "name" and e[1] in self.formulas:
                return polynomial(self.formulas[e[1]])
            if kind == "minus":
                return p_add({}, polynomial(e[1]), -1)
            if kind in ("+", "-"):
                return p_add(polynomial(e[1]), polynomial(e[2]), 1 if kind == "+" else -1)
            if kind == "*":
                return p_mul(polynomial(e[1]), polynomial(e[2]))
            key = repr(e)
            atoms[key] = e
            return p_variable(key)

        terms = p_add(polynomial(line[2]), polynomial(line[3]), -1)
        total = self.a.number(0)
        for monomial, factor in terms.items():
            term = self.a.number(factor)
            for key, power in monomial:
                value = self.evaluate(atoms[key])
                for _ in range(power):
                    term = self.a.binary("*", term, value)
            total = self.a.binary("+", total, term)
        return total

    def step(self, line):
        word = line[0]
        if word in ("let", "advance"):
            if word == "let" and names_of(line[2]) <= self.inputs | set(self.formulas) | set(NAMED) | set(NATURE):
                self.formulas[line[1]] = line[2]
            try:
                self.values[line[1]] = self.evaluate(line[2])
            except Unknown as reason:
                self.values[line[1]] = Missing(reason)
        elif word == "loop":
            for _ in range(self.a.count(self.evaluate(line[1]))):
                for inner in line[2]:
                    self.step(inner)
        elif word == "flow":
            duration = self.evaluate(line[1])
            names = [row[1] for row in line[2] if row[0] == "rate"]
            ends = self.a.flow(line[2], duration, self.values)
            self.values.update(zip(names, ends))

    def gap(self, line):
        """The left side of a goal, or of a rule, minus its right side."""
        out = self.a.binary("-", self.evaluate(line[2]), self.evaluate(line[3]))
        if self.replaced:
            # Both are bounds of the same number.
            out = Value(meet(out.v, self.reduced(line).v), out.d)
        return out


# ---------------------------------------------------------------------------------------------- polynomials

# A polynomial maps its monomials to fractions. A monomial is a sorted tuple of (variable, power).


def p_number(v):
    return {(): Fraction(v)} if v else {}


def p_variable(i):
    return {((i, 1),): Fraction(1)}


def p_add(a, b, factor=1):
    out = dict(a)
    for m, c in b.items():
        total = out.get(m, 0) + c * factor
        if total:
            out[m] = total
        else:
            out.pop(m, None)
    return out


def p_mul(a, b):
    if len(a) * len(b) > 60000:
        raise Unknown("a polynomial that grows too large")
    out: dict[Any, Any] = {}
    for m, c in a.items():
        for n, d in b.items():
            if not m or not n:
                both = m or n
            else:
                powers = dict(m)
                for v, p in n:
                    powers[v] = powers.get(v, 0) + p
                both = tuple(sorted(powers.items()))
            total = out.get(both, 0) + c * d
            if total:
                out[both] = total
            else:
                out.pop(both, None)
    return out


def p_power(a, n):
    out = p_number(1)
    for _ in range(n):
        out = p_mul(out, a)
    return out


def p_with(a, variable, instead):
    """Put a polynomial in the place of a variable."""
    parts: dict[Any, Any] = {}
    for m, c in a.items():
        power = dict(m).get(variable, 0)
        parts.setdefault(power, {})[tuple(x for x in m if x[0] != variable)] = c
    out: dict[Any, Any] = {}
    for power in range(max(parts, default=0), -1, -1):
        out = p_add(p_mul(out, instead), parts.get(power, {}))
    return out


def p_divided(a, variable, at):
    """a / (variable - at), where a is zero at that number: Horner's rule."""
    parts: dict[Any, Any] = {}
    for m, c in a.items():
        parts.setdefault(dict(m).get(variable, 0), {})[tuple(x for x in m if x[0] != variable)] = c
    out: dict[Any, Any] = {}
    carry: dict[Any, Any] = {}
    for power in range(max(parts), 0, -1):
        carry = p_add(parts.get(power, {}), carry, at)
        step = p_variable(variable)
        out = p_add(out, p_mul(carry, p_power(step, power - 1)))
    return out


def p_slope(a, variable):
    out = {}
    for m, c in a.items():
        powers = dict(m)
        n = powers.pop(variable, 0)
        if n:
            if n > 1:
                powers[variable] = n - 1
            out[tuple(sorted(powers.items()))] = c * n
    return out


def p_variables(a):
    return sorted({v for m in a for v, _ in m})


def p_bounds(a, ranges):
    total = ZERO
    for m, c in a.items():
        term = exact(c)
        for v, n in m:
            term = mul(term, whole_power(ranges[v], n))
        total = add(total, term)
    return total


def p_sign(a, sides, parts=64):
    """The sign on a box, from the Bernstein coefficients: '+', '0+', '0-', '-', or None. On the box the polynomial
    is an average of them with weights that are never negative, and it takes the ones at the corners."""
    variables = p_variables(a)
    if not variables:
        c = a.get((), 0)
        return "+" if c > 0 else "-" if c < 0 else "0"
    degrees = [max(dict(m).get(v, 0) for m in a) for v in variables]
    if math.prod(d + 1 for d in degrees) > 3000:
        return None
    table = {}
    for m, c in a.items():
        powers = dict(m)
        table[tuple(powers.get(v, 0) for v in variables)] = c

    def lines(table, axis, change):
        out, done = {}, set()
        for key in table:
            rest = key[:axis] + (None,) + key[axis + 1 :]
            if rest in done:
                continue
            done.add(rest)
            keys = [key[:axis] + (i,) + key[axis + 1 :] for i in range(degrees[axis] + 1)]
            for k, value in zip(keys, change([table.get(k, Fraction(0)) for k in keys])):
                out[k] = value
        return out

    for axis, v in enumerate(variables):
        lo, hi = sides[v]
        n = degrees[axis]

        def bernstein(line, lo=lo, width=hi - lo, n=n):
            # In powers of t with x = lo + width t, and then b_i = sum of a_j binomial(i, j) / binomial(n, j).
            moved = [
                sum(line[k] * math.comb(k, j) * lo ** (k - j) for k in range(j, n + 1)) * width**j / math.comb(n, j)
                for j in range(n + 1)
            ]
            return [sum(moved[j] * math.comb(i, j) for j in range(i + 1)) for i in range(n + 1)]

        table = lines(table, axis, bernstein)
    waiting, found = [table], set()
    while waiting:
        table = waiting.pop()
        low, high = min(table.values()), max(table.values())
        if low >= 0 or high <= 0:
            found.add("+" if low > 0 else "-" if high < 0 else "0" if low == high else "0+" if low >= 0 else "0-")
            continue
        parts -= 1
        corners = [table[k] for k in itertools.product(*((0, d) for d in degrees))]
        if parts <= 0 or min(corners) < 0 < max(corners):
            return None
        # Halved where the coefficients differ most, by de Casteljau's algorithm.
        spread = [max(abs(c - table.get(k[:i] + (k[i] + 1,) + k[i + 1 :], c)) for k, c in table.items())
                  for i in range(len(variables))]
        axis = spread.index(max(spread))

        def halves(line, right):
            line = list(line)
            for i in range(len(line) - 1):
                for j in range(len(line) - 1 - i) if right else range(len(line) - 1, i, -1):
                    line[j] = (line[j] + line[j + 1 if right else j - 1]) / 2
            return line

        waiting += [lines(table, axis, lambda line, r=r: halves(line, r)) for r in (False, True)]
    if len(found) == 1:
        return found.pop()
    if found <= {"+", "0+", "0"}:
        return "0+"
    return "0-" if found <= {"-", "0-", "0"} else None


class Fork(Exception):
    """The sign of an absolute value is open. The run is repeated with each of the two."""


class Region:
    """What the inputs are on a box, for the formulas: mostly each is a variable with a range. Where an inequality is
    known between them one of them is written as the others and a distance that is not negative."""

    def __init__(self, ranges, left_out, taken, distances, known=()):
        self.ranges, self.left_out, self.taken, self.distances = ranges, left_out, taken, distances
        # Polynomials that are not negative here, or with True more than zero, and that are not written in.
        self.known = known

    @staticmethod
    def of_box(box, left_out=None):
        ranges, left_out, taken = list(box), list(left_out or [(False, False)] * len(box)), {}
        for i, (lo, hi) in enumerate(box):
            if lo is NEAR and hi is not FAR:
                # Counted downwards, because only an upper end may be missing.
                ranges[i], left_out[i], taken[i] = neg((lo, hi)), left_out[i][::-1], {((i, 1),): Fraction(-1)}
        return Region(ranges, left_out, taken, frozenset())

    def face(self, i, end):
        put = lambda all_, x: [*all_[:i], x, *all_[i + 1 :]]
        left_out = put(self.left_out, (False, False))
        return Region(put(self.ranges, (end, end)), left_out, self.taken, self.distances, self.known)

    def knowing(self, p, strict):
        return Region(self.ranges, self.left_out, self.taken, self.distances, (*self.known, (p, strict)))

    def given(self, p, strict, i):
        """The region where p >= 0 (or p > 0), with input i written as what follows from p being a distance d."""
        if i in self.distances or self.ranges[i][0] == self.ranges[i][1]:
            return None
        if any(dict(m).get(i, 0) > 1 or (dict(m).get(i, 0) and len(m) > 1) for m in p):
            return None
        factor = p[((i, 1),)]
        rest = {m: c for m, c in p.items() if m != ((i, 1),)}
        is_ = p_add({}, p_add(p_variable(i), rest, -1), 1 / factor)
        most = p_bounds(p, self.ranges)[1]
        if most < 0:
            return None
        taken = {k: p_with(q, i, is_) for k, q in self.taken.items()}
        taken.setdefault(i, is_)
        out = self.face(i, 0)
        out.ranges[i], out.left_out[i] = (0, most), (strict, False)
        known = tuple((p_with(q, i, is_), more) for q, more in self.known)
        return Region(out.ranges, out.left_out, taken, self.distances | {i}, known)


class Algebra:
    """Formulas in the place of numbers: a value is a pair of polynomials, a dividend and a divisor that is positive
    on the box. `sqrt u`, `sin u` and the like are variables of their own, with bounds and with what is known of
    them."""

    def __init__(self, region, signs=()):
        self.region = region if isinstance(region, Region) else Region.of_box(region)
        self.box = self.region.ranges
        self.ranges, self.sides, self.endless = [], [], set()
        for a, b in self.box:
            if a is NEAR:
                self.unlimited(None)
            else:
                self.quantity((a, b))
        self.signs = list(signs)
        self.atoms, self.known_as, self.meanings = {}, [], {}
        self.instead = {}
        self.known_signs = [(self.at_the_points(p), strict) for p, strict in self.region.known]

    def at_the_points(self, p):
        for v in p_variables(p):
            lo, hi = self.sides[v]
            if lo == hi and v not in self.endless:
                p = p_with(p, v, p_number(lo))
        return p

    def number(self, v):
        return (p_number(Fraction(v)), p_number(1))

    def input(self, i):
        if i in self.instead:
            if self.instead[i] is None:
                raise Unknown("the number of rounds may not be used here")
            return (self.instead[i], p_number(1))
        return (self.at_the_points(self.region.taken.get(i, p_variable(i))), p_number(1))

    def quantity(self, bounds):
        """A new variable."""
        if bounds[0] is NEAR:
            which = self.unlimited(None)
            self.ranges[which] = bounds
            return which
        if bounds[1] is FAR:
            return self.unlimited(Fraction(bounds[0], ONE))
        self.ranges.append(bounds)
        self.sides.append((Fraction(bounds[0], ONE), Fraction(bounds[1], ONE)))
        return len(self.ranges) - 1

    def unlimited(self, start):
        """A variable for a number from `start` on, however large, or for any number when that is None."""
        self.ranges.append((NEAR if start is None else exact(start)[0], FAR))
        self.sides.append((start, None))
        self.endless.add(len(self.ranges) - 1)
        return len(self.ranges) - 1

    def known(self, a):
        top, bottom = (p.get((), Fraction(0)) if set(p) <= {()} else None for p in a)
        return None if top is None or bottom is None else top / bottom

    def count(self, a):
        n = self.known(a)
        if n is None:
            raise Unknown("the number of rounds is not one number on this box")
        return int(n)

    def reduced(self, p):
        """Use what is known: sqrt(x)^2 = x, and cos^2 = 1 - sin^2."""
        for _ in range(len(self.known_as) + 1):
            again = False
            for variable, power, is_ in self.known_as:
                high = {m: c for m, c in p.items() if dict(m).get(variable, 0) >= power}
                if not high:
                    continue
                again = True
                p = {m: c for m, c in p.items() if m not in high}
                for m, c in high.items():
                    powers = dict(m)
                    n = powers.pop(variable)
                    if n % power:
                        powers[variable] = n % power
                    p = p_add(p, p_mul({tuple(sorted(powers.items())): c}, p_power(is_, n // power)))
            if not again:
                return p
        return p

    def shares(self, p, known):
        """p = c * known + rest, for every c that lets a term of `known` disappear."""
        known = self.reduced(known)
        for c in {p[m] / there for m, there in known.items() if m and m in p}:
            yield c, p_add(p, known, -c)

    def bounds(self, p):
        """The bounds of a polynomial, and what is known of it: `x y >= 1` says so for `x y`, whatever the box."""
        low, high = p_bounds(p, self.ranges)
        for known, _ in self.known_signs:
            for c, rest in self.shares(p, known):
                if set(rest) <= {()}:
                    a, b = exact(rest.get((), Fraction(0)))
                    if c > 0 and low < a <= high:
                        low = a
                    if c < 0 and low <= b < high:
                        high = b
        return low, high

    def sign(self, p, parts=64):
        p = self.reduced(p)
        s = self.plain_sign(p, parts)
        if s in ("+", "-"):
            return s
        for known, strict in self.known_signs:
            for c, rest in self.shares(p, known):
                there = self.plain_sign(rest, parts) if rest else "0"
                if there and (there == "0" or there[-1] == ("+" if c > 0 else "-") or there[0] == ("+" if c > 0 else "-")):
                    s = ("+" if c > 0 else "-") if strict or there in ("+", "-") else ("0+" if c > 0 else "0-")
                    if len(s) == 1:
                        return s
        return s

    def plain_sign(self, p, parts):
        """The sign from the box alone. What is known is used once, on the whole, or it would be used on itself."""
        s = self.weak_sign(p, parts)
        if s in ("0+", "0-") and any(map(any, self.region.left_out)) and self.strictly(p, parts):
            return s[1]
        return s

    def strictly(self, p, parts):
        """Whether a polynomial with a sign is never zero, because the places where it would be are left out."""
        ends = self.region.left_out
        rest = p
        for v, pair in enumerate(ends):
            for left_out, end in zip(pair, self.sides[v]):
                # Divide by the distance to that end as often as it goes.
                while left_out and rest and any(v in dict(m) for m in rest) and not p_with(rest, v, p_number(end)):
                    rest = p_divided(rest, v, end)
        if rest != p and self.weak_sign(rest, parts) in ("+", "-"):
            return True
        # Or written in the distances to the lower ends every term has one sign, and one of them is never zero.
        for v in p_variables(p):
            start = self.sides[v][0]
            if start is None:
                return False
            p = p_with(p, v, p_add(p_variable(v), p_number(start)))
        kept = lambda v: v < len(ends) and ends[v][0]
        return len({c > 0 for c in p.values()}) == 1 and any(all(kept(v) for v, _ in m) for m in p)

    def without_a_root(self, p):
        """p = a - b r with a root r, where neither a nor b is negative, has the sign of a^2 - b^2 r^2. The result comes
        with whether its sign has to be turned around."""
        for variable, power, under in self.known_as:
            if power != 2 or self.meanings.get(variable, ("",))[0] != "sqrt":
                continue
            rest, factor = ({tuple(x for x in m if x[0] != variable): c for m, c in p.items()
                             if dict(m).get(variable, 0) == n} for n in (0, 1))
            if not rest or not factor or any(dict(m).get(variable, 0) > 1 for m in p):
                continue
            signs = [self.sign(x) for x in (rest, factor)]
            if None in signs:
                continue
            first, second = (s in ("-", "0-") for s in signs)
            if first != second:
                return p_add(p_mul(rest, rest), p_mul(p_mul(factor, factor), under), -1), first
        return None

    def weak_sign(self, p, parts):
        free = [v for v in p_variables(p) if v in self.endless]
        if not free:
            low, high = p_bounds(p, self.ranges)
            return "+" if low > 0 else "-" if high < 0 else p_sign(p, self.sides, parts)
        start = self.sides[free[0]][0]
        if start is None:
            return None
        # Written around its smallest value: if no coefficient of a power is negative, neither is the whole.
        moved = p_with(p, free[0], p_add(p_variable(free[0]), p_number(start)))
        found = set()
        for power in range(max(dict(m).get(free[0], 0) for m in moved) + 1):
            part = {tuple(x for x in m if x[0] != free[0]): c for m, c in moved.items()
                    if dict(m).get(free[0], 0) == power}
            s = self.plain_sign(self.reduced(part), parts) if part else "0"
            s = s or self.by_square(part)
            if s is None:
                return None
            found.add({"+": "0+", "-": "0-"}.get(s, s) if power else s)
        if found <= {"+", "0+", "0"}:
            return "+" if "+" in found else "0+" if "0+" in found else "0"
        if found <= {"-", "0-", "0"}:
            return "-" if "-" in found else "0-"
        return None

    def by_square(self, p):
        """x^2 times something with a sign, in one variable: enough where a rule meets its bound at 0."""
        for v in p_variables(p):
            low = min(dict(m).get(v, 0) for m in p) // 2 * 2
            if low:
                rest = {}
                for m, c in p.items():
                    powers = dict(m)
                    powers[v] -= low
                    rest[tuple(sorted((w, n) for w, n in powers.items() if n))] = c
                s = self.plain_sign(self.reduced(rest), 64)
                return {"+": "0+", "-": "0-"}.get(s, s)
        return None

    def quotient(self, top, bottom):
        top, bottom = self.reduced(top), self.reduced(bottom)
        c = bottom.get((), None) if set(bottom) == {()} else None
        if c is not None:
            return (p_add({}, top, 1 / c), p_number(1))
        return (top, bottom)

    def minus(self, a):
        return (p_add({}, a[0], -1), a[1])

    def binary(self, op, a, b):
        if op == "-":
            return self.binary("+", a, self.minus(b))
        if op == "+":
            if a[1] == b[1]:
                return (self.reduced(p_add(a[0], b[0])), a[1])
            return self.quotient(p_add(p_mul(a[0], b[1]), p_mul(b[0], a[1])), p_mul(a[1], b[1]))
        if op == "*":
            return self.quotient(p_mul(a[0], b[0]), p_mul(a[1], b[1]))
        if op == "/":
            s = self.sign(b[0])
            if s not in ("+", "-"):
                raise Unknown("a division by what may be zero")
            if s == "-":
                a, b = self.minus(a), self.minus(b)
            return self.quotient(p_mul(a[0], b[1]), p_mul(a[1], b[0]))
        if op == "%":
            x, y = self.known(a), self.known(b)
            if x is None or not y:
                raise Unknown("a remainder of a formula")
            return self.number(x % abs(y))
        n = self.known(b)
        if n is None:
            return self.atom("^", (a, b), lambda f, v: f.power(*v))
        return self.power(a, n)

    def power(self, a, n):
        if n < 0:
            return self.binary("/", self.number(1), self.power(a, -n))
        if n.denominator == 1 and n <= 64:
            number = self.known(a)
            if number is not None:
                return self.number(number ** int(n))
            return self.quotient(p_power(a[0], int(n)), p_power(a[1], int(n)))
        if n.denominator == 2:
            return self.power(self.root(a), n * 2)
        return self.atom("^", (a, self.number(n)), lambda f, v: f.power(*v))

    def atom(self, name, parts, f):
        """A function that is only known by its bounds."""
        key = (name, *(tuple(sorted(self.reduced(p).items())) for q in parts for p in q))
        if key not in self.atoms:
            plain = Bounds([])
            values = [Value(div(self.bounds(q[0]), self.bounds(q[1])), []) for q in parts]
            which = self.quantity(f(plain, values).v)
            self.atoms[key] = which
            self.meanings[which] = (name, parts)
            for this, other in (("sin", "cos"), ("cos", "sin")):
                partner = self.atoms.get((other, *key[1:]))
                if name == this and partner is not None:
                    self.known_as.append((which, 2, p_add(p_number(1), p_power(p_variable(partner), 2), -1)))
        return (p_variable(self.atoms[key]), p_number(1))

    def root(self, a):
        under = self.reduced(p_mul(*a))
        s = self.sign(under)
        if s not in ("+", "0+", "0"):
            raise Unknown("the square root of what may be negative")
        c = self.known((under, p_number(1)))
        if c is not None:
            top, bottom = math.isqrt(c.numerator), math.isqrt(c.denominator)
            if top * top == c.numerator and bottom * bottom == c.denominator:
                return self.binary("/", self.number(Fraction(top, bottom)), (a[1], p_number(1)))
        for m, c in under.items():
            # The root of a square of one term, such as 25 x^2.
            whole = len(under) == 1 and all(n % 2 == 0 for _, n in m)
            top, bottom = math.isqrt(abs(c.numerator)), math.isqrt(c.denominator)
            if whole and c > 0 and top * top == c.numerator and bottom * bottom == c.denominator:
                half = {tuple((v, n // 2) for v, n in m): Fraction(top, bottom)}
                return self.binary("/", self.call("abs", [(half, p_number(1))]), (a[1], p_number(1)))
        key = ("sqrt", tuple(sorted(under.items())))
        if key not in self.atoms:
            which = self.quantity(root(self.bounds(under)))
            self.atoms[key] = which
            if s == "+":
                self.known_signs.append((p_variable(which), True))
            self.meanings[which] = ("sqrt", [(under, p_number(1))])
            alone = p_variables(under)
            if len(alone) == 1 and under == p_variable(alone[0]):
                self.known_as.append((alone[0], 1, p_power(p_variable(which), 2)))
            else:
                self.known_as.append((which, 2, under))
        return self.binary("/", (p_variable(self.atoms[key]), p_number(1)), (a[1], p_number(1)))

    def call(self, name, a):
        if name == "abs":
            s = self.sign(a[0][0])
            if s is None:
                # Both |u| = u and |u| = -u are tried, and the claim has to hold for both.
                key = ("abs", tuple(sorted(self.reduced(a[0][0]).items())))
                if key not in self.atoms:
                    if not self.signs:
                        raise Fork()
                    self.atoms[key] = self.signs.pop(0)
                return a[0] if self.atoms[key] > 0 else self.minus(a[0])
            return a[0] if s in ("+", "0+", "0") else self.minus(a[0])
        if name in ("min", "max"):
            gap = self.call("abs", [self.binary("-", a[0], a[1])])
            total = self.binary("-" if name == "min" else "+", self.binary("+", a[0], a[1]), gap)
            return self.binary("*", total, self.number(Fraction(1, 2)))
        if name == "clamp":
            return self.call("min", [self.call("max", a[:2]), a[2]])
        if name == "sqrt":
            return self.root(a[0])
        if name == "hypot":
            return self.root(self.binary("+", self.power(a[0], Fraction(2)), self.power(a[1], Fraction(2))))
        if name == "pow":
            return self.binary("^", *a)
        if name == "fma":
            return self.binary("+", self.binary("*", a[0], a[1]), a[2])
        if name == "lerp":
            return self.binary("+", a[0], self.binary("*", self.binary("-", a[1], a[0]), a[2]))
        if name == "mod_pow":
            return self.number(modular(*(self.known(v) for v in a)))
        values = [self.known(v) for v in a]
        if name in ("floor", "ceil", "round", "trunc"):
            if values[0] is None:
                raise Unknown("a step in a formula")
            return self.number({"floor": math.floor, "ceil": math.ceil, "trunc": math.trunc, "round": nearest}[name](values[0]))  # type: ignore[operator]
        return self.atom(name, a, lambda f, v: f.call(name, v))

    def truth(self, op, a, b):
        s = self.sign(self.binary("-", a, b)[0])
        verdict = by_sign(op, s)
        if verdict is None:
            raise Unknown("a comparison that is open on this box")
        return self.number(int(verdict))

    def flow(self, rates, duration, given):
        raise Unknown("a differential equation in a formula")

    def slope(self, a, i):
        """The derivative of a value with respect to input i, as a formula in which terms can cancel."""

        def of(p):
            out = self.number(0)
            for v in p_variables(p):
                outer = (p_slope(p, v), p_number(1))
                if v < len(self.box):
                    if v == i:
                        out = self.binary("+", out, outer)
                    continue
                if v not in self.meanings:
                    continue
                name, parts = self.meanings[v]
                inner = self.slope(parts[0], i)
                if not inner[0]:
                    continue
                me, one, u = (p_variable(v), p_number(1)), self.number(1), parts[0]
                if name in ("ln", "log2", "log10"):
                    step = self.binary("/", one, u)
                    if name != "ln":
                        base = self.number(2 if name == "log2" else 10)
                        step = self.binary("*", step, self.binary("/", one, self.atom("ln", [base], lambda f, x: f.call("ln", x))))
                elif name == "sqrt":
                    step = self.binary("/", one, self.binary("+", me, me))
                elif name == "exp":
                    step = me
                elif name == "sin":
                    step = self.call("cos", [u])
                elif name == "cos":
                    step = self.minus(self.call("sin", [u]))
                elif name == "tan":
                    step = self.binary("+", one, self.binary("*", me, me))
                elif name == "atan":
                    step = self.binary("/", one, self.binary("+", one, self.binary("*", u, u)))
                else:
                    raise Unknown(f"the derivative of {name} in a formula")
                out = self.binary("+", out, self.binary("*", outer, self.binary("*", step, inner)))
            return out

        # (t / b)' = (t' - (t / b) b') / b
        top = self.binary("-", of(a[0]), self.binary("*", a, of(a[1])))
        return self.binary("/", top, (a[1], p_number(1)))


def by_sign(op, s):
    """What a comparison of a number with zero comes to, given its sign."""
    if s is None:
        return None
    less = {"-": -1, "0-": -0.5, "0": 0, "0+": 0.5, "+": 1}[s]
    yes, no = {
        "<": (less == -1, less >= 0),
        "<=": (less <= 0, less == 1),
        ">": (less == 1, less <= 0),
        ">=": (less >= 0, less == -1),
        "==": (less == 0, abs(less) == 1),
        "!=": (abs(less) == 1, less == 0),
    }[op]
    return True if yes else False if no else None


# ------------------------------------------------------------------------------------------- one rule, one box


def goals_of(model, rule):
    """What makes a rule true for an input, any one of these: (denied, sign, left, right, tolerance, outside). The last
    ones are that an assumption is false, so that the rule is not about that input."""
    line = [line for line in model["body"] if line[0] in RULES][rule]
    if line[0] in ("solve", "system"):
        own = []
    elif line[1] == "any":
        own = [(*atom, 0.0, False) for atom in line[2]]
    else:
        own = [(False, *line[1:], False)]
    return own + [(not denied, *atom, 0.0, True) for denied, *atom in model["assumed"]]


def ends_of(model, goals, box):
    """The ends of the box at which a goal about one input holds, and only there: x <= 0 on [0, 1]. The others have to
    hold on the rest. And whether one of them is the rule's own."""
    out, own = [(False, False)] * len(box), False
    if len(goals) < 2:
        return out, own
    names = [row[0] for row in model["inputs"]]
    for denied, sign, left, right, _, outside in goals:
        if right is None:
            continue
        if left[0] != "name" or left[1] not in names:
            left, right, sign = right, left, {"<": ">", ">": "<"}.get(sign[0], "~") + sign[1:]
        if left[0] != "name" or left[1] not in names or sign[0] not in "<>":
            continue
        try:
            at = exact(constant(right))[0]
        except (ValueError, ZeroDivisionError, OverflowError):
            continue
        i = names.index(left[1])
        # As "at most" and "at least". With the end itself left out nothing is known.
        small, with_it = (sign[0] == "<") != denied, (len(sign) == 2) != denied
        if not with_it or model["inputs"][i][1] or box[i][0] == box[i][1] or box[i][0 if small else 1] != at:
            continue
        out[i] = (True, out[i][1]) if small else (out[i][0], True)
        own |= not outside
    return out, own


def judged(goal, run):
    """What bounds say about a goal: True, False or None."""
    denied, op, left, right, tolerance, _ = goal
    a = run.a
    try:
        if op == "finite":
            run.evaluate(left)
            return True
        gap = run.gap(goal)
        if op != "~":
            verdict = compared(op, gap.v, gap.open)
        else:
            # |left - right| <= tolerance * max(|right|, 1)
            off = a.call("abs", [gap])
            size_ = a.call("max", [a.call("abs", [run.evaluate(right)]), a.number(1)])
            verdict = compared("<=", a.binary("-", off, a.binary("*", a.number(tolerance), size_)).v)
    except Nowhere:
        # A comparison with a value that does not exist is not true.
        verdict = False
    return verdict if verdict is None else verdict != denied


def by_bounds(model, rule, goal, box, left_out):
    run = Run(model, Bounds(box, 0, left_out))
    run.steps(model["body"], rule)
    return judged(goal, run)


def gap_on(model, rule, goal, box, left_out, guides=()):
    a = Bounds(box, len(box), left_out)
    a.guides = guides
    run = Run(model, a)
    run.steps(model["body"], rule)
    if goal[1] in ("finite", "~"):
        raise Unknown("no difference with a sign")
    return run.gap(goal), a.paths


def by_slopes(model, rule, goal, box, left_out):
    """The mean value theorem, and the ends of every input in which the difference only rises or only falls."""
    denied, op = goal[:2]
    turned = lambda verdict: verdict if verdict is None else verdict != denied
    bounded = not any(isinstance(end, Far) for x in box for end in x)
    paths = ()
    if bounded:
        centre = [middle(x) for x in box]
        at_centre, paths = gap_on(model, rule, goal, centre, None)
    whole, _ = gap_on(model, rule, goal, box, left_out, paths)
    verdict = compared(op, whole.v, whole.open)
    if verdict is not None or whole.d is None:
        return turned(verdict)
    low, high = whole.v
    if bounded:
        out = at_centre.v
        for x, m, slope in zip(box, centre, whole.d):
            out = add(out, mul(slope, sub(x, m)))
        low, high = meet(whole.v, out)
    elif any(isinstance(end, Far) for slope in whole.d for end in slope):
        return None
    for highest in (True, False):
        end = []
        for x, slope in zip(box, whole.d):
            rises, falls = slope[0] >= 0, slope[1] <= 0
            at = x[1] if rises == highest else x[0]
            end.append((at, at) if (rises or falls) and not isinstance(at, Far) else x)
        v = gap_on(model, rule, goal, end, None)[0].v
        low, high = (low, min(high, v[1])) if highest else (max(low, v[0]), high)
    return turned(compared(op, (low, high))) if low <= high else None


def with_signs(attempt, signs=()):
    """Run `attempt` for every sign of the absolute values that are open. All have to give the same."""
    try:
        return attempt(signs)
    except Fork:
        if len(signs) >= 4:
            raise Unknown("too many open signs") from None
    first = with_signs(attempt, (*signs, 1))
    return first if first is not None and first == with_signs(attempt, (*signs, -1)) else None


def by_formula(model, rule, goal, region, help_):
    denied, op, left, right, _, _ = goal

    def attempt(signs):
        algebra = Algebra(region, signs)
        run = Run(model, algebra)
        run.steps(model["body"], rule)
        if op == "finite":
            run.evaluate(left)
            return True
        if op == "~":
            raise Unknown("no difference with a sign")
        gap = run.gap(goal)
        verdict = of_sign(algebra, algebra.reduced(gap[0]), op, help_)
        # On the way to an end of the box what is known may stop being true.
        if verdict is None and not region.known:
            return by_the_end(model, rule, goal, region, help_, algebra, gap)
        return None if verdict is None else verdict != denied

    return with_signs(attempt)


def of_sign(algebra, p, op, help_):
    verdict = by_sign(op, algebra.sign(p, 200))
    if verdict is not None:
        return verdict
    squared = algebra.without_a_root(p)
    if squared:
        p, turned = squared
        turn = {"<": ">", ">": "<"}
        return of_sign(algebra, algebra.reduced(p), turn[op[0]] + op[1:] if turned and op[0] in turn else op, help_)
    return by_sign(op, sign_with_help(algebra, p, help_))


def read_polynomial(data, renamed):
    out: dict[Any, Any] = {}
    for factor, monomial in data:
        key = tuple(sorted((renamed[v], n) for v, n in monomial))
        out[key] = out.get(key, 0) + Fraction(factor)
    return {m: c for m, c in out.items() if c}


def sign_with_help(algebra, p, help_):
    """The certificate may say how to write the polynomial. That it is written so is checked here."""
    renamed = {i: i for i in range(len(algebra.box))}
    try:
        for i, (name, form) in enumerate(help_.get("variables", []), len(algebra.box)):
            form = read_polynomial(form, renamed)
            forms = [tuple(sorted(p.items())) for p in (form, algebra.reduced(form))]
            keys = [k for p in forms for k in ((name, p), (name, p, tuple(p_number(1).items())))]
            renamed[i] = next(algebra.atoms[k] for k in keys if k in algebra.atoms)
    except (StopIteration, KeyError):
        return None
    flipped = {"+": "-", "0+": "0-", "0": "0", "0-": "0+", "-": "+"}

    def rest_sign(p):
        s = algebra.sign(p, 400)
        for proof in help_.get("sums", []) if s is None else []:
            form = read_polynomial(proof["form"], renamed)
            for factor in (1, -1):
                if p_add(form, p, -factor) == {} and sum_of_squares(algebra, form, proof, renamed):
                    return "0+" if factor == 1 else "0-"
        return s

    for one in help_.get("squares", []):
        try:
            square_of, rest = (read_polynomial(one[k], renamed) for k in ("square", "rest"))
        except KeyError:
            continue
        for factor in (1, -1):
            if p_add(p_mul(p_mul(square_of, square_of), rest), p, -factor) == {}:
                s = rest_sign(rest)
                if s:
                    s = {"+": "0+", "-": "0-"}.get(s, s)
                    return s if factor == 1 else flipped[s]
    return rest_sign(p)


def sum_of_squares(algebra, form, proof, renamed):
    """form = sum of g m'Qm, with every g at least zero on the box and no Q with a negative eigenvalue."""
    variables = [renamed[v] for v in proof["variables"]]
    moved, unit_box = form, {}
    shift = len(algebra.ranges)
    for i, v in enumerate(variables):
        lo, hi = algebra.sides[v]
        line = p_add(p_number((lo + hi) / 2), p_variable(shift + i), (hi - lo) / 2)
        moved, unit_box[i] = p_with(moved, v, line), (Fraction(-1), Fraction(1))
    names = {i: shift + i for i in range(len(variables))}
    total: dict[Any, Any] = {}
    for term in proof["terms"]:
        weight = read_polynomial(term["weight"], {i: i for i in names})
        if p_sign(weight, unit_box) not in ("+", "0+"):
            return False
        basis = [read_polynomial(b, names) for b in term["basis"]]
        matrix = [[Fraction(0)] * len(basis) for _ in basis]
        entries = iter(term["matrix"])
        for i in range(len(basis)):
            for j in range(i, len(basis)):
                matrix[i][j] = matrix[j][i] = Fraction(next(entries))
        inner: dict[Any, Any] = {}
        for i, row in enumerate(matrix):
            for j, c in enumerate(row):
                if c:
                    inner = p_add(inner, p_mul(basis[i], basis[j]), c)
        total = p_add(total, p_mul(inner, read_polynomial(term["weight"], names)))
        if not no_negative_eigenvalue(matrix):
            return False
    return p_add(total, moved, -1) == {}


def no_negative_eigenvalue(q):
    q = [list(row) for row in q]
    for k in range(len(q)):
        if q[k][k] < 0 or (q[k][k] == 0 and any(q[k][k + 1 :])):
            return False
        for i in range(k + 1, len(q)) if q[k][k] else ():
            factor = q[i][k] / q[k][k]
            q[i] = [a - factor * b for a, b in zip(q[i], q[k])]
    return True


def by_the_end(model, rule, goal, region, help_, algebra, gap):
    """Where the difference only rises or only falls with an input, one end of it decides."""
    denied, op = goal[:2]
    for i, x in enumerate(region.ranges):
        if x[0] == x[1]:
            continue
        s = algebra.sign(algebra.slope(gap, i)[0])
        if s is None:
            continue
        rises = s in ("+", "0+", "0")
        for truth in (True, False):
            upper = ((op in ("<", "<=")) != denied) == truth
            upper = upper == rises
            end = x[1] if upper else x[0]
            if isinstance(end, Far):
                continue
            face = goal
            if truth and s in ("+", "-") and region.left_out[i][1 if upper else 0] and op[0] in "<>":
                # A strict inequality may become an equality at an end that is left out.
                face = (denied, op[0] if denied else op[0] + "=", *goal[2:])
            if by_formula(model, rule, face, region.face(i, end), help_) is truth:
                return truth
    return None


def not_negative(model, rule, goal, region):
    """A goal as a polynomial in the inputs that is at least zero, or with True more than zero."""
    denied, op = goal[:2]
    if op[0] not in "<>":
        return None
    algebra = Algebra(region)
    run = Run(model, algebra)
    try:
        run.steps(model["body"], rule)
        p = algebra.reduced(run.gap(goal)[0])
    except (Unknown, Fork):
        return None
    if any(v >= len(region.ranges) for v in p_variables(p)):
        return None
    up, strict = (op[0] == ">") != denied, (len(op) == 1) != denied
    return p if up else p_add({}, p, -1), strict


def given_the_others(model, rule, goals, region, help_):
    """One goal holds wherever the others do not. That they do not is written into the inputs."""
    ways = [12]

    def written_in(goal, others, region):
        if not others:
            ways[0] -= 1
            try:
                return ways[0] >= 0 and by_formula(model, rule, goal, region, help_) is True
            except Unknown:
                return False
        form = not_negative(model, rule, others[0], region)
        if form:
            p, strict = p_add({}, form[0], -1), not form[1]
            linear = [there for i in p_variables(p) if (there := region.given(p, strict, i))]
            # `x^2 + y^2 <= 4` cannot be written into an input. It is known all the same.
            for there in linear or [region.knowing(p, strict)]:
                if written_in(goal, others[1:], there):
                    return True
        return written_in(goal, others[1:], region)

    return any(written_in(goal, goals[:i] + goals[i + 1 :], region) for i, goal in enumerate(goals))


# How often a box may be cut again when these bounds are wider than the prover's.
MOST_CUTS = 5


def settled(model, rule, box, help_, ways):
    """Whether the rule holds on the box (True), is broken on all of it (False), or neither is seen (None)."""
    goals = goals_of(model, rule)
    left_out, own = ends_of(model, goals, box)
    verdicts = [None] * len(goals)

    def together():
        if True in verdicts:
            return True
        # At an end that a comparison of the rule leaves out the rule holds.
        return False if set(verdicts) == {False} and not own else None

    for way in ways:
        for i, goal in enumerate(goals):
            if verdicts[i] is not None:
                continue
            try:
                if way is by_formula:
                    verdicts[i] = way(model, rule, goal, Region.of_box(box, left_out), help_)
                else:
                    verdicts[i] = way(model, rule, goal, box, left_out)
            except Unknown:
                continue
        if together() is not None:
            return together()
    open_ = [goal for goal, verdict in zip(goals, verdicts) if verdict is None]
    if by_formula in ways and len(open_) > 1:
        if given_the_others(model, rule, open_, Region.of_box(box, left_out), help_):
            return True
    return None


def cut_in_two(x):
    """Where a range is cut. One without an end is cut at 0, at 1 and then at 16 times as much."""
    lo, hi = x
    if lo is NEAR and hi is FAR:
        return 0
    if hi is FAR:
        return max(ONE, 16 * lo)
    return -max(ONE, -16 * hi) if lo is NEAR else (lo + hi) >> 1


def shown(model, rule, box, claim, help_, cuts=MOST_CUTS):
    """Whether the rule holds (or is broken) for every input of the box, as claimed."""
    # The cheap ways first. Formulas are the last resort unless the certificate says that they are needed.
    formula = [by_formula] if help_.get("by") == "formula" else []
    verdict = settled(model, rule, box, help_, [by_bounds, by_slopes, *formula])
    if verdict is not None:
        return verdict is claim
    widths = [x[1] - x[0] for x in box]
    whole = any(row[1] and w for row, w in zip(model["inputs"], widths))
    if cuts and max(widths, default=0) and not whole:
        i = widths.index(max(widths))
        m = cut_in_two(box[i])
        if all(shown(model, rule, [*box[:i], part, *box[i + 1 :]], claim, {}, cuts - 1)
               for part in ((box[i][0], m), (m, box[i][1]))):
            return True
    if cuts == MOST_CUTS and help_.get("by") != "formula":
        return settled(model, rule, box, help_, [by_formula]) is claim
    return False


# ------------------------------------------------------------------------------------------------- induction


def names_in(e):
    if isinstance(e, (tuple, list)):
        if len(e) == 2 and e[0] == "name":
            return {e[1]}
        return set().union(*map(names_in, e)) if e else set()
    return set()


def for_every_number(model, rule, box, data):
    """A rule about a loop, for every number of rounds from `from` on, and so also for those of the domain."""
    i, start = data["input"], Fraction(data["from"])
    name, whole = model["inputs"][i][:2]
    if not whole or Fraction(box[i][0], ONE) < start or start < 0:
        raise Refused("the induction does not begin where the domain does")
    body = model["body"]
    loops = [k for k, line in enumerate(body) if line[0] == "loop" and name in names_in(line[1])]
    if len(loops) != 1 or body[loops[0]][1] != ("name", name):
        raise Refused("the loop does not run as often as the input says")
    at, inner = loops[0], body[loops[0]][2]
    if sum(line[0] in RULES for line in body[:at]) > rule:
        raise Refused("the rule stands before the loop")

    def written(lines):
        return {n for line in lines for n in (written(line[2]) if line[0] == "loop" else
                                              {line[1]} if line[0] == "advance" else set())}

    changed = sorted(written(inner))
    algebra = Collecting(box)
    algebra.instead[i] = None
    run = Run(model, algebra)
    later = []
    for line in body[:at]:
        if line[0] in RULES:
            continue
        run.step(line)
        if line[0] == "let" and isinstance(run.values[line[1]], Missing):
            # It needs the number of rounds. It can wait until after the loop if it does not look at the state.
            if names_in(line[2]) & set(changed):
                raise Refused("a step before the loop cannot wait")
            later.append(line)
    rounds = algebra.unlimited(Fraction(0))
    renamed = {**{j: j for j in range(len(box))}, data["rounds"]: rounds}
    closed = {n: (read_polynomial(p, renamed), p_number(1)) for n, p in data["states"] if n in changed}
    begun = {n: run.values[n] for n in changed}
    before = {n: closed.get(n) or (p_variable(algebra.unlimited(None)), p_number(1)) for n in changed}

    def moved(q, instead):
        return tuple(p_with(p, rounds, instead) for p in q)

    def same(a, b):
        return not algebra.binary("-", a, b)[0]

    run.values.update(before)
    for line in inner:
        run.step(line)
    after = {n: run.values[n] for n in changed}
    if any(isinstance(v, Missing) for v in after.values()):
        raise Refused("a round of the loop cannot be followed")
    more = p_add(p_variable(rounds), p_number(1))
    for n, form in closed.items():
        if not same(moved(form, {}), begun[n]) or not same(moved(form, more), after[n]):
            raise Refused(f"`{n}` is not what the certificate says after every round")

    k = algebra.unlimited(start)

    def gap(state, number):
        run.values.update(state)
        algebra.instead[i] = number
        run.values[name] = algebra.input(i)
        for line in later:
            run.step(line)
        count = sum(line[0] in RULES for line in body[:at])
        line = run.steps(body[at + 1 :], rule - count)
        if line[1] not in ("<", "<=", ">", ">="):
            raise Refused("no difference with a sign")
        p = algebra.reduced(run.gap(line)[0])
        return line[1], p if line[1] in (">", ">=") else p_add({}, p, -1)

    here = {n: moved(q, p_variable(k)) for n, q in before.items()}
    there = {n: moved(q, p_variable(k)) for n, q in after.items()}
    op, now = gap(here, p_variable(k))
    enough = ("+",) if op in ("<", ">") else ("+", "0+", "0")
    if len(closed) == len(changed):
        # The whole state is known, so the rule is about one polynomial.
        if algebra.sign(now) in enough or (op == "<=" and algebra.zero_inside(now) == ({}, None)):
            return
    _, then = gap(there, p_add(p_variable(k), p_number(1)))
    first = [*box[:i], exact(start), *box[i + 1 :]]
    states = [p_variables(before[n][0])[0] for n in changed if n not in closed]
    inside = algebra.zero_inside(now) if op == "<=" else None
    if inside:
        # The rule says that something is nearly zero. It is shown that it is zero.
        (form, tolerance), next_ = inside, algebra.zero_inside(then)
        if next_ and next_[1] in (tolerance, None):
            for s in states:
                if not p_solved(form, s, {}) or p_with(next_[0], s, p_solved(form, s, {})):
                    if next_[0]:
                        continue
                begin = Algebra(first)
                run_ = Run(model, begin)
                line = run_.steps(body, rule)
                if run_.gap(line)[0] == p_number(-tolerance):
                    return
        raise Refused("one round more is not shown")
    assumed = algebra.unlimited(Fraction(0))
    for s in states:
        state = p_solved(now, s, p_variable(assumed))
        if state is None:
            continue
        step = p_with(then, s, state)
        if set(p_variables(step)) & set(states) or algebra.sign(step) not in enough:
            continue
        if shown(model, rule, first, True, {}):
            return
    raise Refused("one round more is not shown")


def p_solved(p, variable, value):
    """The variable from p = value, where p is a number times it plus something without it."""
    high = [c for m, c in p.items() if m == ((variable, 1),)]
    if not high or any(dict(m).get(variable) for m in p if m != ((variable, 1),)):
        return None
    rest = {m: c for m, c in p.items() if m != ((variable, 1),)}
    return p_add({}, p_add(value, rest, -1), 1 / high[0])


class Collecting(Algebra):
    """Formulas in which an absolute value without a known sign is a variable of its own."""

    def __init__(self, box):
        super().__init__(box)
        self.absolute = {}

    def call(self, name, a):
        if name == "abs" and self.sign(a[0][0]) is None:
            if set(a[0][1]) != {()}:
                raise Unknown("an absolute value of a quotient")
            which = self.unlimited(Fraction(0))
            self.absolute[which] = self.reduced(a[0][0])
            return (p_variable(which), p_number(1))
        return super().call(name, a)

    def zero_inside(self, p):
        """For p = tolerance - |u|: u and the tolerance. For p = tolerance alone: zero."""
        variables = p_variables(p)
        tolerance = p.get((), Fraction(0))
        if not variables:
            return ({}, None) if tolerance >= 0 else None
        only = variables[0]
        if len(variables) == 1 and only in self.absolute and p.get(((only, 1),)) == -1 and len(p) <= 2 and tolerance >= 0:
            return self.absolute[only], tolerance
        return None


# ------------------------------------------------------------------------------------------------- equations


def read_later(name, lines):
    return any(name in names_in(line) for line in lines)


def looking(model, rule, box):
    """The difference of the two sides of an equation over a box of inputs and a stretch of the unknown: plainly,
    and with the mean value theorem and the ends at which it only rises or falls."""

    def residual(box, x):
        a = Bounds([*box, x], len(box) + 1)
        run = Run(model, a)
        line = run.steps(model["body"], rule)
        run.values[line[1]] = a.input(len(box))
        return run.evaluate(line[3])

    def tight(x):
        whole = residual(box, x)
        if whole.d is None:
            return whole
        all_of = [*box, x]
        centre = [middle(r) for r in all_of]
        out = residual(centre[:-1], centre[-1]).v
        for r, m, slope in zip(all_of, centre, whole.d):
            out = add(out, mul(slope, sub(r, m)))
        v = meet(whole.v, out)
        for highest in (True, False):
            end = []
            for r, slope in zip(all_of, whole.d):
                at = r[1] if (slope[0] >= 0) == highest else r[0]
                end.append((at, at) if slope[0] >= 0 or slope[1] <= 0 else r)
            w = residual(end[:-1], end[-1]).v
            v = meet(v, (v[0], w[1]) if highest else (w[0], v[1]))
        return Value(v, whole.d)

    return residual, tight


def the_solution(model, rule, box):
    """Bounds of the one solution for every input of the box, and of how it moves with each input. That there is one
    is shown here, from stretches found by cutting the range; then the stretch that holds it is cut down."""
    residual, tight = looking(model, rule, box)
    sign = lambda v: 1 if v[0] > 0 else -1 if v[1] < 0 else 0
    line = Run(model, Bounds(box)).steps(model["body"], rule)
    waiting = [(exact(line[2][0])[0], exact(line[2][1])[1])]
    stretches: list[Any] = []
    runs: list[Any] = []
    looks = 0
    while waiting:
        x = waiting.pop()
        looks += 1
        if looks > 400:
            raise Unknown("the number of solutions is not shown")
        value = residual(box, x)
        kind, s = "apart", sign(value.v)
        if not s and value.d:
            kind, s = "slope", sign(value.d[-1])
        if not s:
            kind, s = "apart", sign(tight(x).v)
        if not s:
            m = middle(x)[0]
            if not x[0] < m < x[1]:
                raise Unknown("the number of solutions is not shown")
            waiting += [(m, x[1]), (x[0], m)]
            continue
        stretches.append((Fraction(x[1], ONE), kind))
        if runs and runs[-1][:2] == [kind, s]:
            runs[-1][3] = x[1]
        else:
            runs.append([kind, s, *x])
    if solutions(model, rule, box, stretches)[0] != 1:
        raise Unknown("there is not one solution")
    for i, (kind, s, left, right) in enumerate(runs):
        if kind != "slope":
            continue
        # The sign of the difference at the two ends of the stretch.
        before = runs[i - 1][1] if i else sign(tight((left, left)).v)
        after = runs[i + 1][1] if i + 1 < len(runs) else sign(tight((right, right)).v)
        if before * after <= 0:
            break
    else:
        raise Unknown("the stretch of the solution was not found")
    ends = []
    for upper in (False, True):
        a, b = left, right
        for _ in range(60):
            m = middle((a, b))[0]
            if not a < m < b:
                break
            # Where the difference has the sign of the far end, the solution is before; of the near end, after.
            here = sign(tight((m, m)).v)
            if (here == s) if upper else (here != -s):
                b = m
            else:
                a = m
        ends.append(b if upper else a)
    x = (ends[0], ends[1])
    slopes = residual(box, x).d
    if slopes is None or not sign(slopes[-1]):
        return x, None
    divide = Bounds(box)
    own = Value(slopes[-1], [])
    return x, [neg(divide.binary("/", Value(moved, []), own).v) for moved in slopes[:-1]]


def sides_of(b):
    return [(exact(lo)[0], exact(hi)[1]) for lo, hi in b]


def residuals(model, rule, box, at):
    """The differences of the sides of several equations over a box of inputs and a box of the unknowns."""
    both = [*box, *at]
    run = Run(model, Bounds(both, len(both)))
    line = run.steps(model["body"], rule)
    for k, (name, _) in enumerate(line[1]):
        run.values[name] = run.a.input(len(box) + k)
    return [run.evaluate(e) for e in line[2]]


def near_inverse(matrix):
    """The inverse of a small matrix in binary64, by elimination with pivots. It only has to be near."""
    n = len(matrix)
    rows = [[*row, *(float(i == j) for j in range(n))] for i, row in enumerate(matrix)]
    for column in range(n):
        best = max(range(column, n), key=lambda r: abs(rows[r][column]))
        if not abs(rows[best][column]) > 1e-300:
            return None
        rows[column], rows[best] = rows[best], rows[column]
        pivot = rows[column][column]
        rows[column] = [v / pivot for v in rows[column]]
        for r in range(n):
            if r != column:
                factor = rows[r][column]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[column])]
    out = [row[n:] for row in rows]
    return out if all(math.isfinite(v) for row in out for v in row) else None


def in_binary64(bounds):
    return middle(bounds)[0] / ONE


def krawczyk(model, rule, box, x):
    """K(X) = m - Y f(m) + (I - Y F'(X)) (X - m), which holds every solution in X (Krawczyk, 1969). Inside X it
    shows that there is one (Brouwer) and no second (Moore, 1977)."""
    n = len(x)
    centre = [middle(v) for v in x]
    there = residuals(model, rule, box, centre)
    across = residuals(model, rule, box, x)
    if any(f.d is None for f in across):
        return None
    slopes = [f.d[len(box) :] for f in across]
    y = near_inverse([[in_binary64(v) for v in row] for row in slopes])
    if y is None:
        return None
    image = []
    for i in range(n):
        value = centre[i]
        for k in range(n):
            value = sub(value, mul(exact(y[i][k]), there[k].v))
        for j in range(n):
            factor = UNIT if i == j else ZERO
            for k in range(n):
                factor = sub(factor, mul(exact(y[i][k]), slopes[k][j]))
            value = add(value, mul(factor, sub(x[j], centre[j])))
        image.append(value)
    return image


def overlap(a, b):
    return all(p[0] <= q[1] and q[0] <= p[1] for p, q in zip(a, b))


def within(a, b):
    return all(p[0] >= q[0] and p[1] <= q[1] for p, q in zip(a, b))


def range_of(model, rule, box):
    line = Run(model, Bounds(box)).steps(model["body"], rule)
    return [(exact(ends[0])[0], exact(ends[1])[1]) for _, ends in line[1]], line[3]


def counted_in_boxes(model, rule, box, shut):
    """The solutions of several equations for every input of the box, from boxes that are said to have one each:
    that is verified, and that the rest of the range has none. Returned are the range, an enclosure of each
    solution in it, and how many there are said to be."""
    span, wanted = range_of(model, rule, box)
    roots: list[Any] = []
    for i, around in enumerate(shut):
        if len(around) != len(span) or any(lo >= hi for lo, hi in around):
            raise Refused("a box of the wrong shape")
        if any(overlap(around, other) for other in shut[:i]):
            raise Refused("two boxes of solutions meet")
        image = krawczyk(model, rule, box, around)
        if image is None or not all(k[0] > x[0] and k[1] < x[1] for k, x in zip(image, around)):
            raise Refused("a box is not shown to have one solution")
        x = image
        for _ in range(12):
            image = krawczyk(model, rule, box, x)
            if image is None:
                break
            x = [meet(a, b) for a, b in zip(x, image)]
        if within(x, span):
            roots.append(x)
        elif overlap(x, span):
            raise Refused("a solution may be at a side of the range")
    sign = lambda v: 1 if v[0] > 0 else -1 if v[1] < 0 else 0
    waiting, looks = [span], 0
    while waiting:
        piece = waiting.pop()
        if any(within(piece, b) for b in shut):
            continue
        looks += 1
        if looks > 2000:
            raise Unknown("the rest of the range is not shown to be without a solution")
        if any(sign(f.v) for f in residuals(model, rule, box, piece)):
            continue
        image = krawczyk(model, rule, box, piece)
        if image is not None and any(k[1] < x[0] or k[0] > x[1] for k, x in zip(image, piece)):
            continue
        shares = [Fraction(x[1] - x[0], whole[1] - whole[0]) for x, whole in zip(piece, span)]
        widest = max(range(len(piece)), key=lambda j: shares[j])
        lo, hi = piece[widest]
        cut = middle(piece[widest])[0]
        if shares[widest] <= Fraction(1, 10**7) or not lo < cut < hi:
            raise Unknown("the rest of the range is not shown to be without a solution")
        for half in ((lo, cut), (cut, hi)):
            waiting.append([*piece[:widest], half, *piece[widest + 1 :]])
    return span, roots, wanted


def newton_places(model, rule, box, span):
    """Where Newton's method settles from a grid of starts, for the inputs in the middle. It is only a guess: what is
    found is verified afterwards."""
    centre = [middle(r) for r in box]
    widths = [(hi - lo) / ONE for lo, hi in span]
    along = 5 if len(span) < 3 else 3
    out: list[list[float]] = []
    for start in range(along ** len(span)):
        x = [lo / ONE + ((start // along**j) % along + 0.5) / along * widths[j] for j, (lo, _) in enumerate(span)]
        for _ in range(40):
            try:
                found = residuals(model, rule, centre, [exact(v) for v in x])
            except Refused:
                break
            if any(f.d is None for f in found):
                break
            y = near_inverse([[in_binary64(v) for v in f.d[len(box) :]] for f in found])
            if y is None:
                break
            steps = [sum(a * in_binary64(f.v) for a, f in zip(row, found)) for row in y]
            low = [lo / ONE - 0.1 * w for (lo, _), w in zip(span, widths)]
            high = [hi / ONE + 0.1 * w for (_, hi), w in zip(span, widths)]
            after = [min(max(v - by, a), b) for v, by, a, b in zip(x, steps, low, high)]
            arrived = all(abs(a - b) <= 1e-10 * w for a, b, w in zip(after, x, widths))
            x = after
            if arrived:
                if not any(all(abs(a - b) <= 1e-6 * w for a, b, w in zip(x, other, widths)) for other in out):
                    out.append(x)
                break
    return out


def boxes_around(model, rule, box, span, places):
    """A box around each place that has exactly one solution, apart from the ones before it."""
    widths = [(hi - lo) / ONE for lo, hi in span]
    shut: list[Any] = []
    for place in places:
        if any(all(r[0] <= exact(v)[0] <= r[1] for r, v in zip(b, place)) for b in shut):
            continue
        for half in (0.2, 0.08, 0.03, 1e-2, 3e-3, 1e-3, 1e-4, 1e-6, 1e-8):
            around = [(exact(v - half * w)[0], exact(v + half * w)[1]) for v, w in zip(place, widths)]
            if any(overlap(around, other) for other in shut):
                continue
            try:
                image = krawczyk(model, rule, box, around)
            except Refused:
                continue
            if image is not None and all(k[0] > x[0] and k[1] < x[1] for k, x in zip(image, around)):
                shut.append(around)
                break
        else:
            raise Unknown("no box is shown to have exactly one solution")
    return shut


def the_system(model, rule, box):
    """Bounds of the one solution of several equations for every input of the box, and of how it moves with each
    input. The places of the box before are tried first."""
    span, _ = range_of(model, rule, box)
    remembered = model.setdefault("places", {})
    roots = None
    if rule in remembered:
        try:
            roots = counted_in_boxes(model, rule, box, boxes_around(model, rule, box, span, remembered[rule]))[1]
        except Refused:
            roots = None
    if roots is None:
        places = newton_places(model, rule, box, span)
        roots = counted_in_boxes(model, rule, box, boxes_around(model, rule, box, span, places))[1]
        remembered[rule] = places
    if len(roots) != 1:
        raise Unknown("there is not one solution")
    root = roots[0]
    found = residuals(model, rule, box, root)
    if any(f.d is None for f in found):
        return root, None
    first = len(box)
    own = [f.d[first:] for f in found]
    whole = by_cofactors(own)
    if whole[0] <= 0 <= whole[1]:
        return root, None
    divide = Bounds(box)
    moves: list[list[Any]] = [[] for _ in root]
    for i in range(first):
        for column, row in enumerate(moves):
            replaced = [[neg(f.d[i]) if j == column else v for j, v in enumerate(line)] for line, f in zip(own, found)]
            row.append(divide.binary("/", Value(by_cofactors(replaced), []), Value(whole, [])).v)
    return root, moves


def by_cofactors(rows):
    """The determinant of at most three rows of bounds."""
    if len(rows) == 1:
        return rows[0][0]
    total = ZERO
    for column, first in enumerate(rows[0]):
        minor = by_cofactors([[v for j, v in enumerate(row) if j != column] for row in rows[1:]])
        term = mul(first, minor)
        total = sub(total, term) if column % 2 else add(total, term)
    return total


def solutions(model, rule, box, stretches):
    """The number of solutions of an equation for every input of the box, from stretches that cover its range: on
    each the two sides are never equal, or their difference has a slope that is never zero."""

    residual, tight = looking(model, rule, box)

    sign = lambda v: 1 if v[0] > 0 else -1 if v[1] < 0 else 0
    line = Run(model, Bounds(box)).steps(model["body"], rule)
    place = exact(line[2][0])
    runs: list[Any] = []
    for hi, kind in stretches:
        x = (place[0], exact(hi)[1])
        place = exact(hi)
        value = tight(x) if kind == "apart" else residual(box, x)
        s = sign(value.v) if kind == "apart" else sign(value.d[-1]) if value.d else 0
        if s == 0 or x[0] >= x[1]:
            raise Refused(f"nothing is known between {float(Fraction(x[0], ONE))} and {hi}")
        if runs and runs[-1][:2] == [kind, s]:
            runs[-1][3] = x[1]
        else:
            runs.append([kind, s, *x])
    if place != exact(line[2][1]):
        raise Refused("the stretches do not cover the range")
    total = 0
    for i, (kind, slope, lo, hi) in enumerate(runs):
        if kind == "apart":
            continue
        ends = []
        for other, end in ((runs[i - 1] if i else None, lo), (runs[i + 1] if i + 1 < len(runs) else None, hi)):
            if other is not None and other[0] == "slope":
                raise Refused("two slopes meet")
            ends.append(scale(UNIT, other[1]) if other else tight((end, end)).v)
        low, high = ends if slope > 0 else reversed(ends)
        if low[1] <= 0 <= high[0]:
            total += 1
        elif low[0] <= 0 <= high[1]:
            raise Refused("whether a solution lies at the end is open")
    return total, line[4]


# ------------------------------------------------------------------------------------ differential equations

ORDER = 16


class Coefficients:
    """A quantity along a solution, as the coefficients of its Taylor series in time, found when they are needed."""

    def __init__(self, find):
        self.find, self.found = find, []

    def __getitem__(self, k):
        while len(self.found) <= k:
            self.found.append(self.find(len(self.found)))
        return self.found[k]


class Series:
    """Arithmetic with such quantities (Moore, 1966). `a` is the arithmetic of the coefficients."""

    def __init__(self, a):
        self.a = a

    def constant(self, value):
        zero = self.a.number(0)
        return Coefficients(lambda k: value if k == 0 else zero)

    def number(self, v):
        return self.constant(self.a.number(v))

    def minus(self, x):
        return Coefficients(lambda k: self.a.minus(x[k]))

    def total(self, parts):
        return functools.reduce(lambda p, q: self.a.binary("+", p, q), parts)

    def product(self, x, y, k, first=0):
        return self.total([self.a.binary("*", x[i], y[k - i]) for i in range(first, k + 1)])

    def part(self, value, n, k):
        """value n / k"""
        return self.a.binary("*", value, self.a.number(Fraction(n, k)))

    def chain(self, x, y, k):
        """The coefficient of a function whose derivative is x' y."""
        return self.total([self.part(self.a.binary("*", x[i], y[k - i]), i, k) for i in range(1, k + 1)])

    def binary(self, op, x, y):
        a = self.a
        if op in "+-":
            return Coefficients(lambda k: a.binary(op, x[k], y[k]))
        if op == "*":
            return Coefficients(lambda k: self.product(x, y, k))
        if op == "/":

            def find(k):
                top = x[k]
                if k:
                    top = a.binary("-", top, self.total([a.binary("*", out[i], y[k - i]) for i in range(k)]))
                return a.binary("/", top, y[0])

            out = Coefficients(find)
            return out
        n = a.known(y[0]) if op == "^" else None
        if n is None or any(size(y[k].v) for k in (1, 2)):
            raise Unknown("an operation that is not followed in a differential equation")
        if n.denominator == 1 and 1 <= n <= 8:
            return functools.reduce(lambda p, _: self.binary("*", p, x), range(int(n) - 1), x)

        def power(k):
            # p' x = n x' p
            if k == 0:
                return a.power(x[0], y[0])
            parts = [self.part(a.binary("*", x[i], out[k - i]), (n + 1) * i - k, 1) for i in range(1, k + 1)]
            return a.binary("/", self.part(self.total(parts), 1, k), x[0])

        out = Coefficients(power)
        return out

    def call(self, name, args):
        a, x = self.a, args[0]
        pairs = {"sin": ("cos", 1), "cos": ("sin", -1), "sinh": ("cosh", 1), "cosh": ("sinh", 1)}
        if name == "pow":
            return self.binary("^", *args)
        if name == "exp":
            out: Any = Coefficients(lambda k: self.chain(x, out, k) if k else a.call("exp", [x[0]]))
            return out
        if name in pairs:
            other, sign = pairs[name]
            back = pairs[other][1]
            signed = lambda v, s: v if s == 1 else a.minus(v)
            second: Any
            out = Coefficients(lambda k: signed(self.chain(x, second, k), sign) if k else a.call(name, [x[0]]))
            second = Coefficients(lambda k: signed(self.chain(x, out, k), back) if k else a.call(other, [x[0]]))
            return out
        if name in ("tan", "tanh"):
            s, c = ("sin", "cos") if name == "tan" else ("sinh", "cosh")
            return self.binary("/", self.call(s, args), self.call(c, args))
        if name in ("ln", "sqrt"):

            def find(k):
                if k == 0:
                    if x[0].v[0] <= 0:
                        raise Unknown("a function at the end of where it exists")
                    return a.call(name, [x[0]])
                if name == "ln":
                    parts = [self.part(a.binary("*", out[i], x[k - i]), i, k) for i in range(1, k)]
                    return a.binary("/", self.total([x[k], *map(a.minus, parts)]), x[0])
                parts = [a.binary("*", out[i], out[k - i]) for i in range(1, k)]
                return a.binary("/", self.total([x[k], *map(a.minus, parts)]), self.part(out[0], 2, 1))

            out = Coefficients(find)
            return out
        raise Unknown(f"`{name}` is not followed in a differential equation")


def picard(step, start):
    """A box that `step`, one step of Picard's iteration, maps into itself. Then a solution exists, it is the only one,
    and it stays inside (the theorem of Picard and Lindelof)."""

    def wider(p, q):
        low, high = hull(p, q)
        room = (high - low) // 8 + (1 << 40)
        return (low - room, high + room)

    guess = step(start)
    for _ in range(5):
        guess = {n: Value(wider(v.v, start[n].v), [wider(p, q) for p, q in zip(v.d, start[n].d)])
                 for n, v in guess.items()}
        after = step(guess)
        if all(q[0] <= p[0] and p[1] <= q[1]
               for n in start for p, q in ((after[n].v, guess[n].v), *zip(after[n].d, guess[n].d))):
            return after
        guess = after
    raise Unknown("no box that the solution stays in")


def followed(a, rates, duration, given):
    """Every state at the end of the flow. Time runs from 0 to 1, and every rate is multiplied by the duration."""
    names = [row[1] for row in rates if row[0] == "rate"]

    def coefficients(states):
        """The Taylor series of the solution from these states."""
        series = Series(a)
        run = Run.__new__(Run)
        run.a = series
        run.values = {n: series.constant(v) for n, v in given.items()}
        length = duration
        # The coefficient number k + 1 of a state is that number k of its rate, divided by k + 1.
        for n in names:
            run.values[n] = Coefficients(
                lambda k, n=n: states[n] if k == 0
                else series.part(a.binary("*", found[n][k - 1], length), 1, k))
        found: dict[str, Any] = {}
        out = {n: run.values[n] for n in names}
        for word, n, e in rates:
            if word == "let":
                run.values[n] = run.evaluate(e)
            else:
                found[n] = run.evaluate(e)
        return out

    def moved(value, by):
        """value + by, with the slopes."""
        d = None if value.d is None or by.d is None else [add(p, q) for p, q in zip(value.d, by.d)]
        return Value(add(value.v, by.v), d)

    def scaled(value, h):
        return Value(mul(value.v, h), None if value.d is None else [mul(s, h) for s in value.d])

    def stays(states, h):
        """A box that no solution leaves until h."""
        time = (0, h[1])

        def step(box):
            series = coefficients(box)
            return {n: moved(states[n], scaled(series[n][1], time)) for n in names}

        return picard(step, states)

    states = {n: given[n] for n in names}
    if any(v.d is None for v in (*states.values(), duration)):
        raise Unknown("a differential equation from a start without slopes")
    now, h, steps = Fraction(0), Fraction(1, 16), 0
    path: list[Any] = []
    guide = a.guides[len(a.paths)] if len(a.paths) < len(a.guides) else None
    a.paths.append(path)

    def beside(n, value):
        """The mean value theorem along the path from the middle of the box."""
        if guide is None or value.d is None:
            return value
        start, series, rest = next(step[:3] for step in guide if step[0] <= now <= step[3])
        time = now - start
        out = hull(ZERO, rest[n])
        for k in range(ORDER):
            out = add(out, mul(series[n][k], exact(time**k)))
        for x, slope in zip(a.box, value.d):
            out = add(out, mul(slope, sub(x, middle(x))))
        return Value(meet(value.v, out), value.d)

    while now < 1:
        steps += 1
        if steps > 3000 or h < Fraction(1, 1 << 24):
            raise Unknown("a solution that cannot be followed to the end")
        h = min(h, 1 - now)
        length = exact(h)
        try:
            box = stays(states, length)
            last = coefficients(box)
            power = exact(h**ORDER)
            # Lagrange's remainder: the coefficient number ORDER, somewhere in the box, times h^ORDER.
            rest = {n: scaled(last[n][ORDER], power) for n in names}
        except Unknown:
            h /= 2
            continue
        allowed = [(size(v), (ONE >> 90) + ((s[1] - s[0]) >> 9))
                   for n in names for v, s in zip((rest[n].v, *rest[n].d), (states[n].v, *states[n].d))]
        excess = max(float(Fraction(v, most)) for v, most in allowed)
        change = 0.8 * max(excess, 1e-30) ** (-1 / ORDER)
        if excess > 1:
            h *= Fraction(min(max(change, 0.1), 0.8)).limit_denominator(64)
            continue
        series = coefficients(states)
        out = {}
        for n in names:
            total = rest[n]
            for k in range(ORDER):
                total = moved(total, scaled(series[n][k], exact(h**k)))
            out[n] = total
        path.append((now, {n: [series[n][k].v for k in range(ORDER)] for n in names}, {n: rest[n].v for n in names}, now + h))
        now += h
        states = {n: beside(n, out[n]) for n in names}
        h *= Fraction(min(max(change, 0.8), 2.0)).limit_denominator(64)
    return [states[n] for n in names]


# ------------------------------------------------------------------------------------------- the certificate


def start_boxes(model):
    """The domain, as one box for each combination of choices."""
    sides = []
    for _, whole, ends, choices in model["inputs"]:
        if choices is None:
            lo, hi = ends
            if whole:
                lo, hi = (math.ceil(lo) if math.isfinite(lo) else lo), (math.floor(hi) if math.isfinite(hi) else hi)
            sides.append([(exact(lo)[0], exact(hi)[1])])
        else:
            sides.append([exact(math.trunc(v) if whole else v) for v in choices])
    return [list(box) for box in itertools.product(*sides)]


def walk(model, node, box):
    """The leaves of a tree of cuts, each with its box and its share of the whole. That they cover the box needs no
    check: a cut has two parts, and what each part is follows from the cut."""
    waiting = [(node, box, Fraction(1))]
    while waiting:
        node, box, share = waiting.pop()
        if "cut" not in node:
            yield node, box, share
            continue
        (i, at), parts = node["cut"], node["parts"]
        lo, hi = box[i]
        cut = exact(at)
        if cut[0] != cut[1] or not lo <= cut[0] <= hi or isinstance(cut[0], Far) or len(parts) != 2:
            raise Refused("a cut outside its box")
        counted = 0
        if model["inputs"][i][1]:
            if Fraction(at).denominator != 1 or cut[0] == hi:
                raise Refused("whole numbers are not cut there")
            counted = ONE
        # Of a range without an end each part is said to be a half.
        endless_ = isinstance(lo, Far) or isinstance(hi, Far) or hi - lo + counted == 0
        left = Fraction(1, 2) if endless_ else Fraction(cut[0] - lo + counted, hi - lo + counted)
        waiting.append((parts[1], [*box[:i], (cut[0] + counted, hi), *box[i + 1 :]], share * (1 - left)))
        waiting.append((parts[0], [*box[:i], (lo, cut[0]), *box[i + 1 :]], share * left))


def shown_number(v):
    return ("-" if v is NEAR else "") + "inf" if isinstance(v, Far) else str(float(Fraction(v, ONE)))


def counted_there(model, rule, box, claim, leaf):
    """A claim about the number of solutions of an equation."""
    outside = []
    for goal in goals_of(model, rule):
        try:
            outside.append(by_bounds(model, rule, goal, box, None))
        except Unknown:
            outside.append(None)
    if True in outside:
        return claim is True
    several = [line for line in model["body"] if line[0] in RULES][rule][0] == "system"
    shows = "boxes" if several else "stretches"
    if shows not in leaf or (claim is False and None in outside):
        return False
    if several:
        _, roots, wanted = counted_in_boxes(model, rule, box, [sides_of(b) for b in leaf["boxes"]])
        found = len(roots)
    else:
        found, wanted = solutions(model, rule, box, leaf["stretches"])
    return (found == wanted) is claim


def check(certificate, say=print):
    """Whether everything in the certificate is shown."""
    if certificate.get("schema") != "aporia.certificate/1" or certificate.get("reading") != "real":
        raise ValueError("this is no certificate that this program knows")
    model = Reader(certificate["model"]).models()
    rules = [line for line in model["body"] if line[0] in RULES]
    starts = start_boxes(model)
    sound = True
    seen = [entry["rule"] for entry in certificate["rules"]]
    if seen != list(range(len(rules))):
        say("not every rule of the model is in the certificate")
        sound = False
    for entry in certificate["rules"]:
        rule = entry["rule"]
        done = {True: Fraction(0), False: Fraction(0), None: Fraction(0)}
        leaves, wrong = 0, None
        try:
            if "induction" in entry:
                for box in starts:
                    for_every_number(model, rule, box, entry["induction"])
                done[True] = Fraction(1)
            else:
                if len(entry["starts"]) != len(starts):
                    raise Refused("a part of the domain is missing")
                for node, whole in zip(entry["starts"], starts):
                    for leaf, box, share in walk(model, node, whole):
                        claim = leaf["holds"]
                        leaves += 1
                        done[claim] += share / len(starts)
                        if claim is None:
                            continue
                        if rules[rule][0] in ("solve", "system"):
                            right = counted_there(model, rule, box, claim, leaf)
                        else:
                            right = shown(model, rule, box, claim, leaf)
                        if not right:
                            place = ", ".join(f"{row[0]} in [{shown_number(x[0])}, {shown_number(x[1])}]"
                                              for row, x in zip(model["inputs"], box))
                            raise Refused(f"not shown that it {'holds' if claim else 'is broken'} for {place}")
        except Refused as reason:
            wrong = str(reason) or "not shown"
        name = entry.get("name", f"number {rule + 1}")
        if wrong:
            sound = False
            say(f"rule   {name}\n  REFUSED  {wrong}")
            continue
        parts = "by induction, for every whole number" if "induction" in entry else f"in {leaves} parts"
        if done[True] == 1:
            say(f"rule   {name}\n  SHOWN    for every input, {parts}")
        else:
            numbers = ", ".join(f"{word} for {float(100 * done[k]):.4f}%" for k, word in
                                ((True, "holds"), (False, "is broken"), (None, "not claimed")) if done[k])
            say(f"rule   {name}\n  SHOWN    {numbers}, {parts}")
    return sound


def main(words):
    if not 1 <= len(words) <= 2 or words[0].startswith("-"):
        print(__doc__.strip().split("\n\n")[1])
        return 2
    try:
        with open(words[0], encoding="utf-8") as file:
            certificate = json.load(file)
        if len(words) == 2:
            with open(words[1], encoding="utf-8") as file:
                # What the model uses is behind it, and part of the certificate.
                text, proven = (x.replace("\r\n", "\n") for x in (file.read(), certificate["model"]))
                more = proven[len(text):]
                if not proven.startswith(text) or (more and not more.startswith("\n# ")):
                    print(f"REFUSED  the certificate is about another text than {words[1]}")
                    return 1
                for line in re.findall(r"^# (\w+ is from .*)$", more, re.M):
                    print(f"uses   {line}, with the text in the certificate")
        sound = check(certificate)
    except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError) as error:
        print(f"cannot be read: {type(error).__name__}: {error}")
        return 2
    print("\naccepted" if sound else "\nREFUSED")
    return 0 if sound else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
