#!/usr/bin/env python3
"""How often would running a changed function on many more inputs show a change that is wrong?

For each defect of HumanEvalPack (Python): the right function is the code before a change, the function
with the defect is the code after it. First the examples from the function's own documentation are run on
both. Then inputs are made from those examples alone, by small mutations, and both are run on each. The
hidden tests of the benchmark are used only to check the data, never to make inputs.

    python3 sweep.py DATA.json [--inputs 1000] [--examples 100] [--seed 0] [--jobs 4] > result.json

DATA.json is the dataset's Python split as a list of rows; `fetch.py` downloads and checks it.
Each task runs in a process of its own with limits on time and memory. That is not a sandbox: read the
data first, or run this in a container.
"""

import argparse
import concurrent.futures
import copy
import hashlib
import json
import random
import subprocess
import sys

BUDGETS = (10, 100, 1000)
CALL_SECONDS = 0.25
TASK_SECONDS = 40
# A task whose functions are slow on the inputs made for it stops here, and what it was not shown stays not shown.
SLOW_CALLS = 20


class TooSlow(BaseException):
    """Not an Exception, so that a task's own `except Exception` cannot take it for a result."""


def mutate_number(value, rng):
    choices = [value + 1, value - 1, -value, 0, value * 2, value + rng.randint(-10, 10), rng.randint(-100, 100)]
    if isinstance(value, float):
        choices += [value + rng.uniform(-1, 1), value / 2, float(round(value)), value + 0.5]
        return float(rng.choice(choices))
    return rng.choice(choices)


def mutate_text(value, rng):
    letters = sorted(set(value)) + list("aZ 0,.")
    place = rng.randint(0, len(value))
    kind = rng.randrange(7)
    if kind == 0:
        return value[:place] + rng.choice(letters) + value[place:]
    if kind == 1:
        return value[:place] + value[place + 1 :]
    if kind == 2:
        return value[:place] + rng.choice(letters) + value[place + 1 :]
    if kind == 3:
        return value + value[:place]
    if kind == 4:
        return value[::-1]
    if kind == 5:
        return value.swapcase()
    return value[:place]


def mutate_items(value, rng):
    items = list(value)
    kind = rng.randrange(7)
    if not items:
        return items
    place = rng.randrange(len(items))
    if kind in (0, 1):
        items[place] = mutate(items[place], rng)
    elif kind == 2:
        del items[place]
    elif kind == 3:
        items.insert(place, copy.deepcopy(rng.choice(items)))
    elif kind == 4:
        rng.shuffle(items)
    elif kind == 5:
        items.append(mutate(rng.choice(items), rng))
    else:
        items = items[:place]
    return items


def mutate(value, rng):
    """A value of the same type, near the one given."""
    if isinstance(value, bool):
        return not value
    if isinstance(value, (int, float)):
        return mutate_number(value, rng)
    if isinstance(value, str):
        return mutate_text(value, rng)
    if isinstance(value, (list, tuple)):
        return type(value)(mutate_items(value, rng))
    if isinstance(value, dict):
        pairs = [(k, mutate(v, rng)) if rng.random() < 0.5 else (mutate(k, rng), v) for k, v in value.items()]
        return dict(pairs[: rng.randint(0, len(pairs))] if rng.random() < 0.3 else pairs)
    return value


def small(value, depth=0):
    """Whether an input is small enough that a slow answer would be the function's fault."""
    if isinstance(value, (int, float)):
        return abs(value) <= 10_000
    if isinstance(value, dict):
        return depth < 5 and len(value) <= 50 and all(small(v, depth + 1) for v in value.items())
    if isinstance(value, (str, list, tuple)):
        return depth < 5 and len(value) <= 200 and (isinstance(value, str) or all(small(v, depth + 1) for v in value))
    return True


