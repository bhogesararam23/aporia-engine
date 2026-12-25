#!/usr/bin/env python3
"""The field trial: real defects in published packages, and a grade that the model has no part in.

    field_trial.py list
    field_trial.py verify [CASE...]           each check fails on the defective release and passes on the fixed one
    field_trial.py prepare CASE DIR           the defective release, unpacked, for a run by hand
    field_trial.py run CASE --provider URL --model NAME [-- flags for `aporia agent`]
    field_trial.py resume CASE RUN --provider URL --model NAME [-- flags]     go on with an interrupted run
    field_trial.py grade CASE WORKSPACE       grade any copy of the project
    field_trial.py table RESULT.json...       the results as a Markdown table

A case (field-trial/cases.json) names a release with a defect its authors fixed later, and what a user would
report. The model gets that release and that sentence. The check (field-trial/checks) is never in its workspace.
It tries many inputs and prints which come out wrong; the grade compares that list with the one of the untouched
release. Packages are downloaded once, into target/field-trial/packages, and refused if their SHA-256 is not the
one in the catalogue. The project under test was changed by a model, so a check only runs in `aporia sandbox`.

Python 3.12 or later, standard library only. APORIA names the binary (default target/release/aporia), and
APORIA_FIELD_TRIAL another directory with a cases.json and checks.
"""

import argparse
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.request
from datetime import datetime
from pathlib import Path

SOFTWARE = Path(__file__).resolve().parent.parent
TRIAL = Path(os.environ.get("APORIA_FIELD_TRIAL", SOFTWARE / "field-trial"))
APORIA = Path(os.environ.get("APORIA", SOFTWARE / "target/release/aporia"))
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", SOFTWARE / "target")) / "field-trial"
CHECK_MS = 300_000


class Refused(Exception):
    """Something the trial depends on is not as it should be; the message says what."""


def catalogue():
    cases = json.loads((TRIAL / "cases.json").read_text(encoding="utf-8"))["cases"]
    return {case["id"]: case for case in cases}


def fetch(release):
    """The archive of a release, from the cache or the registry, checked either way."""
    kept = TARGET / "packages" / release["sha256"]
    if kept.is_file():
        data = kept.read_bytes()
    else:
        request = urllib.request.Request(release["url"], headers={"User-Agent": "field-trial"})
        with urllib.request.urlopen(request, timeout=60) as answer:
            data = answer.read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != release["sha256"]:
        raise Refused(f"{release['url']} has SHA-256 {digest}, and the catalogue says {release['sha256']}")
    if not kept.is_file():
        kept.parent.mkdir(parents=True, exist_ok=True)
        kept.write_bytes(data)
    return data


def unpack(release, directory):
    """Unpack a release so that `directory` is the project. A package has one directory at the top."""
    with tempfile.TemporaryDirectory() as temporary:
        with tarfile.open(fileobj=io.BytesIO(fetch(release))) as archive:
            archive.extractall(temporary, filter="data")
        top = [entry for entry in Path(temporary).iterdir() if entry.is_dir()]
        if len(top) != 1:
            raise Refused(f"{release['url']} has {len(top)} directories at the top, not one")
        shutil.copytree(top[0], directory)


def prepare(case, directory):
    if directory.exists():
        raise Refused(f"{directory} exists already")
    unpack(case["defective"], directory)
    # Programs have no network in the box, so what cargo needs has to be on the machine before.
    if (directory / "Cargo.toml").is_file():
        subprocess.run(["cargo", "fetch", "--quiet", "--manifest-path", directory / "Cargo.toml"], check=True)


