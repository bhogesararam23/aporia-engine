//! Expressions: operators, widening and comparison.

use super::fold::Known;
use super::util::{int_value, literal, op_name};
use super::{Binder, Bound};
use crate::ast::{BinOp, CmpSyntax, Expr, LitValue, UnOp};
use crate::span::{Label, Span};
use crate::units::Unit;
use aporia_ir::{Binop, Builtin, InstrKind, Lit, NumType, Operand, Ty, Unop};

impl Binder {
    pub(super) fn expr(&mut self, e: &Expr) -> Option<Bound> {
        self.expr_in(e, None)
    }

    /// `expected` lets a bare literal adopt the unit of the quantity it is being bound to, which is
    /// what makes `state x : m = 1.0` mean a metre and not one of nothing.
    pub(super) fn expr_in(&mut self, e: &Expr, expected: Option<Unit>) -> Option<Bound> {
        self.here = e.span();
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
                    self.unknown_name(name, *span);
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
            Expr::Binary { .. } => self.binary_chain(e, expected),
            Expr::Compare {
                cmp,
                lhs,
                rhs,
                span,
            } => self.compare(*cmp, lhs, rhs, *span),
            Expr::Call {
                func, args, span, ..
            } => self.call(func, args, *span),
            Expr::Quantity {
                id, value, unit, ..
            } => self.quantity(*id, *value, unit, expected),
            Expr::Convert { .. } => self.conversion(e),
            Expr::If {
                condition,
                then,
                other,
                span,
            } => self.cases([condition, then, other], *span, expected),
            Expr::In { .. } | Expr::Inlined { .. } | Expr::Series { .. } => {
                self.put_in_place(e, expected)
            }
            // [`crate::shapes`] writes these out. One that is left stands where a single number has to.
            Expr::Array { span, .. } | Expr::Index { span, .. } | Expr::Shaped { span, .. } => {
                self.error("a single number is needed here, and not a list", *span);
                None
            }
        }
    }

    /// `5 km`. Where a unit is declared, the number is worked out in it here and now.
    fn quantity(
        &mut self,
        id: u32,
        value: f64,
        unit: &Expr,
        expected: Option<Unit>,
    ) -> Option<Bound> {
        let own = self.unit_of_a_number(unit)?;
        let known = Known {
            value,
            whole: false,
            unit: Some(own),
        };
        let unit = expected.filter(|u| u.dim == own.dim).unwrap_or(own);
        self.written.numbers.insert(id, known.number_in(&unit));
        Some(known.bound(unit))
    }

    /// `if condition then a else b`
    fn cases(&mut self, parts: [&Expr; 3], span: Span, expected: Option<Unit>) -> Option<Bound> {
        let [condition, then, other] = parts;
        let truth = self.expr(condition)?;
        if truth.num != NumType::Bool {
            self.error("`if` needs a condition, such as `x > 0`", condition.span());
            return None;
        }
        let mut a = self.expr_in(then, expected)?;
        let mut b = self.expr_in(other, expected)?;
        if (a.num == NumType::Bool) != (b.num == NumType::Bool) {
            self.error("one side is true or false, and the other a number", span);
            return None;
        }
        self.adopt_units(then, &mut a, other, &mut b);
        self.compare_units(a.unit, b.unit, span, "the two cases");
        if a.unit.dim != b.unit.dim {
            return None;
        }
        let (x, y, num) = if a.num == b.num {
            (a.value, b.value, a.num)
        } else {
            let (x, y, num) = self.widen(BinOp::Mul, a, b, span);
            (x?, y?, num)
        };
        let mut unit = a.unit;
        unit.integral &= b.unit.integral;
        let args = vec![truth.value, x, y];
        let kind = InstrKind::Call {
            builtin: Builtin::Select,
            args,
        };
        Some(Bound {
            value: self.emit(Ty { num, dim: unit.dim }, kind),
            num,
            unit,
        })
    }

    /// What [`crate::expand`] put in the place of a call.
    fn put_in_place(&mut self, e: &Expr, expected: Option<Unit>) -> Option<Bound> {
        match e {
            Expr::In {
                expr,
                unit,
                what,
                span,
            } => {
                let unit = self.resolve_unit(unit).ok()?;
                let value = self.expr_in(expr, Some(unit))?;
                self.compare_units(unit, value.unit, *span, what);
                (unit.dim == value.unit.dim || value.unit.dim.is_unknown()).then_some(value)
            }
            Expr::Inlined { expr, name, span } => {
                let before = self.diag.items.len();
                let value = self.expr_in(expr, expected);
                for found in &mut self.diag.items[before..] {
                    if !found.labels.iter().any(|l| l.span == *span) {
                        found.labels.push(Label {
                            span: *span,
                            message: format!("in this call of `{name}`"),
                        });
                    }
                }
                value
            }
            other => {
                self.error("a sum cannot stand here", other.span());
                None
            }
        }
    }

    /// A left-associative chain (`a + b + c + ...`) is a tree as deep as it is long, so it is walked
    /// down its left edge and lowered from the leaf up rather than by one call per operator: a model
    /// with several hundred terms must not need several hundred stack frames, and the order the
    /// operands are lowered in, and so the order of the emitted instructions, is the one a recursive
    /// walk would have produced (leaf, then each right operand from the bottom of the chain up).
    fn binary_chain(&mut self, e: &Expr, expected: Option<Unit>) -> Option<Bound> {
        let mut spine: Vec<(&Expr, Option<Unit>)> = Vec::new();
        let mut at = e;
        let mut want = expected;
        while let Expr::Binary { op, lhs, .. } = at {
            spine.push((at, want));
            // The declared unit only travels down an additive chain (see `binary_step`).
            if !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Rem) {
                want = None;
            }
            at = lhs;
        }
        let mut acc = self.expr_in(at, want)?;
        for (node, node_expected) in spine.into_iter().rev() {
            let Expr::Binary { op, lhs, rhs, span } = node else {
                unreachable!("the spine holds only binary nodes")
            };
            acc = self.binary_step(*op, lhs, acc, rhs, *span, node_expected)?;
        }
        Some(acc)
    }

    /// One operator, with its left operand already lowered (`left`, which is what `lhs` lowered to).
    fn binary_step(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        left: Bound,
        rhs: &Expr,
        span: Span,
        expected: Option<Unit>,
    ) -> Option<Bound> {
        if matches!(op, BinOp::And | BinOp::Or) {
            let l = left;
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
            (left, self.expr(rhs)?)
        } else {
            let right = if inherit { expected } else { None };
            (left, self.expr_in(rhs, right)?)
        };
        if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Rem) {
            self.adopt_units(lhs, &mut l, rhs, &mut r);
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
                } else if l.unit.is_dimensionless() && l.unit.same_scale_as(&Unit::dimensionless())
                {
                    // A pure number to any power is a pure number.
                    Unit::dimensionless()
                } else {
                    self.warning(
                    format!(
                        "raising {} to a power that is not a literal integer leaves the unit unknown",
                        l.unit.describe()
                    ),
                    span,
                );
                    Unit::unknown()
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
        self.here = span;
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
        // A power stays whole only when it is certain to be: `2 ^ n` is a half for n = -1.
        let whole_power = int_value(&r).is_some_and(|k| k >= 0);
        let target = if op == BinOp::Div || (op == BinOp::Pow && !whole_power) {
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
        if target == NumType::F64
            && v.num == NumType::I64
            && let Some(real) = self.large_power(v)
        {
            return Some(real.value);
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

    /// `2^65` next to a real number. As a whole number it would overflow before it is made a real one, so it is
    /// calculated as a real one from the start.
    fn large_power(&mut self, b: Bound) -> Option<Bound> {
        const LARGEST_WHOLE: f64 = 9_007_199_254_740_992.0;
        let Operand::Node(id) = b.value else {
            return None;
        };
        let InstrKind::Bin {
            op: Binop::Pow,
            a: Operand::Lit(Lit::I64(base)),
            b: Operand::Lit(Lit::I64(exponent)),
        } = self.m.instrs[id as usize].kind
        else {
            return None;
        };
        let (base, exponent) = (base as f64, exponent as f64);
        let last = self.m.blocks[self.block as usize].instrs.last() == Some(&id);
        if base.powf(exponent).abs() <= LARGEST_WHOLE
            || !last
            || id as usize + 1 != self.m.instrs.len()
        {
            return None;
        }
        self.m.blocks[self.block as usize].instrs.pop();
        self.m.instrs.pop();
        self.places.pop();
        let kind = InstrKind::Bin {
            op: Binop::Pow,
            a: Operand::Lit(Lit::F64(base)),
            b: Operand::Lit(Lit::F64(exponent)),
        };
        Some(Bound {
            value: self.emit(Ty::float(b.unit.dim), kind),
            num: NumType::F64,
            ..b
        })
    }

    /// The same number, held as a real one. A whole number in the text is simply written that way.
    pub(super) fn as_a_real(&mut self, b: Bound) -> Bound {
        if b.num != NumType::I64 {
            return b;
        }
        if let Some(real) = self.large_power(b) {
            return real;
        }
        let value = match b.value {
            Operand::Lit(Lit::I64(v)) => Operand::Lit(Lit::F64(v as f64)),
            a => {
                let op = Unop::Cast(NumType::F64);
                self.emit(Ty::float(b.unit.dim), InstrKind::Un { op, a })
            }
        };
        Bound {
            value,
            num: NumType::F64,
            ..b
        }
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
        self.adopt_units(lhs, &mut l, rhs, &mut r);
        self.compare_units(l.unit, r.unit, span, "the two sides of a comparison");
        if (l.num == NumType::Bool || r.num == NumType::Bool)
            && !matches!(cmp, CmpSyntax::Eq | CmpSyntax::Ne)
        {
            self.error("ordering a boolean is meaningless", span);
            return None;
        }
        if l.num != r.num && l.num != NumType::Bool && r.num != NumType::Bool {
            l = self.as_a_real(l);
            r = self.as_a_real(r);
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
