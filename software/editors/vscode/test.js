// The extension against the real `aporia`, with a stand-in for VS Code: every call that the extension makes is
// answered, and what it passes on is looked at. It is no test of VS Code itself.
//
//   APORIA=../../target/release/aporia node test.js
"use strict";

const assert = require("node:assert");
const Module = require("node:module");
const path = require("node:path");

const program = path.resolve(__dirname, process.env.APORIA ?? "../../target/release/aporia");
const shown = { problems: new Map(), decorations: [], errors: [] };
const providers = {};
const listeners = {};
const listen = (name) => (f) => ((listeners[name] = f), { dispose() {} });
const provide = (name) => (_, p) => ((providers[name] = p), { dispose() {} });
class Keeps {
  constructor(...given) {
    this.given = given;
  }
}
const uri = { toString: () => "file:///nowhere/m.ap" };
const document = {
  uri,
  languageId: "aporia",
  version: 1,
  text: "model m {\n  input x in [0, 3]\n  require x*x <= 5\n  require x*x <= 9\n}\n",
  getText() {
    return this.text;
  },
};
const settings = { path: program, prove: true };
const vscode = {
  Range: Keeps, Diagnostic: Keeps, Hover: Keeps, MarkdownString: Keeps, Location: Keeps, CompletionItem: Keeps,
  DocumentSymbol: Keeps, TextEdit: Keeps, ThemeColor: Keeps,
  Uri: { parse: (text) => ({ toString: () => text }) },
  env: { openExternal() {} },
  workspace: {
    getConfiguration: () => ({ get: (key) => settings[key] }),
    textDocuments: [document],
    onDidOpenTextDocument: listen("open"),
    onDidChangeTextDocument: listen("change"),
    onDidCloseTextDocument: listen("close"),
  },
  window: {
    visibleTextEditors: [{ document, setDecorations: (_, all) => (shown.decorations = all) }],
    createTextEditorDecorationType: () => ({ dispose() {} }),
    onDidChangeVisibleTextEditors: listen("visible"),
    showErrorMessage: async (words) => void shown.errors.push(words),
  },
  languages: {
    createDiagnosticCollection: () => ({ set: (u, all) => shown.problems.set(u.toString(), all), dispose() {} }),
    registerHoverProvider: provide("hover"),
    registerDefinitionProvider: provide("definition"),
    registerCompletionItemProvider: provide("completion"),
    registerDocumentSymbolProvider: provide("symbols"),
    registerDocumentFormattingEditProvider: provide("format"),
  },
};
const load = Module._load;
Module._load = (name, ...rest) => (name === "vscode" ? vscode : load(name, ...rest));
const extension = require("./extension.js");

const until = async (what, seen) => {
  for (let i = 0; i < 200; i++) {
    if (seen()) return;
    await new Promise((r) => setTimeout(r, 50));
  }
  assert.fail(`waited ten seconds for ${what}`);
};

(async () => {
  const about = JSON.parse(require("node:fs").readFileSync(path.join(__dirname, "package.json")));
  for (const file of [about.main, about.contributes.languages[0].configuration, about.contributes.grammars[0].path]) {
    require("node:fs").accessSync(path.join(__dirname, file));
  }
  const context = { subscriptions: [] };
  await extension.activate(context);
  const problems = () => shown.problems.get(uri.toString()) ?? [];
  await until("the verdicts", () => shown.decorations.length === 1);
  assert.match(shown.decorations[0].renderOptions.after.contentText, /^✓ proven for every input/);
  assert.equal(problems().length, 1);
  assert.match(problems()[0].given[1], /it is false for example at x = /);
  assert.equal(problems()[0].given[2], 0, "an error, as VS Code counts them");

  const x = { line: 2, character: 11 };
  const hover = await providers.hover.provideHover(document, x);
  assert.match(hover.given[0].given[0], /input x in \[0, 3\]/);
  const there = await providers.definition.provideDefinition(document, x);
  assert.deepEqual(there.given[1].given, [1, 8, 1, 9]);
  const words = await providers.completion.provideCompletionItems(document, x);
  assert.ok(words.some((w) => w.given[0] === "sqrt" && w.given[1] === 2), "a function, as VS Code counts them");
  const symbols = await providers.symbols.provideDocumentSymbols(document);
  assert.deepEqual(symbols.map((s) => [s.given[0], s.given[2]]), [["m", 1], ["x", 12]]);

  document.text = "model m{\ninput x in [0,1]\nlet y=x}";
  listeners.change({ document });
  await until("the old verdicts to go", () => shown.decorations.length === 0 && problems().length === 0);
  const edits = await providers.format.provideDocumentFormattingEdits(document);
  assert.equal(edits[0].given[1], "model m {\n  input x in [0, 1]\n  let y = x }\n");
  listeners.close(document);
  await extension.deactivate();
  assert.deepEqual(shown.errors, []);

  settings.path = path.join(__dirname, "no-such-program");
  const failed = extension.activate({ subscriptions: [] }).catch(() => {});
  await until("the message that it is missing", () => shown.errors.length === 1);
  assert.match(shown.errors[0], /was not found/);
  void failed;
  console.log("the extension passes on what the language server says");
  process.exit(0);
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
