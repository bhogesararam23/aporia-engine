//! Expressions: operators, widening and comparison.

use super::util::{adopt_units, int_value, literal, op_name};
use super::{Binder, Bound};
use crate::ast::{BinOp, CmpSyntax, Expr, LitValue, UnOp};
use crate::span::Span;
use crate::units::Unit;
use aporia_ir::{Binop, InstrKind, Lit, NumType, Operand, Ty, Unop};

impl Binder {
    pub(super) fn expr(&mut self, e: &Expr) -> Option<Bound> {
        self.expr_in(e, None)
    }

    /// `expected` lets a bare literal adopt the unit of the quantity it is being bound to, which is
    /// what makes `state x : m = 1.0` mean a metre and not one of nothing.
    pub(super) fn expr_in(&mut self, e: &Expr, expected: Option<Unit>) -> Option<Bound> {
        match e {
            Expr::Lit { value, .. } => {
                let b = literal(*value);
                match (value, expected) {
                    (LitValue::Number { .. }, Some(u)) if b.unit.is_dimensionless() => {
                        Some(Bound {
                            value: b.value,
                            num: b.num,
                            unit: u,
                        })
                    }
                    _ => Some(b),
                }
            }
            Expr::Ident { name, span } => {
                if let Some(b) = self.lookup(name) {
                    Some(b)
                } else {
                    self.error(format!("`{name}` is not defined here"), *span);
                    None
                }
            }
            Expr::Unary {
                op: UnOp::Neg,
                expr,
                span,
            } => {
                let inner = self.expr_in(expr, expected)?;
                if inner.num == NumType::Bool {
                    self.error("cannot negate a boolean; use `not`", *span);
                    return None;
                }
                let ty = Ty {
                    num: inner.num,
                    dim: inner.unit.dim,
                };
                Some(Bound {
                    value: self.emit(
                        ty,
                        InstrKind::Un {
                            op: Unop::Neg,
                            a: inner.value,
                        },
                    ),
                    num: inner.num,
                    unit: inner.unit,
                })
            }
            Expr::Unary {
                op: UnOp::Not,
                expr,
                span,
            } => {
                let inner = self.expr(expr)?;
                if inner.num != NumType::Bool {
                    self.error("`not` needs a boolean argument", *span);
                    return None;
                }
                Some(Bound {
                    value: self.emit(
                        Ty::boolean(),
                        InstrKind::Un {
                            op: Unop::Not,
                            a: inner.value,
                        },
                    ),
                    num: NumType::Bool,
                    unit: Unit::dimensionless(),
                })
            }
            Expr::Binary { op, lhs, rhs, span } => self.binary(*op, lhs, rhs, *span, expected),
            Expr::Compare {
                cmp,
                lhs,
                rhs,
                span,
            } => self.compare(*cmp, lhs, rhs, *span),
            Expr::Call {
                func, args, span, ..
            } => self.call(func, args, *span),
        }
    }

    pub(super) fn binary(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        expected: Option<Unit>,
    ) -> Option<Bound> {
        if matches!(op, BinOp::And | BinOp::Or) {
            let l = self.expr(lhs)?;
            let r = self.expr(rhs)?;
            if l.num != NumType::Bool || r.num != NumType::Bool {
                self.error(format!("`{}` needs boolean operands", op_name(op)), span);
                return None;
            }
            let irop = if op == BinOp::And {
                Binop::And
            } else {
                Binop::Or
            };
            return Some(Bound {
                value: self.emit(
                    Ty::boolean(),
                    InstrKind::Bin {
                        op: irop,
                        a: l.value,
                        b: r.value,
                    },
                ),
                num: NumType::Bool,
                unit: Unit::dimensionless(),
            });
        }

        // The declared unit only travels down an additive chain. Pushing it into the operands of
        // `*`, `/` or `^` would make `2 * velocity` a number of seconds whenever the result is
        // annotated as seconds, and the arithmetic would then be wrong in a way the reader cannot
        // see: `2 s * m/s` is `m*s`, not `m/s`.
        let inherit = matches!(op, BinOp::Add | BinOp::Sub | BinOp::Rem);
        let (mut l, mut r) = if op == BinOp::Pow {
            (
                self.expr_in(lhs, if inherit { expected } else { None })?,
                self.expr(rhs)?,
            )
        } else {
            let left = if inherit { expected } else { None };
            let right = if inherit { expected } else { None };
            (self.expr_in(lhs, left)?, self.expr_in(rhs, right)?)
        };
        if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Rem) {
            adopt_units(lhs, &mut l, rhs, &mut r);
        }

        let unit = match op {
            BinOp::Add | BinOp::Sub | BinOp::Rem => {
                self.compare_units(
                    l.unit,
                    r.unit,
                    span,
                    &format!("the two sides of `{}`", op_name(op)),
                );
                if l.unit.dim != r.unit.dim && !l.unit.dim.is_unknown() && !r.unit.dim.is_unknown()
                {
                    return None;
                }
                l.unit
            }
            BinOp::Mul => l.unit.mul(&r.unit),
            BinOp::Div => l.unit.div(&r.unit),
            BinOp::Pow => {
                if let Some(k) = int_value(&r) {
                    l.unit.pow(k)
                } else {
                    self.warning(
                    format!(
                        "raising {} to a power that is not a literal integer leaves the unit unknown",
                        l.unit.describe()
                    ),
                    span,
                );
                    Unit {
                        dim: aporia_ir::Dimension::unknown(),
                        scale: 1.0,
                        integral: false,
                    }
                }
            }
            BinOp::And | BinOp::Or => unreachable!("handled above"),
        };

