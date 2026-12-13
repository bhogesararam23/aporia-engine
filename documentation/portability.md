# Supported platforms, and what is actually known about each

This page states what APORIA has been *run on*, what it is expected to work on, and what nobody has
checked. It is deliberately not a compatibility badge: the tiers below are separated by whether a
measurement exists, and the absence of one is written as the absence of one.

## Prerequisites

Required:

- **Rust**, edition 2024. The workspace declares `rust-version = "1.88"` in `software/Cargo.toml`;
  everything published here was built with **1.99.0** (`rustc -vV`, 2026-09-28). There is no
  `rust-toolchain.toml` on purpose — pinning would force a download on someone who does not want one,
  and the MSRV declaration is the checkable part of the policy.
- **A link toolchain for the target**: MSVC 14.44 + Windows SDK on `*-pc-windows-msvc`, `cc`/`ar` on
  Linux, the Xcode command line tools on macOS. Rust installs none of these.
- **git**, for three tests that ask it what a checkout would write
  (`aporia-cli/tests/byte_contract.rs`). Without git those print `SKIP` on stderr.

Optional, each for exactly one thing:

- **Python 3** — `software/examples/beam.py`, the language-independent adapter fixture. Seven tests
  in `aporia-adapter/tests/python_program.rs` run it; without an interpreter they print `SKIP`.
  Python is not a dependency of APORIA: the core never starts it, and nothing is installed for it.
- **A POSIX shell with `awk`, `grep`, `tar`, `mktemp`, `sleep`, `tr`, `cut`, `ls`** — the helper
  scripts in `software/scripts/`. Every one of them is a convenience wrapper around a `cargo` command.
  Nothing in the Rust code calls a shell, and no correctness property lives only in a script except
  where this page says it does.

`curl` appears only in `bootstrap-windows.sh`, which downloads a toolchain on a machine that has
none. It is a first-run convenience, not a project dependency.

## Tiers

