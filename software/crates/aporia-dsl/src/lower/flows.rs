//! `flow`: the state follows a differential equation.
//!
//! It is lowered to a loop with the classical Runge-Kutta method of order four, which every interpreter
//! can carry out. What the loop is about is the equation and not the method, and the [`Meaning`] beside
//! it says so: `aporia prove` encloses the solution of the equation.

use super::{Binder, Bound};
use crate::ast::{FlowLine, FlowStmt};
use crate::units::Unit;
use aporia_ir::{Binop, InstrKind, Lit, Meaning, NumType, Operand, SlotId, Ty, Unop};

/// A state that the flow changes.
struct Moving {
    name: String,
    slot: SlotId,
    bound: Bound,
}

impl Binder {
    pub(super) fn flow(&mut self, f: &FlowStmt) {
        if self.in_loop {
            self.error("a flow cannot stand inside a loop", f.span);
            return;
        }
        let Some(duration) = self.expr(&f.duration) else {
            return;
        };
        let Some(duration) = self.real(duration, f.duration.span()) else {
            return;
        };
        let Some(moving) = self.moving(f) else { return };
        let time = duration.unit;
        let part = |of: f64| Operand::Lit(Lit::F64(of));
        let step = self.of(time, Binop::Div, duration.value, part(f64::from(f.steps)));
        let half = self.of(time, Binop::Div, step, part(2.0));
        let sixth = self.of(time, Binop::Div, step, part(6.0));

        let body = self.m.new_block();
        let outer = std::mem::replace(&mut self.block, body);
        let before = self.scope.clone();
        let mut slopes: Vec<Vec<Bound>> = Vec::new();
        for size in [None, Some(half), Some(half), Some(step)] {
            let at: Vec<Operand> = match (size, slopes.last().cloned()) {
                (Some(size), Some(last)) => moving
                    .iter()
                    .zip(&last)
                    .map(|(state, slope)| {
                        let unit = state.bound.unit;
                        let change = self.of(unit, Binop::Mul, slope.value, size);
                        self.of(unit, Binop::Add, state.bound.value, change)
                    })
                    .collect(),
                _ => moving.iter().map(|state| state.bound.value).collect(),
            };
            // The report about a wrong line is given once, for the first of the four times it is read.
            let stage = self.stage(f, &moving, &at, time, slopes.is_empty());
            self.scope.clone_from(&before);
            let Some(stage) = stage else {
                self.block = outer;
                return;
            };
            slopes.push(stage);
        }
        let next: Vec<Operand> = moving
            .iter()
            .enumerate()
            .map(|(i, state)| {
                let unit = state.bound.unit;
                let rate = slopes[0][i].unit;
                let middle = self.of(rate, Binop::Add, slopes[1][i].value, slopes[2][i].value);
                let middle = self.of(rate, Binop::Mul, middle, part(2.0));
                let ends = self.of(rate, Binop::Add, slopes[0][i].value, slopes[3][i].value);
                let sum = self.of(rate, Binop::Add, ends, middle);
                let change = self.of(unit, Binop::Mul, sum, sixth);
                self.of(unit, Binop::Add, state.bound.value, change)
            })
            .collect();
        for (state, value) in moving.iter().zip(next) {
            let slot = state.slot;
            self.emit(Ty::unit(), InstrKind::Write { slot, value });
        }
        self.block = outer;
        self.emit(
            Ty::unit(),
            InstrKind::For {
                trip: Operand::Lit(Lit::I64(i64::from(f.steps))),
                body,
            },
        );
        let rates = moving.iter().zip(&slopes[0]);
        self.m.meanings.push(Meaning::Flow {
            body,
            duration: duration.value,
            rates: rates
                .map(|(state, rate)| (state.slot, rate.value))
                .collect(),
        });
    }

    /// The states that have a rate, each once.
    fn moving(&mut self, f: &FlowStmt) -> Option<Vec<Moving>> {
        let mut out: Vec<Moving> = Vec::new();
        for line in &f.body {
            let FlowLine::Rate {
                name, name_span, ..
            } = line
            else {
                continue;
            };
            let found = self.scope.get(name).copied();
            let Some((slot, bound)) = self.m.slot(name).zip(found) else {
                self.error(format!("`{name}` is not a state variable"), *name_span);
                return None;
            };
            if bound.num != NumType::F64 {
                let message = format!(
                    "`{name}` holds whole numbers, which do not change gradually; begin with `0.0` and \
                     not with `0`"
                );
                self.error(message, *name_span);
                return None;
            }
            if out.iter().any(|m| m.name == *name) {
                self.error(format!("`{name}` has two rates"), *name_span);
                return None;
            }
            out.push(Moving {
                name: name.clone(),
                slot,
                bound,
            });
        }
        if out.is_empty() {
            self.error("a flow needs the rate of a state, as in `x' = v`", f.span);
            return None;
        }
        Some(out)
    }

    /// The rates with the states at `at`. Leaves the names of its `let` lines in the scope.
    fn stage(
        &mut self,
        f: &FlowStmt,
        moving: &[Moving],
        at: &[Operand],
        time: Unit,
        first: bool,
    ) -> Option<Vec<Bound>> {
        for (state, value) in moving.iter().zip(at) {
            let bound = Bound {
                value: *value,
                ..state.bound
            };
            self.scope.insert(state.name.clone(), bound);
        }
        let mut out = Vec::new();
        for line in &f.body {
            match line {
                FlowLine::Let(d) => {
                    if self.scope.contains_key(&d.name) {
                        self.error(format!("`{}` is already defined", d.name), d.span);
                        return None;
                    }
                    let declared = self.unit_expr(d.unit.as_ref(), d.span);
                    let value = self.expr_in(&d.value, declared)?;
                    if let Some(want) = declared.filter(|_| first) {
                        let what = format!("the value of `{}`", d.name);
                        self.compare_units(want, value.unit, d.span, &what);
                    }
                    self.scope.insert(d.name.clone(), value);
                }
                FlowLine::Rate {
                    name,
                    name_span,
                    value,
                } => {
                    let state = moving.iter().find(|m| m.name == *name)?;
                    let expected = state.bound.unit.div(&time);
                    let rate = self.expr_in(value, Some(expected))?;
                    let rate = self.real(rate, value.span())?;
                    if first {
                        let what = format!("the rate of `{name}`");
                        self.compare_units(expected, rate.unit, *name_span, &what);
                    }
                    out.push(rate);
                }
            }
        }
        Some(out)
    }

    /// The same number as a real one.
    fn real(&mut self, b: Bound, span: crate::span::Span) -> Option<Bound> {
        match b.num {
            NumType::F64 => Some(b),
            NumType::I64 => {
                let kind = InstrKind::Un {
                    op: Unop::Cast(NumType::F64),
                    a: b.value,
                };
                Some(Bound {
                    value: self.emit(Ty::float(b.unit.dim), kind),
                    num: NumType::F64,
                    ..b
                })
            }
            _ => {
                self.error("a flow is about real numbers", span);
                None
            }
        }
    }

    fn of(&mut self, unit: Unit, op: Binop, a: Operand, b: Operand) -> Operand {
        self.emit(Ty::float(unit.dim), InstrKind::Bin { op, a, b })
    }
}
