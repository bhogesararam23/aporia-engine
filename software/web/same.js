// The engine of the page against the program: every law of the catalogue, and the answers have to be the same words.
//
//   python3 build.py && node same.js ../target/release/aporia
"use strict";

const { execFile } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const zlib = require("node:zlib");

const BOXES = 60;
const program = path.resolve(process.argv[2] ?? path.join(__dirname, "../target/release/aporia"));
const page = fs.readFileSync(path.join(__dirname, "../target/web/aporia.html"), "utf8");
const packed = /id="engine">([^<]+)</.exec(page)[1];
const { exports: e } = new WebAssembly.Instance(new WebAssembly.Module(zlib.gunzipSync(Buffer.from(packed, "base64"))), {});

function ask(question) {
  const bytes = Buffer.from(JSON.stringify(question));
  const room = e.aporia_room(bytes.length);
  new Uint8Array(e.memory.buffer).set(bytes, room);
  const at = e.aporia_ask(room, bytes.length);
  const length = new DataView(e.memory.buffer).getUint32(at, true);
  const answer = JSON.parse(Buffer.from(e.memory.buffer, at + 4, length).toString());
  e.aporia_done(at);
  return answer;
}

const native = (text) => new Promise((done) => {
  const child = execFile(program, ["prove", "-", "--boxes", String(BOXES)], { maxBuffer: 1 << 26 }, (_, out) => done(out));
  child.stdin.end(text);
});

(async () => {
  const laws = ask({ ask: "laws" });
  const other = [];
  for (let i = 0; i < laws.length; i += 3) {
    // The program answers for some in other processes while this one thinks about the same.
    const some = laws.slice(i, i + 3);
    const theirs = some.map((law) => native(law.text));
    await new Promise(setImmediate);
    const ours = some.map((law) => ask({ ask: "prove", text: law.text, boxes: BOXES }).words);
    (await Promise.all(theirs)).forEach((words, k) => words === ours[k] || other.push([some[k].id, words, ours[k]]));
  }
  for (const [id, theirs, ours] of other) console.log(`${id}\n--- the program\n${theirs}\n--- the page\n${ours}`);
  console.log(`${laws.length - other.length} of ${laws.length} laws have the same answer in the page`);
  process.exit(other.length || laws.length < 100 ? 1 : 0);
})();
