#!/usr/bin/env python3
"""Record the pictures and animations in documentation/media from the real program.

    python3 software/scripts/media/record.py                 # everything
    python3 software/scripts/media/record.py demo doctor     # only these

Each scene below is a list of shell commands. They are run, in order, in a pseudo-terminal in a new empty
directory, with the `aporia` built from this checkout, and what they print is what the pictures show: nothing
is typed in by hand and nothing is coloured in, except the prompt and what the person types. Three things
differ from a terminal, and every animation says the first in its title bar: the output is played back
slower than it was printed, a scene may cut a long output (a line then says how many lines are left out), and
the prompt is drawn by this script.

Needs `cargo build --release -p aporia-cli` first, Python 3, node with Playwright and its Chromium, and
ffmpeg. The program prints no escape sequences; if one turns up, the recording stops instead of guessing.
"""

import argparse
import json
import os
import pty
import re
import select
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOFTWARE = HERE.parents[1]
REPOSITORY = SOFTWARE.parent
MEDIA = REPOSITORY / "documentation" / "media"
COLUMNS, ROWS = 104, 30
LIMIT_S = 120


def run(line, answers=(), show=None, start=None, hold=1.5, silent=False):
    """One command of a scene.

    `answers` are (text to wait for, what to type) pairs; `show` keeps only that many first lines;
    `start` leaves out what is above the line that begins with it; `hold` is how long the last frame stays, in seconds;
    `silent` runs it without showing it.
    """
    return {"line": line, "answers": answers, "show": show, "start": start, "hold": hold, "silent": silent}


LIVE = REPOSITORY / "documentation" / "evidence" / "live-model" / "qwen3-30b-run25"
MODEL = SOFTWARE / "benchmarks" / "ode" / "euler_decay" / "model.ap"

SCENES = {
    "demo": {
        "title": "aporia demo",
        "animate": True,
        "steps": [
            run("aporia demo", answers=[("approve?", "y")], hold=4),
            run("aporia agent diff", hold=6),
        ],
    },
    "plan": {
        "title": "the plan, before anything runs",
        "steps": [run("aporia demo", answers=[("approve?", None)], start="--- approval needed")],
    },
    "doctor": {"title": "aporia doctor", "steps": [run("aporia doctor")]},
    "report": {
        "title": "aporia agent report",
        "steps": [
            run("aporia demo --batch", silent=True),
            run("aporia agent report", show=38),
        ],
    },
    "live-diff": {
        "title": "what a live model changed (run 25, a 30B model on four CPU cores)",
        "steps": [
            run(
                f"mkdir -p .aporia/investigations examples && cp -r '{LIVE}' .aporia/investigations/run25"
                f" && cp -r '{SOFTWARE / 'examples' / 'agent-demo'}' examples/",
                silent=True,
            ),
            run("aporia agent diff run25"),
        ],
    },
    "tamper": {
        "title": "changing a record afterwards",
        "animate": True,
        "rows": 14,
        "steps": [
            run("aporia demo --batch", silent=True),
            run("aporia agent report | head -5", hold=3),
            run("sed -i 's/critical/minor/' .aporia/investigations/*/report.md", hold=1),
            run("aporia agent report", hold=5),
        ],
    },
    "instrument": {
        "title": "aporia run",
        "animate": True,
        "steps": [
            run(f"cp '{MODEL}' model.ap", silent=True),
            run("cat model.ap", hold=3),
            run("aporia run model.ap --archive run-1", hold=5),
            run("aporia replay run-1", hold=4),
        ],
    },
}


# The map of a model with two inputs, drawn by atlas.py from the archive of a run made here. For this model
# the boundary is known: the result is (1 - k dt) to the 41st power, which is negative when k dt > 1.
ATLAS = SOFTWARE / "benchmarks" / "ode" / "euler_decay_2d" / "model.ap"
ATLAS_CURVE = " ".join(f"{k:.4f},{1 / k:.4f}" for k in (1 / 0.6 + part * (5 - 1 / 0.6) / 40 for part in range(41)))


def draw_atlas(work):
    archive = work / "atlas"
    ran = subprocess.run(
        [SOFTWARE / "target" / "release" / "aporia", "run", ATLAS, "--archive", archive],
        stdout=subprocess.DEVNULL,
    )
    if ran.returncode != 1:  # 1: suspicious regions reported, which is what this model has
        sys.exit(f"the run for the map ended with status {ran.returncode}")
    label = "k · dt = 1|where the result turns|negative, worked out|by hand"
    subprocess.run(
        [sys.executable, HERE / "atlas.py", archive, MEDIA / "atlas.svg", "--curve", ATLAS_CURVE, "--curve-label", label],
        check=True,
    )


