#!/usr/bin/env python3
"""Two questions about a changed function, asked of the 164 defects of HumanEvalPack (Python).

1. Can the inputs on which a change alters the result be described by a short rule? Inputs are made as in
   `../change-sweep/sweep.py`. A rule of at most two conditions is chosen on half of them and scored on the
   other half, which it has not seen.
2. Does it help to know how strong the evidence is? The changed function is changed again in small ways
   (mutants). The strength of a set of examples is the share of mutants on which their results differ. The
   question is whether examples that show a planted defect are stronger than examples that do not. How many
   of the function's lines the examples run is measured beside it. Neither number needs to know what is right.

    python3 defects.py [--seed 0] [--jobs 4] > results/defects-seed-0.json

Each task runs in a process of its own with limits. That is not a sandbox: read the data first.
"""

import argparse
import ast
import concurrent.futures
import contextlib
import copy
import hashlib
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
SWEEP = os.path.join(HERE, "..", "change-sweep")
spec = importlib.util.spec_from_file_location("sweep", os.path.join(SWEEP, "sweep.py"))
sweep = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(sweep)

INPUTS = 1000
MUTANTS = 40
LEAST_MUTANTS = 3  # with fewer, a share says nothing
TELLING_APART = 200  # inputs on which a mutant has to differ once, or it is taken for the same function
TASK_SECONDS = 50

COMPARE = {ast.Lt: ast.LtE, ast.LtE: ast.Lt, ast.Gt: ast.GtE, ast.GtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
           ast.In: ast.NotIn, ast.NotIn: ast.In}
ARITHMETIC = {ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add, ast.Div: ast.Mult, ast.FloorDiv: ast.Div,
              ast.Mod: ast.FloorDiv, ast.Pow: ast.Mult}


def places(tree):
    """Every small change that can be made: where, and what."""
    for number, node in enumerate(ast.walk(tree)):
        if isinstance(node, ast.Compare):
            for i, op in enumerate(node.ops):
                if type(op) in COMPARE:
                    yield number, ("compare", i)
        elif isinstance(node, ast.BinOp) and type(node.op) in ARITHMETIC:
            yield number, ("arithmetic", 0)
        elif isinstance(node, ast.BoolOp):
            yield number, ("and-or", 0)
        elif isinstance(node, ast.Constant) and type(node.value) in (int, float):
            yield number, ("constant", 1)
            yield number, ("constant", -1)
        elif isinstance(node, ast.Constant) and isinstance(node.value, bool):
            yield number, ("bool", 0)
        elif isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.Not, ast.USub)):
            yield number, ("unary", 0)
        elif isinstance(node, (ast.If, ast.While, ast.IfExp)):
            yield number, ("negate", 0)


def mutated(source, place):
    tree = ast.parse(source)
    number, (kind, detail) = place
    node = next(n for i, n in enumerate(ast.walk(tree)) if i == number)
    if kind == "compare":
        node.ops[detail] = COMPARE[type(node.ops[detail])]()
    elif kind == "arithmetic":
        node.op = ARITHMETIC[type(node.op)]()
    elif kind == "and-or":
        node.op = ast.Or() if isinstance(node.op, ast.And) else ast.And()
    elif kind == "constant":
        node.value += detail
    elif kind == "bool":
        node.value = not node.value
    elif kind == "unary":
        node.op = ast.UAdd() if isinstance(node.op, ast.USub) else ast.Not()
        if isinstance(node.op, ast.Not):
            node.operand = ast.UnaryOp(ast.Not(), node.operand)
    else:
        node.test = ast.UnaryOp(ast.Not(), node.test)
    return compile(ast.fix_missing_locations(tree), "mutant", "exec")


def number_facts(name, value, out):
    out[name] = value
    if isinstance(value, int):
        out[f"{name} % 2"] = value % 2
    else:
        out[f"{name} is whole"] = int(value == int(value)) if abs(value) < 1e15 else 1


