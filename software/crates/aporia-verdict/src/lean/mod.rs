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

mod exactly;
mod formula;
mod proof;
mod rounds;
mod statement;
mod trial;

use crate::model::Loaded;
use aporia_dsl::ast::{AstModel, CmpSyntax, Expr, Member, RequireKind};
use aporia_proof::{Proof, Reading};
use std::fmt::Write as _;

/// A rule as the text has it: what it needs, and what it says.
#[derive(Clone, Debug)]
pub enum Says {
    /// `left cmp right`, with the tolerance of an equality.
    Compare(String, Expr, Expr, f64),
    Finite(Expr),
    /// One of these holds: `left cmp right`, or with `true` that it does not.
    Any(Vec<(bool, String, Expr, Expr)>),
    /// So many numbers of the range, or points of the box, make the two sides of every equation equal.
    Solutions {
        /// Each with its range.
        unknowns: Vec<(String, Expr, Expr)>,
        equations: Vec<(Expr, Expr)>,
        count: u32,
    },
}

/// The syntax tree of a model that has been compiled before, with its units worked out.
fn read(text: &str) -> Result<AstModel, String> {
    aporia_dsl::lower::compile("model.ap", text)
        .written_out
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

fn symbol(cmp: CmpSyntax) -> &'static str {
    match cmp {
        CmpSyntax::Lt => "<",
        CmpSyntax::Le => "≤",
        CmpSyntax::Gt => ">",
        CmpSyntax::Ge => "≥",
        CmpSyntax::Eq | CmpSyntax::Approx => "=",
        CmpSyntax::Ne => "≠",
    }
}

/// The rules that one part of a requirement is, as the compiler has them.
fn parts(e: &Expr, tolerance: f64) -> Result<Vec<Says>, String> {
    if let Expr::Compare { cmp, .. } = e
        && *cmp != CmpSyntax::Ne
    {
        return Ok(vec![one(e, tolerance)?]);
    }
    if matches!(e, Expr::Call { .. }) {
        return Ok(vec![one(e, tolerance)?]);
    }
    let all = aporia_dsl::clauses::clauses(e).map_err(|(message, _)| message)?;
    all.into_iter()
        .map(|clause| match &clause[..] {
            [only] if !only.negated && only.cmp != CmpSyntax::Approx => Ok(Says::Compare(
                symbol(only.cmp).to_string(),
                only.lhs.clone(),
                only.rhs.clone(),
                0.0,
            )),
            _ if clause.iter().any(|a| a.cmp == CmpSyntax::Approx) => {
                Err("`~` in a rule with several comparisons".to_string())
            }
            _ => {
                let atom = |a: &aporia_dsl::clauses::Atom<'_>| {
                    let cmp = symbol(a.cmp).to_string();
                    (a.negated, cmp, a.lhs.clone(), a.rhs.clone())
                };
                Ok(Says::Any(clause.iter().map(atom).collect()))
            }
        })
        .collect()
}

fn one(e: &Expr, tolerance: f64) -> Result<Says, String> {
    match e {
        Expr::Compare { cmp, lhs, rhs, .. } => Ok(Says::Compare(
            symbol(*cmp).to_string(),
            (**lhs).clone(),
            (**rhs).clone(),
            tolerance,
        )),
        Expr::Call { func, args, .. } if func == "finite" => Ok(Says::Finite(args[0].clone())),
        _ => Err("a rule that is neither a comparison nor `finite`".to_string()),
    }
}

/// `inf` or `-inf`.
fn endless(e: &Expr) -> bool {
    match e {
        Expr::Ident { name, .. } => name == "inf",
        Expr::Unary { expr, .. } => endless(expr),
        _ => false,
    }
}

/// The rules in the order of the text, each with the number of lines above it.
fn rules(model: &AstModel) -> Result<Vec<(usize, Says)>, String> {
    let mut out = Vec::new();
    for (at, member) in model.members.iter().enumerate() {
        match member {
            Member::Require(rule) if rule.assumed => {}
            Member::Require(rule) => match &rule.kind {
                RequireKind::InRange {
                    value,
                    lo,
                    hi,
                    open,
                } => {
                    let below = if open[0] { ">" } else { "≥" };
                    let above = if open[1] { "<" } else { "≤" };
                    for (cmp, end) in [(below, lo), (above, hi)] {
                        if endless(end) {
                            continue;
                        }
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
                        out.extend(parts(e, within)?.into_iter().map(|says| (at, says)));
                    }
                }
            },
            Member::Solve(s) => out.push((
                at,
                Says::Solutions {
                    unknowns: (s.unknowns.iter())
                        .map(|u| (u.name.clone(), u.lo.clone(), u.hi.clone()))
                        .collect(),
                    equations: s.equations.clone(),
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
        let wanted = statement::needed(&model, *lines, says)?;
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
            if let Some(theorem) = exactly::theorem(loaded, &model, &wanted, proof, number)? {
                out.theorems += 1;
                let _ = write!(out.text, "\n{theorem}");
            }
        }
    }
    let _ = writeln!(out.text, "\nend Aporia.{}", title(&model.name));
    Ok(out)
}
