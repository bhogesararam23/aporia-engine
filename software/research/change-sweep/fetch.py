#!/usr/bin/env python3
"""Fetch the Python split of HumanEvalPack and write the fields sweep.py uses.

    python3 fetch.py humanevalpack-python.json

The committed file was made this way. The server answers for the newest revision of the dataset (it was
9a41762f73a8cb23bb5811b73d5aab164efcf378), so the result is checked by its hash, and nothing is written
when it is another. What the file holds, whose work it is and its licence: README.md.
"""

import hashlib
import json
import sys
import urllib.request

SOURCE = (
    "https://datasets-server.huggingface.co/rows?dataset=bigcode/humanevalpack"
    "&config=python&split=test&length=100&offset="
)
SHA256 = "41bd91eaf79db5e8193d10bc3cc85893bc3c87d7a7238f2009cb25d33ea61a57"
FIELDS = (
    "task_id import prompt canonical_solution buggy_solution bug_type failure_symptoms entry_point "
    "test_setup test example_test"
).split()


def main():
    rows = []
    for offset in (0, 100):
        with urllib.request.urlopen(SOURCE + str(offset), timeout=60) as answer:
            rows += [entry["row"] for entry in json.load(answer)["rows"]]
    text = json.dumps([{key: row[key] for key in FIELDS} for row in rows], ensure_ascii=False, indent=1) + "\n"
    found = hashlib.sha256(text.encode()).hexdigest()
    if found != SHA256:
        sys.exit(f"the dataset is not the one these results were made with: {found}")
    with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as file:
        file.write(text)
    print(f"{len(rows)} defects")


if __name__ == "__main__":
    main()
