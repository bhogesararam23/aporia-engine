//! The default-deny filter, judged without a kernel, and against what real tools were measured to need.
#![cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use aporia_hardening::allowlist;
use aporia_hardening::seccomp::{Call, Program, RET_ALLOW, RET_ERRNO, RET_KILL_PROCESS};

const EPERM: u32 = RET_ERRNO | 1;
const ENOSYS: u32 = RET_ERRNO | 0x26;
const CLONE_NEWUSER: u64 = 0x1000_0000;

fn allow() -> Program {
    Program::allowlist().expect("this architecture has a table")
}

fn number(name: &str) -> Option<i64> {
    allowlist::names()
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, nr)| nr)
}

/// The names the measurement committed, split at its marker.
fn measured() -> (Vec<String>, Vec<String>) {
    let text = include_str!("measured_syscalls.txt");
    let (mut needed, mut soft, mut after) = (Vec::new(), Vec::new(), false);
    for line in text.lines() {
        if line.starts_with("# attempted") {
            after = true;
        } else if !line.starts_with('#') && !line.is_empty() {
            if after { &mut soft } else { &mut needed }.push(line.to_string());
        }
    }
    (needed, soft)
}

/// Numbers libc defines for the architecture under test, by name, for the dangerous calls.
fn dangerous() -> Vec<(&'static str, i64)> {
    vec![
        ("ptrace", libc::SYS_ptrace),
        ("process_vm_readv", libc::SYS_process_vm_readv),
        ("process_vm_writev", libc::SYS_process_vm_writev),
        ("personality", libc::SYS_personality),
        ("unshare", libc::SYS_unshare),
        ("setns", libc::SYS_setns),
        ("mount", libc::SYS_mount),
        ("umount2", libc::SYS_umount2),
        ("pivot_root", libc::SYS_pivot_root),
        ("chroot", libc::SYS_chroot),
        ("open_tree", libc::SYS_open_tree),
        ("fsopen", libc::SYS_fsopen),
        ("fsmount", libc::SYS_fsmount),
        ("move_mount", libc::SYS_move_mount),
        ("bpf", libc::SYS_bpf),
        ("perf_event_open", libc::SYS_perf_event_open),
        ("userfaultfd", libc::SYS_userfaultfd),
        ("io_uring_setup", libc::SYS_io_uring_setup),
        ("io_uring_enter", libc::SYS_io_uring_enter),
        ("io_uring_register", libc::SYS_io_uring_register),
        ("keyctl", libc::SYS_keyctl),
        ("add_key", libc::SYS_add_key),
        ("request_key", libc::SYS_request_key),
        ("kcmp", libc::SYS_kcmp),
        ("pidfd_getfd", libc::SYS_pidfd_getfd),
        ("open_by_handle_at", libc::SYS_open_by_handle_at),
        ("name_to_handle_at", libc::SYS_name_to_handle_at),
        ("init_module", libc::SYS_init_module),
        ("finit_module", libc::SYS_finit_module),
        ("delete_module", libc::SYS_delete_module),
        ("kexec_load", libc::SYS_kexec_load),
        ("reboot", libc::SYS_reboot),
        ("swapon", libc::SYS_swapon),
        ("settimeofday", libc::SYS_settimeofday),
        ("clock_settime", libc::SYS_clock_settime),
        ("adjtimex", libc::SYS_adjtimex),
        ("sethostname", libc::SYS_sethostname),
        ("acct", libc::SYS_acct),
        ("quotactl", libc::SYS_quotactl),
        ("syslog", libc::SYS_syslog),
        ("mbind", libc::SYS_mbind),
        ("set_mempolicy", libc::SYS_set_mempolicy),
        ("move_pages", libc::SYS_move_pages),
        ("lookup_dcookie", libc::SYS_lookup_dcookie),
    ]
}

#[test]
fn everything_a_measured_workflow_used_is_allowed_where_the_architecture_has_it() {
    let filter = allow();
    let (needed, soft) = measured();
    assert!(
        needed.len() > 60,
        "the measurement is committed: {}",
        needed.len()
    );
    let mut checked = 0;
    for name in &needed {
        // Legacy x86-64 entry points (`open`, `stat`, `fork`...) do not exist on aarch64; the same
        // programs there call `openat`, `newfstatat`, `clone`, which are on the list.
        let Some(nr) = number(name).or_else(|| (name == "clone").then_some(libc::SYS_clone)) else {
            // Only x86-64 has these legacy names; there the list must have every one of them.
            #[cfg(target_arch = "x86_64")]
            panic!("{name} was measured on x86-64 and is not on the list");
            #[cfg(not(target_arch = "x86_64"))]
            continue;
        };
        let call = Call::native(nr);
        assert_eq!(
            filter.evaluate(&call),
            RET_ALLOW,
            "{name} was measured and must be allowed"
        );
        checked += 1;
    }
    assert!(checked > 55, "{checked}");
    // The calls a tool tried that the strict profile refuses must come back as "not implemented", the
    // answer a library's own fallback is written for.
    for name in &soft {
        let nr = match name.as_str() {
            "clone3" => libc::SYS_clone3,
            "io_uring_enter" => libc::SYS_io_uring_enter,
            "io_uring_setup" => libc::SYS_io_uring_setup,
            other => panic!("unknown soft call {other}"),
        };
        assert_eq!(filter.evaluate(&Call::native(nr)), ENOSYS, "{name}");
    }
}

