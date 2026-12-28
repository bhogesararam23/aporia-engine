"use strict";
// The page. All answers come from the engine, which is the program `aporia` in WebAssembly: quick questions are asked
// in this thread, and proofs in a worker, which can be stopped.

const $ = (id) => document.getElementById(id);
const make = (tag, more = {}, ...inside) => {
  const out = Object.assign(document.createElement(tag), more);
  out.append(...inside);
  return out;
};

const FIRST = `model stop "a car that reacts in one second stops within 50 m" {
  const gravity = 9.81 m/s^2

  input speed : km/h in [10, 120]
  input grip in [0.6, 0.8]  # 0.7 is a dry road

  let v = speed to m/s
  let distance = v * 1 s + v^2 / (2 * grip * gravity)

  # It is not true for every speed. Change 120 to 60.
  require distance <= 50 m
}
`;

// ---------------------------------------------------------------------------------------------------- the engine

/** An instance of the engine that takes a question and gives the answer. It also runs in the worker. */
function engine(module) {
  const { exports: e } = new WebAssembly.Instance(module, {});
  return (question) => {
    const bytes = new TextEncoder().encode(JSON.stringify(question));
    const room = e.aporia_room(bytes.length);
    new Uint8Array(e.memory.buffer, room, bytes.length).set(bytes);
    const at = e.aporia_ask(room, bytes.length);
    const length = new DataView(e.memory.buffer).getUint32(at, true);
    const answer = new TextDecoder().decode(new Uint8Array(e.memory.buffer, at + 4, length));
    e.aporia_done(at);
    return JSON.parse(answer);
  };
}

const WORKER = `"use strict"; ${engine}
let ask, module;
onmessage = ({ data }) => {
  if (data.module) { module = data.module; return; }
  let answer;
  try {
    ask ??= engine(module);
    answer = ask(data.question);
  } catch (error) {
    // What is left of its memory is not to be trusted. The next question gets a new one.
    ask = undefined;
    answer = { error: "the engine stopped: " + error.message };
  }
  postMessage({ id: data.id, answer });
};`;

let ask;
let module;
let worker;
let asked = 0;
const waiting = new Map();

async function start() {
  const packed = Uint8Array.from(atob($("engine").textContent), (c) => c.charCodeAt(0));
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  module = await WebAssembly.compile(await new Response(stream).arrayBuffer());
  ask = engine(module);
}

function newWorker() {
  const url = URL.createObjectURL(new Blob([WORKER], { type: "text/javascript" }));
  worker = new Worker(url);
  URL.revokeObjectURL(url);
  worker.postMessage({ module });
  worker.onmessage = ({ data }) => {
    waiting.get(data.id)?.(data.answer);
    waiting.delete(data.id);
  };
}

/** Ask the worker. An older question that is still being answered is given up. */
function askSlowly(question) {
  if (waiting.size) {
    worker.terminate();
    waiting.clear();
    worker = undefined;
  }
  if (!worker) newWorker();
  const id = ++asked;
  return new Promise((resolve) => {
    waiting.set(id, resolve);
    worker.postMessage({ id, question });
  });
}

// ---------------------------------------------------------------------------------------------------- the editor

const text = $("text");
const shown = $("shown");
let notes = [];
let found = null;
let chosen = 0;
let timer;
let slow;

function draw() {
  const words = text.value;
  const cuts = new Set([0, words.length]);
  const colours = ask({ ask: "colours", text: words });
  for (const [from, to] of colours) cuts.add(from).add(to);
  for (const n of notes) cuts.add(Math.min(n.from, words.length)).add(Math.min(n.to, words.length));
  const all = [...cuts].sort((a, b) => a - b);
  let c = 0;
  const parts = [];
  for (let i = 0; i + 1 < all.length; i++) {
    const [from, to] = [all[i], all[i + 1]];
    while (c < colours.length && colours[c][1] <= from) c++;
    const colour = c < colours.length && colours[c][0] <= from ? colours[c][2] : "";
    const note = notes.find((n) => n.from <= from && to <= n.to);
    const names = `${colour} ${note ? `note ${note.kind}` : ""}`.trim();
    const piece = words.slice(from, to);
    parts.push(names ? make("span", { className: names, textContent: piece }) : piece);
  }
  shown.replaceChildren(...parts, "\n");
  const kinds = new Map();
  for (const n of notes) kinds.set(lineOf(n.from), n.kind);
  const count = words.split("\n").length;
  const sign = { proven: "✓", false: "✗", error: "✗" };
  $("lines").replaceChildren(
    ...Array.from({ length: count }, (_, i) =>
      make("div", { className: kinds.get(i) ?? "", textContent: sign[kinds.get(i)] ?? String(i + 1) }),
    ),
  );
  follow();
}

