//! The seccomp program, judged without a kernel: every claim in `seccomp.rs`'s header is a case here.
#![cfg(target_os = "linux")]

use aporia_hardening::seccomp::{Call, Program, RET_ALLOW, RET_ERRNO, RET_KILL_PROCESS};

const EPERM: u32 = RET_ERRNO | 1;
const ENOSYS: u32 = RET_ERRNO | 0x26; // ENOSYS = 38
const CLONE_NEWUSER: u64 = 0x1000_0000;

fn program() -> Program {
    Program::denylist().expect("this architecture has a table")
}

#[test]
fn the_calls_a_build_needs_are_allowed() {
    let filter = program();
    for (name, nr) in [
        ("read", libc::SYS_read),
        ("write", libc::SYS_write),
        ("openat", libc::SYS_openat),
        ("execve", libc::SYS_execve),
        ("mmap", libc::SYS_mmap),
        ("futex", libc::SYS_futex),
        ("socket", libc::SYS_socket),
        ("connect", libc::SYS_connect),
        ("ptrace", libc::SYS_ptrace),
        ("prctl", libc::SYS_prctl),
        ("seccomp", libc::SYS_seccomp),
        ("exit_group", libc::SYS_exit_group),
        ("landlock_restrict_self", 446),
        ("sched_setaffinity", libc::SYS_sched_setaffinity),
        ("memfd_create", libc::SYS_memfd_create),
        ("rseq", libc::SYS_rseq),
    ] {
        assert_eq!(
            filter.evaluate(&Call::native(nr)),
            RET_ALLOW,
            "{name} must stay allowed"
        );
    }
}

#[test]
fn every_named_denial_is_refused_with_eperm() {
    let filter = program();
    let table = [
        ("mount", libc::SYS_mount),
        ("umount2", libc::SYS_umount2),
        ("pivot_root", libc::SYS_pivot_root),
        ("chroot", libc::SYS_chroot),
        ("setns", libc::SYS_setns),
        ("bpf", libc::SYS_bpf),
        ("perf_event_open", libc::SYS_perf_event_open),
        ("userfaultfd", libc::SYS_userfaultfd),
        ("io_uring_setup", libc::SYS_io_uring_setup),
        ("io_uring_enter", libc::SYS_io_uring_enter),
        ("io_uring_register", libc::SYS_io_uring_register),
        ("keyctl", libc::SYS_keyctl),
        ("add_key", libc::SYS_add_key),
        ("request_key", libc::SYS_request_key),
        ("open_by_handle_at", libc::SYS_open_by_handle_at),
        ("init_module", libc::SYS_init_module),
        ("finit_module", libc::SYS_finit_module),
        ("kexec_load", libc::SYS_kexec_load),
        ("open_tree", libc::SYS_open_tree),
        ("move_mount", libc::SYS_move_mount),
        ("fsopen", libc::SYS_fsopen),
        ("mount_setattr", libc::SYS_mount_setattr),
        ("process_vm_readv", libc::SYS_process_vm_readv),
        ("pidfd_getfd", libc::SYS_pidfd_getfd),
        ("settimeofday", libc::SYS_settimeofday),
        ("sethostname", libc::SYS_sethostname),
        ("reboot", libc::SYS_reboot),
    ];
    for (name, nr) in table {
        assert_eq!(filter.evaluate(&Call::native(nr)), EPERM, "{name}");
    }
}

#[test]
fn the_filter_names_what_it_refuses_for_the_record() {
    let filter = program();
    let named = filter.denied();
    assert!(
        named.contains(&"bpf") && named.contains(&"mount") && named.contains(&"io_uring_setup")
    );
    // Everything named plain is refused; the three conditional entries are described as such.
    let conditional = named.iter().filter(|n| n.contains('(')).count();
    assert_eq!(conditional, 3, "{named:?}");
    assert!(named.len() > 40, "{}", named.len());
}

#[test]
fn a_nested_user_namespace_is_refused_through_both_doors() {
    let filter = program();
    for (name, nr) in [("unshare", libc::SYS_unshare), ("clone", libc::SYS_clone)] {
        let with = Call::native(nr).with_arg0(CLONE_NEWUSER | 0x11);
        assert_eq!(filter.evaluate(&with), EPERM, "{name} with CLONE_NEWUSER");
        // Flags that do not ask for a user namespace are an ordinary thread or process.
        let thread = Call::native(nr).with_arg0(0x0000_0100 | 0x0001_0000 | 0x0000_0200);
        assert_eq!(filter.evaluate(&thread), RET_ALLOW, "{name} without it");
        // Only the low word is the flags; a high bit that merely equals the mask is not.
        let high_bits = Call::native(nr).with_arg0(CLONE_NEWUSER << 32);
        assert_eq!(
            filter.evaluate(&high_bits),
            RET_ALLOW,
            "{name}, high word only"
        );
    }
}

#[test]
fn clone3_gets_enosys_so_libc_falls_back_to_the_clone_that_is_inspected() {
    assert_eq!(program().evaluate(&Call::native(libc::SYS_clone3)), ENOSYS);
}

#[test]
fn a_foreign_architecture_is_killed_whatever_it_asks_for() {
    let filter = program();
    let native = Call::native(0).arch;
    // Unset, i386, x86-64 and aarch64: every one that is not this build's own.
    for arch in [0_u32, 0x4000_0003, 0xC000_003E, 0xC000_00B7] {
        if arch == native {
            continue;
        }
        let call = Call {
            arch,
            nr: libc::SYS_read as u32,
            args: [0; 6],
        };
        assert_eq!(filter.evaluate(&call), RET_KILL_PROCESS, "arch {arch:#x}");
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn the_x32_abi_is_killed_because_its_numbers_are_not_the_ones_the_table_names() {
    let filter = program();
    // x32 `read` is 0x4000_0000; its `mount` would not match the native mount number.
    for nr in [0x4000_0000_u32, 0x4000_0000 | libc::SYS_mount as u32] {
        let call = Call {
            nr,
            ..Call::native(0)
        };
        assert_eq!(filter.evaluate(&call), RET_KILL_PROCESS, "{nr:#x}");
    }
}

#[test]
fn the_program_is_small_forward_only_and_ends_in_returns() {
    let filter = program();
    let instructions = filter.instructions();
    assert!(instructions.len() < 160, "{}", instructions.len());
    for (index, instruction) in instructions.iter().enumerate() {
        // A conditional jump never leaves the program, and the program never falls off its end.
        if matches!(instruction.code, 0x15 | 0x35 | 0x45) {
            assert!(index + 1 + usize::from(instruction.jt) < instructions.len());
            assert!(index + 1 + usize::from(instruction.jf) < instructions.len());
        }
    }
    assert_eq!(instructions.last().expect("non-empty").code, 0x06);
}

#[test]
fn an_exhaustive_sweep_never_crashes_the_interpreter_and_only_returns_known_verdicts() {
    let filter = program();
    for nr in 0..1024_u32 {
        for arg in [0_u64, CLONE_NEWUSER, u64::MAX] {
            let verdict = filter.evaluate(&Call {
                nr,
                ..Call::native(0).with_arg0(arg)
            });
            assert!(
                [RET_ALLOW, EPERM, ENOSYS, RET_KILL_PROCESS].contains(&verdict),
                "nr {nr}: {verdict:#x}"
            );
        }
    }
}