def facts(arguments, before):
    """What can be said about an input in a few words. `before` is what the function returned before the change."""
    out = {}
    numbers = {}
    named = [(f"argument {i + 1}", v) for i, v in enumerate(arguments)] + [("the old result", before)]
    for name, value in named:
        if isinstance(value, bool) or value is None:
            out[f"{name} is {value}"] = 1
        elif isinstance(value, (int, float)):
            number_facts(name, value, out)
            numbers[name] = value
        elif isinstance(value, str):
            out[f"length of {name}"] = len(value)
            out[f"capitals in {name}"] = sum(c.isupper() for c in value)
            out[f"spaces in {name}"] = value.count(" ")
            out[f"digits in {name}"] = sum(c.isdigit() for c in value)
            out[f"distinct letters in {name}"] = len(set(value))
        elif isinstance(value, (list, tuple, dict)):
            out[f"length of {name}"] = len(value)
            items = list(value)
            if items and all(type(x) in (int, float) for x in items):
                out[f"smallest of {name}"], out[f"largest of {name}"] = min(items), max(items)
                out[f"first of {name}"], out[f"last of {name}"] = items[0], items[-1]
                out[f"sum of {name}"] = sum(items)
                out[f"negatives in {name}"] = sum(x < 0 for x in items)
                out[f"{name} is sorted"] = int(items == sorted(items))
            if items:
                out[f"repeats in {name}"] = len(items) - len({repr(x) for x in items})
    for a, b in ((a, b) for a in numbers for b in numbers if a < b):
        out[f"{a} - {b}"] = numbers[a] - numbers[b]
    return out


