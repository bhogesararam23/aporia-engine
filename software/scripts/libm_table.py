#!/usr/bin/env python3
"""The true values of `exp`, `sin` and the like at many places, calculated by mpmath with 200 binary digits.

usage: libm_table.py [--check]

Writes `crates/aporia-proof/src/machine/table.bin`, which `aporia doctor` compares the C library of the machine at hand
with (#286). With `--check` the file that is there has to be what would be written. Needs mpmath (`pip install mpmath`).

The file is a list of records of 33 bytes: the number of the function, then x, y, and the true value as two numbers whose
sum is the value to about 30 digits, each as the eight bytes of a binary64 number, little-endian. y is 0 for a function
of one argument. The places are random, but always the same, and the hard ones: next to whole numbers of quarter turns,
next to 1, next to the ends of a range, and large.
"""
import math
import pathlib
import random
import struct
import sys

from mpmath import iv, mp, mpf

OUT = pathlib.Path(__file__).resolve().parents[1] / "crates/aporia-proof/src/machine/table.bin"
EACH = 700
DIGITS = 200

# The order is the order of the numbers in the file, and of the list in `machine.rs`.
NAMES = ["exp", "ln", "log2", "log10", "sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "cbrt", "pow"]


def true_value(name, x, y):
    a, b = mpf(x), mpf(y)
    if name == "cbrt":
        return mp.cbrt(a) if a >= 0 else -mp.cbrt(-a)
    if name == "pow":
        return mp.power(a, b)
    if name == "log2":
        return mp.log(a) / mp.log(2)
    if name == "log10":
        return mp.log10(a)
    return getattr(mp, {"ln": "log"}.get(name, name))(a)


def neighbours(rng, around, spread=2000):
    v = around
    towards = math.inf if rng.random() < 0.5 else -math.inf
    for _ in range(rng.randrange(spread)):
        v = math.nextafter(v, towards)
    return v


def positive(rng, lo, hi):
    return (1.0 + rng.random()) * 10.0 ** rng.randint(lo, hi)


def signed(rng, lo, hi):
    v = positive(rng, lo, hi)
    return v if rng.random() < 0.5 else -v


def place(name, rng):
    """One place at which the function is worth trying: (x, y)."""
    kind = rng.randrange(3)
    if name in ("sin", "cos", "tan"):
        if kind == 0:
            return signed(rng, -20, 22), 0.0
        if kind == 1:
            quarters = rng.choice([rng.randrange(1, 100), rng.randrange(1, 2_000_000), 2 ** rng.randrange(1, 60)])
            return neighbours(rng, float(quarters * mp.pi / 2), 4) * rng.choice([1.0, -1.0]), 0.0
        return rng.uniform(-30.0, 30.0), 0.0
    if name == "exp":
        if kind == 0:
            return rng.uniform(-745.0, 709.7), 0.0
        if kind == 1:
            return signed(rng, -30, 0), 0.0
        return neighbours(rng, float(rng.randrange(-1000, 1000) * mp.log(2))), 0.0
    if name in ("ln", "log2", "log10"):
        if kind == 0:
            return positive(rng, -307, 307), 0.0
        if kind == 1:
            return neighbours(rng, 1.0), 0.0
        return rng.uniform(1e-3, 8.0), 0.0
    if name in ("asin", "acos"):
        if kind == 0:
            return rng.uniform(-1.0, 1.0), 0.0
        if kind == 1:
            end = rng.choice([1.0, -1.0, 0.5, -0.5])
            return max(-1.0, min(1.0, neighbours(rng, end))), 0.0
        return signed(rng, -30, -1), 0.0
    if name in ("sinh", "cosh"):
        if kind == 0:
            return rng.uniform(-710.0, 710.0), 0.0
        if kind == 1:
            return signed(rng, -30, 0), 0.0
        return rng.uniform(-22.0, 22.0), 0.0
    if name == "pow":
        if kind == 0:
            return positive(rng, -2, 2), rng.uniform(-20.0, 20.0)
        if kind == 1:
            return neighbours(rng, 1.0), positive(rng, 0, 15)
        return positive(rng, -150, 150), rng.uniform(-2.0, 2.0)
    # atan, tanh, cbrt.
    return (signed(rng, -300, 300), 0.0) if kind == 0 else (rng.uniform(-40.0, 40.0), 0.0)


def split(v):
    """The value as two binary64 numbers, the second the rest of the first."""
    high = float(v)
    return high, float(v - mpf(high))


def table():
    mp.prec = DIGITS
    rng = random.Random(286)
    out = bytearray()
    for number, name in enumerate(NAMES):
        count = 0
        while count < EACH:
            x, y = place(name, rng)
            value = true_value(name, x, y)
            high, low = split(value)
            # Only where the answer is a number of ordinary size: an overflow and a value below the smallest normal one
            # are other matters.
            if not mp.isfinite(value) or not (1e-290 < abs(high) < 1e290):
                continue
            out += struct.pack("<B4d", number, x, y, high, low)
            count += 1
    return bytes(out)


def main(words):
    made = table()
    if words == ["--check"]:
        if OUT.read_bytes() != made:
            print(f"{OUT} is not what this script writes")
            return 1
        print(f"{OUT.name}: {len(made) // 33} places, as written")
        return 0
    if words:
        print(__doc__)
        return 2
    OUT.parent.mkdir(exist_ok=True)
    OUT.write_bytes(made)
    print(f"{OUT}: {len(made) // 33} places")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
