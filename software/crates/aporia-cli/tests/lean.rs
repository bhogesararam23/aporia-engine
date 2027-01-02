//! `aporia prove --lean`: the laws of the catalogue in Lean, as they are in `software/lean/Laws`.
//!
//! That they build is for Lean to say, in CI (`.github/workflows/lean.yml`). Here they are compared with
//! what the program writes today. `APORIA_WRITE_TABLES=1` writes them.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

fn software() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder that is gone when the test is over.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("aporia-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn models() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for field in std::fs::read_dir(software().join("domains")).unwrap() {
        let field = field.unwrap().path();
        if field.is_dir() {
            let files = std::fs::read_dir(field).unwrap();
            out.extend(files.map(|f| f.unwrap().path()));
        }
    }
    out.retain(|p| p.extension().is_some_and(|e| e == "ap"));
    out.sort();
    out
}

/// `bernoulli-inequality.ap` as `BernoulliInequality`.
fn title(path: &Path) -> String {
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    stem.split('-')
        .map(|p| p[..1].to_uppercase() + &p[1..])
        .collect()
}

fn lean(model: &Path, to: &Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .arg("prove")
        .arg(model)
        .args(["--reading", "real", "--boxes", "2000", "--lean"])
        .arg(to)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn ranges(n: usize) -> String {
    format!("{n} range{}", if n == 1 { "" } else { "s" })
}

/// Which laws are proven in Lean, and by what.
fn overview(laws: &BTreeMap<String, String>) -> String {
    let proofs = software().join("lean/Proofs");
    let by_hand: String = std::fs::read_dir(proofs)
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    let mut rows = String::new();
    let mut counts = [0, 0, 0];
    for (name, text) in laws {
        // The theorems about ranges, without the pieces of a long calculation.
        let shown: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("theorem "))
            .filter(|l| {
                ["claim", "holds", "broken"]
                    .iter()
                    .any(|w| l.starts_with(w))
            })
            .filter(|l| !l.split(' ').next().unwrap().contains("_part"))
            .map(|l| l.split(" := by").next().unwrap())
            .collect();
        let (kind, what) = if by_hand.contains(&format!("theorem {name}.claim1 ")) {
            (1, "for every input, by hand".to_string())
        } else if shown.is_empty() {
            (2, "stated and not proven".to_string())
        } else if shown.iter().all(|l| l.starts_with("claim")) {
            (0, "for every input, by the checker".to_string())
        } else {
            let holds = shown.iter().filter(|l| l.starts_with("holds")).count();
            let broken = shown.iter().filter(|l| l.starts_with("broken")).count();
            let box_ = if shown.iter().any(|l| l.contains("_box")) {
                ", each a box"
            } else {
                ""
            };
            (
                0,
                format!(
                    "holds on {} and is broken on {}{box_}, by the checker",
                    ranges(holds),
                    ranges(broken)
                ),
            )
        };
        counts[kind] += 1;
        let what = if text.contains("\ntheorem exactly") {
            format!("{what}; and exactly where, as one theorem")
        } else {
            what
        };
        let says = text.lines().nth(1).unwrap_or_default().replace('|', "\\|");
        let _ = writeln!(rows, "| [`{name}`](Laws/{name}.lean) | {says} | {what} |");
    }
    format!(
        "# The laws in Lean\n\nAll {} laws of the [catalogue](../../documentation/domains.md) are stated in Lean. {} are proven by the checker of this\nproject, {} by hand, and {} are stated and not proven. A law with a border is proven on both sides of it, up to a small\ndistance; with several inputs, on the largest box of each kind. Where the border is linear, one theorem says exactly\nwhen the law holds, with no distance left out. Written by a test (`crates/aporia-cli/tests/lean.rs`).\n\n| law | what it says | what Lean has |\n|---|---|---|\n{rows}",
        laws.len(),
        counts[0],
        counts[1],
        counts[2]
    )
}

#[test]
fn every_law_is_in_lean_as_the_program_writes_it() {
    let folder = Folder::new("laws");
    let waiting = Mutex::new(models());
    let made: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some(model) = waiting.lock().unwrap().pop() else {
                        return;
                    };
                    let name = title(&model);
                    let file = folder.0.join(format!("{name}.lean"));
                    let (_, said) = lean(&model, &file);
                    let text =
                        std::fs::read_to_string(&file).unwrap_or_else(|_| panic!("{name}: {said}"));
                    made.lock().unwrap().insert(name, text);
                }
            });
        }
    });
    let mut made = made.into_inner().unwrap();
    assert!(made.len() > 100);
    let overview = overview(&made);
    let imports: Vec<String> = made.keys().map(|n| format!("import Laws.{n}")).collect();
    let all = imports.join("\n") + "\n";
    let to = software().join("lean");
    let write = std::env::var_os("APORIA_WRITE_TABLES").is_some();
    let files = std::mem::take(&mut made)
        .into_iter()
        .map(|(name, text)| (to.join("Laws").join(format!("{name}.lean")), text));
    for (path, text) in files.chain([(to.join("Laws.lean"), all), (to.join("LAWS.md"), overview)]) {
        if write {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
        } else {
            let there = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                there.replace("\r\n", "\n") == text,
                "{} is not what the program writes: run this test with APORIA_WRITE_TABLES=1",
                path.display()
            );
        }
    }
}