def child(row, inputs, seed, known):
    """Everything about one task, in a process of its own."""
    import contextlib
    import io
    import resource
    import signal

    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    resource.setrlimit(resource.RLIMIT_CPU, (TASK_SECONDS, TASK_SECONDS))

    def late(*_):
        raise TooSlow

    signal.signal(signal.SIGALRM, late)

    def load(solution):
        scope = {"__name__": "task"}
        exec(row["import"] + "\n" + row["prompt"] + row[solution], scope)
        return scope, scope[row["entry_point"]]

    def passes(solution, test):
        scope, _ = load(solution)
        signal.setitimer(signal.ITIMER_REAL, 10)
        try:
            exec(row["test_setup"] + "\n" + row[test], scope)
            return True
        except (Exception, TooSlow):
            return False
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)

    def answer(function, arguments):
        """What a caller would see: the result or the kind of error, and the arguments afterwards."""
        mine = copy.deepcopy(arguments)
        random.seed(0)
        signal.setitimer(signal.ITIMER_REAL, CALL_SECONDS)
        try:
            seen = repr(function(*mine))
        except TooSlow:
            return None
        except Exception as error:  # the kind of error is behaviour
            seen = "raises " + type(error).__name__
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        return seen + " | " + repr(mine)

    with contextlib.redirect_stdout(io.StringIO()):
        _, right = load("canonical_solution")
        _, wrong = load("buggy_solution")
        _, again = load("canonical_solution")
        examples = []

        def recorder(*arguments, **named):
            if not named:
                examples.append(copy.deepcopy(arguments))
            return right(*arguments, **named)

        scope, _ = load("canonical_solution")
        scope[row["entry_point"]] = recorder
        with contextlib.suppress(Exception):
            exec(row["example_test"], scope)

        examples = examples[:known]
        rng = random.Random(f"{seed}/{row['task_id']}")
        pool, seen, tried = list(examples), {repr(e) for e in examples}, 0
        made = []
        while examples and len(made) < inputs and tried < inputs * 20:
            tried += 1
            base = rng.choice(examples if rng.random() < 0.5 else pool[-200:])
            fresh = tuple(base)
            for _ in range(rng.randint(1, 3)):
                place = rng.randrange(len(fresh)) if fresh else 0
                fresh = tuple(mutate(v, rng) if i == place else v for i, v in enumerate(fresh))
            if repr(fresh) not in seen and small(fresh):
                seen.add(repr(fresh))
                pool.append(fresh)
                made.append(fresh)

        differ, compared, undecided, unsteady, errors = [], 0, 0, 0, 0
        for number, arguments in enumerate(made, 1):
            before, after = answer(right, arguments), answer(wrong, arguments)
            if before is None or after is None:
                undecided += 1
                if undecided >= SLOW_CALLS:
                    break
                continue
            compared += 1
            unsteady += answer(again, arguments) not in (before, None)
            errors += before.startswith("raises")
            if before != after:
                differ.append((number, before.startswith("raises")))
        shown_by_example = any(
            answer(right, e) != answer(wrong, e) for e in examples
        )
        return {
            "task": row["task_id"],
            "kind": row["bug_type"],
            "data_ok": passes("canonical_solution", "test") and not passes("buggy_solution", "test"),
            "examples": len(examples),
            "shown_by_example": shown_by_example,
            "inputs": len(made),
            "compared": compared,
            "undecided": undecided,
            "right_raises": errors,
            "unsteady": unsteady,
            "different": len(differ),
            "first_different": differ[0][0] if differ else None,
            "first_different_on_an_accepted_input": next((n for n, bad in differ if not bad), None),
        }


def run(row, given):
    order = json.dumps({"row": row, "inputs": given.inputs, "seed": given.seed, "known": given.examples})
    try:
        done = subprocess.run(
            [sys.executable, "-I", __file__, "--child"],
            input=order, capture_output=True, text=True, timeout=TASK_SECONDS + 20, check=False,
        )
        return json.loads(done.stdout)
    except (ValueError, subprocess.TimeoutExpired) as error:
        return {"task": row["task_id"], "failed": type(error).__name__}


def summary(rows):
    good = [r for r in rows if r.get("data_ok")]
    silent = [r for r in good if r["examples"] and not r["shown_by_example"]]

    def within(group, budget, key="first_different"):
        return sum(1 for r in group if r[key] is not None and r[key] <= budget)

    return {
        "defects": len(rows),
        "usable": len(good),
        "no_example_to_start_from": sum(1 for r in good if not r["examples"]),
        "shown_by_the_documented_examples": sum(1 for r in good if r["shown_by_example"]),
        "not_shown_by_the_documented_examples": len(silent),
        "of_those_shown_by_a_sweep": {str(b): within(silent, b) for b in BUDGETS},
        "of_those_shown_on_an_input_the_right_code_accepts": {
            str(b): within(silent, b, "first_different_on_an_accepted_input") for b in BUDGETS
        },
        "never_shown": [r["task"] for r in silent if r["first_different"] is None],
        "tasks_where_the_right_code_differs_from_itself": [r["task"] for r in good if r["unsteady"]],
    }


def written(result):
    """The result as JSON with one task on a line, so that two results can be compared line by line."""
    head = json.dumps({key: value for key, value in result.items() if key != "tasks"}, indent=1)
    tasks = ",\n".join("  " + json.dumps(task) for task in result["tasks"])
    return head[:-2] + ',\n "tasks": [\n' + tasks + "\n ]\n}\n"


def main():
    if sys.argv[1:] == ["--child"]:
        order = json.load(sys.stdin)
        result = child(**order)
        json.dump(result, sys.stdout)
        return
    parser = argparse.ArgumentParser(description=__doc__.split("\n", maxsplit=1)[0])
    parser.add_argument("data")
    parser.add_argument("--inputs", type=int, default=1000)
    parser.add_argument("--examples", type=int, default=100, help="how many of the documented examples are known")
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--jobs", type=int, default=4)
    given = parser.parse_args()
    with open(given.data, "rb") as file:
        raw = file.read()
    tasks = json.loads(raw)
    with concurrent.futures.ThreadPoolExecutor(given.jobs) as pool:
        rows = list(pool.map(lambda row: run(row, given), tasks))
    result = {
        "data_sha256": hashlib.sha256(raw).hexdigest(),
        "python": sys.version.split()[0],
        "inputs": given.inputs,
        "examples": given.examples,
        "seed": given.seed,
        "summary": summary(rows),
        "tasks": rows,
    }
    print(written(result), end="")


if __name__ == "__main__":
    main()