def conditions(rows):
    for name in sorted({key for row in rows for key in row}):
        values = sorted({row[name] for row in rows if name in row})
        if set(values) <= {0, 1} and (" is " in name or "% 2" in name):
            yield from ((name, "==", value) for value in values)
            continue
        cuts = values if len(values) <= 12 else [values[i * (len(values) - 1) // 11] for i in range(12)]
        for cut in dict.fromkeys(cuts):
            for sign in ("<=", ">", "=="):
                yield name, sign, cut


def holds(condition, row):
    name, sign, cut = condition
    if name not in row:
        return False
    return row[name] <= cut if sign == "<=" else row[name] > cut if sign == ">" else row[name] == cut


def score(chosen, wanted):
    hit = len(chosen & wanted)
    if not hit:
        return 0.0, 0.0, 0.0
    right, found = hit / len(chosen), hit / len(wanted)
    return right, found, 2 * right * found / (right + found)


def rule_for(rows, changed):
    """The rule of at most two conditions that fits best, or the empty rule: everywhere."""
    wanted = {i for i, c in enumerate(changed) if c}
    everything = frozenset(range(len(rows)))
    each = {}
    for condition in conditions(rows):
        where = frozenset(i for i in everything if holds(condition, rows[i]))
        each.setdefault(where, condition)
    best, rule = score(everything, wanted)[2], ()
    ranked = sorted(each.items(), key=lambda item: (-score(item[0], wanted)[2], repr(item[1])))
    for where, condition in ranked[:1]:
        if score(where, wanted)[2] > best + 0.01:
            best, rule = score(where, wanted)[2], (condition,)
    for first, a in ranked[:20]:
        for second, b in ranked[:200]:
            value = score(first & second, wanted)[2]
            if value > best + 0.01:
                best, rule = value, (a, b)
    return rule


def made_from(examples, rng):
    pool, seen, tried, made = list(examples), {repr(e) for e in examples}, 0, []
    while examples and len(made) < INPUTS and tried < INPUTS * 20:
        tried += 1
        base = rng.choice(examples if rng.random() < 0.5 else pool[-200:])
        fresh = tuple(base)
        for _ in range(rng.randint(1, 3)):
            place = rng.randrange(len(fresh)) if fresh else 0
            fresh = tuple(sweep.mutate(v, rng) if i == place else v for i, v in enumerate(fresh))
        if repr(fresh) not in seen and sweep.small(fresh):
            seen.add(repr(fresh))
            pool.append(fresh)
            made.append(fresh)
    return made


class Late(BaseException):
    """Not an Exception, so that a task's own handler cannot take it for a result."""


def answer(function, arguments):
    """The value, and what a caller would see. A call that takes too long is None, None."""
    mine, value = copy.deepcopy(arguments), None
    random.seed(0)
    signal.setitimer(signal.ITIMER_REAL, sweep.CALL_SECONDS)
    try:
        value = function(*mine)
        seen = repr(value)
    except Late:
        return None, None
    except Exception as error:  # the kind of error is behaviour
        seen = "raises " + type(error).__name__
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
    return value, seen + " | " + repr(mine)


def lines_run(function, examples, code):
    """The share of the function's lines that the examples run."""
    wanted, seen = set(), set()
    stack = [c for c in code.co_consts if hasattr(c, "co_lines")]
    stack = [c for c in stack if c.co_name == function.__name__]
    while stack:
        c = stack.pop()
        wanted |= {line for *_, line in c.co_lines() if line and line != c.co_firstlineno}
        stack += [x for x in c.co_consts if hasattr(x, "co_lines")]

    def trace(frame, event, _):
        if frame.f_code.co_filename != "changed":
            return None
        if event == "line":
            seen.add(frame.f_lineno)
        return trace

    for example in examples:
        sys.settrace(trace)
        try:
            answer(function, example)
        finally:
            sys.settrace(None)
    return len(seen & wanted) / len(wanted) if wanted else 1.0


def strength(text, entry, wrong, sets, inputs, rng):
    """For each set of examples: the share of mutants that it tells from the changed function."""
    spots = list(places(ast.parse(text)))
    spots = rng.sample(spots, min(MUTANTS, len(spots)))
    known = {repr(x): answer(wrong, x)[1] for group in sets for x in group}
    some = []
    for x in inputs[:TELLING_APART]:
        seen = answer(wrong, x)[1]
        if seen is None:  # too slow to judge a mutant by; the ones after it would be as well
            break
        some.append((x, seen))
    told, real = [0] * len(sets), 0
    for spot in spots:
        scope = {"__name__": "task"}
        try:
            exec(mutated(text, spot), scope)
        except Exception:  # a mutant that does not load is no mutant
            continue
        mutant = scope[entry]
        noticed = [any(answer(mutant, x)[1] != known[repr(x)] for x in group) for group in sets]
        if any(noticed) or any(answer(mutant, x)[1] != seen for x, seen in some):
            real += 1
            told = [n + hit for n, hit in zip(told, noticed, strict=True)]
    return real, [n / real if real else None for n in told]


def child(row, seed):
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    resource.setrlimit(resource.RLIMIT_CPU, (TASK_SECONDS, TASK_SECONDS))

    def late(*_):
        raise Late

    signal.signal(signal.SIGALRM, late)
    entry = row["entry_point"]

    def text(solution):
        return row["import"] + "\n" + row["prompt"] + row[solution]

    def load(solution):
        scope = {"__name__": "task"}
        code = compile(text(solution), "changed", "exec")
        exec(code, scope)
        return scope, scope[entry], code

    with contextlib.redirect_stdout(io.StringIO()):
        scope, right, _ = load("canonical_solution")
        _, wrong, code = load("buggy_solution")
        examples = []

        def recorder(*arguments, **named):
            if not named:
                examples.append(copy.deepcopy(arguments))
            return right(*arguments, **named)

        scope[entry] = recorder
        with contextlib.suppress(Exception):
            exec(row["example_test"], scope)
        _, right, _ = load("canonical_solution")
        out = {"task": row["task_id"], "examples": len(examples)}
        if not examples:
            return out
        rng = random.Random(f"{seed}/{row['task_id']}")
        inputs = made_from(examples, rng)

        sets = [examples[:1], examples]
        out["shows"] = [any(answer(right, x)[1] != answer(wrong, x)[1] for x in group) for group in sets]
        out["lines"] = [round(lines_run(wrong, group, code), 4) for group in sets]
        real, share = strength(text("buggy_solution"), entry, wrong, sets, inputs, rng)
        out["mutants"], out["strength"] = real, [None if s is None else round(s, 4) for s in share]

        rows, changed, slow = [], [], 0
        for x in inputs:
            (value, before), (_, after) = answer(right, x), answer(wrong, x)
            if before is None or after is None:
                slow += 1
                if slow >= sweep.SLOW_CALLS:
                    break
                continue
            if not before.startswith("raises"):
                rows.append(facts(x, value))
                changed.append(before != after)
        out["inputs"], out["changed"] = len(rows), sum(changed)
        half = list(range(0, len(rows), 2)), list(range(1, len(rows), 2))
        if min(sum(changed[i] for i in part) for part in half) >= 5:
            rule = rule_for([rows[i] for i in half[0]], [changed[i] for i in half[0]])
            unseen = half[1]
            chosen = {i for i in unseen if all(holds(c, rows[i]) for c in rule)}
            wanted = {i for i in unseen if changed[i]}
            right_share, found, _ = score(chosen, wanted)
            out["rule"] = " and ".join(f"{n} {s} {c}" for n, s, c in rule) or "everywhere"
            out["everywhere_right"] = round(len(wanted) / len(unseen), 4)
            out["rule_right"], out["rule_finds"] = round(right_share, 4), round(found, 4)
        return out


def run(row, seed):
    try:
        done = subprocess.run(
            [sys.executable, __file__, "--child"], input=json.dumps({"row": row, "seed": seed}),
            capture_output=True, text=True, timeout=TASK_SECONDS + 20, check=False,
        )
        return json.loads(done.stdout)
    except (ValueError, subprocess.TimeoutExpired) as error:
        return {"task": row["task_id"], "failed": type(error).__name__}


def ranked_right(pairs):
    """How often a set that shows the defect has the higher number than one that does not (ties count half)."""
    yes, no = [v for v, shown in pairs if shown], [v for v, shown in pairs if not shown]
    if not yes or not no:
        return None
    return round(sum((a > b) + 0.5 * (a == b) for a in yes for b in no) / (len(yes) * len(no)), 3)


def summary(rows):
    out = {"tasks": len(rows), "failed": [r["task"] for r in rows if "failed" in r]}
    ruled = [r for r in rows if "rule" in r]
    out["changes_with_enough_changed_inputs"] = len(ruled)
    # A change that alters nearly every result needs no rule. The question is about the others.
    partly = [r for r in ruled if r["everywhere_right"] < 0.9]
    out["alter_nearly_every_result"] = len(ruled) - len(partly)
    out["alter_only_some_results"] = {
        "changes": len(partly),
        **{
            f"rule_right_and_finds_at_least_{at}_on_unseen_inputs": sum(
                r["rule_right"] >= at and r["rule_finds"] >= at for r in partly
            )
            for at in (0.8, 0.9, 0.99)
        },
        "rule_right_at_least_0.9": sum(r["rule_right"] >= 0.9 for r in partly),
    }
    for at, name in enumerate(("first_example", "all_examples")):
        judged = [r for r in rows if r.get("mutants", 0) >= LEAST_MUTANTS]
        bands = {}
        for r in judged:
            s = r["strength"][at]
            band = "below 0.5" if s < 0.5 else "0.5 to 0.8" if s < 0.8 else "0.8 and more"
            bands.setdefault(band, [0, 0])[0 if r["shows"][at] else 1] += 1
        out[name] = {
            "judged": len(judged),
            "show_the_defect": sum(r["shows"][at] for r in judged),
            "ranked_right_by_strength": ranked_right([(r["strength"][at], r["shows"][at]) for r in judged]),
            "ranked_right_by_lines_run": ranked_right([(r["lines"][at], r["shows"][at]) for r in judged]),
            "all_lines_run_and_defect_not_shown": sum(r["lines"][at] == 1 and not r["shows"][at] for r in judged),
            "shown_and_not_shown_by_strength": dict(sorted(bands.items())),
        }
    return out


def main():
    if sys.argv[1:] == ["--child"]:
        json.dump(child(**json.load(sys.stdin)), sys.stdout)
        return
    parser = argparse.ArgumentParser(description=__doc__.split("\n", maxsplit=1)[0])
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--first", type=int, default=None, help="only the first N tasks")
    given = parser.parse_args()
    with open(os.path.join(SWEEP, "humanevalpack-python.json"), "rb") as file:
        raw = file.read()
    tasks = json.loads(raw)[: given.first]
    with concurrent.futures.ThreadPoolExecutor(given.jobs) as pool:
        rows = list(pool.map(lambda row: run(row, given.seed), tasks))
    result = {"data_sha256": hashlib.sha256(raw).hexdigest(), "python": sys.version.split()[0], "seed": given.seed,
              "summary": summary(rows), "tasks": rows}
    print(sweep.written(result), end="")


if __name__ == "__main__":
    main()
