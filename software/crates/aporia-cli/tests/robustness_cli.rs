//! Robustness: no command line, however odd, may make the `aporia` binary panic or hang.
//!
//! Argument vectors are built from the real subcommands and flags with awkward values (huge, negative
//! and non-numeric numbers, empty strings, paths that do not exist, repeated and missing values, and on
//! Unix text that is not UTF-8) from a fixed seed. Every one must end by itself with a status the usage
//! text defines, and none may print a panic message. Flags that would start a program or reach the
//! network (`--program`, `--allow-exec`, an `http` provider) are left out: this tests the argument
//! handling, not what a valid run does.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

const COMMANDS: &[&str] = &[
    "run",
    "compile",
    "flags",
    "replay",
    "report",
    "compare",
    "bench",
    "investigate",
    "agent",
    "help",
    "version",
    "list",
    "verify",
    "audit",
    "reach",
    "verdict",
    "scan",
    "explain",
    "e2",
    "bogus",
    "",
];
const FLAGS: &[&str] = &[
    "--budget",
    "--timeout",
    "--archive",
    "--numerical-every",
    "--differential-every",
    "--json",
    "--check",
    "--cc",
    "--run",
    "--samples",
    "--objective",
    "--provider",
    "--model",
    "--workdir",
    "--approve",
    "--max-turns",
    "--max-tool-calls",
    "--provider-timeout",
    "--api-key-env",
    "--ca-file",
    "--allow-write",
    "--batch",
    "--allow-network",
    "--allow-degraded-sandbox",
    "--expose-ro",
    "--seccomp-profile",
    "--require-hardening",
    "--landlock-abi-cap",
    "--help",
    "-h",
    "--",
    "-",
    "--=",
    "--budget=5",
    "--seed",
    "--grid",
    "--depth",
];
const VALUES: &[&str] = &[
    "0",
    "1",
    "-1",
    "5",
    "100",
    "99999999999999999999",
    "1e9",
    "NaN",
    "inf",
    "0x10",
    "",
    " ",
    "nonexistent.ap",
    "nonexistent-dir",
    "./",
    "../",
    "/nonexistent/x",
    "scripted:nonexistent.json",
    "allowlist",
    "denylist",
    "garbage",
    "é日本𝔘",
    "a\nb",
    "\"",
    "'",
    "--flag-like",
    "-5",
];

fn argv(rng: &mut Rng) -> Vec<std::ffi::OsString> {
    let mut out: Vec<std::ffi::OsString> = Vec::new();
    if rng.below(8) != 0 {
        out.push(COMMANDS[rng.below(COMMANDS.len())].into());
    }
    for _ in 0..rng.below(8) {
        match rng.below(5) {
            0 | 1 => out.push(FLAGS[rng.below(FLAGS.len())].into()),
            2 | 3 => out.push(VALUES[rng.below(VALUES.len())].into()),
            _ => {
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    out.push(std::ffi::OsString::from_vec(vec![b'x', 0xff, 0xfe, b'y']));
                }
                #[cfg(not(unix))]
                out.push("x".into());
            }
        }
    }
    out
}

#[test]
fn no_command_line_makes_the_binary_panic_or_hang() {
    let cwd = std::env::temp_dir().join(format!("aporia-cli-robust-{}", std::process::id()));
    std::fs::create_dir_all(&cwd).expect("cwd");
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let mut bad = Vec::new();
    // A longer run: APORIA_FUZZ_ITERS=20000 cargo test --release -p aporia-cli --test robustness_cli
    let iterations: usize = std::env::var("APORIA_FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1200);
    for _ in 0..iterations {
        let args = argv(&mut rng);
        let mut child = Command::new(env!("CARGO_BIN_EXE_aporia"))
            .args(&args)
            .current_dir(&cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn");
        let started = Instant::now();
        let mut hung = false;
        let status = loop {
            if let Some(status) = child.try_wait().expect("wait") {
                break status;
            }
            if started.elapsed() > Duration::from_secs(20) {
                hung = true;
                let _ = child.kill();
                break child.wait().expect("wait after kill");
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        let mut stderr = String::new();
        if let Some(mut pipe) = child.stderr.take() {
            use std::io::Read;
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            stderr = String::from_utf8_lossy(&bytes).into_owned();
        }
        let code = status.code();
        if hung || code == Some(101) || stderr.contains("panicked") || code.is_none() {
            bad.push(format!(
                "{args:?} -> {code:?} hung={hung} {}",
                stderr.lines().next().unwrap_or("")
            ));
            if bad.len() >= 5 {
                break;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&cwd);
    assert!(
        bad.is_empty(),
        "{} bad command lines:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
