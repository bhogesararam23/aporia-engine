//! A Landlock ruleset: the view's filesystem, restated as the kernel's own access check.
//!
//! The mount namespace already shows a command only what the policy exposed. Landlock is a second,
//! independent statement of the same thing, enforced on every file access by the security-module
//! layer rather than by what a mount table happens to contain, so a command that got behind a
//! mount boundary (a kernel bug, a mis-remounted flag) still finds the rules waiting. It also
//! gives, on kernels with ABI 6, two things no mount can: it stops the command connecting to
//! **abstract** Unix sockets created outside its domain, and stops it signalling processes outside it.
//! The first closes the gap that remained when the host's network was granted (the network
//! namespace is then shared, and abstract sockets live in it).
//!
//! The ruleset is built from what the caller exposed and handles as many access rights as this
//! kernel knows. A right the kernel does not know is simply not handled and the result says which ABI
//! was in force, so nothing is claimed that the kernel did not enforce. Network rights (ABI 4) are
//! deliberately not handled: the launcher's loopback must keep working and a granted network is
//! all-or-nothing by design.

use crate::Error;
use std::fs::OpenOptions;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

// System-call numbers are the same on every architecture (the "common" range, since Linux 5.13).
const SYS_LANDLOCK_CREATE_RULESET: libc::c_long = 444;
const SYS_LANDLOCK_ADD_RULE: libc::c_long = 445;
const SYS_LANDLOCK_RESTRICT_SELF: libc::c_long = 446;

const CREATE_RULESET_VERSION: u32 = 1;
const RULE_PATH_BENEATH: u32 = 1;

pub const ACCESS_EXECUTE: u64 = 1 << 0;
pub const ACCESS_WRITE_FILE: u64 = 1 << 1;
pub const ACCESS_READ_FILE: u64 = 1 << 2;
pub const ACCESS_READ_DIR: u64 = 1 << 3;
const ACCESS_REMOVE_DIR: u64 = 1 << 4;
const ACCESS_REMOVE_FILE: u64 = 1 << 5;
const ACCESS_MAKE_CHAR: u64 = 1 << 6;
const ACCESS_MAKE_DIR: u64 = 1 << 7;
const ACCESS_MAKE_REG: u64 = 1 << 8;
const ACCESS_MAKE_SOCK: u64 = 1 << 9;
const ACCESS_MAKE_FIFO: u64 = 1 << 10;
const ACCESS_MAKE_BLOCK: u64 = 1 << 11;
const ACCESS_MAKE_SYM: u64 = 1 << 12;
/// ABI 2.
const ACCESS_REFER: u64 = 1 << 13;
/// ABI 3.
pub const ACCESS_TRUNCATE: u64 = 1 << 14;
/// ABI 5.
pub const ACCESS_IOCTL_DEV: u64 = 1 << 15;

const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1 << 0;
const SCOPE_SIGNAL: u64 = 1 << 1;

/// What a rule may grant a path that is not a directory; the kernel refuses the rest with `EINVAL`.
const FILE_RIGHTS: u64 =
    ACCESS_EXECUTE | ACCESS_WRITE_FILE | ACCESS_READ_FILE | ACCESS_TRUNCATE | ACCESS_IOCTL_DEV;

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
    handled_access_net: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct PathBeneathAttr {
    allowed_access: u64,
    parent_fd: i32,
}

/// How much of a path a rule grants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grant {
    /// Execute, read a file, list a directory.
    ReadOnly,
    /// Everything this kernel can handle: create, remove, rename, write, truncate.
    ReadWrite,
    /// Read, write and `ioctl` on a device node (`/dev/null` and its kin): what a program does with it.
    Device,
}

/// The paths a command may reach, and how.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    entries: Vec<(PathBuf, Grant)>,
}

impl Rules {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn allow(mut self, path: &Path, grant: Grant) -> Self {
        self.entries.push((path.to_path_buf(), grant));
        self
    }
}

