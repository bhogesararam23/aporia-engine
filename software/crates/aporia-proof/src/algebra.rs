//! Proofs by algebra, for the rules interval arithmetic cannot settle: those whose two sides meet.
//!
//! The program is run once with formulas instead of numbers. Each value is a quotient of two
//! polynomials in the inputs, with fractions as coefficients, and in some further quantities: `sin u`
//! or `sqrt u` counts as a variable of its own with a known range, and with what is known about it
//! (`sqrt(u)^2 = u`, `sin^2 + cos^2 = 1`). The rule then says something about the sign of one
//! polynomial, and [`crate::exact::sign`], the repeated factors and [`crate::squares`] decide that.
//!
//! This is about the real numbers only. Rounded arithmetic does not obey these laws.

use crate::evaluate::Goal;
use crate::exact::{Form, Rational, Side, Sign, Variable, Written, sign};
use crate::interval::{Interval, Reading};
use crate::prove::Method;
use crate::squares::{self, Summand};
use crate::value::{Arithmetic, Defined, Value};
use aporia_ir::{
    Binop, BlockId, Builtin, Claim, CmpOp, Guard, Id, InstrKind, Lit, Meaning, Model, NumType,
    Operand, Unop,
};
use std::collections::HashMap;
use std::rc::Rc;

/// Parts of the box that are looked at for the sign of a polynomial: of a divisor, and of the rule.
pub const PARTS_ON_THE_WAY: usize = 32;
const PARTS_AT_THE_END: usize = 400;
/// Instructions one run may take. Formulas are slower than numbers.
const MOST_STEPS: u64 = 100_000;
/// A power of a number with more digits (to the base 2^32) than this is not written out.
const LONGEST_NUMBER: u64 = 2000;
/// Absolute values whose sign is open are tried both ways, and each doubles the work.
const MOST_OPEN_SIGNS: usize = 4;

/// What came of an attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attempt {
    Decided(bool, Method),
    /// The rule is about a polynomial, and its sign on this box was not found.
    Open,
    /// The program does something that is not followed here.
    NotAlgebra,
    /// An exponent or a number of rounds is an input that is not one number on this box.
    NotFixed,
}

/// What was hard to find and is easy to check: how to write the polynomials that were decided.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Help {
    /// The variables after the inputs: which function, and of which polynomial.
    pub variables: Vec<(&'static str, Written)>,
    /// A polynomial as `first^2 * second`.
    pub squares: Vec<(Written, Written)>,
    /// A polynomial that is never negative, the variables it has, and a decomposition of it.
    pub sums: Vec<(Written, Vec<Variable>, Vec<Summand>)>,
    /// Where a sum holds everywhere: what is squared in it, in the variables of the polynomial. For Lean.
    pub squared: Vec<Written>,
}

/// A quotient whose divisor was shown to be positive on the box.
#[derive(Clone, Debug)]
pub struct Quotient {
    pub top: Rc<Form>,
    pub bottom: Rc<Form>,
    /// The interpreter holds this one as an integer.
    pub whole: bool,
}

impl Quotient {
    pub fn of(top: Form) -> Self {
        Self {
            top: Rc::new(top),
            bottom: Rc::new(Form::one()),
            whole: false,
        }
    }

    fn number(v: &Rational) -> Self {
        Self::of(Form::number(v))
    }

    fn whole(self) -> Self {
        Self {
            whole: true,
            ..self
        }
    }

    pub fn as_number(&self) -> Option<Rational> {
        self.top.as_number()?.over(&self.bottom.as_number()?)
    }
}

/// What the inputs are on a box, for the formulas.
///
/// Mostly each is a variable with a range. Where something is known between them it is written in: with
/// `a <= b` the input `b` is `a + d`, where `d` is not negative, and `d` takes the place of `b`.
#[derive(Clone, Debug)]
pub struct Region {
    pub ranges: Vec<Interval>,
    /// Which ends are left out.
    pub ends: Vec<[bool; 2]>,
    /// What an input is, where it is not the variable of its number.
    pub taken: Vec<Option<Form>>,
    /// The variables that stand for a distance already. Writing another one in for them would forget that they are
    /// not negative.
    distances: Vec<bool>,
    /// Forms that are not negative here, or with `true` more than zero, and that are not written in.
    known: Vec<(Form, bool)>,
}

impl Region {
    pub fn new(inputs: &[Interval], ends: Vec<[bool; 2]>) -> Self {
        let mut out = Self {
            ranges: inputs.to_vec(),
            ends,
            taken: vec![None; inputs.len()],
            distances: vec![false; inputs.len()],
            known: Vec::new(),
        };
        for i in 0..inputs.len() {
            let range = inputs[i];
            if range.lo == f64::NEG_INFINITY && range.hi.is_finite() {
                // Only an upper end may be missing, so this one is counted downwards.
                out.taken[i] = Some(Form::variable(i).neg());
                out.ranges[i] = range.neg();
                out.ends[i].reverse();
            }
        }
        out
    }

    /// The box where one of its variables is `end`.
    fn face(&self, variable: usize, end: f64) -> Self {
        let mut out = self.clone();
        out.ranges[variable] = Interval::point(end);
        out.ends[variable] = [false, false];
        out
    }

    /// The same inputs with `form >= 0` written in, by an input that `form` is linear in. With `strict` it is more
    /// than zero. The new box may hold more than the old one, never less.
    fn with(&self, form: &Form, strict: bool, input: usize) -> Option<Self> {
        if self.ranges[input].is_point() || self.distances[input] {
            return None;
        }
        let parts = form.along(input);
        let [rest, factor] = &parts[..] else {
            return None;
        };
        let factor = factor.as_number()?;
        if factor.is_zero() {
            return None;
        }
        // form = rest + factor * v, and it is the new variable d: v = (d - rest) / factor.
        let is = Form::variable(input)
            .minus(rest)
            .scaled(&Rational::one().over(&factor)?);
        let mut out = self.clone();
        for (i, taken) in out.taken.iter_mut().enumerate() {
            let before = match taken {
                Some(before) => before.clone(),
                None if i == input => Form::variable(i),
                None => continue,
            };
            *taken = Some(before.with(input, &is)?);
        }
        for (form, _) in &mut out.known {
            *form = form.with(input, &is)?;
        }
        let most = form.enclosed(&self.ranges).hi;
        if most.is_nan() || most < 0.0 {
            return None;
        }
        out.ranges[input] = Interval::new(0.0, most);
        out.ends[input] = [strict, false];
        out.distances[input] = true;
        Some(out)
    }

    /// The same box, on which `form >= 0` is known. With `strict` it is more than zero.
    fn knowing(&self, form: Form, strict: bool) -> Self {
        let mut out = self.clone();
        out.known.push((form, strict));
        out
    }
}

