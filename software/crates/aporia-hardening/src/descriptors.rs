//! Descriptors the host process held when it started the launcher.
//!
//! A descriptor is a capability: a program holding one for a file reads it without `open`, so neither
//! the mount view nor Landlock (both are checks on *paths*) can refuse it. `std` opens its own files
//! close-on-exec, but a parent shell's `exec 9<secret`, a C library and a test harness do not, and an
//! `exec` passes such a descriptor straight through the launcher into the command. The launcher
//! therefore closes everything above standard error before it does anything else, and the view it
//! then measures reports what is left.

use std::fs;

/// The directories that list this process's own descriptors, in order of preference.
const LISTINGS: [&str; 2] = ["/proc/self/fd", "/dev/fd"];

/// The most descriptors tried when no listing is available.
const FALLBACK_LIMIT: i32 = 4096;

/// Close every descriptor above standard error and return how many were open. Idempotent.
pub fn close_inherited() -> usize {
    let mut open: Vec<i32> = Vec::new();
    let mut listed = false;
    for directory in LISTINGS {
        if let Ok(entries) = fs::read_dir(directory) {
            listed = true;
            open.extend(
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| entry.file_name().to_string_lossy().parse::<i32>().ok())
                    .filter(|fd| *fd > 2),
            );
            break;
        }
    }
    if !listed {
        open.extend(3..FALLBACK_LIMIT);
    }
    // The listing's own descriptor was open while it was read and is closed now (EBADF below), so it
    // is not counted as inherited.
    open.iter()
        .filter(|fd| {
            // SAFETY: `close` takes an integer and no pointer. Closing a descriptor number that is
            // not open fails with EBADF and affects nothing; every descriptor above stderr belongs
            // to the code that inherited it, and none of this process's own is in use yet.
            let closed = unsafe { libc::close(**fd) } == 0;
            closed && listed
        })
        .count()
}

/// The descriptors above standard error that are open now, by number, for a report. Reads each
/// number's link in `/proc/self/fd` rather than listing the directory, so the listing does not add a
/// descriptor of its own to the answer.
#[must_use]
pub fn open_beyond_stdio() -> Vec<i32> {
    (3..FALLBACK_LIMIT)
        .filter(|fd| fs::read_link(format!("/proc/self/fd/{fd}")).is_ok())
        .collect()
}
