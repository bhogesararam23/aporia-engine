//! A seccomp denylist, built as data and applied with one system call.
//!
//! The filter is a classic-BPF program over the kernel's `seccomp_data`:
//!
//! ```text
//! arch != native                      -> KILL_PROCESS   (a 32-bit entry point has other numbers)
//! nr >= 0x4000_0000 (x86-64 only)     -> KILL_PROCESS   (the x32 ABI has other numbers too)
//! nr in the denylist                  -> ERRNO(EPERM)
//! nr == clone3                        -> ERRNO(ENOSYS)  (its flags are behind a pointer and cannot be
//!                                                        inspected; glibc and musl fall back to clone)
//! nr in {clone, unshare} and
//!     flags & CLONE_NEWUSER           -> ERRNO(EPERM)
//! otherwise                           -> ALLOW
//! ```
//!
//! **Why `CLONE_NEWUSER` is the one that matters.** The launcher has already dropped every
//! capability, but an unprivileged process may create a *nested* user namespace and be root,
//! with a full capability set, inside it. From there the netfilter, mount and device interfaces are
//! reachable again, and that is where most unprivileged-userns kernel exploits live. The view does
//! not need nested namespaces; no build or test the agent runs does either. Without this rule the
//! other half of the list would be decoration.
//!
//! **What this is not.** It is a denylist, so every call it does not name is still allowed and the
//! kernel's surface behind those calls is the command's to attack. It denies by number, so it is only
//! as good as the table for the architecture it was built on; an architecture without a table gets
//! [`Error::Unsupported`], never a filter that looks right and is wrong.

use crate::Error;
use std::io;

/// `AUDIT_ARCH_X86_64`: `EM_X86_64 | __AUDIT_ARCH_64BIT | __AUDIT_ARCH_LE`.
#[cfg(target_arch = "x86_64")]
const NATIVE_ARCH: u32 = 0xC000_003E;
/// `AUDIT_ARCH_AARCH64`: `EM_AARCH64 | __AUDIT_ARCH_64BIT | __AUDIT_ARCH_LE`.
#[cfg(target_arch = "aarch64")]
const NATIVE_ARCH: u32 = 0xC000_00B7;

/// `kexec_file_load`. The `libc` crate defines it for every target this filter is written for except
/// aarch64 with musl, where the name is missing (#126). It is a kernel ABI number, and aarch64 uses the
/// generic table, where it is 294; on glibc aarch64, where `libc` does have it, a test checks that this
/// value agrees. Dropping the entry would be a hole in the denylist, so the number is supplied instead.
#[cfg(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little",
    all(target_arch = "aarch64", target_env = "musl")
))]
const SYS_KEXEC_FILE_LOAD: i64 = 294;
#[cfg(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little",
    not(all(target_arch = "aarch64", target_env = "musl"))
))]
const SYS_KEXEC_FILE_LOAD: i64 = libc::SYS_kexec_file_load;

/// The x32 ABI sets this bit in the system-call number.
#[cfg(target_arch = "x86_64")]
const X32_SYSCALL_BIT: u32 = 0x4000_0000;

const CLONE_NEWUSER: u32 = 0x1000_0000;
const EPERM: u32 = 1;
const ENOSYS: u32 = 38;

pub const RET_KILL_PROCESS: u32 = 0x8000_0000;
pub const RET_ALLOW: u32 = 0x7fff_0000;
pub const RET_ERRNO: u32 = 0x0005_0000;

// Classic BPF opcodes (`linux/bpf_common.h`), only the ones the program uses.
const LD_W_ABS: u16 = 0x20;
const JEQ_K: u16 = 0x15;
const JGE_K: u16 = 0x35;
const JSET_K: u16 = 0x45;
const RET_K: u16 = 0x06;

// Offsets into `struct seccomp_data { int nr; __u32 arch; __u64 ip; __u64 args[6]; }`.
const OFFSET_NR: u32 = 0;
const OFFSET_ARCH: u32 = 4;
/// The low 32 bits of `args[0]` on a little-endian machine, which is where `clone` and `unshare`
/// keep their flags on both supported architectures.
const OFFSET_ARG0_LOW: u32 = 16;

