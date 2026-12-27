//! `solve`: how many numbers solve an equation.
//!
//! It is lowered to a loop that any interpreter can carry out: the unknown runs through its range in
//! equal steps, and the changes of sign are counted. That can miss two solutions between two steps, so
//! it is a measurement like the others. The [`Meaning`] beside it says what the loop is about, and
//! `aporia prove` works from that.

use super::{Binder, Bound};
use crate::ast::{Expr, SolveStmt};
use crate::units::Unit;
use aporia_ir::{
    Binop, CmpOp, ConstraintId, ConstraintKind, InstrKind, Lit, Meaning, NumType, Operand, Slot,
    SlotId, Ty, Unop,
};

/// Steps through the range.
const STEPS: u32 = 256;

impl Binder {
    pub(super) fn solve(&mut self, s: &SolveStmt) {
        if self.in_loop {
            self.error("an equation cannot be asked about inside a loop", s.span);
            return;
        }
        if self.lookup(&s.name).is_some() && self.scope.contains_key(&s.name) {
            self.error(format!("`{}` is already defined", s.name), s.name_span);
            return;
        }
        let unit = self.unit_expr(s.unit.as_ref(), s.span).unwrap_or_default();
        let (Some(lo), Some(hi)) = (
            self.constant_in(&s.lo, "a bound", unit),
            self.constant_in(&s.hi, "a bound", unit),
        ) else {
            return;
        };
        if lo >= hi {
            let message = format!("the range of `{}` is empty: {lo} to {hi}", s.name);
            self.error(message, s.span);
            return;
        }
        let unknown = self.hidden(&s.name, unit, lo);
        let step = self.hidden("step", Unit::dimensionless(), 0.0);
        let found = self.hidden("found", Unit::dimensionless(), 0.0);

        let body = self.m.new_block();
        let outer = std::mem::replace(&mut self.block, body);
        let index = Operand::Slot(step);
        let width = (hi - lo) / f64::from(STEPS);
        let part = self.number(unit, Binop::Mul, index, Operand::Lit(Lit::F64(width)));
        let place = self.number(unit, Binop::Add, Operand::Lit(Lit::F64(lo)), part);
        self.write(unknown, place);
        let bound = Bound {
            value: Operand::Slot(unknown),
            num: NumType::F64,
            unit,
        };
        self.scope.insert(s.name.clone(), bound);
        let residual = self.residual(&s.lhs, &s.rhs);
        self.scope.remove(&s.name);
        if let Some(residual) = residual {
            self.count(residual, step, found);
        }
        self.block = outer;
        let Some(residual) = residual else { return };
        self.emit(
            Ty::unit(),
            InstrKind::For {
                trip: Operand::Lit(Lit::I64(i64::from(STEPS) + 1)),
                body,
            },
        );
        let counted = self.emit(
            Ty::dimensionless_f64(),
            InstrKind::Un {
                op: Unop::Cast(NumType::F64),
                a: Operand::Slot(found),
            },
        );
        let plural = if s.count == 1 { "" } else { "s" };
        let name = s.doc.clone().unwrap_or_else(|| {
            format!(
                "{} solution{plural} for {} in [{lo}, {hi}]",
                s.count, s.name
            )
        });
        let constraint = self.m.constraints.len() as ConstraintId;
        self.push_constraint(
            &name,
            ConstraintKind::Cmp {
                lhs: counted,
                cmp: CmpOp::EqApprox,
                rhs: Operand::Lit(Lit::F64(f64::from(s.count))),
                tolerance: 1e-9,
            },
            Unit::dimensionless(),
        );
        self.m.meanings.push(Meaning::Equation {
            body,
            unknown,
            lo,
            hi,
            residual: residual.value,
            count: s.count,
            constraint,
        });
    }

    /// The left side minus the right side, as a real number.
    fn residual(&mut self, lhs: &Expr, rhs: &Expr) -> Option<Bound> {
        let mut l = self.expr(lhs)?;
        let mut r = self.expr(rhs)?;
        self.adopt_units(lhs, &mut l, rhs, &mut r);
        let span = lhs.span().merge(rhs.span());
        self.compare_units(l.unit, r.unit, span, "the two sides of an equation");
        let [l, r] = [l, r].map(|side| {
            if side.num == NumType::F64 {
                return side;
            }
            let ty = Ty::float(side.unit.dim);
            let kind = InstrKind::Un {
                op: Unop::Cast(NumType::F64),
                a: side.value,
            };
            Bound {
                value: self.emit(ty, kind),
                num: NumType::F64,
                ..side
            }
        });
        Some(Bound {
            value: self.number(l.unit, Binop::Sub, l.value, r.value),
            ..l
        })
    }

    /// Count a change of sign since the last step, and a step that hits a solution.
    fn count(&mut self, residual: Bound, step: SlotId, found: SlotId) {
        let last = self.hidden("last", residual.unit, 0.0);
        let zero = Operand::Lit(Lit::F64(0.0));
        let one = Operand::Lit(Lit::F64(1.0));
        let pure = Unit::dimensionless();
        let square = residual.unit.mul(&residual.unit);
        let both = self.number(square, Binop::Mul, Operand::Slot(last), residual.value);
        let mut total = Operand::Slot(found);
        for (op, value) in [(Binop::Lt, both), (Binop::Eq, residual.value)] {
            let truth = self.emit(
                Ty::boolean(),
                InstrKind::Bin {
                    op,
                    a: value,
                    b: zero,
                },
            );
            let truth = self.emit(
                Ty::dimensionless_f64(),
                InstrKind::Un {
                    op: Unop::Cast(NumType::F64),
                    a: truth,
                },
            );
            total = self.number(pure, Binop::Add, total, truth);
        }
        self.write(found, total);
        self.write(last, residual.value);
        let next = self.number(pure, Binop::Add, Operand::Slot(step), one);
        self.write(step, next);
    }

    fn number(&mut self, unit: Unit, op: Binop, a: Operand, b: Operand) -> Operand {
        self.emit(Ty::float(unit.dim), InstrKind::Bin { op, a, b })
    }

    fn write(&mut self, slot: SlotId, value: Operand) {
        self.emit(Ty::unit(), InstrKind::Write { slot, value });
    }

    /// A slot that is no state of the model, so it is neither an output nor a name.
    fn hidden(&mut self, name: &str, unit: Unit, start: f64) -> SlotId {
        let id = self.m.slots.len() as SlotId;
        self.m.slots.push(Slot {
            name: format!("{name}#solve{id}"),
            ty: Ty::float(unit.dim),
            init: Operand::Lit(Lit::F64(start)),
        });
        id
    }
}
