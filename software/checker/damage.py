#!/usr/bin/env python3
"""Damage certificates, so that each claims something that is false, and see whether the checker refuses them.

usage: damage.py FOLDER_OF_CERTIFICATES [HOW_MANY]

A checker that accepts everything would accept every proof of the catalogue. Each damage here is one that makes the
certificate wrong, and not only different: a verdict is turned around, a part of the domain is taken away, a cut is
moved to where the claims beside it no longer hold, the law is changed under its proof, or one of the numbers that
the proof rests on.
"""
import copy
import json
import pathlib
import random
import re
import sys
from fractions import Fraction

import aporia_check


def leaves(node):
    waiting = [node]
    while waiting:
        node = waiting.pop()
        if isinstance(node, dict) and "parts" in node:
            waiting += node["parts"]
        else:
            yield node


def judged(c):
    try:
        return aporia_check.check(c, lambda _: None)
    except (ValueError, KeyError, TypeError, IndexError):
        return False


def turned(c, rng):
    """A verdict says the opposite."""
    all_of = [leaf for r in c["rules"] for s in r.get("starts", []) for leaf in leaves(s) if leaf["holds"] is not None]
    if not all_of:
        return False
    leaf = rng.choice(all_of)
    leaf["holds"] = not leaf["holds"]
    return True


def filled(c, rng):
    """What was left undecided is claimed, first as true and then as false. The checker has more digits and may see
    that one of the two is right, so it is asked for the other as well: both cannot be."""
    open_ = [leaf for r in c["rules"] for s in r.get("starts", []) for leaf in leaves(s) if leaf["holds"] is None]
    if not open_:
        return False
    leaf = rng.choice(open_)
    leaf["holds"] = True
    if judged(c):
        leaf["holds"] = False
    return True


def shortened(c, rng):
    """One of the two parts of a cut is missing."""
    cuts, waiting = [], [s for r in c["rules"] for s in r.get("starts", [])]
    while waiting:
        node = waiting.pop()
        if "parts" in node:
            cuts.append(node)
            waiting += node["parts"]
    if not cuts:
        return False
    rng.choice(cuts)["parts"].pop()
    return True


def without_a_start(c, rng):
    """One of the choices is left out."""
    rules = [r for r in c["rules"] if len(r.get("starts", [])) > 1]
    if not rules:
        return False
    starts = rng.choice(rules)["starts"]
    starts.pop(rng.randrange(len(starts)))
    return True


def without_a_rule(c, rng):
    """A rule of the model is not mentioned."""
    c["rules"].pop(rng.randrange(len(c["rules"])))
    return True


def compared_the_other_way(c, rng):
    """The rule in the text is the opposite of the one that was proven."""
    opposite = {"<=": ">", ">=": "<", "<": ">=", ">": "<="}
    c["model"], n = re.subn(r"(require [^\n]*?)(<=|>=|<|>)", lambda m: m[1] + opposite[m[2]], c["model"], count=1)
    return n == 1


def without_help(c):
    c = copy.deepcopy(c)
    for rule in c["rules"]:
        for start in rule.get("starts", []):
            for leaf in leaves(start):
                leaf.pop("squares", None)
                leaf.pop("sums", None)
    return c


def another_number(c, rng):
    """A number that the proof rests on is changed: in a square, a sum of squares, a closed form or a stretch."""
    places = []

    def collect(x):
        if isinstance(x, dict):
            for key, value in x.items():
                if key in ("square", "rest", "form", "states"):
                    collect_polynomials(value)
                elif key == "matrix":
                    places.extend((value, i) for i in range(len(value)))
                elif key == "stretches":
                    places.append((value, None))
                else:
                    collect(value)
        elif isinstance(x, list):
            for value in x:
                collect(value)

    def collect_polynomials(x):
        if isinstance(x, list):
            if len(x) == 2 and isinstance(x[0], str) and isinstance(x[1], list) and re.fullmatch(r"-?\d+(/\d+)?", x[0]):
                places.append((x, 0))
            else:
                for value in x:
                    collect_polynomials(value)

    collect(c["rules"])
    if not places:
        return False
    holder, at = rng.choice(places)
    if at is None:
        # The end of the range is not covered any more.
        holder.pop()
    else:
        holder[at] = str(Fraction(holder[at]) + 1)
    # Where the checker finds a proof without any help, a wrong one makes nothing wrong.
    return not judged(without_help(c))


def from_later_on(c, rng):
    """The induction is said to begin before the domain, where the rule was not looked at, or beyond its start."""
    rules = [r["induction"] for r in c["rules"] if "induction" in r]
    if not rules:
        return False
    rng.choice(rules)["from"] += 1
    return True


DAMAGES = [turned, filled, shortened, without_a_start, without_a_rule, compared_the_other_way, another_number, from_later_on]


def main(words):
    folder, wanted = pathlib.Path(words[0]), int(words[1]) if len(words) > 1 else 200
    rng = random.Random(241)
    certificates = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(folder.glob("*.json"))]
    # The slow ones say no more about refusing than the others.
    certificates = [c for c in certificates if "flow" not in c["model"]]
    refused, accepted, kinds, damages = 0, [], {}, list(DAMAGES)
    while refused + len(accepted) < wanted:
        damage = damages[(refused + len(accepted)) % len(damages)]
        for c in rng.sample(certificates, len(certificates)):
            c = copy.deepcopy(c)
            if damage(c, rng):
                break
        else:
            # None of these certificates can be damaged like that, and an untouched one says nothing.
            damages.remove(damage)
            continue
        ok = judged(c)
        kinds[damage.__name__] = kinds.get(damage.__name__, 0) + 1
        if ok:
            accepted.append((damage.__name__, re.search(r"model (\w+)", c["model"])[1]))
        else:
            refused += 1
    print(f"{refused} of {refused + len(accepted)} damaged certificates are refused: {kinds}")
    for kind, model in accepted:
        print(f"ACCEPTED  {kind}: {model}")
    return 1 if accepted else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
