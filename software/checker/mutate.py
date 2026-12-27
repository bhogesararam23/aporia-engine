#!/usr/bin/env python3
"""Who checks the checker? Make one small mistake at a time in aporia_check.py, and see whether anything notices.

usage: mutate.py FOLDER_OF_CERTIFICATES [HOW_MANY]

A mistake is an operator exchanged for its neighbour (`<` for `<=`, `+` for `-`, `min` for `max`), or a whole number that
is one larger. It is noticed when a proof that is right is refused, when a damaged one is accepted, or when a test
fails. A mistake that nobody notices is a line that nothing here depends on, or one that a test is missing for: each is
printed with its line. Reading the model has mistakes of its own, and is left out.
"""
import ast
import concurrent.futures
import json
import os
import pathlib
import random
import signal
import sys
import types
import unittest

FOLDER = pathlib.Path(__file__).resolve().parent
SOURCE = FOLDER / "aporia_check.py"
SKIPPED = {"Reader", "Meaning", "Refused", "Unknown", "Nowhere", "spelled", "u_times", "u_power", "u_root", "u_scale",
           "u_factors", "u_table", "main", "replaced", "names_of", "names_in", "number"}
OTHERS = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
          ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add, ast.And: ast.Or, ast.Or: ast.And}
SECONDS = 60


def places(tree):
    """Every spot where a mistake can be made, as a function that makes it and one that says what it was."""
    for top in tree.body:
        if getattr(top, "name", None) in SKIPPED or not isinstance(top, (ast.FunctionDef, ast.ClassDef)):
            continue
        for node in ast.walk(top):
            if isinstance(node, ast.Compare):
                for i, op in enumerate(node.ops):
                    if type(op) in OTHERS:
                        yield node.lineno, node, "ops", i, OTHERS[type(op)]()
            elif isinstance(node, (ast.BinOp, ast.BoolOp)) and type(node.op) in OTHERS:
                yield node.lineno, node, "op", None, OTHERS[type(node.op)]()
            elif isinstance(node, ast.Name) and node.id in ("min", "max"):
                yield node.lineno, node, "id", None, "max" if node.id == "min" else "min"
            elif isinstance(node, ast.Constant) and type(node.value) is int and node.value < 100:
                yield node.lineno, node, "value", None, node.value + 1


def with_mistake(number):
    """The source with the mistake of that number, and what it is."""
    tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
    line, node, field, i, instead = list(places(tree))[number]
    before = ast.unparse(node)
    if i is None:
        setattr(node, field, instead)
    else:
        getattr(node, field)[i] = instead
    return ast.unparse(tree), f"line {line}: {before}  ->  {ast.unparse(node)}"


def noticed(job):
    number, right, wrong = job
    text, what = with_mistake(number)

    def late(*_):
        raise TimeoutError

    signal.signal(signal.SIGALRM, late)
    signal.alarm(SECONDS)
    module = types.ModuleType("aporia_check")
    sys.path.insert(0, str(FOLDER))
    try:
        exec(compile(text, str(SOURCE), "exec"), module.__dict__)
        check = lambda c: module.check(c, lambda _: None)
        if any(not check(c) for c in right):
            return what, "a proof that is right"
        for c in wrong:
            try:
                if check(c):
                    return what, "a damaged proof"
            except (ValueError, KeyError, TypeError, IndexError):
                pass
        module.TEXT_OF_THE_CHECKER = text
        module.__file__ = str(SOURCE)
        sys.modules["aporia_check"] = module
        sys.modules.pop("test_checker", None)
        import test_checker
        tests = unittest.defaultTestLoader.loadTestsFromModule(test_checker)
        out = unittest.TestResult()
        out.failfast = True
        tests.run(out)
        return what, None if out.wasSuccessful() else "a test"
    except BaseException as error:  # A mistake may break anything, and that is noticed too.
        return what, type(error).__name__
    finally:
        signal.alarm(0)


def main(words):
    if not words:
        print(__doc__)
        return 2
    sys.path.insert(0, str(FOLDER))
    import aporia_check
    import copy
    import damage

    paths = sorted(pathlib.Path(words[0]).glob("*.json"), key=lambda p: p.stat().st_size)
    right = [json.loads(p.read_text(encoding="utf-8")) for p in paths]
    rng = random.Random(1)
    wrong = []
    for c in right:
        for harm in damage.DAMAGES:
            worse = copy.deepcopy(c)
            if harm(worse, rng) and not damage.judged(worse):
                wrong.append(worse)
    rng.shuffle(wrong)
    wrong = wrong[:120]
    assert all(aporia_check.check(c, lambda _: None) for c in right)
    every = list(range(len(list(places(ast.parse(SOURCE.read_text(encoding="utf-8")))))))
    many = int(words[1]) if len(words) > 1 else len(every)
    chosen = sorted(rng.sample(every, min(many, len(every))))
    print(f"{len(every)} places, {len(chosen)} tried; {len(right)} proofs that are right and {len(wrong)} damaged ones")
    by, left = {}, []
    with concurrent.futures.ProcessPoolExecutor(os.cpu_count(), max_tasks_per_child=1) as pool:
        for what, who in pool.map(noticed, [(n, right, wrong) for n in chosen]):
            by[who] = by.get(who, 0) + 1
            if who is None:
                left.append(what)
    print("\n".join(left))
    print(f"noticed: {len(chosen) - len(left)} of {len(chosen)}: {({k: v for k, v in by.items() if k})}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
