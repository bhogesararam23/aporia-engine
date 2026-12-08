//! A child that makes `execute` observable without invoking the real instrument.
//!
//! `tests/execute.rs` needs a process that writes an archive, exits nonzero, hangs, or does none of
//! those. It is a fixture, not a capability: the end-to-end tests use the real `aporia` binary.

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("instrument" | "run") => {
            let archive = args
                .iter()
                .position(|arg| arg == "--archive")
                .and_then(|index| args.get(index + 1));
            let Some(archive) = archive else {
                eprintln!("agent-fixture: instrument needs --archive");
                std::process::exit(2);
            };
            std::fs::create_dir_all(archive).expect("archive dir");
            std::fs::write(
                std::path::Path::new(archive).join("manifest.json"),
                b"{\"fixture\":true}\n",
            )
            .expect("manifest");
            std::fs::write(
                std::path::Path::new(archive).join("model.ap"),
                b"model x { }\n",
            )
            .expect("model");
            println!("the fixture wrote an archive");
            // Also report what environment it was given, so a test can see what an instrument run
            // inherits without a second fixture command.
            for (name, _) in std::env::vars() {
                println!("env {name}");
            }
        }
        Some("echo") => {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{}", args[1..].join(" "));
        }
        Some("env") => {
            // The names (not the values) of the variables this process was given, one per line.
            let mut names: Vec<String> = std::env::vars().map(|(name, _)| name).collect();
            names.sort();
            for name in names {
                println!("{name}");
            }
        }
        Some("home") => {
            // The value of HOME this process was given, and whether the directory is empty.
            let home = std::env::var("HOME").unwrap_or_default();
            let entries = std::fs::read_dir(&home).map_or(0, Iterator::count);
            println!("home {home} entries {entries}");
        }
        Some("cwd") => {
            println!("{}", std::env::current_dir().expect("cwd").display());
        }
        Some("fail") => {
            let code = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            std::process::exit(code);
        }
        Some("sleep") => {
            let millis = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
            std::thread::sleep(std::time::Duration::from_millis(millis));
            println!("slept");
        }
        _ => {
            eprintln!("agent-fixture: choose instrument, echo, env, home, cwd, fail or sleep");
            std::process::exit(2);
        }
    }
}
