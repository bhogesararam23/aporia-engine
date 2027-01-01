#!/usr/bin/env python3
"""Who checks the checker? Make one small mistake at a time in aporia_check.py, and see whether anything notices.

usage: mutate.py FOLDER_OF_CERTIFICATES [HOW_MANY] [--report FILE] [--only FILE]

A mistake is an operator exchanged for its neighbour (`<` for `<=`, `+` for `-`, `min` for `max`), or a whole number that
is one larger. It is noticed when a proof that is right is refused, when a damaged one is accepted, or when a test of
test_checker.py fails.

Every mistake is tried, but only against what reaches its line: each proof, damaged proof and test is run once with the
checker as it is, and the lines that it executes are noted. A line that nothing executes needs a test, and a mistake
there is counted as not reached. Reading the model has mistakes of its own, and is left out. With `--only` the mistakes
that a report of an earlier run names are tried again, for example with more certificates.
"""
import ast
import concurrent.futures
import copy
import json
import os
import pathlib
import random
import signal
import sys
import time
import types
import unittest

FOLDER = pathlib.Path(__file__).resolve().parent
SOURCE = FOLDER / "aporia_check.py"
SKIPPED = {"Reader", "Meaning", "Refused", "Unknown", "Nowhere", "spelled", "u_times", "u_power", "u_root", "u_scale",
           "u_factors", "u_table", "main", "replaced", "names_of", "names_in", "number"}
OTHERS = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
          ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add, ast.And: ast.Or, ast.Or: ast.And}
SECONDS = 60
# So many damaged proofs, chosen with a fixed seed.
DAMAGED = 300


def places(tree):
    """Every spot where a mistake can be made: (first line, last line, in a function, node, field, index, instead)."""
    for top in tree.body:
        if getattr(top, "name", None) in SKIPPED or not isinstance(top, (ast.FunctionDef, ast.ClassDef)):
            continue
        # What runs at import is reached by everything, and is not a line of any function.
        inside = set()
        for f in ast.walk(top):
            if isinstance(f, (ast.FunctionDef, ast.Lambda)):
                body = f.body if isinstance(f.body, list) else [f.body]
                for statement in body:
                    inside.update(id(n) for n in ast.walk(statement))
        for node in ast.walk(top):
            if isinstance(node, ast.Compare):
                spots = [("ops", i, OTHERS[type(op)]()) for i, op in enumerate(node.ops) if type(op) in OTHERS]
            elif isinstance(node, (ast.BinOp, ast.BoolOp)) and type(node.op) in OTHERS:
                spots = [("op", None, OTHERS[type(node.op)]())]
            elif isinstance(node, ast.Name) and node.id in ("min", "max"):
                spots = [("id", None, "max" if node.id == "min" else "min")]
            elif isinstance(node, ast.Constant) and type(node.value) is int and node.value < 100:
                spots = [("value", None, node.value + 1)]
            else:
                continue
            for field, i, instead in spots:
                yield node.lineno, node.end_lineno, id(node) in inside, node, field, i, instead


def with_mistake(number):
    """The source with the mistake of that number, and what it is."""
    tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
    line, _, _, node, field, i, instead = list(places(tree))[number]
    before = ast.unparse(node)
    if i is None:
        setattr(node, field, instead)
    else:
        getattr(node, field)[i] = instead
    return ast.unparse(tree), f"line {line}: {before}  ->  {ast.unparse(node)}"


def loaded(text):
    """The checker with the given text, in the place of the module."""
    module = types.ModuleType("aporia_check")
    module.TEXT_OF_THE_CHECKER = text
    module.__file__ = str(SOURCE)
    sys.modules["aporia_check"] = module
    exec(compile(text, str(SOURCE), "exec"), module.__dict__)
    return module


def all_tests():
    """Every test of test_checker.py as (name, run), where run() is False when it fails."""
    sys.modules.pop("test_checker", None)
    import test_checker
    flat = [unittest.defaultTestLoader.loadTestsFromModule(test_checker)]
    while flat:
        suite = flat.pop()
        for t in suite:
            if isinstance(t, unittest.TestSuite):
                flat.append([*t])
            else:
                yield t.id(), t


def passes(test):
    out = unittest.TestResult()
    out.failfast = True
    test.run(out)
    return out.wasSuccessful()


def run(module, item, certificates):
    """Whether the checker says what it should about one proof, damaged proof or test."""
    kind, key = item
    if kind == "test":
        return passes(dict(all_tests())[key])
    right = kind == "right"
    certificate = certificates[kind][key]
    try:
        return module.check(certificate, lambda _: None) is right
    except (ValueError, KeyError, TypeError, IndexError):
        return not right


