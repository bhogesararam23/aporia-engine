//! `solve` with several unknowns: how many points of a box solve as many equations.
//!
//! Changes of sign cannot be counted in more than one dimension. The program runs Newton's method from a grid of
//! starting points, with the derivatives taken from small differences, and counts the different places at which it
//! settles. That can miss a solution that no start leads to, so it is a measurement like the others. The [`Meaning`]
//! beside the loop says what it is about, and `aporia prove` works from that.

use super::{Binder, Bound};
use crate::ast::SolveStmt;
use crate::units::Unit;
use aporia_ir::{
    Binop, Builtin, CmpOp, ConstraintId, ConstraintKind, InstrKind, Lit, Meaning, NumType, Operand,
    SlotId, Ty, Unop,
};

/// Starting points along each unknown, by how many there are.
const ALONG: [u32; 4] = [0, 0, 5, 3];
/// Steps of Newton's method from each start.
const STEPS: u32 = 24;
/// The difference from which a derivative is taken, as a share of the range.
const NUDGE: f64 = 1e-7;
/// A step of at most this share of the range has arrived, and two places closer than the other are one.
const ARRIVED: f64 = 1e-7;
const SAME: f64 = 1e-5;

/// An unknown of the system: where it is looked for, and its slots.
struct Wanted {
    unit: Unit,
    lo: f64,
    width: f64,
    /// Where it is, as a share of the range, and as itself.
    share: SlotId,
    value: SlotId,
}

/// The slots of the loop.
struct Search {
    unknowns: Vec<Wanted>,
    step: SlotId,
    found: SlotId,
    /// The places found, up to one more than are looked for.
    places: Vec<Vec<SlotId>>,
}

impl Binder {
    pub(super) fn system(&mut self, s: &SolveStmt) {
        let Some(search) = self.search(s) else {
            return;
        };
        let body = self.m.new_block();
        let outer = std::mem::replace(&mut self.block, body);
        let residuals = self.newton(s, &search);
        self.block = outer;
        let Some(residuals) = residuals else { return };
        let n = search.unknowns.len();
        let starts = (0..n).fold(STEPS, |all, _| all * ALONG[n]);
        self.emit(
            Ty::unit(),
            InstrKind::For {
                trip: Operand::Lit(Lit::I64(i64::from(starts))),
                body,
            },
        );
        let used = s.count == 1 && s.unknowns.iter().any(|u| self.read_names.contains(&u.name));
        let values = if used {
            self.solutions(s, &search)
        } else {
            Vec::new()
        };
        if s.count != 1 {
            for u in &s.unknowns {
                self.several.insert(u.name.clone(), s.count);
            }
        }
        let constraint = self.m.constraints.len() as ConstraintId;
        let counted = self.emit(
            Ty::dimensionless_f64(),
            InstrKind::Un {
                op: Unop::Cast(NumType::F64),
                a: Operand::Slot(search.found),
            },
        );
        let plural = if s.count == 1 { "" } else { "s" };
        let name = s.doc.clone().unwrap_or_else(|| {
            let each = s.unknowns.iter().zip(&search.unknowns);
            let ranges: Vec<String> = each
                .map(|(u, w)| format!("{} in [{}, {}]", u.name, w.lo, w.lo + w.width))
                .collect();
            format!("{} solution{plural} for {}", s.count, ranges.join(", "))
        });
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
        let unknowns = search.unknowns.iter();
        self.m.meanings.push(Meaning::System {
            body,
            unknowns: unknowns.map(|w| (w.value, w.lo, w.lo + w.width)).collect(),
            residuals,
            count: s.count,
            constraint,
            values,
        });
    }

    /// The ranges and the slots, or nothing after a message.
    fn search(&mut self, s: &SolveStmt) -> Option<Search> {
        let mut ranges = Vec::new();
        for (at, u) in s.unknowns.iter().enumerate() {
            let twice = s.unknowns[..at].iter().any(|other| other.name == u.name);
            if twice || self.scope.contains_key(&u.name) {
                self.error(format!("`{}` is already defined", u.name), u.name_span);
                return None;
            }
            let unit = self.unit_expr(u.unit.as_ref(), s.span).unwrap_or_default();
            let lo = self.constant_in(&u.lo, "a bound", unit)?;
            let hi = self.constant_in(&u.hi, "a bound", unit)?;
            if lo >= hi {
                let message = format!("the range of `{}` is empty: {lo} to {hi}", u.name);
                self.error(message, s.span);
                return None;
            }
            ranges.push((unit, lo, hi));
        }
        let pure = Unit::dimensionless();
        let step = self.hidden("step", pure, 0.0);
        let found = self.hidden("found", pure, 0.0);
        let unknowns: Vec<Wanted> = (s.unknowns.iter().zip(ranges))
            .map(|(u, (unit, lo, hi))| Wanted {
                unit,
                lo,
                width: hi - lo,
                share: self.hidden("share", pure, 0.0),
                value: self.hidden(&u.name, unit, lo),
            })
            .collect();
        let places = (0..=s.count)
            .map(|_| {
                let place = unknowns.iter();
                let units: Vec<Unit> = place.map(|w| w.unit).collect();
                units
                    .into_iter()
                    .map(|unit| self.hidden("place", unit, 0.0))
                    .collect()
            })
            .collect();
        Some(Search {
            unknowns,
            step,
            found,
            places,
        })
    }

