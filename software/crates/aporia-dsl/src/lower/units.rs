//! Unit annotations: resolving them and comparing what two sides carry.

use super::Binder;
use super::util::{int_literal, op_name};
use crate::ast::{BinOp, Expr, LitValue};
use crate::span::{Diagnostic, Span};
use crate::units::Unit;

impl Binder {
    /// Resolve a unit annotation. `None` annotation is `None`; a bad one records the error.
    /// `at` is where the enclosing declaration starts; a bad unit reports at the unit expression
    /// itself, which is the part the author needs to see.
    pub(super) fn unit_expr(&mut self, expr: Option<&Expr>, _at: Span) -> Option<Unit> {
        expr.and_then(|e| self.resolve_unit(e).ok())
    }

    pub(super) fn resolve_unit(&mut self, e: &Expr) -> Result<Unit, ()> {
        match e {
            Expr::Lit { value, .. } => match value {
                LitValue::Number { value, .. } => Ok(Unit {
                    dim: aporia_ir::Dimension::dimensionless(),
                    scale: *value,
                    integral: false,
                }),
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
                self.error(format!("`{name}` is not a unit APORIA knows"), *span);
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
                if let Some(dim) = u.dim.sqrt() {
                    Ok(Unit {
                        dim,
                        scale: u.scale.sqrt(),
                        integral: false,
                    })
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

    /// See the module documentation for why dimensions are errors and scales are warnings.
    pub(super) fn compare_units(&mut self, a: Unit, b: Unit, span: Span, where_: &str) {
        if a.dim.is_unknown() || b.dim.is_unknown() {
            return;
        }
        if a.dim != b.dim {
            self.error(
                format!("{where_} mixes {} and {}", a.describe(), b.describe()),
                span,
            );
            return;
        }
        if !a.same_scale_as(&b) {
            self.diag.push(
                Diagnostic::warning(
                    format!(
                        "{where_} mixes {} and {}, a factor of {}",
                        a.describe(),
                        b.describe(),
                        a.scale / b.scale
                    ),
                    span,
                )
                .with_help(
                    "a deliberate conversion is fine; this is here so an accidental one is visible",
                ),
            );
        }
    }
}