const lineOf = (at) => text.value.slice(0, at).split("\n").length - 1;

function follow() {
  shown.scrollTop = $("lines").scrollTop = text.scrollTop;
  shown.scrollLeft = text.scrollLeft;
}

/** `This` in a sentence as code, without its marks. */
const marked = (words) => words.replaceAll("**", "").split("`").map((part, i) => (i % 2 ? make("code", { textContent: part }) : part));

/** Say what is under the cursor, or what is wrong there. */
function explain() {
  const at = text.selectionStart;
  const here = notes.find((n) => n.from <= at && at <= n.to && ["error", "warning"].includes(n.kind)) ?? notes.find((n) => n.kind === "error");
  if (here) {
    const line = make("strong", { textContent: `line ${lineOf(here.from) + 1}: ` });
    $("help").replaceChildren(make("span", { className: "wrong" }, line, here.text));
    return;
  }
  const said = ask({ ask: "hover", text: text.value, at });
  const [, code, rest] = /^```aporia\n([\s\S]*?)\n```\n?([\s\S]*)$/.exec(said?.words ?? "") ?? [];
  $("help").replaceChildren(
    ...(code ? [make("code", { textContent: code }), "\n", ...marked(rest)] : marked(said?.words ?? "Put the cursor on a word, and it is explained here.")),
  );
}

function changed() {
  notes = ask({ ask: "messages", text: text.value });
  found = null;
  draw();
  explain();
  clearTimeout(timer);
  // The proof of the old text is given up without an answer, and its timer would still speak.
  clearTimeout(slow);
  if (notes.some((n) => n.kind === "error")) {
    answered({ error: "It does not say anything yet that could be proven. The message is below the text." });
    return;
  }
  $("state").textContent = "Proving…";
  timer = setTimeout(prove, 250);
}

async function prove() {
  const words = text.value;
  const begun = performance.now();
  slow = setTimeout(() => ($("state").textContent = "Still proving… change the text to stop it"), 3000);
  const past = () => (performance.now() - begun) / 1000;
  // Most is seen with few boxes. What is still open is looked at more closely while one reads.
  let answer = await askSlowly({ ask: "prove", text: words, boxes: 1500 });
  if (words !== text.value) return;
  answered(answer, past());
  if (answer.rules?.some((r) => r.state !== "proven")) {
    $("state").textContent += ", looking closer…";
    answer = await askSlowly({ ask: "prove", text: words, boxes: 20000 });
    if (words !== text.value) return;
    answered(answer, past(), chosen);
  }
  clearTimeout(slow);
}

/** Put words in, so that they can be taken back like typed ones. */
function put(from, to, words) {
  text.setSelectionRange(from, to);
  // It is old, and the only way that keeps the history of a text field.
  if (!document.execCommand(words ? "insertText" : "delete", false, words)) {
    text.setRangeText(words, from, to, "end");
    text.dispatchEvent(new Event("input"));
  }
}

function replace(words) {
  text.focus();
  put(0, text.value.length, words);
  text.setSelectionRange(0, 0);
  text.scrollTop = 0;
}

// Words to complete.
let offers = [];
let picked = 0;

