#!/usr/bin/env python3
"""Several attempts disagree. How many questions of the form "what should f(x) give?" find the wanted one?

Attempts are the right function, the one with the planted defect, and small changes of the right one, up to
eight that differ from each other on the made inputs. Each of them is taken as the wanted one in turn. A question
removes every attempt that answers it differently.

    any      an input on which the attempts that are left do not agree
    best     the input that leaves fewest on average

    python3 question.py [SEED] > results/question-seed-0.json
"""

import ast
import statistics
import sys

import common
from common import answer, defects

INPUTS = 200
ATTEMPTS = 8


def asked(answers, wanted, choose):
    left, count = list(range(len(answers))), 0
    while True:
        useful = [i for i in range(len(answers[0])) if len({answers[a][i] for a in left}) > 1]
        if not useful:
            return count
        i = choose(left, useful)
        left = [a for a in left if answers[a][i] == answers[wanted][i]]
        count += 1


def child(row, rng):
    examples = common.documented(row)
    if not examples:
        return {}
    inputs = defects.made_from(examples, rng)[:INPUTS]
    source = common.text(row, "canonical_solution")
    codes = [compile(common.text(row, name), name, "exec") for name in ("canonical_solution", "buggy_solution")]
    spots = list(defects.places(ast.parse(source)))
    rng.shuffle(spots)
    answers = []
    for make in [lambda c=c: c for c in codes] + [lambda s=s: defects.mutated(source, s) for s in spots]:
        if len(answers) == ATTEMPTS:
            break
        try:
            _, function = common.load(row, make())
        except Exception:  # does not load
            continue
        row_of = []
        for x in inputs:
            row_of.append(answer(function, x)[1])
            if row_of.count(None) > 5:
                break
        if len(row_of) == len(inputs) and row_of not in answers:
            answers.append(row_of)
    if len(answers) < 3 or not inputs:
        return {}

    def anything(left, useful):
        return rng.choice(useful)

    def best(left, useful):
        def remain(i):
            sizes = {}
            for a in left:
                sizes[answers[a][i]] = sizes.get(answers[a][i], 0) + 1
            return sum(n * n for n in sizes.values()), len(repr(inputs[i]))

        return min(useful, key=remain)

    each = range(len(answers))
    return {
        "attempts": len(answers),
        "any": round(statistics.mean(asked(answers, w, anything) for w in each for _ in range(5)), 2),
        "best": round(statistics.mean(asked(answers, w, best) for w in each), 2),
        "one is enough": round(sum(asked(answers, w, best) <= 1 for w in each) / len(answers), 3),
        "one of any kind is enough": round(
            sum(asked(answers, w, anything) <= 1 for w in each for _ in range(5)) / len(answers) / 5, 3
        ),
    }


if __name__ == "__main__":
    if sys.argv[1:] == ["--child"]:
        common.as_child(child)
    else:
        seed = int(sys.argv[1]) if sys.argv[1:] else 0
        found = common.each_in_its_process(__file__, seed)
        good = [r for r in found if "best" in r]
        full = [r for r in good if r["attempts"] == ATTEMPTS]
        head = {"failed": sum("failed" in r for r in found), "functions": len(good), "with eight attempts": len(full)}
        for name in ("any", "best", "one is enough", "one of any kind is enough"):
            head[name] = round(statistics.mean(r[name] for r in full), 3)
        print(common.written({"seed": seed, "summary, for eight attempts": head, "tasks": found}), end="")