/// Decide a goal for every input of the box.
pub fn decide(model: &Model, goal: &Goal, region: &Region) -> (Attempt, Help) {
    let none = Help::default();
    let Some(mut run) = Algebra::new(model, region) else {
        return (Attempt::NotAlgebra, none);
    };
    let attempt = run.block(0).and_then(|()| run.conclude(goal));
    let attempt = attempt.unwrap_or(if run.not_fixed {
        Attempt::NotFixed
    } else {
        Attempt::NotAlgebra
    });
    // On the way to an end of the box what is known may stop being true.
    if attempt != Attempt::Open || !region.known.is_empty() {
        return (attempt, run.help);
    }
    at_an_end(&mut run, goal, region).unwrap_or((Attempt::Open, none))
}

/// The left side minus the right side of a goal, enclosed after everything that cancels has done so.
pub fn difference(model: &Model, goal: &Goal, region: &Region) -> Option<Interval> {
    let mut run = Algebra::new(model, region)?;
    run.block(0)?;
    let gap = run.gap(goal.claim()?)?;
    run.enclosed(&gap)
}

/// A goal as "this form is not negative", or with `true` "is positive". `None` where it says something else.
fn wanted(run: &mut Algebra<'_>, goal: &Goal) -> Option<(Form, bool)> {
    let claim = goal.claim()?;
    let gap = run.gap(claim)?;
    if !run.absolute.is_empty() {
        return None;
    }
    let (up, strict) = match claim.cmp {
        CmpOp::Gt => (true, true),
        CmpOp::Ge => (true, false),
        CmpOp::Lt => (false, true),
        CmpOp::Le => (false, false),
        CmpOp::EqApprox => return None,
    };
    // The opposite of `a <= b` is `a > b`.
    let (up, strict) = (up != claim.negated, strict != claim.negated);
    let form = if up {
        (*gap.top).clone()
    } else {
        gap.top.neg()
    };
    Some((form, strict))
}

/// How many ways of writing the other goals in are tried.
const MOST_WAYS: usize = 12;

/// Show that one goal holds wherever the others do not. That is enough, because one of them has to.
///
/// That a goal does not hold is an inequality as well, and it is written into the inputs. Of the three sides of a
/// triangle this makes `a = y + z, b = x + z, c = x + y`, which is Ravi's substitution.
pub fn given_the_others(
    model: &Model,
    goals: &[Goal],
    verdicts: &[Option<bool>],
    region: &Region,
) -> Option<(Method, Help)> {
    let open: Vec<&Goal> = goals
        .iter()
        .zip(verdicts)
        .filter(|(_, v)| v.is_none())
        .map(|(g, _)| g)
        .collect();
    let mut ways = MOST_WAYS;
    for (at, goal) in open.iter().enumerate() {
        let others: Vec<&Goal> = open
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != at)
            .map(|(_, g)| *g)
            .collect();
        if let Some(found) = written_in(model, goal, &others, region, &mut ways) {
            return Some(found);
        }
    }
    None
}

/// That a goal does not hold, as a form of the inputs that is not negative, or with `true` more than zero.
fn denial(model: &Model, goal: &Goal, region: &Region) -> Option<(Form, bool)> {
    let mut run = Algebra::new(model, region)?;
    // Only what the condition is made of is calculated. Whether `sqrt(x - y)` exists is what `x >= y` is to say.
    if !model.slots.is_empty() {
        run.block(0)?;
    }
    let (form, strict) = wanted(&mut run, goal)?;
    let further = run.ranges.len() > run.inputs;
    // Only what is about the inputs themselves can be written into them.
    let plain = form.variables().iter().all(|v| *v < run.inputs);
    (plain && (!further || run.relations.is_empty())).then(|| (form.neg(), !strict))
}

fn written_in(
    model: &Model,
    goal: &Goal,
    others: &[&Goal],
    region: &Region,
    ways: &mut usize,
) -> Option<(Method, Help)> {
    let Some((next, rest)) = others.split_first() else {
        if *ways == 0 {
            return None;
        }
        *ways -= 1;
        return match decide(model, goal, region) {
            (Attempt::Decided(true, method), help) => Some((method, help)),
            _ => None,
        };
    };
    if let Some((form, strict)) = denial(model, next, region) {
        let mut linear = false;
        for input in form.variables() {
            // Where the goal holds nothing has to be shown, so it is taken not to.
            let Some(narrower) = region.with(&form, strict, input) else {
                continue;
            };
            linear = true;
            if let Some(mut found) = written_in(model, goal, rest, &narrower, ways) {
                found.0 = found.0.max(Method::Given);
                return Some(found);
            }
        }
        // `x^2 + y^2 <= 4` cannot be written into an input. It is known all the same.
        if !linear {
            let there = region.knowing(form, strict);
            if let Some(mut found) = written_in(model, goal, rest, &there, ways) {
                found.0 = found.0.max(Method::Given);
                return Some(found);
            }
        }
    }
    // What is not needed may be left out.
    written_in(model, goal, rest, region, ways)
}

/// `form = factor * known + rest`, for every factor that lets a term of `known` disappear.
fn shares(form: &Form, known: &Form) -> Vec<(Rational, Form)> {
    let mut out: Vec<(Rational, Form)> = Vec::new();
    for (monomial, there) in known.terms().filter(|(m, _)| !m.is_empty()) {
        let same = form.terms().find(|(m, _)| *m == monomial);
        let factor = same.and_then(|(_, here)| here.over(there));
        if let Some(factor) = factor
            && out.iter().all(|(f, _)| *f != factor)
        {
            let rest = form.minus(&known.scaled(&factor));
            out.push((factor, rest));
        }
    }
    out
}

/// Where the left side minus the right side only rises, or only falls, with an input, the goal is
/// decided by one end of it.
fn at_an_end(run: &mut Algebra<'_>, goal: &Goal, region: &Region) -> Option<(Attempt, Help)> {
    let claim = goal.claim()?;
    if claim.cmp == CmpOp::EqApprox || !run.absolute.is_empty() {
        return None;
    }
    let below = matches!(claim.cmp, CmpOp::Lt | CmpOp::Le) != claim.negated;
    let gap = run.gap(claim)?;
    for (at, range) in region.ranges.iter().enumerate() {
        if range.is_point() {
            continue;
        }
        let Some(slope) = run.derivative(&gap, at) else {
            continue;
        };
        let sign = run.sign(&slope.top, PARTS_ON_THE_WAY);
        let rises = match sign {
            Some(Sign::Positive | Sign::NotNegative) => true,
            Some(Sign::Negative | Sign::NotPositive) => false,
            None => continue,
        };
        let steep = matches!(sign, Some(Sign::Positive | Sign::Negative));
        for truth in [true, false] {
            // Whether the end where the gap is largest speaks for this verdict.
            let largest = below == truth;
            let upper = largest == rises;
            let end = if upper { range.hi } else { range.lo };
            if end.is_infinite() {
                continue;
            }
            let face = region.face(at, end);
            // An end that is left out is where a strict inequality may become an equality.
            let left_out = steep && region.ends[at][usize::from(upper)];
            let there = if truth && left_out {
                Goal::Claim(weaker(claim))
            } else {
                *goal
            };
            if let (Attempt::Decided(found, how), help) = decide(run.model, &there, &face)
                && found == truth
            {
                let decided = Attempt::Decided(truth, how.max(Method::Slope));
                return Some((decided, help));
            }
        }
    }
    None
}