/// What the kernel enforced, as the kernel said it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    pub abi: u32,
    /// Filesystem rights handled (anything not handled is not restricted).
    pub handled_fs: u64,
    pub scopes: Vec<&'static str>,
    /// Rules installed.
    pub rules: usize,
    /// Paths in the ruleset that did not exist and so could not be granted. Nothing was widened.
    pub missing: Vec<PathBuf>,
}

/// The kernel's Landlock ABI version.
pub fn abi() -> Result<u32, Error> {
    kernel_abi()
}

/// The ABI to use: what the kernel offers, lowered to `cap` when the caller asks for less.
///
/// A cap emulates an older kernel from a newer one. It is faithful for what a *ruleset* can do,
/// because Landlock's own contract is that a right the ruleset does not handle is not restricted and
/// a scope it does not request is not applied, which is exactly what an older kernel's ruleset
/// looks like. It is not faithful for the kernel's other behaviour at that version, and it is
/// reported (`landlock_abi_cap`) so no record can mistake it for a real old kernel.
/// `Some(0)` emulates a kernel without Landlock at all.
pub fn negotiate(cap: Option<u32>) -> Result<u32, Error> {
    let kernel = kernel_abi()?;
    match cap {
        None => Ok(kernel),
        Some(0) => Err(Error::Unsupported(
            "Landlock was capped at ABI 0 by the caller (emulating a kernel without it)"
                .to_string(),
        )),
        Some(cap) => Ok(kernel.min(cap)),
    }
}

fn kernel_abi() -> Result<u32, Error> {
    // SAFETY: with a null attribute, size 0 and the VERSION flag, `landlock_create_ruleset` only
    // returns a version number and dereferences nothing.
    let result = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            std::ptr::null::<RulesetAttr>(),
            0_usize,
            CREATE_RULESET_VERSION,
        )
    };
    if result >= 1 {
        return Ok(result as u32);
    }
    let error = io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::ENOSYS) => Err(Error::Unsupported(
            "this kernel has no Landlock".to_string(),
        )),
        Some(libc::EOPNOTSUPP) => Err(Error::Unsupported(
            "Landlock is built in but disabled at boot (not in the `lsm=` list)".to_string(),
        )),
        _ => Err(Error::Failed(format!(
            "cannot ask for the Landlock ABI: {error}"
        ))),
    }
}

fn handled_fs(abi: u32) -> u64 {
    let mut mask = ACCESS_EXECUTE
        | ACCESS_WRITE_FILE
        | ACCESS_READ_FILE
        | ACCESS_READ_DIR
        | ACCESS_REMOVE_DIR
        | ACCESS_REMOVE_FILE
        | ACCESS_MAKE_CHAR
        | ACCESS_MAKE_DIR
        | ACCESS_MAKE_REG
        | ACCESS_MAKE_SOCK
        | ACCESS_MAKE_FIFO
        | ACCESS_MAKE_BLOCK
        | ACCESS_MAKE_SYM;
    if abi >= 2 {
        mask |= ACCESS_REFER;
    }
    if abi >= 3 {
        mask |= ACCESS_TRUNCATE;
    }
    if abi >= 5 {
        mask |= ACCESS_IOCTL_DEV;
    }
    mask
}

fn scopes(abi: u32) -> u64 {
    if abi >= 6 {
        SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL
    } else {
        0
    }
}

/// The bytes of `landlock_ruleset_attr` this ABI defines. Passing a shorter size than the struct is
/// how an older kernel is spoken to; the kernel zero-extends it.
fn attr_size(abi: u32) -> usize {
    match abi {
        0..=3 => 8,
        4..=5 => 16,
        _ => 24,
    }
}

/// Restrict the calling thread, and everything it starts, to `rules`. Irreversible.
///
/// `no_new_privs` must already be set (the launcher does that first); the kernel refuses otherwise.
pub fn apply(rules: &Rules) -> Result<Applied, Error> {
    apply_capped(rules, None)
}