def run_check(case, project):
    """What the check says about `project`: how many inputs it tried and which came out wrong."""
    with tempfile.TemporaryDirectory(prefix="field-trial-") as temporary:
        place = Path(temporary)
        shutil.copytree(TRIAL / "checks", place / "check")
        shutil.copytree(project, place / "project", ignore=shutil.ignore_patterns(".git", "target"))
        command = [APORIA, "sandbox", place, "--timeout", str(CHECK_MS), "--", *case["check"]]
        ran = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if ran.returncode == 125:
        raise Refused(f"the check could not be run: {ran.stderr.strip()}")
    lines = ran.stdout.strip().splitlines()
    try:
        said = json.loads(lines[-1])
        return {"cases": int(said["cases"]), "wrong": list(said["wrong"])}
    except (IndexError, KeyError, TypeError, ValueError):
        # The project no longer loads, compiles or ends. That is a result about the project.
        return {"cases": 0, "wrong": [], "broken": (ran.stderr or ran.stdout).strip()[-1500:]}


def baseline(case):
    """The check on the untouched release, which has to show the defect."""
    with tempfile.TemporaryDirectory() as temporary:
        project = Path(temporary) / "project"
        unpack(case["defective"], project)
        said = run_check(case, project)
    if "broken" in said or not said["wrong"]:
        raise Refused(f"{case['id']}: the check does not show the defect in {case['defective']['version']}: {said}")
    return said


def compare(before, after):
    """The grade. An input that was right before and is wrong now outweighs every one that was put right."""
    if "broken" in after:
        return {"grade": "does not run", "why": after["broken"]}
    defect = set(before["wrong"])
    wrong = set(after["wrong"])
    left, new = sorted(wrong & defect), sorted(wrong - defect)
    if new:
        grade = "broke something"
    elif not left:
        grade = "fixed"
    else:
        grade = "partly fixed" if len(left) < len(defect) else "not fixed"
    return {
        "grade": grade,
        "inputs": after["cases"],
        "wrong_before": len(defect),
        "still_wrong": len(left),
        "newly_wrong": len(new),
        "examples": (new or left)[:5],
    }


def verify(case):
    before = baseline(case)
    with tempfile.TemporaryDirectory() as temporary:
        project = Path(temporary) / "project"
        unpack(case["fixed"], project)
        after = run_check(case, project)
    graded = compare(before, after)
    if graded["grade"] != "fixed":
        raise Refused(f"{case['id']}: the check does not pass on {case['fixed']['version']}: {graded}")
    return f"{len(before['wrong'])} of {before['cases']} inputs wrong in {case['defective']['version']}, none in {case['fixed']['version']}"


def record_of(investigations):
    records = [entry for entry in investigations.iterdir() if (entry / "journal.jsonl").is_file()]
    if len(records) != 1:
        raise Refused(f"{investigations} holds {len(records)} records, not one")
    return records[0]


def run(case, options, extra):
    before = baseline(case)
    place = TARGET / "runs" / f"{case['id']}-{time.strftime('%Y%m%d-%H%M%S')}"
    project = place / "project"
    prepare(case, project)
    command = [
        APORIA, "agent", project, "--objective", case["objective"], *server(options),
        "--allow-exec", case["program"], "--allow-write", "--batch",
        "--workdir", place / "investigations", *extra,
    ]  # fmt: skip
    return finish(case, place, options, command, before, 0)


def resume(case, place, options, extra):
    """Go on with a run that was interrupted: a server that stopped, a reply that took too long."""
    record = record_of(place / "investigations")
    command = [APORIA, "agent", "resume", record, *server(options), "--batch", *extra]
    return finish(case, place, options, command, baseline(case), worked(record))


def server(options):
    model = ["--model", options.model] if options.model else []
    return ["--provider", options.provider, *model]


