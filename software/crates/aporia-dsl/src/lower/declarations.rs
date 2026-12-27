//! Declarations: inputs, state, outputs and `let`.

use super::{Binder, Bound};
use crate::ast::{DomainSyntax, Expr, InputDecl, LetDecl, OutputDecl, StateDecl, UnOp};
use crate::span::{Diagnostic, Span};
use crate::units::Unit;
use aporia_ir::{
    Assumption, Claim, CmpOp, Dimension, Domain, InstrKind, Lit, NumType, Operand, Output,
    OutputId, Param, ParamId, Slot, SlotId, Ty,
};

impl Binder {
    pub(super) fn input(&mut self, d: &InputDecl) {
        // A parameter with no annotation is a pure number, which is the honest default.
        let unit = self.unit_expr(d.unit.as_ref(), d.span).unwrap_or_default();
        if unit.dim.is_unknown() {
            self.error(
                format!("the unit of parameter `{}` cannot be worked out", d.name),
                d.span,
            );
            return;
        }
        let num = if unit.integral {
            NumType::I64
        } else {
            NumType::F64
        };
        let domain = match &d.domain {
            DomainSyntax::Interval { lo, hi, open } => {
                let (Some(l), Some(h)) = (
                    self.end_of_range(lo, "a domain bound", unit),
                    self.end_of_range(hi, "a domain bound", unit),
                ) else {
                    return;
                };
                let Some((lo, hi)) = self.range_of(d, (l, h), *open, unit) else {
                    return;
                };
                Domain::Interval { lo, hi }
            }
            DomainSyntax::Choices(items) => {
                let mut vals = Vec::with_capacity(items.len());
                for item in items {
                    let Some(v) = self.constant_in(item, "a choice", unit) else {
                        return;
                    };
                    vals.push(v);
                }
                if vals.len() < 2 {
                    self.error(format!("`{}` needs at least two choices", d.name), d.span);
                }
                Domain::Choices(vals)
            }
        };
        if self.m.param(&d.name).is_some() {
            self.error(format!("`{}` is declared twice", d.name), d.span);
            return;
        }
        let id = self.m.params.len() as ParamId;
        self.leave_out_ends(d, &domain, id, num);
        self.m.params.push(Param {
            name: d.name.clone(),
            ty: Ty { num, dim: unit.dim },
            domain,
            to_si: unit.scale,
            doc: d.doc.clone().unwrap_or_default(),
        });
        self.scope.insert(
            d.name.clone(),
            Bound {
                value: Operand::Param(id),
                num,
                unit,
            },
        );
    }

    /// An end of a range, which may be `inf` or `-inf`.
    pub(super) fn end_of_range(&mut self, e: &Expr, what: &str, unit: Unit) -> Option<f64> {
        match infinite(e) {
            Some(v) if !self.scope.contains_key("inf") => Some(v),
            _ => self.constant_in(e, what, unit),
        }
    }

    /// The range of an input. For whole numbers an end that is left out moves on to the next one.
    fn range_of(
        &mut self,
        d: &InputDecl,
        (l, h): (f64, f64),
        open: [bool; 2],
        unit: Unit,
    ) -> Option<(f64, f64)> {
        let name = &d.name;
        if l.to_bits() == h.to_bits() {
            self.diag.push(
                Diagnostic::error(format!("the domain of `{name}` is one number, {l}"), d.span)
                    .with_help(format!(
                        "a number that does not vary is `const {name} = {l}`"
                    )),
            );
            return None;
        }
        if l >= h {
            self.error(
                format!("the domain of `{name}` is empty: {l} to {h}"),
                d.span,
            );
            return None;
        }
        for (end, open, right) in [(l, open[0], "(-inf, ..."), (h, open[1], "..., inf)")] {
            if end.is_infinite() && !open {
                self.diag.push(
                    Diagnostic::error("infinity is no number and belongs to no range", d.span)
                        .with_help(format!("leave it out with a round bracket, `{right}`")),
                );
                return None;
            }
        }
        if !unit.integral {
            return Some((l, h));
        }
        let lo = if open[0] && l.is_finite() {
            l.floor() + 1.0
        } else {
            l
        };
        let hi = if open[1] && h.is_finite() {
            h.ceil() - 1.0
        } else {
            h
        };
        if lo > hi {
            self.error(
                format!("there is no whole number between {l} and {h}"),
                d.span,
            );
            return None;
        }
        Some((lo, hi))
    }

    /// `(0, 1]` is `[0, 1]` without the 0, and that is an assumption like any other.
    fn leave_out_ends(&mut self, d: &InputDecl, domain: &Domain, id: ParamId, num: NumType) {
        let (DomainSyntax::Interval { open, .. }, Domain::Interval { lo, hi }) =
            (&d.domain, domain)
        else {
            return;
        };
        if num == NumType::I64 {
            return;
        }
        for (open, end, cmp, sign) in [
            (open[0], *lo, CmpOp::Gt, ">"),
            (open[1], *hi, CmpOp::Lt, "<"),
        ] {
            if open && end.is_finite() {
                self.m.assumptions.push(Assumption {
                    name: format!("{} {sign} {end}", d.name),
                    claim: Claim {
                        lhs: Operand::Param(id),
                        cmp,
                        rhs: Operand::Lit(Lit::F64(end)),
                        tolerance: 0.0,
                        negated: false,
                    },
                });
            }
        }
    }

