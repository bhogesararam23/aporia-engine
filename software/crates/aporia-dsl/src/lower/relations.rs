//! `check`: relations between runs, and the name lookups they share.

use super::Binder;
use crate::ast::{CheckStmt, MonotoneDir, RelationSyntax};
use crate::span::Span;
use aporia_ir::{
    Direction, Origin, OutputId, ParamId, Relation, RelationId, RelationKind, TraceId,
};

impl Binder {
    pub(super) fn check(&mut self, c: &CheckStmt) {
        let Some((name, kind)) = self.relation(c) else {
            return;
        };
        let id = self.m.relations.len() as RelationId;
        self.m.relations.push(Relation {
            id,
            name,
            kind,
            origin: Origin::Declared,
        });
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one arm per relation; the shapes differ too much to share code"
    )]
    pub(super) fn relation(&mut self, c: &CheckStmt) -> Option<(String, RelationKind)> {
        let span = c.span;
        match &c.relation {
            RelationSyntax::Monotone { out, wrt, dir, .. } => {
                let o = self.output_id(out, span)?;
                let p = self.param_id(wrt, span)?;
                Some((
                    format!("monotone {out} wrt {wrt}"),
                    RelationKind::Monotone {
                        out: o,
                        param: p,
                        direction: match dir {
                            MonotoneDir::Up => Direction::Increasing,
                            MonotoneDir::Down => Direction::Decreasing,
                        },
                    },
                ))
            }
            RelationSyntax::ScalesAs {
                out, wrt, power, ..
            } => {
                let o = self.output_id(out, span)?;
                let p = self.param_id(wrt, span)?;
                let k = self.constant(power, "a scaling exponent")?;
                if (k * 2.0).fract() != 0.0 {
                    self.warning(
                        format!(
                            "the exponent {k} is not a half-integer, so units will not follow it"
                        ),
                        power.span(),
                    );
                }
                Some((
                    format!("{out} ~ {wrt}^{k}"),
                    RelationKind::ScalesAs {
                        out: o,
                        param: p,
                        power: k,
                    },
                ))
            }
            RelationSyntax::Symmetric { out, a, b, .. } => {
                let o = self.output_id(out, span)?;
                let x = self.param_id(a, span)?;
                let y = self.param_id(b, span)?;
                if self.m.params[x as usize].ty.dim != self.m.params[y as usize].ty.dim {
                    self.error(
                        format!("`{a}` and `{b}` are different kinds of quantity, so swapping them is not a symmetry"),
                        span,
                    );
                    return None;
                }
                Some((
                    format!("{out} symmetric in {a},{b}"),
                    RelationKind::Symmetric {
                        out: o,
                        pair: [x, y],
                    },
                ))
            }
            RelationSyntax::Conserved {
                what, tolerance, ..
            } => {
                let Some(t) = self.m.traces.iter().position(|x| x.name == *what) else {
                    let watched: Vec<&str> =
                        self.m.traces.iter().map(|x| x.name.as_str()).collect();
                    self.error(
                        format!(
                            "`{what}` is not a traced quantity; this model watches [{}]",
                            watched.join(", ")
                        ),
                        c.span,
                    );
                    return None;
                };
                let tol = match tolerance {
                    Some(e) => self.constant(e, "a tolerance")?,
                    None => 1e-3,
                };
                Some((
                    format!("{what} conserved"),
                    RelationKind::Conserved {
                        trace: t as TraceId,
                        tolerance: tol,
                    },
                ))
            }
            RelationSyntax::Lipschitz {
                out, wrt, bound, ..
            } => {
                let o = self.output_id(out, span)?;
                let p = self.param_id(wrt, span)?;
                let bd = self.constant(bound, "a Lipschitz bound")?;
                Some((
                    format!("{out} wrt {wrt} <= {bd}"),
                    RelationKind::Lipschitz {
                        out: o,
                        param: p,
                        bound: bd,
                    },
                ))
            }
        }
    }

    pub(super) fn output_id(&mut self, name: &str, span: Span) -> Option<OutputId> {
        if let Some(i) = self.m.outputs.iter().position(|o| o.name == name) {
            return Some(i as OutputId);
        }
        self.error(
            format!("`{name}` is not an observed quantity of this model"),
            span,
        );
        None
    }

    pub(super) fn param_id(&mut self, name: &str, span: Span) -> Option<ParamId> {
        if let Some(p) = self.m.param(name) {
            return Some(p);
        }
        self.error(format!("`{name}` is not a parameter of this model"), span);
        None
    }
}