/// The Lean text for a model given as the lines of its body.
fn written(body: &str) -> (Option<i32>, String, String) {
    static NUMBER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let number = NUMBER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = Folder::new(&format!("lean-{number}"));
    let model = folder.0.join("model.ap");
    std::fs::write(&model, format!("model m \"\" {{\n{body}\n}}\n")).unwrap();
    let to = folder.0.join("Model.lean");
    let (code, said) = lean(&model, &to);
    (code, std::fs::read_to_string(&to).unwrap_or_default(), said)
}

/// In Mathlib `x / 0`, `√(-1)` and `log 0` are 0. In a model they are nothing, and the statement says so.
#[test]
fn what_lean_gives_a_value_and_a_model_does_not_is_a_condition() {
    for (formula, condition) in [
        ("1 / x", "x ≠ 0 ∧"),
        ("x % (x - 1)", "x - 1 ≠ 0 ∧"),
        ("sqrt(x)", "0 ≤ x ∧"),
        ("ln(x)", "0 < x ∧"),
        ("log2(1 - x)", "0 < 1 - x ∧"),
        ("log10(x * x)", "0 < x * x ∧"),
        ("tan(x)", "Real.cos x ≠ 0 ∧"),
        ("x ^ (-2)", "x ^ 2 ≠ 0 ∧"),
        ("x ^ 1.5", "0 < x ∧"),
        ("2 ^ x", "0 < (2 : ℝ) ∧"),
        ("1 / sqrt2", "(Real.sqrt 2 : ℝ) ≠ 0 ∧"),
    ] {
        let (_, text, said) = written(&format!(
            "input x in [-1, 2]\nlet y = {formula}\nrequire y + x <= 100"
        ));
        assert!(
            text.contains(&format!("  {condition}\n")),
            "{formula}: {condition}\n{text}\n{said}"
        );
    }
    // What cannot go wrong asks for nothing.
    let (_, text, _) = written("input x in [-1, 2]\nlet y = x / 2 + sqrt(4)\nrequire y <= 100");
    let rule = text.split("def Claim1").next().unwrap();
    assert!(!rule.contains('∧'), "{rule}");
}

#[test]
fn a_loop_an_equation_and_a_flow_have_their_words_in_mathlib() {
    let (_, text, said) = written(
        "input n : count in [1, 9]\nstate s = 0.0\nloop n {\nadvance s = s + 1 / n\n}\nrequire s <= 2",
    );
    for part in [
        "(∀ round < n,",
        "(n : ℝ) ≠ 0) ∧",
        "s)^[n] s",
        "∀ n ∈ Set.Icc (1 : ℕ) 9, Rule1 n",
        "theorem claim1",
    ] {
        assert!(text.contains(part), "{part}\n{text}\n{said}");
    }
    let (_, text, said) = written("input a in [1, 2]\nlet b = a\nsolve x in [0, 9] : x * x = b");
    assert!(
        text.contains("{x : ℝ | x ∈ Set.Icc (0 : ℝ) 9 ∧ x * x = b}.ncard = 1"),
        "{text}{said}"
    );
    let (_, text, said) = written(
        "input a in [1, 2]\nstate x = 1.0\nflow a in 10 steps {\nx' = -x\n}\nrequire x >= 0",
    );
    assert!(
        text.contains("HasDerivWithinAt xAt (-x) (Set.Icc 0 a) t'") && !text.contains("theorem"),
        "{text}{said}"
    );
}

#[test]
fn a_rule_about_a_solution_speaks_of_every_solution_in_the_range() {
    let (_, text, said) = written(
        "input p in [1, 4]\nsolve x in [0, 3] : x * x = p\nrequire x >= 0.9\nrequire p <= 4",
    );
    assert!(
        text.contains("∀ x ∈ Set.Icc (0 : ℝ) 3, x * x = p →\n  x ≥ 0.9"),
        "{text}{said}"
    );
    // A rule that does not speak of the solution has no word of it.
    let last = text.split("def Rule3").nth(1).unwrap();
    assert!(!last.contains('∀') || !last.contains("x * x = p"), "{text}");
}