    pub(super) fn state(&mut self, d: &StateDecl) {
        let declared = self.unit_expr(d.unit.as_ref(), d.span);
        let Some(mut init) = self.expr_in(&d.init, declared) else {
            return;
        };
        // `state speed : m/s = 0` is a speed and no number of things. Only what is declared as a count,
        // or has no unit and no point, holds whole numbers.
        if let (Some(unit), Operand::Lit(Lit::I64(v))) = (declared, init.value)
            && !unit.integral
        {
            init.value = Operand::Lit(Lit::F64(v as f64));
            init.num = NumType::F64;
        }
        if let Some(want) = declared {
            self.compare_units(
                want,
                init.unit,
                d.span,
                &format!("the initial value of `{}`", d.name),
            );
            if want.dim != init.unit.dim && !init.unit.dim.is_unknown() {
                return;
            }
        }
        if self.m.slot(&d.name).is_some() {
            self.error(format!("`{}` is declared twice", d.name), d.span);
            return;
        }
        let unit = declared.unwrap_or(init.unit);
        let ty = Ty {
            num: init.num,
            dim: unit.dim,
        };
        let id = self.m.slots.len() as SlotId;
        self.m.slots.push(Slot {
            name: d.name.clone(),
            ty,
            init: init.value,
        });
        self.scope.insert(
            d.name.clone(),
            Bound {
                value: Operand::Slot(id),
                num: init.num,
                unit,
            },
        );
        if !d.hidden {
            self.push_output(&d.name, ty, Operand::Slot(id), d.span);
        }
    }

    /// `output deflection : mm` — a value an external program supplies.
    ///
    /// Lowering emits one `InstrKind::Opaque` and binds the name to it, which is the whole
    /// representation change: from here the quantity behaves in the language like any other observed
    /// output (rules type-check against its dimension, relations can name it, the canonical `.air`
    /// text carries it) while every interpreter that meets the instruction refuses to answer for it.
    /// The declaration deliberately records no equation, because the equations belong to a program
    /// APORIA cannot see, and a copy of them here would be a claim about code the instrument never
    /// read.
    pub(super) fn output(&mut self, d: &OutputDecl) {
        let unit = self.unit_expr(d.unit.as_ref(), d.span).unwrap_or_default();
        if unit.dim.is_unknown() {
            self.error(
                format!("the unit of output `{}` cannot be worked out", d.name),
                d.span,
            );
            return;
        }
        let num = if unit.integral {
            NumType::I64
        } else {
            NumType::F64
        };
        let ty = Ty { num, dim: unit.dim };
        let value = self.emit(ty, InstrKind::Opaque);
        self.scope
            .insert(d.name.clone(), Bound { value, num, unit });
        self.push_output(&d.name, ty, value, d.span);
    }

    pub(super) fn let_decl(&mut self, d: &LetDecl) {
        let declared = self.unit_expr(d.unit.as_ref(), d.span);
        let Some(value) = self.expr_in(&d.value, declared) else {
            return;
        };
        let value = self.as_it_is_now(value);
        if let Some(want) = declared {
            self.compare_units(
                want,
                value.unit,
                d.span,
                &format!("the value of `{}`", d.name),
            );
            if want.dim != value.unit.dim && !value.unit.dim.is_unknown() {
                return;
            }
        }
        if self.scope.contains_key(&d.name) {
            self.error(format!("`{}` is already defined", d.name), d.span);
            return;
        }
        let ty = Ty {
            num: value.num,
            dim: value.unit.dim,
        };
        // Inside a loop a `let` is a value, not a name for an expression. Binding the operand
        // directly would re-read whatever it points at at each later use, so `let x0 = x` followed by
        // `advance x = ...` and a use of `x0` would silently read the *new* x: the scheme under
        // analysis would not be the one that was written. Materialising the value into an anonymous
        // slot at the point it is defined is what makes a step temporary behave the way it reads.
        let operand = if self.in_loop {
            let id = self.m.slots.len() as SlotId;
            // The initialiser cannot be the expression itself: a node defined inside a loop block is
            // not visible at entry, and a slot initialiser has to be evaluable there. Zero is also
            // the honest answer, because a step temporary has no value before the first step.
            let init = match ty.num {
                NumType::I64 => Operand::Lit(Lit::I64(0)),
                NumType::Bool => Operand::Lit(Lit::Bool(false)),
                // A unit-typed temporary holds no number, and zero is the same non-answer.
                NumType::F32 | NumType::F64 | NumType::Unit => Operand::Lit(Lit::F64(0.0)),
            };
            self.m.slots.push(Slot {
                name: format!("{}#step", d.name),
                ty,
                init,
            });
            self.emit(
                Ty {
                    num: NumType::Unit,
                    dim: Dimension::dimensionless(),
                },
                InstrKind::Write {
                    slot: id,
                    value: value.value,
                },
            );
            Operand::Slot(id)
        } else {
            value.value
        };
        self.scope.insert(
            d.name.clone(),
            Bound {
                value: operand,
                num: value.num,
                unit: value.unit,
            },
        );
        // A `let` inside a loop is a step temporary: its value belongs to one iteration and cannot
        // be named by a constraint or a relation at model level, so it is not an output. `watch` is
        // the statement for recording something that happens inside a loop.
        if !self.in_loop {
            self.push_output(&d.name, ty, operand, d.span);
        }
        self.let_count += 1;
        let _ = ty;
    }

    pub(super) fn push_output(&mut self, name: &str, ty: Ty, value: Operand, span: Span) {
        if self.m.outputs.iter().any(|o| o.name == name) {
            self.error(format!("`{name}` is observed twice"), span);
            return;
        }
        let id = self.m.outputs.len() as OutputId;
        self.m.outputs.push(Output {
            name: name.to_string(),
            ty,
            value,
            doc: String::new(),
        });
        let _ = id;
    }
}

/// `inf` and `-inf`, which are no constants a number can be calculated from.
fn infinite(e: &Expr) -> Option<f64> {
    match e {
        Expr::Ident { name, .. } if name == "inf" => Some(f64::INFINITY),
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => infinite(expr).map(|v| -v),
        _ => None,
    }
}
