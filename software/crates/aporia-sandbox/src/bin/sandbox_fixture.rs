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
        Some("spin" | "alloc" | "hold" | "tree" | "write" | "tasks" | "limits") => misbehave(&args),
        Some(
            "read" | "put" | "list" | "connect" | "viaproxy" | "viaproxy-many" | "udp" | "unix"
            | "kill" | "raise" | "pids" | "mount" | "chroot" | "sethostname" | "detach" | "uname"
            | "status" | "loopback" | "abstract" | "syscall" | "fds" | "link" | "rename"
            | "truncate" | "mkdir" | "fill" | "poke" | "appcontainer" | "nulchild" | "nulvariants"
            | "child",
        ) => probe(&args),
        _ => {
            eprintln!(
                "sandbox-fixture: choose echo, sleep, emit, dump, cwd, fail, spin, alloc, write, tasks, limits or a probe"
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
        // Allocate and *touch* this many MiB (resident, not just reserved), then hold them.
        Some("hold") => {
            let mib: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let hold_ms: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            let mut memory = vec![0_u8; mib << 20];
            for page in (0..memory.len()).step_by(4096) {
                memory[page] = 1;
            }
            std::hint::black_box(&memory);
            std::thread::sleep(std::time::Duration::from_millis(hold_ms));
            println!("held {mib} MiB");
        }
        // Start `count` processes that each hold `mib` MiB for a while and wait for all of them:
        // every one fits any per-process limit, and together they may not fit a tree's.
        Some("tree") => {
            let count: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            let mib = args.get(2).map_or("0", String::as_str);
            let exe = std::env::current_exe().expect("exe");
            let children: Vec<_> = (0..count)
                .filter_map(|_| {
                    std::process::Command::new(&exe)
                        .args(["hold", mib, "1500"])
                        .stdout(std::process::Stdio::null())
                        .spawn()
                        .ok()
                })
                .collect();
            let started = children.len();
            let mut finished = 0;
            for mut child in children {
                if child.wait().is_ok_and(|status| status.success()) {
                    finished += 1;
                }
            }
            println!("tree: started {started}, finished {finished} of {count}");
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

/// What an approved program running under the isolation could try, one attempt per call. Each prints
/// `OK ...` when it worked and `DENIED ...` with the operating system's own words when it did not, so
/// a test can assert both the refusal and that the refusal is the kernel's and not a missing tool.
// One arm per attempt, so each probe reads as the one thing it tries.
#[allow(clippy::too_many_lines)]
fn probe(args: &[String]) {
    let arg = |index: usize| args.get(index).map_or("", String::as_str);
    let report = |what: &str, result: Result<String, String>| match result {
        Ok(detail) => println!("OK {what} {detail}"),
        Err(error) => println!("DENIED {what} {error}"),
    };
    match arg(0) {
        // Whether this process's own token says it is in an AppContainer (Windows).
        "appcontainer" => {
            #[cfg(windows)]
            report(
                "appcontainer",
                Ok(aporia_hardening::appcontainer::is_app_container().to_string()),
            );
            #[cfg(not(windows))]
            report("appcontainer", Err("not Windows".to_string()));
        }
        // Start a child of this program with its standard input on the NUL device, as cargo does for
        // rustc: what a toolchain needs from the view that an AppContainer was measured to refuse.
        "nulchild" => report(
            "nulchild",
            std::env::current_exe()
                .map_err(|error| error.to_string())
                .and_then(|exe| {
                    std::process::Command::new(exe)
                        .args(["echo", "child"])
                        .stdin(std::process::Stdio::null())
                        .output()
                        .map_err(|error| error.to_string())
                })
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string()),
        ),
        // Every way this program can name the NUL device, opened for reading and for writing, and what
        // the system said: the evidence for what a toolchain can and cannot do inside the view.
        "nulvariants" => {
            let mut said = Vec::new();
            for name in ["NUL", r"\\.\NUL", r"\\?\NUL"] {
                for (mode, read, write) in [("r", true, false), ("w", false, true)] {
                    let result = std::fs::OpenOptions::new()
                        .read(read)
                        .write(write)
                        .open(name);
                    said.push(format!(
                        "{name} {mode}={}",
                        result
                            .map_or_else(|error| format!("denied({error})"), |_| "ok".to_string())
                    ));
                }
            }
            report("nulvariants", Ok(said.join("; ")));
        }
        // Run this same program as a child (standard input inherited, so no NUL is opened) with the
        // rest of the arguments, and say what it printed: a descendant is inside the same view.
        "child" => report(
            "child",
            std::env::current_exe()
                .map_err(|error| error.to_string())
                .and_then(|exe| {
                    // `output()` would put the child's input on NUL, which is the limit being
                    // measured elsewhere; inherit it so this measures only what the child may touch.
                    std::process::Command::new(exe)
                        .args(&args[1..])
                        .stdin(std::process::Stdio::inherit())
                        .output()
                        .map_err(|error| error.to_string())
                })
                .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string()),
        ),
        "read" => report(
            "read",
            std::fs::read_to_string(arg(1))
                .map(|text| text.trim().to_string())
                .map_err(|error| error.to_string()),
        ),
        "put" => report(
            "put",
            std::fs::write(arg(1), arg(2))
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        // Write 1 MiB chunks into a new file until `arg(2)` MiB are written or the write fails, and say
        // how many made it and why it stopped: what a full private `/tmp` looks like to a program.
        "fill" => {
            use std::io::Write;
            let wanted: usize = arg(2).parse().unwrap_or(0);
            let chunk = vec![7_u8; 1 << 20];
            let mut written = 0_usize;
            let mut stopped = "reached the target".to_string();
            match std::fs::File::create(arg(1)) {
                Ok(mut file) => {
                    while written < wanted {
                        if let Err(error) = file.write_all(&chunk).and_then(|()| file.flush()) {
                            stopped = error.to_string();
                            break;
                        }
                        written += 1;
                    }
                }
                Err(error) => stopped = error.to_string(),
            }
            println!("OK fill {written} MiB: {stopped}");
        }
        // Open a path for writing without creating it, the way a program tries a kernel interface.
        "poke" => report(
            "poke",
            std::fs::OpenOptions::new()
                .write(true)
                .open(arg(1))
                .and_then(|mut file| {
                    use std::io::Write;
                    file.write_all(arg(2).as_bytes())
                })
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        "list" => report(
            "list",
            std::fs::read_dir(arg(1))
                .map(|entries| {
                    let mut names: Vec<String> = entries
                        .filter_map(Result::ok)
                        .map(|entry| entry.file_name().to_string_lossy().to_string())
                        .collect();
                    names.sort();
                    names.join(",")
                })
                .map_err(|error| error.to_string()),
        ),
        "connect" => report(
            "connect",
            arg(1)
                .parse::<std::net::SocketAddr>()
                .map_err(|error| error.to_string())
                .and_then(|address| {
                    std::net::TcpStream::connect_timeout(
                        &address,
                        std::time::Duration::from_millis(1500),
                    )
                    .map(|_| String::new())
                    .map_err(|error| error.to_string())
                }),
        ),
        // viaproxy HOST:PORT [PAYLOAD]: ask the proxy named by HTTPS_PROXY for a tunnel, and report the
        // status line; with a payload, send it through the tunnel and report the first bytes back.
        "viaproxy" => report(
            "viaproxy",
            via_proxy(arg(1), args.get(2).map(String::as_str)),
        ),
        // viaproxy-many HOST:PORT N: N tunnels open at the same time, each carrying its own payload.
        "viaproxy-many" => {
            let count: usize = arg(2).parse().unwrap_or(1);
            let target = arg(1).to_string();
            let workers: Vec<_> = (0..count)
                .map(|index| {
                    let target = target.clone();
                    std::thread::spawn(move || {
                        let payload = format!("tunnel-{index}");
                        via_proxy(&target, Some(&payload))
                            .is_ok_and(|said| said.ends_with(&format!("| {payload}")))
                    })
                })
                .collect();
            let carried = workers
                .into_iter()
                .map(|worker| worker.join().unwrap_or(false))
                .filter(|ok| *ok)
                .count();
            report(
                "viaproxy-many",
                Ok(format!(
                    "{carried} of {count} tunnels carried their payload"
                )),
            );
        }
        "udp" => report(
            "udp",
            std::net::UdpSocket::bind("0.0.0.0:0")
                .and_then(|socket| socket.send_to(b"x", arg(1)))
                .map(|sent| format!("{sent} bytes"))
                .map_err(|error| error.to_string()),
        ),
        #[cfg(unix)]
        "unix" => report(
            "unix",
            std::os::unix::net::UnixStream::connect(arg(1))
                .map(|_| String::new())
                .map_err(|error| error.to_string()),
        ),
        #[cfg(not(unix))]
        "unix" => report("unix", Err("not a Unix probe".to_string())),
        "kill" => report("kill", kill(arg(1))),
        // Send this very process a signal, then say so if it is still running.
        #[cfg(unix)]
        "raise" => {
            let signal = arg(1)
                .parse()
                .ok()
                .and_then(rustix::process::Signal::from_named_raw);
            if let Some(signal) = signal {
                let _ = rustix::process::kill_process(rustix::process::getpid(), signal);
            }
            println!("still running");
        }
        "pids" => {
            let mut pids: Vec<u64> = std::fs::read_dir("/proc")
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .filter_map(|entry| entry.file_name().to_string_lossy().parse().ok())
                .collect();
            pids.sort_unstable();
            println!("OK pids {pids:?}");
        }
        "mount" => report("mount", mount_attempt()),
        "chroot" => report("chroot", chroot_attempt()),
        "sethostname" => report("sethostname", sethostname_attempt()),
        "detach" => {
            // A worker in a group and session of its own: outside the process-group kill the
            // sandbox has always had, and the thing a namespace can still reach.
            let mut command = std::process::Command::new(std::env::current_exe().expect("exe"));
            command.args(["sleep", arg(1)]);
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                command.process_group(0);
            }
            match command
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                Ok(child) => println!("OK detach {}", child.id()),
                Err(error) => println!("DENIED detach {error}"),
            }
        }
        "loopback" => report(
            "loopback",
            std::net::TcpListener::bind("127.0.0.1:0")
                .and_then(|listener| {
                    let address = listener.local_addr()?;
                    std::net::TcpStream::connect_timeout(
                        &address,
                        std::time::Duration::from_millis(1500),
                    )
                })
                .map(|_| "connected to a listener of its own".to_string())
                .map_err(|error| error.to_string()),
        ),
        "abstract" => report("abstract", abstract_connect(arg(1))),
        "syscall" => report("syscall", syscall_attempt(arg(1))),
        "link" => report(
            "link",
            std::fs::hard_link(arg(1), arg(2))
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        "rename" => report(
            "rename",
            std::fs::rename(arg(1), arg(2))
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        "truncate" => report(
            "truncate",
            std::fs::OpenOptions::new()
                .write(true)
                .open(arg(1))
                .and_then(|file| file.set_len(0))
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        "mkdir" => report(
            "mkdir",
            std::fs::create_dir(arg(1))
                .map(|()| String::new())
                .map_err(|error| error.to_string()),
        ),
        // Every descriptor above 2 this process holds, by number: what it inherited, not what it opened.
        "fds" => {
            let open: Vec<u32> = (3..1024_u32)
                .filter(|fd| std::fs::read_link(format!("/proc/self/fd/{fd}")).is_ok())
                .collect();
            println!("OK fds {open:?}");
        }
        "uname" => {
            println!(
                "OK uname {}",
                std::fs::read_to_string("/proc/sys/kernel/osrelease")
                    .unwrap_or_default()
                    .trim()
            );
        }
        "status" => {
            print!(
                "{}",
                std::fs::read_to_string("/proc/self/status").unwrap_or_default()
            );
        }
        _ => unreachable!("main routes only the probes above"),
    }
}

/// One call whose unfiltered answer differs from the filtered one (`aporia_hardening::probe`).
#[cfg(target_os = "linux")]
fn syscall_attempt(name: &str) -> Result<String, String> {
    aporia_hardening::probe::attempt(name)
}

#[cfg(not(target_os = "linux"))]
fn syscall_attempt(_name: &str) -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

#[cfg(target_os = "linux")]
fn kill(pid: &str) -> Result<String, String> {
    use rustix::process::{Pid, Signal, kill_process};
    let raw: i32 = pid.parse().map_err(|_| format!("`{pid}` is not a pid"))?;
    let pid = Pid::from_raw(raw).ok_or_else(|| "pid 0".to_string())?;
    kill_process(pid, Signal::KILL)
        .map(|()| "signalled".to_string())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "linux"))]
fn kill(_pid: &str) -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

#[cfg(target_os = "linux")]
fn mount_attempt() -> Result<String, String> {
    rustix::mount::mount_bind("/", "/tmp")
        .map(|()| "mounted".to_string())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "linux"))]
