#!/usr/bin/env python3
"""Can a solver say whether a change alters a function, and find an input when it does?

CrossHair (MIT, https://crosshair.readthedocs.io) runs both versions with symbolic values and asks the solver Z3 for an
input on which they differ. It can end in three ways: such an input; "all paths exhausted", which is as near to a proof
as it gets; or nothing found in the time given. It needs types, and most of these functions have none, so the types are
those of the documented examples. A proof holds for the types that were given and for no others.

Each of the 164 right functions of HumanEvalPack is compared with its defective version, and with itself.

    python3 solver.py PATH/TO/crosshair [--seconds 8] [--jobs 4] > results/solver.json

Each comparison runs in a process of its own. That is not a sandbox: read the data first.
"""

import argparse
import concurrent.futures
import contextlib
import copy
import io
import json
import os
import re
import resource
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SWEEP = os.path.join(HERE, "..", "change-sweep")


def kind(values):
    """The type that all of these have, as an annotation, or None."""
    names = {type(v).__name__ for v in values}
    if names == {"int", "float"}:
        # Not "float": a proof for floats says nothing about whole numbers.
        return "Union[int, float]"
    if len(names) != 1:
        return None
    name = names.pop()
    if name in ("int", "float", "str", "bool"):
        return name
    if name == "list":
        inside = [x for v in values for x in v]
        inner = kind(inside) if inside else None
        return f"List[{inner}]" if inner else None
    if name == "dict":
        keys, held = [k for v in values for k in v], [x for v in values for x in v.values()]
        pair = (kind(keys), kind(held)) if keys else (None, None)
        return f"Dict[{pair[0]}, {pair[1]}]" if all(pair) else None
    return None


def types_of(row):
    """The types of the arguments, from the documented examples."""
    calls = []
    scope = {"__name__": "task"}
    exec(row["import"] + "\n" + row["prompt"] + row["canonical_solution"], scope)
    right = scope[row["entry_point"]]

    def recorder(*arguments, **named):
        if not named:
            calls.append(copy.deepcopy(arguments))
        return right(*arguments, **named)

    scope[row["entry_point"]] = recorder
    with contextlib.redirect_stdout(io.StringIO()), contextlib.suppress(Exception):
        exec(row["example_test"], scope)
    if not calls or len({len(c) for c in calls}) != 1:
        return None
    found = [kind(column) for column in zip(*calls, strict=True)]
    return found if all(found) else None


def version(row, solution, types, name):
    """The function with its helpers inside, under `name` and with types."""
    text = row["import"] + "\n" + row["prompt"] + row[solution]
    inner = "\n".join("    " + line for line in text.splitlines())
    arguments = ", ".join(f"a{i}: {t}" for i, t in enumerate(types))
    given = ", ".join(f"a{i}" for i in range(len(types)))
    return f"def {name}({arguments}):\n{inner}\n    return {row['entry_point']}({given})\n"


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (3 << 30, 3 << 30))
    resource.setrlimit(resource.RLIMIT_CPU, (90, 90))


def compare(crosshair, row, types, other, seconds):
    with tempfile.TemporaryDirectory() as box:
        with open(os.path.join(box, "both.py"), "w", encoding="utf-8") as file:
            # `from typing import ...` inside a function is allowed, `import *` is not and does not occur.
            file.write("from typing import *\n\n" + version(row, "canonical_solution", types, "old")
                       + "\n\n" + version(row, other, types, "new"))
        try:
            done = subprocess.run(
                [crosshair, "diffbehavior", "both.old", "both.new", "--per_condition_timeout", str(seconds)],
                cwd=box, capture_output=True, text=True, timeout=seconds * 3 + 20, check=False, preexec_fn=limits,
                env={"PATH": "/usr/bin:/bin", "PYTHONPATH": box, "HOME": box, "PYTHONHASHSEED": "0"},
            )
        except subprocess.TimeoutExpired:
            return "no answer", None
    if done.returncode == 1 and "Given:" in done.stdout:
        given = re.search(r"Given: \((.*)\),", done.stdout)
        return "differs", given.group(1)[:120] if given else None
    if done.returncode == 0 and "All paths exhausted" in done.stdout:
        return "all paths exhausted", None
    if done.returncode == 0:
        return "nothing found", None
    said = (done.stderr or done.stdout).strip().splitlines()
    return "no answer", said[-1][:120] if said else None


def judged(crosshair, row, seconds):
    out = {"task": row["task_id"]}
    out["types"] = types_of(row)
    if out["types"]:
        out["defect"], out["input"] = compare(crosshair, row, out["types"], "buggy_solution", seconds)
        out["itself"], _ = compare(crosshair, row, out["types"], "canonical_solution", seconds)
    return out


def beside_the_sweep(rows):
    """Of the defects that the examples do not show: how many each way shows, for each run of the sweep."""
    differs = {row["task"] for row in rows if row.get("defect") == "differs"}
    out = {}
    for name in sorted(os.listdir(os.path.join(SWEEP, "results"))):
        with open(os.path.join(SWEEP, "results", name), encoding="utf-8") as file:
            tasks = json.load(file)["tasks"]
        # The same defects as in the table of ../change-sweep: with an example, and not shown by it.
        silent = [t for t in tasks if t.get("data_ok") and t.get("examples") and t.get("shown_by_example") is False]
        sweep, solver = {t["task"] for t in silent if t.get("different")}, {t["task"] for t in silent} & differs
        out[name[: -len(".json")]] = {"not shown by the examples": len(silent), "sweep": len(sweep),
                                      "solver": len(solver), "either": len(sweep | solver)}
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n", maxsplit=1)[0])
    parser.add_argument("crosshair")
    parser.add_argument("--seconds", type=int, default=8)
    parser.add_argument("--jobs", type=int, default=4)
    given = parser.parse_args()
    crosshair = os.path.abspath(given.crosshair)
    with open(os.path.join(SWEEP, "humanevalpack-python.json"), encoding="utf-8") as file:
        tasks = json.load(file)
    with concurrent.futures.ThreadPoolExecutor(given.jobs) as pool:
        rows = list(pool.map(lambda row: judged(crosshair, row, given.seconds), tasks))
    count = {"silent": beside_the_sweep(rows)}
    for asked in ("defect", "itself"):
        for row in rows:
            answer = row.get(asked, "no types")
            count.setdefault(asked, {}).setdefault(answer, 0)
            count[asked][answer] += 1
    python = os.path.join(os.path.dirname(crosshair), "python3")
    asked = "import importlib.metadata as m; print(m.version('crosshair-tool'), 'with z3', m.version('z3-solver'))"
    said = subprocess.run([python, "-c", asked], capture_output=True, text=True, check=False)
    print(json.dumps({"seconds": given.seconds, "python": sys.version.split()[0], "crosshair": said.stdout.strip(),
                      "summary": count})[:-1] + ', "tasks": [\n'
          + ",\n".join(" " + json.dumps(row) for row in rows) + "\n]}")


if __name__ == "__main__":
    main()
