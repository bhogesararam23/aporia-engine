# Contributor and developer guide

Everything a person needs in order to change APORIA, in the order they will need it. No onboarding
theatre: this project has one author, a deliberately short [code of conduct](../CODE_OF_CONDUCT.md), and one rule — **a claim only
belongs in this repository if something in it made the claim true.**

## What the repository is for

It holds two things. The **agent** lets a language model investigate a project under rules that the program enforces:
the model asks, a person approves, the host runs and records. The **instrument** looks at a computation, spends an
evaluation budget finding where its behaviour stops being trustworthy, and emits a Trust Atlas, TRUSTED / SUSPICIOUS /
UNKNOWN over the parameter space, where every region carries replayable proof.

Before you change the agent, read [the agent workbench](agent-workbench.md) and what [real models did with
it](live-model.md). Before you change the instrument, read
[the measurements](../software/benchmarks/results/README.md): the research question, its answer, the places where the
method does not work, and three corrections of earlier claims in that same file.

## Layout

```
software/crates/          the Rust crates, one concern each (listed below)
software/research/        a question asked before building something, with its data, script and results
software/benchmarks/      the corpus, the committed measurements (indexed in results/README.md),
                          the archives a ladder run wrote (git-ignored, regenerable)
software/examples/        external programs in other languages, with their models
software/scripts/         shell helpers — convenience and one lint substitution, never semantics
documentation/            this directory: the developer-facing docs, tracked and public
docs/                     INTERNAL. Planning, decision records, the agent canvas. Never published:
                          .gitignore keeps /docs/ out of the repository entirely
```

The four largest modules are directories split by responsibility, each with a `mod.rs` that holds
only the module documentation and re-exports every public name at its old path:
`aporia-boundary/src/atlas/` (cell, label, policy, refine, report), `aporia-search/src/campaign/`
(config, outcome, driver, acquire, evidence, findings), `aporia-bench/src/harness/` (plan, protocol,
sweep, archive, results, explain, verdict) and `aporia-dsl/src/lower/` (the binder's `impl` blocks by
what they bind, plus `util`). These splits were checked by hashing every file the benchmark ladder, the ablation run, four
`aporia run` archives and their replays write (3,752 files), before and after, and requiring the same
hashes; the only thing normalised was the commit string an archive manifest records. That, not
reading the diff, is what "behaviour unchanged" rests on.

Unit tests of the large modules live beside them, not inside them: `atlas`, `campaign`, `analyse.rs`,
`truth.rs` and `lower` each have a `tests.rs` (declared with `#[cfg(test)] mod tests;`), which is still
the module's own child and so still reaches its private items. A new module's tests start inline and
move out when they pass the module's own length.

Integration tests of `aporia-agent`, `aporia-cli` and `aporia-sandbox` share one `tests/common/mod.rs`
per crate (today: `Temp`, a self-removing temporary directory) instead of a copy in every file; a test
file adds `mod common;`. The helpers in `aporia-agent/src/tools/*` unit tests are still local to their
modules.

`docs/` being untracked is not a tidiness rule. It holds the working notes that later became
`documentation/` pages and measurement prose, and publishing half of a reasoning chain is worse than
publishing none. The gate is one command and it has to print `0`:

```sh
git ls-files | grep -c "^docs/"
```

The crates:

