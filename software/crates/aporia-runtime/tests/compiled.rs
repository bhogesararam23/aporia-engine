//! The C that a model is written out as, built by the C compilers of this machine and set against the interpreter:
//! the outputs, what each rule compares and whether it holds, bit for bit (#289).

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_runtime::c;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Every operation of the language on two real numbers, a whole number and a choice.
const OPERATIONS: &str = r#"model operations "every operation" {
  input x in [-3, 3]
  input y in [-3, 3]
  input n : count in [0, 5]
  input k in {1, 2, 7}
  let sums = x + y - x * y / (y - x)
  let rest = x % y + mod_pow(n, 3, 7)
  let powers = x^3 + x^y + pow(x, 2) + 2^x
  let choose = min(x, y) + max(x, -x) + min(x, -x) + clamp(x, y, 1) + lerp(x, y, x)
  let whole = floor(x) + ceil(x) + round(x * 2.5) + trunc(x) + abs(x)
  let roots = sqrt(x) + cbrt(x) + hypot(x, y) + fma(x, y, sums)
  let logs = exp(x) + ln(x) + log2(x) + log10(y)
  let waves = sin(x) + cos(x) + tan(x) + asin(x / 3) + acos(y / 3) + atan(x) + atan2(y, x)
  let bends = sinh(x) + cosh(x) + tanh(x)
  let either = if x > 0 and not (y > 0) or n == 2 then 1 / x else k / (n - 2)
  let total = sum(i in 1..5 : x / i) + product(i in 1..4 : i + y)
  state walk = x
  loop 20 {
    advance walk = walk * y + 0.1
  }
  require sums <= 10
  require 0.5 < powers
  require rest >= 0
  require choose == whole within 1e-3
  require finite(roots)
  require x > 0 implies logs < 30
  require waves >= -10 or bends > 0
  require either <= total
  require walk in [-100, 100]
}
"#;

/// Units, an assumption and a differential equation.
const MOTION: &str = r#"model motion "a fall with drag" {
  input height : m in [1000, 2000]
  input drag in [0.1, 0.5]
  assume height > 1.2 km
  state h : m = height
  state v : m/s = 0 m/s
  flow 2 s in 50 steps {
    h' = -v
    v' = 9.81 m/s^2 - drag * v / (1 s)
  }
  require h >= 1 km
  require v <= 20 m/s
}
"#;

/// States that start from something calculated, one of them from the state before it.
const STARTED: &str = r#"model started "states that start from an expression" {
  input n : count in [1, 100]
  state x = n * 1.0 + pi / 2
  state lowest = x * 2
  loop 10 {
    advance x = x / 2
    advance lowest = min(lowest, x)
  }
  require lowest <= x
}
"#;

fn model(text: &str) -> Model {
    let compiled = compile("t.ap", text);
    assert!(
        !compiled.diagnostics.has_errors(),
        "{}",
        compiled.diagnostics
    );
    compiled.model
}

/// The C compilers that run here. Windows has none that this C is written for.
fn compilers() -> Vec<&'static str> {
    if cfg!(windows) {
        return Vec::new();
    }
    ["gcc", "clang", "cc"]
        .into_iter()
        .filter(|name| {
            Command::new(name)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        })
        .collect()
}

