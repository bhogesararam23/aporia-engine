#!/usr/bin/env python3
"""A repair puts results right and breaks others. How soon does a person who looks at examples see a broken one?

The old function has a planted defect (HumanEvalPack). The new one is the right function with another small
mistake in it. Of the inputs on which old and new differ, some are now right and some are now wrong. A person
is shown differences one after the other. In which order?

    any          in any order
    small        the shortest inputs first
    result       one of each kind of difference first, by what happened to the result (longer, other sign, ...)
    path         one of each kind first, by the lines that ran in the old and in the new function
    both         one of each kind by both of these, and of each kind the shortest input

    python3 kinds.py [SEED] > results/kinds-seed-0.json
"""

import ast
import sys

import common
from common import answer, defects

INPUTS = 600
PER_TASK = 3
SHOWN = (1, 3, 5, 10)


def path(function, arguments, file):
    lines = set()

    def trace(frame, event, _):
        if frame.f_code.co_filename != file:
            return None
        if event == "line":
            lines.add(frame.f_lineno)
        return trace

    sys.settrace(trace)
    try:
        value, seen = answer(function, arguments)
    finally:
        sys.settrace(None)
    return value, seen, frozenset(lines)


def result_kind(before, after, seen_before, seen_after):
    """What happened to the result, in one word or two."""
    if seen_after.startswith("raises") or seen_before.startswith("raises"):
        return seen_before.split(" | ")[0][:30] if seen_before.startswith("raises") else "", seen_after.split(" | ")[0][:30]
    if type(before) is not type(after):
        return type(before).__name__, type(after).__name__
    if isinstance(before, bool):
        return "bool", str(after)
    if isinstance(before, (int, float)):
        return "number", "up" if after > before else "down", (after < 0) != (before < 0)
    if isinstance(before, (str, list, tuple, dict)):
        size = len(after) - len(before)
        return type(before).__name__, "longer" if size > 0 else "shorter" if size < 0 else "same length", not after
    return ("other",)


def one_of_each(items, kind):
    """The largest kind first, one of each, then a second of each, and so on."""
    groups = {}
    for item in items:
        groups.setdefault(kind(item), []).append(item)
    ranked = sorted(groups.values(), key=len, reverse=True)
    return [group[i] for i in range(max(map(len, ranked))) for group in ranked if i < len(group)], len(ranked)


def child(row, rng):
    examples = common.documented(row)
    if not examples:
        return {}
    inputs = defects.made_from(examples, rng)[:INPUTS]
    old_code = compile(common.text(row, "buggy_solution"), "old", "exec")
    _, old = common.load(row, old_code)
    source = common.text(row, "canonical_solution")
    _, right = common.load(row, compile(source, "right", "exec"))
    known = []
    for x in inputs:
        value, seen, lines = path(old, x, "old")
        wanted = answer(right, x)[1]
        if seen is not None and wanted is not None:
            known.append((x, value, seen, lines, wanted))
    spots = list(defects.places(ast.parse(source)))
    rng.shuffle(spots)
    out = []
    for spot in spots:
        if len(out) == PER_TASK:
            break
        try:
            code = compile(ast.unparse(tree_of(source, spot)), "new", "exec")
            _, new = common.load(row, code)
        except Exception:  # does not load
            continue
        differ, slow = [], 0
        for x, value, seen, lines, wanted in known:
            now, seen_now, lines_now = path(new, x, "new")
            if seen_now is None:
                slow += 1
                if slow > 5:
                    break
                continue
            if seen_now != seen:
                kind = result_kind(value, now, seen, seen_now)
                differ.append((len(repr(x)), kind, (lines, lines_now), seen_now != wanted))
        broken = sum(d[3] for d in differ)
        # Something was repaired and something broken, and the broken ones are not the bigger part.
        if slow > 5 or not differ or not broken or broken * 2 > len(differ):
            continue
        rng.shuffle(differ)
        by_result, results = one_of_each(differ, lambda d: d[1])
        by_path, paths = one_of_each(differ, lambda d: d[2])
        short = sorted(differ, key=lambda d: d[0])
        by_both, boths = one_of_each(short, lambda d: (d[1], d[2]))
        orders = {"any": differ, "small": short, "result": by_result, "path": by_path, "both": by_both}
        out.append(
            {
                "differ": len(differ),
                "broken": broken,
                "kinds of result": results,
                "kinds of path": paths,
                "kinds by both": boths,
                "first broken one": {name: 1 + [d[3] for d in order].index(True) for name, order in orders.items()},
            }
        )
    return {"changes": out}


def tree_of(source, spot):
    """The same small change as `defects.mutated`, as a tree with lines of its own."""
    kept = []
    defects.compile = lambda tree, *_: kept.append(tree)  # found before the builtin
    try:
        defects.mutated(source, spot)
    finally:
        del defects.compile
    return kept[0]


def summary(rows):
    changes = [c for r in rows for c in r.get("changes", ())]
    rare = [c for c in changes if c["broken"] * 10 <= c["differ"]]

    def seen(some):
        return {
            name: {
                f"in the first {k}": round(sum(c["first broken one"][name] <= k for c in some) / len(some), 3) for k in SHOWN
            }
            for name in ("any", "small", "result", "path", "both")
        }

    kinds = sorted(c["kinds by both"] for c in changes)
    return {
        "tasks that failed": sum("failed" in r for r in rows),
        "changes": len(changes),
        "a broken one is seen": seen(changes),
        "changes that break at most a tenth of what they alter": len(rare),
        "a broken one is seen there": seen(rare),
        "kinds by both, median and most": [kinds[len(kinds) // 2], kinds[-1]],
    }


if __name__ == "__main__":
    if sys.argv[1:] == ["--child"]:
        common.as_child(child)
    else:
        seed = int(sys.argv[1]) if sys.argv[1:] else 0
        found = common.each_in_its_process(__file__, seed)
        print(common.written({"seed": seed, "summary": summary(found), "tasks": found}), end="")
