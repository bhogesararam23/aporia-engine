// The Aporia extension for VS Code. It starts `aporia language-server` and passes on what that says. There is no
// library behind it: the part of the protocol that is needed fits into this file.
"use strict";

const { spawn } = require("node:child_process");
const vscode = require("vscode");

const INSTALL = "https://github.com/bhogesararam23/aporia-engine/blob/main/documentation/getting-started.md";

/** Requests and notifications over the pipes of a program. */
class Connection {
  constructor(program, heard, gone) {
    this.waiting = new Map();
    this.next = 1;
    this.buffer = Buffer.alloc(0);
    this.heard = heard;
    this.child = spawn(program, ["language-server"], { stdio: ["pipe", "pipe", "ignore"] });
    this.child.on("error", gone);
    this.child.on("exit", (code) => {
      for (const { reject } of this.waiting.values()) reject(new Error("aporia ended"));
      this.waiting.clear();
      if (!this.ending) gone(new Error(`aporia ended with status ${code}`));
    });
    // Writing to a program that is gone is told by `exit`.
    this.child.stdin.on("error", () => {});
    this.child.stdout.on("data", (data) => this.read(data));
  }

  read(data) {
    this.buffer = Buffer.concat([this.buffer, data]);
    for (;;) {
      const end = this.buffer.indexOf("\r\n\r\n");
      if (end < 0) return;
      const length = Number(/content-length: *(\d+)/i.exec(this.buffer.toString("ascii", 0, end))[1]);
      if (this.buffer.length < end + 4 + length) return;
      const message = JSON.parse(this.buffer.toString("utf8", end + 4, end + 4 + length));
      this.buffer = this.buffer.subarray(end + 4 + length);
      const asked = this.waiting.get(message.id);
      if (asked) {
        this.waiting.delete(message.id);
        if (message.error) asked.reject(new Error(message.error.message));
        else asked.resolve(message.result);
      } else if (message.method) {
        this.heard(message.method, message.params);
      }
    }
  }

  write(message) {
    const body = JSON.stringify({ jsonrpc: "2.0", ...message });
    this.child.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
  }

  tell(method, params) {
    this.write({ method, params });
  }

  ask(method, params) {
    const id = this.next++;
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.write({ id, method, params });
    });
  }

  async end() {
    this.ending = true;
    await Promise.race([this.ask("shutdown", null), new Promise((r) => setTimeout(r, 500))]).catch(() => {});
    this.tell("exit", null);
    this.child.stdin.end();
  }
}

const range = (r) => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);

// The numbers of the protocol are those of VS Code plus one, for severities and symbols.
const SEVERITY = [undefined, 0, 1, 2, 3];
const PROVEN = 4;

let connection;

async function activate(context) {
  const settings = vscode.workspace.getConfiguration("aporia");
  const problems = vscode.languages.createDiagnosticCollection("aporia");
  const proven = vscode.window.createTextEditorDecorationType({
    after: { margin: "0 0 0 2em", color: new vscode.ThemeColor("testing.iconPassed") },
  });
  const verdicts = new Map();
  const decorate = () => {
    for (const editor of vscode.window.visibleTextEditors) {
      editor.setDecorations(proven, verdicts.get(editor.document.uri.toString()) ?? []);
    }
  };

  const heard = (method, params) => {
    if (method !== "textDocument/publishDiagnostics") return;
    // A rule that is proven is no problem, so it is said beside the line.
    const good = params.diagnostics.filter((d) => d.severity === PROVEN);
    verdicts.set(
      params.uri,
      good.map((d) => ({ range: range(d.range), renderOptions: { after: { contentText: `✓ ${d.message}` } } })),
    );
    decorate();
    const rest = params.diagnostics.filter((d) => d.severity !== PROVEN).map((d) => {
      const problem = new vscode.Diagnostic(range(d.range), d.message, SEVERITY[d.severity]);
      problem.source = "aporia";
      return problem;
    });
    problems.set(vscode.Uri.parse(params.uri), rest);
  };

  const gone = async (error) => {
    connection = undefined;
    const missing = error.code === "ENOENT";
    const words = missing
      ? "The program `aporia` was not found. Install it, or set `aporia.path`."
      : `The language server stopped: ${error.message}`;
    const button = "How to install it";
    const pressed = await vscode.window.showErrorMessage(words, ...(missing ? [button] : []));
    if (pressed === button) vscode.env.openExternal(vscode.Uri.parse(INSTALL));
  };

  connection = new Connection(settings.get("path"), heard, gone);
  const server = connection;
  const names = (document) => ({ uri: document.uri.toString() });
  const at = (document, position) => ({
    textDocument: names(document),
    position: { line: position.line, character: position.character },
  });
  const ours = (document) => document.languageId === "aporia";
  const open = (document) => {
    if (!ours(document)) return;
    server.tell("textDocument/didOpen", {
      textDocument: { ...names(document), languageId: "aporia", version: document.version, text: document.getText() },
    });
  };

  await server.ask("initialize", {
    processId: process.pid,
    rootUri: null,
    capabilities: { general: { positionEncodings: ["utf-16"] } },
    initializationOptions: { prove: settings.get("prove") },
  });
  server.tell("initialized", {});
  vscode.workspace.textDocuments.forEach(open);

  const here = { language: "aporia" };
  context.subscriptions.push(
    problems,
    proven,
    vscode.workspace.onDidOpenTextDocument(open),
    vscode.workspace.onDidChangeTextDocument(({ document }) => {
      if (!ours(document)) return;
      server.tell("textDocument/didChange", {
        textDocument: { ...names(document), version: document.version },
        contentChanges: [{ text: document.getText() }],
      });
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      if (ours(document)) server.tell("textDocument/didClose", { textDocument: names(document) });
    }),
    vscode.window.onDidChangeVisibleTextEditors(decorate),
    vscode.languages.registerHoverProvider(here, {
      async provideHover(document, position) {
        const found = await server.ask("textDocument/hover", at(document, position));
        return found && new vscode.Hover(new vscode.MarkdownString(found.contents.value), range(found.range));
      },
    }),
    vscode.languages.registerDefinitionProvider(here, {
      async provideDefinition(document, position) {
        const found = await server.ask("textDocument/definition", at(document, position));
        return found && new vscode.Location(document.uri, range(found.range));
      },
    }),
    vscode.languages.registerCompletionItemProvider(here, {
      async provideCompletionItems(document, position) {
        const found = await server.ask("textDocument/completion", at(document, position));
        return (found ?? []).map((o) => {
          const item = new vscode.CompletionItem(o.label, o.kind - 1);
          item.detail = o.detail;
          item.documentation = o.documentation;
          return item;
        });
      },
    }),
    vscode.languages.registerDocumentSymbolProvider(here, {
      async provideDocumentSymbols(document) {
        const found = await server.ask("textDocument/documentSymbol", { textDocument: names(document) });
        return (found ?? []).map(
          (s) => new vscode.DocumentSymbol(s.name, s.detail, s.kind - 1, range(s.range), range(s.selectionRange)),
        );
      },
    }),
    vscode.languages.registerDocumentFormattingEditProvider(here, {
      async provideDocumentFormattingEdits(document) {
        const found = await server.ask("textDocument/formatting", { textDocument: names(document), options: {} });
        return (found ?? []).map((e) => new vscode.TextEdit(range(e.range), e.newText));
      },
    }),
  );
}

async function deactivate() {
  await connection?.end();
}

module.exports = { activate, deactivate };