#[test]
fn what_an_ordinary_workflow_has_no_use_for_is_not_allowed() {
    let filter = allow();
    for (name, nr) in dangerous() {
        assert_eq!(
            filter.evaluate(&Call::native(nr)),
            ENOSYS,
            "{name} must not be on the allowlist"
        );
        assert!(number(name).is_none(), "{name} is listed");
    }
}

#[test]
fn the_two_profiles_agree_that_the_denylist_calls_are_never_allowed() {
    let deny = Program::denylist().expect("table");
    let filter = allow();
    // Every call the denylist refuses outright is also not allowed by the allowlist.
    for nr in 0..600_i64 {
        let call = Call::native(nr);
        if deny.evaluate(&call) == EPERM {
            assert_ne!(
                filter.evaluate(&call),
                RET_ALLOW,
                "call {nr} is denied by one profile and allowed by the other"
            );
        }
    }
}

#[test]
fn a_nested_user_namespace_is_refused_by_the_strict_profile_too() {
    let filter = allow();
    let with = Call::native(libc::SYS_clone).with_arg0(CLONE_NEWUSER | 0x11);
    assert_eq!(filter.evaluate(&with), EPERM);
    let thread = Call::native(libc::SYS_clone).with_arg0(0x0000_0100 | 0x0001_0000 | 0x0000_0200);
    assert_eq!(filter.evaluate(&thread), RET_ALLOW);
    assert_eq!(
        filter.evaluate(&Call::native(libc::SYS_unshare).with_arg0(CLONE_NEWUSER)),
        ENOSYS,
        "unshare is not on the strict list at all"
    );
    assert_eq!(filter.evaluate(&Call::native(libc::SYS_clone3)), ENOSYS);
}

#[test]
fn foreign_and_x32_entry_points_are_killed() {
    let filter = allow();
    let native = Call::native(0).arch;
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
    #[cfg(target_arch = "x86_64")]
    for nr in [0x4000_0000_u32, 0x4000_0000 | libc::SYS_read as u32] {
        let call = Call {
            nr,
            ..Call::native(0)
        };
        assert_eq!(filter.evaluate(&call), RET_KILL_PROCESS, "{nr:#x}");
    }
}

#[test]
fn the_program_is_bounded_and_every_jump_stays_inside_it() {
    let filter = allow();
    let instructions = filter.instructions();
    assert!(
        instructions.len() < 1024,
        "{} instructions (the kernel's limit is 4096)",
        instructions.len()
    );
    for (index, i) in instructions.iter().enumerate() {
        if matches!(i.code, 0x15 | 0x35 | 0x45) {
            assert!(
                index + 1 + usize::from(i.jt) < instructions.len(),
                "jt at {index}"
            );
            assert!(
                index + 1 + usize::from(i.jf) < instructions.len(),
                "jf at {index}"
            );
        }
    }
    assert_eq!(instructions.last().expect("non-empty").code, 0x06);
    assert_eq!(filter.named().len(), allowlist::names().len() + 1);
}

#[test]
fn an_exhaustive_sweep_only_returns_known_verdicts_and_allows_exactly_the_list() {
    let filter = allow();
    let listed: std::collections::HashSet<i64> =
        allowlist::names().into_iter().map(|(_, nr)| nr).collect();
    for nr in 0..1024_u32 {
        for arg in [0_u64, CLONE_NEWUSER, u64::MAX] {
            let verdict = filter.evaluate(&Call {
                nr,
                ..Call::native(0).with_arg0(arg)
            });
            assert!(
                [RET_ALLOW, EPERM, ENOSYS, RET_KILL_PROCESS].contains(&verdict),
                "nr {nr}"
            );
            if verdict == RET_ALLOW && i64::from(nr) != libc::SYS_clone {
                assert!(
                    listed.contains(&i64::from(nr)),
                    "call {nr} is allowed but not listed"
                );
            }
        }
    }
}
