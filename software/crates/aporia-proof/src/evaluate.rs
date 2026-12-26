//! Running a program once for a whole box of inputs.
//!
//! The shape is the scalar interpreter's: instructions in order, slots that a loop advances. What
//! flows through it are enclosures instead of numbers, so one pass says something about every input of
//! the box. Where the program does something an enclosure cannot follow, the answer is "not known",
//! with the reason, and never a guess.

use crate::gradient::{self, Gradient};
use crate::interval::{Interval, Reading};
use crate::value::{Arithmetic, Defined, Value, is_finite};
use aporia_ir::{
    Binop, BlockId, CmpOp, ConstraintKind, Id, Instr, InstrKind, Lit, Model, NumType, Operand, Unop,
};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// What makes two values the same number: the same operation on the same numbers.
type Origin = (&'static str, u64, u64);

/// How many origins are remembered. A long loop makes a new value at every step, and forgetting only
/// costs tightness.
const MOST_ORIGINS: usize = 50_000;

/// Integers beyond this are not all binary64 numbers.
const LARGEST_WHOLE: f64 = 9_007_199_254_740_992.0;

/// Why a box could not be judged, when it is not just that the enclosure was too wide.
pub const EXTERNAL: &str = "a value comes from a program, so there is no arithmetic here to follow";
pub const SINGLE: &str = "a value is in binary32, which is not supported yet";
pub const PASSES: &str = "how often a loop runs depends on an input that was not narrowed down";
pub const STEPS: &str = "the model takes more steps than one evaluation may";
pub const WHOLE: &str = "a whole number is divided, or grows beyond 2^53";

#[derive(Clone, Debug)]
struct Dual {
    value: Value,
    gradient: Gradient,
    /// The interpreter holds this one as an integer.
    whole: bool,
    /// Which value this is. Two with the same number are the same number for every input.
    identity: u64,
    /// "This is that value times the following", when it was made that way.
    product: Option<Rc<Product>>,
}

/// `of * by`, kept so that `e - k * e * dt` can be read as `e * (1 - k * dt)`.
#[derive(Clone, Debug)]
struct Product {
    of: Dual,
    by: Dual,
}

impl Dual {
    fn unknown() -> Self {
        Self {
            value: Value::ANY,
            gradient: None,
            whole: false,
            identity: 0,
            product: None,
        }
    }
}

/// What one evaluation found out about one rule.
#[derive(Clone, Debug)]
pub struct Judged {
    /// `Some(true)`: the rule holds for every input of the box. `Some(false)`: it is broken for every
    /// one. `None`: this evaluation cannot tell.
    pub verdict: Option<bool>,
    /// The left side minus the right side, for the rules that compare: its enclosure and its
    /// derivatives.
    pub difference: Option<(Interval, Vec<Interval>)>,
    pub reasons: BTreeSet<&'static str>,
    pub assumed_library: bool,
    pub steps: u64,
}

/// Evaluate `model` on `inputs` and judge its rule number `rule`.
#[must_use]
pub fn judge(
    model: &Model,
    rule: usize,
    inputs: &[Interval],
    reading: Reading,
    most_steps: u64,
    derivatives: bool,
) -> Judged {
    let mut machine = Machine {
        model,
        inputs,
        directions: if derivatives { inputs.len() } else { 0 },
        environment: vec![None; model.instrs.len()],
        slots: Vec::new(),
        arithmetic: Arithmetic::new(reading),
        steps: 0,
        identities: 0,
        origins: HashMap::new(),
        most_steps,
        lost: false,
        reasons: BTreeSet::new(),
    };
    for slot in &model.slots {
        let start = machine.operand(&slot.init);
        machine.slots.push(start);
    }
    machine.block(0);
    machine.conclude(rule)
}

struct Machine<'a> {
    model: &'a Model,
    inputs: &'a [Interval],
    /// How many derivatives are carried: one per input, or none.
    directions: usize,
    environment: Vec<Option<Dual>>,
    slots: Vec<Dual>,
    arithmetic: Arithmetic,
    steps: u64,
    /// How many identities were given out.
    identities: u64,
    origins: HashMap<Origin, u64>,
    most_steps: u64,
    /// The program could not be followed to its end, so no value of it means anything.
    lost: bool,
    reasons: BTreeSet<&'static str>,
}

