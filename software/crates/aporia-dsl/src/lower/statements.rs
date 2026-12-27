//! Statements: `advance`, loops and `watch`.

use super::Binder;
use crate::ast::{AdvanceStmt, LoopStmt, WatchStmt};
use aporia_ir::{InstrKind, NumType, Trace, Ty, Unop};

impl Binder {
    pub(super) fn advance(&mut self, s: &AdvanceStmt) {
        if !self.in_loop {
            self.error("`advance` is only meaningful inside a loop", s.span);
            return;
        }
        let Some(slot) = self.m.slot(&s.name) else {
            self.error(
                format!(
                    "`{}` is not a state variable, so it cannot be advanced",
                    s.name
                ),
                s.name_span,
            );
            return;
        };
        let slot_ty = self.m.slots[slot as usize].ty;
        // The unit the state was declared with, and not only its dimension.
        let expected = self.scope.get(&s.name).map(|b| b.unit).unwrap_or_default();
        let Some(value) = self.expr_in(&s.value, Some(expected)) else {
            return;
        };
        if value.num != slot_ty.num {
            if slot_ty.num == NumType::F64 && value.num == NumType::I64 {
                let widened = self.emit(
                    slot_ty,
                    InstrKind::Un {
                        op: Unop::Cast(NumType::F64),
                        a: value.value,
                    },
                );
                self.emit(
                    Ty::unit(),
                    InstrKind::Write {
                        slot,
                        value: widened,
                    },
                );
                return;
            }
            self.error(
                format!(
                    "`{}` holds whole numbers, but the new value is {:?}",
                    s.name, value.num
                ),
                s.name_span,
            );
            return;
        }
        self.compare_units(
            expected,
            value.unit,
            s.name_span,
            &format!("the new value of `{}`", s.name),
        );
        self.emit(
            Ty::unit(),
            InstrKind::Write {
                slot,
                value: value.value,
            },
        );
    }

    pub(super) fn loop_stmt(&mut self, l: &LoopStmt) {
        let Some(trip) = self.expr(&l.trip) else {
            return;
        };
        if trip.num != NumType::I64 {
            self.error(
                "a loop needs a whole number of iterations; declare the counter with unit `count`",
                l.trip.span(),
            );
            return;
        }
        let body = self.m.new_block();
        let outer = self.block;
        let was_in_loop = self.in_loop;
        self.block = body;
        self.in_loop = true;
        for member in &l.body {
            self.statement(member);
        }
        self.block = outer;
        self.in_loop = was_in_loop;
        if self.m.blocks[body as usize].instrs.is_empty() && !self.diag.has_errors() {
            self.warning("this loop body does nothing", l.span);
        }
        self.emit(
            Ty::unit(),
            InstrKind::For {
                trip: trip.value,
                body,
            },
        );
    }

    pub(super) fn watch(&mut self, w: &WatchStmt) {
        if !self.in_loop {
            self.error("`watch` is only meaningful inside a loop", w.span);
            return;
        }
        let Some(value) = self.expr(&w.value) else {
            return;
        };
        // A bare `watch energy` takes the name of what it watched. A positional fallback would break
        // the one thing `check conserved(energy)` needs: a way to refer to that series.
        let implied = match &w.value {
            crate::ast::Expr::Ident { name, .. } => Some(name.clone()),
            _ => None,
        };
        let name = w
            .name
            .clone()
            .or(implied)
            .unwrap_or_else(|| format!("watch{}", self.m.traces.len() + 1));
        if self.m.traces.iter().any(|t| t.name == name) {
            self.error(format!("`{name}` is watched twice"), w.span);
            return;
        }
        self.m.traces.push(Trace {
            name,
            ty: Ty {
                num: value.num,
                dim: value.unit.dim,
            },
            value: value.value,
            scope: self.block,
        });
    }
}