function offer(force) {
  const at = text.selectionStart;
  const begun = /[\p{L}_][\p{L}\p{N}_]*$/u.exec(text.value.slice(0, at))?.[0] ?? "";
  const all = begun || force ? ask({ ask: "offers", text: text.value, at }) : [];
  offers = all.filter((o) => o.word.startsWith(begun) && o.word !== begun).slice(0, 8);
  picked = 0;
  offers.begun = begun;
  showOffers();
}

function showOffers() {
  const list = $("offers");
  list.hidden = !offers.length;
  if (!offers.length) return;
  const at = text.selectionStart - offers.begun.length;
  const start = text.value.lastIndexOf("\n", at - 1) + 1;
  const range = document.createRange();
  // The width of a character, from the first line that has one.
  range.selectNodeContents($("shown"));
  const pen = document.createElement("canvas").getContext("2d");
  pen.font = getComputedStyle(text).font;
  const left = 4 + pen.measureText(text.value.slice(start, at)).width - text.scrollLeft;
  list.style.left = `${Math.max(0, Math.min(left, $("paper").clientWidth - 345))}px`;
  list.style.top = `${12 + (lineOf(at) + 1) * 22 - text.scrollTop}px`;
  list.replaceChildren(
    ...offers.map((o, i) => {
      const item = make("li", { role: "option" }, o.word, make("span", { textContent: o.form || o.what }));
      item.setAttribute("aria-selected", i === picked);
      item.onmousedown = (event) => {
        event.preventDefault();
        picked = i;
        take();
      };
      return item;
    }),
  );
}

function take() {
  const o = offers[picked];
  const at = text.selectionStart;
  const begun = offers.begun.length;
  offers = [];
  showOffers();
  put(at - begun, at, o.word + (o.what === "function" ? "(" : ""));
}

text.addEventListener("input", (event) => {
  changed();
  if (event.inputType === "insertText" && event.data?.length === 1) offer(false);
  else if (offers.length) offer(false);
});
text.addEventListener("scroll", follow);
text.addEventListener("blur", () => {
  offers = [];
  showOffers();
});
document.addEventListener("selectionchange", () => {
  if (document.activeElement === text && ask) explain();
});
text.addEventListener("keydown", (event) => {
  if (offers.length) {
    const move = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (move) {
      picked = (picked + move + offers.length) % offers.length;
      showOffers();
    } else if (event.key === "Tab" || event.key === "Enter") {
      take();
    } else if (event.key === "Escape") {
      offers = [];
      showOffers();
    } else {
      return;
    }
    event.preventDefault();
  } else if (event.key === " " && event.ctrlKey) {
    event.preventDefault();
    offer(true);
  } else if (event.key === "Enter" && !event.isComposing) {
    const at = text.selectionStart;
    const line = text.value.slice(text.value.lastIndexOf("\n", at - 1) + 1, at);
    event.preventDefault();
    put(at, text.selectionEnd, `\n${/^ */.exec(line)[0]}${/\{\s*$/.test(line) ? "  " : ""}`);
  }
});

// ---------------------------------------------------------------------------------------------------- the answer

const READING = { real: "in the real numbers", binary64: "as binary64 calculates" };
const SIGN = { proven: "✓", false: "✗", open: "?" };
const percent = (v) => (v > 0 && v < 0.0001 ? "under 0.01%" : v < 1 && v > 0.9999 ? "over 99.99%" : `${+(v * 100).toFixed(2)}%`);

const sentence = (words) => words[0].toUpperCase() + words.slice(1);

