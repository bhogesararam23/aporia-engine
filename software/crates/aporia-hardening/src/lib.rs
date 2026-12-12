//! # aporia-hardening
//!
//! Two kernel mechanisms the sandbox launcher applies to a command just before it starts, and
//! nothing else:
//!
//! * [`seccomp`]: a system-call **denylist** (not an allowlist, which would break every toolchain
//!   the agent is meant to run). It removes the calls whose only use to a build or a test is as
//!   kernel attack surface or as a way back out of the view: creating a nested user namespace, the
//!   mount API, `bpf`, `io_uring`, `perf_event_open`, keyrings, module loading and a few more.
//! * [`descriptors`]: closing what the host process left open, which no path check can refuse.
//! * [`landlock`]: a filesystem ruleset that mirrors the view's mounts, so that even a command that
//!   somehow got behind a mount boundary can touch only what the policy named, plus (where the
//!   kernel is new enough) scopes that stop it connecting to abstract Unix sockets or signalling
//!   processes outside its own domain.
//!
//! This is the one crate in the workspace that is not `forbid(unsafe_code)`. `seccomp(2)`,
//! `landlock_create_ruleset(2)`, `landlock_add_rule(2)` and `landlock_restrict_self(2)` have no safe
//! wrapper anywhere in `std` or `rustix`, and a dependency that wrapped them would put the same
//! `unsafe` in code nobody here reviews, plus a procedural-macro tree. Instead the `unsafe` is a
//! handful of `syscall` calls, each one next to the invariant that makes it sound, behind an API that
//! is safe to call: the public functions take plain Rust values and return `Result`.
//!
//! What is built is separated from what is applied. The seccomp program is an ordinary `Vec` of
//! instructions with a reference interpreter ([`seccomp::Program::evaluate`]), so every property the
//! filter claims is tested without a kernel. Applying it, and the Landlock rules, are the two places
//! that touch the kernel, and the sandbox's own tests then attack them from inside a running view.
//!
//! Nothing here is silent. Each function says whether the kernel **cannot** do what was asked
//! ([`Error::Unsupported`]: no Landlock in this kernel, an architecture the filter has no table for)
//! or **would not** ([`Error::Failed`]); the caller records the first and refuses on the second.

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub mod allowlist;
#[cfg(windows)]
pub mod appcontainer;
#[cfg(unix)]
pub mod descriptors;
#[cfg(windows)]
pub mod job;
#[cfg(target_os = "linux")]
pub mod landlock;
#[cfg(target_os = "linux")]
pub mod probe;
#[cfg(target_os = "linux")]
pub mod seccomp;

/// Why a mechanism was not applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// This kernel or architecture does not have the mechanism. Nothing was changed. The caller
    /// reports the gap; it is not a reason to stop, because the rest of the view does not depend on it.
    Unsupported(String),
    /// The mechanism exists and refused, or failed part-way. The caller must not start the command.
    Failed(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(reason) => write!(f, "unsupported: {reason}"),
            Self::Failed(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for Error {}
