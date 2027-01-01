//! The operations in Rust and the text that was proven and tried in C are the same function.
//!
//! What is shown about `software/verification/rounding.h` counts for the prover only because of this test: a
//! change of the one that is not made in the other fails here.

use aporia_kernel::{product_up, quotient_up, root_down, root_up, sum_up};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// Numbers at every edge the text has, and their neighbours.
fn edges() -> Vec<f64> {
    let mut out = vec![
        0.0,
        f64::from_bits(1),
        f64::from_bits(3),
        f64::MAX,
        f64::INFINITY,
    ];
    for power in [
        -1074, -1023, -1022, -960, -901, -900, -899, -600, -537, -100, -1, 0, 1, 52, 53, 54, 399,
        400, 401, 511, 970, 1022, 1023,
    ] {
        // In two steps, because 2^-1074 is not a quotient of normal numbers.
        let v = 2f64.powi(power / 2) * 2f64.powi(power - power / 2);
        out.extend([v.next_down(), v, v.next_up(), v * 1.1, v / 3.0 * 2.0]);
    }
    let negative: Vec<f64> = out.iter().map(|v| -v).collect();
    out.extend(negative);
    out
}

fn questions() -> Vec<(char, f64, f64)> {
    let all = edges();
    let mut out = Vec::new();
    for &a in &all {
        for &b in &all {
            out.extend([('s', a, b), ('p', a, b)]);
            if b != 0.0 {
                out.push(('q', a, b));
            }
        }
        if a >= 0.0 {
            out.extend([('u', a, 0.0), ('d', a, 0.0)]);
        }
    }
    // And numbers of any size, by Marsaglia's xorshift.
    let mut bits = 88_172_645_463_325_252u64;
    let mut next = || loop {
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        let v = f64::from_bits(bits);
        if v.is_finite() && v != 0.0 {
            return v;
        }
    };
    for _ in 0..100_000 {
        let (a, b) = (next(), next());
        // Two of one size, or there would be hardly a sum in which both count.
        let near = f64::from_bits(b.to_bits() & !(0x7ff << 52) | a.to_bits() & (0x7ff << 52));
        out.extend([
            ('s', a, near),
            ('p', a, b),
            ('p', a, 1.0 / near),
            ('q', a, near),
            ('q', a, b),
        ]);
        out.extend([('u', a.abs(), 0.0), ('d', a.abs(), 0.0)]);
    }
    out
}

#[test]
fn the_rust_and_the_c_give_the_same_numbers() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification");
    let program = Path::new(env!("CARGO_TARGET_TMPDIR")).join("answers");
    let compiler = ["cc", "gcc", "clang"].into_iter().find(|c| {
        Command::new(c)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    });
    let Some(compiler) = compiler else {
        eprintln!("skipped: there is no C compiler here");
        return;
    };
    let built = Command::new(compiler)
        .args(["-O2", "-std=gnu11", "-ffp-contract=off"])
        // `scripts/memory.sh` asks for the sanitizers here.
        .args(
            std::env::var("APORIA_CFLAGS")
                .unwrap_or_default()
                .split_whitespace(),
        )
        .arg("-o")
        .arg(&program)
        .arg(folder.join("answers.c"))
        .arg("-lm")
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );

    let questions = questions();
    let mut text = String::new();
    for (what, a, b) in &questions {
        let _ = writeln!(text, "{what} {:x} {:x}", a.to_bits(), b.to_bits());
    }
    let mut child = Command::new(&program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || input.write_all(text.as_bytes()).unwrap());
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    let answers = String::from_utf8(out.stdout).unwrap();
    assert_eq!(answers.lines().count(), questions.len());
    for ((what, a, b), answer) in questions.iter().zip(answers.lines()) {
        let ours = match what {
            's' => sum_up(*a, *b),
            'p' => product_up(*a, *b),
            'q' => quotient_up(*a, *b),
            'u' => root_up(*a),
            _ => root_down(*a),
        };
        let theirs = f64::from_bits(u64::from_str_radix(answer, 16).unwrap());
        assert_eq!(
            (ours + 0.0).to_bits(),
            theirs.to_bits(),
            "{what} {a:e} {b:e}: {ours:e} and {theirs:e}"
        );
    }
}
