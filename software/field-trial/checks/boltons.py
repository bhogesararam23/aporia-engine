"""Three functions of boltons, one per case. usage: python3 -I boltons.py PROJECT isoparse|xfrange|indexedset"""

import json
import sys
from datetime import datetime
from itertools import islice

sys.path.insert(0, sys.argv[1])
from boltons.iterutils import xfrange  # noqa: E402
from boltons.setutils import IndexedSet  # noqa: E402
from boltons.timeutils import isoparse  # noqa: E402

cases = 0
wrong = []


def expect(name, wanted, call):
    global cases
    cases += 1
    try:
        got = call()
    except Exception as error:  # an exception is a wrong answer
        got = error
    if type(got) is not type(wanted) or got != wanted:
        wrong.append(name)


def check_isoparse():
    for digits in ["1", "5", "05", "50", "851", "007", "0001", "1234", "12345", "123456", "000001", "999999"]:
        text = f"2020-01-02T03:04:05.{digits}"
        moment = datetime(2020, 1, 2, 3, 4, 5, int(digits.ljust(6, "0")))
        expect(text, moment, lambda: isoparse(text))
    for moment in [datetime(1970, 1, 1), datetime(2024, 2, 29, 23, 59, 59), datetime(2021, 12, 31, 0, 0, 0, 7)]:
        expect(moment.isoformat(), moment, lambda: isoparse(moment.isoformat()))
        expect(str(moment), moment, lambda: isoparse(str(moment)))
    expect("date only", datetime(2020, 1, 2), lambda: isoparse("2020-01-02"))


def check_xfrange():
    # Never more than 50 values: a range that does not end is one of the wrong answers.
    def listed(*arguments):
        return list(islice(xfrange(*arguments), 50))

    # Steps that binary floating point holds exactly, so that the last value is not a matter of rounding.
    for start in [-3, 0, 5, 100.5]:
        for step in [1, 0.25, 1.25, 2, -1, -0.25, -1.25, -2]:
            for count in [1, 2, 7]:
                stop = start + step * count
                wanted = [float(start + step * i) for i in range(count)]
                expect(f"{start} {stop} {step}", wanted, lambda: listed(start, stop, step))
    expect("stop only", [0.0, 1.0, 2.0], lambda: listed(3))
    expect("wrong way", [], lambda: listed(5, 0))
    expect("wrong way down", [], lambda: listed(0, 5, -1))
    expect("a generator", True, lambda: next(iter(xfrange(0, 1e12))) == 0.0)

    def zero():
        try:
            listed(1, 2, 0)
        except ValueError:
            return "refused"
        return "accepted"

    expect("step zero", "refused", zero)


def check_indexedset():
    def updated(*others, start=(1,)):
        result = IndexedSet(start)
        result.update(*others)
        return list(result)

    for name, wanted, others in [
        ("two lists", [1, 2, 3, 4], ([2, 3], [4])),
        ("three", [1, 2, 3, 4], ([2], [3], [4])),
        ("tuples", [1, 2, 3], ((2,), (3,))),
        ("strings", [1, "a", "b", "c"], ("ab", "c")),
        ("overlap", [1, 2, 3], ([1, 2], [2, 3])),
        ("one empty", [1, 2], ([], [2])),
        ("a set and a list", [1, 5, 6], ({5}, [6])),
        ("generators", [1, 0, 2], ((i for i in [0]), (i for i in [2]))),
        ("one list", [1, 2, 3], ([2, 3],)),
        ("one set", [1, 9], ({9},)),
        ("one string", [1, "a", "b"], ("ab",)),
        ("nothing", [1], ()),
        ("one IndexedSet", [1, 7, 8], (IndexedSet([7, 8]),)),
    ]:
        expect(name, wanted, lambda: updated(*others))
    expect("union", [1, 2, 3], lambda: list(IndexedSet([1]).union([2], [3])))
    expect("index after", 3, lambda: (lambda s: (s.update([2, 3]), s[2])[1])(IndexedSet([1])))


{"isoparse": check_isoparse, "xfrange": check_xfrange, "indexedset": check_indexedset}[sys.argv[2]]()
print(json.dumps({"cases": cases, "wrong": wrong}))
