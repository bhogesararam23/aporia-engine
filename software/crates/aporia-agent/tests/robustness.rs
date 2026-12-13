//! Robustness: the parsers that read what a model or a provider sends may refuse anything, and may
//! panic on nothing.
//!
//! JSON, the plan and finding a model proposes, a provider's answer, and the `--provider` and base-URL
//! text are all untrusted. Each is fed mutations of a valid example (truncation, deletion, duplication,
//! awkward characters and numbers) from a fixed seed, so a failure reproduces and the run is the same
//! everywhere.
use aporia_agent::ProviderSpec;
use aporia_agent::plan::{parse_finding, parse_plan};
use aporia_agent::provider::wire::{decode_response, parse_base};
use aporia_store::Json;
use std::collections::BTreeSet;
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
    "[",
    "]",
    "\"",
    "\\",
    "\\u",
    "\\ud800",
    "\\u0000",
    "0",
    "-",
    "1e999",
    "1e-999",
    ".",
    ",",
    ":",
    "null",
    "true",
    "false",
    "é",
    "日本",
    "\u{0}",
    "𝔘",
    "18446744073709551616",
    "-1",
    "9007199254740993",
    "\"tasks\"",
    "\"gaps\"",
    "\"id\"",
    "\"evidence\"",
    "\"depends_on\"",
    "\"priority\"",
    "\"tool\"",
    "\"arguments\"",
    "\"choices\"",
    "\"message\"",
    "\"tool_calls\"",
    "\"function\"",
    "\"name\"",
    "http://",
    "https://",
    "[::1]",
    ":99999",
    "@",
    "%",
    "/",
    "?",
    "#",
    " ",
];
fn mutate(rng: &mut Rng, base: &str) -> String {
    let mut chars: Vec<char> = base.chars().collect();
    for _ in 0..1 + rng.below(6) {
        if chars.is_empty() {
            chars.push('x');
        }
        let at = rng.below(chars.len());
        match rng.below(5) {
            0 => chars.truncate(at),
            1 => {
                let end = (at + 1 + rng.below(20)).min(chars.len());
                chars.drain(at..end);
            }
            2 => {
                let end = (at + 1 + rng.below(30)).min(chars.len());
                let dup: Vec<char> = chars[at..end].to_vec();
                for _ in 0..1 + rng.below(30) {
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
const PLAN: &str = r#"{"gaps":[{"id":"G1","title":"t","priority":"high","why":"w","condition":"c","evidence":["F1"]}],"tasks":[{"id":"T1","title":"t","gap":"G1","priority":"high","tool":"instrument_run","depends_on":[],"operation":{"kind":"run","argv":["aporia","run","m.ap"]},"rationale":"r","evidence":["F1"],"permissions":{"write":false,"network":false}}]}"#;
const FINDING: &str = r#"{"kind":"violation","severity":"high","claim":"c","evidence":["F1","R1"],"uncertainty":"u"}"#;
const RESPONSE: &str = r#"{"choices":[{"message":{"content":"hi","tool_calls":[{"id":"c1","type":"function","function":{"name":"propose_plan","arguments":"{\"gaps\":[]}"}}]},"finish_reason":"tool_calls"}],"usage":{"prompt_tokens":1,"completion_tokens":2}}"#;
const SPECS: &[&str] = &[
    "scripted:/tmp/x.json",
    "http://127.0.0.1:8080/v1",
    "https://api.example.com/v1?x=1",
    "program:python3 solver.py",
    "http://[::1]:80/",
    "https://user:pw@host:443/a/b",
];

fn run(name: &str, seeds: &[&str], iters: usize, f: &dyn Fn(&str)) {
    let mut rng = Rng(0x9e3779b97f4a7c15 ^ name.len() as u64);
    let mut bad = Vec::new();
    for i in 0..iters {
        let base = seeds[i % seeds.len()];
        let input = if i % 12 == 0 {
            (0..rng.below(100))
                .map(|_| ALPHABET[rng.below(ALPHABET.len())])
                .collect::<String>()
        } else {
            mutate(&mut rng, base)
        };
        if catch_unwind(AssertUnwindSafe(|| f(&input))).is_err() {
            bad.push(input);
            if bad.len() >= 3 {
                break;
            }
        }
    }
    for b in &bad {
        eprintln!(
            "PANIC[{name}] ({} bytes): {:?}",
            b.len(),
            &b[..b.len().min(300)]
        );
    }
    assert!(bad.is_empty(), "{name}: {} panics", bad.len());
}
#[test]
fn json_parse() {
    run("json", &[PLAN, FINDING, RESPONSE], 30_000, &|t| {
        let _ = Json::parse(t);
        let _ = Json::parse_line(t);
    });
}
#[test]
fn plan_and_finding() {
    let known: BTreeSet<String> = ["F1".to_string(), "R1".to_string()].into();
    run("plan", &[PLAN, FINDING], 30_000, &|t| {
        if let Ok(j) = Json::parse(t) {
            let _ = parse_plan(&j);
            let _ = parse_finding(&j, &known);
        }
    });
}
#[test]
fn response() {
    run("response", &[RESPONSE], 30_000, &|t| {
        if let Ok(j) = Json::parse(t) {
            let _ = decode_response(&j);
        }
    });
}
#[test]
fn specs_and_urls() {
    run("spec", SPECS, 30_000, &|t| {
        let _ = ProviderSpec::parse(t);
        let _ = parse_base(t);
    });
}
