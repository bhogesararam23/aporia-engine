// Durations cut to a number of decimals, against integer arithmetic on the milliseconds.
// usage: node humanize-duration.cjs PROJECT
const { resolve } = require("node:path");
const humanize = require(resolve(process.argv[2], "humanize-duration.js"));

let cases = 0;
const wrong = [];
function expect(name, wanted, duration, options) {
    cases += 1;
    let got;
    try { got = humanize(duration, options); } catch (error) { got = String(error); }
    if (got !== wanted) wrong.push(name);
}
/** `value` thousandths, cut and not rounded to `places` decimals, as the package writes it. */
function cut(value, places) {
    const scale = 10 ** (3 - places);
    const number = Number(`${Math.floor(value / scale)}e-${places}`);
    return `${number} ${number === 1 ? "second" : "seconds"}`;
}
for (let ms = 1; ms < 5000; ms += 1) {
    for (const places of [1, 2, 3]) {
        expect(`${ms} ms to ${places}`, cut(ms, places), ms, { units: ["s"], maxDecimalPoints: places });
    }
}
for (const [wanted, duration, options] of [
    ["1 minute, 37.676 seconds", 97676, {}],
    ["3 seconds", 3000, {}],
    ["0 seconds", 0, {}],
    ["1 hour, 1 minute", 3660000, {}],
    ["3 heures", 10800000, { language: "fr" }],
    ["1 hour", 3600000, { maxDecimalPoints: 2 }],
    ["1 day", 86400000, { largest: 1 }],
    ["1 second", 1200, { round: true }],
    ["2 seconds", 1600, { round: true }],
    ["8,12 secondes", 8123.456, { maxDecimalPoints: 2, language: "fr" }],
    ["8.5 seconds", 8500, {}],
    ["8 seconds", 8123.456, { maxDecimalPoints: 0 }],
]) {
    expect(`${duration} ${JSON.stringify(options)}`, wanted, duration, options);
}
console.log(JSON.stringify({ cases, wrong }));
