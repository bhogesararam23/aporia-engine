// The slope of points on a known line, with x near zero and with x far from it.
// usage: node simple-statistics.mjs PROJECT
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const source = pathToFileURL(resolve(process.argv[2], "src/linear_regression.js"));
const { default: linearRegression } = await import(source);
let cases = 0;
const wrong = [];
function expect(name, right) {
    cases += 1;
    let ok = false;
    try { ok = right(); } catch { /* an exception is a wrong answer */ }
    if (!ok) wrong.push(name);
}
const near = (a, b, tolerance) => Math.abs(a - b) <= tolerance * Math.max(1e-12, Math.abs(b));

// A minute apart: seconds and milliseconds since 1970, and a year of days.
for (const [unit, first, step] of [["s", 1.7e9, 60], ["ms", 1.7e12, 60000], ["ms-", -1.7e12, 60000], ["d", 0, 1], ["d+", 100, 1]]) {
    for (const rise of [0.5, -0.5, 3, -40]) {
        for (const count of [3, 10, 100]) {
            const slope = rise / step;
            const points = Array.from({ length: count }, (_, i) => [first + i * step, 7 + rise * i]);
            expect(`${unit} ${rise} ${count}`, () => near(linearRegression(points).m, slope, 1e-6));
        }
    }
}
expect("one point", () => { const r = linearRegression([[3, 4]]); return r.m === 0 && r.b === 4; });
expect("two points", () => { const r = linearRegression([[0, 0], [1, 1]]); return r.m === 1 && r.b === 0; });
expect("noise", () => { const r = linearRegression([[1, 2], [2, 3], [3, 5], [4, 4]]); return near(r.m, 0.8, 1e-12) && near(r.b, 1.5, 1e-12); });
expect("input unchanged", () => { const p = [[1, 2], [3, 5]]; linearRegression(p); return JSON.stringify(p) === "[[1,2],[3,5]]"; });
console.log(JSON.stringify({ cases, wrong }));