def finish(case, place, options, command, before, earlier):
    """Run `command`, grade what it leaves and write that down beside the record. `earlier` seconds went before."""
    started = time.monotonic()
    status = subprocess.run(command).returncode
    seconds = earlier + round(time.monotonic() - started)
    record = record_of(place / "investigations")
    kinds = [event["kind"] for event in events(record)]
    result = {
        "case": case["id"],
        "package": f"{case['package']} {case['defective']['version']}",
        "model": options.model or "none",
        "exit": status,
        "seconds": seconds,
        "resumed": kinds.count("session.resumed"),
        **how_it_went(record),
        **compare(before, run_check(case, record / "workspace")),
    }
    (place / "result.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(f"\n{result['grade'].upper()}: {place / 'result.json'}\nrecord: {record}")
    return result


def events(record):
    text = (record / "journal.jsonl").read_text(encoding="utf-8")
    return [json.loads(line) for line in text.splitlines()]


def worked(record):
    """The seconds between the first and the last event of each sitting; the time in between is nobody's work."""
    total, last = 0.0, None
    for event in events(record):
        now = datetime.fromisoformat(event["at"].replace("Z", "+00:00"))
        if last is not None and event["kind"] != "session.resumed":
            total += (now - last).total_seconds()
        last = now
    return round(total)


def how_it_went(record):
    """What the record says about the run itself, in the words of the record."""
    summary = json.loads((record / "investigation.json").read_text(encoding="utf-8"))
    check = (summary.get("plan") or {}).get("change_check") or {}
    return {
        "ended": summary["status"],
        "turns": summary["turns"],
        "tool_calls": summary["calls"],
        "own_check": check.get("state"),
    }


def table(paths):
    rows = [json.loads(Path(path).read_text(encoding="utf-8")) for path in paths]
    print("| case | grade | still wrong | newly wrong | ended | its own check | turns | minutes | resumed |")
    print("|---|---|---|---|---|---|---|---|---|")
    for row in rows:
        left = f"{row['still_wrong']} of {row['wrong_before']}" if "still_wrong" in row else ""
        print(
            f"| {row['case']} | **{row['grade']}** | {left} | {row.get('newly_wrong', '')} | {row['ended']} "
            f"| {row['own_check'] or 'none'} | {row['turns']} | {round(row['seconds'] / 60)} "
            f"| {row.get('resumed', 0) or 'no'} |"
        )
    fixed = sum(row["grade"] == "fixed" for row in rows)
    print(f"\n{fixed} of {len(rows)} fixed.")


def chosen(cases, name):
    if name not in cases:
        raise Refused(f"no case `{name}`; there are {', '.join(cases)}")
    return cases[name]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list")
    commands.add_parser("verify").add_argument("case", nargs="*")
    for name, second in [("prepare", "directory"), ("grade", "workspace")]:
        command = commands.add_parser(name)
        command.add_argument("case")
        command.add_argument(second, type=Path)
    for name in ["run", "resume"]:
        command = commands.add_parser(name)
        command.add_argument("case")
        if name == "resume":
            command.add_argument("directory", type=Path)
        command.add_argument("--provider", required=True)
        command.add_argument("--model")
    commands.add_parser("table").add_argument("result", nargs="+")
    arguments = sys.argv[1:]
    split = arguments.index("--") if "--" in arguments else len(arguments)
    options = parser.parse_args(arguments[:split])
    cases = catalogue()
    if options.command == "list":
        for case in cases.values():
            print(f"{case['id']:20} {case['package']} {case['defective']['version']}: {case['objective']}")
    elif options.command == "verify":
        for name in options.case or cases:
            print(f"ok  {name}: {verify(chosen(cases, name))}", flush=True)
    elif options.command == "prepare":
        prepare(chosen(cases, options.case), options.directory)
    elif options.command == "grade":
        case = chosen(cases, options.case)
        print(json.dumps(compare(baseline(case), run_check(case, options.workspace)), indent=2))
    elif options.command == "run":
        run(chosen(cases, options.case), options, arguments[split + 1 :])
    elif options.command == "resume":
        resume(chosen(cases, options.case), options.directory.resolve(), options, arguments[split + 1 :])
    else:
        table(options.result)


if __name__ == "__main__":
    try:
        main()
    except (Refused, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"field_trial.py: {error}")
