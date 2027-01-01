#!/usr/bin/env python3
"""Have every proof of the catalogue and of the benchmark corpus checked by the second program.

usage: check-proofs.py [DAMAGED] [--keep FOLDER]        from software/, after `cargo build --release`

It writes a certificate for each model with `aporia prove --certificate`, runs `checker/aporia_check.py` on each in a
process of its own, and then damages certificates (100, or as many as asked for) that all have to be refused.
With `--keep` the certificates are also written to that folder, for `checker/mutate.py`.
"""
import concurrent.futures
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

SOFTWARE = pathlib.Path(__file__).resolve().parents[1]
APORIA = SOFTWARE / "target/release" / ("aporia.exe" if os.name == "nt" else "aporia")
CHECKER = SOFTWARE / "checker/aporia_check.py"
BOXES = "2000"


def models():
    yield from sorted((SOFTWARE / "domains").glob("*/*.ap"))
    for path in sorted((SOFTWARE / "benchmarks").glob("*/*/model.ap")):
        # Three are there to be refused by the front end, and one takes a minute because of its two long loops.
        if path.parts[-4:-1] and "archives" not in path.parts and path.parent.name not in (
                "unbounded_interval", "inverted", "unit_mistake", "euler_decay_2d"):
            yield path


def one(job):
    path, folder = job
    name = path.stem if path.stem != "model" else f"{path.parts[-3]}-{path.parts[-2]}"
    certificate = pathlib.Path(folder) / f"{name}.json"
    command = [APORIA, "prove", path, "--reading", "real", "--boxes", BOXES, "--certificate", certificate]
    wrote = subprocess.run(command, capture_output=True, text=True)
    if not certificate.exists():
        return name, False, wrote.stderr.strip()
    ran = subprocess.run([sys.executable, CHECKER, certificate, path], capture_output=True, text=True)
    return name, ran.returncode == 0, (ran.stdout + ran.stderr).strip()


def main():
    words = sys.argv[1:]
    keep = None
    if "--keep" in words:
        at = words.index("--keep")
        keep, words = words[at + 1], words[:at] + words[at + 2:]
    damaged = words[0] if words else "100"
    with tempfile.TemporaryDirectory() as folder:
        with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
            results = list(pool.map(one, [(path, folder) for path in models()]))
        refused = [r for r in results if not r[1]]
        print(f"{len(results) - len(refused)} of {len(results)} proofs are accepted by the second program")
        for name, _, said in refused:
            print(f"\n{name}:\n{said}")
        if keep:
            shutil.copytree(folder, keep, dirs_exist_ok=True)
        damage = subprocess.run([sys.executable, SOFTWARE / "checker/damage.py", folder, damaged])
    sys.exit(1 if refused or damage.returncode else 0)


main()