/// `a < 0` for `-a`.
fn opposite_way(cmp: CmpOp) -> CmpOp {
    match cmp {
        CmpOp::Lt => CmpOp::Gt,
        CmpOp::Le => CmpOp::Ge,
        CmpOp::Gt => CmpOp::Lt,
        CmpOp::Ge => CmpOp::Le,
        CmpOp::EqApprox => CmpOp::EqApprox,
    }
}

/// The same comparison with equality allowed.
fn weaker(claim: &Claim) -> Claim {
    let cmp = match (claim.cmp, claim.negated) {
        (CmpOp::Lt, false) => CmpOp::Le,
        (CmpOp::Gt, false) => CmpOp::Ge,
        // "Not at most" is "more than", and that becomes "not less than".
        (CmpOp::Le, true) => CmpOp::Lt,
        (CmpOp::Ge, true) => CmpOp::Gt,
        (same, _) => same,
    };
    Claim { cmp, ..*claim }
}

pub struct Algebra<'a> {
    model: &'a Model,
    /// The inputs, and after them the quantities that count as variables.
    ranges: Vec<Interval>,
    sides: Vec<Side>,
    inputs: usize,
    environment: Vec<Option<Quotient>>,
    /// See [`Model::guards`].
    guards: Vec<Option<Guard>>,
    pub slots: Vec<Quotient>,
    /// Which variable stands for a function of a formula.
    atoms: HashMap<(&'static str, Form), Variable>,
    /// "This variable to this power is that formula."
    relations: Vec<(Variable, u32, Form)>,
    /// "This variable is that formula or its opposite, whichever is not negative."
    absolute: Vec<(Variable, Form)>,
    /// Which function of what a variable stands for, so that it can be differentiated.
    functions: HashMap<Variable, (Unop, Quotient)>,
    not_fixed: bool,
    /// The variables without a largest value: they start at the lower end of their side.
    unbounded: Vec<Variable>,
    /// Instructions whose value belongs to a round of a loop that was not carried out one by one.
    pub gone: Vec<Id>,
    /// What one input is taken for: another formula, or nothing at all, so that whatever needs it fails.
    pub instead: Option<(usize, Option<Form>)>,
    /// See [`Region`].
    taken: Vec<Option<Form>>,
    ends: Vec<[bool; 2]>,
    known: Vec<(Form, bool)>,
    pub help: Help,
    steps: u64,
}

impl<'a> Algebra<'a> {
    pub fn new(model: &'a Model, region: &Region) -> Option<Self> {
        let mut out = Self {
            model,
            ranges: Vec::new(),
            sides: Vec::new(),
            inputs: region.ranges.len(),
            environment: vec![None; model.instrs.len()],
            guards: model.guards(),
            slots: Vec::new(),
            atoms: HashMap::new(),
            relations: Vec::new(),
            absolute: Vec::new(),
            functions: HashMap::new(),
            not_fixed: false,
            unbounded: Vec::new(),
            gone: Vec::new(),
            instead: None,
            taken: region.taken.clone(),
            ends: region.ends.clone(),
            known: Vec::new(),
            help: Help::default(),
            steps: 0,
        };
        for range in &region.ranges {
            match (range.lo.is_finite(), range.hi.is_finite()) {
                (true, _) => out.quantity(*range)?,
                _ => out.unlimited(None),
            };
        }
        out.help.variables.clear();
        for (form, strict) in &region.known {
            let form = out.at_the_points(form)?;
            out.known.push((form, *strict));
        }
        for slot in &model.slots {
            let start = out.operand(&slot.init)?;
            out.slots.push(start);
        }
        Some(out)
    }

    /// A new variable with this range.
    fn quantity(&mut self, range: Interval) -> Option<Variable> {
        if range.hi == f64::INFINITY && range.lo.is_finite() {
            return Some(self.unlimited(Some(&Rational::of(range.lo)?)));
        }
        self.sides
            .push((Rational::of(range.lo)?, Rational::of(range.hi)?));
        // Until somebody says what it stands for.
        self.help.variables.push(("", Written::new()));
        self.ranges.push(range);
        Some(self.ranges.len() - 1)
    }

    /// A new variable for a number that is at least `lo` and as large as you like, or for any number.
    pub fn unlimited(&mut self, lo: Option<&Rational>) -> Variable {
        let start = lo.cloned().unwrap_or_else(Rational::zero);
        let low = lo.map_or(f64::NEG_INFINITY, |lo| lo.enclosed().lo);
        self.ranges.push(Interval::new(low, f64::INFINITY));
        self.sides.push((start.clone(), start));
        self.help.variables.push(("", Written::new()));
        let which = self.ranges.len() - 1;
        if lo.is_some() {
            self.unbounded.push(which);
        }
        which
    }

    /// Every step of a loop's body, or of the program. `None` when something cannot be followed.
    pub fn block(&mut self, id: BlockId) -> Option<()> {
        let model = self.model;
        for &instruction in &model.blocks.get(id as usize)?.instrs {
            // What only one side of `if` needs is looked at when that side is taken.
            if self
                .guards
                .get(instruction as usize)
                .is_some_and(Option::is_some)
            {
                self.environment[instruction as usize] = None;
                continue;
            }
            self.instruction(instruction)?;
        }
        Some(())
    }

    /// Follow one instruction. What has no value of its own, such as a loop, gives zero.
    pub fn instruction(&mut self, id: Id) -> Option<Quotient> {
        self.steps += 1;
        if self.steps > MOST_STEPS {
            return None;
        }
        let model = self.model;
        let instruction = model.instrs.get(id as usize)?;
        // A solution is no polynomial in the inputs, and the instructions that halve towards it are not followed.
        if model.solution(id).is_some() {
            return None;
        }
        let out = match &instruction.kind {
            InstrKind::For { body, .. } if model.meaning(*body).is_some() => {
                // The solution of a differential equation is hardly ever a polynomial.
                let samples = matches!(
                    model.meaning(*body),
                    Some(Meaning::Equation { .. } | Meaning::System { .. })
                );
                return samples.then(|| Quotient::of(Form::zero()));
            }
            InstrKind::For { trip, body } => {
                let Some(trip) = self.operand(trip)?.as_number() else {
                    self.not_fixed = true;
                    return None;
                };
                let trip = if trip.is_negative() {
                    0
                } else {
                    trip.floor().as_whole()?
                };
                for _ in 0..trip {
                    self.block(*body)?;
                }
                return Some(Quotient::of(Form::zero()));
            }
            InstrKind::Write { slot, value } => {
                let value = self.operand(value)?;
                *self.slots.get_mut(*slot as usize)? = value;
                return Some(Quotient::of(Form::zero()));
            }
            InstrKind::Opaque => return None,
            InstrKind::Bin { op, a, b } => {
                let (a, b) = (self.operand(a)?, self.operand(b)?);
                let whole = instruction.ty.num == NumType::I64 && a.whole && b.whole;
                if whole && *op == Binop::Div {
                    return None;
                }
                let out = self.binary(*op, &a, &b)?;
                if whole { out.whole() } else { out }
            }
            InstrKind::Un { op, a } => {
                let a = self.operand(a)?;
                self.unary(*op, &a)?
            }
            InstrKind::Call {
                builtin: Builtin::Select,
                args,
            } => {
                let condition = self.operand(&args[0])?.as_number()?;
                self.operand(&args[if condition.is_zero() { 2 } else { 1 }])?
            }
            InstrKind::Call { builtin, args } => {
                let args: Option<Vec<Quotient>> = args.iter().map(|a| self.operand(a)).collect();
                self.call(*builtin, &args?)?
            }
        };
        let out = match instruction.ty.num {
            NumType::F32 => return None,
            NumType::I64 if !out.whole => {
                let v = out.as_number()?;
                let size = v.size().floor();
                Quotient::number(&if v.is_negative() { size.neg() } else { size }).whole()
            }
            _ => out,
        };
        self.environment[id as usize] = Some(out.clone());
        Some(out)
    }

