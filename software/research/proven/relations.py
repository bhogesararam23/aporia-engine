#!/usr/bin/env python3
"""What must stay true, although the results may change?

When a change is *meant* to alter results, comparing old and new says little: they differ. What can still be asked is
whether general properties survive: the order of a list does not matter, the result is sorted, a longer list never gives
a smaller number. This is metamorphic testing (Chen and others, 1998) with a fixed list of properties, so no model and
no person has to think of one.

For each of the 164 functions of HumanEvalPack: the properties that the right version has on 200 inputs are noted. Then
other inputs are used, up to 200. How often does the defective version break one of them, and how often the right one?

    python3 relations.py [--seed 0] [--jobs 4] > results/relations-seed-0.json

Each task runs in a process of its own with limits. That is not a sandbox: read the data first.
"""

import argparse
import collections
import concurrent.futures
import contextlib
import copy
import importlib.util
import io
import json
import os
import random
import resource
import signal
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("defects", os.path.join(HERE, "..", "frontier", "defects.py"))
defects = importlib.util.module_from_spec(spec)
spec.loader.exec_module(defects)

LEARN = 200
LEAST = 30  # a property has to be seen this often
NUMBER = (int, float)


def is_number(v):
    return type(v) in NUMBER


def numbers(v):
    return isinstance(v, list) and bool(v) and all(map(is_number, v))


def close(a, b):
    if is_number(a) and is_number(b):
        return abs(a - b) <= 1e-9 * max(1, abs(a), abs(b))
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(close, a, b))
    return repr(a) == repr(b)


def shuffled(v):
    return random.Random(len(v)).sample(v, len(v))


def shifted(result, by):
    return result + by if is_number(result) else [x + by for x in result] if numbers(result) else None


def scaled(result, by):
    return result * by if is_number(result) else [x * by for x in result] if numbers(result) else None


def bag(v):
    return collections.Counter(map(repr, v))


# On one call: the name, and what is asked of the arguments and the result. None: does not apply.
FACTS = {
    "the result is not negative": lambda a, r: r >= 0 if is_number(r) else None,
    "the result is sorted": lambda a, r: r == sorted(r) if numbers(r) else None,
    "the result has no repeats": lambda a, r: max(bag(r).values()) == 1 if isinstance(r, list) and r else None,
    "the result is as long as the argument":
        lambda a, r: len(r) == len(a[0]) if isinstance(r, (list, str)) and type(r) is type(a[0]) else None,
    "the result is not longer than the argument":
        lambda a, r: len(r) <= len(a[0]) if isinstance(r, (list, str)) and type(r) is type(a[0]) else None,
    "the result has only what the argument has":
        lambda a, r: not bag(r) - bag(a[0]) if isinstance(r, (list, str)) and type(r) is type(a[0]) else None,
    "the result is one of the argument's": lambda a, r: r in a[0] if is_number(r) and numbers(a[0]) else None,
    "the result is not above the largest": lambda a, r: r <= max(a[0]) if is_number(r) and numbers(a[0]) else None,
    "the result is not below the smallest": lambda a, r: r >= min(a[0]) if is_number(r) and numbers(a[0]) else None,
    "the result is a whole number": lambda a, r: r == int(r) if is_number(r) and abs(r) < 1e15 else None,
}

# On two calls: the changed first argument (None: does not apply), and what is asked of the two results.
RELATIONS = {
    "the order does not matter": (lambda v: shuffled(v) if isinstance(v, list) else None, close),
    "backwards in, backwards out":
        (lambda v: v[::-1] if isinstance(v, (list, str)) else None,
         lambda r, s: close(r[::-1], s) if isinstance(r, (list, str)) else None),
    "backwards in, the same out": (lambda v: v[::-1] if isinstance(v, (list, str)) else None, close),
    "capitals do not matter": (lambda v: v.swapcase() if isinstance(v, str) else None, close),
    "the sign does not matter":
        (lambda v: -v if is_number(v) else [-x for x in v] if numbers(v) else None, close),
    "one more in, one more out":
        (lambda v: v + 1 if is_number(v) else [x + 1 for x in v] if numbers(v) else None,
         lambda r, s: None if shifted(r, 1) is None else close(shifted(r, 1), s)),
    "twice in, twice out":
        (lambda v: v * 2 if is_number(v) else [x * 2 for x in v] if numbers(v) else None,
         lambda r, s: None if scaled(r, 2) is None else close(scaled(r, 2), s)),
    "more in, not less out":
        (lambda v: v + 1 if is_number(v) else [x + 1 for x in v] if numbers(v) else None,
         lambda r, s: s >= r if is_number(r) and is_number(s) else None),
    "a longer one gives not less":
        (lambda v: v + v[:1] if isinstance(v, (list, str)) and v else None,
         lambda r, s: s >= r if is_number(r) and is_number(s) else None),
    "said twice is the same": (lambda v: v + v if isinstance(v, (list, str)) else None, close),
}


