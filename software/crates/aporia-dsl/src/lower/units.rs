//! Unit annotations: resolving them and comparing what two sides carry.

use super::util::{int_literal, op_name};
use super::{Binder, Bound};
use crate::ast::{BinOp, Expr, LitValue};
use crate::span::{Diagnostic, Span};
use crate::units::Unit;
use aporia_ir::{Binop, InstrKind, Lit, NumType, Operand, Ty, Unop};

impl Binder {
    /// The unit behind a number. The name next to the number can only be a unit; in `2 m/s` the `s` could
    /// also be a quantity of the model with that name, and then the line means two things.
    pub(super) fn unit_of_a_number(&mut self, unit: &Expr) -> Option<Unit> {
        let mut first = unit;
        let mut pending = Vec::new();
        while let Expr::Binary { lhs, rhs, .. } = first {
            pending.push(&**rhs);
            first = lhs;
        }
        while let Some(e) = pending.pop() {
            match e {
                Expr::Ident { name, span } if self.scope.contains_key(name) => {
                    self.diag.push(
                        Diagnostic::error(
                            format!("`{name}` is a unit here, and it is a quantity of this model"),
                            *span,
                        )
                        .with_help(format!(
                            "for the quantity put spaces around the operator, `/ {name}`; for the \
                             unit give the quantity another name"
                        )),
                    );
                    return None;
                }
                Expr::Binary { lhs, rhs, .. } => pending.extend([&**lhs, &**rhs]),
                _ => {}
            }
        }
        self.resolve_unit(unit).ok()
    }

    /// The same quantity counted in `to`. The dimensions have to agree already.
    pub(super) fn convert(&mut self, from: Bound, to: Unit) -> Bound {
        let (up, down) = from.unit.factors_to(&to);
        let mut value = from.value;
        for (op, factor) in [(Binop::Mul, up), (Binop::Div, down)] {
            if factor.to_bits() == 1f64.to_bits() {
                continue;
            }
            if from.num == NumType::I64 && value == from.value {
                value = self.emit(
                    Ty::float(to.dim),
                    InstrKind::Un {
                        op: Unop::Cast(NumType::F64),
                        a: value,
                    },
                );
            }
            value = self.emit(
                Ty::float(to.dim),
                InstrKind::Bin {
                    op,
                    a: value,
                    b: Operand::Lit(Lit::F64(factor)),
                },
            );
        }
        let num = if value == from.value {
            from.num
        } else {
            NumType::F64
        };
        Bound {
            value,
            num,
            unit: to,
        }
    }

    /// `expression to unit`
    pub(super) fn conversion(&mut self, e: &Expr) -> Option<Bound> {
        let Expr::Convert {
            id,
            expr,
            unit,
            span,
        } = e
        else {
            return None;
        };
        let to = self.resolve_unit(unit).ok()?;
        let from = self.expr(expr)?;
        if from.unit.dim != to.dim {
            let (a, b) = (from.unit.describe(), to.describe());
            self.error(format!("{a} cannot be converted to {b}"), *span);
            return None;
        }
        self.written
            .conversions
            .insert(*id, from.unit.factors_to(&to));
        Some(self.convert(from, to))
    }

    /// Resolve a unit annotation. `None` annotation is `None`; a bad one records the error.
    /// `at` is where the enclosing declaration starts; a bad unit reports at the unit expression
    /// itself, which is the part the author needs to see.
    pub(super) fn unit_expr(&mut self, expr: Option<&Expr>, _at: Span) -> Option<Unit> {
        expr.and_then(|e| self.resolve_unit(e).ok())
    }

    pub(super) fn resolve_unit(&mut self, e: &Expr) -> Result<Unit, ()> {
        match e {
            Expr::Lit { value, .. } => match value {
                LitValue::Number { value, .. } => {
                    Ok(Unit::scaled(aporia_ir::Dimension::dimensionless(), *value))
                }
                LitValue::Bool(_) => {
                    self.error("a unit cannot be a boolean", e.span());
                    Err(())
                }
            },
            Expr::Ident { name, span } => {
                if let Some(u) = crate::units::lookup(name) {
                    return Ok(u);
                }
                if let Some(why) = crate::units::rejection(name) {
                    self.diag.push(
                        Diagnostic::error(format!("`{name}` cannot be used as a unit"), *span)
                            .with_label(*span, why),
                    );
                    return Err(());
                }
                let mut found =
                    Diagnostic::error(format!("`{name}` is not a unit APORIA knows"), *span);
                found.help = super::nearest(name, crate::units::names())
                    .map(|near| format!("did you mean `{near}`?"));
                self.diag.push(found);
                Err(())
            }
            Expr::Binary { .. } => {
                // A chain such as `m * m * m * ...` is walked from the leaf up, one operator per
                // loop turn, so its length is not its stack depth.
                let mut spine: Vec<&Expr> = Vec::new();
                let mut at = e;
                while let Expr::Binary { lhs, .. } = at {
                    spine.push(at);
                    at = lhs;
                }
                let mut l = self.resolve_unit(at)?;
                for node in spine.into_iter().rev() {
                    let Expr::Binary { op, rhs, .. } = node else {
                        unreachable!("the spine holds only binary nodes")
                    };
                    let r = self.resolve_unit(rhs)?;
                    l = match op {
                        BinOp::Mul => l.mul(&r),
                        BinOp::Div => l.div(&r),
                        BinOp::Pow => {
                            if let Some(k) = int_literal(rhs) {
                                l.pow(k)
                            } else {
                                self.error("a unit exponent has to be a whole number", rhs.span());
                                return Err(());
                            }
                        }
                        other => {
                            self.error(
                                format!(
                                    "`{}` cannot appear in a unit; units are products and powers",
                                    op_name(*other)
                                ),
                                node.span(),
                            );
                            return Err(());
                        }
                    };
                }
                Ok(l)
            }
            Expr::Call { func, args, .. } if func == "sqrt" && args.len() == 1 => {
                let u = self.resolve_unit(&args[0])?;
                if let Some(root) = u.root(2) {
                    Ok(root)
                } else {
                    self.error(
                        format!("the unit {} has no square root", u.describe()),
                        e.span(),
                    );
                    Err(())
                }
            }
            other => {
                self.error(
                    "a unit is built from symbols, `*`, `/` and whole-number powers",
                    other.span(),
                );
                Err(())
            }
        }
    }

    /// See the module documentation for why both are errors.
    pub(super) fn compare_units(&mut self, a: Unit, b: Unit, span: Span, where_: &str) {
        if a.dim.is_unknown() || b.dim.is_unknown() {
            return;
        }
        let mix = if where_.starts_with("the two") {
            "mix"
        } else {
            "mixes"
        };
        if a.dim != b.dim {
            self.error(
                format!("{where_} {mix} {} and {}", a.describe(), b.describe()),
                span,
            );
            return;
        }
        if !a.same_scale_as(&b) {
            let factor = a.scale.max(b.scale) / a.scale.min(b.scale);
            let message = format!(
                "{where_} {mix} {} and {}, a factor of {factor}",
                a.describe(),
                b.describe(),
            );
            // Where one of the two was declared, it is the first. Otherwise the plainer one is offered.
            let plainer = where_.starts_with("the two") && b.scale.ln().abs() < a.scale.ln().abs();
            let to = if plainer { b } else { a };
            let found = if self.mixed_scales_allowed {
                Diagnostic::warning(message, span)
            } else {
                Diagnostic::error(message, span)
            };
            self.diag.push(found.with_help(format!(
                "convert what is not in it, `(... to {})`",
                to.describe()
            )));
        }
    }
}
