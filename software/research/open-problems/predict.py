#!/usr/bin/env python3
"""Write predictions.md from the draw and from what was decided before anything was tried."""
import json

# Why a finite computation of APORIA's cannot touch a statement. Judged from the statement alone.
REASONS = {
    "objects": "about all sets, graphs, spaces or theories of a kind; the language has no such values",
    "limit": "about a limit, a growth rate or all large numbers; no finite computation says anything about it",
    "analysis": "needs analysis or complex vector spaces that the language does not have",
    "optimum": "asks for a best value over infinitely many arrangements",
    "definition": "rests on a definition that the statement does not give and that was not looked up",
    "size": "needs whole numbers far beyond 2^53",
    "infinite": "says that there are infinitely many; a list of examples does not settle that",
    "enumerate": "needs all expressions of a size, and the language has no lists to keep them in",
}

# number -> (reason,) or ("finite", what could be decided)
EXPECTED = {
    1: ("optimum",), 2: ("optimum",),
    3: ("finite", "a number with that sum of proper divisors, for each odd n from 7 to some bound"),
    4: ("limit",), 5: ("limit",), 6: ("analysis",), 7: ("infinite",), 8: ("objects",), 9: ("analysis",),
    10: ("objects",), 11: ("objects",), 12: ("definition",), 13: ("limit",), 14: ("limit",), 15: ("limit",),
    16: ("finite", "every residue a product of two smaller primes, for each prime p up to some bound"),
    17: ("limit",), 18: ("objects",), 19: ("limit",), 20: ("analysis",), 21: ("limit",), 22: ("analysis",),
    23: ("analysis",), 24: ("objects",), 25: ("enumerate",), 26: ("definition",), 27: ("objects",),
    28: ("definition",),
    29: ("finite", "2N points in an N by N grid with no three in a line, for N up to 16"),
    30: ("objects",), 31: ("objects",), 32: ("size",), 33: ("objects",), 34: ("objects",),
    35: ("finite", "a representation for each n up to some bound and each m"),
    36: ("objects",), 37: ("objects",), 38: ("objects",), 39: ("analysis",), 40: ("limit",), 41: ("objects",),
    42: ("finite", "the van der Waerden numbers W(3, k) for small k, which are known; not k = 22"),
    43: ("definition",), 44: ("objects",),
    45: ("finite", "three consecutive primes in progression, and no longer run with primes this small"),
    46: ("objects",),
    47: ("finite", "no covering by odd moduli that divide a given number, if `decide` can take an `or` over "
                   "many inputs, which it cannot today"),
    48: ("limit",), 49: ("size",), 50: ("analysis",),
}


def main():
    drawn = json.load(open("drawn.json", encoding="utf-8"))["problems"]
    assert sorted(EXPECTED) == [p["number"] for p in drawn]
    finite = sum(1 for v in EXPECTED.values() if v[0] == "finite")
    print("# Predictions, written before anything was tried\n")
    print("The agent that predicts and attempts is Claude, working in the session that built the tools. Its prediction:\n")
    print("- **Settled, by proof or by counterexample: none of the 50.**")
    print(f"- **A finite part that APORIA itself can decide: {finite} of the 50.** A finite part is not progress on the")
    print("  problem unless it goes beyond what is known, and none is expected to.\n")
    print("| # | problem | settled? | a finite part, or why none |")
    print("|---|---|---|---|")
    for p in drawn:
        v = EXPECTED[p["number"]]
        text = f"**finite part:** {v[1]}" if v[0] == "finite" else REASONS[v[0]]
        print(f"| {p['number']} | [{p['name']}]({p['url']}) | no | {text} |")


if __name__ == "__main__":
    main()