impl Machine<'_> {
    fn conclude(mut self, rule: usize) -> Judged {
        let (verdict, difference) = if self.lost {
            (None, None)
        } else {
            self.rule(rule)
        };
        Judged {
            verdict: if self.lost { None } else { verdict },
            difference,
            reasons: self.reasons,
            assumed_library: self.arithmetic.assumed_library,
            steps: self.steps,
        }
    }

    fn rule(&mut self, rule: usize) -> (Option<bool>, Option<(Interval, Vec<Interval>)>) {
        let reading = self.arithmetic.reading;
        let (lhs, cmp, rhs, tolerance) = match &self.model.constraints[rule].kind {
            ConstraintKind::Finite { value } => {
                let v = self.operand(value).value;
                return (is_finite(v, reading), None);
            }
            ConstraintKind::Cmp {
                lhs,
                cmp,
                rhs,
                tolerance,
            } => (self.operand(lhs), *cmp, self.operand(rhs), *tolerance),
        };
        if cmp == CmpOp::EqApprox {
            return (self.close(lhs.value, rhs.value, tolerance), None);
        }
        let op = match cmp {
            CmpOp::Lt => Binop::Lt,
            CmpOp::Le => Binop::Le,
            CmpOp::Gt => Binop::Gt,
            _ => Binop::Ge,
        };
        let truth = crate::value::compare(op, lhs.value, rhs.value).range;
        let verdict = truth.is_point().then_some(truth == Interval::ONE);
        let gap = self.combine(Binop::Sub, &lhs, &rhs);
        let difference = match gap.gradient {
            Some(slopes) if !slopes.is_empty() => Some((gap.value.range, slopes)),
            _ => None,
        };
        (verdict, difference)
    }

    /// `|lhs - rhs| <= tolerance * max(|rhs|, 1)`, calculated the way the instrument does it.
    fn close(&mut self, lhs: Value, rhs: Value, tolerance: f64) -> Option<bool> {
        let tolerance = if tolerance == 0.0 { 1e-9 } else { tolerance };
        let a = &mut self.arithmetic;
        let gap = a.binary(Binop::Sub, lhs, rhs);
        let gap = a.unary(Unop::Abs, gap);
        let size = a.unary(Unop::Abs, rhs);
        let size = a.binary(Binop::Max, size, Value::point(1.0));
        let allowed = a.binary(Binop::Mul, Value::point(tolerance), size);
        let truth = crate::value::compare(Binop::Le, gap, allowed).range;
        truth.is_point().then_some(truth == Interval::ONE)
    }

    fn block(&mut self, id: BlockId) {
        let model = self.model;
        for &instruction in &model.blocks[id as usize].instrs {
            if self.lost {
                return;
            }
            self.instruction(instruction);
        }
    }

    fn give_up(&mut self, reason: &'static str) -> Dual {
        self.reasons.insert(reason);
        Dual::unknown()
    }

    fn instruction(&mut self, id: Id) -> Dual {
        self.steps += 1;
        if self.steps > self.most_steps {
            self.lost = true;
            return self.give_up(STEPS);
        }
        let model = self.model;
        let Some(instruction) = model.instrs.get(id as usize) else {
            return Dual::unknown();
        };
        let out = match &instruction.kind {
            InstrKind::For { trip, body } => {
                self.repeat(trip, *body);
                return Dual::unknown();
            }
            InstrKind::Write { slot, value } => {
                let value = self.operand(value);
                if let Some(place) = self.slots.get_mut(*slot as usize) {
                    *place = value;
                }
                return Dual::unknown();
            }
            InstrKind::Opaque => self.give_up(EXTERNAL),
            InstrKind::Bin { op, a, b } => {
                let (a, b) = (self.operand(a), self.operand(b));
                self.binary(*op, &a, &b, instruction)
            }
            InstrKind::Un { op, a } => {
                let a = self.operand(a);
                self.unary(*op, &a, instruction)
            }
            InstrKind::Call { builtin, args } => {
                let args: Vec<(Value, Gradient)> = args
                    .iter()
                    .map(|a| self.operand(a))
                    .map(|d| (d.value, d.gradient))
                    .collect();
                let values: Vec<Value> = args.iter().map(|a| a.0).collect();
                let value = self.arithmetic.call(*builtin, &values);
                let gradient = gradient::call(*builtin, &args, &value);
                self.stored(value, gradient, instruction, None)
            }
        };
        self.environment[id as usize] = Some(out.clone());
        out
    }

    fn repeat(&mut self, trip: &Operand, body: BlockId) {
        let passes = self.operand(trip).value;
        let first = passes.range.lo.trunc();
        if passes.defined != Defined::Everywhere || first != passes.range.hi.trunc() {
            self.lost = true;
            self.reasons.insert(PASSES);
            return;
        }
        let mut done = 0.0;
        while done < first && !self.lost {
            self.block(body);
            done += 1.0;
        }
    }

    /// The number of a value (value numbering). The program is deterministic, so what was made from the
    /// same numbers in the same way is the same number, in both readings.
    fn identify(&mut self, origin: Option<Origin>) -> u64 {
        self.identities += 1;
        let new = self.identities;
        match origin {
            Some(origin) if self.origins.len() < MOST_ORIGINS => {
                *self.origins.entry(origin).or_insert(new)
            }
            Some(origin) => self.origins.get(&origin).copied().unwrap_or(new),
            None => new,
        }
    }

    fn dual(
        &mut self,
        value: Value,
        gradient: Gradient,
        whole: bool,
        origin: Option<Origin>,
    ) -> Dual {
        Dual {
            value,
            gradient,
            whole,
            identity: self.identify(origin),
            product: None,
        }
    }

    fn combine(&mut self, op: Binop, a: &Dual, b: &Dual) -> Dual {
        let mut value = self.arithmetic.binary(op, a.value, b.value);
        if op == Binop::Mul && a.identity == b.identity && a.identity != 0 {
            let square = a.value.range.square(self.arithmetic.reading);
            value.range = value.range.meet(&square);
        }
        let gradient =
            gradient::binary(op, (&a.value, &a.gradient), (&b.value, &b.gradient), &value);
        let known = a.identity != 0 && b.identity != 0;
        let origin = known.then_some((op.name(), a.identity, b.identity));
        self.dual(value, gradient, false, origin)
    }

    /// An operation in the real numbers, where the distributive law holds: in `e - k * e * dt` both `e`
    /// are the same number, and `e * (1 - k * dt)` says so. Rounded arithmetic does not obey that law,
    /// so a computed reading never comes here.
    fn combine_exactly(&mut self, op: Binop, a: &Dual, b: &Dual) -> Dual {
        let mut plain = self.combine(op, a, b);
        match op {
            Binop::Mul => {
                let (inner, other) = if a.product.is_some() {
                    (a, b)
                } else if b.product.is_some() {
                    (b, a)
                } else if constant(b) {
                    (a, b)
                } else {
                    // `a` may be the constant, or neither is; then either may be what comes back.
                    (b, a)
                };
                let product = match &inner.product {
                    Some(p) => Product {
                        of: p.of.clone(),
                        by: self.combine(Binop::Mul, &p.by, other),
                    },
                    None => Product {
                        of: inner.clone(),
                        by: other.clone(),
                    },
                };
                plain.product = Some(Rc::new(product));
            }
            Binop::Add | Binop::Sub => {
                let Some((of, x, y)) = self.shared(a, b) else {
                    return plain;
                };
                let by = self.combine(op, &x, &y);
                let factored = self.combine(Binop::Mul, &of, &by);
                if factored.value.defined != Defined::Everywhere {
                    return plain;
                }
                plain.value.range = plain.value.range.meet(&factored.value.range);
                plain.gradient = match (plain.gradient, factored.gradient) {
                    (Some(p), Some(f)) => Some(p.iter().zip(&f).map(|(p, f)| p.meet(f)).collect()),
                    (p, f) => p.or(f),
                };
                // The chain is cut here: what follows is a new value, and the next step of a loop
                // factors it again.
            }
            _ => {}
        }
        plain
    }

    /// The factor two terms have in common, and what each multiplies it with.
    fn shared(&mut self, a: &Dual, b: &Dual) -> Option<(Dual, Dual, Dual)> {
        let one = Dual {
            value: Value::point(1.0),
            gradient: Some(vec![Interval::ZERO; self.directions]),
            whole: false,
            identity: 0,
            product: None,
        };
        let parts = |d: &Dual| match &d.product {
            Some(p) => vec![(d.clone(), one.clone()), (p.of.clone(), p.by.clone())],
            None => vec![(d.clone(), one.clone())],
        };
        for (of, x) in parts(a) {
            for (other, y) in parts(b) {
                if of.identity == other.identity && of.identity != 0 {
                    return Some((of, x, y));
                }
            }
        }
        None
    }

    fn binary(&mut self, op: Binop, a: &Dual, b: &Dual, instruction: &Instr) -> Dual {
        let kind = instruction.ty.num;
        let out = if self.arithmetic.reading == Reading::Exact {
            self.combine_exactly(op, a, b)
        } else {
            self.combine(op, a, b)
        };
        if kind == NumType::I64 && a.whole && b.whole {
            let exact = matches!(
                op,
                Binop::Add | Binop::Sub | Binop::Mul | Binop::Min | Binop::Max
            );
            if !exact || out.value.range.magnitude() > LARGEST_WHOLE {
                return self.give_up(WHOLE);
            }
            return Dual { whole: true, ..out };
        }
        if matches!(kind, NumType::F64 | NumType::Unit) {
            return out;
        }
        self.stored(out.value, out.gradient, instruction, None)
    }

    fn unary(&mut self, op: Unop, a: &Dual, instruction: &Instr) -> Dual {
        if let Unop::Cast(_) = op {
            return self.stored(a.value, a.gradient.clone(), instruction, None);
        }
        let value = self.arithmetic.unary(op, a.value);
        let gradient = gradient::unary(op, (&a.value, &a.gradient), &value);
        let origin = (a.identity != 0).then_some((op.name(), a.identity, 0));
        self.stored(value, gradient, instruction, origin)
    }

    /// Give a value the representation its instruction declares.
    fn stored(
        &mut self,
        value: Value,
        gradient: Gradient,
        instruction: &Instr,
        origin: Option<Origin>,
    ) -> Dual {
        match instruction.ty.num {
            NumType::F32 => self.give_up(SINGLE),
            NumType::I64 => {
                if value.range.magnitude() > LARGEST_WHOLE || value.defined != Defined::Everywhere {
                    return self.give_up(WHOLE);
                }
                self.dual(
                    Value::of(value.range.monotone(f64::trunc)),
                    None,
                    true,
                    None,
                )
            }
            NumType::Bool => {
                let truth = crate::value::compare(Binop::Ne, value, Value::point(0.0));
                self.dual(truth, None, false, None)
            }
            NumType::F64 | NumType::Unit => self.dual(value, gradient, false, origin),
        }
    }

    fn operand(&mut self, operand: &Operand) -> Dual {
        match operand {
            Operand::Lit(Lit::F32(_)) => self.give_up(SINGLE),
            Operand::Lit(literal) => {
                let value = Value::point(literal.as_f64().unwrap_or(f64::NAN));
                let slopes = Some(vec![Interval::ZERO; self.directions]);
                let bits = value.range.lo.to_bits();
                self.dual(
                    value,
                    slopes,
                    matches!(literal, Lit::I64(_)),
                    Some(("literal", bits, 0)),
                )
            }
            Operand::Param(i) => {
                let i = *i as usize;
                let (Some(range), Some(input)) = (self.inputs.get(i), self.model.params.get(i))
                else {
                    return Dual::unknown();
                };
                let mut slopes = vec![Interval::ZERO; self.directions];
                if let Some(own) = slopes.get_mut(i) {
                    *own = Interval::ONE;
                }
                Dual {
                    value: Value::of(*range),
                    gradient: Some(slopes),
                    whole: input.ty.num == NumType::I64,
                    // An input is the same number wherever it is read.
                    identity: u64::MAX - i as u64,
                    product: None,
                }
            }
            Operand::Slot(i) => self
                .slots
                .get(*i as usize)
                .cloned()
                .unwrap_or_else(Dual::unknown),
            Operand::Node(id) => match self.environment.get(*id as usize) {
                Some(Some(known)) => known.clone(),
                _ => self.instruction(*id),
            },
        }
    }
}

fn constant(d: &Dual) -> bool {
    d.value.range.is_point()
}
