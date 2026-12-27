//! `require`: constraints and their tolerances.

use super::Binder;
use super::util::{name_of, require_name, suggest_negation};
use crate::ast::{BinOp, CmpSyntax, Expr, RequireKind, RequireStmt, UnOp};
use crate::units::Unit;
use aporia_ir::{CmpOp, Constraint, ConstraintId, ConstraintKind, Lit, Operand, Origin};

impl Binder {
    /// One `require` line can carry several constraints, because `a > 0 and b > 0` is two rules an
    /// analyst wants reported separately.
    pub(super) fn require(&mut self, r: &RequireStmt) {
        match &r.kind {
            RequireKind::Predicate { value, tolerance } => {
                self.require_parts(value, tolerance.as_ref(), r);
            }
            RequireKind::InRange { value, lo, hi } => {
                let Some(b) = self.expr(value) else { return };
                let b = self.as_it_is_now(b);
                let (Some(l), Some(h)) = (
                    self.constant_in(lo, "a bound", b.unit),
                    self.constant_in(hi, "a bound", b.unit),
                ) else {
                    return;
                };
                let subject = r.doc.clone().unwrap_or_else(|| name_of(value));
                self.push_constraint(
                    &format!("{} >= {}", subject, end_name(lo, l)),
                    ConstraintKind::Cmp {
                        lhs: b.value,
                        cmp: CmpOp::Ge,
                        rhs: Operand::Lit(Lit::F64(l)),
                        tolerance: 0.0,
                    },
                    b.unit,
                );
                self.push_constraint(
                    &format!("{} <= {}", subject, end_name(hi, h)),
                    ConstraintKind::Cmp {
                        lhs: b.value,
                        cmp: CmpOp::Le,
                        rhs: Operand::Lit(Lit::F64(h)),
                        tolerance: 0.0,
                    },
                    b.unit,
                );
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
            Expr::Compare { cmp, lhs, rhs, .. } => {
                let Some(mut l) = self.expr(lhs) else { return };
                let Some(mut rr) = self.expr(rhs) else { return };
                l = self.as_it_is_now(l);
                rr = self.as_it_is_now(rr);
                self.adopt_units(lhs, &mut l, rhs, &mut rr);
                self.compare_units(
                    l.unit,
                    rr.unit,
                    value.span(),
                    "the two sides of a requirement",
                );
                let tol = match tolerance {
                    Some(t) => match self.constant(t, "a tolerance") {
                        Some(v) => v,
                        None => return,
                    },
                    None if *cmp == CmpSyntax::Approx => CmpSyntax::DEFAULT_APPROX_TOLERANCE,
                    None => 0.0,
                };
                let kind = if *cmp == CmpSyntax::Ne {
                    // "not equal" is not something APORIA can check as a rule on a continuous space;
                    // it says so instead of pretending.
                    self.error(
                        "`!=` is not a requirement APORIA can test; use a range or a sign instead",
                        value.span(),
                    );
                    return;
                } else {
                    ConstraintKind::Cmp {
                        lhs: l.value,
                        cmp: match cmp {
                            CmpSyntax::Lt => CmpOp::Lt,
                            CmpSyntax::Le => CmpOp::Le,
                            CmpSyntax::Gt => CmpOp::Gt,
                            CmpSyntax::Ge => CmpOp::Ge,
                            CmpSyntax::Eq | CmpSyntax::Approx => CmpOp::EqApprox,
                            CmpSyntax::Ne => unreachable!("handled above"),
                        },
                        rhs: rr.value,
                        tolerance: tol,
                    }
                };
                let name = require_name(r, value);
                self.push_constraint(&name, kind, l.unit);
            }
            Expr::Call { func, args, .. } if func == "finite" && args.len() == 1 => {
                let Some(v) = self.expr(&args[0]) else { return };
                let v = self.as_it_is_now(v);
                let name = require_name(r, value);
                self.push_constraint(&name, ConstraintKind::Finite { value: v.value }, v.unit);
            }
            Expr::Unary {
                op: UnOp::Not,
                expr,
                ..
            } => {
                self.error(
                    format!(
                        "`not` is not supported in a requirement; rewrite it, for example `{}`",
                        suggest_negation(expr)
                    ),
                    value.span(),
                );
            }
            Expr::Binary { op: BinOp::Or, .. } => {
                self.error(
                    "`or` is not supported in a requirement: APORIA needs each rule to be checkable on its own",
                    value.span(),
                );
            }
            _ => {
                self.error(
                    "a requirement is a comparison or `finite(...)`",
                    value.span(),
                );
            }
        }
    }

    /// `unit` is what both sides are counted in.
    pub(super) fn push_constraint(&mut self, name: &str, kind: ConstraintKind, unit: Unit) {
        self.rule_units.push(unit);
        let id = self.m.constraints.len() as ConstraintId;
        self.m.constraints.push(Constraint {
            id,
            name: name.to_string(),
            kind,
            origin: Origin::Declared,
        });
    }
}

/// The end of a range as it is written, when it is written with a unit.
fn end_name(e: &Expr, value: f64) -> String {
    match e {
        Expr::Quantity { .. } => name_of(e),
        _ => format!("{value}"),
    }
}
