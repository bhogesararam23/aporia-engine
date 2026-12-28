#!/usr/bin/env python3
"""The page as one file, `aporia.html`, with the engine in it. It needs no server and no network.

usage: build.py [THE_FILE_TO_WRITE]
"""
import base64
import gzip
import hashlib
import os
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
WORKSPACE = HERE.parent
TARGET = "wasm32-unknown-unknown"


def engine():
    # Without names and line numbers, and small rather than fast in the places where that is a choice.
    more = {"CARGO_PROFILE_RELEASE_DEBUG": "false", "CARGO_PROFILE_RELEASE_STRIP": "symbols", "CARGO_PROFILE_RELEASE_LTO": "fat"}
    words = ["cargo", "build", "--release", "--locked", "-p", "aporia-web", "--target", TARGET, "--target-dir", "target/web"]
    subprocess.run(words, cwd=WORKSPACE, env={**os.environ, **more}, check=True)
    return (WORKSPACE / "target/web" / TARGET / "release/aporia_web.wasm").read_bytes()


def hashed(text):
    return "'sha256-" + base64.b64encode(hashlib.sha256(text.encode()).digest()).decode() + "'"


def main(words):
    out = pathlib.Path(words[0] if words else WORKSPACE / "target/web/aporia.html")
    wasm = engine()
    page, style, script = ((HERE / name).read_text(encoding="utf-8") for name in ("index.html", "style.css", "app.js"))
    if "</script" in script or "</style" in style:
        sys.exit("a closing tag inside of the script or the style would end it")
    packed = base64.b64encode(gzip.compress(wasm, 9, mtime=0)).decode()
    for name, value in (("STYLE_HASH", hashed(style)), ("SCRIPT_HASH", hashed(script)), ("STYLE", style), ("SCRIPT", script), ("ENGINE", packed)):
        assert page.count("{{" + name + "}}") == 1, name
        page = page.replace("{{" + name + "}}", value)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(page, encoding="utf-8", newline="\n")
    print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, of which the engine is {len(wasm) / 1e6:.1f} MB before it is packed")


if __name__ == "__main__":
    main(sys.argv[1:])
