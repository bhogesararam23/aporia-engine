# In a browser

The language, the prover and the catalogue fit into one file of less than a megabyte, `aporia.html`. Open it: there is nothing to install, no server
behind it, and no network needed.

![A model on the left. On the right its rule is false for some input, with an example, a narrower range on which it is proven, and a picture of where it holds](media/browser.png)

- **On the left** is the model. While you type, mistakes are underlined and explained, words are completed (`Ctrl`+`Space` asks for them), and
  the word at the cursor is explained below.
- **On the right** is each rule: proven for every input, false with an example, or open with the reason. Below it is a picture of where the
  rule holds. With more than two inputs you choose which two it shows, and move the others.
- **Start from** has the [153 laws](domains.md) of the catalogue.
- **Copy link** makes a link that contains the model. It stands behind a `#`, and browsers do not send that part to a server.
- **The whole answer** is what [`aporia prove`](cli.md#aporia-prove) prints. From there come `aporia examine`, the certificate for
  the [second checker](trust.md), and the statement in Lean.

## Getting the file

Until there is a release, it is built on every push: open the newest run of
[ci](https://github.com/bhogesararam23/aporia-engine/actions/workflows/ci.yml?query=branch%3Amain) and take the artifact `aporia-page` (GitHub wants you to be signed in for
that). Or build it, with Rust and Python:

```bash
rustup target add wasm32-unknown-unknown
```

```bash
python3 software/web/build.py
```

It says where the file is.

## What it can and cannot do

- **It sends nothing.** The page forbids itself every connection with a
  [content security policy](https://developer.mozilla.org/docs/Web/HTTP/CSP), and the browser enforces that. A test tries to send something and has to fail.
- **It gives the same answers.** It is the same code, compiled to WebAssembly. A test compares its words with those of the program for
  each law of the catalogue. It takes about one and a half times as long.
- It cannot `use` a file beside the model, `run` a campaign, start a program of yours, or do anything that
  [`aporia agent`](agent-workflow.md) does.
- It is tested in Chromium, Firefox and WebKit, the engine of Safari, on every push.
