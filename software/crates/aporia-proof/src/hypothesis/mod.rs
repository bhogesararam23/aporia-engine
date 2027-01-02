//! When a rule holds for some inputs and not for others: the condition under which it holds (#247).
//!
//! Two ways, and both are about the real numbers. Inputs that are whole numbers or choices are decided one by
//! one, all of them. Otherwise the rule is solved for one input, as it would be on paper: `4*a - gain > 0` is
//! `gain < 4*a`, and `exp(-x) >= 0.5` is `x <= -ln(0.5)`. Each step is an equivalence, and what it needs, such as
//! the sign of a factor that is divided by, is proven over the whole domain by enclosure. A step that cannot be
//! proven is not taken, and then nothing is said.
//!
//! As a last guard the condition is tried against the rule at points of the domain, and dropped if the two ever
//! disagree.

pub(crate) mod expression;
pub(crate) mod solve;
mod values;
pub(crate) mod write;

use crate::interval::Interval;
use aporia_ir::{Claim, CmpOp, ConstraintKind, Domain, Model, NumType, Unop};
use expression::{E, Expr, expression, has, num, sub};
use solve::{Cmp, Condition, Solver, joined};
use std::collections::HashMap;
use values::{Listed, every_value};
use write::is_linear;

/// How a condition was shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The rule was solved for an input, by equivalences.
    Solving,
    /// Every value of every input was decided.
    EveryValue,
}

/// The rule holds for an input of the domain exactly when this is true of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypothesis {
    pub text: String,
    pub by: By,
    /// Where the rule and the condition are both linear in the inputs, so that linear arithmetic alone can check
    /// the one against the other: the comparisons that the condition is the conjunction of, in Lean's signs.
    pub linear: Option<Vec<String>>,
}

/// More points than this are not decided one by one.
const MOST_POINTS: usize = 20_000;

/// Values listed by name, at most.
const MOST_LISTED: usize = 12;

/// Stretches of whole numbers named, at most.
const MOST_RUNS: usize = 6;

/// How many points the condition is tried at against the rule.
const TRIED: usize = 2000;

/// The condition under which rule number `rule` holds, or `None` when none can be shown or there is no border.
#[must_use]
pub fn hypothesis(model: &Model, rule: usize) -> Option<Hypothesis> {
    if !model.meanings.is_empty() || rule >= model.constraints.len() || model.params.is_empty() {
        return None;
    }
    if model.params.iter().all(counted)
        && let Some(found) = every_value(model, rule)
    {
        return match found {
            Listed::Said(hypothesis) => Some(hypothesis),
            Listed::NoBorder => None,
        };
    }
    solved(model, rule)
}

/// Whether an input takes a few separate values.
fn counted(input: &aporia_ir::Param) -> bool {
    match &input.domain {
        Domain::Choices(_) => true,
        Domain::Interval { lo, hi } => {
            input.ty.num == NumType::I64 && lo.is_finite() && hi.is_finite()
        }
    }
}

/// The claims of a rule, one of which has to hold, as expressions.
pub(crate) fn claims(model: &Model, rule: usize) -> Option<Vec<(Expr, Cmp, Expr)>> {
    let claims: Vec<Claim> = match &model.constraints[rule].kind {
        ConstraintKind::Finite { .. } => return None,
        ConstraintKind::Cmp {
            lhs,
            cmp,
            rhs,
            tolerance,
        } => vec![Claim {
            lhs: *lhs,
            cmp: *cmp,
            rhs: *rhs,
            tolerance: *tolerance,
            negated: false,
        }],
        ConstraintKind::Any { of } => of.clone(),
    };
    let mut known = HashMap::new();
    claims
        .iter()
        .map(|claim| {
            let cmp = match claim.cmp {
                CmpOp::Lt => Cmp::Lt,
                CmpOp::Le => Cmp::Le,
                CmpOp::Gt => Cmp::Gt,
                CmpOp::Ge => Cmp::Ge,
                CmpOp::EqApprox => return None,
            };
            Some((
                expression(model, &claim.lhs, &mut known)?,
                if claim.negated { cmp.opposite() } else { cmp },
                expression(model, &claim.rhs, &mut known)?,
            ))
        })
        .collect()
}

