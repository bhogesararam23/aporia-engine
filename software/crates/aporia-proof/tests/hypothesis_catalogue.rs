//! Every condition that is found for a law of the catalogue, tried against that law (#247).
//!
//! The condition is text. It is read back by the language's own compiler, and it and the rule are then calculated
//! by the interpreter at points of the domain, many of them next to the border. Nothing here uses the solver that
//! found it.

use aporia_dsl::lower::compile;
use aporia_ir::{Claim, ConstraintKind, Domain, Model, NumType, Operand};
use aporia_proof::{By, hypothesis};
use aporia_runtime::{ExecConfig, interp};
use std::fmt::Write as _;
use std::path::PathBuf;

/// What a rule is at a point: true or false, unless the two sides are too close to say.
fn truth(m: &Model, rule: usize, x: &[f64]) -> Option<bool> {
    let out = interp::run(m, x, ExecConfig::default());
    if out.flags.nan || out.flags.inf {
        return None;
    }
    let read = |o: &Operand| match o {
        Operand::Lit(l) => l.as_f64().unwrap_or(f64::NAN),
        Operand::Param(i) => x[*i as usize],
        Operand::Node(id) => out.rule_values.iter().find(|(n, _)| n == id).unwrap().1,
        Operand::Slot(_) => unreachable!("no rule of a condition reads a state"),
    };
    let mut near = false;
    let mut one = |c: &Claim| {
        let [l, r] = c.operands().map(&read);
        near |= l != r && (l - r).abs() <= 1e-9 * l.abs().max(r.abs());
        c.holds(l, r)
    };
    let holds = match &m.constraints[rule].kind {
        ConstraintKind::Any { of } => of.iter().map(&mut one).fold(false, |a, b| a | b),
        ConstraintKind::Cmp {
            lhs,
            cmp,
            rhs,
            tolerance,
        } => one(&Claim {
            lhs: *lhs,
            cmp: *cmp,
            rhs: *rhs,
            tolerance: *tolerance,
            negated: false,
        }),
        ConstraintKind::Finite { .. } => return None,
    };
    (!near).then_some(holds)
}

/// A model of nothing but the inputs, whose rules are the condition.
fn condition(model: &Model, text: &str) -> Model {
    let mut source = String::from("model condition \"\" {\n");
    for input in &model.params {
        let kind = if input.ty.num == NumType::I64 {
            " : count"
        } else {
            ""
        };
        let range = match &input.domain {
            Domain::Interval { lo, hi } => format!("[{lo:?}, {hi:?}]")
                .replace(".0,", ",")
                .replace(".0]", "]"),
            Domain::Choices(of) => format!(
                "{{{}}}",
                of.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        let _ = writeln!(source, "  input {}{kind} in {range}", input.name);
    }
    for part in text.split(" and ") {
        let part = if part.starts_with('(') && part.contains(" or ") {
            &part[1..part.len() - 1]
        } else {
            part
        };
        // How a number comes about is said after it; the model says only the first.
        let mut part = part.to_string();
        while let Some(at) = part.find(" (about ") {
            let end = at + part[at..].find(')').expect("the note is closed");
            part.replace_range(at..=end, "");
        }
        let _ = writeln!(source, "  require {part}");
    }
    source.push_str("}\n");
    let out = compile("condition.ap", &source);
    assert!(
        !out.diagnostics.has_errors(),
        "the condition is not something the language reads:\n{source}"
    );
    out.model
}

/// Numbers that do not depend on chance.
fn next(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
}

fn point(m: &Model, state: &mut u64) -> Vec<f64> {
    m.params
        .iter()
        .map(|p| match &p.domain {
            Domain::Interval { lo, hi } => {
                let (lo, hi) = (lo.max(-1e9), hi.min(1e9));
                let v = lo + (hi - lo) * next(state);
                if p.ty.num == NumType::I64 {
                    v.round()
                } else {
                    v
                }
            }
            Domain::Choices(of) => of[(next(state) * of.len() as f64) as usize % of.len()],
        })
        .collect()
}

fn catalogue() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../domains");
    let mut out = Vec::new();
    for field in std::fs::read_dir(root).unwrap().flatten() {
        let Ok(entries) = std::fs::read_dir(field.path()) else {
            continue;
        };
        out.extend(
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "ap")),
        );
    }
    out.sort();
    out
}

#[test]
fn what_is_said_of_a_law_of_the_catalogue_agrees_with_it() {
    let (mut said, mut compared, mut beside) = (0, 0_u32, 0_u32);
    for path in catalogue() {
        let text = std::fs::read_to_string(&path).unwrap();
        let out = compile("law.ap", &text);
        assert!(!out.diagnostics.has_errors(), "{}", path.display());
        let model = out.model;
        for rule in 0..model.constraints.len() {
            let Some(found) = hypothesis(&model, rule) else {
                continue;
            };
            said += 1;
            // Lists of values come from deciding each of them; there is nothing else to compare them with.
            if found.by == By::EveryValue {
                continue;
            }
            let check = condition(&model, &found.text);
            let mut agree = |at: &[f64]| -> Option<bool> {
                if !aporia_runtime::meets(&model, at) {
                    return None;
                }
                let law = truth(&model, rule, at)?;
                let mut all = Some(true);
                for n in 0..check.constraints.len() {
                    all = all.and_then(|a| truth(&check, n, at).map(|b| a && b));
                }
                assert_eq!(
                    all.unwrap_or(law),
                    law,
                    "{}\n{}\nat {at:?}",
                    path.display(),
                    found.text
                );
                compared += 1;
                Some(law)
            };
            let mut state = 7;
            let mut last: [Option<Vec<f64>>; 2] = [None, None];
            for k in 0..600 {
                let at = point(&model, &mut state);
                let Some(law) = agree(&at) else { continue };
                last[usize::from(law)] = Some(at);
                // Close in on the border between the last point of each kind, and look next to it.
                let [Some(no), Some(yes)] = &last else {
                    continue;
                };
                if k % 20 != 0 || model.params.iter().any(|p| p.ty.num == NumType::I64) {
                    continue;
                }
                let along = |t: f64| -> Vec<f64> {
                    no.iter().zip(yes).map(|(a, b)| a + (b - a) * t).collect()
                };
                let (mut low, mut high) = (0.0, 1.0);
                for _ in 0..60 {
                    let middle = f64::midpoint(low, high);
                    match truth(&model, rule, &along(middle)) {
                        Some(false) => low = middle,
                        _ => high = middle,
                    }
                }
                for step in [-1e-4, -1e-7, 1e-7, 1e-4] {
                    let t = (high + step).clamp(0.0, 1.0);
                    beside += u32::from(agree(&along(t)).is_some());
                }
            }
        }
    }
    assert!(said >= 80, "only {said} rules have a condition");
    assert!(
        compared > 20_000 && beside > 1000,
        "{compared} points compared, {beside} next to a border"
    );
}
