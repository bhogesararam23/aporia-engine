//! `solve`: how many numbers solve an equation.
//!
//! It is lowered to a loop that any interpreter can carry out: the unknown runs through its range in
//! equal steps, and the changes of sign are counted. That can miss two solutions between two steps, so
//! it is a measurement like the others. The [`Meaning`] beside it says what the loop is about, and
//! `aporia prove` works from that.

use super::{Binder, Bound};
use crate::ast::{Expr, FlowLine, Member, RequireKind, SolveStmt, Unknown};
use crate::units::Unit;
use aporia_ir::{
    Binop, BlockId, Builtin, CmpOp, ConstraintId, ConstraintKind, InstrKind, Lit, Meaning, NumType,
    Operand, Slot, SlotId, Ty, Unop,
};
use std::collections::HashSet;

/// What the loop over the range left behind.
struct Tried {
    body: BlockId,
    unknown: SlotId,
    found: SlotId,
    /// The difference of the two sides, or nothing where a message says why not.
    residual: Option<Bound>,
}

/// The slots that hold the stretch in which the sign changed.
struct Ends {
    unit: Unit,
    left: SlotId,
    right: SlotId,
    /// The place of the step before.
    before: SlotId,
    /// The sign of the difference at `left`.
    sign: Option<SlotId>,
}

/// Steps through the range.
const STEPS: u32 = 256;
/// Halvings of the stretch in which the sign changes, where the solution is used. Enough to reach the last
/// digit from any step of any range whose ends are of like size.
const HALVINGS: u32 = 80;