    pub fn operand(&mut self, operand: &Operand) -> Option<Quotient> {
        match operand {
            Operand::Lit(Lit::F32(_)) => None,
            Operand::Lit(literal) => {
                let out = Quotient::number(&Rational::of(literal.as_f64()?)?);
                Some(if matches!(literal, Lit::I64(_)) {
                    out.whole()
                } else {
                    out
                })
            }
            Operand::Param(i) => {
                let i = *i as usize;
                let range = self.ranges.get(i).filter(|_| i < self.inputs)?;
                let instead = self.instead.as_ref().filter(|(which, _)| *which == i);
                let out = Quotient::of(if let Some((_, formula)) = instead {
                    formula.clone()?
                } else if let Some(formula) = &self.taken[i] {
                    self.at_the_points(formula)?
                } else if range.is_point() {
                    Form::number(&self.sides[i].0)
                } else {
                    Form::variable(i)
                });
                let whole = self.model.params.get(i)?.ty.num == NumType::I64;
                Some(if whole { out.whole() } else { out })
            }
            Operand::Slot(i) => self.slots.get(*i as usize).cloned(),
            Operand::Node(id) if self.gone.contains(id) => None,
            Operand::Node(id) => match self.environment.get(*id as usize) {
                Some(Some(known)) => Some(known.clone()),
                _ => self.instruction(*id),
            },
        }
    }

    /// The formula with a number for each variable that has only one.
    fn at_the_points(&self, form: &Form) -> Option<Form> {
        let mut out = form.clone();
        for which in form.variables() {
            if self.ranges[which].is_point() {
                out = out.with(which, &Form::number(&self.sides[which].0))?;
            }
        }
        Some(out)
    }

    /// Use what is known about the further quantities, so that equal formulas look equal.
    fn reduced(&self, form: &Form) -> Option<Form> {
        let mut out = form.clone();
        for _ in 0..=self.relations.len() {
            let mut again = false;
            for (which, power, is) in &self.relations {
                if out.degree_in(*which) < *power {
                    continue;
                }
                again = true;
                let mut next = Form::zero();
                let mut higher = Form::one();
                for (i, part) in out.along(*which).iter().enumerate() {
                    let left = i as u32 % power;
                    if i > 0 && left == 0 {
                        higher = higher.times(is)?;
                    }
                    let low = Form::variable(*which).power(left)?;
                    next = next.plus(&part.times(&higher)?.times(&low)?);
                }
                out = next;
            }
            if !again {
                break;
            }
        }
        Some(out)
    }

    fn sign_without_squares(&self, form: &Form, parts: usize) -> Option<Sign> {
        let (square, rest) = form.without_squares()?;
        if square.as_number().is_some() {
            return None;
        }
        Some(match self.sign_on_sides(&rest, parts)? {
            Sign::Positive | Sign::NotNegative => Sign::NotNegative,
            Sign::Negative | Sign::NotPositive => Sign::NotPositive,
        })
    }

    pub fn sign(&self, form: &Form, parts: usize) -> Option<Sign> {
        let form = self.reduced(form)?;
        let plain = |form: &Form| self.strictly(form, self.sign_or_zero(form, parts), parts);
        let found = plain(&form);
        if self.known.is_empty() || matches!(found, Some(Sign::Positive | Sign::Negative)) {
            return found;
        }
        self.with_what_is_known(&form, plain).or(found)
    }

    /// The sign of `c * known + rest`, where the rest has the same one.
    fn with_what_is_known(
        &self,
        form: &Form,
        plain: impl Fn(&Form) -> Option<Sign>,
    ) -> Option<Sign> {
        let mut weak = None;
        for (known, strict) in &self.known {
            for (factor, rest) in shares(form, &self.reduced(known)?) {
                let up = !factor.is_negative();
                let never_zero = if rest.is_zero() {
                    *strict
                } else {
                    match (plain(&rest), up) {
                        (Some(Sign::Positive), true) | (Some(Sign::Negative), false) => true,
                        (Some(Sign::NotNegative), true) | (Some(Sign::NotPositive), false) => {
                            *strict
                        }
                        _ => continue,
                    }
                };
                match (up, never_zero) {
                    (true, true) => return Some(Sign::Positive),
                    (false, true) => return Some(Sign::Negative),
                    (true, false) => weak = Some(Sign::NotNegative),
                    (false, false) => weak = Some(Sign::NotPositive),
                }
            }
        }
        weak
    }

    /// The bounds of a form, and what is known about it: `x y >= 1` says so for `x y`, whatever the box.
    fn bounds(&self, form: &Form) -> Interval {
        let mut out = form.enclosed(&self.ranges);
        for (known, _) in &self.known {
            let Some(known) = self.reduced(known) else {
                continue;
            };
            for (factor, rest) in shares(form, &known) {
                let Some(number) = rest.as_number() else {
                    continue;
                };
                let there = number.enclosed();
                let known = if factor.is_negative() {
                    Interval::new(f64::NEG_INFINITY, there.hi)
                } else {
                    Interval::new(there.lo, f64::INFINITY)
                };
                out = out.meet(&known);
            }
        }
        out
    }

    /// A form that is zero at most where an input is at an end that is left out is never zero.
    fn strictly(&self, form: &Form, sign: Option<Sign>, parts: usize) -> Option<Sign> {
        let strict = match sign {
            Some(Sign::NotNegative) => Sign::Positive,
            Some(Sign::NotPositive) => Sign::Negative,
            _ => return sign,
        };
        let any = self.ends.iter().any(|e| e[0] || e[1]);
        if any && (self.without_ends(form, parts) || self.of_distances(form).unwrap_or(false)) {
            return Some(strict);
        }
        sign
    }

    /// Whether it is a product of distances to ends that are left out and of something that is never zero.
    fn without_ends(&self, form: &Form, parts: usize) -> bool {
        let mut rest = form.clone();
        for (which, ends) in self.ends.iter().enumerate() {
            let (lo, hi) = &self.sides[which];
            for (open, end) in ends.iter().zip([lo, hi]) {
                let distance = Form::variable(which).minus(&Form::number(end));
                while *open && rest.degree_in(which) > 0 {
                    let Some(less) = rest.divided_by(&distance) else {
                        break;
                    };
                    rest = less;
                }
            }
        }
        let never_zero = Some(Sign::Positive) == self.sign_or_zero(&rest, parts)
            || Some(Sign::Negative) == self.sign_or_zero(&rest, parts);
        rest != *form && never_zero
    }

