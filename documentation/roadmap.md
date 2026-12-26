# Roadmap

This is the one roadmap. It is kept in the repository so that what it says can be checked against the code
in the same commit; the tracking issue (#89) points here and carries no plan of its own. A box is ticked
only when its tests and gates pass, and a claim names the evidence.

The work is four workstreams that do not substitute for one another. Progress in one says nothing about the
others: a sandbox that is stronger does not make a model run better, and a better ladder does not make a
sandbox safer. The product charter ([product-charter.md](product-charter.md)) and the historical research
records are unchanged by this file.

## 1. Product: the agent a person can actually use

Charter §10 asks for an agent that inspects a project, finds what it does not know, proposes experiments,
asks permission, runs them, changes the project, shows before and after, and leaves a record that can be
checked. The scripted harness drives that whole chain through the real binary on three demonstration
projects (Python, Node.js and a Rust crate), and through interruption, resume, refusal, export and an
integrity check of the record (`software/crates/aporia-cli/tests/agent_*.rs`).

- [x] inspect → gaps → plan → approve or deny → run → change → re-measure → backlog → report, scripted
- [x] failed, contradictory and timed-out experiments stay in the record and do not end the investigation
- [x] a reverted change leaves nothing to export; an authorised export round-trips through `git`
- [x] interruption and resume; a corrupt journal is a named refusal; a record altered afterwards is an
      integrity failure and not printed as verified
- [x] provider through an HTTPS proxy (#84), a ranked backlog (#114), a Rust demonstration (#117)
- [x] **a real model driving it (#87).** Forty runs against local servers, twenty-one of
      them committed as verifiable records. They found defects no script could show, in the provider, the tool schemas,
      the host's checks and the demonstrations themselves, which told the agent the answer until run 25 (#136).
      **Runs 25 and 26 were blind**: a 30B model at 2 bits, on four CPU cores, found the defect in the Python and
      in the Node.js demonstration, fixed it and measured the fix (see [live-model.md](live-model.md)). One run
      each: two observations, not a rate. Runs 27 to 29 were on a published npm package and did not fix it; they found
      five defects of the host (#147 to #150 among them), now fixed.
- [x] first use (#137): `aporia doctor`, `aporia demo`, a session that runs by itself and stops only to ask, a plan
      that can be sent back, records named by id, and binaries built, unpacked and used on four platforms by
      `.github/workflows/release.yml`. Open: publishing a release, and somebody else using it.
- [x] an ordinary project (#144): packages from PyPI, npm, crates.io and the Go proxy run with the dependencies
      installed for them (#140), links and oddly named directories are copied (#141, #142), a program may use every
      core and a long suite may finish (#143), and the end of long output reaches the model (#145)
- [x] notice a recorded result that was edited by hand (#139)
- [x] a reply that never ends is noticed and cut off (#151), and a patch no longer undoes a person's own edits (#152)
- [x] a live model fixing a project that was not written for this repository (#155): four of the six cases of
      the [field trial](field-trial.md), graded by a check the model never sees. It broke the other two and called both
      a success. A command now also runs on the original files and the differences are shown (#162), which did not keep
      the model from the same mistake in run 38
- [x] the answer to an edit quotes what the project's own documentation says about the changed names, and so does the
      report (#166). In run 39 the model read the sentence that its change went against, and kept the change
- [ ] a fix that is wrong in a way no command showed: in run 32 no input that went wrong was tried after the change.
      **Next** (#171): run the old and the new function on many inputs and show which results changed. Measured before
      building ([change-sweep](../software/research/change-sweep/README.md)): of 57 wrong changes that one documented
      example does not show, that shows 43 or 44
- [x] who else does this, what they do better and what to take from it: [the field](landscape.md) and
      [related research](related-research.md), as data with a source and a day for each entry
- [ ] the report says which files were read and how much of each (#172)
- [ ] a record that was rewritten whole is noticed: a head the reader has kept, then a signature (#173)
- [ ] a number in a finding is shown with the run and the line it is from (#174)
- [x] a blind fix in the Rust demonstration (run 40), which completes the three. It showed that `cargo test` was hardly ever
      compared with the original files (#169)
- [ ] enough different runs for a rate, on public defects and against a hundred-line agent (#175). A finding's quantities are
      checked against the evidence it cites (#129); a check for invented *content* without numbers is a research
      question.
- [x] per-host network (`aporia agent --allow-host`, Linux and macOS): see §2, item 5
- [x] ask-before-network (`aporia agent --ask-network`): a plan asks for the host's network in its scope, a
      person approves it with the rest, and a revision that newly asks is put to them again. Tested through
      the real binary (granted when asked, denied when not asked, refused beyond the ceiling). What it does
      not do is narrow the network: the grant is still the host's whole network (see §2, "Network, per
      host").

- [x] performance, measured ([performance.md](performance.md)): the interpreter's per-block allocation and
      a single-threaded grid walk were the levers (loop-heavy evaluator ×1.2, `bench verify` ×2.0 to ×2.5);
      hand-written assembly was measured against compiler output and has no advantage (0.78× to 1.02×);
      a compiled evaluator is bounded at 1.8× on `verify` and 1.05× on a campaign and is not built.
- [x] a C++ external program, with what only native code shows (`software/examples/cpp-solver`): the compiler
      is part of the arithmetic, a native program can die by signal, a localised program can write `1,25`.

## 2. Execution security: what a program the model starts can and cannot do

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

Done in this milestone (#86, #120): the four-state report (`enforced`, `unsupported`, `degraded`,
`refused`) per protection in every result and in the journal; Landlock ABI negotiation; the seccomp
allowlist; a defect found by test (descriptors the host left open reached the program); cgroup v2; the
macOS Seatbelt view; the Windows job object; the Windows AppContainer view (first slice, #122); adversarial tests for exhaustion, kernel interfaces, nested
namespaces, mounts, `/proc`, sockets, detached processes and inherited descriptors.

Open, in order of value:

1. **Windows boundary, the rest.** The AppContainer view exists and is measured on the Windows runner
   (`aporia-sandbox/tests/appcontainer.rs`). Still open: make real toolchains run inside it (cargo fails
   to start rustc because the NUL device is refused to the container, and the Node.js demonstration fails
   too; a design that keeps the boundary and the NUL device, such as a restricted token with an integrity
   level, has to be measured) so the Python, Node.js and Rust demonstrations run enforced instead of
   through the degraded mode, which on Windows now skips the container; adversarial tests beyond the probe
   (named pipes and the registry; a child of the command was measured to be inside the same view); other
   Windows versions. Another design to measure (#176): a local account of its own behind a firewall filter, as
   Anthropic's sandbox-runtime has it. Done since the first slice: the network grant is measured to connect, and the access
   a killed host leaves is swept by the next command.
2. **Older kernels, really.** Landlock is tested at every ABI ceiling on the one kernel the test runs on,
   which is the same code with a lower number and not an older kernel. A kernel without Landlock, below
   5.13, needs a VM in CI (qemu or a microVM). Until then those rows are untested and said to be.
3. **The allowlist, measured on aarch64.** The system calls were traced on x86-64; aarch64 is the same list
   minus the legacy calls, verified by running the toolchains under the filter, not by tracing there.
   Trace there, add Go, Java and Ruby toolchains if the product is to support them, and re-derive the table.
4. **macOS without a deprecated command.** `sandbox-exec` is deprecated by Apple. A direct `sandbox_init`
   would remove the dependency on it and still needs the one `unsafe` crate. The view also shares the
   host's PID space and `/tmp`.
5. **Network, per host: done on Linux and macOS, open on Windows.** `--allow-host` gives programs named
   hosts only, through a host-side `CONNECT` proxy. On Linux the proxy is the one way out of the view's empty
   network namespace; on macOS the Seatbelt profile has one network rule, for the proxy's loopback port,
   probed from inside before each command. Both measured natively in CI, and the four registry presets
   measured with the real toolchains against the real services. Still open: Windows (an AppContainer
   cannot reach the host's loopback without an exemption that would widen it), a tool that takes its proxy
   only from a config file the view can read, and any inspection of the tunnel's content. A plan can ask for
   named hosts in its scope (`scope.network_hosts`, under `--ask-network`), and a person approves the list.
6. **A stronger backend for the people who need one.** The kernel is shared in every view. A microVM or a
   user-space kernel backend, selectable, with the same four-state report. microsandbox (a virtual machine per
   program) and gVisor (offered by Gemini CLI) are the ones to look at first ([the field](landscape.md)).

## 3. Portability: where the numbers and the tools are known to work

CI runs the whole suite natively on Linux x86-64, Linux aarch64, macOS (Apple silicon) and Windows, plus
Linux at the minimum supported Rust (1.88), the documentation build, the corpus gate and an every-commit-
builds check. [portability.md](portability.md) says what each tier does and does not establish.

- [x] native linker workflow on Windows (#118), proxy (#84), the verifier on every grid (#107)
- [x] a Rust project's toolchain found when it is installed by a package manager and not in the cargo home
      (found on the macOS runner)
- [ ] reproducing the published measurements on a second platform is still an open question and is not
      implied by the tests passing there
- [x] musl (x86-64 and aarch64), FreeBSD (x86-64) and Windows on ARM64 are **type-checked** in CI (#126 found
      and fixed a compile break on aarch64 musl): every crate except `aporia-agent` and `aporia-cli` on musl
      and FreeBSD, the whole workspace on Windows ARM64. That is a check, not a test, and **none of them is
      claimed to work**.
- [ ] a full build on musl or FreeBSD: the HTTPS provider uses `native-tls`, which needs the target's
      OpenSSL. Either a vendored OpenSSL or a different TLS backend is a packaging decision for the owner;
      until then those two crates are not built there.

## 4. Science: what the instrument can claim

Nothing here is a code defect, and none of it moved in this milestone.

- ablate the *fusion machinery* (calibration, correlation discounting), which E2 did not (E3/E4)
- the definition of `TRUSTED` is unresolved after E1.3b, E1.4 and E1.5; the next pre-registration should
  target the mechanism question E1.5 could not compute
- no ladder has ever used an external program: the adapter is tested, not measured
- the comparison with AK-MCS itself, which exists as a program (#177), instead of with our own arm of that shape
- resolution: regions narrower than a depth-12 leaf are unreachable by construction (3 of 9 geometry
  entries); decide between a finer policy and per-region reporting before more corpus is added

## Repository

- [x] CI, dependabot configuration, documentation build, corpus gate and `bench verify`/`audit` (#85, #108)
- [ ] branch protection on `main`, private vulnerability reporting and Dependabot security updates are
      repository settings. They were attempted through the API during this milestone and refused (HTTP 403
      on every write), so they are **not enabled**; the repository owner can turn them on under Settings.
      For branch protection, require these checks (the job names in `.github/workflows/ci.yml`): `fmt and
      clippy`, `minimum supported Rust (1.88)`, `documentation links`, `corpus gate`, `test (ubuntu-latest,
      release)`, `test (ubuntu-latest, debug)`, `test (ubuntu-24.04-arm, release)`, `test (macos-latest,
      release)`, `test (windows-latest, release)`, `every commit builds`; forbid force-pushes and deletion.
