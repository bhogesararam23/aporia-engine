//! Small helpers over the syntax and over bound values.

use super::fold::Known;
use super::{Binder, Bound};
use crate::ast::{BinOp, CmpSyntax, Expr, LitValue, RequireStmt, UnOp};
use crate::builtins;
use crate::clauses::Atom;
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
    /// The number with the unit `id`, counted in another unit.
    fn counted_in(&mut self, id: u32, b: &Bound, unit: Unit) -> Bound {
        let Operand::Lit(lit) = b.value else {
            return *b;
        };
        let known = Known {
            value: lit.as_f64().unwrap_or(f64::NAN),
            whole: false,
            unit: Some(b.unit),
        };
        self.written.numbers.insert(id, known.number_in(&unit));
        known.bound(unit)
    }

    /// Give a plain literal the unit of the quantity it met, so the comparison afterwards means
    /// something. Only one side may adopt: two literals are both pure numbers and nothing changes.
    pub(super) fn adopt_units(&mut self, a: &Expr, left: &mut Bound, b: &Expr, right: &mut Bound) {
        // `distance <= 5 km` with a distance in metres: a number with a unit is counted in the unit of
        // the quantity it meets, which is exact up to one rounding of a constant.
        if left.unit.dim == right.unit.dim && !left.unit.same_scale_as(&right.unit) {
            if let Expr::Quantity { id, .. } = b {
                *right = self.counted_in(*id, right, left.unit);
            } else if let Expr::Quantity { id, .. } = a {
                *left = self.counted_in(*id, left, right.unit);
            }
        }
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

/// How strongly an operator holds its two sides together.
fn binds(op: BinOp) -> u8 {
    match op {
        BinOp::Or => 1,
        BinOp::And => 2,
        BinOp::Add | BinOp::Sub => 4,
        BinOp::Mul | BinOp::Div | BinOp::Rem => 5,
        BinOp::Pow => 7,
    }
}

/// The same for the outermost operator of an expression, as `name_of` writes it.
fn strength(e: &Expr) -> u8 {
    match e {
        Expr::Binary { op, .. } => binds(*op),
        Expr::Compare { .. } => 3,
        // Between a product and a power: `-a*b` needs no brackets, and `(-a)^2` does.
        Expr::Unary { .. } | Expr::Quantity { .. } => 6,
        Expr::Lit {
            value: LitValue::Number { value, .. },
            ..
        } if *value < 0.0 => 6,
        Expr::In { expr, .. } => strength(expr),
        _ => 9,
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
            let mut before = strength(at);
            for (op, rhs) in spine.into_iter().rev() {
                let own = binds(op);
                // `(a^b)^c` and `(-a)^2` are the only ones whose left side needs brackets at the same strength.
                if before < own || (op == BinOp::Pow && before == own) {
                    name = format!("({name})");
                }
                name.push_str(op_name(op));
                let (right, text) = (strength(rhs), name_of(rhs));
                // `a - (-b)` and `2^(-a)` as well, which are hard to read without.
                let bare =
                    (right > own || (op == BinOp::Pow && right == own)) && !text.starts_with('-');
                let text = if bare { text } else { format!("({text})") };
                name.push_str(&text);
                before = own;
            }
            name
        }
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => {
            if strength(expr) > binds(BinOp::Mul) {
                format!("-{}", name_of(expr))
            } else {
                format!("-({})", name_of(expr))
            }
        }
        Expr::Unary { expr, .. } => format!("not ({})", name_of(expr)),
        Expr::Call { func, args, .. } => {
            format!(
                "{func}({})",
                args.iter().map(name_of).collect::<Vec<_>>().join(",")
            )
        }
        Expr::Compare { .. } => "comparison".to_string(),
        Expr::Quantity { value, unit, .. } => format!("{value} {}", name_of(unit)),
        Expr::Convert { expr, unit, .. } => format!("({} to {})", name_of(expr), name_of(unit)),
        Expr::Series { .. } => "sum".to_string(),
        Expr::If {
            condition,
            then,
            other,
            ..
        } => format!(
            "(if {} then {} else {})",
            summary(condition),
            name_of(then),
            name_of(other)
        ),
        Expr::In { expr, .. } | Expr::Shaped { expr, .. } => name_of(expr),
        Expr::Inlined { name, .. } => format!("{name}(...)"),
        Expr::Array { items, .. } => {
            format!(
                "[{}]",
                items.iter().map(name_of).collect::<Vec<_>>().join(",")
            )
        }
        Expr::Index { base, indices, .. } => format!(
            "{}[{}]",
            name_of(base),
            indices.iter().map(name_of).collect::<Vec<_>>().join(",")
        ),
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

/// A rule as it is written, more or less.
pub(super) fn rule_text(e: &Expr) -> String {
    let inner = |e: &Expr| match e {
        Expr::Binary {
            op: BinOp::And | BinOp::Or,
            ..
        } => format!("({})", rule_text(e)),
        _ => rule_text(e),
    };
    match e {
        Expr::Binary {
            op: BinOp::Or,
            lhs,
            rhs,
            ..
        } if matches!(&**lhs, Expr::Unary { op: UnOp::Not, .. }) => {
            let Expr::Unary { expr, .. } = &**lhs else {
                return String::new();
            };
            format!("{} implies {}", rule_text(expr), rule_text(rhs))
        }
        Expr::Binary {
            op: op @ (BinOp::And | BinOp::Or),
            ..
        } => {
            let mut parts = Vec::new();
            let mut at = e;
            while let Expr::Binary {
                op: own, lhs, rhs, ..
            } = at
                && own == op
            {
                parts.push(inner(rhs));
                at = lhs;
            }
            parts.push(inner(at));
            parts.reverse();
            parts.join(if *op == BinOp::And { " and " } else { " or " })
        }
        Expr::Unary {
            op: UnOp::Not,
            expr,
            ..
        } => format!("not ({})", rule_text(expr)),
        other => summary(other),
    }
}

/// One of the rules that a rule was taken apart into: what is denied is a premise.
pub(super) fn clause_text(clause: &[Atom<'_>]) -> String {
    let text = |negated: bool, between: &str| {
        let parts = clause.iter().filter(|a| a.negated == negated);
        let parts = parts.map(|a| {
            format!(
                "{} {} {}",
                name_of(a.lhs),
                cmp_symbol(a.cmp),
                name_of(a.rhs)
            )
        });
        parts.collect::<Vec<_>>().join(between)
    };
    let (premises, claims) = (text(true, " and "), text(false, " or "));
    match (premises.is_empty(), claims.is_empty()) {
        (true, _) => claims,
        (_, true) => format!("not ({premises})"),
        _ => format!("{premises} implies {claims}"),
    }
}

/// Requirements are named from the source when a document string gives one, and from the rule
/// itself otherwise, so a report reads as the model rather than as an index.
pub(super) fn require_name(r: &RequireStmt, value: &Expr) -> String {
    match &r.doc {
        Some(d) => d.clone(),
        None => summary(value),
    }
}

/// The name out of `known` that was probably meant: one slip of the keyboard away, or two in a long word.
pub(crate) fn nearest<'a>(
    written: &str,
    known: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let allowed = match written.chars().count() {
        0..=2 => return None,
        3..=5 => 1,
        _ => 2,
    };
    let mut best: Option<(usize, &str)> = None;
    for name in known {
        let slips = distance(&written.to_lowercase(), &name.to_lowercase());
        let better = best.is_none_or(|(least, held)| (slips, name) < (least, held));
        if slips <= allowed && better {
            best = Some((slips, name));
        }
    }
    best.map(|(_, name)| name)
}

/// Damerau and Levenshtein: letters added, left out, exchanged, or swapped with their neighbour.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![(0..=b.len()).collect::<Vec<usize>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let changed = usize::from(a[i - 1] != b[j - 1]);
            let mut least = (rows[i - 1][j] + 1)
                .min(row[j - 1] + 1)
                .min(rows[i - 1][j - 1] + changed);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                least = least.min(rows[i - 2][j - 2] + 1);
            }
            row.push(least);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}