    /// Whether, written in the distances to the lower ends, all of its terms have one sign, and one of them has only
    /// distances that are never zero: `x + y` for positive x and y.
    fn of_distances(&self, form: &Form) -> Option<bool> {
        let mut out = form.clone();
        for which in form.variables() {
            if !self.ranges[which].lo.is_finite() {
                return None;
            }
            let from = Form::number(&self.sides[which].0);
            out = out.with(which, &Form::variable(which).plus(&from))?;
        }
        let first = out.terms().next()?.1.is_negative();
        let open = |v: &Variable| self.ends.get(*v).is_some_and(|e| e[0]);
        let mut never_zero = false;
        for (monomial, factor) in out.terms() {
            if factor.is_negative() != first {
                return None;
            }
            never_zero |= monomial.iter().all(|(v, _)| open(v));
        }
        Some(never_zero)
    }

    fn sign_or_zero(&self, form: &Form, parts: usize) -> Option<Sign> {
        let range = form.enclosed(&self.ranges);
        if range.lo > 0.0 {
            return Some(Sign::Positive);
        }
        if range.hi < 0.0 {
            return Some(Sign::Negative);
        }
        self.sign_on_sides(form, parts)
    }

    /// The sign from Bernstein coefficients. For a variable without an upper end the polynomial is written
    /// around its lower one: if no coefficient of a power is negative, neither is the polynomial.
    fn sign_on_sides(&self, form: &Form, parts: usize) -> Option<Sign> {
        let endless = |v: &Variable| !self.ranges[*v].is_bounded();
        let Some(which) = form.variables().into_iter().find(endless) else {
            return sign(form, &self.sides, parts);
        };
        if !self.unbounded.contains(&which) {
            return None;
        }
        let from = Form::number(&self.sides[which].0);
        let moved = form.with(which, &Form::variable(which).plus(&from))?;
        let mut found: Option<Sign> = None;
        for (power, part) in moved.along(which).iter().enumerate() {
            if part.is_zero() {
                continue;
            }
            // At the lower end only the constant part is left, so a higher one cannot make it positive.
            let here = self.sign_on_sides(part, parts);
            let here = match (
                here.or_else(|| self.sign_without_squares(part, parts))?,
                power,
            ) {
                (Sign::Positive, 1..) => Sign::NotNegative,
                (Sign::Negative, 1..) => Sign::NotPositive,
                (s, _) => s,
            };
            found = Some(match (found, here) {
                (None, s) => s,
                (Some(Sign::Positive), Sign::Positive | Sign::NotNegative) => Sign::Positive,
                (Some(Sign::Negative), Sign::Negative | Sign::NotPositive) => Sign::Negative,
                (Some(Sign::NotNegative), Sign::Positive | Sign::NotNegative) => Sign::NotNegative,
                (Some(Sign::NotPositive), Sign::Negative | Sign::NotPositive) => Sign::NotPositive,
                _ => return None,
            });
        }
        found
    }

    fn enclosed(&self, q: &Quotient) -> Option<Interval> {
        let top = self.bounds(&self.reduced(&q.top)?);
        let bottom = self.bounds(&self.reduced(&q.bottom)?);
        top.div(&bottom, Reading::Exact)
    }

    pub fn add(&self, a: &Quotient, b: &Quotient) -> Option<Quotient> {
        if a.bottom == b.bottom {
            let top = Rc::new(self.reduced(&a.top.plus(&b.top))?);
            return Some(Quotient {
                top,
                bottom: a.bottom.clone(),
                whole: false,
            });
        }
        let top = a.top.times(&b.bottom)?.plus(&b.top.times(&a.bottom)?);
        self.quotient(&top, a.bottom.times(&b.bottom)?)
    }

    fn times(&self, a: &Quotient, b: &Quotient) -> Option<Quotient> {
        self.quotient(&a.top.times(&b.top)?, a.bottom.times(&b.bottom)?)
    }

    /// `top / bottom`, without what both can be divided by.
    fn quotient(&self, top: &Form, mut bottom: Form) -> Option<Quotient> {
        let mut top = self.reduced(top)?;
        if let Some(number) = bottom.as_number() {
            top = top.scaled(&Rational::one().over(&number)?);
            bottom = Form::one();
        } else {
            let common = top.common_divisor(&bottom)?;
            if common.as_number().is_none() {
                // The divisor stays positive only if what is taken out of it is.
                let common = match self.sign(&common, PARTS_ON_THE_WAY) {
                    Some(Sign::Positive) => Some(common),
                    Some(Sign::Negative) => Some(common.neg()),
                    _ => None,
                };
                if let Some(common) = common {
                    top = top.divided_by(&common)?;
                    bottom = bottom.divided_by(&common)?;
                }
            }
        }
        Some(Quotient {
            top: Rc::new(top),
            bottom: Rc::new(bottom),
            whole: false,
        })
    }

    /// Forget what these instructions gave, so that they are carried out again when they are needed.
    pub fn forget(&mut self, instructions: &[Id]) {
        for id in instructions {
            self.environment[*id as usize] = None;
        }
    }

    pub fn known(&self, id: Id) -> bool {
        self.environment[id as usize].is_some()
    }

    /// If the form is an absolute value minus a tolerance that is not negative: what it is the absolute
    /// value of, and the tolerance. "At most zero" then follows if that is zero.
    pub fn inside(&self, form: &Form) -> Option<(Form, Rational)> {
        let [which] = form.variables()[..] else {
            return None;
        };
        let known = self.absolute.iter().find(|(own, _)| *own == which);
        let is = known.map(|(_, is)| is.clone())?;
        match &form.along(which)[..] {
            [rest, factor] if factor.as_number()? == Rational::one() => {
                let tolerance = rest.as_number()?.neg();
                (!tolerance.is_negative()).then_some((is, tolerance))
            }
            _ => None,
        }
    }

    /// The left side minus the right side of a comparison.
    pub fn gap(&mut self, claim: &Claim) -> Option<Quotient> {
        let (lhs, rhs) = (self.operand(&claim.lhs)?, self.operand(&claim.rhs)?);
        self.add(&lhs, &Self::neg(&rhs))
    }

    pub fn neg(a: &Quotient) -> Quotient {
        Quotient {
            top: Rc::new(a.top.neg()),
            bottom: a.bottom.clone(),
            whole: a.whole,
        }
    }

    fn divide(&self, a: &Quotient, b: &Quotient) -> Option<Quotient> {
        let positive = match self.sign(&b.top, PARTS_ON_THE_WAY)? {
            Sign::Positive => b.clone(),
            Sign::Negative => return self.divide(&Self::neg(a), &Self::neg(b)),
            _ => return None,
        };
        self.quotient(
            &a.top.times(&positive.bottom)?,
            a.bottom.times(&positive.top)?,
        )
    }

