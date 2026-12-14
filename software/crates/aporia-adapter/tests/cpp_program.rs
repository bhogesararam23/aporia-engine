//! The boundary, driven by native code: a C++ program, built two ways.
//!
//! Python (`python_program.rs`) shows the protocol is not a Rust API. C++ is here for what only native
//! code has: **the compiler is part of the arithmetic**, a **native program can die by signal**, and the
//! **C locale is a global that can break the wire format**. `software/examples/cpp-solver/solver.cpp` is
//! the program; this builds it twice (strict arithmetic, and with fused multiply-add allowed) and checks
//! what crosses the boundary.
//!
//! Every check is against an independent answer computed here in Rust, which never contracts, so
//! `a * b - 1.0` is two roundings and `a.mul_add(b, -1.0)` is exactly one. When this machine has no C++
//! compiler, or its CPU or compiler does not fuse, the test says so on stderr and checks what it can:
//! a green count that did not run the thing is the mistake this project refuses elsewhere.

use aporia_adapter::{Program, ProgramSpec};
use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_runtime::Executor;
use aporia_runtime::value::ExecConfig;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const MODEL: &str = "model fma \"the compiler decides\" {\n\
    input e in [0, 5e-9]\n\
    output y\n\
    require y >= 0\n\
}\n";

fn model() -> Model {
    let compiled = compile("fma.ap", MODEL);
    assert!(
        !compiled.diagnostics.has_errors(),
        "{}",
        compiled.diagnostics
    );
    compiled.model
}

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/cpp-solver/solver.cpp")
        .canonicalize()
        .expect("the C++ example is part of the repository")
}

/// The first C++ compiler that runs. A name on PATH is not a working compiler.
fn compiler() -> Option<&'static str> {
    if cfg!(windows) {
        return None;
    }
    ["c++", "g++", "clang++"].into_iter().find(|name| {
        Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    })
}

struct Builds {
    strict: PathBuf,
    fused: PathBuf,
}

/// Both builds, made once for the whole file (compiling twice per test would triple the time).
fn builds() -> Option<&'static Builds> {
    static BUILDS: OnceLock<Option<Builds>> = OnceLock::new();
    BUILDS
        .get_or_init(|| {
            let cxx = compiler()?;
            let dir = std::env::temp_dir().join(format!("aporia-cpp-{}", std::process::id()));
            std::fs::create_dir_all(&dir).ok()?;
            let build = |name: &str, flags: &[&str]| -> Option<PathBuf> {
                let out = dir.join(name);
                let status = Command::new(cxx)
                    .args(["-O2", "-std=c++17"])
                    .args(flags)
                    .arg("-o")
                    .arg(&out)
                    .arg(source())
                    .output()
                    .ok()?;
                if !status.status.success() {
                    eprintln!("{}", String::from_utf8_lossy(&status.stderr));
                    return None;
                }
                Some(out)
            };
            let strict = build("solver-strict", &["-ffp-contract=off"])?;
            // -march=native lets an x86-64 compiler use FMA at all; AArch64 has it in the baseline.
            let fused_flags: &[&str] = if cfg!(target_arch = "x86_64") {
                &["-ffp-contract=fast", "-march=native"]
            } else {
                &["-ffp-contract=fast"]
            };
            let fused = build("solver-fused", fused_flags)?;
            Some(Builds { strict, fused })
        })
        .as_ref()
}

fn skip(what: &str) -> bool {
    if builds().is_some() {
        return false;
    }
    eprintln!(
        "SKIP: {what}: no C++ compiler builds the example on this machine (or this is Windows)"
    );
    true
}

fn program(binary: &Path, mode: &str) -> Program {
    let mut program = Program::new(
        ProgramSpec::new(vec![binary.display().to_string()], 10_000)
            .with_env("APORIA_PROGRAM_MODE", mode),
    );
    program.start(1).expect("the program launches");
    program
}

/// What solver.cpp computes, strictly: `e` rounded down to a multiple of 2^-40, then two roundings.
fn strict_reference(x: f64) -> f64 {
    let e = (x * 2f64.powi(40)).floor() / 2f64.powi(40);
    (1.0 + e) * (1.0 - e) - 1.0
}

/// The same with one rounding, which Rust only does when asked.
fn fused_reference(x: f64) -> f64 {
    let e = (x * 2f64.powi(40)).floor() / 2f64.powi(40);
    (1.0 + e).mul_add(1.0 - e, -1.0)
}

const POINTS: [f64; 8] = [0.0, 1e-12, 3e-10, 1e-9, 2.5e-9, 4e-9, 4.9e-9, 5e-9];

#[test]
fn the_strict_build_agrees_with_rust_to_the_last_bit() {
    if skip("the strict build") {
        return;
    }
    let m = model();
    let mut cpp = program(&builds().unwrap().strict, "answer");
    for x in POINTS {
        let got = cpp.execute(&m, &[x], ExecConfig::default());
        assert_eq!(
            got.outputs[0].to_bits(),
            strict_reference(x).to_bits(),
            "x = {x:e}: C++ {:e}, Rust {:e}",
            got.outputs[0],
            strict_reference(x)
        );
        assert_eq!(
            got.steps, 3,
            "the program's own work count is carried through"
        );
        assert!(cpp.failure().is_none(), "{:?}", cpp.failure());
    }
}

