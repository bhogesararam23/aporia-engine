# Security policy

APORIA's agent (`aporia agent`, `aporia investigate`) runs programs and writes files on the machine of
whoever uses it, so the boundary it draws around that is the part of this project most worth
reporting problems in.

## What to report

Please report, privately, anything that lets a model, a project under investigation, or a crafted
record do more than the approved plan allows:

- a way for a program the agent runs to read a host file, reach a host process or socket, reach the
  network when it was not granted, or keep running after its command ended, while the result says
  `isolation enforced` (the isolation's own tests in `software/crates/aporia-sandbox/tests/isolation.rs`
  list what is attacked; an escape those tests do not cover is exactly what is wanted);
- a program, argument, path or environment variable that gets past the sandbox's checks (a path that
  escapes the workspace copy, a link that is followed out of it, a credential that reaches a child
  process, a record, a log line or an error message);
- an approval that can be forged, replayed or widened beyond what the person granted;
- a write outside the workspace and the explicitly authorised export destination;
- a record (`journal.jsonl`, `manifest.json`, an archive) that passes verification after it has been
  altered in a way the manifest is supposed to detect;
- a crash or hang reachable from untrusted input: a model file, a provider response, a project tree.

[`documentation/limitations.md`](documentation/limitations.md) and the sandbox section of
[`documentation/agent-workbench.md`](documentation/agent-workbench.md) say what the sandbox is **not**
(on Linux it is a user-namespace view over a shared kernel, with a seccomp filter (a **denylist** by
default, an allowlist on request) and a Landlock ruleset where the kernel has them, and a cgroup where one is
delegated; on macOS it is a Seatbelt profile; on Windows it is an AppContainer granted only the exposed paths, probed from inside before each command,
inside a job object that bounds and ends the process tree (it is built in the strict mode only: with
`--allow-degraded-sandbox` a Windows command runs unboxed and says so, because toolchains such as cargo
were measured to fail inside the container); every command's record says, per protection, `enforced`, `unsupported`,
`degraded` or `refused`; an approved interpreter outside the view is arbitrary code execution as the user).
Behaviour those pages already state is a known limit, not a vulnerability, though a clearer way to
say it is always welcome as an ordinary issue.

## How to report

Use GitHub's private vulnerability reporting: on the repository page choose **Security → Report a
vulnerability**. Please do not open a public issue for a problem that is exploitable. Include the
command you ran, `aporia --version`, your operating system, and the smallest project or record that
shows it.

If private reporting is not enabled on the repository you are looking at, open an issue that says
only that you have a security report and how you would like to share it, without the details.

## What to expect

This is a research project maintained by one person, so there is no service level. A report is
acknowledged when it is read, a confirmed one is fixed on `main` with a test that fails without the
fix, and the fix is named in [`CHANGELOG.md`](CHANGELOG.md).

## Supported versions

Only the latest commit on `main` (version `0.1.0`, not yet released) is supported.