    /// The body of the loop: one step of Newton's method, and the place it settled on at the last step from a start.
    /// What comes back are the differences of the two sides of each equation.
    fn newton(&mut self, s: &SolveStmt, search: &Search) -> Option<Vec<Operand>> {
        let n = search.unknowns.len();
        let zero = lit(0.0);
        let at = Operand::Slot(search.step);
        let phase = self.pure(Binop::Rem, at, lit(f64::from(STEPS)));
        let since = self.pure(Binop::Sub, at, phase);
        let start = self.pure(Binop::Div, since, lit(f64::from(STEPS)));
        let fresh = self.truth(Binop::Eq, phase, zero);
        let mut along = 1.0;
        for w in &search.unknowns {
            let side = f64::from(ALONG[n]);
            let here = self.pure(Binop::Div, start, lit(along));
            let whole = self.pure(Binop::Rem, here, lit(1.0));
            let here = self.pure(Binop::Sub, here, whole);
            let digit = self.pure(Binop::Rem, here, lit(side));
            let middle = self.pure(Binop::Add, digit, lit(0.5));
            let grid = self.pure(Binop::Div, middle, lit(side));
            let share = self.builtin(Builtin::Select, vec![fresh, grid, Operand::Slot(w.share)]);
            self.write(w.share, share);
            self.place(w, Operand::Slot(w.share));
            along *= side;
        }
        let residuals = self.differences(s, search)?;
        let told = self.diag.items.len();
        // The derivative of every difference in every unknown.
        let mut slopes = vec![Vec::new(); n];
        for w in &search.unknowns {
            let nudged = self.pure(Binop::Add, Operand::Slot(w.share), lit(NUDGE));
            self.place(w, nudged);
            let there = self.differences(s, search)?;
            for ((row, now), then) in slopes.iter_mut().zip(&residuals).zip(there) {
                let change = self.pure(Binop::Sub, then, *now);
                row.push(self.pure(Binop::Div, change, lit(NUDGE)));
            }
            self.place(w, Operand::Slot(w.share));
        }
        // What was said about the formulas the first time is enough.
        self.diag.items.truncate(told);

        // Cramer's rule.
        let whole = self.determinant(&slopes);
        let singular = self.truth(Binop::Eq, whole, zero);
        let safe = self.builtin(Builtin::Select, vec![singular, lit(1.0), whole]);
        let mut moves = Vec::new();
        for column in 0..n {
            let mut replaced = slopes.clone();
            for (row, now) in replaced.iter_mut().zip(&residuals) {
                row[column] = self.pure(Binop::Sub, zero, *now);
            }
            let top = self.determinant(&replaced);
            moves.push(self.pure(Binop::Div, top, safe));
        }
        self.settle(search, phase, singular, &moves);
        for (w, by) in search.unknowns.iter().zip(moves) {
            let next = self.pure(Binop::Add, Operand::Slot(w.share), by);
            let next = self.builtin(Builtin::Clamp, vec![next, zero, lit(1.0)]);
            self.write(w.share, next);
        }
        let next = self.pure(Binop::Add, at, lit(1.0));
        self.write(search.step, next);
        Some(residuals)
    }

    /// At the last step from a start: when it arrived somewhere that is not known yet, keep the place.
    fn settle(&mut self, search: &Search, phase: Operand, singular: Operand, moves: &[Operand]) {
        let last = self.truth(Binop::Eq, phase, lit(f64::from(STEPS - 1)));
        let regular = self.not(singular);
        let mut arrived = self.truth(Binop::And, last, regular);
        for by in moves {
            let size = self.size(Unit::dimensionless(), *by);
            let small = self.truth(Binop::Le, size, lit(ARRIVED));
            arrived = self.truth(Binop::And, arrived, small);
        }
        let found = Operand::Slot(search.found);
        let mut known = None;
        for (k, place) in search.places.iter().enumerate() {
            let mut same = self.truth(Binop::Lt, lit(k as f64), found);
            for (w, kept) in search.unknowns.iter().zip(place) {
                let apart = self.number(
                    w.unit,
                    Binop::Sub,
                    Operand::Slot(w.value),
                    Operand::Slot(*kept),
                );
                let apart = self.number(w.unit, Binop::Div, apart, lit(w.width));
                let size = self.size(w.unit, apart);
                let size = self.cast(size);
                let near = self.truth(Binop::Le, size, lit(SAME));
                same = self.truth(Binop::And, same, near);
            }
            known = Some(match known {
                None => same,
                Some(before) => self.truth(Binop::Or, before, same),
            });
        }
        let new = known.map_or(arrived, |known| {
            let unknown = self.not(known);
            self.truth(Binop::And, arrived, unknown)
        });
        let room = self.truth(Binop::Lt, found, lit(search.places.len() as f64));
        let add = self.truth(Binop::And, new, room);
        for (k, place) in search.places.iter().enumerate() {
            let next = self.truth(Binop::Eq, found, lit(k as f64));
            let here = self.truth(Binop::And, add, next);
            for (w, kept) in search.unknowns.iter().zip(place) {
                let args = vec![here, Operand::Slot(w.value), Operand::Slot(*kept)];
                let value = self.builtin_in(w.unit, Builtin::Select, args);
                self.write(*kept, value);
            }
        }
        let one = self.builtin(Builtin::Select, vec![add, lit(1.0), lit(0.0)]);
        let total = self.pure(Binop::Add, found, one);
        self.write(search.found, total);
    }

