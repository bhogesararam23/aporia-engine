# Decisions

The choices a maintainer would otherwise have to rediscover from commit messages, each with what it cost
and the evidence it rests on. An entry is **not** a promise: where the evidence changes, the entry is
amended in a new dated paragraph and the old one stays, so the reasoning can be read in order. The
roadmap ([roadmap.md](roadmap.md)) says what is next; this says why things are the way they are.

## D1. The Windows boundary is an AppContainer, not a restricted token (2026-12)

**Context.** Windows had a job object (tree teardown, tree-wide limits) and nothing that restricted files
or the network, so the sandbox refused to run there. #86 asks for a boundary.

**Decision.** Build the filesystem and network boundary on an `AppContainer`: a package SID granted access
path by path, with no network capability unless granted, started by the launcher with only its three
standard handles, inside the existing job object, and **probed from inside before every command**.

**Why not a restricted token.** A restricted token narrows what the *user* may open, but it has no
network denial: the only unprivileged way on Windows to take away a process's network (loopback
included) is the AppContainer's capability model. A boundary that cannot deny the network cannot
back the claim the project makes about untrusted code, and firewall rules need administrator rights.

**Consequences.** Access is granted by editing the host's DACLs for the command's lifetime and revoked
afterwards; a host killed in between leaves entries, which the next command by the same user sweeps from
a journal (D3). Names and attributes of files outside the view may stay visible where an ancestor's DACL
lets `ALL APPLICATION PACKAGES` through. No system-call filter, no private root.

**Evidence.** `aporia-sandbox/tests/appcontainer.rs` (17 tests, run natively and in parallel, in the
`Windows AppContainer boundary` job): token, outside read and write refused, workspace writable, real
profile unlistable, no network including loopback, no leaked handle, grants revoked, a child inside the
same view, the `internetClient` grant connecting.

## D2. On Windows the container is built in the strict mode only (2026-12)

**Context.** The first full Windows run, once the container was real, failed the Rust and Node
demonstrations: `cargo` could not start `rustc` ("failed to open NUL device for child stdin: Access is
denied").

**Decision.** With `--allow-degraded-sandbox` a Windows command runs unboxed, as before, and the record
says why; the strict default builds the container. The limit is pinned by tests (every spelling of the
device, read and write, is refused) so that it is measured, not assumed.

**Why not widen access.** The only fix is a grant on the `\Device\Null` device, a system object. A
sandbox does not edit the access list of a system device to make its own tests pass.

**Consequences.** A project that needs a toolchain that opens NUL for a child cannot be boxed on Windows
today and runs degraded by explicit permission. This is the first item of the Windows work left in the
roadmap; the likely way forward is a different design, to be measured, not a patch to this one.

## D3. A killed host's access entries are cleaned up by the next command, from a journal (2026-12)

**Context.** Granting access means editing DACLs; a host that dies mid-command cannot revoke them.

**Decision.** Each view writes a journal (the container's name and SID, then every path, flushed before
the grant) in the user's temp directory and removes it after revoking. The next view revokes the
entries of journals whose process has ended and deletes their profiles. A journal whose process id is
running, including one that has been reused, is left alone: cleanup may be delayed, never wrong.

**Evidence.** `what_a_killed_host_left_granted_is_revoked_by_the_next_command`: grants as a process that
then ended, runs one ordinary command, and finds the entry gone from the access list.

## D4. `--ask-network` is a ceiling that grants nothing by itself (2026-12)

**Context.** `--allow-network` gives the host's network to every program from the start, which is
unfit for a project that only needs it once, to fetch dependencies.

**Decision.** `--ask-network` lets a *plan* ask (`scope.allow_network`) and a person decide with the rest
of the scope. It excludes `--allow-network`; `investigate`, which has no approved scope, refuses it; a
plan that asks without the flag is refused naming the flag; a revision that newly asks is a scope
expansion put to the person again. The recorded isolation config gains `ask_network` only when set,
and `allow_network` is optional on read, so every older record reads as it ran.

**What it does not do.** Narrow the network: the grant is still the host's whole network. Per-host
filtering is the roadmap's item 5 and needs a proxy, which is a different project.

## D5. Readers of untrusted input get a deterministic mutation test (2026-12)

**Context.** A mutation fuzz of the compiler front end found a panic in minutes (#124), in a tool whose
point is that its records can be checked.

**Decision.** Each reader of untrusted input (DSL, JSON, plans, findings, provider answers, archives,
records, the command line) has a seeded mutation test in the ordinary suite, small enough to run every
time, with the long runs behind a variable. Seeded, so a failure reproduces and CI and a laptop run the
same inputs; counted, so "no panic" always says over how many inputs.

## D6. Portability beyond the four tested platforms is type-checked, never claimed (2026-12)

**Decision.** musl, FreeBSD and Windows on ARM64 are compiled (`cargo check`) in CI so a change cannot
quietly break them; the roadmap says nothing runs there. The type-check found a real compile break on
aarch64 musl (#126). A full build on musl and FreeBSD is blocked on the target's OpenSSL for the HTTPS
provider (`native-tls`); vendoring OpenSSL or swapping the backend is a packaging decision left to the
owner and recorded in the roadmap.
