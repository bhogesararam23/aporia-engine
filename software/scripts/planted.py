#!/usr/bin/env python3
"""Is a mistake noticed? One planted in each part a verdict rests on has to turn its check red.

usage: planted.py [GROUP]

The rows are those of the table in `documentation/trust.md`, "What a verdict rests on". Each takes the repository as it
is, changes one line in a copy of it, and runs the check that is named for the row. The check has to pass on the copy as
it is, or it would pass this for the wrong reason, and to fail with the change in. A change whose text is not there
exactly once is an error too: a check of a line that has since moved shows nothing.

Without an argument every group runs except `kani` and `crosshair`, which need those programs. Groups: `rust` (reading a model, the four
operations, the assembly, the prover, the translation to Lean, this machine's library), `second` (the second checker),
`memory` (needs valgrind), `kani` and `crosshair`. Needs a C compiler and Python. Only x86-64 for the assembly.
"""
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
UNITS = (
    'printf \'model t {\\ninput d : km in [1, 2]\\nrequire d >= 999.5 m\\n}\\n\' > planted.ap && rm -f planted.json && '
    "cargo run -q --release -p aporia-cli --bin aporia -- prove planted.ap --reading real --certificate planted.json >/dev/null; "
    "python3 checker/aporia_check.py planted.json"
)
SECOND = ("cargo build -q --release -p aporia-cli --bin aporia && "
          'python3 checker/random_models.py "$CARGO_TARGET_DIR/release/aporia" 6000 >/dev/null')

# (group, row, file in software/, text, text in its place, command)
PLANTS = [
    ("rust", "reading a model: a unit", "crates/aporia-dsl/src/units.rs",
     'sym("km", scaled(LENGTH, 1, 1000.0))', 'sym("km", scaled(LENGTH, 1, 999.0))', UNITS),
    ("rust", "the four operations: a sum that is not rounded up", "crates/aporia-kernel/src/up.rs",
     "    if error > 0.0 { s.next_up() } else { s }", "    s",
     "cargo test -q --release -p aporia-kernel --test against_c"),
    ("rust", "sums of products in assembly: rounded down", "crates/aporia-kernel/src/x86_64.s",
     "or      eax, 16384 ", "or      eax, 8192  ", "cargo test -q --release -p aporia-kernel --test agree"),
    ("rust", "the proof: a fact of one part used beyond it", "crates/aporia-proof/src/algebra.rs",
     "if attempt != Attempt::Open || !region.known.is_empty() {", "if attempt != Attempt::Open {", SECOND),
    ("rust", "the statement in Lean: the end of a range left out", "crates/aporia-verdict/src/lean/statement.rs",
     'let above = if open[1] { "<" } else { "≤" };', 'let above = "<";',
     "cargo test -q --release -p aporia-cli --test lean"),
    ("rust", "this machine's library: an exp that is 16 units off", "crates/aporia-proof/src/machine/mod.rs",
     "        0 => x.exp(),", "        0 => x.exp() * (1.0 + 16.0 * f64::EPSILON),",
     "cargo test -q --release -p aporia-proof --lib machine"),
    ("second", "the second checker: a product rounded down at both ends", "checker/aporia_check.py",
     "    return (low >> BITS, -(-high >> BITS))\n\n\ndef ", "    return (low >> BITS, high >> BITS)\n\n\ndef ",
     "python3 checker/test_checker.py"),
    ("crosshair", "the second checker's arithmetic, by CrossHair: a product rounded down at both ends",
     "checker/aporia_check.py", "    return (low >> BITS, -(-high >> BITS))\n\n\ndef ",
     "    return (low >> BITS, high >> BITS)\n\n\ndef ",
     "cd checker && crosshair check contracts.py --analysis_kind=PEP316 --per_condition_timeout=30"),
    ("memory", "the assembly: one element read beyond its buffer", "crates/aporia-kernel/src/x86_64.s",
     "movupd  xmm0, xmmword ptr [r8 + r9]\n", "movupd  xmm0, xmmword ptr [r8 + r9 + 8]\n",
     "scripts/memory.sh valgrind"),
    ("kani", "the four operations, on the compiled Rust: a sum not rounded up", "crates/aporia-kernel/src/up.rs",
     "    if error > 0.0 { s.next_up() } else { s }", "    s",
     "cd crates/aporia-kernel && cargo kani --harness a_sum_of_numbers_far_apart --no-overflow-checks -Z unstable-options"),
]


def run(command, folder, target):
    env = {**os.environ, "CARGO_TARGET_DIR": str(target)}
    done = subprocess.run(["bash", "-c", command], cwd=folder, env=env, capture_output=True, text=True)
    return done.returncode == 0, (done.stdout + done.stderr)[-3000:]


def copy_of_the_repository(into):
    listed = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=ROOT, capture_output=True,
                            check=True).stdout.split(b"\0")
    for name in filter(None, listed):
        source = ROOT / os.fsdecode(name)
        if source.is_file():
            target = into / os.fsdecode(name)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)


def main(words):
    groups = words or ["rust", "second", "memory"]
    chosen = [p for p in PLANTS if p[0] in groups]
    if not chosen:
        print(__doc__)
        return 2
    wrong = []
    with tempfile.TemporaryDirectory() as folder:
        copy = pathlib.Path(folder) / "repository"
        copy_of_the_repository(copy)
        software, target = copy / "software", pathlib.Path(folder) / "target"
        passed = {}
        for _, row, name, old, new, command in chosen:
            path = software / name
            text = path.read_text(encoding="utf-8")
            if text.count(old) != 1:
                wrong.append(f"{row}: the line to change is there {text.count(old)} times in {name}")
                continue
            if command not in passed:
                passed[command] = run(command, software, target)
            if not passed[command][0]:
                wrong.append(f"{row}: the check fails without the mistake:\n{passed[command][1]}")
                continue
            path.write_text(text.replace(old, new), encoding="utf-8", newline="\n")
            survived, said = run(command, software, target)
            path.write_text(text, encoding="utf-8", newline="\n")
            print(f"{'NOT NOTICED' if survived else 'noticed':12} {row}", flush=True)
            if survived:
                wrong.append(f"{row}: the mistake was not noticed by `{command}`")
    print("\n".join(wrong))
    print(f"{len(chosen) - len(wrong)} of {len(chosen)} planted mistakes are noticed")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