/// One BPF instruction, `struct sock_filter` without the C layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub code: u16,
    pub jt: u8,
    pub jf: u8,
    pub k: u32,
}

/// What the kernel hands a filter for one system call, for [`Program::evaluate`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    pub arch: u32,
    pub nr: u32,
    pub args: [u64; 6],
}

impl Call {
    #[must_use]
    pub fn native(nr: i64) -> Self {
        Self {
            arch: NATIVE.unwrap_or(0),
            nr: nr as u32,
            args: [0; 6],
        }
    }

    #[must_use]
    pub fn with_arg0(mut self, value: u64) -> Self {
        self.args[0] = value;
        self
    }

    fn word(&self, offset: u32) -> u32 {
        match offset {
            0 => self.nr,
            4 => self.arch,
            16..=63 => {
                let index = ((offset - 16) / 8) as usize;
                let value = self.args[index];
                if (offset - 16).is_multiple_of(8) {
                    value as u32
                } else {
                    (value >> 32) as u32
                }
            }
            _ => 0,
        }
    }
}

/// Which kind of filter a [`Program`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Refuse a named list; allow everything else. The default: ordinary builds survive any kernel.
    Denylist,
    /// Allow a named list; answer `ENOSYS` to everything else. Strict, and opt-in: a tool that needs
    /// a call the list lacks fails, which is the point and the cost.
    Allowlist,
}

impl Profile {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Denylist => "denylist",
            Self::Allowlist => "allowlist",
        }
    }

    /// Read a profile from its name.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "denylist" => Ok(Self::Denylist),
            "allowlist" => Ok(Self::Allowlist),
            other => Err(format!(
                "unknown seccomp profile `{other}` (denylist or allowlist)"
            )),
        }
    }
}

/// A filter and the names of what it refuses (or, for an allowlist, what it allows).
#[derive(Clone, Debug)]
pub struct Program {
    instructions: Vec<Instruction>,
    denied: Vec<&'static str>,
    profile: Profile,
}

/// The architecture this build can write a filter for, as the kernel names it; `None` elsewhere.
#[cfg(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little"
))]
const NATIVE: Option<u32> = Some(NATIVE_ARCH);
#[cfg(not(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little"
)))]
const NATIVE: Option<u32> = None;

/// The calls refused outright with `EPERM`. Each is here because a build or a test has no use for
/// it and the kernel behind it is attack surface, or because it is a way to rebuild what the
/// view took away.
#[cfg(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little"
))]
fn denied_calls() -> Vec<(&'static str, i64)> {
    #[allow(unused_mut)]
    let mut calls: Vec<(&'static str, i64)> = vec![
        // The mount API, in both its old and new forms, and the ways to change what a path is.
        ("mount", libc::SYS_mount),
        ("umount2", libc::SYS_umount2),
        ("pivot_root", libc::SYS_pivot_root),
        ("chroot", libc::SYS_chroot),
        ("open_tree", libc::SYS_open_tree),
        ("move_mount", libc::SYS_move_mount),
        ("fsopen", libc::SYS_fsopen),
        ("fsconfig", libc::SYS_fsconfig),
        ("fsmount", libc::SYS_fsmount),
        ("fspick", libc::SYS_fspick),
        ("mount_setattr", libc::SYS_mount_setattr),
        // Namespaces: joining one is how a process gets into somebody else's view.
        ("setns", libc::SYS_setns),
        // File handles bypass path-based checks.
        ("open_by_handle_at", libc::SYS_open_by_handle_at),
        // Kernel extension and replacement.
        ("init_module", libc::SYS_init_module),
        ("finit_module", libc::SYS_finit_module),
        ("delete_module", libc::SYS_delete_module),
        ("kexec_load", libc::SYS_kexec_load),
        ("kexec_file_load", SYS_KEXEC_FILE_LOAD),
        ("reboot", libc::SYS_reboot),
        ("swapon", libc::SYS_swapon),
        ("swapoff", libc::SYS_swapoff),
        // Interfaces whose history is mostly local privilege escalation, and which a build never uses.
        ("bpf", libc::SYS_bpf),
        ("perf_event_open", libc::SYS_perf_event_open),
        ("userfaultfd", libc::SYS_userfaultfd),
        ("io_uring_setup", libc::SYS_io_uring_setup),
        ("io_uring_enter", libc::SYS_io_uring_enter),
        ("io_uring_register", libc::SYS_io_uring_register),
        ("keyctl", libc::SYS_keyctl),
        ("add_key", libc::SYS_add_key),
        ("request_key", libc::SYS_request_key),
        // Reaching into other processes.
        ("kcmp", libc::SYS_kcmp),
        ("pidfd_getfd", libc::SYS_pidfd_getfd),
        ("process_vm_readv", libc::SYS_process_vm_readv),
        ("process_vm_writev", libc::SYS_process_vm_writev),
        // The machine's clock, name and accounting: not a project's to change.
        ("settimeofday", libc::SYS_settimeofday),
        ("clock_settime", libc::SYS_clock_settime),
        ("clock_adjtime", libc::SYS_clock_adjtime),
        ("adjtimex", libc::SYS_adjtimex),
        ("sethostname", libc::SYS_sethostname),
        ("setdomainname", libc::SYS_setdomainname),
        ("acct", libc::SYS_acct),
        ("quotactl", libc::SYS_quotactl),
        ("syslog", libc::SYS_syslog),
        ("vhangup", libc::SYS_vhangup),
        ("lookup_dcookie", libc::SYS_lookup_dcookie),
    ];
    #[cfg(target_arch = "x86_64")]
    calls.extend([
        ("modify_ldt", libc::SYS_modify_ldt),
        ("iopl", libc::SYS_iopl),
        ("ioperm", libc::SYS_ioperm),
    ]);
    calls
}

