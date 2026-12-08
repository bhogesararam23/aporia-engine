//! Constant folding.

use super::Binder;
use crate::ast::{BinOp, Expr, LitValue, UnOp};
use crate::builtins;

impl Binder {
    pub(super) fn constant(&mut self, e: &Expr, what: &str) -> Option<f64> {
        fold(self, e, what)
    }
}

/// Fold a constant expression used in a domain bound, a tolerance or an exponent.
pub(super) fn fold(b: &mut Binder, e: &Expr, what: &str) -> Option<f64> {
    match e {
        Expr::Lit { value, .. } => match value {
            LitValue::Number { value, .. } => Some(*value),
            LitValue::Bool(_) => {
                b.error(
                    format!("a boolean is not a number, and {what} has to be one"),
                    e.span(),
                );
                None
            }
        },
        Expr::Ident { name, span } => {
            if let Some(v) = builtins::named_constant(name) {
                return Some(v);
            }
            b.error(
                format!(
                    "`{name}` is not a constant, so {what} cannot be worked out at compile time"
                ),
                *span,
            );
            None
        }
        Expr::Unary { op, expr, .. } => {
            let v = fold(b, expr, what)?;
            match op {
                UnOp::Neg => Some(-v),
                UnOp::Not => {
                    b.error(format!("`{what}` cannot be a boolean"), e.span());
                    None
                }
            }
        }
        Expr::Binary { op, lhs, rhs, .. } => {
            if matches!(op, BinOp::And | BinOp::Or) {
                b.error(format!("{what} cannot be a boolean expression"), e.span());
                return None;
            }
            let a = fold(b, lhs, what)?;
            let c = fold(b, rhs, what)?;
            Some(match op {
                BinOp::Add => a + c,
                BinOp::Sub => a - c,
                BinOp::Mul => a * c,
                BinOp::Div => a / c,
                BinOp::Rem => a.rem_euclid(c),
                BinOp::Pow => a.powf(c),
                BinOp::And | BinOp::Or => unreachable!("handled above"),
            })
        }
        Expr::Call { func, args, .. } => {
            let mut vals = Vec::with_capacity(args.len());
            for a in args {
                vals.push(fold(b, a, what)?);
            }
            let v = |i: usize| vals[i];
            Some(match func.as_str() {
                "abs" => v(0).abs(),
                "sqrt" => v(0).sqrt(),
                "cbrt" => v(0).cbrt(),
                "exp" => v(0).exp(),
                "ln" => v(0).ln(),
                "log2" => v(0).log2(),
                "log10" => v(0).log10(),
                "sin" => v(0).sin(),
                "cos" => v(0).cos(),
                "tan" => v(0).tan(),
                "floor" => v(0).floor(),
                "ceil" => v(0).ceil(),
                "round" => v(0).round(),
                "trunc" => v(0).trunc(),
                "min" => v(0).min(v(1)),
                "max" => v(0).max(v(1)),
                "pow" => v(0).powf(v(1)),
                other => {
                    b.error(format!("`{other}` cannot be folded into {what}"), e.span());
                    return None;
                }
            })
        }
        Expr::Compare { .. } => {
            b.error(format!("{what} cannot be a comparison"), e.span());
            None
        }
    }
}
