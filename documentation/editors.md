# Editors

`aporia language-server` brings the language into every editor that speaks the
[Language Server Protocol](https://microsoft.github.io/language-server-protocol/), version 3.17. The editor starts it, so there is nothing to
start by hand.

| | |
|---|---|
| **what is wrong** | the messages of the compiler at their place, while you type |
| **what is proven** | a moment after you stop: each rule is proven, false with an example, or open with the reason and the next step |
| **under the cursor** | the line a name comes from and its unit; how a function is used and where it exists; what a unit is made of |
| **complete a word** | names of the model, functions, constants, units after a number or a colon, laws after `use` |
| **go to a definition**, and an outline | the names of the model |
| **format** | the same as [`aporia fmt`](cli.md#aporia-fmt) |

What you see comes from the program that also answers `aporia prove`, with a tenth of its boxes so that it answers at once. "Open"
in the editor can therefore be proven by `aporia prove`. Nothing is sent anywhere.

## VS Code

The extension is the folder [`software/editors/vscode`](../software/editors/vscode). It has no dependencies and nothing has to be built. It is not
in the marketplace yet. Put a copy where VS Code looks for extensions, and start VS Code again:

```bash
cp -r software/editors/vscode ~/.vscode/extensions/aporia
```

On Windows the folder is `%USERPROFILE%\.vscode\extensions\aporia`.

| setting | meaning | default |
|---|---|---|
| `aporia.path` | the program, if it is not on the `PATH`. Only you can set it, and never a folder that you open | `aporia` |
| `aporia.prove` | prove the rules while you type | `true` |

## Others

Any editor needs three things: files that end in `.ap` are of the language `aporia`, the command is `aporia language-server`, and it
talks through standard input and output. `{"prove": false}` as the initialization options turns the proofs off.

**Neovim** (0.11 or later), in `init.lua`:

```lua
vim.filetype.add({ extension = { ap = "aporia" } })
vim.lsp.config("aporia", { cmd = { "aporia", "language-server" }, filetypes = { "aporia" } })
vim.lsp.enable("aporia")
```

**Helix**, in `languages.toml`:

```toml
[language-server.aporia]
command = "aporia"
args = ["language-server"]

[[language]]
name = "aporia"
scope = "source.aporia"
file-types = ["ap"]
comment-token = "#"
indent = { tab-width = 2, unit = "  " }
language-servers = ["aporia"]
```

**Emacs** (29 or later), with the Eglot that comes with it:

```elisp
(define-derived-mode aporia-mode prog-mode "Aporia"
  (setq-local comment-start "# "))
(add-to-list 'auto-mode-alist '("\\.ap\\'" . aporia-mode))
(with-eval-after-load 'eglot
  (add-to-list 'eglot-server-programs '(aporia-mode "aporia" "language-server")))
```

The colours are a [TextMate grammar](../software/editors/vscode/syntaxes/aporia.tmLanguage.json), which Sublime Text, the editors of JetBrains and others can
read too. It is made from the tables of the compiler, so a new function has its colour from the first day.

## What was tested

- The server, through its pipes, by [a test that behaves like an editor](../software/crates/aporia-cli/tests/language_server.rs): the order of messages, positions behind
  letters of two units, an answer to an old text, and nonsense.
- The extension [against the real server, with a stand-in for VS Code](../software/editors/vscode/test.js), and the colours
  [with the engine that VS Code uses](../software/editors/vscode/test_colours.js).
- Not tested: VS Code itself, and the three configurations above, which are written from the manuals of these editors. If one of
  them does not work, [please say so](https://github.com/bhogesararam23/aporia-engine/issues/new).