#[cfg(not(all(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    target_endian = "little"
)))]
fn denied_calls() -> Vec<(&'static str, i64)> {
    Vec::new()
}

impl Program {
    /// The denylist for this architecture.
    pub fn denylist() -> Result<Self, Error> {
        let Some(arch) = NATIVE else {
            return Err(Error::Unsupported(format!(
                "no system-call table for target architecture `{}`",
                std::env::consts::ARCH
            )));
        };
        let calls = denied_calls();
        let mut insns: Vec<Instruction> = Vec::new();
        // Jumps are forward-only, so the three returns sit at the end and everything points at them.
        // Placeholders are patched once the layout is known.
        let push = |insns: &mut Vec<Instruction>, code, jt, jf, k| {
            insns.push(Instruction { code, jt, jf, k });
            insns.len() - 1
        };
        push(&mut insns, LD_W_ABS, 0, 0, OFFSET_ARCH);
        let arch_check = push(&mut insns, JEQ_K, 0, 0, arch);
        push(&mut insns, LD_W_ABS, 0, 0, OFFSET_NR);
        #[cfg(target_arch = "x86_64")]
        let x32_check = push(&mut insns, JGE_K, 0, 0, X32_SYSCALL_BIT);
        #[cfg(not(target_arch = "x86_64"))]
        let x32_check = usize::MAX;
        let plain: Vec<usize> = calls
            .iter()
            .map(|(_, nr)| push(&mut insns, JEQ_K, 0, 0, *nr as u32))
            .collect();
        let clone3 = push(&mut insns, JEQ_K, 0, 0, libc::SYS_clone3 as u32);
        let unshare = push(&mut insns, JEQ_K, 0, 0, libc::SYS_unshare as u32);
        let clone = push(&mut insns, JEQ_K, 0, 0, libc::SYS_clone as u32);
        push(&mut insns, RET_K, 0, 0, RET_ALLOW);
        let flags_load = push(&mut insns, LD_W_ABS, 0, 0, OFFSET_ARG0_LOW);
        let flags_check = push(&mut insns, JSET_K, 0, 0, CLONE_NEWUSER);
        push(&mut insns, RET_K, 0, 0, RET_ALLOW);
        let eperm = push(&mut insns, RET_K, 0, 0, RET_ERRNO | EPERM);
        let enosys = push(&mut insns, RET_K, 0, 0, RET_ERRNO | ENOSYS);
        let kill = push(&mut insns, RET_K, 0, 0, RET_KILL_PROCESS);

        let jump = |from: usize, to: usize| -> Result<u8, Error> {
            u8::try_from(to - from - 1)
                .map_err(|_| Error::Failed("the filter's jumps no longer fit in 8 bits".into()))
        };
        // An architecture that is not ours is killed, whatever it asked for.
        insns[arch_check].jf = jump(arch_check, kill)?;
        if x32_check != usize::MAX {
            insns[x32_check].jt = jump(x32_check, kill)?;
        }
        for index in plain {
            insns[index].jt = jump(index, eperm)?;
        }
        insns[clone3].jt = jump(clone3, enosys)?;
        insns[unshare].jt = jump(unshare, flags_load)?;
        insns[clone].jt = jump(clone, flags_load)?;
        insns[flags_check].jt = jump(flags_check, eperm)?;
        let mut denied: Vec<&'static str> = calls.iter().map(|(name, _)| *name).collect();
        denied.extend([
            "clone3 (ENOSYS)",
            "unshare(CLONE_NEWUSER)",
            "clone(CLONE_NEWUSER)",
        ]);
        Ok(Self {
            instructions: insns,
            denied,
            profile: Profile::Denylist,
        })
    }

