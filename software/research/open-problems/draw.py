#!/usr/bin/env python3
"""Draw the fifty problems of the run (#251), the same fifty every time.

usage: python3 -I draw.py statements.parquet > drawn.json

The file is `statements/train-00000-of-00001.parquet` of the Hugging Face dataset `nielsr/formal-conjectures`, a mirror
of google-deepmind/formal-conjectures (Apache-2.0), at the dataset commit below. The population is every statement
marked `research open` that is not a variant of another, in the order of its full name. The seed is the first eight
digits of the dataset commit, so that it was not chosen by whoever draws.
"""
import hashlib
import json
import sys

import pyarrow.parquet as pq

DATASET_COMMIT = "4e1a4aaba3ddec2587ace75f3aa474f3d72cc714"
SHA256 = "3e5c494fb8ad03fedcddd8cc08551b32a3d7c70a44c1c70f7e8a6056482f605f"
HOW_MANY = 50


def main(path):
    with open(path, "rb") as f:
        found = hashlib.sha256(f.read()).hexdigest()
    if found != SHA256:
        sys.exit(f"not the file of the run: sha256 {found}")
    rows = pq.read_table(path).to_pylist()
    population = sorted(
        (r for r in rows if r["category"] == "research open" and not r["is_variant"]),
        key=lambda r: (r["full_name"], r["file_path"], r["line"]),
    )
    seed = DATASET_COMMIT[:8]
    # Sorted by the hash of seed and place: a draw that does not depend on any library's generator.
    order = sorted(range(len(population)), key=lambda i: hashlib.sha256(f"{seed}:{i}".encode()).digest())
    drawn = []
    for number, i in enumerate(order[:HOW_MANY], 1):
        r = population[i]
        drawn.append({
            "number": number,
            "name": r["full_name"],
            "source": r["source"],
            "statement": r["statement"],
            "docstring": r["docstring"],
            "url": r["github_url"],
        })
    json.dump({"population": len(population), "seed": seed, "problems": drawn}, sys.stdout, indent=1, ensure_ascii=False)
    print()


if __name__ == "__main__":
    main(sys.argv[1])
