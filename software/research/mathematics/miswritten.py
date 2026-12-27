#!/usr/bin/env python3
"""How often is a law that was written down wrongly noticed, and by what?

Lean checks that a proof proves its statement. It does not check that the statement is the one that was meant. Here
one place of each law in software/domains is changed at a time, as a slip of the pen would: a sign, a product that
becomes a quotient, an exponent, a factor of two, a comparison, one name for another. Then it is asked

  refused    does the model no longer compile, and is it the units that say so?
  noticed    does the proof now give another share than the one known for the law, beyond what is undecided?
  shown      is it only seen by `aporia examine`: that the two sides do not meet any more (or do now), that there is
             room between them everywhere, that an input makes no difference, or that the statement stops being true at
             another place outside its range?
  survived   none of them. Some of these changes mean nothing (x + 0 and x - 0), so this is an upper limit.

usage: miswritten.py [ABOUT-HOW-MANY]      writes miswritten.json beside itself
"""
import collections, concurrent.futures, functools, json, os, pathlib, random, re, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
SOFTWARE = HERE.parents[1]
APORIA = SOFTWARE / "target/release/aporia"
TOKEN = re.compile(r'"[^"]*"|//[^\n]*|[A-Za-z_]\w*|\d[\d.]*(?:e-?\d+)?|<=|>=|\S')


def slips(text):
    """Every text with one place changed, and the kind of the change."""
    start = text.index("{") + 1
    # The domain is not the law: only what is calculated and required is changed.
    lines, at = [], start
    for line in text[start:].splitlines(keepends=True):
        if not line.strip().startswith(("input", "#", "//", "flow", "loop")):
            lines.append((at, line))
        at += len(line)
    names = sorted(set(re.findall(r"^\s*(?:input|let|state|const|solve)\s+(\w+)", text, re.M)))
    for begin, line in lines:
        # In `let x = ...` the name on the left is no place for a slip.
        body = line.index("=") + 1 if re.match(r"\s*(let|state|const|advance|\w+')", line) else 0
        # In `solve x in [a, b] : left = right` the range says where to look.
        if line.strip().startswith("solve"):
            body = line.rindex(" : ") + 3
        found = [m for m in TOKEN.finditer(line)]
        for number, m in enumerate(found):
            if m.start() < body or m.group().startswith(('"', "//")):
                continue
            word, before = m.group(), found[number - 1].group() if number else ""
            after = found[number + 1].group() if number + 1 < len(found) else ""
            options = []
            if word in "+-" and before not in ("(", "=", ",", "^", "[", "", "<=", ">=", "<", ">", "*", "/"):
                options = [("sign", "-" if word == "+" else "+")]
            elif word == "*":
                options = [("product for quotient", "/")]
            elif word == "/":
                options = [("product for quotient", "*")]
            elif before == "^" and word.isdigit():
                options = [("exponent", str(int(word) + 1))]
            elif re.fullmatch(r"\d[\d.]*(e-?\d+)?", word) and before != "[" and float(word) != 0:
                options = [("factor of two", repr(2 * float(word)) if "." in word or "e" in word else str(2 * int(word)))]
            elif word in ("<=", ">=", "<", ">") and "require" in line:
                options = [("comparison", {"<=": ">=", ">=": "<=", "<": ">", ">": "<"}[word])]
            elif word in names and before not in ("let", "state", "advance") and after != "(":
                others = [n for n in names if n != word]
                if others:
                    options = [("another name", random.Random(f"{text[:40]}{begin}{m.start()}").choice(others))]
            for kind, new in options:
                yield kind, text[: begin + m.start()] + new + text[begin + m.end():]


def prove(text, folder, name):
    path = pathlib.Path(folder) / f"{name}.ap"
    path.write_text(text)
    out = subprocess.run([APORIA, "prove", path, "--reading", "real", "--boxes", "2000", "--json"], capture_output=True, text=True, timeout=300)
    if not out.stdout.startswith("{"):
        return None, out.stderr
    rules = json.loads(out.stdout)["rules"]
    exact = [r for r in rules if r["reading"] == "real"]
    return (min(r["holds"] for r in exact), min(1 - r["broken"] for r in exact)), ""