function answered(answer, seconds, keep) {
  found = answer.error ? null : answer;
  $("more").hidden = $("picture").hidden = !found;
  $("extra").hidden = true;
  $("rules").replaceChildren();
  if (!found) {
    $("state").textContent = answer.error;
    return;
  }
  $("words").textContent = found.words;
  const groups = [];
  for (const r of found.rules) (groups[r.index] ??= []).push(r);
  const worst = (g) => g.find((r) => r.state === "false") ?? g.find((r) => r.state === "open") ?? g[0];
  const shown = groups.filter(Boolean);
  chosen = keep ?? Math.max(0, shown.findIndex((g) => worst(g).state !== "proven"));
  $("rules").replaceChildren(
    ...shown.map((group, i) => {
      const r = worst(group);
      const all = group.every((x) => x.state === "proven");
      const where = group.length > 1 && !all && group[0].state !== r.state ? ` ${READING[r.reading]}` : "";
      const head = all ? "proven for every input" : r.state === "false" ? `false for some input${where}` : `not decided${where}`;
      const numbers = !all && found.inputs.every((p) => Number.isFinite(p.lo) && Number.isFinite(p.hi));
      const card = make(
        "button",
        { type: "button", className: `rule ${r.state}` },
        make("code", { textContent: r.rule }),
        make("b", { textContent: `${SIGN[r.state]} ${head}` }),
      );
      if (!all) {
        card.append(`${sentence(r.because)}. `, make("span", { className: "next", textContent: `${sentence(r.next)}.` }));
        if (numbers) card.append(make("span", { className: "next", textContent: ` It holds for ${percent(r.holds)} of the range.` }));
      }
      card.onclick = () => {
        chosen = i;
        press();
        if (r.from !== null) {
          text.focus();
          text.setSelectionRange(r.from, r.from);
        }
      };
      return card;
    }),
  );
  found.groups = shown;
  notes = [...notes.filter((n) => ["error", "warning"].includes(n.kind))];
  for (const group of shown) {
    const r = worst(group);
    const end = r.from === null ? 0 : text.value.indexOf("\n", r.from);
    if (r.from !== null) notes.push({ from: r.from, to: end < 0 ? text.value.length : end, kind: r.state, text: r.because ?? "" });
  }
  draw();
  const good = shown.filter((g) => g.every((r) => r.state === "proven")).length;
  $("state").textContent = `${good} of ${shown.length} ${shown.length === 1 ? "rule" : "rules"} proven, in ${seconds < 0.1 ? "less than 0.1" : seconds.toFixed(1)} s`;
  press();
}

function press() {
  [...$("rules").children].forEach((card, i) => card.setAttribute("aria-pressed", i === chosen));
  const group = found.groups[chosen];
  picture.rule = group.find((r) => r.state === "false") ?? group.find((r) => r.state === "open") ?? group[0];
  prepare();
}

// ---------------------------------------------------------------------------------------------------- the picture

const picture = { rule: null, x: 0, y: 1, at: [] };
const PAD = { left: 62, right: 14, top: 10, bottom: 40 };

/** A range as numbers from 0 to 1, also one without an end, and the way back. */
function scale({ lo, hi }) {
  lo = Number(lo);
  hi = Number(hi);
  if (Number.isFinite(lo) && Number.isFinite(hi)) {
    return { to: (v) => (v - lo) / (hi - lo || 1), back: (t) => lo + t * (hi - lo) };
  }
  if (Number.isFinite(lo)) return { to: (v) => (v === Infinity ? 1 : (v - lo) / (1 + v - lo)), back: (t) => lo + t / (1 - t) };
  if (Number.isFinite(hi)) return { to: (v) => (v === -Infinity ? 0 : 1 / (1 + hi - v)), back: (t) => hi + 1 - 1 / t };
  return { to: (v) => 0.5 + Math.atan(v) / Math.PI, back: (t) => Math.tan((t - 0.5) * Math.PI) };
}

const number = (v) => {
  v = Number(v);
  if (!Number.isFinite(v)) return v > 0 ? "∞" : "-∞";
  return v !== 0 && (Math.abs(v) >= 1e6 || Math.abs(v) < 1e-3) ? v.toExponential(2) : String(+v.toPrecision(4));
};

