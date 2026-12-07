//! Standard output that survives a reader that goes away.
//!
//! `println!` panics when the write fails, so `aporia bench list | head -1` ended with a panic
//! message and exit status 101 -- a status that is not in the documented table, in a tool whose
//! statuses are how a CI job tells outcomes apart. The [`out!`](crate::out) and
//! [`outln!`](crate::outln) macros behave like `print!` and `println!` but treat the two ways a
//! write can fail separately:
//!
//! - **The reader closed the pipe** (`BrokenPipe`): the process exits quietly with status 0, which is
//!   what dying of `SIGPIPE` amounts to for every other command-line tool. Restoring the default
//!   signal action would need `unsafe`, which this workspace forbids.
//! - **Anything else** (a full disk behind a redirect, a closed descriptor): one line on stderr and
//!   status 13, the status for "the output could not be written", rather than a backtrace.

use std::fmt::Arguments;
use std::io::{ErrorKind, Write};

/// The status used when standard output cannot be written for a reason other than a closed pipe.
pub const WRITE_FAILED: i32 = 13;

/// What to do about a failed write: `None` means carry on, `Some(status)` means exit with it.
#[must_use]
pub fn status_for(result: &std::io::Result<()>) -> Option<i32> {
    match result {
        Ok(()) => None,
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Some(0),
        Err(_) => Some(WRITE_FAILED),
    }
}

/// Write formatted text to standard output, exiting the process as described in the module
/// documentation if that fails. Prefer the [`out!`](crate::out) and [`outln!`](crate::outln) macros.
pub fn write_stdout(arguments: Arguments<'_>, newline: bool) {
    let mut stdout = std::io::stdout().lock();
    let mut result = stdout.write_fmt(arguments);
    if result.is_ok() && newline {
        result = stdout.write_all(b"\n");
    }
    if result.is_ok() {
        // `stdout` is line buffered; flushing here makes a closed pipe show up on this call rather
        // than at some later, unrelated one, and keeps partial lines ordered against stderr.
        result = stdout.flush();
    }
    if let Some(status) = status_for(&result) {
        if status != 0
            && let Err(error) = &result
        {
            let _ = writeln!(
                std::io::stderr(),
                "aporia: cannot write to standard output: {error}"
            );
        }
        std::process::exit(status);
    }
}

/// `print!`, except that a closed pipe ends the process quietly instead of panicking.
#[macro_export]
macro_rules! out {
    ($($arg:tt)*) => {
        $crate::stdout::write_stdout(::std::format_args!($($arg)*), false)
    };
}

/// `println!`, except that a closed pipe ends the process quietly instead of panicking.
#[macro_export]
macro_rules! outln {
    () => {
        $crate::stdout::write_stdout(::std::format_args!(""), true)
    };
    ($($arg:tt)*) => {
        $crate::stdout::write_stdout(::std::format_args!($($arg)*), true)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    #[test]
    fn a_closed_pipe_is_a_quiet_success_and_any_other_failure_is_not() {
        assert_eq!(status_for(&Ok(())), None);
        assert_eq!(
            status_for(&Err(Error::from(ErrorKind::BrokenPipe))),
            Some(0)
        );
        assert_eq!(
            status_for(&Err(Error::from(ErrorKind::StorageFull))),
            Some(WRITE_FAILED)
        );
        assert_eq!(status_for(&Err(Error::other("disk"))), Some(WRITE_FAILED));
    }
}