/// A border, a rule that nothing is proven of in Lean, and a file that is there already.
#[test]
fn only_what_lean_can_confirm_is_called_a_theorem() {
    let (code, text, said) = written("input x in [0, 4]\nlet y = x * x\nrequire y <= 2");
    assert_eq!(code, Some(1));
    assert!(said.contains("1 rule in Lean, with 2 theorems"), "{said}");
    assert!(
        text.contains("theorem holds1_1 : ∀ x ∈ Set.Icc (0 : ℝ) 1.41"),
        "{text}"
    );
    assert!(text.contains("4, ¬ Rule1 x := by"), "{text}");
    // The two sides meet in the middle of the range, where no bounds are narrow enough.
    let (_, text, said) = written("input x in [-1, 1.5]\nlet y = x * x * (x + 2)\nrequire y >= 0");
    assert!(said.contains("with 0 theorems"), "{said}");
    assert!(
        text.contains("def Claim1") && !text.contains("theorem"),
        "{text}"
    );
    let folder = Folder::new("lean-twice");
    let model = software().join("domains/number-theory/gauss-sum.ap");
    let to = folder.0.join("G.lean");
    assert_eq!(lean(&model, &to).0, Some(0));
    let (code, said) = lean(&model, &to);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains("was not written"), "{said}");
}

/// A range that is assumed, and an end of it left out, become conditions of the claim. No law of the catalogue
/// assumes a range, so this is the only place that says how one is translated.
#[test]
fn an_assumed_range_is_a_condition_of_the_claim_and_its_ends_are_as_written() {
    let folder = Folder::new("assumed");
    let model = folder.0.join("m.ap");
    let text = "model m \"\" {\ninput x in [0, 4]\ninput y in [0, 4]\nassume y in (1, 3)\nassume x in [0, 2]\nrequire x + y <= 5\n}\n";
    std::fs::write(&model, text).unwrap();
    let to = folder.0.join("M.lean");
    let (status, said) = lean(&model, &to);
    assert_eq!(status, Some(0), "{said}");
    let written = std::fs::read_to_string(to).unwrap();
    assert!(
        written.contains("(y > 1) → (y < 3) → (x ≥ 0) → (x ≤ 2) → Rule1 x y"),
        "{written}"
    );
}

/// Where linear arithmetic is enough, Lean is given the theorem that says exactly when the rule holds (#247).
#[test]
fn a_border_that_is_linear_is_a_theorem_in_both_directions() {
    let (_, text, said) =
        written("input step in [0, 0.08]\nlet growth = abs(1 - 50 * step)\nrequire growth <= 1");
    let theorem = "theorem exactly1 : ∀ step ∈ Set.Icc (0 : ℝ) 0.08, (Rule1 step ↔ step ≤ 0.04) := by\n  \
                   intro step ⟨mem_lo1, mem_hi1⟩\n  \
                   simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]\n  \
                   try norm_num only at *\n  \
                   constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num\n";
    assert!(text.contains(theorem), "{text}{said}");
    // What is assumed stands before both.
    let (_, text, said) = written(
        "input a in [0, 1]\ninput gain in [0, 4]\nassume a >= 0.5\nrequire a * 4 - gain > 0",
    );
    assert!(
        text.contains("Set.Icc (0 : ℝ) 4, (a ≥ 0.5) → (Rule1 a gain ↔ gain < a * 4) := by\n  intro a ⟨mem_lo1, mem_hi1⟩ gain ⟨mem_lo2, mem_hi2⟩ given1\n"),
        "{text}{said}"
    );
    // A square is more than linear arithmetic, and a whole number needs casts: neither is claimed.
    for body in [
        "input x in [-2, 2]\nlet y = x * x\nrequire y <= 2",
        "input n : count in [0, 10]\nrequire 2 * n <= 7",
    ] {
        let (_, text, _) = written(body);
        assert!(!text.contains("exactly"), "{body}\n{text}");
    }
}

/// Where a rule is a sum of squares, Lean is given the squares, and finds the factors by itself (#252).
#[test]
fn a_sum_of_squares_is_a_theorem_for_every_input() {
    let (code, text, said) = written(
        "input a in [-1, 1]\ninput b in [-1, 1]\ninput c in [-1, 1]\ninput x in [-1, 1]\ninput y in [-1, 1]\ninput z in [-1, 1]\n\
         let dot = a*x + b*y + c*z\nrequire dot^2 <= (a^2 + b^2 + c^2) * (x^2 + y^2 + z^2)",
    );
    assert!(said.contains("1 rule in Lean, with 1 theorem"), "{said}");
    let claim = text
        .split("theorem claim1 : ")
        .nth(1)
        .unwrap_or_else(|| panic!("{text}{said}"));
    assert!(
        claim.contains("  simp only [Rule1]\n  nlinarith [sq_nonneg ("),
        "{claim}"
    );
    // Lagrange's identity: the three differences of the products.
    assert_eq!(claim.matches("sq_nonneg").count(), 3, "{claim}");
    assert_eq!(code, Some(0), "{said}");
}
