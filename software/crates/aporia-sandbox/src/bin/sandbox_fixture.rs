//! A child process that makes the sandbox's promises observable.
//!
//! It is deliberately not part of APORIA's product surface: `tests/exec.rs` needs a real process
//! that can exit with a chosen status, outlive a timeout, emit more bytes than the retention cap,
//! and print what its environment and working directory actually are.

use std::io::Write;

fn main() {
    // A launcher that refuses every limit, for the test of what the host does then: reached through a
    // symlink with this name, because a script written and executed at once can fail with ETXTBSY
    // while another thread's `fork` holds the write descriptor.
    if std::env::args()
        .next()
        .is_some_and(|program| program.ends_with("refusing-launcher"))
    {
        if std::env::args().nth(2).as_deref() == Some("--probe") {
            println!("{}", aporia_sandbox::limits::LAUNCHER_PROBE_REPLY);
            return;
        }
        eprintln!("aporia-launcher: cannot apply `--memory 1`: Invalid argument");
        std::process::exit(aporia_sandbox::limits::LAUNCHER_FAILURE);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The fixture is also the launcher the limit tests use: the real one is the `aporia` binary.
    if args.first().map(String::as_str) == Some(aporia_sandbox::LAUNCHER_ARG) {
        std::process::exit(aporia_sandbox::run_launcher(&args[1..]));
    }
    match args.first().map(String::as_str) {
        Some("echo") => {
            println!("{}", args[1..].join(" "));
        }
        Some("sleep") => {
            let millis = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
            std::thread::sleep(std::time::Duration::from_millis(millis));
            println!("slept");
        }
        Some("emit") => {
            let bytes: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let chunk = [b'x'; 8192];
            let mut stdout = std::io::stdout().lock();
            let mut left = bytes;
            while left > 0 {
                let take = usize::try_from(left.min(chunk.len() as u64)).unwrap_or(chunk.len());
                stdout.write_all(&chunk[..take]).expect("emit");
                left -= take as u64;
            }
            stdout.flush().expect("flush");
        }
        Some("dump") => {
            let name = args.get(1).map_or("", String::as_str);
            match std::env::var(name) {
                Ok(value) => println!("{value}"),
                Err(_) => println!("ABSENT"),
            }
        }
        Some("env") => {
            let mut names: Vec<String> = std::env::vars().map(|(name, _)| name).collect();
            names.sort();
            for name in names {
                println!("{name}");
            }
        }
        Some("cwd") => {
            println!("{}", std::env::current_dir().expect("cwd").display());
        }
        Some("fail") => {
            let code = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            std::process::exit(code);
        }
        Some("spin" | "alloc" | "write" | "tasks" | "limits") => misbehave(&args),
        _ => {
            eprintln!(
                "sandbox-fixture: choose echo, sleep, emit, dump, cwd, fail, spin, alloc, write, tasks or limits"
            );
            std::process::exit(2);
        }
    }
}

/// Misbehaviours the limit tests need a real process for.
fn misbehave(args: &[String]) {
    match args.first().map(String::as_str) {
        Some("spin") => loop {
            std::hint::black_box(0_u64);
        },
        Some("alloc") => {
            // Reserve address space in 16 MiB steps up to the target and say how far it got.
            let target: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let mut held: Vec<Vec<u8>> = Vec::new();
            let mut mib = 0;
            while mib < target {
                let mut chunk: Vec<u8> = Vec::new();
                if chunk.try_reserve_exact(16 << 20).is_err() {
                    break;
                }
                held.push(chunk);
                mib += 16;
            }
            println!("reserved {mib} of {target} MiB");
        }
        Some("write") => {
            let path = args.get(1).expect("a path");
            let bytes: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            let block = vec![b'z'; 1 << 20];
            let mut file = std::fs::File::create(path).expect("create");
            let mut left = bytes;
            while left > 0 {
                let take = left.min(block.len());
                if let Err(error) = file.write_all(&block[..take]) {
                    println!("write failed after {} bytes: {error}", bytes - left);
                    return;
                }
                left -= take;
            }
            println!("wrote {bytes} bytes");
        }
        Some("tasks") => {
            // Start sleeping threads until the kernel says no, and say how many it allowed.
            let wanted: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let mut started = 0;
            let mut handles = Vec::new();
            while started < wanted {
                match std::thread::Builder::new()
                    .stack_size(64 * 1024)
                    .spawn(|| std::thread::sleep(std::time::Duration::from_millis(1500)))
                {
                    Ok(handle) => {
                        handles.push(handle);
                        started += 1;
                    }
                    Err(_) => break,
                }
            }
            println!("started {started} of {wanted}");
        }
        Some("limits") => {
            print!(
                "{}",
                std::fs::read_to_string("/proc/self/limits").unwrap_or_default()
            );
        }
        _ => unreachable!("main routes only the modes above"),
    }
}