def noticed(job):
    number, order, certificates = job
    text, what = with_mistake(number)

    def late(*_):
        raise TimeoutError

    signal.signal(signal.SIGALRM, late)
    signal.alarm(SECONDS)
    sys.path.insert(0, str(FOLDER))
    try:
        module = loaded(text)
        tests = dict(all_tests())
        for item in order:
            kind, key = item
            good = passes(tests[key]) if kind == "test" else run(module, item, certificates)
            if not good:
                return what, {"right": "a proof that is right", "wrong": "a damaged proof", "test": "a test"}[kind]
        return what, None
    except BaseException as error:  # A mistake may break anything, and that is noticed too.
        return what, type(error).__name__
    finally:
        signal.alarm(0)


def traced(module, certificates, item, tests):
    """The lines of the checker that one item executes, and how long it takes."""
    mon = sys.monitoring
    seen = set()

    def line(code, number):
        if code.co_filename == str(SOURCE):
            seen.add(number)
        return mon.DISABLE

    mon.restart_events()
    mon.register_callback(mon.COVERAGE_ID, mon.events.LINE, line)
    mon.set_events(mon.COVERAGE_ID, mon.events.LINE)
    start = time.time()
    try:
        kind, key = item
        good = passes(tests[key]) if kind == "test" else run(module, item, certificates)
    finally:
        mon.set_events(mon.COVERAGE_ID, 0)
    return seen, time.time() - start, good


def reaching(certificates):
    """For every line the items that execute it, cheapest first, and every item."""
    text = SOURCE.read_text(encoding="utf-8")
    module = loaded(text)
    tests = dict(all_tests())
    items = [("test", name) for name in tests] + [(kind, i) for kind in ("right", "wrong") for i in range(len(certificates[kind]))]
    sys.monitoring.use_tool_id(sys.monitoring.COVERAGE_ID, "mutate")
    lines, cost, bad = {}, {}, []
    for item in items:
        seen, took, good = traced(module, certificates, item, tests)
        cost[item] = took
        if not good:
            bad.append(item)
        for number in seen:
            lines.setdefault(number, []).append(item)
    sys.monitoring.free_tool_id(sys.monitoring.COVERAGE_ID)
    assert not bad, f"with the checker as it is these do not hold: {bad[:5]}"
    for number in lines:
        lines[number].sort(key=cost.get)
    return lines, sorted(items, key=cost.get)


def certificates_in(folder):
    """The proofs that are right, and damaged ones that are refused."""
    import damage

    paths = sorted(pathlib.Path(folder).glob("*.json"), key=lambda p: (p.stat().st_size, p.name))
    right = [json.loads(p.read_text(encoding="utf-8")) for p in paths]
    rng = random.Random(1)
    wrong = []
    for c in right:
        for harm in damage.DAMAGES:
            worse = copy.deepcopy(c)
            if harm(worse, rng) and not damage.judged(worse):
                wrong.append(worse)
    rng.shuffle(wrong)
    return {"right": right, "wrong": wrong[:DAMAGED]}


def main(words):
    options = {}
    for option in ("--report", "--only"):
        if option in words:
            at = words.index(option)
            options[option] = pathlib.Path(words[at + 1])
            words = words[:at] + words[at + 2:]
    report = options.get("--report")
    if not words:
        print(__doc__)
        return 2
    sys.path.insert(0, str(FOLDER))
    certificates = certificates_in(words[0])
    lines, every_item = reaching(certificates)
    tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
    spots = list(places(tree))
    rng = random.Random(1)
    many = int(words[1]) if len(words) > 1 else len(spots)
    chosen = sorted(rng.sample(range(len(spots)), min(many, len(spots))))
    if "--only" in options:
        wanted = set(options["--only"].read_text(encoding="utf-8").split("\n"))
        with concurrent.futures.ProcessPoolExecutor(os.cpu_count()) as pool:
            chosen = [n for n, (_, what) in zip(chosen, pool.map(with_mistake, chosen, chunksize=20)) if what in wanted]
    jobs, unreached = [], []
    for number in chosen:
        first, last, in_a_function = spots[number][:3]
        if not in_a_function:
            jobs.append((number, every_item, certificates))
            continue
        order = []
        for line in range(first, last + 1):
            order += lines.get(line, [])
        order = list(dict.fromkeys(order))
        if order:
            jobs.append((number, order, certificates))
        else:
            unreached.append(with_mistake(number)[1])
    print(f"{len(spots)} places, {len(chosen)} tried; {len(certificates['right'])} proofs that are right, "
          f"{len(certificates['wrong'])} damaged ones and {sum(k == 'test' for k, _ in every_item)} tests")
    by, left = {}, []
    with concurrent.futures.ProcessPoolExecutor(os.cpu_count(), max_tasks_per_child=1) as pool:
        for what, who in pool.map(noticed, jobs):
            by[who] = by.get(who, 0) + 1
            if who is None:
                left.append(what)
    text = "\n".join(["# reached, and not noticed", *left, "", "# not reached by any proof or test", *unreached])
    if report:
        report.write_text(text + "\n", encoding="utf-8")
    else:
        print(text)
    noticed_of = len(jobs) - len(left)
    print(f"noticed: {noticed_of} of {len(chosen)}; reached and not noticed: {len(left)}; not reached: {len(unreached)}")
    print({k: v for k, v in by.items() if k})
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