function prepare() {
  const { inputs } = found;
  $("picture").hidden = !inputs.length;
  if (!inputs.length) return;
  if (picture.names !== inputs.map((p) => p.name).join()) {
    picture.names = inputs.map((p) => p.name).join();
    picture.x = 0;
    picture.y = inputs.length > 1 ? 1 : -1;
    picture.at = [];
  }
  inputs.forEach((p, i) => (picture.at[i] ??= p.choices ? Number(p.choices[0]) : p.whole ? Math.round(scale(p).back(0.5)) : scale(p).back(0.5)));
  // A counterexample is shown where it is.
  const { point } = picture.rule;
  if (point && inputs.length > 2 && picture.seen !== point) picture.at = point.map(Number);
  picture.seen = point;
  $("mark").hidden = !point;

  const axis = (which) => {
    const select = make("select", { onchange: () => {
      const other = which === "x" ? "y" : "x";
      if (picture[other] === +select.value) picture[other] = picture[which];
      picture[which] = +select.value;
      prepare();
    } });
    inputs.forEach((p, i) => select.append(make("option", { value: i, textContent: p.name, selected: i === picture[which] })));
    return make("label", {}, which === "x" ? "across " : "up ", select);
  };
  const reading = `${READING[picture.rule.reading]}`;
  $("axes").replaceChildren(make("strong", { textContent: `Where it holds, ${reading}` }), ...(inputs.length > 2 ? [axis("x"), axis("y")] : []));
  $("others").replaceChildren(
    ...inputs.flatMap((p, i) => {
      if (i === picture.x || i === picture.y) return [];
      const s = scale(p);
      const value = make("output", { textContent: `${number(picture.at[i])} ${p.unit}` });
      const slider = make("input", { type: "range", min: 0, max: p.choices ? p.choices.length - 1 : 1000 });
      slider.value = p.choices ? p.choices.map(Number).indexOf(picture.at[i]) : s.to(picture.at[i]) * 1000;
      slider.oninput = () => {
        const v = p.choices ? Number(p.choices[slider.value]) : s.back(Math.min(slider.value / 1000, 0.9999));
        picture.at[i] = p.whole ? Math.round(v) : v;
        value.textContent = `${number(picture.at[i])} ${p.unit}`;
        paint();
      };
      return [make("label", {}, `${p.name} `, slider, value)];
    }),
  );
  paint();
}

/** The parts that the plane of the picture goes through. */
function* cut() {
  const { inputs } = found;
  for (const part of picture.rule.parts) {
    const inside = inputs.every((_, i) => i === picture.x || i === picture.y || (Number(part[2 * i]) <= picture.at[i] && picture.at[i] <= Number(part[2 * i + 1])));
    if (inside) yield part;
  }
}