```
  aporia-ir         A-IR: three-address instructions, operands, counted loops, dimension algebra,
                    canonical text form with bit-exact literals
  aporia-dsl        the Aporia language: lexer, parser, unit checker, lowering to A-IR
  aporia-runtime    scalar interpreter (the reference meaning),
                    f64/f32 modes, traces, flags
  aporia-numerics   double-double arithmetic, ulp/relative/cancellation metrics, splitmix64,
                    a reference evaluator that shares no arithmetic with the runtime
  aporia-proof      interval arithmetic and branch and bound: does a rule hold for every input; its own
                    arithmetic and elementary functions, nothing shared with the runtime
  aporia-verdict    what is said about a model: verdicts in words and as JSON, the reason when a rule is not proven,
                    certificates, statements in Lean, the catalogue of laws. No terminal, no process: the command
                    line, the editor and the page in a browser call the same functions
  aporia-kernel     the four operations that are rounded outward, and sums of products of intervals in assembly
                    for x86-64 and AArch64 with the processor's own rounding; a reference in Rust gives the same
                    bits. Allowed `unsafe`, because a block of assembly has to be called
  (verification/)   those four operations in C, proven by CBMC and tried on every pair of a small format
  (checker/)        a second program that checks the proofs, in Python, without any of this code
  (lean/)           the same in Lean: a proven checker, the laws as theorems, and proofs by hand
  aporia-properties probes, constraints, divergence, declared relations, inferred patterns,
                    sensitivity
  aporia-evidence   five evidence channels, calibration by excess over typical, correlation-aware
                    noisy-OR fusion with provenance discounting
  aporia-boundary   the Trust Atlas: adaptive bisection whose cells keep their measurements,
                    labelling policy, boundary bands, CSV
  aporia-search     acquisition families, Halton sampling, UCB meta-policy, the budgeted campaign
                    driver, two-stage risk, findings
  aporia-minimize   counterexample minimisation: ddmin over parameters, per-axis interval bisection,
                    significant-digit reduction — each accepted only after re-verification
  aporia-store      run archives: manifest, SHA-256 digests, fixed-record observations, findings,
                    atlas CSV, bit-exact replay against the archive's own A-IR, and the comparison
                    of two stored runs
  aporia-bench      the measurement harness: corpus registry, ground truth, metrics, strategy
                    comparison, verdict, explanation
  aporia-adapter    the external-computation boundary: a child program, its line protocol, its
                    failure modes, and an example solver to copy
  aporia-sandbox    the investigation workspace and the execution boundary: a complete copy with a
                    digest per file, path containment, argv-only execution, timeouts, output caps, a
                    scrubbed environment and, on Linux, a measured private view (read-only toolchain,
                    private home, no network, a seccomp filter, a Landlock ruleset and, where
                    delegated, a cgroup), on macOS a probed Seatbelt profile, and on Windows a probed
                    AppContainer inside a job object; each reports per protection whether it was enforced, unsupported,
                    degraded or refused, and the view fails closed where it cannot be built
  aporia-hardening  the platform calls the sandbox needs that have no safe wrapper: on Linux a seccomp
                    system-call filter (denylist, and a measured allowlist) and a Landlock ruleset, on
                    Unix closing inherited descriptors, on Windows an AppContainer profile with per-path access grants and a job object. It is allowed
                    `unsafe` (each use has a safety argument), and it depends only on
                    `libc` and `windows-sys`; the rest of the workspace still forbids it
  aporia-agent      the application layer: the engine of `aporia agent`, its tools, scopes and approvals,
                    plan validation and evidence grounding, the provider boundary (scripted, HTTP,
                    HTTPS), the originals of changed files, resume, the hash-chained journal and the
                    host-generated report; and the orchestrator of `aporia investigate`
  aporia-web        the language and the prover as WebAssembly: one question in JSON, one answer
  (web/)            the page around it, built into one file by web/build.py
  (editors/)        the extension for VS Code; its colours are made from the tables of the compiler
  aporia-cli        the command line: arguments, the terminal and exit statuses for every command in
                    cli.md, and the demonstration that `aporia demo` carries inside the binary
```

## Releasing

1. Set the version in `software/Cargo.toml` and `software/editors/vscode/package.json`, and give `CHANGELOG.md` a section for it. Merge that.
2. `git tag v0.1.0` on that commit of `main`, and push the tag. Only the owner does this.
3. `.github/workflows/release.yml` builds four archives, unpacks each somewhere else and uses it, runs the installers against a server that
   lies and one that does not, installs on clean Ubuntu, Debian and Fedora, on macOS through Homebrew and on Windows in both PowerShells, makes
   the wheels and the page, signs all of it with GitHub's attestations, and leaves a **draft**.
