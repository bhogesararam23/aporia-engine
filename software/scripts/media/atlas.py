#!/usr/bin/env python3
"""Draw the map of a two-input model from an archive that `aporia run --archive` wrote, as an SVG.

    python3 software/scripts/media/atlas.py ARCHIVE OUT.svg [--curve "0.5,2 .. x,y"] [--curve-label TEXT]

Every rectangle is one row of the archive's atlas.csv. Nothing is computed here but the scaling. `--curve`
draws a line over the map, for a boundary that is known from outside the run; its label says what it is.
"""

import argparse
import csv
import re
from html import escape
from pathlib import Path

# Blue and orange can be told apart with every common form of colour blindness; the third label is the
# absence of an answer and gets no hue.
COLOURS = {"TRUSTED": "#257de0", "SUSPICIOUS": "#f47230", "UNKNOWN": "#d9dce1"}
INK, SOFT = "#191919", "#666666"
SIZE, LEFT, TOP = 460, 74, 74


def ticks(low, high):
    return [low + (high - low) * part / 4 for part in range(5)]


def main():
    options = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    options.add_argument("archive", type=Path)
    options.add_argument("out", type=Path)
    options.add_argument("--curve", default="")
    options.add_argument("--curve-label", default="")
    chosen = options.parse_args()

    model = (chosen.archive / "model.ap").read_text(encoding="utf-8")
    title = re.search(r'model\s+(\w+)\s+"([^"]*)"', model)
    inputs = re.findall(r"^\s*input\s+(\w+)[^\n]*?in\s*\[([^,\]]+),([^\]]+)\]", model, re.M)
    if len(inputs) != 2:
        raise SystemExit(f"the model has {len(inputs)} inputs; this draws maps of two")
    (x_name, *x_range), (y_name, *y_range) = inputs
    (x0, x1), (y0, y1) = map(float, x_range), map(float, y_range)
    across = lambda value: LEFT + (float(value) - x0) / (x1 - x0) * SIZE  # noqa: E731
    down = lambda value: TOP + SIZE - (float(value) - y0) / (y1 - y0) * SIZE  # noqa: E731

    with open(chosen.archive / "atlas.csv", encoding="utf-8") as file:
        cells = list(csv.DictReader(file))
    area = dict.fromkeys(COLOURS, 0.0)
    drawn = []
    for cell in cells:
        area[cell["label"]] += float(cell["relative_size"])
        left, right = across(cell["lo0"]), across(cell["hi0"])
        top, bottom = down(cell["hi1"]), down(cell["lo1"])
        drawn.append(
            f'<rect x="{left:.2f}" y="{top:.2f}" width="{right - left:.2f}" height="{bottom - top:.2f}" '
            f'fill="{COLOURS[cell["label"]]}"/>'
        )

    text = lambda x, y, what, more="": f'<text x="{x:.1f}" y="{y:.1f}" {more}>{escape(what)}</text>'  # noqa: E731
    parts = [
        text(LEFT, 30, title.group(2), f'font-size="17" font-weight="600" fill="{INK}"'),
        text(LEFT, 52, f"{len(cells)} regions, from one run with a budget of 640 evaluations", f'fill="{SOFT}"'),
        '<g stroke="#ffffff" stroke-width="1">' + "\n".join(drawn) + "</g>",
    ]
    for value in ticks(x0, x1):
        parts.append(text(across(value), TOP + SIZE + 20, f"{value:.3g}", f'text-anchor="middle" fill="{SOFT}"'))
    for value in ticks(y0, y1):
        parts.append(text(LEFT - 10, down(value) + 4, f"{value:.3g}", f'text-anchor="end" fill="{SOFT}"'))
    parts.append(text(LEFT + SIZE / 2, TOP + SIZE + 44, x_name, f'text-anchor="middle" fill="{INK}" font-weight="600"'))
    parts.append(text(18, TOP + SIZE / 2, y_name, f'fill="{INK}" font-weight="600"'))
    key = LEFT + SIZE + 34
    names = {"TRUSTED": "no evidence of a problem", "SUSPICIOUS": "evidence against the result", "UNKNOWN": "not enough evidence"}
    for row, (label, colour) in enumerate(COLOURS.items()):
        y = TOP + 12 + row * 62
        parts.append(f'<rect x="{key}" y="{y}" width="16" height="16" rx="3" fill="{colour}"/>')
        parts.append(text(key + 26, y + 13, f"{label}  {area[label] * 100:.0f}%", f'font-weight="600" fill="{INK}"'))
        parts.append(text(key + 26, y + 32, names[label], f'fill="{SOFT}"'))
    if chosen.curve:
        points = " ".join(
            f"{across(x):.1f},{down(y):.1f}" for x, y in (pair.split(",") for pair in chosen.curve.split())
        )
        y = TOP + 12 + 3 * 62
        parts.append(f'<polyline points="{points}" fill="none" stroke="#ffffff" stroke-width="5"/>')
        parts.append(f'<polyline points="{points}" fill="none" stroke="{INK}" stroke-width="2"/>')
        parts.append(f'<line x1="{key}" y1="{y + 8}" x2="{key + 16}" y2="{y + 8}" stroke="{INK}" stroke-width="2"/>')
        for line, words in enumerate(chosen.curve_label.split("|")):
            parts.append(text(key + 26, y + 13 + line * 19, words, f'fill="{INK if line == 0 else SOFT}"' + (' font-weight="600"' if line == 0 else "")))
    width, height = key + 250, TOP + SIZE + 64
    chosen.out.write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" '
        f'font-family="system-ui, -apple-system, Segoe UI, Helvetica, Arial, sans-serif" font-size="14">\n'
        f'<rect width="{width}" height="{height}" rx="8" fill="#ffffff"/>\n' + "\n".join(parts) + "\n</svg>\n",
        encoding="utf-8",
        newline="\n",
    )
    print(chosen.out)


if __name__ == "__main__":
    main()