    /// The build for `profile`.
    pub fn for_profile(profile: Profile) -> Result<Self, Error> {
        match profile {
            Profile::Denylist => Self::denylist(),
            Profile::Allowlist => Self::allowlist(),
        }
    }

    /// The default-deny filter: the architecture checks, the `CLONE_NEWUSER` rule, then one
    /// `JEQ`/`RET ALLOW` pair per allowed call, then `ENOSYS`. Pairs rather than one long chain of
    /// forward jumps because a classic-BPF conditional jump reaches only 255 instructions ahead and
    /// the list is longer than that.
    pub fn allowlist() -> Result<Self, Error> {
        #[cfg(all(
            any(target_arch = "x86_64", target_arch = "aarch64"),
            target_endian = "little"
        ))]
        {
            let Some(arch) = NATIVE else {
                return Err(Error::Unsupported("no system-call table".into()));
            };
            let calls = crate::allowlist::names();
            let mut insns: Vec<Instruction> = Vec::new();
            let mut push = |code, jt, jf, k| insns.push(Instruction { code, jt, jf, k });
            push(LD_W_ABS, 0, 0, OFFSET_ARCH);
            push(JEQ_K, 1, 0, arch);
            push(RET_K, 0, 0, RET_KILL_PROCESS);
            push(LD_W_ABS, 0, 0, OFFSET_NR);
            #[cfg(target_arch = "x86_64")]
            {
                push(JGE_K, 0, 1, X32_SYSCALL_BIT);
                push(RET_K, 0, 0, RET_KILL_PROCESS);
            }
            // clone: a nested user namespace is refused, a thread or process is allowed.
            push(JEQ_K, 0, 4, libc::SYS_clone as u32);
            push(LD_W_ABS, 0, 0, OFFSET_ARG0_LOW);
            push(JSET_K, 1, 0, CLONE_NEWUSER);
            push(RET_K, 0, 0, RET_ALLOW);
            push(RET_K, 0, 0, RET_ERRNO | EPERM);
            // clone3 cannot be inspected: libc falls back to clone when it is told ENOSYS.
            push(JEQ_K, 0, 1, libc::SYS_clone3 as u32);
            push(RET_K, 0, 0, RET_ERRNO | ENOSYS);
            for (_, nr) in &calls {
                push(JEQ_K, 0, 1, *nr as u32);
                push(RET_K, 0, 0, RET_ALLOW);
            }
            push(RET_K, 0, 0, RET_ERRNO | ENOSYS);
            let mut denied: Vec<&'static str> = calls.iter().map(|(name, _)| *name).collect();
            denied.push("clone (without CLONE_NEWUSER)");
            Ok(Self {
                instructions: insns,
                denied,
                profile: Profile::Allowlist,
            })
        }
        #[cfg(not(all(
            any(target_arch = "x86_64", target_arch = "aarch64"),
            target_endian = "little"
        )))]
        Err(Error::Unsupported(format!(
            "no system-call table for target architecture `{}`",
            std::env::consts::ARCH
        )))
    }

    #[must_use]
    pub fn profile(&self) -> Profile {
        self.profile
    }

    /// For an allowlist, the calls it allows by name (the same data as [`Program::denied`] holds for
    /// a denylist).
    #[must_use]
    pub fn named(&self) -> &[&'static str] {
        &self.denied
    }

    #[must_use]
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    /// The calls the filter refuses, by name, for the record.
    #[must_use]
    pub fn denied(&self) -> &[&'static str] {
        &self.denied
    }

    /// What the kernel would return for `call`: the reference interpreter for the instructions this
    /// builder emits. It is not a general BPF machine and refuses (by panicking, in a test) an opcode
    /// it does not know, so a change to the builder cannot silently outrun its tests.
    #[must_use]
    pub fn evaluate(&self, call: &Call) -> u32 {
        let mut accumulator = 0_u32;
        let mut pc = 0_usize;
        loop {
            let instruction = self.instructions[pc];
            pc += 1;
            match instruction.code {
                LD_W_ABS => accumulator = call.word(instruction.k),
                RET_K => return instruction.k,
                JEQ_K | JGE_K | JSET_K => {
                    let taken = match instruction.code {
                        JEQ_K => accumulator == instruction.k,
                        JGE_K => accumulator >= instruction.k,
                        _ => accumulator & instruction.k != 0,
                    };
                    pc += usize::from(if taken {
                        instruction.jt
                    } else {
                        instruction.jf
                    });
                }
                other => panic!("the reference interpreter does not know opcode {other:#x}"),
            }
        }
    }

    /// Install the filter on the calling thread (and so on everything it later starts).
    ///
    /// `no_new_privs` must already be set, which is the launcher's job and is checked by the kernel:
    /// without it, an unprivileged process is refused with `EACCES` and this returns `Failed`.
    pub fn apply(&self) -> Result<(), Error> {
        let mut filters: Vec<libc::sock_filter> = self
            .instructions
            .iter()
            .map(|i| libc::sock_filter {
                code: i.code,
                jt: i.jt,
                jf: i.jf,
                k: i.k,
            })
            .collect();
        let length = u16::try_from(filters.len())
            .map_err(|_| Error::Failed("the filter is longer than 65535 instructions".into()))?;
        let program = libc::sock_fprog {
            len: length,
            filter: filters.as_mut_ptr(),
        };
        // SAFETY: `seccomp(SECCOMP_SET_MODE_FILTER, 0, &program)` reads `program.len` instructions
        // from `program.filter` and copies them into the kernel before it returns. `filters` owns
        // exactly that many initialised `sock_filter`s and is alive until after the call, and
        // `program` is a valid, aligned `sock_fprog` on this stack frame. No pointer outlives the call.
        let result = unsafe {
            libc::syscall(
                libc::SYS_seccomp,
                libc::SECCOMP_SET_MODE_FILTER,
                0_u32,
                std::ptr::addr_of!(program),
            )
        };
        if result == 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            Some(libc::ENOSYS) => Err(Error::Unsupported(
                "this kernel has no seccomp filter mode".into(),
            )),
            _ => Err(Error::Failed(format!(
                "seccomp refused the filter: {error}"
            ))),
        }
    }
}

/// What the kernel reports for the calling thread: the seccomp mode and the number of filters
/// installed. A filter belongs to a thread (and is inherited by what it creates), so this reads
/// `/proc/thread-self`, not the process's leader; in the single-threaded launcher they are the same.
#[must_use]
pub fn installed() -> (String, String) {
    let status = std::fs::read_to_string("/proc/thread-self/status")
        .or_else(|_| std::fs::read_to_string("/proc/self/status"))
        .unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map_or_else(|| "unknown".to_string(), |rest| rest.trim().to_string())
    };
    (field("Seccomp:"), field("Seccomp_filters:"))
}

#[cfg(all(test, target_arch = "aarch64", target_env = "gnu"))]
mod tests {
    #[test]
    fn the_kexec_file_load_number_supplied_for_musl_is_the_kernels() {
        // musl's `libc` bindings lack the name (#126), so `SYS_KEXEC_FILE_LOAD` is written out for it;
        // glibc's have it, and the two must agree. Runs on the aarch64 CI runner.
        assert_eq!(libc::SYS_kexec_file_load, 294);
    }
}
