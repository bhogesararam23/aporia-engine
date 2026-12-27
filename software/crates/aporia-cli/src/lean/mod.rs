//! `aporia prove --lean FILE`: the rules of a model as statements in Lean, and proofs where Lean can check
//! them on its own.
//!
//! The statement is a translation of the model's text, line by line, into Mathlib's terms (`statement`). In
//! Mathlib every function is total: `x / 0`, `√(-1)` and `log 0` are 0. In a model they are nothing, and a rule
//! that needs one of them does not hold. So the statement says as well that nothing of the kind happens.
//!
//! The proof is left to a checker that is written in Lean and proven there (`proof`, and
//! `software/lean/Aporia`). What it is asked for is where `aporia prove` found the rule to hold or to be
//! broken, and only what a trial run says it can confirm (`trial`). Elsewhere the statement stands
//! alone, as a definition, and is not called a theorem.

mod formula;
mod proof;
mod rounds;
mod statement;
mod trial;

use crate::run::Loaded;
use aporia_dsl::ast::{AstModel, Expr, Member, RequireKind};
use aporia_proof::{Proof, Reading};
use std::fmt::Write as _;

/// A rule as the text has it: what it needs, and what it says.
#[derive(Clone, Debug)]
pub enum Says {
    /// `left cmp right`, with the tolerance of an equality.
    Compare(String, Expr, Expr, f64),
    Finite(Expr),
    /// So many numbers of the range make the two sides equal.
    Solutions {
        unknown: String,
        range: (Expr, Expr),
        left: Expr,
        right: Expr,
        count: u32,
    },
}

/// The syntax tree of a model that has been compiled before.
fn read(text: &str) -> Result<AstModel, String> {
    let source = aporia_dsl::span::Source::new("model.ap", text);
    let mut notes = aporia_dsl::span::Diagnostics::new();
    let tokens = aporia_dsl::lexer::lex(&source, &mut notes);
    tokens
        .and_then(|t| aporia_dsl::parser::parse(&t, &mut notes))
        .ok_or_else(|| "the text of the model cannot be read again".to_string())
}

fn conjuncts(e: &Expr, into: &mut Vec<Expr>) {
    match e {
        Expr::Binary {
            op: aporia_dsl::ast::BinOp::And,
            lhs,
            rhs,
            ..
        } => {
            conjuncts(lhs, into);
            conjuncts(rhs, into);
        }
        _ => into.push(e.clone()),
    }
}

fn one(e: &Expr, tolerance: f64) -> Result<Says, String> {
    use aporia_dsl::ast::CmpSyntax::{Approx, Eq, Ge, Gt, Le, Lt, Ne};
    match e {
        Expr::Compare { cmp, lhs, rhs, .. } => {
            let cmp = match cmp {
                Lt => "<",
                Le => "≤",
                Gt => ">",
                Ge => "≥",
                Eq | Approx => "=",
                Ne => "≠",
            };
            Ok(Says::Compare(
                cmp.to_string(),
                (**lhs).clone(),
                (**rhs).clone(),
                tolerance,
            ))
        }
        Expr::Call { func, args, .. } if func == "finite" => Ok(Says::Finite(args[0].clone())),
        _ => Err("a rule that is neither a comparison nor `finite`".to_string()),
    }
}

/// The rules in the order of the text, each with the number of lines above it.
fn rules(model: &AstModel) -> Result<Vec<(usize, Says)>, String> {
    let mut out = Vec::new();
    for (at, member) in model.members.iter().enumerate() {
        match member {
            Member::Require(rule) => match &rule.kind {
                RequireKind::InRange { value, lo, hi } => {
                    for (cmp, end) in [("≥", lo), ("≤", hi)] {
                        let says = Says::Compare(cmp.to_string(), value.clone(), end.clone(), 0.0);
                        out.push((at, says));
                    }
                }
                RequireKind::Predicate { value, tolerance } => {
                    let within = match tolerance {
                        Some(e) => formula::constant(e)?,
                        None => 1e-9,
                    };
                    let mut all = Vec::new();
                    conjuncts(value, &mut all);
                    for e in &all {
                        out.push((at, one(e, within)?));
                    }
                }
            },
            Member::Solve(s) => out.push((
                at,
                Says::Solutions {
                    unknown: s.name.clone(),
                    range: (s.lo.clone(), s.hi.clone()),
                    left: s.lhs.clone(),
                    right: s.rhs.clone(),
                    count: s.count,
                },
            )),
            _ => {}
        }
    }
    Ok(out)
}

/// `bernoulli_inequality` as `BernoulliInequality`.
fn title(name: &str) -> String {
    let part = |p: &str| {
        let mut letters = p.chars();
        letters.next().map_or_else(String::new, |c| {
            c.to_uppercase().collect::<String>() + letters.as_str()
        })
    };
    name.split('_').map(part).collect()
}

/// What of a file is proven, for the one who asked for it.
#[derive(Clone, Debug, Default)]
pub struct Written {
    pub text: String,
    pub rules: usize,
    pub theorems: usize,
}

/// The model in Lean, with the proofs that Lean can check.
///
/// # Errors
/// With the reason when the model uses something that has no translation here.
pub fn write(loaded: &Loaded, proofs: &[Proof]) -> Result<Written, String> {
    let model = read(&loaded.text)?;
    let exact: Vec<&Proof> = proofs
        .iter()
        .filter(|p| p.reading == Reading::Exact)
        .collect();
    let mut out = Written::default();
    let doc = model.doc.clone().unwrap_or_default();
    let _ = write!(
        out.text,
        "/-\n{}\n\nWritten by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by\n0, the root of a negative number or the like does not hold.\n-/\nimport Aporia\n\nnamespace Aporia.{}\n",
        if doc.is_empty() { &model.name } else { &doc },
        title(&model.name)
    );
    for (rule, (lines, says)) in rules(&model)?.iter().enumerate() {
        let number = rule + 1;
        let wanted = statement::needed(&model, *lines, says);
        let text = statement::rule(&model, says, &wanted, false)?;
        let name = exact.get(rule).map_or("", |p| p.rule.as_str());
        let _ = write!(
            out.text,
            "\n/-- `{name}` -/\ndef Rule{number}{} : Prop :=\n{text}\n",
            statement::binders(&model, &wanted)
        );
        out.rules += 1;
        let claim = statement::claim(&model, &wanted, number)?;
        let _ = write!(
            out.text,
            "\n/-- The statement that it holds for every input of the model. -/\ndef Claim{number} : Prop :=\n  {claim}\n"
        );
        if let Some(proof) = exact.get(rule) {
            let shows = proof::theorems(&model, says, &wanted, proof, number);
            out.theorems += shows.theorems.len();
            out.text.push_str(&shows.before);
            for theorem in shows.theorems {
                let _ = write!(out.text, "\n{theorem}");
            }
        }
    }
    let _ = writeln!(out.text, "\nend Aporia.{}", title(&model.name));
    Ok(out)
}