    fn power(&mut self, a: &Quotient, exponent: &Rational) -> Option<Quotient> {
        if exponent.is_negative() {
            let one = Quotient::number(&Rational::one());
            let below = self.power(a, &exponent.neg())?;
            return self.divide(&one, &below);
        }
        if let Some(n) = exponent.as_whole() {
            let n = u32::try_from(n).ok()?;
            if let Some(number) = a.as_number() {
                let digits = number.digits() as u64 * u64::from(n);
                return (digits < LONGEST_NUMBER).then(|| Quotient::number(&number.power(n)));
            }
            return self.quotient(&a.top.power(n)?, a.bottom.power(n)?);
        }
        // To the power n + 1/2, for a number that has a square root.
        let twice = exponent.times(&Rational::whole(2)).as_whole()?;
        let root = self.root(a)?;
        self.power(&root, &Rational::whole(twice))
    }

    /// `sqrt(top / bottom) = sqrt(top * bottom) / bottom`.
    fn root(&mut self, a: &Quotient) -> Option<Quotient> {
        let under = self.reduced(&a.top.times(&a.bottom)?)?;
        let positive = match self.sign(&under, PARTS_ON_THE_WAY)? {
            Sign::Positive => true,
            Sign::NotNegative => false,
            _ => return None,
        };
        // The root of a square is known up to its sign.
        let (square, rest) = under.without_squares()?;
        let mut out = match rest.as_number() {
            Some(number) => {
                let guess = Rational::of(number.approximate().sqrt())?;
                let exact = crate::exact::simplest_between(
                    &guess.times(&Rational::of(1.0 - 1e-12)?),
                    &guess.times(&Rational::of(1.0 + 1e-12)?),
                );
                (exact.times(&exact) == number).then(|| Quotient::number(&exact))
            }
            None => None,
        };
        if out.is_some() {
            let size = self.absolute(&Quotient::of(square))?;
            out = self.times(&out?, &size);
        }
        let top = if let Some(out) = out {
            out
        } else {
            let known = self.atoms.get(&("sqrt", under.clone())).copied();
            let which = if let Some(known) = known {
                known
            } else {
                let range = self.bounds(&under).sqrt(Reading::Exact);
                let which = self.quantity(range)?;
                self.functions
                    .insert(which, (Unop::Sqrt, Quotient::of(under.clone())));
                if positive {
                    self.known.push((Form::variable(which), true));
                }
                let plain = under.variables();
                match plain[..] {
                    // sqrt(x) = s says x = s^2, which makes a polynomial of x sqrt(x).
                    [x] if under == Form::variable(x) => {
                        let is = Form::variable(which).power(2)?;
                        self.relations.push((x, 1, is));
                    }
                    _ => self.relations.push((which, 2, under.clone())),
                }
                self.name(which, "sqrt", &under);
                self.atoms.insert(("sqrt", under), which);
                which
            };
            Quotient::of(Form::variable(which))
        };
        let below = Quotient {
            top: a.bottom.clone(),
            bottom: Rc::new(Form::one()),
            whole: false,
        };
        self.divide(&top, &below)
    }

    fn absolute(&mut self, a: &Quotient) -> Option<Quotient> {
        match self.sign(&a.top, PARTS_ON_THE_WAY) {
            Some(Sign::Positive | Sign::NotNegative) => return Some(a.clone()),
            Some(Sign::Negative | Sign::NotPositive) => return Some(Self::neg(a)),
            None => {}
        }
        // Up to its sign the formula is known, so |u - v| and |v - u| get one name.
        let mut top = (*a.top).clone();
        if top.terms().next().is_some_and(|(_, f)| f.is_negative()) {
            top = top.neg();
        }
        let known = self.atoms.get(&("abs", top.clone())).copied();
        let which = if let Some(known) = known {
            known
        } else {
            if self.absolute.len() >= MOST_OPEN_SIGNS {
                return None;
            }
            let range = self.reduced(&top)?.enclosed(&self.ranges).abs();
            let which = if range.is_bounded() {
                self.quantity(range)?
            } else {
                self.unlimited(Some(&Rational::zero()))
            };
            self.absolute.push((which, top.clone()));
            self.relations.push((which, 2, top.power(2)?));
            self.name(which, "abs", &top);
            self.atoms.insert(("abs", top), which);
            which
        };
        Some(Quotient {
            top: Rc::new(Form::variable(which)),
            bottom: a.bottom.clone(),
            whole: a.whole,
        })
    }

    fn binary(&mut self, op: Binop, a: &Quotient, b: &Quotient) -> Option<Quotient> {
        let half = Rational::of(0.5)?;
        match op {
            Binop::Add => self.add(a, b),
            Binop::Sub => self.add(a, &Self::neg(b)),
            Binop::Mul => self.times(a, b),
            Binop::Div => self.divide(a, b),
            Binop::Pow => match b.as_number() {
                Some(exponent) => self.power(a, &exponent),
                // Once the exponent is one number this is a polynomial.
                None if self.of_whole_inputs(b) => {
                    self.not_fixed = true;
                    None
                }
                None => self.known_range(op.name(), &[a, b], |f, v| f.binary(op, v[0], v[1])),
            },
            Binop::Rem => {
                let rest = a.as_number()?.remainder(&b.as_number()?)?;
                Some(Quotient::number(&rest))
            }
            // min(a, b) = (a + b - |a - b|) / 2, and max with the other sign.
            Binop::Min | Binop::Max => {
                let gap = self.add(a, &Self::neg(b))?;
                let gap = self.absolute(&gap)?;
                let gap = if op == Binop::Min {
                    Self::neg(&gap)
                } else {
                    gap
                };
                let sum = self.add(&self.add(a, b)?, &gap)?;
                self.times(&sum, &Quotient::number(&half))
            }
            Binop::And | Binop::Or => {
                let (x, y) = (!a.as_number()?.is_zero(), !b.as_number()?.is_zero());
                let truth = if op == Binop::And { x && y } else { x || y };
                Some(Quotient::number(&Rational::whole(i64::from(truth))))
            }
            _ => {
                let gap = self.add(a, &Self::neg(b))?;
                let zero = gap.top.is_zero();
                let sign = if zero {
                    None
                } else {
                    Some(self.sign(&gap.top, PARTS_ON_THE_WAY)?)
                };
                let truth = compared(op, zero, sign)?;
                Some(Quotient::number(&Rational::whole(i64::from(truth))))
            }
        }
    }

    /// Whether the formula is made of whole-number inputs only.
    fn of_whole_inputs(&self, q: &Quotient) -> bool {
        let whole = |v: Variable| {
            let input = self.model.params.get(v);
            v < self.inputs && input.is_some_and(|p| p.ty.num == NumType::I64)
        };
        q.bottom.as_number().is_some() && q.top.variables().into_iter().all(whole)
    }