/// Points of the domain that do not depend on chance: the fractional parts of multiples of square roots.
fn points(ranges: &[Interval]) -> impl Iterator<Item = Vec<Interval>> + '_ {
    const PRIMES: [f64; 8] = [2.0, 3.0, 5.0, 7.0, 11.0, 13.0, 17.0, 19.0];
    (1..=TRIED).map(move |k| {
        ranges
            .iter()
            .enumerate()
            .map(|(i, range)| {
                let part =
                    (k as f64 * PRIMES[i % PRIMES.len()].sqrt() * (1 + i / 8) as f64).fract();
                let lo = range.lo.max(-1e12);
                let hi = range.hi.min(1e12);
                Interval::point((lo + (hi - lo) * part).clamp(range.lo, range.hi))
            })
            .collect()
    })
}

/// Whether the condition ever says other than the rule does.
fn contradicted(
    condition: &Condition,
    claims: &[(Expr, Cmp, Expr)],
    ranges: &[Interval],
    whole: &[bool],
) -> bool {
    let rule = Condition::Any(
        claims
            .iter()
            .map(|(l, cmp, r)| Condition::Is(l.clone(), *cmp, r.clone()))
            .collect(),
    );
    points(ranges).any(|mut point| {
        for (v, &is_whole) in point.iter_mut().zip(whole) {
            if is_whole {
                *v = Interval::point(v.lo.round());
            }
        }
        matches!(
            (Solver::at(&rule, &point), Solver::at(condition, &point)),
            (Some(a), Some(b)) if a != b
        )
    })
}

/// Whether a proof by linear arithmetic can take the rule apart: one comparison of linear sides, or the size of
/// one from above.
fn lean_can(claims: &[(Expr, Cmp, Expr)]) -> bool {
    let [(left, cmp, right)] = claims else {
        return false;
    };
    let left = match &**left {
        E::Un(Unop::Abs, inner) if cmp.below() => inner,
        _ => left,
    };
    is_linear(left) && is_linear(right)
}

/// How hard a condition is to read: divisions first, then length.
fn weight(text: &str) -> (usize, usize) {
    (text.matches(" / ").count(), text.len())
}

fn solved(model: &Model, rule: usize) -> Option<Hypothesis> {
    let claims = claims(model, rule)?;
    let ranges: Vec<Interval> = model
        .params
        .iter()
        .map(|p| match &p.domain {
            Domain::Interval { lo, hi } => Interval::new(*lo, *hi),
            Domain::Choices(of) => of
                .iter()
                .map(|&v| Interval::point(v))
                .reduce(|a, b| a.hull(&b))
                .unwrap_or(Interval::ZERO),
        })
        .collect();
    let mut solver = Solver {
        ranges: ranges.clone(),
    };
    // Both sides of every claim have to exist on the whole domain, or a step is not an equivalence.
    for (left, _, right) in &claims {
        solver.over(left)?;
        solver.over(right)?;
    }
    let names: Vec<String> = model.params.iter().map(|p| p.name.clone()).collect();
    let whole: Vec<bool> = model.params.iter().map(counted).collect();
    let mut best: Option<(String, Option<Vec<String>>)> = None;
    // An equivalence over every number of a range holds at the whole numbers in it too.
    for x in 0..model.params.len() {
        let parts: Option<Vec<Condition>> = claims
            .iter()
            .map(|(left, cmp, right)| {
                if !has(right, x) {
                    solver.solve(left, *cmp, right, x, 0)
                } else if !has(left, x) {
                    solver.solve(right, cmp.turned(), left, x, 0)
                } else {
                    let difference = sub(left.clone(), right.clone());
                    solver.solve(&difference, *cmp, &num(0.0), x, 0)
                }
            })
            .collect();
        let Some(parts) = parts else { continue };
        let condition = joined(false, parts);
        if matches!(condition, Condition::Known(_))
            || contradicted(&condition, &claims, &ranges, &whole)
        {
            continue;
        }
        let text = solver.text(&condition, &names, false);
        if best.as_ref().is_none_or(|(b, _)| weight(&text) < weight(b)) {
            let linear = lean_can(&claims)
                .then(|| Solver::atoms(&condition, &names))
                .flatten();
            best = Some((text, linear));
        }
    }
    best.map(|(text, linear)| Hypothesis {
        text,
        by: By::Solving,
        linear,
    })
}