/// [`apply`], using at most ABI `cap` (see [`negotiate`]).
pub fn apply_capped(rules: &Rules, cap: Option<u32>) -> Result<Applied, Error> {
    let abi = negotiate(cap)?;
    let handled = handled_fs(abi);
    let scoped = scopes(abi);
    let attr = RulesetAttr {
        handled_access_fs: handled,
        handled_access_net: 0,
        scoped,
    };
    // SAFETY: `attr` is a valid, initialised `#[repr(C)]` struct that lives through the call, and
    // `attr_size(abi)` is no larger than its size, so the kernel reads only bytes that exist.
    let fd = unsafe {
        libc::syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            std::ptr::addr_of!(attr),
            attr_size(abi),
            0_u32,
        )
    };
    if fd < 0 {
        return Err(Error::Failed(format!(
            "landlock_create_ruleset: {}",
            io::Error::last_os_error()
        )));
    }
    // SAFETY: the kernel returned a new file descriptor that nothing else owns.
    let ruleset = unsafe { OwnedFd::from_raw_fd(fd as i32) };

    let mut installed = 0;
    let mut missing = Vec::new();
    for (path, grant) in &rules.entries {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_PATH | libc::O_CLOEXEC)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                missing.push(path.clone());
                continue;
            }
            Err(error) => {
                return Err(Error::Failed(format!(
                    "cannot open {} for a Landlock rule: {error}",
                    path.display()
                )));
            }
        };
        let is_dir = file
            .metadata()
            .map_err(|error| Error::Failed(format!("cannot stat {}: {error}", path.display())))?
            .is_dir();
        let mut allowed = match grant {
            Grant::ReadOnly => ACCESS_EXECUTE | ACCESS_READ_FILE | ACCESS_READ_DIR,
            Grant::ReadWrite => handled,
            Grant::Device => {
                ACCESS_READ_FILE | ACCESS_WRITE_FILE | ACCESS_TRUNCATE | ACCESS_IOCTL_DEV
            }
        } & handled;
        if !is_dir {
            allowed &= FILE_RIGHTS;
        }
        let rule = PathBeneathAttr {
            allowed_access: allowed,
            parent_fd: file.as_raw_fd(),
        };
        // SAFETY: `rule` is a valid `#[repr(C, packed)]` `landlock_path_beneath_attr` that lives
        // through the call; `ruleset` and `file` are open descriptors owned here. Only the packed
        // struct's address is passed, never a reference to one of its fields.
        let result = unsafe {
            libc::syscall(
                SYS_LANDLOCK_ADD_RULE,
                ruleset.as_raw_fd(),
                RULE_PATH_BENEATH,
                std::ptr::addr_of!(rule),
                0_u32,
            )
        };
        if result != 0 {
            return Err(Error::Failed(format!(
                "landlock_add_rule for {}: {}",
                path.display(),
                io::Error::last_os_error()
            )));
        }
        installed += 1;
    }
    // SAFETY: `ruleset` is a Landlock ruleset descriptor owned here; flags 0 is the only defined
    // value without the ABI-7 logging flags.
    let result = unsafe { libc::syscall(SYS_LANDLOCK_RESTRICT_SELF, ruleset.as_raw_fd(), 0_u32) };
    if result != 0 {
        return Err(Error::Failed(format!(
            "landlock_restrict_self: {}",
            io::Error::last_os_error()
        )));
    }
    let mut names = Vec::new();
    if scoped & SCOPE_ABSTRACT_UNIX_SOCKET != 0 {
        names.push("abstract_unix_socket");
    }
    if scoped & SCOPE_SIGNAL != 0 {
        names.push("signal");
    }
    Ok(Applied {
        abi,
        handled_fs: handled,
        scopes: names,
        rules: installed,
        missing,
    })
}
