//! `aporia compile` (#289) and `aporia flags` (#290).

use std::path::PathBuf;
use std::process::{Command, Output};

/// Dekker's `Fast2Sum`, which a compiler that reorders sums takes apart.
const FAST_TWO_SUM: &str = r#"model fast_two_sum "what a sum throws away is found again" {
  input k : count in [1, 1000]
  let a = 1
  let b = (2 * k - 1) * 2^-54
  let s = a + b
  let lost = b - (s - a)
  require lost != 0
  require abs(lost) <= 2^-53
}
"#;

/// A model with the name of one of the helpers that its C may need.
const NAMED_LIKE_A_HELPER: &str = r#"model min "named as a helper is" {
  input x in [-1, 1]
  let y = min(x, 0) + x % 0.3 + clamp(x, 0, 0.5)
  require y <= 2
}
"#;

/// A file with this model in a folder of its own.
fn written(test: &str, text: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("aporia-cli-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("model.ap");
    std::fs::write(&file, text).unwrap();
    file
}

fn aporia(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Whether there is a C compiler here that the C is written for.
fn has(compiler: &str) -> bool {
    !cfg!(windows)
        && Command::new(compiler)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
}

#[test]
fn a_model_is_written_out_as_a_c_function() {
    let file = written("write", FAST_TWO_SUM);
    let model = file.to_str().unwrap();
    let out = aporia(&["compile", model]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let source = text(&out.stdout);
    assert!(
        source.contains("int aporia_model_fast_two_sum(const double *in"),
        "{source}"
    );
    assert!(source.contains("in[0]  k in [1, 1000], a whole number"));

    let to = file.with_file_name("model.c");
    let out = aporia(&["compile", model, "-o", to.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert_eq!(std::fs::read_to_string(to).unwrap(), source);
}

#[test]
fn a_model_whose_values_come_from_a_program_has_no_c() {
    let file = written(
        "outside",
        "model m \"\" {\n  input x in [0, 1]\n  output y\n  require y >= 0\n}\n",
    );
    let out = aporia(&["compile", file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(3), "{}", text(&out.stdout));
    assert!(text(&out.stderr).contains("a program outside the model"));
}

#[test]
fn the_compiled_model_is_set_against_the_interpreter() {
    if !has("gcc") {
        return;
    }
    for (test, model) in [("check", FAST_TWO_SUM), ("helper", NAMED_LIKE_A_HELPER)] {
        let file = written(test, model);
        let out = aporia(&["compile", file.to_str().unwrap(), "--check", "--cc", "gcc"]);
        let said = text(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{said}{}", text(&out.stderr));
        assert!(
            said.contains("same bits as the model in every build"),
            "{said}"
        );
        // A thousand are all there are of the first model.
        assert!((500..=3000).contains(&how_many(&said)), "{said}");
    }
}

#[test]
fn a_compiler_that_is_not_there_is_said_to_be_missing() {
    let file = written("missing", FAST_TWO_SUM);
    let out = aporia(&[
        "compile",
        file.to_str().unwrap(),
        "--check",
        "--cc",
        "no-such-compiler",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        text(&out.stderr).contains("no-such-compiler"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn the_flag_that_changes_a_verdict_is_named_and_where() {
    if !has("gcc") {
        return;
    }
    let file = written("flags", FAST_TWO_SUM);
    let out = aporia(&["flags", file.to_str().unwrap(), "--cc", "gcc"]);
    let said = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{said}{}", text(&out.stderr));
    assert!(
        said.contains("First to change a verdict: gcc -O2 -ffast-math"),
        "{said}"
    );
    assert!(said.contains("`lost != 0`"), "{said}");
    assert!(said.contains("k in [1, 1000]"), "{said}");
    // There are a thousand inputs, however often the ends are drawn, and the counts are of different ones.
    assert!((500..=1000).contains(&how_many(&said)), "{said}");
}

/// The number of inputs that the first line of a report gives.
fn how_many(said: &str) -> usize {
    let line = said.lines().next().unwrap_or_default();
    let words: Vec<&str> = line.split_whitespace().collect();
    words[words.len() - 2].parse().unwrap()
}

fn is_clang(compiler: &str) -> bool {
    Command::new(compiler)
        .arg("--version")
        .output()
        .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("clang"))
}

/// The example of a program of one's own: fused, `(1 + e) * (1 - e) - 1` is below zero.
#[test]
fn a_program_of_ones_own_is_built_both_ways() {
    #[cfg(target_arch = "x86_64")]
    if !std::arch::is_x86_feature_detected!("fma") {
        return;
    }
    if !has("g++") {
        return;
    }
    let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/cpp-solver");
    let (solver, model) = (format!("{example}/solver.cpp"), format!("{example}/fma.ap"));
    let out = aporia(&["flags", &solver, "--model", &model, "--cc", "g++"]);
    let said = text(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{said}{}", text(&out.stderr));
    // Clang on AArch64, which is what `g++` is on a Mac, fuses within an expression even unoptimised: the
    // first build, which the others are set against, is then a fused one.
    let (reference, forbidding) = if cfg!(target_arch = "aarch64") && is_clang("g++") {
        ("`y >= 0` does not hold with g++ -O0", "differ  differ")
    } else {
        ("`y >= 0` holds with g++ -O0", "same    same  ")
    };
    assert!(said.contains(reference), "{said}");
    assert!(
        said.contains(&format!("{forbidding}    g++ -O2 -ffp-contract=off")),
        "{said}"
    );
    // Without a model there is nothing to judge the program by.
    let out = aporia(&["flags", &solver]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("--model"));
}
