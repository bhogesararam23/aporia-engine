// Somebody uses the page: they type, are told what is wrong, follow the advice, look at the picture and pass on a link.
//
//   python3 build.py && node test.js [chromium|firefox|webkit]
"use strict";

const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const playwright = require("playwright");

const FILE = path.resolve(__dirname, "../target/web/aporia.html");
const which = process.argv[2] ?? "chromium";

(async () => {
  const browser = await playwright[which].launch();
  const context = await browser.newContext({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
  const page = await context.newPage();
  const wrong = [];
  page.on("pageerror", (e) => wrong.push(e.message));
  page.on("request", (r) => /^(file|blob|data):/.test(r.url()) || wrong.push(`a request to ${r.url()}`));
  const state = (what) => page.waitForFunction((w) => new RegExp(w).test(document.getElementById("state").textContent), what);
  const write = async (words) => {
    await page.fill("#text", words);
    await state("^Proving|yet");
  };
  const read = (id) => page.textContent(`#${id}`);

  await page.goto(pathToFileURL(FILE).href);
  await state("0 of 1 rule proven, in [\\d.]+ s$");
  assert.match(await read("rules"), /✗ false for some input.*For speed in \[10, 6\d\] it is proven/s);

  // The advice is followed by typing.
  await page.fill("#text", (await page.inputValue("#text")).replace("[10, 120]", "[10, 60]"));
  await state("1 of 1 rule proven");
  assert.match(await read("rules"), /✓ proven for every input/);
  assert.equal(await page.textContent("#lines .proven"), "✓");

  // A mistake, with its place.
  await write("model m {\n  input x in [0, 1]\n  let y = z\n  require y <= 1\n}\n");
  assert.match(await read("help"), /^line 3: .*z/);
  assert.equal(await page.locator(".note.error").textContent(), "z");

  // Completion with the keyboard, and what a word means.
  await write("model m {\n  input width : m in [0, 1]\n  let y = \n  require width <= 2 m\n}\n");
  await page.evaluate(() => {
    const at = document.getElementById("text").value.indexOf("= \n") + 2;
    document.getElementById("text").focus();
    document.getElementById("text").setSelectionRange(at, at);
  });
  await page.keyboard.type("sq");
  await page.waitForSelector("#offers:not([hidden])");
  assert.match(await read("offers"), /^sqrt/);
  await page.keyboard.press("Tab");
  await page.keyboard.type("wi");
  await page.keyboard.press("Enter");
  await page.keyboard.type(" / 1 m)");
  assert.match(await page.inputValue("#text"), /let y = sqrt\(width \/ 1 m\)/);
  await state("1 of 1 rule proven");
  await page.keyboard.press("ArrowLeft");
  for (let i = 0; i < 8; i++) await page.keyboard.press("ArrowLeft");
  await page.waitForFunction(() => /^input width : m in \[0, 1\]\nIn m\./.test(document.getElementById("help").textContent));

  // A single input, and one number at which it is false.
  await write("model m {\n  input x in [-1, 1]\n  require abs(x) > 0\n}\n");
  await state("0 of 1 rule proven, in [\\d.]+ s$|less than 0.1 s$");
  assert.match(await read("rules"), /It is false at x = 0, although not for everything around it/);
  assert.ok(await page.isVisible("#mark"));

  // More inputs than a picture has directions, one of them without an end.
  await write("model m {\n  input a in [0, 2]\n  input b in [0, inf)\n  input n : count in [1, 5]\n  require a * n + b + 1 >= a\n  require a * n <= b + 3\n}\n");
  await state("1 of 2 rules proven, in .* s$");
  assert.equal(await page.locator("#others input").count(), 1);
  const colour = () => page.evaluate(() => {
    const canvas = document.getElementById("canvas");
    const pen = canvas.getContext("2d");
    return [...pen.getImageData(canvas.width * 0.93, canvas.height * 0.8, 1, 1).data].slice(0, 3).join();
  });
  await page.locator("#others input").fill("0");
  const low = await colour();
  await page.locator("#others input").fill("1000");
  assert.notEqual(await colour(), low, "with n = 5 the corner is false, and with n = 1 it is not");
  const box = await page.locator("#canvas").boundingBox();
  await page.mouse.move(box.x + box.width * 0.93, box.y + box.height * 0.8);
  assert.match(await read("tip"), /^✗ false\na = [\d.]+\nb = [\d.]+$/);

  // Words from a model are words, whatever they look like.
  await write('model m "<img src=x onerror=alert(1)>" {\n  input x in [0, 1]\n  require x <= 1 "<b>bold</b>"\n}\n');
  await state("1 of 1 rule proven");
  assert.match(await read("rules"), /<b>bold<\/b>/);
  assert.equal(await page.locator("#rules b b, #shown img").count(), 0);

  // The same model again from its link, and a link that is broken.
  const words = "model θ {\n  input x in [0, 1]  # ≤ 1\n  require x ≤ 1\n}\n";
  await write(words);
  await page.click("#share");
  await page.waitForFunction(() => location.hash.startsWith("#m="));
  const url = page.url();
  const other = await context.newPage();
  await other.goto(url);
  await other.waitForFunction(() => /1 of 1/.test(document.getElementById("state").textContent));
  assert.equal(await other.inputValue("#text"), words);
  await other.goto(`${url.replace(/#.*/, "")}#m=nonsense`);
  await other.reload();
  await other.waitForFunction(() => /rule proven/.test(document.getElementById("state").textContent));
  assert.match(await other.inputValue("#text"), /^model stop/);

  // Formatting, a law, and the files.
  await write("model m{\ninput x in [0,1]\nrequire x<=1\n}");
  await page.click("#format");
  assert.equal(await page.inputValue("#text"), "model m {\n  input x in [0, 1]\n  require x <= 1\n}\n");
  await page.selectOption("#law", "amdahl-law");
  await state("(\\d+) of \\1 rules? proven");
  await page.click("summary");
  await page.click("[data-get=examine]");
  await page.waitForSelector("#extra:not([hidden])");
  assert.match(await read("extra"), /for every/);
  const [download] = await Promise.all([page.waitForEvent("download"), page.click("[data-get=certificate]")]);
  assert.match(download.suggestedFilename(), /\.certificate\.json$/);
  const certificate = path.join(path.dirname(FILE), "from-the-page.json");
  await download.saveAs(certificate);
  assert.ok(JSON.parse(fs.readFileSync(certificate, "utf8")).model);

  // Until here nothing was asked of the network. The browser forbids what the page promises not to do.
  assert.deepEqual(wrong, []);
  const stopped = [];
  page.on("requestfailed", (r) => stopped.push(r.failure().errorText));
  page.on("response", (r) => wrong.push(`an answer from ${r.url()}`));
  const sent = await page.evaluate(() => fetch("https://example.com/").then(() => "sent", () => "forbidden"));
  assert.equal(sent, "forbidden");
  const image = await page.evaluate(() => new Promise((done) => {
    const i = new Image();
    i.onload = () => done("sent");
    i.onerror = () => done("forbidden");
    i.src = "https://example.com/a.png";
  }));
  assert.equal(image, "forbidden");
  // Not because there is no network, but because of the policy of the page.
  assert.ok(stopped.every((why) => /csp|blocked/i.test(why)), stopped.join());
  assert.deepEqual(wrong.filter((w) => !w.startsWith("a request to https://example.com")), []);
  await browser.close();
  console.log(`${which}: the page does what it says`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
