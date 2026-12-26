//! Small helpers over the syntax and over bound values.

use super::{Binder, Bound};
use crate::ast::{BinOp, CmpSyntax, Expr, LitValue, RequireStmt, UnOp};
use crate::builtins;
use crate::units::Unit;
use aporia_ir::{Lit, NumType, Operand};
use std::collections::HashMap;

/// Is this expression written as a number, possibly with a sign in front of it? The question has to
/// be asked of the syntax: `-2` lowers to an instruction, so by the time a `Bound` exists there is
/// no way to tell it apart from a negated measurement.
fn plain_number(scope: &HashMap<String, Bound>, e: &Expr) -> bool {
    match e {
        Expr::Lit {
            value: LitValue::Number { .. },
            ..
        } => true,
        // `pi` and `e` are written as names but carry no unit, so they adopt one the same way, unless
        // the model declares something of that name.
        Expr::Ident { name, .. } => {
            !scope.contains_key(name) && builtins::named_constant(name).is_some()
        }
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => plain_number(scope, expr),
        _ => false,
    }
}

impl Binder {
    /// Give a plain literal the unit of the quantity it met, so the comparison afterwards means
    /// something. Only one side may adopt: two literals are both pure numbers and nothing changes.
    pub(super) fn adopt_units(&self, a: &Expr, left: &mut Bound, b: &Expr, right: &mut Bound) {
        let a_plain = plain_number(&self.scope, a);
        let b_plain = plain_number(&self.scope, b);
        if a_plain && !b_plain && !right.unit.dim.is_unknown() && !right.unit.is_dimensionless() {
            left.unit = right.unit;
        } else if b_plain
            && !a_plain
            && !left.unit.dim.is_unknown()
            && !left.unit.is_dimensionless()
        {
            right.unit = left.unit;
        }
    }
}

pub(super) fn literal(value: LitValue) -> Bound {
    match value {
        LitValue::Number { value, int } => Bound {
            value: Operand::Lit(if int {
                Lit::I64(value as i64)
            } else {
                Lit::F64(value)
            }),
            num: if int { NumType::I64 } else { NumType::F64 },
            unit: Unit::dimensionless(),
        },
        LitValue::Bool(b) => Bound {
            value: Operand::Lit(Lit::Bool(b)),
            num: NumType::Bool,
            unit: Unit::dimensionless(),
        },
    }
}

pub(super) fn op_name(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
        BinOp::Pow => "^",
        BinOp::And => "and",
        BinOp::Or => "or",
    }
}

pub(super) fn int_literal(e: &Expr) -> Option<i32> {
    match e {
        Expr::Lit {
            value: LitValue::Number { value, int: true },
            ..
        } => Some(*value as i32),
        _ => None,
    }
}

/// An exponent only preserves dimensions when it is an integer known before execution.
pub(super) fn int_value(b: &Bound) -> Option<i32> {
    if b.num != NumType::I64 || !b.unit.is_dimensionless() {
        return None;
    }
    match b.value {
        Operand::Lit(Lit::I64(k)) => i32::try_from(k).ok(),
        _ => None,
    }
}

/// A short, readable summary of the expression a requirement is about, used as its name.
fn summary(e: &Expr) -> String {
    match e {
        Expr::Compare { cmp, lhs, rhs, .. } => {
            format!("{} {} {}", name_of(lhs), cmp_symbol(*cmp), name_of(rhs))
        }
        Expr::Call { func, args, .. } => {
            format!(
                "{func}({})",
                args.iter().map(name_of).collect::<Vec<_>>().join(", ")
            )
        }
        other => name_of(other),
    }
}

pub(super) fn name_of(e: &Expr) -> String {
    match e {
        Expr::Ident { name, .. } => name.clone(),
        Expr::Lit { value, .. } => match value {
            LitValue::Number { value, .. } => format!("{value}"),
            LitValue::Bool(b) => format!("{b}"),
        },
        Expr::Binary { .. } => {
            // The left edge is walked as a loop: a long chain is as deep as it is long.
            let mut spine: Vec<(BinOp, &Expr)> = Vec::new();
            let mut at = e;
            while let Expr::Binary { op, lhs, rhs, .. } = at {
                spine.push((*op, rhs));
                at = lhs;
            }
            let mut name = name_of(at);
            for (op, rhs) in spine.into_iter().rev() {
                name.push_str(op_name(op));
                name.push_str(&name_of(rhs));
            }
            name
        }
        Expr::Unary { op, expr, .. } => {
            format!(
                "{}{}",
                if *op == UnOp::Neg { "-" } else { "not " },
                name_of(expr)
            )
        }
        Expr::Call { func, args, .. } => {
            format!(
                "{func}({})",
                args.iter().map(name_of).collect::<Vec<_>>().join(",")
            )
        }
        Expr::Compare { .. } => "comparison".to_string(),
    }
}

fn cmp_symbol(c: CmpSyntax) -> &'static str {
    match c {
        CmpSyntax::Lt => "<",
        CmpSyntax::Le => "<=",
        CmpSyntax::Gt => ">",
        CmpSyntax::Ge => ">=",
        CmpSyntax::Eq => "==",
        CmpSyntax::Ne => "!=",
        CmpSyntax::Approx => "~",
    }
}

/// `not (a > b)` is nearly always meant as `a <= b`, so the error can offer it.
pub(super) fn suggest_negation(e: &Expr) -> String {
    if let Expr::Compare { cmp, lhs, rhs, .. } = e {
        let flipped = match cmp {
            CmpSyntax::Lt => ">=",
            CmpSyntax::Le => ">",
            CmpSyntax::Gt => "<=",
            CmpSyntax::Ge => "<",
            CmpSyntax::Eq => "!=",
            CmpSyntax::Ne => "==",
            CmpSyntax::Approx => "~",
        };
        return format!("{} {flipped} {}", name_of(lhs), name_of(rhs));
    }
    "the opposite comparison".to_string()
}

/// Requirements are named from the source when a document string gives one, and from the rule
/// itself otherwise, so a report reads as the model rather than as an index.
pub(super) fn require_name(r: &RequireStmt, value: &Expr) -> String {
    match &r.doc {
        Some(d) => d.clone(),
        None => summary(value),
    }
}