def capture(step, directory, environment):
    """Run one step in a pseudo-terminal; return [(kind, text)] with kind `out` or `in`."""
    child, terminal = pty.fork()
    if child == 0:
        os.chdir(directory)
        os.environ.clear()
        os.environ.update(environment)
        os.execvp("bash", ["bash", "-c", step["line"]])
    import fcntl, struct, termios  # noqa: E401  (Unix only, like the pseudo-terminal)

    fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
    pieces, pending, waiting = [], b"", list(step["answers"])
    deadline = time.time() + LIMIT_S
    stopped = False
    while True:
        if time.time() > deadline:
            os.kill(child, 9)
            os.waitpid(child, 0)
            sys.exit(f"`{step['line']}` did not end within {LIMIT_S} s; it had printed:\n{pending.decode()}")
        if select.select([terminal], [], [], 0.05)[0]:
            try:
                data = os.read(terminal, 65536)
            except OSError:  # how Linux reports the end of the other side
                break
            if not data:
                break
            pending += data
        if waiting and waiting[0][0].encode() in pending:
            answer = waiting.pop(0)[1]
            pieces.append(("out", pending))
            pending = b""
            if answer is None:  # the scene ends at this question
                os.kill(child, 9)
                stopped = True
                break
            os.write(terminal, answer.encode() + b"\n")
            # The terminal echoes the answer; it is shown as typed, not as printed.
            echoed = b""
            while not echoed.endswith(b"\n"):
                echoed += os.read(terminal, 1)
            pieces.append(("in", answer.encode() + b"\n"))
    os.waitpid(child, 0)
    if waiting and not stopped:
        sys.exit(f"`{step['line']}` never asked `{waiting[0][0]}`")
    pieces.append(("out", pending))
    return [(kind, plain(text)) for kind, text in pieces if text]


def plain(data):
    text = data.decode("utf-8").replace("\r\n", "\n")
    odd = re.search(r"[\x00-\x08\x0b-\x1f\x7f]", text)
    if odd:
        sys.exit(f"the output holds the control character {odd.group()!r}, which this script does not draw")
    return text


def shorten(pieces, show, start):
    """Leave out the lines above `start` or after the first `show`, and say how many they are."""
    if show is None and start is None:
        return pieces
    # The empty piece is what follows a question at which the scene ends.
    assert len(pieces) == 1, "only a command without an answer can be cut"
    if start is not None:
        above, found, rest = pieces[0][1].partition("\n" + start)
        assert found, f"no line begins with {start!r}"
        return [("note", f"[picture starts here: {above.count(chr(10)) + 1} lines above]\n"), ("out", start + rest)]
    lines = pieces[0][1].splitlines()
    if len(lines) <= show:
        return pieces
    kept = "\n".join(lines[:show])
    return [("out", kept + "\n"), ("note", f"[picture cut here: {len(lines) - show} more lines]\n")]


def record(name, scene, work):
    environment = {
        "PATH": f"{SOFTWARE / 'target' / 'release'}:{os.environ['PATH']}",
        "HOME": str(work),
        "LANG": "C.UTF-8",
        "TERM": "xterm-256color",
    }
    for toolchain, default in (("RUSTUP_HOME", ".rustup"), ("CARGO_HOME", ".cargo")):
        environment[toolchain] = os.environ.get(toolchain, str(Path.home() / default))
    directory = work / "try"
    directory.mkdir()
    events = []
    for step in scene["steps"]:
        pieces = capture(step, directory, environment)
        if step["silent"]:
            continue
        events.append({"kind": "command", "text": step["line"]})
        events += [{"kind": kind, "text": text} for kind, text in shorten(pieces, step["show"], step["start"])]
        events.append({"kind": "hold", "seconds": step["hold"]})
    shutil.rmtree(directory)
    leak = [word for word in (str(Path.home()), str(REPOSITORY)) if word in json.dumps(events)]
    if leak:
        sys.exit(f"scene {name}: the output names {leak}, which has no place in a public picture")
    return {
        "name": name,
        "title": scene["title"],
        "animate": scene.get("animate", False),
        "columns": COLUMNS,
        "rows": scene.get("rows", ROWS),
        "events": events,
    }


def main():
    options = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    options.add_argument("scenes", nargs="*", metavar="SCENE", help=", ".join([*SCENES, "atlas"]))
    options.add_argument("--directory", help="a new directory to work in; its name appears in the pictures")
    chosen = options.parse_args()
    wanted = chosen.scenes or [*SCENES, "atlas"]
    unknown = set(wanted) - {*SCENES, "atlas"}
    if unknown:
        options.error(f"no such scene: {', '.join(sorted(unknown))}")
    if not (SOFTWARE / "target" / "release" / "aporia").exists():
        sys.exit("build it first: cargo build --release -p aporia-cli")
    work = Path(chosen.directory or tempfile.mkdtemp(prefix="aporia-"))
    work.mkdir(exist_ok=not chosen.directory)
    MEDIA.mkdir(exist_ok=True)
    try:
        if "atlas" in wanted:
            draw_atlas(work)
        recordings = [record(name, SCENES[name], work) for name in wanted if name != "atlas"]
    finally:
        shutil.rmtree(work)
    subprocess.run(
        ["node", str(HERE / "render.js"), str(MEDIA)],
        input=json.dumps(recordings),
        text=True,
        check=True,
    )


if __name__ == "__main__":
    main()
