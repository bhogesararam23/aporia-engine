//! Robustness: no input, however mangled, may make the compiler front end panic.
//!
//! A source file is untrusted (a model writes them), so lexing, parsing and lowering must answer with
//! diagnostics. This mutates the committed `.ap` fixtures (truncation, deletion, duplication, insertion
//! of awkward characters and numbers) from a fixed seed, so a failure is reproducible and the run is
//! the same everywhere. It found #124 (a multi-byte character after a string escape).
use aporia_dsl::{
    lexer::lex,
    parser::parse,
    span::{Diagnostics, Source},
};
use std::panic::{AssertUnwindSafe, catch_unwind};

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
const ALPHABET: &[&str] = &[
    "{",
    "}",
    "(",
    ")",
    "[",
    "]",
    "\"",
    "\\",
    "0",
    "1e999",
    "-",
    "+",
    "*",
    "/",
    "^",
    ".",
    ",",
    ";",
    ":",
    "=",
    "<",
    ">",
    "\n",
    "\t",
    " ",
    "é",
    "日本",
    "\u{0}",
    "\u{feff}",
    "𝔘",
    "1e",
    "0x",
    "..",
    "::",
    "->",
    "//",
    "/*",
    "*/",
    "#",
    "let ",
    "model ",
    "sqrt(",
    "1e308",
    "1e-320",
    "0.0",
    "pow(",
    "min(",
    "max(",
    "abs(",
    "ln(",
    "x",
    "y",
    "1",
    "2",
    " m",
    " s",
    " kg",
    "[m]",
    "/ 0",
    "0 / 0",
    "9999999999999999999999",
    "-0",
    "i",
    "inf",
];
fn mutate(rng: &mut Rng, base: &str) -> String {
    let mut chars: Vec<char> = base.chars().collect();
    for _ in 0..1 + rng.below(6) {
        if chars.is_empty() {
            chars.extend("x".chars());
        }
        let at = rng.below(chars.len());
        match rng.below(5) {
            0 => {
                chars.truncate(at);
            }
            1 => {
                let end = (at + 1 + rng.below(20)).min(chars.len());
                chars.drain(at..end);
            }
            2 => {
                let end = (at + 1 + rng.below(20)).min(chars.len());
                let dup: Vec<char> = chars[at..end].to_vec();
                for _ in 0..1 + rng.below(40) {
                    for (i, c) in dup.iter().enumerate() {
                        chars.insert(at + i, *c);
                    }
                }
            }
            3 => {
                let s = ALPHABET[rng.below(ALPHABET.len())];
                for (i, c) in s.chars().enumerate() {
                    chars.insert(at + i, c);
                }
            }
            _ => {
                let s = ALPHABET[rng.below(ALPHABET.len())];
                chars.splice(at..(at + 1).min(chars.len()), s.chars());
            }
        }
    }
    chars.into_iter().collect()
}
#[test]
fn the_front_end_answers_every_mangled_input_without_panicking() {
    let mut seeds = Vec::new();
    for entry in std::fs::read_dir("../aporia-cli/tests/fixtures")
        .unwrap()
        .flatten()
    {
        let p = entry.path();
        if p.extension().is_some_and(|e| e == "ap") {
            seeds.push(std::fs::read_to_string(&p).unwrap());
        }
        if p.is_dir() {
            let m = p.join("model.ap");
            if m.exists() {
                seeds.push(std::fs::read_to_string(m).unwrap());
            }
        }
    }
    assert!(!seeds.is_empty());
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let mut panics = Vec::new();
    for i in 0..60_000usize {
        let base = &seeds[i % seeds.len()];
        let input = if i % 10 == 0 {
            (0..rng.below(200))
                .map(|_| ALPHABET[rng.below(ALPHABET.len())])
                .collect::<String>()
        } else {
            mutate(&mut rng, base)
        };
        let r = catch_unwind(AssertUnwindSafe(|| {
            let src = Source::new("fuzz.ap", input.clone());
            let mut d = Diagnostics::new();
            if let Some(t) = lex(&src, &mut d) {
                if let Some(ast) = parse(&t, &mut d) {
                    let _ = aporia_dsl::lower::lower(&ast);
                }
            }
        }));
        if r.is_err() {
            panics.push(input);
            if panics.len() >= 3 {
                break;
            }
        }
    }
    for p in &panics {
        eprintln!(
            "PANIC INPUT ({} bytes): {:?}",
            p.len(),
            &p[..p.len().min(300)]
        );
    }
    assert!(panics.is_empty(), "{} panics", panics.len());
}