impl Binder {
    pub(super) fn solve(&mut self, s: &SolveStmt) {
        if self.in_loop {
            self.error("an equation cannot be asked about inside a loop", s.span);
            return;
        }
        let ([u], [(lhs, rhs)]) = (&s.unknowns[..], &s.equations[..]) else {
            self.system(s);
            return;
        };
        if self.lookup(&u.name).is_some() && self.scope.contains_key(&u.name) {
            self.error(format!("`{}` is already defined", u.name), u.name_span);
            return;
        }
        let unit = self.unit_expr(u.unit.as_ref(), s.span).unwrap_or_default();
        let (Some(lo), Some(hi)) = (
            self.constant_in(&u.lo, "a bound", unit),
            self.constant_in(&u.hi, "a bound", unit),
        ) else {
            return;
        };
        if lo >= hi {
            let message = format!("the range of `{}` is empty: {lo} to {hi}", u.name);
            self.error(message, s.span);
            return;
        }
        let used = s.count == 1 && self.read_names.contains(&u.name);
        if s.count != 1 {
            self.several.insert(u.name.clone(), s.count);
        }
        let Tried {
            body,
            unknown,
            found,
            residual,
        } = self.tried(u, (lhs, rhs), unit, (lo, hi), used);
        let Some(residual) = residual else { return };
        let halvings = if used { HALVINGS } else { 0 };
        self.emit(
            Ty::unit(),
            InstrKind::For {
                trip: Operand::Lit(Lit::I64(i64::from(STEPS + 1 + halvings))),
                body,
            },
        );
        let value = used.then(|| self.solution(&u.name, unit, found));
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
                s.count, u.name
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
            value,
        });
    }

    /// The body of the loop: the unknown takes its next value, the difference of the two sides is calculated there, and
    /// its changes of sign are counted. Where the solution is used, the stretch with the change is kept and halved.
    fn tried(
        &mut self,
        u: &Unknown,
        (lhs, rhs): (&Expr, &Expr),
        unit: Unit,
        (lo, hi): (f64, f64),
        used: bool,
    ) -> Tried {
        let unknown = self.hidden(&u.name, unit, lo);
        let step = self.hidden("step", Unit::dimensionless(), 0.0);
        let found = self.hidden("found", Unit::dimensionless(), 0.0);
        // Their slots follow `found`, which `solution` relies on.
        let ends = used.then(|| Ends {
            unit,
            left: self.hidden("left", unit, lo),
            right: self.hidden("right", unit, lo),
            before: self.hidden("before", unit, lo),
            sign: None,
        });

        let body = self.m.new_block();
        let outer = std::mem::replace(&mut self.block, body);
        let index = Operand::Slot(step);
        let width = (hi - lo) / f64::from(STEPS);
        let part = self.number(unit, Binop::Mul, index, Operand::Lit(Lit::F64(width)));
        let mut place = self.number(unit, Binop::Add, Operand::Lit(Lit::F64(lo)), part);
        // After the last step the unknown halves the stretch in which the sign changed.
        let sampling = ends.as_ref().map(|ends| {
            let last = Operand::Lit(Lit::F64(f64::from(STEPS)));
            let sampling = self.truth(Binop::Le, index, last);
            let middle = self.middle(unit, ends);
            place = self.choose(unit, sampling, place, middle);
            sampling
        });
        self.write(unknown, place);
        let bound = Bound {
            value: Operand::Slot(unknown),
            num: NumType::F64,
            unit,
        };
        self.scope.insert(u.name.clone(), bound);
        let residual = self.residual(lhs, rhs);
        self.scope.remove(&u.name);
        if let Some(residual) = residual {
            let sampled = ends.zip(sampling);
            self.count(residual, step, found, unknown, sampled);
        }
        self.block = outer;
        Tried {
            body,
            unknown,
            found,
            residual,
        }
    }

    /// The middle of the stretch in which the sign changed, or no number where there is not one such place.
    fn solution(&mut self, name: &str, unit: Unit, found: SlotId) -> u32 {
        // `found` is followed by the slots of [`Ends`].
        let ends = Ends {
            unit,
            left: found + 1,
            right: found + 2,
            before: found + 3,
            sign: None,
        };
        let middle = self.middle(unit, &ends);
        let one = Operand::Lit(Lit::F64(1.0));
        let pure = Unit::dimensionless();
        let unique = self.truth(Binop::Eq, Operand::Slot(found), one);
        let unique = self.emit(
            Ty::dimensionless_f64(),
            InstrKind::Un {
                op: Unop::Cast(NumType::F64),
                a: unique,
            },
        );
        // 0 / 1 where there is one solution, and 0 / 0 where there is not.
        let none = self.number(pure, Binop::Div, Operand::Lit(Lit::F64(0.0)), unique);
        let value = self.number(unit, Binop::Add, middle, none);
        let bound = Bound {
            value,
            num: NumType::F64,
            unit,
        };
        self.scope.insert(name.to_string(), bound);
        let Operand::Node(id) = value else {
            unreachable!("an addition is an instruction")
        };
        id
    }

    fn middle(&mut self, unit: Unit, ends: &Ends) -> Operand {
        let half = Operand::Lit(Lit::F64(0.5));
        let left = self.number(unit, Binop::Mul, Operand::Slot(ends.left), half);
        let right = self.number(unit, Binop::Mul, Operand::Slot(ends.right), half);
        self.number(unit, Binop::Add, left, right)
    }

    pub(super) fn truth(&mut self, op: Binop, a: Operand, b: Operand) -> Operand {
        self.emit(Ty::boolean(), InstrKind::Bin { op, a, b })
    }

    fn choose(&mut self, unit: Unit, truth: Operand, then: Operand, other: Operand) -> Operand {
        let kind = InstrKind::Call {
            builtin: Builtin::Select,
            args: vec![truth, then, other],
        };
        self.emit(Ty::float(unit.dim), kind)
    }

    /// Move the ends of the stretch: while sampling, to where the sign changed since the last step; after
    /// that, to the half in which it still changes.
    fn narrow(
        &mut self,
        residual: Bound,
        last: SlotId,
        unknown: SlotId,
        ends: &Ends,
        sampling: Operand,
    ) {
        let unit = ends.unit;
        let zero = Operand::Lit(Lit::F64(0.0));
        let square = residual.unit.mul(&residual.unit);
        let (x, left) = (Operand::Slot(unknown), Operand::Slot(ends.left));
        let right = Operand::Slot(ends.right);
        // The sign at the left end: it does not change while halving.
        let sign = ends.sign.expect("set by `count`");
        let at_left = Operand::Slot(sign);

        let both = self.number(square, Binop::Mul, Operand::Slot(last), residual.value);
        let crossed = self.truth(Binop::Lt, both, zero);
        let exact = self.truth(Binop::Eq, residual.value, zero);
        let mut low = self.choose(unit, exact, x, left);
        low = self.choose(unit, crossed, Operand::Slot(ends.before), low);
        let mut high = self.choose(unit, exact, x, right);
        high = self.choose(unit, crossed, x, high);
        let kept = self.choose(residual.unit, exact, zero, at_left);
        let found_sign = self.choose(residual.unit, crossed, Operand::Slot(last), kept);

        let against = self.number(square, Binop::Mul, residual.value, at_left);
        let same = self.truth(Binop::Gt, against, zero);
        let opposite = self.truth(Binop::Lt, against, zero);
        let on_root = self.truth(Binop::Eq, residual.value, zero);
        let up = self.choose(unit, same, x, left);
        let halved_left = self.choose(unit, on_root, x, up);
        let down = self.choose(unit, opposite, x, right);
        let halved_right = self.choose(unit, on_root, x, down);

        let left = self.choose(unit, sampling, low, halved_left);
        let right = self.choose(unit, sampling, high, halved_right);
        let sign_now = self.choose(residual.unit, sampling, found_sign, at_left);
        self.write(ends.left, left);
        self.write(ends.right, right);
        self.write(sign, sign_now);
        self.write(ends.before, x);
    }

    /// The left side minus the right side, as a real number.
    pub(super) fn residual(&mut self, lhs: &Expr, rhs: &Expr) -> Option<Bound> {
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
    fn count(
        &mut self,
        residual: Bound,
        step: SlotId,
        found: SlotId,
        unknown: SlotId,
        sampled: Option<(Ends, Operand)>,
    ) {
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
        if let Some((mut ends, sampling)) = sampled {
            let before = Operand::Slot(found);
            total = self.choose(pure, sampling, total, before);
            ends.sign = Some(self.hidden("sign", residual.unit, 0.0));
            self.narrow(residual, last, unknown, &ends, sampling);
        }
        self.write(found, total);
        self.write(last, residual.value);
        let next = self.number(pure, Binop::Add, Operand::Slot(step), one);
        self.write(step, next);
    }

    pub(super) fn number(&mut self, unit: Unit, op: Binop, a: Operand, b: Operand) -> Operand {
        self.emit(Ty::float(unit.dim), InstrKind::Bin { op, a, b })
    }

    pub(super) fn write(&mut self, slot: SlotId, value: Operand) {
        self.emit(Ty::unit(), InstrKind::Write { slot, value });
    }

    /// A slot that is no state of the model, so it is neither an output nor a name.
    pub(super) fn hidden(&mut self, name: &str, unit: Unit, start: f64) -> SlotId {
        let id = self.m.slots.len() as SlotId;
        self.m.slots.push(Slot {
            name: format!("{name}#solve{id}"),
            ty: Ty::float(unit.dim),
            init: Operand::Lit(Lit::F64(start)),
        });
        id
    }
}