    /// The one solution, or no number where there is not one such place.
    fn solutions(&mut self, s: &SolveStmt, search: &Search) -> Vec<u32> {
        let unique = self.truth(Binop::Eq, Operand::Slot(search.found), lit(1.0));
        let unique = self.builtin(Builtin::Select, vec![unique, lit(1.0), lit(0.0)]);
        // 0 / 1 where there is one solution, and 0 / 0 where there is not.
        let none = self.pure(Binop::Div, lit(0.0), unique);
        let mut out = Vec::new();
        for ((u, w), kept) in s
            .unknowns
            .iter()
            .zip(&search.unknowns)
            .zip(&search.places[0])
        {
            let value = self.number(w.unit, Binop::Add, Operand::Slot(*kept), none);
            let bound = Bound {
                value,
                num: NumType::F64,
                unit: w.unit,
            };
            self.scope.insert(u.name.clone(), bound);
            if let Operand::Node(id) = value {
                out.push(id);
            }
        }
        out
    }

    /// The left side minus the right side of every equation, as pure numbers, where the unknowns are now.
    fn differences(&mut self, s: &SolveStmt, search: &Search) -> Option<Vec<Operand>> {
        for (u, w) in s.unknowns.iter().zip(&search.unknowns) {
            let bound = Bound {
                value: Operand::Slot(w.value),
                num: NumType::F64,
                unit: w.unit,
            };
            self.scope.insert(u.name.clone(), bound);
        }
        let mut out = Vec::new();
        for (lhs, rhs) in &s.equations {
            out.push(self.residual(lhs, rhs).map(|r| self.cast(r.value)));
        }
        for u in &s.unknowns {
            self.scope.remove(&u.name);
        }
        out.into_iter().collect()
    }

    /// Put an unknown at a share of its range.
    fn place(&mut self, w: &Wanted, share: Operand) {
        let part = self.number(w.unit, Binop::Mul, share, lit(w.width));
        let value = self.number(w.unit, Binop::Add, lit(w.lo), part);
        self.write(w.value, value);
    }

    /// Of at most three rows, by cofactors.
    fn determinant(&mut self, rows: &[Vec<Operand>]) -> Operand {
        if rows.len() == 1 {
            return rows[0][0];
        }
        let mut total = lit(0.0);
        for (column, first) in rows[0].iter().enumerate() {
            let rest: Vec<Vec<Operand>> = rows[1..]
                .iter()
                .map(|row| {
                    let kept = row.iter().enumerate().filter(|(c, _)| *c != column);
                    kept.map(|(_, v)| *v).collect()
                })
                .collect();
            let minor = self.determinant(&rest);
            let term = self.pure(Binop::Mul, *first, minor);
            let op = if column % 2 == 0 {
                Binop::Add
            } else {
                Binop::Sub
            };
            total = self.pure(op, total, term);
        }
        total
    }

    fn pure(&mut self, op: Binop, a: Operand, b: Operand) -> Operand {
        self.number(Unit::dimensionless(), op, a, b)
    }

    fn cast(&mut self, a: Operand) -> Operand {
        let op = Unop::Cast(NumType::F64);
        self.emit(Ty::dimensionless_f64(), InstrKind::Un { op, a })
    }

    fn not(&mut self, a: Operand) -> Operand {
        self.emit(Ty::boolean(), InstrKind::Un { op: Unop::Not, a })
    }

    fn size(&mut self, unit: Unit, a: Operand) -> Operand {
        self.emit(Ty::float(unit.dim), InstrKind::Un { op: Unop::Abs, a })
    }

    fn builtin(&mut self, builtin: Builtin, args: Vec<Operand>) -> Operand {
        self.builtin_in(Unit::dimensionless(), builtin, args)
    }

    fn builtin_in(&mut self, unit: Unit, builtin: Builtin, args: Vec<Operand>) -> Operand {
        self.emit(Ty::float(unit.dim), InstrKind::Call { builtin, args })
    }
}

fn lit(v: f64) -> Operand {
    Operand::Lit(Lit::F64(v))
}
