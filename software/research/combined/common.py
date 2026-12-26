"""What the scripts here share: the defects and the made inputs of the earlier trials, and limits on each task."""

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
answer = defects.answer


def tasks():
    with open(os.path.join(defects.SWEEP, "humanevalpack-python.json"), encoding="utf-8") as file:
        return json.load(file)


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    resource.setrlimit(resource.RLIMIT_CPU, (defects.TASK_SECONDS, defects.TASK_SECONDS))

    def late(*_):
        raise defects.Late

    signal.signal(signal.SIGALRM, late)


def text(row, solution):
    return row["import"] + "\n" + row["prompt"] + row[solution]


def load(row, code):
    scope = {"__name__": "task"}
    exec(code, scope)
    return scope, scope[row["entry_point"]]


def documented(row):
    """The arguments of the examples in the function's own documentation."""
    scope, right = load(row, compile(text(row, "canonical_solution"), "right", "exec"))
    examples = []

    def recorder(*arguments, **named):
        if not named:
            examples.append(copy.deepcopy(arguments))
        return right(*arguments, **named)

    scope[row["entry_point"]] = recorder
    with contextlib.suppress(Exception):
        exec(row["example_test"], scope)
    return examples


def each_in_its_process(script, seed, jobs=4):
    """`script --child` gets one task and a seed on its input, and prints what it found."""

    def run(row):
        try:
            done = subprocess.run(
                [sys.executable, script, "--child"],
                input=json.dumps({"row": row, "seed": seed}),
                capture_output=True,
                text=True,
                timeout=defects.TASK_SECONDS + 20,
                check=False,
            )
            return {"task": row["task_id"], **json.loads(done.stdout)}
        except (ValueError, subprocess.TimeoutExpired) as error:
            return {"task": row["task_id"], "failed": type(error).__name__}

    with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
        return list(pool.map(run, tasks()))


def as_child(work):
    given = json.load(sys.stdin)
    limits()
    with contextlib.redirect_stdout(io.StringIO()):
        out = work(given["row"], random.Random(f"{given['seed']}/{given['row']['task_id']}"))
    json.dump(out, sys.stdout)


def written(result):
    """One task per line, so that a change in the results can be read."""
    rows = result.pop("tasks")
    head = json.dumps(result, ensure_ascii=False, indent=1)[:-2]
    return head + ',\n "tasks": [\n' + ",\n".join("  " + json.dumps(r, ensure_ascii=False) for r in rows) + "\n ]\n}\n"
