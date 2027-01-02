# What works today, and the evidence

This page is the record of what is finished. A line is here only when its tests and gates pass, and a claim names its
evidence, so that it can be checked against the code in the same commit. What comes next is the
[roadmap](roadmap.md); what does not work is in [limitations](limitations.md).

## Proofs, and the laws they were tried on

- **`aporia prove`** decides every `require` of a model for all inputs of its domain, for the real numbers and for what
  IEEE 754 binary64 calculates: `crates/aporia-proof`, with tests that run hundreds of programs at points of the proven
  boxes, and with planted mistakes in the prover that these tests caught.
- **Proofs that reach further than intervals**, the first milestone of the roadmap (#236 to #240, 27 December 2026):
  - an inequality whose two sides meet, by Bernstein polynomials, repeated factors and sums of squares, in fractions that
    are never rounded (`tests/algebra.rs`);
  - what binary64 calculates, by keeping the rounding errors apart, and a bound of them for every input
    (`tests/rounding.rs`, a million samples);
  - every whole number n, by induction over a loop, and whole numbers of any size (`tests/induction.rs`);
  - how many solutions an equation has (`tests/solutions.rs`);
  - the solution of a differential equation, and not what a method makes of it (`tests/flows.rs`).

  Seventeen mistakes were planted in this code. The tests caught ten at once, and tests were added for six more. The last one
  switches off a check of something that is right by construction.
- **A second program checks the proofs** (#241): `software/checker/aporia_check.py`, in Python, without a line of APORIA's code. CI
  runs it on the proofs of all laws and of 42 corpus models, and on 200 damaged certificates, which it has to refuse.
- **Lean confirms it** (#242, #243). `aporia prove --lean` writes a model as statements in Lean 4.37 with Mathlib. A checker that is
  written and proven in Lean decides 118 of the 151 laws in Lean's kernel, 30 more have a proof by hand, and three are stated and
  not proven. CI builds all of it and refuses any axiom that is not Lean's own ([`software/lean`](../software/lean/README.md)).
- **The agent and Lean** (#244, #246): `check_proof` says what a theorem rests on and whether its statement was changed, and
  `find_theorem` whether Mathlib has it already.
- **Is it the statement that was meant?** (#245) `aporia examine` says a statement back with its units and shows where it stops
  being true. It brings the slips that nobody notices in laws without exception from 29% to 9%.
- **[151 laws in 54 fields](domains.md)**, 15 of the fields in mathematics. The share of the inputs for which each holds was
  worked out by hand, and `crates/aporia-cli/tests/domains.rs` proves all of them again and compares.
- **The units of the SI**: seven base units, 22 with special names, and eleven constants that are exact by definition.
- **The agent can prove** a model's rules in the sandbox, with `prove_model`; an undecided proof does not count as passed.
- **[A language one can write in](language.md)** (#266–#273): units that cannot be mixed by accident, numbers with units, conversions,
  constants, functions, sums, numbered loops, formulas with cases, and messages that say what to write instead. Forty models of a
  newcomer are a test.
- **Conditions, and statements about more than a box** (#274–#276): `assume`, `or` and `implies`, ranges with an end that is left out or
  missing, and other models as functions. Proofs of 700 random models with such conditions are tried at a hundred thousand points.
- **The arithmetic under it** (#282, #288): the four rounded operations are [proven or tried](../software/verification/README.md) outside of Rust, and
  sums of products of intervals run in assembly on Intel and ARM, with the same bits as the reference.
- **From a model to C** (#289, #290): [`aporia compile` and `aporia flags`](compile.md). All 151 laws give the same bits as C with GCC and
  Clang on x86-64 and on AArch64; CI does it on both processors at every change. Young's inequality is the law that a fused
  multiply-add breaks. Writing it found three results that depended on the machine (#311, #312, `cbrt`) and a rule about a
  program's output that was never judged (#313).
- **Why a rule is not proven** (#281): one of eight reasons, with its place in the text and a next step, and a range of one input on which
  it is proven as it stands. 9,000 random models: 1,296 counterexamples and 4,243 such ranges were tried at points, and none was contradicted;
  449 of the counterexamples were too close to a tie to be judged that way (`software/checker/random_models.py`).
- **[In a browser](browser.md)** (#280): one file, no request can leave it, and the same words as the program for all 151 laws
  (`software/web/same.js`, `software/web/test.js`).
- **[In an editor](editors.md)** (#277): `aporia fmt`, a language server, an extension for VS Code. Tested through its pipes and with a stand-in;
  nobody has used it in a real editor yet.
- **Our own code, looked at by programs that are not ours** (#282 to #287): Kani and CBMC on the arithmetic, Miri, valgrind and the sanitizers on
  the `unsafe` code, CrossHair and mypy on the second checker, mpmath on the machine's library, and [a mistake planted in each part](../software/scripts/planted.py)
  that its check has to notice.
- **[From a guess to a theorem](discovery.md)**: the condition under which a rule holds (#247, in part; `tests/hypothesis_catalogue.rs`
  compares each one of the catalogue with its law), in Lean where it is linear (`aporia-cli/tests/lean.rs`); the constants a number
  is made of (#249); whether a formula is an antiderivative (#250, in part); finite problems, with refutations that a separate checker
  accepts (#248, `aporia-proof/tests/finite.rs`). And [fifty open problems drawn at random](../software/research/open-problems/results.md) (#251): none settled, a finite part
  of seven decided.
- Open: what [a verdict rests on](trust.md) and nobody else has checked, first of all the reading of a model and the translation into Lean;
  and what [cannot be written](language.md#what-cannot-be-written) in the language.

## The agent

Charter §10 asks for an agent that inspects a project, finds what it does not know, proposes experiments,
asks permission, runs them, changes the project, shows before and after, and leaves a record that can be
checked. The scripted harness drives that whole chain through the real binary on three demonstration
projects (Python, Node.js and a Rust crate), and through interruption, resume, refusal, export and an
integrity check of the record (`software/crates/aporia-cli/tests/agent_*.rs`).

- inspect → gaps → plan → approve or deny → run → change → re-measure → backlog → report, scripted
- failed, contradictory and timed-out experiments stay in the record and do not end the investigation
- a reverted change leaves nothing to export; an authorised export round-trips through `git`
- interruption and resume; a corrupt journal is a named refusal; a record altered afterwards is an
  integrity failure and not printed as verified
- provider through an HTTPS proxy (#84), a ranked backlog (#114), a Rust demonstration (#117)
- **a real model driving it (#87).** Forty runs against local servers, twenty-one of
  them committed as verifiable records. They found defects no script could show, in the provider, the tool schemas,
  the host's checks and the demonstrations themselves, which told the agent the answer until run 25 (#136).
  **Runs 25 and 26 were blind**: a 30B model at 2 bits, on four CPU cores, found the defect in the Python and
  in the Node.js demonstration, fixed it and measured the fix (see [live-model.md](live-model.md)). One run
  each: two observations, not a rate. Runs 27 to 29 were on a published npm package and did not fix it; they found
  five defects of the host (#147 to #150 among them), now fixed.
- first use (#137): `aporia doctor`, `aporia demo`, a session that runs by itself and stops only to ask, a plan
  that can be sent back, records named by id, and binaries built, unpacked and used on four platforms by
  `.github/workflows/release.yml`, with an installer for each system, wheels and a Homebrew formula, installed on clean machines there
  (#279). Open: publishing a release, and somebody else using it.
- an ordinary project (#144): packages from PyPI, npm, crates.io and the Go proxy run with the dependencies
  installed for them (#140), links and oddly named directories are copied (#141, #142), a program may use every
  core and a long suite may finish (#143), and the end of long output reaches the model (#145)
- notice a recorded result that was edited by hand (#139)
- what else a change alters: the original and the changed version of a Python function on a thousand inputs, and one example
  of each kind of difference (#171, #222). On the repair of run 32, which broke results and was called a success, a broken
  one is on the first line (`software/crates/aporia-cli/tests/try_inputs.rs`)
- a project's own list of what stays out, `.aporiaignore` (#220, `software/crates/aporia-cli/tests/ignore_list.rs`)
- what the model read: each file it opened and how many of its lines, counted by the host, and the changed files it did not
  read to the end (#172, `software/crates/aporia-cli/tests/what_was_read.rs`)
- files that hold credentials (`.env`, private keys, logins of known tools) stay out of the copy, are named at the start and
  in the report, and are shown by no tool (#179); a canary in them reaches neither the model nor the record
  (`software/crates/aporia-cli/tests/credentials.rs`)
- a reply that never ends is noticed and cut off (#151), and a patch no longer undoes a person's own edits (#152)
- a live model fixing a project that was not written for this repository (#155): four of the six cases of
  the [field trial](field-trial.md), graded by a check the model never sees. It broke the other two and called both
  a success. A command now also runs on the original files and the differences are shown (#162), which did not keep
  the model from the same mistake in run 38
- the answer to an edit quotes what the project's own documentation says about the changed names, and so does the
  report (#166). In run 39 the model read the sentence that its change went against, and kept the change
- who else does this, what they do better and what to take from it: [the field](landscape.md) and
  [related research](related-research.md), as data with a source and a day for each entry
- a blind fix in the Rust demonstration (run 40), which completes the three. It showed that `cargo test` was hardly ever
  compared with the original files (#169)
- per-host network (`aporia agent --allow-host`, Linux and macOS), described [below](#execution-security-what-a-program-the-model-starts-can-and-cannot-do)
- ask-before-network (`aporia agent --ask-network`): a plan asks for the host's network in its scope, a
  person approves it with the rest, and a revision that newly asks is put to them again. Tested through
  the real binary (granted when asked, denied when not asked, refused beyond the ceiling). What it does
  not do by itself is narrow the network: without named hosts the grant is the host's whole network.
- performance, measured ([performance.md](performance.md)): the interpreter's per-block allocation and
  a single-threaded grid walk were the levers (loop-heavy evaluator ×1.2, `bench verify` ×2.0 to ×2.5);
  hand-written assembly was measured against compiler output and has no advantage (0.78× to 1.02×);
  a compiled evaluator is bounded at 1.8× on `verify` and 1.05× on a campaign and is not built.
- a C++ external program, with what only native code shows (`software/examples/cpp-solver`): the compiler
  is part of the arithmetic, a native program can die by signal, a localised program can write `1,25`.

## Execution security: what a program the model starts can and cannot do

State, per mechanism and platform. "Tested natively" means a CI job on that operating system ran the test;
nothing is claimed for a platform that did not.

| mechanism | Linux x86-64 | Linux aarch64 | macOS | Windows |
|---|---|---|---|---|
| private view (user, mount, PID, IPC, UTS, net namespaces; read-only root; capabilities dropped) | enforced, tested natively | enforced, tested natively | n/a | n/a |
| Landlock ruleset, ABI negotiated 1–7 | enforced where the kernel has it, tested at every ceiling on one kernel | same | n/a | n/a |
| seccomp | denylist (default) and measured allowlist | same, x32 killed, other architectures `unsupported` | n/a | n/a |
| closing inherited descriptors | enforced, measured from inside | same | same code path, tested natively | handle list of the three standard handles, measured from inside, tested natively |
| per-tree memory and task limits | cgroup v2 where delegated (CI delegates one); else per-process `setrlimit` | same | per-process `setrlimit` | job object, tested natively |
| process-tree teardown | PID namespace + `cgroup.kill` | same | process group only | job object, tested natively |
| filesystem and network boundary | enforced | enforced | Seatbelt profile, probed before each command, tested natively | AppContainer with per-path grants, probed from inside before each command, tested natively, strict mode only: cargo was measured to fail inside it (NUL device), so the degraded mode runs unboxed |

Behind the table (#86, #120): the four-state report (`enforced`, `unsupported`, `degraded`,
`refused`) per protection in every result and in the journal; Landlock ABI negotiation; the seccomp
allowlist; a defect found by test (descriptors the host left open reached the program); cgroup v2; the
macOS Seatbelt view; the Windows job object; the Windows AppContainer view (first slice, #122); adversarial tests for exhaustion, kernel interfaces, nested
namespaces, mounts, `/proc`, sockets, detached processes and inherited descriptors.

On Linux and macOS a program can be given named hosts only (`--allow-host`), through a host-side `CONNECT` proxy. On
Linux the proxy is the one way out of the view's empty network namespace; on macOS the Seatbelt profile has one network
rule, for the proxy's loopback port, probed from inside before each command. Both are measured natively in CI, and the
four registry presets were measured with the real toolchains against the real services. A plan can ask for named hosts in
its scope (`scope.network_hosts`, under `--ask-network`), and a person approves the list.

On Windows the network grant is measured to connect, and the access that a killed host leaves is swept by the next command.

## Where it is known to work

CI runs the whole suite natively on Linux x86-64, Linux aarch64, macOS (Apple silicon) and Windows, plus Linux at the
minimum supported Rust (1.88), the documentation build, the corpus gate and an every-commit-builds check.
[portability.md](portability.md) says what each tier does and does not establish.

- native linker workflow on Windows (#118), proxy (#84), the verifier on every grid (#107)
- a Rust project's toolchain found when it is installed by a package manager and not in the cargo home (found on the
  macOS runner)
- musl (x86-64 and aarch64), FreeBSD (x86-64) and Windows on ARM64 are **type-checked** in CI (#126 found and fixed a
  compile break on aarch64 musl): every crate except `aporia-agent` and `aporia-cli` on musl and FreeBSD, the whole
  workspace on Windows ARM64. That is a check, not a test, and **none of them is claimed to work**.

## The repository

- CI, dependabot configuration, documentation build, corpus gate and `bench verify`/`audit` (#85, #108)
- the pages are checked: every link, every command in them, and every table that is made from data
