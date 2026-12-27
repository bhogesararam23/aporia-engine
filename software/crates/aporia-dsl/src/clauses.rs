//! A rule with `or`, `implies` and `not` in it, as several rules of one form: at least one of some comparisons
//! holds.
//!
//! Every formula of comparisons can be written like that (its conjunctive normal form), and it is what each part
//! of the program that reads a rule has to understand, and no more: the interpreter, the prover, the second
//! checker and the text in Lean.
//!
//! A comparison with something that is no number is not true, and `!=` is no exception. So `a != b` is
//! `a < b or a > b`, and `a == b` is `a <= b and a >= b`. A premise that is not true asks for nothing.

use crate::ast::{BinOp, CmpSyntax, Expr, UnOp};
use crate::span::Span;

/// More comparisons than this in one rule are refused. The form can be much longer than the text.
const MOST: usize = 200;

/// A comparison, or that it does not hold.
#[derive(Clone, Copy, Debug)]
pub struct Atom<'a> {
    pub cmp: CmpSyntax,
    pub lhs: &'a Expr,
    pub rhs: &'a Expr,
    pub negated: bool,
    pub span: Span,
}

/// Each of these has to be true, and one is true when one of its comparisons is.
pub type Clauses<'a> = Vec<Vec<Atom<'a>>>;

/// # Errors
/// What cannot be part of such a rule, and where it is.
pub fn clauses(rule: &Expr) -> Result<Clauses<'_>, (String, Span)> {
    formula(rule, false)
}

fn formula(e: &Expr, negated: bool) -> Result<Clauses<'_>, (String, Span)> {
    match e {
        Expr::Unary {
            op: UnOp::Not,
            expr,
            ..
        } => formula(expr, !negated),
        Expr::Binary {
            op: op @ (BinOp::And | BinOp::Or),
            ..
        } => {
            // `a and b and c` is as deep as it is long, so its left edge is walked in a loop.
            let mut parts = Vec::new();
            let mut at = e;
            while let Expr::Binary {
                op: own, lhs, rhs, ..
            } = at
                && own == op
            {
                parts.push(&**rhs);
                at = lhs;
            }
            parts.push(at);
            let mut all = parts.into_iter().rev().map(|p| formula(p, negated));
            let mut out = all.next().unwrap_or(Ok(Vec::new()))?;
            for next in all {
                out = if (*op == BinOp::And) == negated {
                    either(&out, &next?)
                } else {
                    [out, next?].concat()
                };
                if out.iter().map(Vec::len).sum::<usize>() > MOST {
                    return Err((
                        "written out this rule is too long; split it into several".to_string(),
                        e.span(),
                    ));
                }
            }
            Ok(out)
        }
        Expr::Compare {
            cmp,
            lhs,
            rhs,
            span,
        } => {
            let atom = |cmp, negated| Atom {
                cmp,
                lhs,
                rhs,
                negated,
                span: *span,
            };
            let (parts, all) = match cmp {
                CmpSyntax::Eq => ([CmpSyntax::Le, CmpSyntax::Ge], true),
                CmpSyntax::Ne => ([CmpSyntax::Lt, CmpSyntax::Gt], false),
                one => return Ok(vec![vec![atom(*one, negated)]]),
            };
            let parts = parts.map(|cmp| atom(cmp, negated));
            Ok(if all == negated {
                vec![parts.to_vec()]
            } else {
                parts.map(|p| vec![p]).to_vec()
            })
        }
        Expr::Call { func, span, .. } if func == "finite" => Err((
            "`finite(...)` is a rule of its own and cannot stand beside `or`, `implies` or `not`"
                .to_string(),
            *span,
        )),
        other => Err((
            "a requirement is a comparison or `finite(...)`".to_string(),
            other.span(),
        )),
    }
}

/// `(a and b) or (c and d)` is `(a or c) and (a or d) and (b or c) and (b or d)`.
fn either<'a>(a: &Clauses<'a>, b: &Clauses<'a>) -> Clauses<'a> {
    a.iter()
        .flat_map(|x| b.iter().map(move |y| [x.clone(), y.clone()].concat()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Member;

    /// The value of a rule, straight from its tree.
    fn plain(e: &Expr, at: &[f64; 3]) -> bool {
        let number = |e: &Expr| match e {
            Expr::Ident { name, .. } => at["abc".find(name.as_str()).unwrap()],
            other => panic!("{other:?}"),
        };
        match e {
            Expr::Unary { expr, .. } => !plain(expr, at),
            Expr::Binary { op, lhs, rhs, .. } => match op {
                BinOp::And => plain(lhs, at) && plain(rhs, at),
                _ => plain(lhs, at) || plain(rhs, at),
            },
            Expr::Compare { cmp, lhs, rhs, .. } => compared(*cmp, number(lhs), number(rhs)),
            other => panic!("{other:?}"),
        }
    }

    fn compared(cmp: CmpSyntax, l: f64, r: f64) -> bool {
        match cmp {
            CmpSyntax::Lt => l < r,
            CmpSyntax::Le => l <= r,
            CmpSyntax::Gt => l > r,
            CmpSyntax::Ge => l >= r,
            CmpSyntax::Eq => l == r,
            CmpSyntax::Ne => l.partial_cmp(&r).is_some_and(std::cmp::Ordering::is_ne),
            CmpSyntax::Approx => unreachable!(),
        }
    }

    #[test]
    fn the_form_says_the_same_as_the_rule() {
        for text in [
            "a < b or b < c",
            "a < b and b < c or a > c",
            "not (a < b and (b <= c or a == c))",
            "a != b implies b != c",
            "a <= b implies b <= c implies a <= c",
            "a == b or not (b == c and a != c)",
            "not not (a > b) or a >= b and c < a or b > c",
        ] {
            let source = format!("model m \"\" {{\nrequire {text}\n}}");
            let mut diag = crate::span::Diagnostics::new();
            let source = crate::span::Source::new("m.ap", source);
            let tokens = crate::lexer::lex(&source, &mut diag).unwrap();
            let ast = crate::parser::parse(&tokens, &mut diag).unwrap();
            assert!(!diag.has_errors(), "{text}: {diag:?}");
            let Member::Require(r) = &ast.members[0] else {
                panic!()
            };
            let crate::ast::RequireKind::Predicate { value, .. } = &r.kind else {
                panic!()
            };
            let form = clauses(value).unwrap();
            let some = [0.0, 1.0, 2.0, f64::NAN];
            for at in (0..64).map(|i| [some[i % 4], some[i / 4 % 4], some[i / 16]]) {
                let of = |e: &Expr| match e {
                    Expr::Ident { name, .. } => at["abc".find(name.as_str()).unwrap()],
                    other => panic!("{other:?}"),
                };
                let one = |a: &Atom<'_>| compared(a.cmp, of(a.lhs), of(a.rhs)) != a.negated;
                let written = form.iter().all(|c| c.iter().any(one));
                assert_eq!(written, plain(value, &at), "{text} at {at:?}");
            }
        }
    }
}
