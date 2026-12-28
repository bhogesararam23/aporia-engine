//! `require`: constraints and their tolerances.

use super::Binder;
use super::util::{clause_text, name_of, require_name, rule_text};
use crate::ast::{BinOp, CmpSyntax, Expr, RequireKind, RequireStmt};
use crate::clauses::clauses;
use crate::span::{Diagnostic, Span};
use crate::units::Unit;
use aporia_ir::{
    Assumption, Claim, CmpOp, Constraint, ConstraintId, ConstraintKind, Lit, Operand, Origin,
};

impl Binder {
    /// One `require` line can carry several constraints, because `a > 0 and b > 0` is two rules an
    /// analyst wants reported separately.
    pub(super) fn require(&mut self, r: &RequireStmt) {
        match &r.kind {
            RequireKind::Predicate { value, tolerance } => {
                self.require_parts(value, tolerance.as_ref(), r);
            }
            RequireKind::InRange {
                value,
                lo,
                hi,
                open,
            } => {
                let Some(b) = self.expr(value) else { return };
                let b = self.as_it_is_now(b);
                let (Some(l), Some(h)) = (
                    self.end_of_range(lo, "a bound", b.unit),
                    self.end_of_range(hi, "a bound", b.unit),
                ) else {
                    return;
                };
                let subject = r.doc.clone().unwrap_or_else(|| name_of(value));
                let below = if open[0] { CmpOp::Gt } else { CmpOp::Ge };
                let above = if open[1] { CmpOp::Lt } else { CmpOp::Le };
                for (cmp, end, at) in [(below, lo, l), (above, hi, h)] {
                    if at.is_infinite() {
                        // Every number is on this side of it.
                        continue;
                    }
                    let claim = Claim {
                        lhs: b.value,
                        cmp,
                        rhs: Operand::Lit(Lit::F64(at)),
                        tolerance: 0.0,
                        negated: false,
                    };
                    let name = format!("{subject} {} {}", symbol(cmp), end_name(end, at));
                    self.push_claims(r, &name, vec![claim], b.unit, value.span());
                }
            }
        }
    }

    pub(super) fn require_parts(
        &mut self,
        value: &Expr,
        tolerance: Option<&Expr>,
        r: &RequireStmt,
    ) {
        match value {
            Expr::Binary {
                op: BinOp::And,
                lhs,
                rhs,
                ..
            } => {
                // `a and b and c ...` nests to the left; its operands are taken from the leaf up
                // (the order recursion gave) without a stack frame per `and`.
                let mut rights = vec![&**rhs];
                let mut at = &**lhs;
                while let Expr::Binary {
                    op: BinOp::And,
                    lhs,
                    rhs,
                    ..
                } = at
                {
                    rights.push(rhs);
                    at = lhs;
                }
                self.require_parts(at, None, r);
                for rhs in rights.into_iter().rev() {
                    self.require_parts(rhs, None, r);
                }
            }
            Expr::Compare { cmp, lhs, rhs, .. } if *cmp != CmpSyntax::Ne => {
                let Some((l, rr, unit)) = self.two_sides(lhs, rhs, value.span()) else {
                    return;
                };
                let tolerance = match tolerance {
                    Some(t) => match self.constant(t, "a tolerance") {
                        Some(v) => v,
                        None => return,
                    },
                    None if *cmp == CmpSyntax::Approx => CmpSyntax::DEFAULT_APPROX_TOLERANCE,
                    None => 0.0,
                };
                let claim = Claim {
                    lhs: l,
                    cmp: operator(*cmp),
                    rhs: rr,
                    tolerance,
                    negated: false,
                };
                let name = require_name(r, value);
                self.push_claims(r, &name, vec![claim], unit, value.span());
            }
            Expr::Call { func, args, .. } if func == "finite" && args.len() == 1 && !r.assumed => {
                let Some(v) = self.expr(&args[0]) else { return };
                let v = self.as_it_is_now(v);
                let name = require_name(r, value);
                self.push_constraint(&name, ConstraintKind::Finite { value: v.value }, v.unit);
            }
            _ => self.require_formula(value, r),
        }
    }

    /// Both sides of a comparison, and what they are counted in.
    fn two_sides(
        &mut self,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
    ) -> Option<(Operand, Operand, Unit)> {
        let mut l = self.expr(lhs)?;
        let mut r = self.expr(rhs)?;
        l = self.as_it_is_now(l);
        r = self.as_it_is_now(r);
        self.adopt_units(lhs, &mut l, rhs, &mut r);
        self.compare_units(l.unit, r.unit, span, "the two sides of a requirement");
        Some((l.value, r.value, l.unit))
    }

