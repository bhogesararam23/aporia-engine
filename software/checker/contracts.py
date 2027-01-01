#!/usr/bin/env python3
"""What the checker's interval arithmetic has to do, as contracts that CrossHair looks for a counterexample to.

usage: crosshair check contracts.py --analysis_kind=PEP316 --per_condition_timeout=30

Each function says: whatever is in the ranges, the exact result of it is in the range that comes out. CrossHair, which is
not ours, looks for numbers for which that fails. It is a search and not a proof. The numbers have 3 binary digits
behind the point here, and 256 in a proof: rounding is where a mistake shows, and with few digits it shows at once.
"""
from fractions import Fraction

import aporia_check as c

c.BITS, c.ONE = 3, 8
UNIT = Fraction(1, 8)
# Small enough for a solver: the ends in eighths, from -64 to 64.
MOST = 512


def ends(a: int, b: int) -> bool:
    return -MOST <= a <= b <= MOST


def sum_is_inside(a: int, b: int, d: int, e: int, x: int, y: int) -> bool:
    """
    pre: ends(a, b) and ends(d, e) and a <= x <= b and d <= y <= e
    post: __return__
    """
    low, high = c.add((a, b), (d, e))
    return low <= x + y <= high


def difference_is_inside(a: int, b: int, d: int, e: int, x: int, y: int) -> bool:
    """
    pre: ends(a, b) and ends(d, e) and a <= x <= b and d <= y <= e
    post: __return__
    """
    low, high = c.sub((a, b), (d, e))
    return low <= x - y <= high


def product_is_inside(a: int, b: int, d: int, e: int, x: int, y: int) -> bool:
    """
    pre: ends(a, b) and ends(d, e) and a <= x <= b and d <= y <= e
    post: __return__
    """
    low, high = c.mul((a, b), (d, e))
    return Fraction(low) * UNIT <= Fraction(x * y) * UNIT * UNIT <= Fraction(high) * UNIT


def square_is_inside(a: int, b: int, x: int) -> bool:
    """
    pre: ends(a, b) and a <= x <= b
    post: __return__
    """
    low, high = c.square((a, b))
    return Fraction(low) * UNIT <= Fraction(x * x) * UNIT * UNIT <= Fraction(high) * UNIT


def quotient_is_inside(a: int, b: int, d: int, e: int, x: int, y: int) -> bool:
    """
    pre: ends(a, b) and ends(d, e) and (e < 0 or d > 0) and a <= x <= b and d <= y <= e
    post: __return__
    """
    low, high = c.div((a, b), (d, e))
    return Fraction(low) * UNIT <= Fraction(x, y) <= Fraction(high) * UNIT


def root_is_inside(a: int, b: int, x: int) -> bool:
    """
    pre: ends(a, b) and a >= 0 and a <= x <= b
    post: __return__
    """
    low, high = c.root((a, b))
    # Squares of the ends against the number, both in sixty-fourths.
    return low * low <= 8 * x <= high * high


def hull_and_meet_keep_what_is_in_both(a: int, b: int, d: int, e: int, x: int) -> bool:
    """
    pre: ends(a, b) and ends(d, e) and a <= x <= b and d <= x <= e
    post: __return__
    """
    return all(low <= x <= high for low, high in (c.hull((a, b), (d, e)), c.meet((a, b), (d, e))))
