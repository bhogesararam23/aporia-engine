//! # aporia-sandbox
//!
//! The investigation workspace: one complete copy of a project, path containment for every tool
//! that touches it, and argv-only execution with time, output and environment limits.
//!
//! What this crate guarantees is narrow and testable: the source is never written, the copy is
//! complete for regular project content or the copy fails, a path a tool names resolves inside the
//! workspace, and a child process is given no shell, a fixed working directory, a bounded lifetime,
//! a bounded output and, on Unix, kernel resource limits (see [`limits`]) whose application is
//! reported for every command.
//!
//! The copy is path containment and is not isolation. Isolation is a separate, opt-in-by-policy
//! layer ([`isolation`]): on Linux the launcher builds a private view out of namespaces (writable
//! workspace, read-only toolchain, private home and `/tmp`, no network, no capabilities, a Landlock
//! ruleset and a seccomp denylist where the kernel has them), measures
//! it from the inside and reports what it measured. Where it cannot be built the command is not run
//! unless the caller said, in the policy, that a degraded run is acceptable, and then every outcome
//! is labelled. What it does not guarantee (a shared kernel, a system-call *denylist* rather than an allowlist, per-process limits) is
//! written down in `documentation/limitations.md`.
//!
//! The digest comes from `aporia-store` rather than a second implementation here. A sandbox that
//! hashed output differently from the archive would produce a record that cannot be checked against
//! the artefact it describes.

pub mod appcontainer;
pub mod cgroup;
pub mod copy;
pub mod credentials;
pub mod exec;
pub mod exposure;
#[cfg(target_os = "linux")]
mod harden;
pub mod ignore;
pub mod isolation;
#[cfg(target_os = "linux")]
mod jail;
pub mod limits;
pub mod netfilter;
#[cfg(unix)]
pub mod netproxy;
pub mod path;
pub mod protection;
pub mod seatbelt;

pub use copy::{
    CopyLimits, CopyReport, FileRecord, LeftOut, Sandbox, SandboxError, Tree, is_left_out,
};
pub use credentials::holds_credentials;
pub use exec::{
    Captured, ExecOutcome, ExecSpec, ExecStatus, exec_in, exec_in_with_cancel, is_sensitive_env,
    minimal_environment, platform_environment, signal_name,
};
pub use exposure::readable_system_directories;
pub use ignore::{IGNORE_FILE, IgnoreList};
pub use isolation::{
    DEFAULT_TMP_BYTES, IsolationLevel, IsolationMode, IsolationPolicy, IsolationReport,
    NetworkAccess, SANDBOX_HOME, SANDBOX_TMP, SeccompProfile, check_exposure,
};
pub use limits::{LAUNCHER_ARG, LimitReport, ResourceLimits, is_launcher, run_launcher};
pub use netfilter::{HostRule, NetworkFilter, UpstreamProxy};
#[cfg(unix)]
pub use netproxy::{FilterProxy, NetEvent, NetSummary, Verdict};
pub use path::PathError;
pub use protection::{Protection, ProtectionState};
