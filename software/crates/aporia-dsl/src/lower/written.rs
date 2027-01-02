//! A model with its units worked out.
//!
//! The statement in Lean is made from the syntax tree and not from the instructions, so that a person can
//! compare it with the text. What the lowering decides on its own, that `5 km` next to a distance in
//! metres is 5000, has to be in that tree too. It is written into a copy here.

use crate::ast::{
    AstModel, BinOp, DomainSyntax, Expr, FlowLine, LitValue, Member, RelationSyntax, RequireKind,
    UnOp,
};
use crate::span::Span;
use std::collections::HashMap;

/// What the units of a model came to.
#[derive(Default)]
pub(super) struct Written {
    /// The number each number with a unit stands for where it is.
    pub numbers: HashMap<u32, f64>,
    /// What each conversion multiplies by, and then divides by.
    pub conversions: HashMap<u32, (f64, f64)>,
    /// Constants with a unit: the ends of ranges, by their place in the text.
    pub ends: HashMap<Span, f64>,
}

impl Written {
    pub fn out(&self, mut ast: AstModel) -> AstModel {
        for member in &mut ast.members {
            self.member(member);
        }
        ast
    }

    fn member(&self, member: &mut Member) {
        match member {
            Member::Input(d) => match &mut d.domain {
                DomainSyntax::Interval { lo, hi, .. } => self.each([lo, hi]),
                DomainSyntax::Choices(all) => all.iter_mut().for_each(|e| self.expr(e)),
            },
            Member::State(d) => self.expr(&mut d.init),
            Member::Output(_) | Member::Const(_) | Member::Fn(_) | Member::Use(_) => {}
            Member::Let(d) => self.expr(&mut d.value),
            Member::Advance(s) => self.expr(&mut s.value),
            Member::Loop(l) => {
                self.expr(&mut l.trip);
                l.body.iter_mut().for_each(|m| self.member(m));
            }
            Member::Watch(w) => self.expr(&mut w.value),
            Member::Require(r) => match &mut r.kind {
                RequireKind::Predicate { value, tolerance } => {
                    self.expr(value);
                    if let Some(e) = tolerance {
                        self.expr(e);
                    }
                }
                RequireKind::InRange { value, lo, hi, .. } => self.each([value, lo, hi]),
            },
            Member::Solve(s) => self.each([&mut s.lo, &mut s.hi, &mut s.lhs, &mut s.rhs]),
            Member::Flow(f) => {
                self.expr(&mut f.duration);
                for line in &mut f.body {
                    match line {
                        FlowLine::Let(d) => self.expr(&mut d.value),
                        FlowLine::Rate { value, .. } => self.expr(value),
                    }
                }
            }
            Member::Check(c) => match &mut c.relation {
                RelationSyntax::ScalesAs { power: e, .. }
                | RelationSyntax::Lipschitz { bound: e, .. }
                | RelationSyntax::Conserved {
                    tolerance: Some(e), ..
                } => self.expr(e),
                RelationSyntax::Conserved { .. }
                | RelationSyntax::Monotone { .. }
                | RelationSyntax::Symmetric { .. } => {}
            },
        }
    }

    fn each<const N: usize>(&self, all: [&mut Expr; N]) {
        for e in all {
            self.expr(e);
        }
    }

    fn expr(&self, e: &mut Expr) {
        // Down the left edge in a loop: a chain is as deep as it is long.
        let mut at = e;
        loop {
            if let Some(value) = self.ends.get(&at.span()) {
                *at = real(*value, at.span());
                return;
            }
            match at {
                Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                    self.expr(rhs);
                    at = lhs;
                }
                Expr::Unary { expr, .. } => at = expr,
                Expr::Call { args, .. } => {
                    for a in args {
                        self.expr(a);
                    }
                    return;
                }
                Expr::Quantity {
                    id, value, span, ..
                } => {
                    let number = self.numbers.get(id).unwrap_or(value);
                    *at = real(*number, *span);
                    return;
                }
                Expr::Convert { .. } => {
                    self.convert(at);
                    return;
                }
                Expr::In { expr, span, .. } | Expr::Inlined { expr, span, .. } => {
                    let inner = std::mem::replace(&mut **expr, real(0.0, *span));
                    *at = inner;
                }
                Expr::If {
                    condition,
                    then,
                    other,
                    ..
                } => {
                    self.each([condition, then]);
                    at = other;
                }
                Expr::Lit { .. }
                | Expr::Ident { .. }
                | Expr::Series { .. }
                | Expr::Array { .. }
                | Expr::Index { .. }
                | Expr::Shaped { .. } => return,
            }
        }
    }

    /// `expression to unit` as `expression * up / down`.
    fn convert(&self, at: &mut Expr) {
        let Expr::Convert { id, expr, span, .. } = at else {
            return;
        };
        self.expr(expr);
        let span = *span;
        let (up, down) = self.conversions.get(id).copied().unwrap_or((1.0, 1.0));
        let mut out = std::mem::replace(&mut **expr, real(0.0, span));
        for (op, factor) in [(BinOp::Mul, up), (BinOp::Div, down)] {
            if factor.to_bits() != 1f64.to_bits() {
                out = Expr::Binary {
                    op,
                    lhs: Box::new(out),
                    rhs: Box::new(real(factor, span)),
                    span,
                };
            }
        }
        *at = out;
    }
}

/// A number, with its sign in front as somebody would write it.
fn real(value: f64, span: Span) -> Expr {
    let size = Expr::Lit {
        value: LitValue::Number {
            value: value.abs(),
            int: false,
        },
        span,
    };
    if value < 0.0 {
        return Expr::Unary {
            op: UnOp::Neg,
            expr: Box::new(size),
            span,
        };
    }
    size
}