def value_of(function, arguments):
    value, seen = defects.answer(function, arguments)
    return value, seen is not None and not seen.startswith("raises")


def seen_on(function, inputs):
    """For each property how often it held and how often not."""
    out = {name: [0, 0] for name in [*FACTS, *RELATIONS, "a second time changes nothing"]}

    def note(name, held):
        if held is not None:
            out[name][0 if held else 1] += 1

    for arguments in inputs:
        result, fine = value_of(function, arguments)
        if not fine:
            continue
        for name, holds in FACTS.items():
            note(name, holds(arguments, result))
        for name, (changed, holds) in RELATIONS.items():
            other = changed(copy.deepcopy(arguments[0]))
            if other is None or repr(other) == repr(arguments[0]):
                continue
            second, fine = value_of(function, (other, *arguments[1:]))
            if fine:
                note(name, holds(result, second))
        if len(arguments) == 1 and type(result) is type(arguments[0]) and repr(result) != repr(arguments[0]):
            second, fine = value_of(function, (result,))
            if fine:
                note("a second time changes nothing", close(result, second))
    return out


def child(row, seed):
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    resource.setrlimit(resource.RLIMIT_CPU, (60, 60))

    def late(*_):
        raise defects.Late

    signal.signal(signal.SIGALRM, late)
    entry = row["entry_point"]

    def load(solution):
        scope = {"__name__": "task"}
        exec(row["import"] + "\n" + row["prompt"] + row[solution], scope)
        return scope, scope[entry]

    with contextlib.redirect_stdout(io.StringIO()):
        scope, right = load("canonical_solution")
        examples = []

        def recorder(*arguments, **named):
            if not named and arguments:
                examples.append(copy.deepcopy(arguments))
            return right(*arguments, **named)

        scope[entry] = recorder
        with contextlib.suppress(Exception):
            exec(row["example_test"], scope)
        out = {"task": row["task_id"]}
        if not examples:
            return out
        inputs = defects.made_from(examples, random.Random(f"{seed}/{row['task_id']}"))
        learned = seen_on(right, inputs[:LEARN])
        has = [name for name, (yes, no) in learned.items() if yes >= LEAST and not no]
        fresh = inputs[LEARN:2 * LEARN]
        now, bad = seen_on(right, fresh), seen_on(load("buggy_solution")[1], fresh)
        out["has"] = has
        out["right breaks"] = [name for name in has if now[name][1]]
        out["defect breaks"] = [name for name in has if bad[name][1] and name not in out["right breaks"]]
        return out


def run(row, seed):
    try:
        done = subprocess.run([sys.executable, __file__, "--child"], input=json.dumps({"row": row, "seed": seed}),
                              capture_output=True, text=True, timeout=80, check=False)
        return json.loads(done.stdout)
    except (ValueError, subprocess.TimeoutExpired) as error:
        return {"task": row["task_id"], "failed": type(error).__name__}


def main():
    if sys.argv[1:] == ["--child"]:
        json.dump(child(**json.load(sys.stdin)), sys.stdout)
        return
    parser = argparse.ArgumentParser(description=__doc__.split("\n", maxsplit=1)[0])
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--jobs", type=int, default=4)
    given = parser.parse_args()
    with open(os.path.join(defects.SWEEP, "humanevalpack-python.json"), encoding="utf-8") as file:
        tasks = json.load(file)
    with concurrent.futures.ThreadPoolExecutor(given.jobs) as pool:
        rows = list(pool.map(lambda row: run(row, given.seed), tasks))
    known = [r for r in rows if r.get("has")]
    summary = {
        "functions": len(rows), "failed": sum("failed" in r for r in rows), "with a property": len(known),
        "properties each, median": sorted(len(r["has"]) for r in known)[len(known) // 2],
        "defect breaks one": sum(bool(r["defect breaks"]) for r in known),
        "right version breaks one on other inputs": sum(bool(r["right breaks"]) for r in known),
        "properties that caught most": collections.Counter(n for r in known for n in r["defect breaks"]).most_common(6),
    }
    print(json.dumps({"seed": given.seed, "summary": summary})[:-1] + ', "tasks": [\n'
          + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]}")


if __name__ == "__main__":
    main()
