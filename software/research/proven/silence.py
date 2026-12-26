#!/usr/bin/env python3
"""Nothing differed in N inputs. What is that worth?

If no difference is seen in N inputs that were drawn alike, then with 95% confidence fewer than 3 in N of such inputs
differ (the rule of three; Hanley and Lippman-Hand, 1983). This holds the rule against the runs of
`../change-sweep`: for every defect that was silent for the first N inputs, how large was the share among the others?

    python3 silence.py > results/silence.json
"""

import glob
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    runs = []
    for path in sorted(glob.glob(os.path.join(HERE, "..", "change-sweep", "results", "*.json"))):
        with open(path, encoding="utf-8") as file:
            runs.append(json.load(file)["tasks"])
    rows = []
    for n in (10, 30, 100, 300):
        asked, silent, above, never = 0, 0, 0, 0
        for task in (t for run in runs for t in run if t.get("data_ok") and (t.get("compared") or 0) >= n + 300):
            asked += 1
            first = task.get("first_different")
            if first and first <= n:
                continue
            silent += 1
            never += not first
            above += task["different"] / (task["compared"] - n) > 3 / n
        rows.append({"inputs without a difference": n, "changes asked, in 6 runs": asked, "silent so far": silent,
                     "the rule says at most": round(3 / n, 3), "more than that differed later": above,
                     "of all asked": round(above / asked, 4), "silent to the end, though each is a defect": never})
    print("[\n" + ",\n".join(" " + json.dumps(r) for r in rows) + "\n]")


if __name__ == "__main__":
    main()