| tier | platform | status |
|---|---|---|
| 1 — measured | Windows 11, x86_64, MSVC, Rust 1.99.0 | Everything in this repository was built, tested, measured and archived here. Every published number, every replay, every gate run. |
| 2 — tests pass, measurements not reproduced | Linux x86_64 (current stable in CI; Rust 1.97 in the audit that preceded it), and the build on 1.88, the declared minimum | `cargo test --release --workspace` passes on Linux x86_64 and `cargo check --workspace --all-targets` passes on 1.88, both by hand in a 2026-12 audit and now on every push in CI. The ladder was **not** re-run there, so no published number has been reproduced off Windows. The Rust code keeps platform-specific branches to a few places: the sandbox (ending a child's process group on Unix and its tree on Windows, path checks) and tests that need links or a particular shell. Elsewhere it spawns one kind of child process through `std::process::Command` with no shell, writes no path separator by hand into any digested artefact, and does its own float formatting. |
| 2b — CI-checked | macOS (the GitHub `macos-latest` runner, Apple silicon) | `.github/workflows/ci.yml` builds and tests on Linux, macOS and Windows on every push. The first macOS run found two things: a committed archive did not replay because `sqrt` of a negative is NaN with the sign bit **set** on x86 and **clear** on Arm, so replay now treats any NaN as equal to any other (a NaN's sign and payload are not specified by IEEE 754; the `nan` and `invalid_domain` flags and every non-NaN value are still compared bit for bit); and macOS refuses the committed test TLS certificate's ten-year validity, so on macOS those tests generate a 30-day certificate with the system `openssl` command and run (see `crates/aporia-agent/tests/fixtures/tls/README.txt`). Nothing on this row has been *measured* there: no ladder was run. |
| 3 — not claimed | 32-bit targets, other architectures, non-MSVC Windows toolchains, anything without a C toolchain | Unexamined. `pointer_width` is recorded in every archive, so a future run there is at least distinguishable from a run here. |

CI also runs the suite on GitHub's `windows-latest`. That is a second Windows machine, not a re-measurement of tier 1: no ladder runs there. It found two test-only differences and nothing in the instrument: Windows environment-variable names are case-insensitive (a child sees `ComSpec` and `Path`), so the sandbox tests that compare names ignore case on Windows; and an untrusted-certificate refusal was seen to surface as a timeout instead of an unreachable error within that test's 2 s limit (why schannel stalls rather than fails was not established), so that test accepts either.

Promoting tier 2 to tier 1 is a small, well-defined job, and it is the first thing a new machine
should do:

```sh
cargo build --release && cargo test --release && cargo fmt --all --check && cargo clippy --workspace --all-targets
cargo run --release -p aporia-bench -- run --budgets 40,80,160,320,640 --seeds 1,2,3
```

The last command writes a results document whose `environment` block records the OS, architecture,
pointer width and toolchain of the machine that ran it, and whose measurement identity is the same
12 hex digits the Windows run produced — because the identity deliberately excludes the environment
(the same experiment, asked elsewhere). If the measured fields match, tier 2 becomes tier 1 with
evidence instead of expectation. If they do not, that difference is itself the finding, and it goes
in `software/benchmarks/results/README.md` rather than being explained away.

## Reproducibility, precisely

- **Numbers on the wire.** Every float that crosses a file or a pipe is written by Rust's own
  `Display` for `f64` — shortest round-tripping, locale-independent by language rule, no `LC_NUMERIC`
  anywhere in the path. Binary records are explicit little-endian (`to_le_bytes`, never `to_ne_bytes`),
  so a big-endian host reads the same values. SHA-256 is implemented here over bytes.
- **Line endings are a byte contract.** `.gitattributes` declares a rule for every tracked file, and
  `cargo test` checks both that the rule exists and that a checkout of a committed archive still
  matches its own manifest digests. A `core.autocrlf` clone of this repository gets the same bytes.
- **Archive ordering is not filesystem-dependent.** Findings are read in sorted filename order, and a
  manifest digests its artefacts in write order, so a filesystem that returns entries in another order
  produces the same archive.
- **The honest gap: transcendental functions.** Basic arithmetic is IEEE-754 and bit-reproducible
  across the platforms in question. `exp`, `ln`, `log10` and `powf`/`powi` are not specified bit-for-bit
  by IEEE-754; they come from the target's library. APORIA uses them in evidence strength (the excess
  function), in calibration and in significant-digit rounding. Replay compares **bits**. So an archive
  written on Windows is *not guaranteed* to reproduce byte-identically on Linux, and a reproduction
  failure (status `6`) on a different platform from the one that wrote the archive would be that
  difference, not a moved algorithm. Nobody has measured how large it is, because nobody has run the
  ladder twice on two platforms yet. The one data point is small and narrow: the committed archive
  `aporia-cli/tests/fixtures/archive-sqrt_domain` was written on Windows x86_64 and its replay passes in CI on
  Linux x86_64 and on macOS on Apple silicon. Its model is `sqrt`, which IEEE 754 does specify, so it does not
  test the caveat above. It did find a different cross-architecture difference: the NaN that an invalid
  operation produces has its sign bit set on x86 and clear on Arm, so replay treats any NaN as equal to any
  other ([reproducibility.md](reproducibility.md#replay)). Replay's semantics are therefore stated as: **bit-exact on the
  platform that produced the archive**; cross-platform equality is an open question, and the answer will
  be a measurement, not a relaxation of the check.
- **Execution isolation is Linux, macOS and (first slice) Windows.** The Linux private view (user, mount, PID, IPC, UTS and network
  namespaces, capabilities dropped, read-only toolchain) needs a Linux kernel with unprivileged user
  namespaces; CI lifts Ubuntu 24.04's AppArmor restriction on them and sets `APORIA_REQUIRE_ISOLATION=1`
  so that a runner that cannot isolate fails the sandbox tests instead of skipping them. The Landlock and
  seccomp layers are applied on top where the kernel has them; `APORIA_REQUIRE_LANDLOCK=1` makes a kernel
  without Landlock fail those tests too, and is set in CI only where the runner's kernel was checked to have it. The seccomp filter is
  written for x86-64 and aarch64 (the CI matrix runs both: `ubuntu-latest` and `ubuntu-24.04-arm`); x32 is
  killed and any other architecture is `unsupported`, never given another architecture's table. macOS
  builds a Seatbelt profile and probes it before each command (`sandbox-exec`, run natively on
  `macos-latest`). Windows builds an **AppContainer** for each command: a profile whose package SID is
  granted access, path by path, to exactly the exposures (the host's access lists are edited for the
  command's lifetime and restored when it ends), no network capability, and a launcher that starts the
  command with only its three standard handles; everything runs in a job object (kill on close, no
  breakaway, tree-wide memory and process limits, UI restrictions). Before the command runs, the
  launcher starts itself in the same container and tries to read and write outside the view, list the real
  profile directory, reach a non-loopback address and the host's loopback, and use a handle the host
  left inheritable; a container that fails its own probe refuses the command. This is tested natively on
  `windows-latest` (`aporia-sandbox/tests/appcontainer.rs`, and as its own CI job). What is **not**
  done on Windows: the container is built only in the strict mode. A first run on `windows-latest` found
  that `cargo` could not start `rustc` inside it ("failed to open NUL device for child stdin: Access is
  denied"), and the Node.js demonstration failed as well, so with `--allow-degraded-sandbox` a Windows
  command runs unboxed, as before, and the record says why; the demonstrations pass that flag. The
  `internetClient` grant is reported `degraded` and was measured to work: a container granted the
  network connected to a public address the host itself could reach, and one without it could not.
  Every spelling of the NUL device (`NUL`, `\\.\NUL`, `\\?\NUL`), for reading and for writing, is refused
  inside the container. A host killed mid-command leaves access entries, which the next command
  of the same user revokes from a journal. Nothing is claimed about Windows versions other than the
  runner's.
  A cgroup v2 limit on the process tree needs a delegated subtree, which the Linux runners do not have by
  default; CI creates one for an unprivileged test user and sets `APORIA_REQUIRE_CGROUP=1`.
- **Process teardown.** A command the agent starts leads a process group of its own on Unix, and a
  timeout, a cancellation or a normal exit kills the whole group; on Windows the command is in a
  job object and the whole tree ends with it. On Unix a process that starts its own session or group
  (`setsid`, a daemonising server) is outside the group and survives, except under the Linux view, whose PID
  namespace ends it. The `--program` adapter is different: its
  `stop()` closes stdin, waits up to 250 ms and then kills the one child, so a solver that forks workers
  leaves them running. Documented rather than silently relied on.
- **Programs get to finish.** `stop()` closes stdin and waits up to 250 ms for the child to exit at
  end-of-input before killing it, so a program that checkpoints or flushes a log on EOF can do it.

## Windows notes that are not about APORIA

Two machine policies have shaped this repository's tooling and neither is a project defect:

- **Smart App Control** refuses freshly linked executables by hash (`os error 4551`) until Microsoft's
  cloud verdict arrives, and it refuses `cargo-clippy.exe` outright. `scripts/test.sh` retries with a
  forced re-link and prints why it is waiting; `scripts/clippy.sh` performs the substitution
  `cargo clippy` would have done — setting `RUSTC_WORKSPACE_WRAPPER` to the allowed `clippy-driver` and
  re-entering `cargo check` — so the lint gate is clippy's own, not a weaker stand-in.
- **A plain Git Bash has no MSVC environment.** `scripts/dev-env.sh` discovers the toolset and SDK and
  exports `INCLUDE`/`LIB`. On a platform that does not link through MSVC it reports that there is
  nothing to set and succeeds, so the verification scripts run everywhere; it fails loudly only where
  the toolset is genuinely missing.

## What CI does not do

`.github/workflows/ci.yml` runs on every push to `main` and every pull request: fmt and clippy
(`-D warnings`), the release suite on Linux, macOS and Windows, the debug suite on Linux, the 1.88
compile check, the documentation build with warnings denied, the corpus gate (`bench verify` on several grids and
`bench audit`), and on pull requests `scripts/verify-commits.sh` over the branch. It runs no ladder, so a
green run says the code builds and its tests pass on those machines and says nothing about whether a
published number reproduces there. The TLS provider tests run on all three platforms, against the committed
certificate on Linux and Windows and a generated one on macOS, which needs `openssl` on the PATH there. The workflow calls `cargo` directly; the
wrapper scripts exist for one Windows machine's policy and CI does not depend on them.