        let irop = match op {
            BinOp::Add => Binop::Add,
            BinOp::Sub => Binop::Sub,
            BinOp::Mul => Binop::Mul,
            BinOp::Div => Binop::Div,
            BinOp::Rem => Binop::Rem,
            BinOp::Pow => Binop::Pow,
            BinOp::And | BinOp::Or => unreachable!("handled above"),
        };
        let (a, b, num) = self.widen(op, l, r, span);
        a?;
        Some(Bound {
            value: self.emit(
                Ty { num, dim: unit.dim },
                InstrKind::Bin {
                    op: irop,
                    a: a?,
                    b: b?,
                },
            ),
            num,
            unit,
        })
    }

    /// Arithmetic keeps one representation: `/` is always floating, an integer meeting a float
    /// widens to float, and narrowing is refused rather than performed silently.
    pub(super) fn widen(
        &mut self,
        op: BinOp,
        l: Bound,
        r: Bound,
        span: Span,
    ) -> (Option<Operand>, Option<Operand>, NumType) {
        if l.num == NumType::Bool || r.num == NumType::Bool {
            self.error(
                format!("`{}` cannot be applied to a boolean", op_name(op)),
                span,
            );
            return (None, None, l.num);
        }
        let target = if op == BinOp::Div {
            NumType::F64
        } else if l.num == r.num {
            l.num
        } else {
            NumType::F64
        };
        let a = self.widen_one(l, target, op, span);
        let b = self.widen_one(r, target, op, span);
        (a, b, target)
    }

    /// Bring one operand to the agreed representation. Widening an integer to a float is fine;
    /// narrowing is refused, because a silent truncation inside a scientific model is exactly the
    /// kind of thing APORIA is meant to be suspicious about.
    pub(super) fn widen_one(
        &mut self,
        v: Bound,
        target: NumType,
        op: BinOp,
        span: Span,
    ) -> Option<Operand> {
        if v.num == target {
            return Some(v.value);
        }
        if target == NumType::I64 {
            self.error(
                format!("this {} needs whole numbers on both sides", op_name(op)),
                span,
            );
            return None;
        }
        Some(self.emit(
            Ty {
                num: target,
                dim: v.unit.dim,
            },
            InstrKind::Un {
                op: Unop::Cast(target),
                a: v.value,
            },
        ))
    }

    pub(super) fn compare(
        &mut self,
        cmp: CmpSyntax,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
    ) -> Option<Bound> {
        let mut l = self.expr(lhs)?;
        let mut r = self.expr(rhs)?;
        adopt_units(lhs, &mut l, rhs, &mut r);
        self.compare_units(l.unit, r.unit, span, "the two sides of a comparison");
        if (l.num == NumType::Bool || r.num == NumType::Bool)
            && !matches!(cmp, CmpSyntax::Eq | CmpSyntax::Ne)
        {
            self.error("ordering a boolean is meaningless", span);
            return None;
        }
        if cmp == CmpSyntax::Approx {
            // `a ~ b` becomes `abs(a-b) <= tol*max(abs(b),1)` in the IR, which is what the runtime
            // measures and what a report can re-check.
            let diff_unit = l.unit;
            let sub = self.emit(
                Ty {
                    num: NumType::F64,
                    dim: diff_unit.dim,
                },
                InstrKind::Bin {
                    op: Binop::Sub,
                    a: l.value,
                    b: r.value,
                },
            );
            let abs = self.emit(
                Ty {
                    num: NumType::F64,
                    dim: diff_unit.dim,
                },
                InstrKind::Un {
                    op: Unop::Abs,
                    a: sub,
                },
            );
            let scale = self.emit(
                Ty {
                    num: NumType::F64,
                    dim: diff_unit.dim,
                },
                InstrKind::Bin {
                    op: Binop::Mul,
                    a: Operand::Lit(Lit::F64(CmpSyntax::DEFAULT_APPROX_TOLERANCE)),
                    b: r.value,
                },
            );
            return Some(Bound {
                value: self.emit(
                    Ty::boolean(),
                    InstrKind::Bin {
                        op: Binop::Le,
                        a: abs,
                        b: scale,
                    },
                ),
                num: NumType::Bool,
                unit: Unit::dimensionless(),
            });
        }
        let op = match cmp {
            CmpSyntax::Lt => Binop::Lt,
            CmpSyntax::Le => Binop::Le,
            CmpSyntax::Gt => Binop::Gt,
            CmpSyntax::Ge => Binop::Ge,
            CmpSyntax::Eq => Binop::Eq,
            CmpSyntax::Ne => Binop::Ne,
            CmpSyntax::Approx => unreachable!("handled above"),
        };
        Some(Bound {
            value: self.emit(
                Ty::boolean(),
                InstrKind::Bin {
                    op,
                    a: l.value,
                    b: r.value,
                },
            ),
            num: NumType::Bool,
            unit: Unit::dimensionless(),
        })
    }
}