/// Every name that a formula of the model reads. The formulas of an equation do not count for its own
/// unknown, which is what they are about.
pub(super) fn read_names(members: &[Member]) -> HashSet<String> {
    let mut out = HashSet::new();
    for member in members {
        let mut own = HashSet::new();
        for e in formulas(member) {
            names(e, &mut own);
        }
        if let Member::Solve(s) = member {
            for u in &s.unknowns {
                own.remove(&u.name);
            }
        }
        out.extend(own);
    }
    out
}

fn formulas(member: &Member) -> Vec<&Expr> {
    match member {
        Member::State(d) => vec![&d.init],
        Member::Let(d) => vec![&d.value],
        Member::Advance(s) => vec![&s.value],
        Member::Watch(w) => vec![&w.value],
        Member::Require(r) => match &r.kind {
            RequireKind::Predicate { value, tolerance } => {
                std::iter::once(value).chain(tolerance.as_ref()).collect()
            }
            RequireKind::InRange { value, lo, hi, .. } => vec![value, lo, hi],
        },
        Member::Solve(s) => s.formulas().collect(),
        Member::Loop(l) => std::iter::once(&l.trip)
            .chain(l.body.iter().flat_map(formulas))
            .collect(),
        Member::Flow(f) => std::iter::once(&f.duration)
            .chain(f.body.iter().map(|line| match line {
                FlowLine::Let(d) => &d.value,
                FlowLine::Rate { value, .. } => value,
            }))
            .collect(),
        _ => Vec::new(),
    }
}

fn names(e: &Expr, out: &mut HashSet<String>) {
    let mut pending = vec![e];
    while let Some(e) = pending.pop() {
        match e {
            Expr::Ident { name, .. } => {
                out.insert(name.clone());
            }
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                pending.extend([&**lhs, &**rhs]);
            }
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. }
            | Expr::Shaped { expr, .. } => pending.push(expr),
            Expr::Call { args, .. } => pending.extend(args),
            Expr::If {
                condition,
                then,
                other,
                ..
            } => pending.extend([&**condition, &**then, &**other]),
            Expr::Array { items, .. } => pending.extend(items),
            Expr::Index { base, indices, .. } => {
                pending.push(base);
                pending.extend(indices);
            }
            Expr::Series { from, to, body, .. } => pending.extend([&**from, &**to, &**body]),
            Expr::Lit { .. } | Expr::Quantity { .. } => {}
        }
    }
}
