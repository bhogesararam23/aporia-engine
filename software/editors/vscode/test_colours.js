// The colours, by the engine that VS Code uses (vscode-textmate, with vscode-oniguruma).
//
//   npm install --no-save vscode-textmate@9.4.1 vscode-oniguruma@2.0.1 && node test_colours.js
"use strict";

const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const oniguruma = require("vscode-oniguruma");
const textmate = require("vscode-textmate");

const TEXT = `model stop "a car" { # why
  const gravity = 9.81 m/s^2
  input speed : km/h in [10, 1e2] /* not
  let */
  fn area(w : m) : m^2 = w * w
  let v = speed to m/s // aside
  let θ = sqrt(v / 2 kg) + speed_of_light
  assume v > 0 and not v == 3
  require v <= 50 kPa*s / v implies sin(θ) < 1 "let sin"
}`;

// Line, word, and the end of the scope that it should have.
const WANTED = [
  [0, "model", "keyword.control"], [0, "stop", "entity.name.type"], [0, "a car", "string.quoted.double"], [0, "# why", "comment.line"],
  [1, "const", "keyword.control"], [1, "gravity", "variable.other.definition"], [1, "9.81", "constant.numeric"], [1, "m/s^2", "support.type.unit"],
  [2, "km/h", "support.type.unit"], [2, "in", "keyword.operator.word"], [2, "1e2", "constant.numeric"], [3, "  let ", "comment.block"],
  [4, "area", "entity.name.function"], [4, "m^2", "support.type.unit"], [5, "speed ", null], [5, "to", "keyword.operator.word"], [5, "m/s", "support.type.unit"],
  [6, "θ", "variable.other.definition"], [6, "sqrt", "support.function"], [6, "kg", "support.type.unit"], [6, "speed_of_light", "constant.language"],
  [7, "assume", "keyword.control"], [7, "and", "keyword.operator.word"], [7, "==", "keyword.operator"],
  [8, "kPa*s", "support.type.unit"], [8, "implies", "keyword.operator.word"], [8, "sin", "support.function"], [8, "let sin", "string.quoted.double"],
];

(async () => {
  const wasm = fs.readFileSync(require.resolve("vscode-oniguruma/release/onig.wasm"));
  await oniguruma.loadWASM(wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength));
  const file = path.join(__dirname, "syntaxes/aporia.tmLanguage.json");
  const registry = new textmate.Registry({
    onigLib: Promise.resolve({
      createOnigScanner: (patterns) => new oniguruma.OnigScanner(patterns),
      createOnigString: (text) => new oniguruma.OnigString(text),
    }),
    loadGrammar: async () => textmate.parseRawGrammar(fs.readFileSync(file, "utf8"), file),
  });
  const grammar = await registry.loadGrammar("source.aporia");
  let state = textmate.INITIAL;
  const seen = TEXT.split("\n").map((line) => {
    const { tokens, ruleStack } = grammar.tokenizeLine(line, state);
    state = ruleStack;
    return tokens.map((t) => [line.slice(t.startIndex, t.endIndex), t.scopes.at(-1)]);
  });
  for (const [line, word, scope] of WANTED) {
    const found = seen[line].find(([text]) => text === word || (scope === null && text.includes(word)));
    assert.ok(found, `line ${line}: no ${JSON.stringify(word)} in ${JSON.stringify(seen[line])}`);
    assert.equal(found[1], scope === null ? "source.aporia" : `${scope}.aporia`, `line ${line}: ${word}`);
  }
  console.log(`${WANTED.length} words have their colour`);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