function paint() {
  const canvas = $("canvas");
  const { x, y } = picture;
  const { inputs } = found;
  const dots = window.devicePixelRatio || 1;
  canvas.style.height = y < 0 ? "110px" : "300px";
  const [width, height] = [canvas.clientWidth, canvas.clientHeight];
  if (!width) return;
  canvas.width = width * dots;
  canvas.height = height * dots;
  const pen = canvas.getContext("2d");
  pen.scale(dots, dots);
  const css = getComputedStyle(document.documentElement);
  const colour = (name) => css.getPropertyValue(`--${name}`).trim();
  const area = { left: PAD.left, top: PAD.top, width: width - PAD.left - PAD.right, height: height - PAD.top - PAD.bottom };
  const [sx, sy] = [scale(inputs[x]), y < 0 ? null : scale(inputs[y])];
  const px = (v) => area.left + sx.to(Number(v)) * area.width;
  const py = (v) => area.top + (1 - sy.to(Number(v))) * area.height;

  // Lines at an angle, so that "false" can be told from "holds" without colours.
  const tile = document.createElement("canvas");
  tile.width = tile.height = 8 * dots;
  const small = tile.getContext("2d");
  small.scale(dots, dots);
  small.fillStyle = colour("bad");
  small.fillRect(0, 0, 8, 8);
  small.strokeStyle = colour("surface");
  small.globalAlpha = 0.45;
  small.lineWidth = 2;
  small.beginPath();
  for (const d of [-8, 0, 8]) {
    small.moveTo(d, 8);
    small.lineTo(d + 8, 0);
  }
  small.stroke();
  const hatched = pen.createPattern(tile, "repeat");
  hatched.setTransform(new DOMMatrix().scale(1 / dots));
  const fill = { 1: colour("good"), "-1": hatched, 0: colour("open") };

  picture.places = [];
  for (const part of cut()) {
    let [a, b] = [px(part[2 * x]), px(part[2 * x + 1])];
    let [c, d] = y < 0 ? [area.top, area.top + area.height] : [py(part[2 * y + 1]), py(part[2 * y])];
    const thin = (p) => p.choices || p.whole;
    // A value of its own is a stripe, and not a line that nobody sees.
    if (thin(inputs[x]) && a === b) [a, b] = [a - 4, b + 4];
    if (y >= 0 && thin(inputs[y]) && c === d) [c, d] = [c - 4, d + 4];
    pen.fillStyle = fill[part.at(-1)];
    // Half a point more, or the seams between neighbours would show.
    pen.fillRect(a, c, Math.max(b - a, 1) + 0.4, Math.max(d - c, 1) + 0.4);
    picture.places.push([a, b, c, d, part]);
  }

  pen.fillStyle = colour("quiet");
  pen.strokeStyle = colour("line");
  pen.font = "12px system-ui, sans-serif";
  pen.strokeRect(area.left, area.top, area.width, area.height);
  const ticks = (p, s) => (p.choices ? p.choices.map(Number) : [0, 0.25, 0.5, 0.75, 1].map((t) => (t === 0 ? p.lo : t === 1 ? p.hi : s.back(t))));
  pen.textBaseline = "top";
  let last = -Infinity;
  for (const v of ticks(inputs[x], sx)) {
    const words = number(v);
    const wide = pen.measureText(words).width;
    const at = Math.min(Math.max(px(v), area.left + wide / 2 - 10), width - wide / 2 - 2);
    if (at - wide / 2 < last + 8) continue;
    last = at + wide / 2;
    pen.textAlign = "center";
    pen.fillText(words, at, area.top + area.height + 5);
  }
  const named = (p) => (p.unit ? `${p.name} in ${p.unit}` : p.name);
  pen.fillStyle = colour("text");
  pen.fillText(named(inputs[x]), area.left + area.width / 2, area.top + area.height + 21);
  if (y >= 0) {
    pen.textAlign = "right";
    pen.textBaseline = "middle";
    pen.fillStyle = colour("quiet");
    for (const v of ticks(inputs[y], sy)) pen.fillText(number(v), area.left - 6, Math.min(Math.max(py(v), 8), area.top + area.height - 4));
    pen.save();
    pen.translate(9, area.top + area.height / 2);
    pen.rotate(-Math.PI / 2);
    pen.textAlign = "center";
    pen.fillStyle = colour("text");
    pen.fillText(named(inputs[y]), 0, 0);
    pen.restore();
  }
  const { point } = picture.rule;
  if (point) {
    pen.beginPath();
    pen.arc(px(point[x]), y < 0 ? area.top + area.height / 2 : py(point[y]), 5, 0, 7);
    pen.fillStyle = colour("surface");
    pen.strokeStyle = colour("text");
    pen.lineWidth = 2;
    pen.fill();
    pen.stroke();
  }
  Object.assign(picture, { area, sx, sy });
  const r = picture.rule;
  canvas.setAttribute("aria-label", `Where ${r.rule} holds. ${r.state === "proven" ? "Everywhere." : `${r.because}. ${r.next}.`}`);
}

function point(event) {
  const { area, places, sx, sy, x, y } = picture;
  const box = $("canvas").getBoundingClientRect();
  const [a, b] = [event.clientX - box.left, event.clientY - box.top];
  const tip = $("tip");
  const inside = area && a >= area.left && a <= area.left + area.width && b >= area.top && b <= area.top + area.height;
  tip.hidden = !inside;
  if (!inside) return;
  const { inputs } = found;
  const here = places.findLast(([l, r, t, d]) => l <= a && a <= r && t <= b && b <= d);
  const words = here ? { 1: "✓ holds", "-1": "✗ false", 0: "? undecided" }[here[4].at(-1)] : "";
  const value = (i, v) => `${inputs[i].name} = ${number(inputs[i].whole ? Math.round(v) : v)}${inputs[i].unit ? ` ${inputs[i].unit}` : ""}`;
  const rows = [value(x, sx.back((a - area.left) / area.width))];
  if (y >= 0) rows.push(value(y, sy.back(1 - (b - area.top) / area.height)));
  tip.textContent = [words, ...rows].join("\n");
  tip.style.left = `${Math.min(a + 14, box.width - tip.offsetWidth - 4)}px`;
  tip.style.top = `${Math.max(0, b - tip.offsetHeight - 8)}px`;
}
$("canvas").addEventListener("pointermove", point);
$("canvas").addEventListener("pointerdown", point);
$("canvas").addEventListener("pointerleave", () => ($("tip").hidden = true));