fn mount_attempt() -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

#[cfg(target_os = "linux")]
fn chroot_attempt() -> Result<String, String> {
    rustix::process::chroot("/tmp")
        .map(|()| "chrooted".to_string())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "linux"))]
fn chroot_attempt() -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

#[cfg(target_os = "linux")]
fn sethostname_attempt() -> Result<String, String> {
    rustix::system::sethostname(b"escaped")
        .map(|()| "renamed the host".to_string())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "linux"))]
fn sethostname_attempt() -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

#[cfg(target_os = "linux")]
fn abstract_connect(name: &str) -> Result<String, String> {
    use std::os::linux::net::SocketAddrExt;
    let address =
        std::os::unix::net::SocketAddr::from_abstract_name(name).map_err(|e| e.to_string())?;
    std::os::unix::net::UnixStream::connect_addr(&address)
        .map(|_| "connected".to_string())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "linux"))]
fn abstract_connect(_name: &str) -> Result<String, String> {
    Err("not a Linux probe".to_string())
}

/// What a program that honours `HTTPS_PROXY` does: `CONNECT host:port`, read the answer.
fn via_proxy(target: &str, payload: Option<&str>) -> Result<String, String> {
    use std::io::Read;
    let proxy = std::env::var("HTTPS_PROXY").map_err(|_| "HTTPS_PROXY is not set".to_string())?;
    let address = proxy
        .strip_prefix("http://")
        .ok_or_else(|| format!("not an http proxy: {proxy}"))?
        .parse::<std::net::SocketAddr>()
        .map_err(|error| error.to_string())?;
    let mut stream =
        std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(3))
            .map_err(|error| format!("cannot reach the proxy: {error}"))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    stream
        .write_all(format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n").as_bytes())
        .map_err(|error| error.to_string())?;
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        match stream.read(&mut byte) {
            Ok(0) | Err(_) => break,
            Ok(_) => head.push(byte[0]),
        }
    }
    let head = String::from_utf8_lossy(&head).to_string();
    let status = head.lines().next().unwrap_or("").to_string();
    let Some(payload) = payload else {
        return Ok(status);
    };
    if !status.contains(" 200 ") {
        return Ok(status);
    }
    stream
        .write_all(payload.as_bytes())
        .map_err(|error| error.to_string())?;
    let mut reply = vec![0_u8; payload.len()];
    stream
        .read_exact(&mut reply)
        .map_err(|error| error.to_string())?;
    Ok(format!("{status} | {}", String::from_utf8_lossy(&reply)))
}