    /// A rule with `or`, `implies`, `not` or `!=`.
    fn require_formula(&mut self, value: &Expr, r: &RequireStmt) {
        let all = match clauses(value) {
            Ok(all) => all,
            Err((message, span)) => {
                self.error(message, span);
                return;
            }
        };
        let only = all.len() == 1;
        for clause in &all {
            let mut claims = Vec::with_capacity(clause.len());
            let mut unit = None;
            for atom in clause {
                let Some((lhs, rhs, own)) = self.two_sides(atom.lhs, atom.rhs, atom.span) else {
                    return;
                };
                unit = unit.or(Some(own));
                claims.push(Claim {
                    lhs,
                    cmp: operator(atom.cmp),
                    rhs,
                    tolerance: if atom.cmp == CmpSyntax::Approx {
                        CmpSyntax::DEFAULT_APPROX_TOLERANCE
                    } else {
                        0.0
                    },
                    negated: atom.negated,
                });
            }
            let name = match &r.doc {
                Some(doc) => doc.clone(),
                None if only => rule_text(value),
                None => clause_text(clause),
            };
            self.push_claims(r, &name, claims, unit.unwrap_or_default(), value.span());
        }
    }

    /// A rule that says that one of `claims` holds, or an assumption.
    fn push_claims(
        &mut self,
        r: &RequireStmt,
        name: &str,
        claims: Vec<Claim>,
        unit: Unit,
        span: Span,
    ) {
        if r.assumed {
            self.assume(name, &claims, span);
            return;
        }
        let kind = match claims[..] {
            [
                Claim {
                    lhs,
                    cmp,
                    rhs,
                    tolerance,
                    negated: false,
                },
            ] => ConstraintKind::Cmp {
                lhs,
                cmp,
                rhs,
                tolerance,
            },
            _ => ConstraintKind::Any { of: claims },
        };
        self.push_constraint(name, kind, unit);
    }

    /// `assume a <= b`.
    fn assume(&mut self, name: &str, claims: &[Claim], span: Span) {
        let [claim] = claims else {
            self.diag.push(
                Diagnostic::error(
                    "an assumption is one inequality, or several joined with `and`",
                    span,
                )
                .with_help("where there are two cases, write a model for each"),
            );
            return;
        };
        if claim.cmp == CmpOp::EqApprox {
            self.diag.push(
                Diagnostic::error("an assumption is an inequality", span)
                    .with_help("two inputs that are always the same are one input"),
            );
            return;
        }
        if self.in_loop {
            self.error("an assumption stands outside of the loops", span);
            return;
        }
        if !claim.operands().iter().all(|o| self.m.of_inputs_only(o)) {
            self.diag.push(
                Diagnostic::error(
                    "an assumption is about the inputs, and this needs a state",
                    span,
                )
                .with_help("what is true of a result is a rule, `require`"),
            );
            return;
        }
        self.m.assumptions.push(Assumption {
            name: name.to_string(),
            claim: *claim,
        });
    }

    /// `unit` is what both sides are counted in.
    pub(super) fn push_constraint(&mut self, name: &str, kind: ConstraintKind, unit: Unit) {
        self.rule_units.push(unit);
        self.rule_places.push(self.line);
        let id = self.m.constraints.len() as ConstraintId;
        self.m.constraints.push(Constraint {
            id,
            name: name.to_string(),
            kind,
            origin: Origin::Declared,
        });
    }
}

fn operator(cmp: CmpSyntax) -> CmpOp {
    match cmp {
        CmpSyntax::Lt => CmpOp::Lt,
        CmpSyntax::Le => CmpOp::Le,
        CmpSyntax::Gt => CmpOp::Gt,
        CmpSyntax::Ge => CmpOp::Ge,
        // `!=` is two comparisons by the time it is here.
        CmpSyntax::Eq | CmpSyntax::Approx | CmpSyntax::Ne => CmpOp::EqApprox,
    }
}

fn symbol(cmp: CmpOp) -> &'static str {
    match cmp {
        CmpOp::Lt => "<",
        CmpOp::Le => "<=",
        CmpOp::Gt => ">",
        CmpOp::Ge => ">=",
        CmpOp::EqApprox => "~",
    }
}

/// The end of a range as it is written, when it is written with a unit.
fn end_name(e: &Expr, value: f64) -> String {
    match e {
        Expr::Quantity { .. } => name_of(e),
        _ => format!("{value}"),
    }
}