// ---------------------------------------------------------------------------------------------------- links and files

const base64 = (bytes) => btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const through = async (bytes, stream) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer());

async function link(words) {
  const packed = await through(new TextEncoder().encode(words), new CompressionStream("deflate-raw"));
  return `${location.href.replace(/#.*$/, "")}#m=${base64(packed)}`;
}

async function fromLink() {
  const packed = /^#m=([\w-]+)$/.exec(location.hash)?.[1];
  if (!packed) return null;
  try {
    const bytes = Uint8Array.from(atob(packed.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));
    const reader = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw")).getReader();
    // A short link can hold a very long text.
    const parts = [];
    for (let size = 0; ; ) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.length;
      if (size > 200000) throw new Error("too long");
      parts.push(value);
    }
    return await new Blob(parts).text();
  } catch {
    $("help").textContent = "The model in this link cannot be read, so here is the first example.";
    return null;
  }
}

const say = (button, words) => {
  const before = button.dataset.words ?? button.textContent;
  button.dataset.words = before;
  button.textContent = words;
  setTimeout(() => (button.textContent = before), 1500);
};

$("share").onclick = async () => {
  const url = await link(text.value);
  history.replaceState(null, "", url);
  try {
    await navigator.clipboard.writeText(url);
    say($("share"), "Copied");
  } catch {
    say($("share"), "It is in the address bar");
  }
};

$("format").onclick = () => {
  const answer = ask({ ask: "format", text: text.value });
  if (answer.error) say($("format"), "It cannot be read yet");
  else if (answer === text.value) say($("format"), "It is formatted");
  else replace(answer);
};

function save(name, words) {
  const url = URL.createObjectURL(new Blob([words], { type: "text/plain" }));
  make("a", { href: url, download: name }).click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

document.querySelectorAll("[data-get]").forEach((button) => {
  button.onclick = async () => {
    const what = button.dataset.get;
    const name = /\bmodel\s+(\w+)/.exec(text.value)?.[1] ?? "model";
    if (what === "model") return save(`${name}.ap`, text.value);
    say(button, "…");
    const answer = await askSlowly({ ask: what, text: text.value });
    const wrong = answer.error;
    if (what === "examine" || wrong) {
      $("extra").textContent = wrong ?? answer;
      $("extra").hidden = false;
    } else {
      save(what === "lean" ? `${name}.lean` : `${name}.certificate.json`, answer);
    }
  };
});

// ---------------------------------------------------------------------------------------------------- begin

async function begin() {
  try {
    await start();
  } catch (error) {
    $("state").textContent = `This browser cannot run the engine (${error.message}). A current version of Firefox, Chrome, Edge or Safari can.`;
    return;
  }
  $("version").textContent = `Version ${ask({ ask: "version" })}`;
  const laws = ask({ ask: "laws" });
  const fields = new Map();
  for (const law of laws) {
    if (!fields.has(law.field)) fields.set(law.field, make("optgroup", { label: law.field }));
    fields.get(law.field).append(make("option", { value: law.id, textContent: law.name }));
  }
  $("law").append(...fields.values());
  $("law").onchange = () => {
    const law = laws.find((l) => l.id === $("law").value);
    replace(law ? law.text : FIRST);
  };
  const open = async () => {
    text.value = (await fromLink()) ?? FIRST;
    changed();
  };
  window.addEventListener("hashchange", open);
  new ResizeObserver(() => found && paint()).observe($("plot"));
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => found && paint());
  await open();
}
begin();
