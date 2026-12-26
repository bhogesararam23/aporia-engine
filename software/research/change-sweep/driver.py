#!/usr/bin/env python3
"""The same question as `sweep.py`, asked of the program that the agent really uses (`try_inputs.py`).

The two were written apart and make inputs differently. Each function goes into a file of its own, right and with
its defect, and the agent's driver is started on both with the first documented example.

    python3 driver.py humanevalpack-python.json > results/driver.json

It runs the data set's code in processes with limits and without a sandbox: read the data first.
"""

import ast
import concurrent.futures
import json
import os
import resource
import subprocess
import sys
import tempfile

DRIVER = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../crates/aporia-agent/src/tools/try_inputs.py")


def first_example(row):
    """The arguments of the first call in the documented examples, if they are literals."""
    try:
        tests = ast.parse(row["example_test"])
    except IndentationError:  # so it is in the data
        return None
    for node in ast.walk(tests):
        named = node.func.id if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) else None
        if named in ("candidate", row["entry_point"]):
            try:
                [ast.literal_eval(a) for a in node.args]
            except ValueError:
                continue
            return ", ".join(ast.unparse(a) for a in node.args)
    return None


def limited():
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))


def answers(row, solution, example):
    with tempfile.TemporaryDirectory() as place:
        with open(os.path.join(place, "task.py"), "w", encoding="utf-8") as file:
            file.write(row["import"] + "\n" + row["prompt"] + row[solution])
        order = {"file": "task.py", "function": row["entry_point"], "examples": [example], "inputs": 1000, "seconds": 10,
                 "seed": row["task_id"]}
        done = subprocess.run([sys.executable, "-c", open(DRIVER, encoding="utf-8").read(), json.dumps(order)], cwd=place,
                              capture_output=True, text=True, timeout=60, preexec_fn=limited, check=False,
                              env={"PATH": os.environ["PATH"], "PYTHONHASHSEED": "0"})
    lines = [json.loads(line) for line in done.stdout.splitlines()]
    return {line["i"]: line for line in lines if "i" in line and line.get("steady")}


def task(row):
    example = first_example(row)
    if example is None:
        return {"task": row["task_id"], "example": False}
    try:
        right, wrong = (answers(row, s, example) for s in ("canonical_solution", "buggy_solution"))
    except (subprocess.TimeoutExpired, ValueError) as error:
        return {"task": row["task_id"], "example": True, "failed": type(error).__name__}
    both = sorted(set(right) & set(wrong))
    differ = [i for i in both if any(right[i].get(k) != wrong[i].get(k) for k in "raot")]
    return {"task": row["task_id"], "example": True, "compared": len(both), "differ": len(differ),
            "shown by the example": 0 in differ}


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as data:
        rows = json.load(data)
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        found = list(pool.map(task, rows))
    good = [f for f in found if "compared" in f]
    silent = [f for f in good if not f["shown by the example"]]
    head = {"defects": len(found), "without an example": sum(not f["example"] for f in found),
            "failed": sum("failed" in f for f in found), "shown by the first example": len(good) - len(silent),
            "not shown by it": len(silent), "of those shown by the inputs": sum(f["differ"] > 0 for f in silent),
            "never shown": {f["task"]: f["compared"] for f in silent if not f["differ"]}}
    print(json.dumps(head, indent=1)[:-2] + ',\n "tasks": [\n' + ",\n".join("  " + json.dumps(f) for f in found) + "\n ]\n}")