4. Read the draft, and publish it. From then on the lines in [getting started](getting-started.md#1-install) work.

Before that, a pull request that changes the workflow or `software/install` runs everything but the signature and the draft. So the signature
is the one step that the first tag tries for the first time.

## Build, test, gate

```sh
cd software
cargo build --release
cargo test --release                   # the whole suite; the summary lines give the counts
cargo fmt --all --check
cargo clippy --workspace --all-targets
```

Those four are the real gates and they are portable. CI (`.github/workflows/ci.yml`) runs them on every push to
`main` and every pull request: fmt and clippy (`-D warnings`) on current stable, the release suite on Linux,
macOS, Windows and Linux aarch64, the debug suite on Linux, `cargo check` on the declared minimum (keep it and
`rust-version` in step), `cargo doc --workspace --no-deps` with `-D warnings` (a broken documentation link fails),
the corpus gate (`aporia bench verify` on grids 20, 33, 40, 41, 51, 64, 79, 101 and 130, and `bench audit`), and on pull requests
`scripts/verify-commits.sh` over the branch, a dedicated `Windows AppContainer boundary` job that runs the
Windows boundary tests alone (so their result is visible in minutes, not behind the whole Windows run), and a
type-check of musl, FreeBSD and Windows on ARM64 (`type-checks (musl, FreeBSD, Windows on ARM)`: a check,
not a test, and not a claim that anything works there). Four more jobs look at our own code with programs that are not
ours: Kani on the compiled Rust, Miri, valgrind and the sanitizers, and the planted mistakes of `scripts/planted.py`. A separate workflow (`.github/workflows/audit.yml`)
runs `cargo audit --deny warnings` when the lockfile changes and every Monday. Dependabot proposes cargo
and workflow-action updates weekly (`.github/dependabot.yml`). It calls `cargo` directly, and it runs no ladder, so green means "builds and passes", not "a published number reproduces".
The scripts in `software/scripts/` are wrappers that add things `cargo` cannot do alone:

| script | what it adds |
|---|---|
| `scripts/dev-env.sh` | exports `INCLUDE`/`LIB` for MSVC on Windows; on any other platform it says so and succeeds |
| `scripts/test.sh` | runs the release suite and, when Smart App Control refuses a freshly linked binary, forces a genuine re-link and retries with the reason printed |
| `scripts/clippy.sh` | the clippy gate on a machine where `cargo-clippy.exe` is refused: sets `RUSTC_WORKSPACE_WRAPPER` to the allowed `clippy-driver` and re-enters `cargo check` |
| `scripts/verify-commits.sh` | exports each commit's own tree and builds it, because the test suite runs against the working tree and an uncommitted file can hide a broken commit |
| `scripts/kani.sh` | the proofs about the compiled Rust; needs `cargo install --locked kani-verifier && cargo kani setup` |
| `scripts/memory.sh` | Miri, valgrind and the sanitizers on the `unsafe` code, the assembly and the C; needs nightly Rust with `miri` and `rust-src`, and valgrind |
| `scripts/planted.py` | plants a mistake in each part a verdict rests on and requires its check to fail; add a row here when a new part carries a verdict |
| `scripts/libm_table.py` | writes the true values that `aporia doctor` compares a library with; needs `mpmath` |

### Performance and the evaluator's digest

`cargo run --release -p aporia-bench --example perf` measures the evaluator and the corpus gate
(`APORIA_PERF_QUICK=1` for a smoke test), and `documentation/performance.md` is the profile and what it
decided. Any change to how a model is evaluated must leave `aporia-bench/tests/evaluator_digest.rs`
unchanged (a digest of every output bit, flag, step count and trace over the corpus lattice); if the
semantics change on purpose, `APORIA_PRINT_DIGEST=1` prints the new value and the reason goes in the commit.
`APORIA_THREADS` sets how many threads the verification walk uses (1 spawns none; the output is identical
for every count). Stand-alone measurements that are not product code live in `software/microbenchmarks/`,
each its own Cargo workspace; the repository admits a hand-written kernel only against a number from one.

### Running the agent against a real model

`software/scripts/live-model.sh ENDPOINT MODEL [PROJECT]` drives a demonstration project with any
OpenAI-compatible endpoint (local `llama.cpp`/vLLM/Ollama, or hosted; a key goes by environment-variable name
and is never written) and `scripts/live_summary.py RECORD` summarises the record. What it found so far is in
`documentation/live-model.md`.

`software/scripts/field_trial.py` does the same with published packages and grades the result itself
([the field trial](field-trial.md)). To add a case, find a defect that a later release fixed, put both releases with
their SHA-256 in `software/field-trial/cases.json`, write a check that prints `{"cases": N, "wrong": [...]}`, and run
`field_trial.py verify CASE`. Look at the fixed release first: a changelog line is not proof that a defect is gone.

### Robustness tests

Every reader of untrusted input has a deterministic mutation test: the compiler front end
(`aporia-dsl/tests/robustness.rs`), the JSON, plan, finding, provider-answer and provider-spec parsers and the
agent's records (`aporia-agent/tests/robustness.rs`), the archive readers (`aporia-store/tests/robustness.rs`)
and the whole command line (`aporia-cli/tests/robustness_cli.rs`). Each mutates valid input (truncation,
deletion, duplication, awkward characters and numbers) from a fixed seed, so a failure reproduces and the
run is the same everywhere, and each may refuse anything and may panic on nothing. The committed counts are
small enough for the ordinary run; the numbers behind them were far larger (the front end took 1.5 million
inputs, the command line 20 000: `APORIA_FUZZ_ITERS=20000 cargo test --release -p aporia-cli --test
robustness_cli`). Add a reader of untrusted input, add its test.

### Testing the sandbox

The sandbox tests attack the boundary from inside, so a machine that cannot build the boundary must fail
them and not skip them. Four variables say which: `APORIA_REQUIRE_ISOLATION=1` (Linux user namespaces),
`APORIA_REQUIRE_LANDLOCK=1` (a kernel with Landlock), `APORIA_REQUIRE_CGROUP=1` (a cgroup v2 subtree the
test user may write; `APORIA_CGROUP_BASE` names it) and, for the three project demonstrations,
`APORIA_TEST_SECCOMP=allowlist` (run them under the default-deny filter with hardening required). CI sets
all four where they hold (the cgroup step creates its own delegated subtree, see the workflow). Locally,
without them, the tests that need a mechanism the machine lacks say so and skip; a skip is not a pass, and
`documentation/status.md` says which rows of the platform table were run on which operating system.
The macOS and Windows tests (`tests/seatbelt.rs`, `tests/job.rs`) compile only there and run only on those
runners; from another machine `cargo check --target aarch64-apple-darwin` or
`--target x86_64-pc-windows-gnu` (with `clippy --all-targets`) is what can be done, and it is not a test.

When the machine blocks `cargo.exe` itself rather than only freshly linked test binaries — which is what
Windows Smart App Control did for a whole session in October 2026 — the four gates above cannot be
started, and there is a workaround worth knowing about so it is not rediscovered from scratch:
`rustc.exe`, `rustfmt.exe` and `clippy-driver.exe` in the toolchain directory are unaffected, so a
metadata-only `rustc --emit=metadata` per crate, in dependency order, answers "does it compile",
`clippy-driver` with the same arguments and the manifest's own lint set answers "does it lint", and
linking each `--test` target and running it answers "does it pass". The catch that costs the most time is
that a per-file reputation verdict is keyed on the linked bytes: re-linking with a different
`-C metadata` gets a fresh verdict immediately, while retrying the identical refused binary waits forever,
which is why `scripts/test.sh` re-links rather than merely sleeping. None of that is committed: it is
machine-specific scaffolding around a machine-specific policy, and the portable gates are the four
commands above.

Lints live in `software/Cargo.toml` under `[workspace.lints]`: `unsafe_code = "forbid"` (with three exceptions: `aporia-web`, which hands texts between a page and WebAssembly, `aporia-hardening`, the Linux seccomp and Landlock crate, and `aporia-kernel`, which
calls assembly, do not inherit the workspace table because a forbid cannot be relaxed per crate; they deny
`unsafe_op_in_unsafe_fn` and `clippy::undocumented_unsafe_blocks` instead, so every `unsafe` block carries a
safety argument), clippy
`all` + `pedantic` at warn, with a short list of rules allowed, each with its reason beside it in that file:
this is index-heavy numeric code and rules such as `cast_*` fire on the shape of the domain rather than on
mistakes. CI uses current stable clippy, so a lint a newer clippy adds fails there before it surprises a
machine on an older toolchain; `assert_is_empty` is allowed for that reason.

### Documentation

`documentation/` is Markdown that GitHub renders, diagrams included (Mermaid). `cargo test --release -p aporia-cli --test
documentation` fails when a relative link, an anchor or a picture leads nowhere, when a picture has no description, when
a page is missing from [the index](README.md), when [the command-line page](cli.md) and the program's help disagree about
a flag, when a command in a code block uses a flag that does not exist, or when the crate diagram in
[architecture](architecture.md#the-crates) is not what the `Cargo.toml` files say. Links to other sites are not checked.

Write for somebody who does not know the project: say what a thing is before what it is called, put the command first
and the explanation after it, and put a limit next to the claim that it limits.

### Pictures and recordings

Everything in `documentation/media/` is made by one command, from the real program:

```sh
cargo build --release -p aporia-cli
python3 scripts/media/record.py             # all of them; name scenes to make only those
```

It needs node with Playwright and its Chromium, and ffmpeg. A scene is a list of shell commands in
`scripts/media/record.py`. They run in a pseudo-terminal in a new directory, and what they print is drawn; nothing is
typed in or coloured by hand but the prompt. The rules for a new one:

- **Real output only.** A recording is slower than the program was and says so in its title bar, and a long output is
  cut with a line that says how much is missing. A scene that uses a script in place of a model says so on the page.
- **Nothing private.** Recording stops if the output holds the home directory or the checkout's path. The directory
  the commands run in is visible, so give a neutral one with `--directory`.
- **Describe it.** The text behind a picture has to tell the same to somebody who cannot see it.
- **Record again when the output changes.** No test notices that a picture is out of date.

`scripts/media/atlas.py` draws the map of a two-input model from any archive. Colours are blue and orange, which can be
told apart with every common form of colour blindness.

## The crate edges, and why they are that way

The dependency graph is acyclic and every edge is a decision, not a convenience:

- `aporia-dsl` → `aporia-ir`; nothing else knows the DSL's syntax, so A-IR is the only interchange.
- `aporia-runtime` → `aporia-ir`. The `Executor` trait lives here, which is what lets a foreign
  program be an execution path rather than a special case.
- `aporia-properties` → runtime + ir, and `aporia-evidence` → nothing. Channels produce evidence; only
  `aporia-evidence` decides what evidence means, and it is plain data and arithmetic with no model in it.
- `aporia-boundary` → ir. The atlas knows cells and labels and takes a risk as a number; it never sees
  how evidence was made, which is why it has no edge to `aporia-evidence`.
- `aporia-search` → all of the above **and** `aporia-store`, because a campaign owes the caller the
  mapping from a finding to its stored record (`Campaign::stored_findings`) — one definition of a
  stored finding, not two callers assembling one by hand. `aporia-store` never depends back on
  search.
- `aporia-minimize` → ir + properties + runtime. Its `Oracle` is an input trait: the minimiser must
  not decide what "still a failure" means.
- `aporia-bench` → search, store, minimize, risk; `aporia-cli` → `aporia-bench`. The CLI is rendering
  and exit statuses. **The CLI is never a second implementation of anything** — if a command needs a
  decision, the decision belongs in a crate and the command asks.

## Changing the language

1. **Lexer** (`aporia-dsl/src/lexer.rs`): a token kind. Strings and comments have escape rules that
   the round-trip tests in `aporia-ir/src/text.rs` depend on; a new literal type needs one of those.
2. **Parser** (`aporia-dsl/src/parser.rs`) and **checker** (`aporia-dsl/src/check.rs`,
   `units.rs`): dimension and SI-scale checking happens here, before lowering.
3. **Lowering** (`aporia-dsl/src/lower/`, one file per construct group): the construct becomes A-IR instructions.
4. **A-IR** (`aporia-ir/src/ir.rs`): if it is a new shape, it needs a canonical text form
   (`text.rs`) and a `verify.rs` rule. The canonical form is what archives store and replay re-parses,
   so a construct without a text form cannot be archived.
5. **Runtime**: scalar (`interp.rs`) and reference (`aporia-numerics/reference.rs`) — two
   implementations of the same instruction, and the Differential channel's whole purpose is that they
   can disagree.
6. `aporia-ir/src/verify.rs` is the gate every backend trusts. Refusals belong there when a
   declaration cannot be sampled or executed at all — see `check_domains`, which refuses an unbounded
   interval because volumes, coverage and bisecting are undefined over an infinite extent.

## Adding an evidence channel

Six places, and the compiler catches only some of them:

1. `aporia-evidence/src/channel.rs`: the variant, `ALL`, `index()`, `name()`, and — the part that is
   a *scientific* decision — `noise_floor()`. A relative calibration divides by the experiment's own
   typical value, so a channel whose readings sit near zero needs a floor or it turns noise into
   strength. `MIN_SCALE` in `calibrate.rs` clamps every fitted scale; a declared floor between zero
   and that clamp cannot change anything, and there is a test that says so.
2. The producer, in `aporia-properties` or the campaign: emit `Evidence` with a subject, a magnitude
   and the observation ids it names. **Which observations an item names decides which cell a finding
   is charged to** — a relation that says "every observation in the experiment" makes the whole
   explored space responsible for one comparison, and that bug once put a correct model's entire
   domain in SUSPICIOUS.
3. `aporia-evidence/src/fuse.rs`: `matrix: [[f64; 5]; 5]` and `per_channel: [f64; 5]` widen to 6,
   and the correlation estimator gets a new pair. Fusion is a calibrated noisy-OR over measured
   correlation; a new channel that is not in that matrix is a channel assumed independent, which is
   a claim.
4. `aporia-boundary`: `Cell.channels` / `measured` are `u8` bitmasks, so a 6th channel still fits —
   a 9th would not, and nothing would tell you.
5. `Policy::suspicious_channels` and `min_channels` now describe a space with one more voice in it.
   Re-measure rather than re-justify: the labels every published number carries depend on them.
6. The corpus: a channel with no corpus entry that *should* flag through it is a channel nobody
   verified fires.

## Adding a corpus entry

```
software/benchmarks/<family>/<name>/model.ap
software/benchmarks/<family>/<name>/truth.json      (schema aporia.truth/1)
software/benchmarks/registry.json                   add the name to its family
```

Then `cargo run --release -p aporia-bench -- verify --grid 40`, which checks every declared region
against direct evaluation of the model's own rules and **refuses to measure** an entry whose claim
does not hold. Ground truth is decided by `corpus::violates` — rules plus divergence — so a fault
that exists only in a measurement channel has no declared region and cannot be scored. That has
stopped two candidate mutants; the answer is a different entry, not a stretched oracle.

`truth.json` names axes; if it names one the model does not have, the entry is refused rather than
scored as a missed boundary.

## Adding an external program

Read [`adapter-protocol.md`](adapter-protocol.md) — one JSON object per line each way, non-finite
values as the *strings* `"NaN"`/`"Infinity"`, `{"error": …}` as a refusal rather than a value,
flush after every answer, deterministic answers for identical input. Then copy
`software/examples/beam.py`.

A new language earns its place by demonstrating a *different boundary property*. Python is there
because it shares no serialiser with APORIA and therefore has to get the number encoding right by
itself. C++ justifies itself the same way, and the justification is measured: `software/examples/cpp-solver`
shows that the compiler is part of the arithmetic (one source, two builds, opposite verdicts, each
bit-identical to Rust's own one-rounding and two-rounding forms), that a native program can die by signal,
and that a program honouring the user's locale can write a decimal comma (the test builds the variant without
the pin and requires it to break). A further language would have to show a property these do not,
otherwise it is a checklist entry, and this repository has decided not to have those. Nothing here is a placeholder: there is no
stub CUDA backend, no unwired assembler kernel, no dormant plugin system.

## Archives, replay and measurement

[`reproducibility.md`](reproducibility.md) covers the format and the four statuses. Two rules apply
to anyone changing them:

- **An archive is a byte contract.** Every artefact is digested by `manifest.json`, so anything that
  changes bytes changes the archive. `.gitattributes` has a rule for every tracked file precisely so
  that a checkout cannot rewrite one; `aporia-cli/tests/byte_contract.rs` asks git what a fresh
  checkout would write and digests *that*, and asserts every tracked file declares its line endings.
  If you add a file type, add its rule — the test will tell you, and a clone will not.
- **Never overwrite a measurement.** Results files are named for their identity: a digest of the
  results schema, the plan and the corpus entries covered. `aporia-bench run` refuses to write a
  second file for the same identity, because two runs of one plan differ only in `wall_ms`. When a
  field's *meaning* changes, bump `harness::RESULTS_SCHEMA` — that is what `aporia.results/2` is, and
  what makes the corrected run a new identity instead of a squatted one. Old files are history and
  stay untouched.
- **Anything a measurement can be compared on belongs in the plan, not in a constant.** The identity is
  a digest of schema, plan and entries, so a knob that changes what a number means but is not in the
  plan lets two different experiments share a filename — which the harness then refuses, looking like a
  bug. That is why the sampling rates, the atlas thresholds and the `--ablate` channel list are all in
  `plan_json`, and why a new arm of any comparison has to be added there rather than passed through
  some other way.
- **Adding a strategy: one enum, one driver, nothing else.** `Strategy` (name, `parse`, `ALL`, `names`)
  in `aporia-search/src/plan.rs`, the family set it may use in the same file, and its placement rule in
  `campaign/acquire.rs::choose_point`. The budget, the charging, the atlas and the retrospective pass are shared
  by construction — a strategy chooses where to go and does not decide what the evidence means — so an
  arm that needs its own labelling or its own accounting is not a strategy and belongs somewhere else.
  `Family::LevelSet` was appended to the end of the family list rather than inserted, because decisions
  and results rows name those indices and old files have to keep meaning what they say
  (`a_family_index_does_not_move_underneath_an_archive`). The three older arms' trajectories are pinned
  by digest in `aporia-search/tests/strategies.rs`: adding an arm is exactly the change that can move
  them by accident, and a moved trajectory would silently invalidate every published comparison.
- **A baseline is not removable because it performed badly.** `levelset` reaches as many entries as the
  multi-evidence search and resolves more of them across seeds; the baseline comparison is recorded as "not separated" and
  the arm stays in the default plan. Tuning a baseline against a desired outcome, or dropping one that
  wins, is the same error in the other direction.

## Adding a law to the catalogue

1. Write `software/domains/<field>/<id>.ap`. The title is the law's proper name and what it says; the range is the one for
   which the law is stated; every quantity has its unit. Start from a neighbour: `aporia domains show ID`.
2. Work out by hand for which share of the range the rule holds, and add the entry to `software/domains/index.json` with that
   share and the reason (`why`). **Do this before you run the prover.** If the two disagree, find out which is wrong; the
   number in the index is never copied from the output.
3. From `software/`, write the list and the page, and then check:

```bash
APORIA_WRITE_TABLES=1 cargo test --release -p aporia-cli --test domains
```

```bash
cargo test --release -p aporia-cli --test domains
```

A law that cannot be written in the language belongs into the issue about missing fields (#257), with what was missing.

## Recording an experiment

0. Write the contract down before running anything: the arms, the corpus, the budgets, the seeds, the
   rates that cost evaluations, and the metric that decides — with the thresholds for supported,
   partially supported, unsupported and unresolved. An experiment whose comparison is chosen after the
   arms run is a narrative. Then pilot it on a few entries at one budget and one seed: the pilot's job
   is to prove the measurement is *possible* (identities distinct, costs equal, output interpretable),
   never to pick the metric. Both pilots run so far found a defect the test suite could not: a
   comparison block that named three arms after the plan measured four, and archive directories named
   so that the channel ablation's eleven arms overwrote each other.
1. Run it. `aporia-bench run --budgets … --seeds …` writes `results-<identity>.json` and archives
   every top-of-ladder campaign, replaying each before reporting. An ablation arm (`--ablate …`) is a
   separate plan, so it gets its own identity and cannot overwrite the full instrument's file; the run
   says so on the console instead of printing a strategy verdict it is not entitled to give.
2. Compare it against the previous run, field by field, and say what moved. Every "this change did
   not affect the measurement" claim in the results README is a run that was diffed, not an
   assertion. Use the committed tooling: `aporia bench verdict <file>` for a strategy ladder,
   `aporia bench e2 <full.json> <arm.json>…` for ablation arms (it refuses to pair documents that
   were not one experiment with two masks, and `--json` gives the machine-readable form), and
   `aporia compare` for archives.
3. Write the numbers into `software/benchmarks/results/README.md` **from the file that now exists**,
   never from what you expect it contains. Label historical runs as historical. Where a result is
   missing, say it is missing.
4. Record the environment: the results document writes it for you (OS, arch, pointer width,
   toolchain detected from the compiler, corpus path, and the sampling rates that cost evaluations —
   `plan` carries those because a measurement whose sampling costs are unrecorded cannot be compared).

Numbers are only documented if they were measured. No fabricated speedups, detections, benchmark
rows, citations or "successful build" claims; `TRUSTED` is never described as *proven correct*.

A null is a result and gets written as one. The baseline comparison did not separate the search strategies; the channel ablation did not
support the claim that fusing five channels localises something no subset localises. Neither null is
a reason to change the instrument after looking: removing a baseline because it performs badly, or a
channel because it looks unhelpful, destroys the comparison that made the finding possible.

## How a milestone is worked

The method that produced the recent milestones, written down so it can be checked and repeated. None of it
is a rule the tooling enforces; each step exists because skipping it cost something.

1. **Read the roadmap and the open issues, pick the item whose evidence can be produced on the machine at
   hand, and say what would count as done before writing code.** An item that needs a platform, a model or a
   service that is not here (Windows toolchains, a hosted model) is left on the roadmap with the reason, not
   built blind. Where a platform has a CI runner but not a local machine (macOS), the first run in CI is
   the test, and the commit message says it has not run.
2. **A gate before every commit, not at the end.** `fmt`, `clippy -D warnings` on the workspace and on the
   Windows and macOS targets, `cargo doc -D warnings` (CI fails the documentation job on a link to a private
   item), then the tests of the crates touched. A commit is made only if all of it passes, and the gate exits
   non-zero so a chained command cannot hide a failure (it did, three times, before it did).
3. **One coherent unit per commit, pushed as it is made.** The message says why, what was measured, and what
   was not. A commit that changes behaviour carries its test, and a test is first seen to fail without the
   change where that can be arranged.
4. **Open a draft pull request early** so that every platform runs while the next unit is written. A push
   cancels the run in progress, so a result that is wanted (the first macOS run) is waited for before the
   next push.
5. **Measure against the real thing once, by hand, and keep the measurement.** The host allow-list was
   checked with real `cargo`, `pip`, `npm` and `go` against the real registries (`aporia-cli/tests/real_network.rs`,
   `#[ignore]`d because it needs the internet); that found two defects no mock had (`NO_PROXY=""` read by npm
   as every host, and a global `npmrc` outranking `HTTPS_PROXY`). A claim about behaviour that was only
   tested against a stand-in says so.
6. **Review the branch before it merges** (`/code-review`), fix what it finds in a commit of its own that
   names the finding, and re-run the gate. The review of the allow-list found one false statement in a
   report (an allowed connection counted only when it closed) and one widening (a degraded run had the whole
   network): both fixed and tested.
7. **Say what is not established, in the same commit as what is.** `documentation/live-model.md` records
   that its first twenty-four runs were not blind, because the project told the model the answer (#136), next to
   what those runs do show. A correction to an earlier claim is made where the claim was, with the reason.
8. **Merge with a merge commit** after the checks are green, so the history keeps the units, and write the
   issue references and the authorship trailers into it.

**Working inside a shared memory limit.** A cloud session's processes share one memory limit (14.3 GB here),
and the kernel kills the largest process when it is exceeded: that was a local model server holding a 9.7 GB
mapped model when a build and a test run started. Heavy builds and a loaded model do not run at the same
time; a process that is killed is reported as killed, not as the model failing. When something is killed for memory, look at what the memory *was* before deciding what fits: three milestones
of "this model is too large for this machine" were one default (`logits_all`) in the model server.

## Commit style

Small, coherent, dependency-ordered units; each commit leaves the tree building and its own message
says *why*. `scripts/verify-commits.sh HEAD~n..HEAD` is the check that each tree really does. Not
meaningless microcommits, and not a bundle: an interface change plus its call sites is one unit, a
documentation page plus the measurement it reports is not.

A user-visible change also gets a line in `CHANGELOG.md`, and a change to a written record's format a line
under "Record schemas". Before a push: relevant tests, `cargo check --workspace --all-targets`, `cargo fmt --check`, clippy
when the machine allows it, verify the committed tree, and `git ls-files | grep -c "^docs/"` must
print `0`. If a gate could not run, record the gap in the commit message or the results README
rather than implying it passed.