@functools.lru_cache(None)
def outside(path):
    """What `aporia examine` shows and a source would say as well: whether the bound is reached, where the statement
    stops being true, and what it does not depend on."""
    out = subprocess.run([APORIA, "examine", path, "--json"], capture_output=True, text=True, timeout=300)
    seen = []
    for rule in json.loads(out.stdout)["rules"] if out.stdout.startswith("{") else []:
        near = rule["closest"]
        reached = near and near["at_most"] <= 1e-6 * near["farthest"]
        # The command points out a distance of more than a twentieth of the larger side.
        roomy = near and float(near["at_least"]) > 0.05 * max(abs(float(near["left"])), abs(float(near["right"])))
        ends = [(b["input"], b["side"], b["broken_from"]) for b in rule["beyond"]]
        seen.append(((reached, roomy), tuple(rule["without_effect"]), tuple(ends)))
    return seen


def same_outside(a, b):
    if len(a) != len(b):
        return False
    for (reached, unused, ends), (reached_, unused_, ends_) in zip(a, b):
        if reached != reached_ or unused != unused_ or len(ends) != len(ends_):
            return False
        for (*_, x), (*_, y) in zip(ends, ends_):
            if (x is None) != (y is None) or (x is not None and abs(x - y) > 0.01 * max(abs(x), abs(y))):
                return False
    return True


def judge(job):
    law, kind, text, folder, name = job
    share, said = prove(text, folder, name)
    if share is None:
        if "is not defined here" in said:
            return law, kind, None
        about = "units" if re.search(r"dimension| mix(es)? |needs a pure number", said) else "language"
        return law, kind, f"refused: {about}"
    known, near = law["holds"], max(law.get("known_to", 0), 1e-6)
    if not share[0] - near <= known <= share[1] + near:
        return law, kind, "noticed"
    right = SOFTWARE / "domains" / law["field"].lower().replace(" ", "-") / f"{law['id']}.ap"
    changed = pathlib.Path(folder) / f"{name}.ap"
    return law, kind, "survived" if same_outside(outside(right), outside(changed)) else "shown"


def main():
    wanted = int(sys.argv[1]) if len(sys.argv) > 1 else 600
    laws = json.loads((SOFTWARE / "domains/index.json").read_text())["laws"]
    jobs = []
    with tempfile.TemporaryDirectory() as folder:
        for law in laws:
            path = SOFTWARE / "domains" / law["field"].lower().replace(" ", "-") / f"{law['id']}.ap"
            for number, (kind, text) in enumerate(slips(path.read_text())):
                jobs.append((law, kind, text, folder, f"{law['id']}-{number}"))
        every = len(jobs)
        random.Random(1).shuffle(jobs)
        jobs = jobs[:wanted]
        # A name that is not calculated yet at that place is no slip anybody would hand over.
        with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
            results = list(pool.map(judge, jobs))
    jobs = [job for job, result in zip(jobs, results) if result[2]]
    results = [result for result in results if result[2]]
    kinds, rows, survivors = collections.defaultdict(collections.Counter), collections.Counter(), []
    with_units, border, everywhere = collections.Counter(), collections.Counter(), collections.Counter()
    for (law, kind, end), job in zip(results, jobs):
        kinds[kind][end] += 1
        rows[end] += 1
        (everywhere if law["holds"] == 1 else border)[end] += 1
        if re.search(r"^\s*input \w+ : (?!count)", job[2], re.M):
            with_units[end] += 1
        if end == "survived":
            survivors.append({"law": law["id"], "kind": kind})
    report = {"possible": every, "tried": len(jobs), "laws": len({j[0]["id"] for j in jobs}), "ends": dict(rows),
              "in laws that hold everywhere": dict(everywhere), "in laws with a border": dict(border),
              "in laws that have units": dict(with_units), "by kind": {k: dict(v) for k, v in sorted(kinds.items())},
              "survivors": sorted(survivors, key=lambda s: (s["law"], s["kind"]))}
    (HERE / "miswritten.json").write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "survivors"}, indent=1))


main()