    /// A function that is only known by its range: a variable of its own.
    fn known_range(
        &mut self,
        name: &'static str,
        of: &[&Quotient],
        f: impl Fn(&mut Arithmetic, &[Value]) -> Value,
    ) -> Option<Quotient> {
        let ranges: Option<Vec<Value>> =
            of.iter().map(|q| self.enclosed(q).map(Value::of)).collect();
        let value = f(&mut Arithmetic::new(Reading::Exact), &ranges?);
        if value.defined != Defined::Everywhere || !value.range.is_bounded() {
            return None;
        }
        if value.range.is_point() {
            return Some(Quotient::number(&Rational::of(value.range.lo)?));
        }
        // Only a function of one polynomial is recognised when it occurs again.
        let key = match of {
            [only] if only.bottom.as_number().is_some() => Some((name, (*only.top).clone())),
            _ => None,
        };
        if let Some(known) = key.as_ref().and_then(|k| self.atoms.get(k)) {
            return Some(Quotient::of(Form::variable(*known)));
        }
        let which = self.quantity(value.range)?;
        if let Some((name, top)) = key {
            let other = match name {
                "sin" => self.atoms.get(&("cos", top.clone())),
                "cos" => self.atoms.get(&("sin", top.clone())),
                _ => None,
            };
            if let Some(other) = other {
                let square = Form::one().minus(&Form::variable(*other).power(2)?);
                self.relations.push((which, 2, square));
            }
            self.name(which, name, &top);
            self.atoms.insert((name, top), which);
        }
        Some(Quotient::of(Form::variable(which)))
    }

    fn unary(&mut self, op: Unop, a: &Quotient) -> Option<Quotient> {
        let step = |v: Rational| {
            let half = Rational::of(0.5).unwrap_or_else(Rational::one);
            let up = |v: &Rational| v.neg().floor().neg();
            match op {
                Unop::Ceil => up(&v),
                Unop::Trunc if v.is_negative() => up(&v),
                Unop::Floor | Unop::Trunc => v.floor(),
                // Halves are rounded away from zero.
                _ if v.is_negative() => up(&v.minus(&half)),
                _ => v.plus(&half).floor(),
            }
        };
        match op {
            Unop::Neg => Some(Self::neg(a)),
            Unop::Abs => self.absolute(a),
            Unop::Sqrt => self.root(a),
            Unop::Floor | Unop::Ceil | Unop::Trunc | Unop::Round => match a.as_number() {
                Some(v) => Some(Quotient::number(&step(v))),
                None => self
                    .known_range(op.name(), &[a], |f, v| f.unary(op, v[0]))
                    .filter(|q| q.as_number().is_some()),
            },
            Unop::Not => {
                let truth = a.as_number()?.is_zero();
                Some(Quotient::number(&Rational::whole(i64::from(truth))))
            }
            Unop::IsFinite => Some(Quotient::number(&Rational::one())),
            Unop::Cast(NumType::F64) => Some(Quotient {
                whole: false,
                ..a.clone()
            }),
            Unop::Cast(NumType::I64) => Some(Quotient {
                whole: a.whole,
                ..a.clone()
            }),
            Unop::Cast(_) => None,
            _ => {
                let out = self.known_range(op.name(), &[a], |f, v| f.unary(op, v[0]))?;
                if let Some([(which, 1)]) = out.top.terms().next().map(|(m, _)| &m[..]) {
                    self.functions
                        .entry(*which)
                        .or_insert_with(|| (op, a.clone()));
                }
                Some(out)
            }
        }
    }

    /// The derivative with respect to an input, as a formula in which terms can cancel.
    fn derivative(&mut self, q: &Quotient, input: Variable) -> Option<Quotient> {
        let top = self.slope(&q.top, input)?;
        let bottom = self.slope(&q.bottom, input)?;
        // (t / b)' = (t' - (t / b) b') / b
        let one = Quotient::of(Form::one());
        let below = Quotient {
            top: q.bottom.clone(),
            ..one
        };
        let gap = self.add(&top, &Self::neg(&self.times(q, &bottom)?))?;
        self.divide(&gap, &below)
    }

    fn slope(&mut self, form: &Form, input: Variable) -> Option<Quotient> {
        // The formula is taken as it is. Rewriting x as sqrt(x)^2 here would ask for the derivative of
        // sqrt(x), which asks for that of x. A function is only ever of older variables, so this ends.
        let mut out = Quotient::of(Form::zero());
        for which in form.variables() {
            let outer = Quotient::of(form.derivative(which));
            let inner = if which < self.inputs {
                if which != input {
                    continue;
                }
                Quotient::of(Form::one())
            } else {
                let (op, of) = self.functions.get(&which)?.clone();
                // Of `y / (x - y)` the dividend alone is the input, and that is another matter (#296).
                let undivided = of.bottom.as_number() == Some(Rational::one());
                let own = if undivided && of.top.as_ref() == &Form::variable(input) {
                    Quotient::of(Form::one())
                } else {
                    self.derivative(&of, input)?
                };
                if own.top.is_zero() {
                    continue;
                }
                let step = self.outer(op, which, &of)?;
                self.times(&step, &own)?
            };
            let part = self.times(&outer, &inner)?;
            out = self.add(&out, &part)?;
        }
        Some(out)
    }

    /// The derivative of an elementary function at `of`, where `which` stands for its value.
    fn outer(&mut self, op: Unop, which: Variable, of: &Quotient) -> Option<Quotient> {
        let one = Quotient::of(Form::one());
        let value = Quotient::of(Form::variable(which));
        let square = |v: &Quotient, algebra: &Self| algebra.times(v, v);
        match op {
            Unop::Sqrt => {
                let twice = self.add(&value, &value)?;
                self.divide(&one, &twice)
            }
            Unop::Exp => Some(value),
            Unop::Ln => self.divide(&one, of),
            Unop::Log2 | Unop::Log10 => {
                let base = if op == Unop::Log2 { 2.0 } else { 10.0 };
                let known = self.atoms.get(&(op.name(), Form::one())).copied();
                let factor = if let Some(known) = known {
                    known
                } else {
                    let logarithm = crate::elementary::ln_at(base);
                    let which = self.quantity(Interval::ONE.div(&logarithm, Reading::Exact)?)?;
                    self.atoms.insert((op.name(), Form::one()), which);
                    which
                };
                self.divide(&Quotient::of(Form::variable(factor)), of)
            }
            Unop::Sin => self.unary(Unop::Cos, of),
            Unop::Cos => Some(Self::neg(&self.unary(Unop::Sin, of)?)),
            Unop::Tan => self.add(&one, &square(&value, self)?),
            Unop::Atan => {
                let below = self.add(&one, &square(of, self)?)?;
                self.divide(&one, &below)
            }
            Unop::Sinh => self.unary(Unop::Cosh, of),
            Unop::Cosh => self.unary(Unop::Sinh, of),
            Unop::Tanh => self.add(&one, &Self::neg(&square(&value, self)?)),
            _ => None,
        }
    }

    fn call(&mut self, builtin: Builtin, args: &[Quotient]) -> Option<Quotient> {
        match (builtin, args) {
            (Builtin::Hypot, [a, b]) => {
                let sum = self.add(&self.times(a, a)?, &self.times(b, b)?)?;
                self.root(&sum)
            }
            (Builtin::Fma, [a, b, c]) => self.add(&self.times(a, b)?, c),
            (Builtin::Lerp, [a, b, t]) => {
                let span = self.add(b, &Self::neg(a))?;
                self.add(a, &self.times(&span, t)?)
            }
            (Builtin::Clamp, [x, lo, hi]) => {
                let low = self.binary(Binop::Max, x, lo)?;
                self.binary(Binop::Min, &low, hi)
            }
            (Builtin::ModPow, [a, n, m]) => {
                let (a, n, m) = (a.as_number()?, n.as_number()?, m.as_number()?);
                Some(Quotient::number(&a.power_modulo(&n, &m)?).whole())
            }
            (Builtin::Atan2, [y, x]) => {
                let both = [y, x];
                self.known_range("atan2", &both, |f, v| f.call(Builtin::Atan2, v))
            }
            _ => None,
        }
    }

