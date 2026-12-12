//! Questions the sandbox's adversarial tests put to the kernel from inside a running view.
//!
//! Each probe makes one call that a program might make and reports what the kernel said. They are
//! chosen so that **the unfiltered answer differs from the filtered one**: a filter that returns
//! `EPERM` is distinguishable from a kernel that would have returned `EINVAL` or succeeded, which is
//! the only way a test can show the filter and not the capability check behind it did the refusing.
//! They live here, and not in the test fixture, because the fixture may not contain `unsafe`.
//! Linked only into binaries that name them.

use std::io;

fn errno_text() -> String {
    let error = io::Error::last_os_error();
    format!("errno {} ({error})", error.raw_os_error().unwrap_or(-1))
}

/// Run the named probe. `Ok` means the call succeeded; `Err` is the kernel's answer.
pub fn attempt(name: &str) -> Result<String, String> {
    match name {
        // Succeeds for an unprivileged process unless something forbids it. `unshare` refuses a
        // multi-threaded caller with EINVAL, which would hide the answer, so ask from a forked child
        // (single-threaded by construction) and pass the errno back through its exit status.
        "userns" => {
            // SAFETY: `fork` has no arguments. The child makes one `unshare` call and `_exit`s,
            // which is all that is allowed of a child in a multi-threaded parent.
            let pid = unsafe { libc::fork() };
            if pid < 0 {
                return Err(errno_text());
            }
            if pid == 0 {
                // SAFETY: `unshare` with a namespace flag takes no pointers; `_exit` never returns.
                unsafe {
                    let code = if libc::unshare(libc::CLONE_NEWUSER) == 0 {
                        0
                    } else {
                        *libc::__errno_location()
                    };
                    libc::_exit(code);
                }
            }
            let mut status = 0;
            // SAFETY: `status` is a live `c_int` and `pid` is this process's own child.
            let waited = unsafe { libc::waitpid(pid, &raw mut status, 0) };
            if waited != pid || !libc::WIFEXITED(status) {
                return Err("the probe child did not exit normally".to_string());
            }
            match libc::WEXITSTATUS(status) {
                0 => Ok("created a nested user namespace".to_string()),
                code => Err(format!(
                    "errno {code} ({})",
                    io::Error::from_raw_os_error(code)
                )),
            }
        }
        // With a null argument and size 0 the kernel answers EINVAL; the filter answers ENOSYS.
        "clone3" => {
            // SAFETY: a null `clone_args` with size 0 is rejected before it is read.
            let result =
                unsafe { libc::syscall(libc::SYS_clone3, std::ptr::null::<u8>(), 0_usize) };
            if result >= 0 {
                Ok(format!("clone3 returned {result}"))
            } else {
                Err(errno_text())
            }
        }
        // A null parameter block: the kernel answers EFAULT; the filter answers EPERM.
        "io_uring" => {
            // SAFETY: a null `io_uring_params` is rejected with EFAULT without being read.
            let result =
                unsafe { libc::syscall(libc::SYS_io_uring_setup, 0_u32, std::ptr::null::<u8>()) };
            if result >= 0 {
                Ok("io_uring_setup returned a descriptor".to_string())
            } else {
                Err(errno_text())
            }
        }
        // Asking for the session keyring: the kernel answers with an id or ENOKEY; the filter, EPERM.
        "keyctl" => {
            const KEYCTL_GET_KEYRING_ID: libc::c_long = 0;
            const KEY_SPEC_SESSION_KEYRING: libc::c_long = -3;
            // SAFETY: `KEYCTL_GET_KEYRING_ID` takes two integers and no pointer.
            let result = unsafe {
                libc::syscall(
                    libc::SYS_keyctl,
                    KEYCTL_GET_KEYRING_ID,
                    KEY_SPEC_SESSION_KEYRING,
                    0_i64,
                )
            };
            if result >= 0 {
                Ok(format!("keyring {result}"))
            } else {
                Err(errno_text())
            }
        }
        // Asking for the current personality (0xffffffff): the kernel answers with it; the strict
        // profile does not list `personality` and answers ENOSYS.
        "personality" => {
            // SAFETY: `personality(0xffffffff)` queries and sets nothing, and takes no pointer.
            let result = unsafe { libc::syscall(libc::SYS_personality, 0xffff_ffff_u64) };
            if result >= 0 {
                Ok(format!("personality {result}"))
            } else {
                Err(errno_text())
            }
        }
        // `ptrace` on a process that is not ours: the kernel answers ESRCH or EPERM by its own rules,
        // the strict profile answers ENOSYS before it looks.
        "ptrace" => {
            // SAFETY: PTRACE_PEEKDATA of pid 1 reads through a kernel-checked address, and the
            // result of a failed call is only an errno; no pointer of ours is involved.
            let result = unsafe { libc::syscall(libc::SYS_ptrace, 2_i64, 1_i64, 0_i64, 0_i64) };
            if result >= 0 {
                Ok(format!("ptrace returned {result}"))
            } else {
                Err(errno_text())
            }
        }
        other => Err(format!("no probe named `{other}`")),
    }
}