#[test]
fn a_fused_build_gives_the_other_answer_and_the_other_verdict() {
    if skip("the fused build") {
        return;
    }
    let m = model();
    let mut strict = program(&builds().unwrap().strict, "answer");
    let mut fused = program(&builds().unwrap().fused, "answer");
    // Does this machine's compiler fuse at all? Ask it where Rust says one rounding differs from two.
    let probe = 4e-9;
    let fuses = fused.execute(&m, &[probe], ExecConfig::default()).outputs[0].to_bits()
        != strict_reference(probe).to_bits();
    if !fuses {
        eprintln!(
            "NOTE: this machine's compiler or CPU did not fuse `a * b - 1.0` at -ffp-contract=fast, so the contrast was not exercised"
        );
        return;
    }
    for x in POINTS {
        let s = strict.execute(&m, &[x], ExecConfig::default());
        let f = fused.execute(&m, &[x], ExecConfig::default());
        // Each build is exactly its Rust counterpart: not "close", the same bits.
        assert_eq!(
            s.outputs[0].to_bits(),
            strict_reference(x).to_bits(),
            "strict at {x:e}"
        );
        assert_eq!(
            f.outputs[0].to_bits(),
            fused_reference(x).to_bits(),
            "fused at {x:e}"
        );
        // The model's rule `y >= 0` holds for the strict build everywhere, and fails for the fused one
        // wherever e rounds to at least 2^-40: the same source, a different verdict, from one flag.
        assert!(s.outputs[0] >= 0.0, "strict at {x:e}: {:e}", s.outputs[0]);
        if x >= 2f64.powi(-40) {
            assert!(f.outputs[0] < 0.0, "fused at {x:e}: {:e}", f.outputs[0]);
        }
    }
}

#[test]
fn a_native_program_that_dies_by_signal_is_reported_and_the_run_survives_it() {
    if skip("the crash mode") {
        return;
    }
    let m = model();
    let mut cpp = program(&builds().unwrap().strict, "crash");
    // Below the trigger it answers normally.
    let before = cpp.execute(&m, &[1e-9], ExecConfig::default());
    assert_eq!(before.outputs[0], 0.0);
    assert!(cpp.failure().is_none());
    // Above it the process raises SIGSEGV: no answer, no exit code.
    let _ = cpp.execute(&m, &[4.5e-9], ExecConfig::default());
    let failure = cpp.failure().expect("a program that died must be reported");
    assert!(
        failure
            .to_string()
            .contains("the program stopped answering"),
        "{failure}"
    );
}

#[test]
fn a_non_finite_answer_from_c_plus_plus_arrives_as_a_value() {
    if skip("the NaN mode") {
        return;
    }
    let m = model();
    let mut cpp = program(&builds().unwrap().strict, "nan");
    let out = cpp.execute(&m, &[1e-9], ExecConfig::default());
    assert!(out.outputs[0].is_nan(), "{:?}", out.outputs);
    assert!(out.flags.nan, "the flag is how a NaN becomes evidence");
    assert!(cpp.failure().is_none(), "{:?}", cpp.failure());
}

/// A German locale this process can ask the child to use, or `None`. Installed ones are used; otherwise
/// one is generated into a temporary directory with `localedef` where glibc has the source for it.
fn german_locale() -> Option<(String, Option<PathBuf>)> {
    let installed = Command::new("locale")
        .arg("-a")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).to_string())
        .unwrap_or_default();
    if let Some(name) = installed.lines().find(|name| {
        name.to_lowercase().starts_with("de_de") && name.to_lowercase().contains("utf")
    }) {
        return Some((name.to_string(), None));
    }
    let dir = std::env::temp_dir().join(format!("aporia-locale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let made = Command::new("localedef")
        .args(["-i", "de_DE", "-f", "UTF-8"])
        .arg(dir.join("de_DE.UTF-8"))
        .output()
        .ok()?;
    // `localedef` exits 1 for warnings that do not stop it writing the locale; what matters is the file.
    let _ = made;
    dir.join("de_DE.UTF-8")
        .exists()
        .then(|| ("de_DE.UTF-8".to_string(), Some(dir)))
}

#[test]
fn a_locale_that_writes_decimal_commas_breaks_an_unpinned_program_and_not_this_one() {
    if skip("the locale check") {
        return;
    }
    let Some((locale, locpath)) = german_locale() else {
        eprintln!(
            "NOTE: no German locale is installed or can be generated here, so the comma-locale case was not exercised"
        );
        return;
    };
    // The same program with the pin removed: the control that shows the locale is really in force.
    let cxx = compiler().expect("a compiler, since builds() exists");
    let unpinned = builds().unwrap().strict.with_file_name("solver-unpinned");
    let built = Command::new(cxx)
        .args(["-O2", "-std=c++17", "-DNO_LOCALE_PIN", "-o"])
        .arg(&unpinned)
        .arg(source())
        .output()
        .expect("compiler runs");
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let run = |binary: &Path| {
        let mut spec = ProgramSpec::new(vec![binary.display().to_string()], 10_000)
            .with_env("LC_ALL", &locale)
            .with_env("APORIA_PROGRAM_MODE", "locale");
        if let Some(dir) = &locpath {
            spec = spec.with_env("LOCPATH", &dir.display().to_string());
        }
        let mut program = Program::new(spec);
        program.start(1).expect("launches");
        let out = program.execute(&model(), &[1e-9], ExecConfig::default());
        (out, program.failure().map(ToString::to_string))
    };
    let (broken, failure) = run(&unpinned);
    let Some(failure) = failure else {
        eprintln!(
            "NOTE: the unpinned control was not broken by {locale} (answered {:?}), so the locale was not in force and the pinned case proves nothing here",
            broken.outputs
        );
        return;
    };
    assert!(failure.contains("not the protocol"), "{failure}");
    let (pinned, failure) = run(&builds().unwrap().strict);
    assert!(
        failure.is_none(),
        "the pinned program failed under {locale}: {failure:?}"
    );
    assert_eq!(pinned.outputs, vec![1.25]);
}