    pub fn conclude(&mut self, goal: &Goal) -> Option<Attempt> {
        let claim = match goal {
            // Everything that was followed has a real value.
            Goal::Finite(value) => {
                self.operand(value)?;
                return Some(Attempt::Decided(true, Method::Algebra));
            }
            Goal::Claim(claim) | Goal::Outside(claim) => claim,
        };
        let cmp = claim.cmp;
        let gap = self.gap(claim)?;
        // The divisor is positive, so the sign is that of the dividend, with each absolute value as
        // the formula and as its opposite: it is one of the two.
        let mut cases = vec![(*gap.top).clone()];
        for (which, is) in self.absolute.iter().rev() {
            if cases.iter().all(|c| c.degree_in(*which) == 0) {
                continue;
            }
            let both = cases
                .iter()
                .flat_map(|case| [case.with(*which, is), case.with(*which, &is.neg())]);
            cases = both.collect::<Option<Vec<Form>>>()?;
        }
        let mut verdict = None;
        let mut method = Method::Algebra;
        for case in &cases {
            let case = self.reduced(case)?;
            let Some((truth, how)) = self.settle(&case, cmp) else {
                return Some(Attempt::Open);
            };
            if verdict.is_some_and(|v| v != truth) {
                return Some(Attempt::Open);
            }
            verdict = Some(truth);
            method = method.max(how);
        }
        Some(Attempt::Decided(verdict? != claim.negated, method))
    }

    /// Say what a further variable stands for.
    fn name(&mut self, which: Variable, function: &'static str, of: &Form) {
        if let Some(entry) = which
            .checked_sub(self.inputs)
            .and_then(|at| self.help.variables.get_mut(at))
        {
            *entry = (function, of.written());
        }
    }

    /// `p - q r` for a root r of something known, where neither p nor q is negative: it has the sign of
    /// `p^2 - q^2 r^2`, which has no root in it. With `true` it has the opposite sign.
    fn without_a_root(&self, form: &Form) -> Option<(Form, bool)> {
        self.relations.iter().find_map(|(which, power, is)| {
            // `cos^2 = 1 - sin^2` is known in the same way, and a cosine may be negative.
            let root = matches!(self.functions.get(which), Some((Unop::Sqrt, _)));
            if *power != 2 || !root {
                return None;
            }
            let parts = form.along(*which);
            let [rest, factor] = &parts[..] else {
                return None;
            };
            let negative = |form: &Form| match self.sign(form, PARTS_ON_THE_WAY)? {
                Sign::Positive | Sign::NotNegative => Some(false),
                Sign::Negative | Sign::NotPositive => Some(true),
            };
            let turned = negative(rest)?;
            if negative(factor)? == turned {
                return None;
            }
            let squares = rest.power(2)?.minus(&factor.power(2)?.times(is)?);
            Some((self.reduced(&squares)?, turned))
        })
    }

    /// Whether `form` compares with zero as the rule wants it, for every input of the box.
    fn settle(&mut self, form: &Form, cmp: CmpOp) -> Option<(bool, Method)> {
        if form.is_zero() {
            let truth = !matches!(cmp, CmpOp::Lt | CmpOp::Gt);
            return Some((truth, Method::Algebra));
        }
        let op = match cmp {
            CmpOp::Lt => Binop::Lt,
            CmpOp::Le => Binop::Le,
            CmpOp::Gt => Binop::Gt,
            CmpOp::Ge => Binop::Ge,
            CmpOp::EqApprox => return None,
        };
        let judge = |s: Option<Sign>| compared(op, false, s);
        let first = if self.known.is_empty() {
            let first = self.sign_on_sides(form, PARTS_ON_THE_WAY);
            self.strictly(form, first, PARTS_ON_THE_WAY)
        } else {
            self.sign(form, PARTS_ON_THE_WAY)
        };
        if let Some(truth) = judge(first) {
            return Some((truth, Method::Bernstein));
        }
        if let Some((form, turned)) = self.without_a_root(form) {
            let cmp = if turned { opposite_way(cmp) } else { cmp };
            return self.settle(&form, cmp);
        }
        // The square may be zero, so what is left says "not negative" at best.
        let (square, rest) = form.without_squares()?;
        let (weaker, how) = if square.as_number().is_none() {
            (true, Method::Square)
        } else {
            (false, Method::Bernstein)
        };
        let of_rest = |run: &Self, parts| {
            judge(run.sign_on_sides(&rest, parts).map(|s| match s {
                Sign::Positive if weaker => Sign::NotNegative,
                Sign::Negative if weaker => Sign::NotPositive,
                s => s,
            }))
        };
        let first = if weaker {
            of_rest(self, PARTS_ON_THE_WAY)
        } else {
            None
        };
        if weaker {
            self.help.squares.push((square.written(), rest.written()));
        }
        if let Some(truth) = first {
            return Some((truth, how));
        }
        // Only the side that would settle the rule is tried, and only when no point speaks against it.
        for (wanted, form) in [
            (Sign::NotNegative, rest.clone()),
            (Sign::NotPositive, rest.neg()),
        ] {
            let bounded = form
                .variables()
                .iter()
                .all(|v| self.ranges[*v].is_bounded());
            if let Some(truth) = judge(Some(wanted))
                && bounded
                && let Some(found) = squares::never_negative(&form, &self.sides)
            {
                let sum = (form.written(), form.variables(), found.summands);
                self.help.sums.push(sum);
                self.help.squared.extend(found.squared);
                return Some((truth, Method::SumOfSquares));
            }
        }
        of_rest(self, PARTS_AT_THE_END).map(|truth| (truth, how))
    }
}

/// What a comparison with zero comes to, given that the number is zero, or its sign.
fn compared(op: Binop, zero: bool, sign: Option<Sign>) -> Option<bool> {
    if zero {
        return Some(matches!(op, Binop::Le | Binop::Ge | Binop::Eq));
    }
    match (op, sign?) {
        (Binop::Lt | Binop::Le, Sign::Negative) | (Binop::Gt | Binop::Ge, Sign::Positive) => {
            Some(true)
        }
        (Binop::Lt | Binop::Le, Sign::Positive) | (Binop::Gt | Binop::Ge, Sign::Negative) => {
            Some(false)
        }
        (Binop::Le, Sign::NotPositive) | (Binop::Ge, Sign::NotNegative) => Some(true),
        (Binop::Lt, Sign::NotNegative) | (Binop::Gt, Sign::NotPositive) => Some(false),
        (Binop::Eq | Binop::Ne, Sign::Positive | Sign::Negative) => Some(op == Binop::Ne),
        _ => None,
    }
}
