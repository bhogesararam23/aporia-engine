"use strict";
// Draw the recordings that record.py makes: one PNG for each scene, or an animated GIF.
// Reads them as JSON on standard input; the argument is the directory to write to.

const { execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
const { chromium } = require("playwright");

const PAGE = `<!doctype html><meta charset="utf-8"><style>
  body { margin: 0; background: #0d1117; }
  #window { display: inline-block; background: #0d1117; color: #e6edf3; padding: 0 18px 16px; }
  #bar { display: flex; align-items: center; gap: 8px; height: 38px; font: 13px "DejaVu Sans", sans-serif; color: #9da7b3; }
  #bar i { width: 11px; height: 11px; border-radius: 50%; background: #3d444d; }
  #bar span { margin-left: 8px; } #bar em { margin-left: auto; font-style: normal; }
  pre { margin: 0; font: 14px/20px "JetBrains Mono", "DejaVu Sans Mono", monospace; font-variant-ligatures: none; }
  .prompt { color: #7ee787; } .typed { color: #79c0ff; font-weight: 600; } .note { color: #9da7b3; font-style: italic; }
</style><div id="window"><div id="bar"><i></i><i></i><i></i><span id="title"></span><em id="speed"></em></div><pre id="screen"></pre></div>`;

// The screen is a list of lines; a line is a list of [style, text].
class Screen {
  constructor(columns) {
    this.columns = columns;
    this.lines = [[]];
  }
  write(style, text) {
    for (const part of text.split(/(\n)/)) {
      if (part === "\n") {
        this.lines.push([]);
        continue;
      }
      let rest = [...part];
      while (rest.length > 0) {
        const used = this.lines.at(-1).reduce((sum, run) => sum + [...run[1]].length, 0);
        if (used >= this.columns) {
          this.lines.push([]);
          continue;
        }
        this.lines.at(-1).push([style, rest.slice(0, this.columns - used).join("")]);
        rest = rest.slice(this.columns - used);
      }
    }
  }
  html(rows) {
    const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;");
    const lines = this.lines.slice(rows ? -rows : 0);
    while (rows && lines.length < rows) lines.push([]);
    return lines.map((line) => line.map(([style, text]) => `<span class="${style}">${escape(text)}</span>`).join("") || " ").join("\n");
  }
}

// The frames of a recording: what the screen holds and for how long, in seconds.
function frames(recording) {
  const screen = new Screen(recording.columns);
  const made = [];
  const rows = recording.animate ? recording.rows : 0;
  const frame = (seconds) => made.push({ html: screen.html(rows), seconds });
  for (const event of recording.events) {
    if (event.kind === "command" || event.kind === "in") {
      if (event.kind === "command") {
        if (screen.lines.at(-1).length > 0) screen.write("out", "\n");
        screen.write("prompt", "$ ");
      } else {
        frame(3.5); // time to read what is being answered
      }
      const text = event.text.trimEnd();
      for (let at = 0; at < text.length; at += 3) {
        screen.write("typed", text.slice(at, at + 3));
        frame(0.09);
      }
      frame(0.5);
      screen.write("out", "\n");
    } else if (event.kind === "hold") {
      frame(event.seconds);
    } else {
      // A turn appears on its own; other lines come three at a time, which keeps the file small.
      const lines = event.text.split(/(?<=\n)/);
      lines.forEach((line, at) => {
        screen.write(event.kind, line);
        const turn = /^  \[ok\]/.test(line);
        if (turn || at % 3 === 2 || at === lines.length - 1) frame(turn ? 0.8 : 0.3);
      });
    }
  }
  // A picture ends with its last line, not with the empty one after it.
  if (!recording.animate && screen.lines.at(-1).length === 0) screen.lines.pop();
  // The first frame is the finished screen, because it is all that a reader sees whose browser plays no
  // animations, and what a printed page shows.
  if (recording.animate) made.unshift({ html: screen.html(rows), seconds: 1 });
  return { made, last: screen.html(rows) };
}

const ffmpeg = (...rest) => execFileSync("ffmpeg", ["-y", "-loglevel", "error", ...rest], { stdio: "inherit" });

async function draw(page, recording, media) {
  const { made, last } = frames(recording);
  await page.setContent(PAGE);
  await page.evaluate(([title, speed, columns]) => {
    document.getElementById("title").textContent = title;
    document.getElementById("speed").textContent = speed;
    document.getElementById("screen").style.width = `${columns}ch`;
  }, [recording.title, recording.animate ? "real output, slowed down to be read" : "", recording.columns]);
  const window = page.locator("#window");
  const shot = async (html, file) => {
    await page.evaluate((text) => { document.getElementById("screen").innerHTML = text; }, html);
    await window.screenshot({ path: file });
  };
  if (!recording.animate) {
    const file = path.join(media, `${recording.name}.png`);
    const full = path.join(os.tmpdir(), `${recording.name}-${process.pid}.png`);
    await shot(last, full);
    ffmpeg("-i", full, "-vf", "split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none", file);
    fs.unlinkSync(full);
    return file;
  }
  const work = fs.mkdtempSync(path.join(os.tmpdir(), "frames-"));
  let list = "";
  for (const [index, { html, seconds }] of made.entries()) {
    const file = path.join(work, `${String(index).padStart(4, "0")}.png`);
    await shot(html, file);
    list += `file '${file}'\nduration ${seconds}\n`;
  }
  list += `file '${path.join(work, `${String(made.length - 1).padStart(4, "0")}.png`)}'\n`;
  fs.writeFileSync(path.join(work, "list.txt"), list);
  const file = path.join(media, `${recording.name}.gif`);
  ffmpeg("-f", "concat", "-safe", "0", "-i", path.join(work, "list.txt"),
    "-vf", "split[a][b];[a]palettegen=max_colors=32[p];[b][p]paletteuse=dither=none:diff_mode=rectangle",
    "-fps_mode", "vfr", file);
  fs.rmSync(work, { recursive: true });
  return `${file} (${made.length} frames, ${Math.round(made.reduce((sum, one) => sum + one.seconds, 0))} s)`;
}

(async () => {
  const recordings = JSON.parse(fs.readFileSync(0, "utf8"));
  const browser = await chromium.launch();
  try {
    await Promise.all(recordings.map(async (recording) => {
      const page = await browser.newPage({ deviceScaleFactor: recording.animate ? 1.25 : 2, viewport: { width: 1200, height: 900 } });
      console.log(await draw(page, recording, process.argv[2]));
    }));
  } finally {
    await browser.close();
  }
})();