fn build(source: &str, compiler: &str, flags: &[&str], name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("aporia-c-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (text, program) = (folder.join("model.c"), folder.join("model"));
    std::fs::write(&text, source).unwrap();
    let built = Command::new(compiler)
        .args(flags)
        .arg("-o")
        .arg(&program)
        .arg(&text)
        .arg("-lm")
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{compiler} {flags:?}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    program
}

/// What the compiled program says about each of these inputs.
fn ask(program: &PathBuf, inputs: &[Vec<f64>]) -> Vec<String> {
    let mut running = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let asked: String = inputs.iter().map(|x| c::line(x)).collect();
    let mut stdin = running.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(asked.as_bytes()).unwrap());
    let out = running.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The first input at which the program and the interpreter differ, and how.
fn differs(model: &Model, program: &PathBuf, inputs: &[Vec<f64>]) -> Option<String> {
    let said = ask(program, inputs);
    assert_eq!(said.len(), inputs.len());
    inputs.iter().zip(&said).find_map(|(x, line)| {
        let here = c::interpret(model, x).unwrap();
        let there = c::read(model, line).unwrap();
        (!here.same_bits(&there))
            .then(|| format!("at {x:?}: {here:?} in the interpreter, {there:?}"))
    })
}

fn check(text: &str, name: &str) {
    let model = model(text);
    let source = format!(
        "{}{}",
        c::source(&model).unwrap(),
        c::driver(&model).unwrap()
    );
    let inputs = c::inputs(&model, 3000, 1);
    assert!(inputs.len() >= 3000);
    // On x86-64 a fused multiply-add is used only where the processor is said to have one.
    let native = if cfg!(target_arch = "x86_64") {
        "-march=native"
    } else {
        "-O3"
    };
    for compiler in compilers() {
        for flags in [
            &["-O0"][..],
            &["-O2"],
            &["-O3", native, "-ffp-contract=fast"],
            &["-O2", "-std=c11", "-Wall", "-Werror"],
        ] {
            let tag = format!("{name}-{compiler}-{}", flags.join(""));
            let program = build(&source, compiler, flags, &tag);
            assert_eq!(
                differs(&model, &program, &inputs),
                None,
                "{compiler} {flags:?}"
            );
        }
    }
}

#[test]
fn every_operation_gives_the_same_bits_in_c() {
    check(OPERATIONS, "operations");
}

#[test]
fn units_assumptions_and_a_differential_equation_give_the_same_bits_in_c() {
    check(MOTION, "motion");
}

#[test]
fn states_that_start_from_an_expression_give_the_same_bits_in_c() {
    check(STARTED, "started");
}

#[test]
fn inputs_are_in_the_range_of_the_model_even_where_it_has_no_end() {
    let model = model(
        "model wide \"\" {\n input a in (0, inf)\n input b in (-inf, inf)\n input c in [5, inf)\n \
         require a + b + c >= 0\n}\n",
    );
    let inputs = c::inputs(&model, 2000, 1);
    for x in &inputs {
        assert!(x.iter().all(|v| v.is_finite()), "{x:?}");
        // The open end at 0 is an assumption of the model, which the checks ask about.
        assert!(x[0] >= 0.0 && x[2] >= 5.0, "{x:?}");
    }
    // Not only the ends: ordinary sizes, and very large and very small ones.
    for at in 0..3 {
        let sizes = |low: f64, high: f64| inputs.iter().any(|x| (low..high).contains(&x[at].abs()));
        assert!(sizes(1.0, 100.0) && sizes(1e4, 1e12), "input {at}");
        assert!(inputs.iter().any(|x| x[at].abs() > 1e100), "input {at}");
    }
}

#[test]
fn a_build_that_would_change_the_arithmetic_is_refused() {
    let source = c::source(&model(MOTION)).unwrap();
    for compiler in compilers() {
        let folder = std::env::temp_dir().join(format!(
            "aporia-c-{}-refused-{compiler}",
            std::process::id()
        ));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("m.c"), &source).unwrap();
        let built = Command::new(compiler)
            .args(["-c", "-ffast-math", "m.c"])
            .current_dir(&folder)
            .output()
            .unwrap();
        assert!(!built.status.success(), "{compiler} built it");
        assert!(String::from_utf8_lossy(&built.stderr).contains("fast-math"));
    }
}

/// `(1 + e) * (1 - e) - 1` is zero with two roundings and `-e^2` with one. Without the protection a compiler
/// that fuses the two gives the second, and the comparison has to say so.
#[test]
fn a_fused_multiply_add_is_noticed_where_the_protection_is_left_out() {
    let model = model(
        "model fma \"\" {\n input e in [1e-9, 5e-9]\n let y = (1 + e) * (1 - e) - 1\n require y >= 0\n}\n",
    );
    let source = format!(
        "{}{}",
        c::source(&model).unwrap(),
        c::driver(&model).unwrap()
    );
    let inputs = c::inputs(&model, 100, 1);
    let fused: &[&str] = if cfg!(target_arch = "x86_64") {
        &["-O2", "-ffp-contract=fast", "-mfma"]
    } else {
        &["-O2", "-ffp-contract=fast"]
    };
    // x86-64 without the instruction cannot run such a build.
    #[cfg(target_arch = "x86_64")]
    if !std::arch::is_x86_feature_detected!("fma") {
        return;
    }
    for compiler in compilers() {
        let kept = build(&source, compiler, fused, &format!("kept-{compiler}"));
        assert_eq!(differs(&model, &kept, &inputs), None, "{compiler}");
        let mut open = fused.to_vec();
        open.push("-DAPORIA_UNPROTECTED");
        let left = build(&source, compiler, &open, &format!("left-{compiler}"));
        assert!(differs(&model, &left, &inputs).is_some(), "{compiler}");
    }
}

/// A processor with 16-bit arithmetic has the compiler say `FLT_EVAL_METHOD` 16, which is about
/// numbers of 16 bits and not about ours. Only built, since the processor here may not have it.
#[test]
fn a_processor_with_sixteen_bit_numbers_is_no_reason_to_refuse() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let source = c::source(&model(OPERATIONS)).unwrap();
    for compiler in compilers() {
        let folder =
            std::env::temp_dir().join(format!("aporia-c-{}-16-{compiler}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("model.c"), &source).unwrap();
        for mode in ["-std=gnu11", "-std=c11"] {
            let built = Command::new(compiler)
                .args([mode, "-O2", "-march=sapphirerapids", "-c", "model.c"])
                .current_dir(&folder)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "{compiler} {mode}: {}",
                String::from_utf8_lossy(&built.stderr)
            );
        }
    }
}
