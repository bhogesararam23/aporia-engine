//! Running a program once for a whole box of inputs.
//!
//! The shape is the scalar interpreter's: instructions in order, slots that a loop advances. What
//! flows through it are enclosures instead of numbers, so one pass says something about every input of
//! the box. Where the program does something an enclosure cannot follow, the answer is "not known",
//! with the reason, and never a guess.

use crate::elementary;
use crate::flow;
use crate::gradient::{self, Gradient, Slopes};
use crate::interval::{Interval, Reading};
use crate::polynomial::Polynomial;
use crate::quick::Map;
use crate::rounding::{self, Rounded, Rounding};
use crate::series::{Node, System};
use crate::value::{Arithmetic, Defined, Value, is_finite, truth_of};
use aporia_ir::{
    Binop, BlockId, Builtin, Claim, CmpOp, ConstraintKind, Id, Instr, InstrKind, Lit, Meaning,
    Model, NumType, Operand, SlotId, Unop,
};
use std::collections::BTreeSet;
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
pub const FLOW: &str = "the solution of a differential equation was not enclosed on so wide a box";
pub const WHOLE: &str = "a whole number is divided, or grows beyond 2^53";
pub const SOLUTION: &str =
    "a solution of an equation is followed in the real numbers only, and where it is the only one";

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
    /// The value in terms of others, for the real numbers.
    polynomial: Option<Rc<Polynomial>>,
    /// What the machine has in its place, when that is followed as well.
    rounded: Option<Rc<Rounded>>,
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
            polynomial: None,
            rounded: None,
        }
    }
}

/// One way for a box to be settled. A rule holds for an input if any of its goals does: one of the comparisons
/// it is made of, or that the input is none the rule is about, because an assumption does not hold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Finite(Operand),
    Claim(Claim),
    /// The opposite of an assumption.
    Outside(Claim),
}

impl Goal {
    pub fn claim(&self) -> Option<&Claim> {
        match self {
            Self::Finite(_) => None,
            Self::Claim(claim) | Self::Outside(claim) => Some(claim),
        }
    }
}

/// The goals of rule number `rule`, its own first.
#[must_use]
pub fn goals(model: &Model, rule: usize) -> Vec<Goal> {
    let mut out: Vec<Goal> = match model.constraints.get(rule).map(|c| &c.kind) {
        None => return Vec::new(),
        Some(ConstraintKind::Finite { value }) => vec![Goal::Finite(*value)],
        Some(ConstraintKind::Cmp {
            lhs,
            cmp,
            rhs,
            tolerance,
        }) => vec![Goal::Claim(Claim {
            lhs: *lhs,
            cmp: *cmp,
            rhs: *rhs,
            tolerance: *tolerance,
            negated: false,
        })],
        Some(ConstraintKind::Any { of }) => of.iter().copied().map(Goal::Claim).collect(),
    };
    out.extend(assumed(model));
    out
}

fn assumed(model: &Model) -> impl Iterator<Item = Goal> + '_ {
    model.assumptions.iter().map(|a| {
        Goal::Outside(Claim {
            negated: !a.claim.negated,
            ..a.claim
        })
    })
}

/// What several goals come to: one that holds is enough, and all of them have to be false for the rule to be.
#[must_use]
pub fn together(verdicts: &[Option<bool>]) -> Option<bool> {
    if verdicts.contains(&Some(true)) {
        Some(true)
    } else if verdicts.iter().all(|v| *v == Some(false)) {
        Some(false)
    } else {
        None
    }
}

/// What one evaluation found out about one goal.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    /// `Some(true)`: it holds for every input of the box. `Some(false)`: for none. `None`: this evaluation cannot
    /// tell.
    pub verdict: Option<bool>,
    /// The left side minus the right side: its enclosure and its derivatives.
    pub difference: Option<(Interval, Vec<Interval>)>,
    /// How far the same difference can be from that when the machine calculates it.
    pub off: Option<f64>,
}

/// What one evaluation found out about all goals.
#[derive(Clone, Debug)]
pub struct Judged {
    pub goals: Vec<Seen>,
    pub reasons: BTreeSet<&'static str>,
    pub assumed_library: bool,
    pub steps: u64,
}

/// What is followed besides the values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    Values,
    Derivatives,
    /// The derivatives, and how far the machine is from the real number.
    Rounding,
}

impl Judged {
    #[must_use]
    pub fn verdicts(&self) -> Vec<Option<bool>> {
        self.goals.iter().map(|g| g.verdict).collect()
    }
}

/// Evaluate `model` on `inputs` and judge these goals. `ends` says which ends of the inputs' ranges are left out,
/// and is for the real numbers only.
#[must_use]
pub fn judge(
    model: &Model,
    (goals, ends): (&[Goal], &[[bool; 2]]),
    inputs: &[Interval],
    reading: Reading,
    most_steps: u64,
    follow: Follow,
) -> Judged {
    let mut machine = Machine::new(model, inputs, reading, most_steps, follow);
    machine.ends = ends.to_vec();
    machine.start();
    machine.block(0);
    machine.conclude(goals)
}

/// A difference of the two sides of an equation: what it can be, and its derivatives, those with respect to the
/// inputs first and then those with respect to the unknowns.
pub type Residual = (Interval, Vec<Interval>);

/// The left side of an equation minus its right side, for the inputs of a box and an unknown in `x`:
/// what it can be, and its derivatives, the last one with respect to the unknown.
pub fn residual(
    model: &Model,
    equation: &Meaning,
    inputs: &[Interval],
    x: Interval,
    steps: &mut u64,
) -> Option<Residual> {
    residuals(model, equation, inputs, &[x], steps)?.pop()
}

/// The same for every equation of a line, with each unknown in its part of `at`.
pub fn residuals(
    model: &Model,
    equation: &Meaning,
    inputs: &[Interval],
    at: &[Interval],
    steps: &mut u64,
) -> Option<Vec<Residual>> {
    let (body, unknowns, residuals) = match equation {
        Meaning::Equation {
            body,
            unknown,
            residual,
            ..
        } => (*body, vec![*unknown], std::slice::from_ref(residual)),
        Meaning::System {
            body,
            unknowns,
            residuals,
            ..
        } => (
            *body,
            unknowns.iter().map(|u| u.0).collect(),
            residuals.as_slice(),
        ),
        Meaning::Flow { .. } => return None,
    };
    if unknowns.len() != at.len() {
        return None;
    }
    let most = 1_000_000;
    let mut machine = Machine::new(model, inputs, Reading::Exact, most, Follow::Derivatives);
    machine.directions += unknowns.len();
    // Thousands of these are looked at, and following the polynomials as well rarely pays.
    machine.algebra = false;
    machine.start();
    // The program up to the equation, which may use what was calculated there.
    for id in &model.blocks[0].instrs {
        if matches!(model.instrs[*id as usize].kind, InstrKind::For { body: b, .. } if b == body) {
            break;
        }
        machine.instruction(*id);
    }
    for (which, (unknown, x)) in unknowns.iter().zip(at).enumerate() {
        let mut slopes = vec![Interval::ZERO; machine.directions];
        *slopes.get_mut(inputs.len() + which)? = Interval::ONE;
        *machine.slots.get_mut(*unknown as usize)? = Dual {
            value: Value::of(*x),
            gradient: Some(slopes.into_iter().collect()),
            // The numbers below this are taken by the inputs.
            identity: u64::MAX - (inputs.len() + which) as u64,
            ..Dual::unknown()
        };
    }
    let mut out = Vec::with_capacity(residuals.len());
    for residual in residuals {
        let found = machine.operand(residual);
        if found.value.defined != Defined::Everywhere {
            return None;
        }
        out.push((found.value.range, found.gradient?.to_vec()));
    }
    *steps += machine.steps;
    (!machine.lost).then_some(out)
}

/// A system of differential equations while it is put together.
struct Gather {
    system: System,
    /// Where an operand that was met before is.
    known: Vec<(Operand, usize)>,
    /// What the given quantities of the system are in the program, the states first.
    given: Vec<Operand>,
}

impl Gather {
    fn add(&mut self, node: Node) -> usize {
        self.system.nodes.push(node);
        self.system.nodes.len() - 1
    }
}

/// What each instruction of the program gives for the inputs of a box, in the real numbers. `None` for one that was
/// not carried out.
#[must_use]
pub fn each_value(model: &Model, inputs: &[Interval], ends: &[[bool; 2]]) -> Vec<Option<Value>> {
    let most = 2_000_000;
    let mut machine = Machine::new(model, inputs, Reading::Exact, most, Follow::Values);
    machine.ends = ends.to_vec();
    machine.start();
    machine.block(0);
    let all = machine.environment.iter();
    all.map(|d| d.as_ref().map(|d| d.value)).collect()
}

/// Both sides of a comparison for the inputs of a box, or `None` where one may not exist, and where the model is
/// not about all of the box.
pub fn sides_at(model: &Model, rule: usize, inputs: &[Interval]) -> Option<(Interval, Interval)> {
    let most = 20_000_000;
    let mut machine = Machine::new(model, inputs, Reading::Exact, most, Follow::Values);
    machine.start();
    machine.block(0);
    let ConstraintKind::Cmp { lhs, rhs, .. } = &model.constraints[rule].kind else {
        return None;
    };
    for assumption in &model.assumptions {
        if machine.claim(&assumption.claim).verdict != Some(true) {
            return None;
        }
    }
    let (lhs, rhs) = (machine.operand(lhs).value, machine.operand(rhs).value);
    let exists = |v: &Value| v.defined == Defined::Everywhere && v.range.is_bounded();
    (!machine.lost && exists(&lhs) && exists(&rhs)).then_some((lhs.range, rhs.range))
}

/// Where the conditions of a model change, and those of a rule with several: numbers that an input is compared
/// with. A box that ends there needs only one side of an `if`, and only one part of an `or`.
#[must_use]
pub fn edges(model: &Model, goals: &[Goal], inputs: &[Interval]) -> Vec<(usize, f64)> {
    let guarded = |i: &Instr| {
        matches!(
            &i.kind,
            InstrKind::Call {
                builtin: Builtin::Select,
                ..
            }
        )
    };
    let mut out = Vec::new();
    let mut cut = |machine: &mut Machine<'_>, pair: [&Operand; 2]| {
        for (one, other) in [(pair[0], pair[1]), (pair[1], pair[0])] {
            if let Operand::Param(i) = one
                && !depends_on_state(model, other)
            {
                let limit = machine.operand(other).value;
                let edge = (*i as usize, limit.range.lo);
                if limit.range.is_point() && !out.contains(&edge) {
                    out.push(edge);
                }
            }
        }
    };
    let mut machine = Machine::new(model, inputs, Reading::Exact, 10_000, Follow::Values);
    if goals.len() > 1 {
        for claim in goals.iter().filter_map(Goal::claim) {
            cut(&mut machine, claim.operands());
        }
    }
    for choice in model.instrs.iter().filter(|i| guarded(i)) {
        let InstrKind::Call { args, .. } = &choice.kind else {
            continue;
        };
        // Conditions joined with `and` and `or` as well.
        let mut open = vec![args[0]];
        while let Some(condition) = open.pop() {
            let Operand::Node(id) = condition else {
                continue;
            };
            let InstrKind::Bin { op, a, b } = &model.instrs[id as usize].kind else {
                continue;
            };
            if matches!(op, Binop::And | Binop::Or) {
                open.extend([*a, *b]);
                continue;
            }
            cut(&mut machine, [a, b]);
        }
    }
    out
}

fn depends_on_state(model: &Model, operand: &Operand) -> bool {
    match operand {
        Operand::Slot(_) => true,
        Operand::Node(id) => match &model.instrs[*id as usize].kind {
            InstrKind::Bin { a, b, .. } => [a, b].iter().any(|o| depends_on_state(model, o)),
            InstrKind::Un { a, .. } => depends_on_state(model, a),
            InstrKind::Call { args, .. } => args.iter().any(|o| depends_on_state(model, o)),
            _ => true,
        },
        Operand::Param(_) | Operand::Lit(_) => false,
    }
}

/// The ends of the inputs' ranges at which a goal holds, and only there: with `assume x > 0` the box `[0, 1]` holds
/// only what is larger than zero, and with `x > 0 implies ...` nothing has to be shown at zero. The others then
/// have to hold on the rest of the box. A box that is only that end is left as it is.
///
/// The second result says that a comparison of the rule itself has left out an end. There the rule holds.
#[must_use]
pub fn ends(model: &Model, goals: &[Goal], inputs: &[Interval]) -> (Vec<[bool; 2]>, bool) {
    let mut out = vec![[false, false]; inputs.len()];
    let mut own = false;
    if goals.len() < 2 {
        return (out, own);
    }
    for goal in goals {
        let Some((input, end, above)) = goal.claim().and_then(one_input_from) else {
            continue;
        };
        let whole = model.params[input].ty.num == NumType::I64;
        let Some(range) = inputs.get(input).filter(|r| !r.is_point() && !whole) else {
            continue;
        };
        let here = if above { range.lo } else { range.hi } == end;
        out[input][usize::from(!above)] |= here;
        own |= here && matches!(goal, Goal::Claim(_));
    }
    (out, own)
}

/// The ends that the assumptions leave out.
#[must_use]
pub fn assumed_ends(model: &Model, inputs: &[Interval]) -> Vec<[bool; 2]> {
    let mut all = vec![Goal::Finite(Operand::Param(0)); 2];
    all.extend(assumed(model));
    ends(model, &all, inputs).0
}

/// For a comparison that is false exactly for the numbers of one input above `end`, or with `false` below it.
fn one_input_from(claim: &Claim) -> Option<(usize, f64, bool)> {
    let (input, end, input_first) = match (&claim.lhs, &claim.rhs) {
        (Operand::Param(i), Operand::Lit(v)) => (*i, v, true),
        (Operand::Lit(v), Operand::Param(i)) => (*i, v, false),
        _ => return None,
    };
    // As "the input is not larger than", or "not smaller than".
    let smaller = match (claim.cmp, claim.negated) {
        (CmpOp::Le, false) | (CmpOp::Gt, true) => true,
        (CmpOp::Ge, false) | (CmpOp::Lt, true) => false,
        _ => return None,
    };
    Some((input as usize, end.as_f64()?, smaller == input_first))
}

struct Machine<'a> {
    model: &'a Model,
    inputs: &'a [Interval],
    /// How many derivatives are carried: one per input, or none.
    directions: usize,
    /// Which ends of the inputs' ranges are left out by an assumption.
    ends: Vec<[bool; 2]>,
    /// Whether values are also followed as polynomials.
    algebra: bool,
    /// Inputs that are read as what the solution of an equation makes them.
    substituted: Vec<(u16, Dual)>,
    environment: Vec<Option<Dual>>,
    slots: Vec<Dual>,
    arithmetic: Arithmetic,
    rounding: Option<Rounding>,
    /// The machine's number for each value that was made before, so that its error is one error.
    known: Map<u64, Rc<Rounded>>,
    steps: u64,
    /// How many identities were given out.
    identities: u64,
    origins: Map<Origin, u64>,
    /// The values that occur as variables of a polynomial.
    variables: Map<u64, (Interval, Vec<Interval>)>,
    most_steps: u64,
    /// The program could not be followed to its end, so no value of it means anything.
    lost: bool,
    reasons: BTreeSet<&'static str>,
}

impl<'a> Machine<'a> {
    fn new(
        model: &'a Model,
        inputs: &'a [Interval],
        reading: Reading,
        most_steps: u64,
        follow: Follow,
    ) -> Self {
        let derivatives = follow != Follow::Values;
        Self {
            model,
            inputs,
            directions: if derivatives { inputs.len() } else { 0 },
            ends: vec![[false, false]; inputs.len()],
            algebra: derivatives && reading == Reading::Exact,
            substituted: Vec::new(),
            environment: vec![None; model.instrs.len()],
            slots: Vec::new(),
            arithmetic: Arithmetic::new(reading),
            rounding: (follow == Follow::Rounding).then(Rounding::new),
            known: Map::default(),
            steps: 0,
            identities: 0,
            origins: Map::default(),
            variables: Map::default(),
            most_steps,
            lost: false,
            reasons: BTreeSet::new(),
        }
    }

    /// Give every slot its first value.
    fn start(&mut self) {
        for slot in &self.model.slots {
            let start = self.operand(&slot.init);
            self.slots.push(start);
        }
    }

    fn conclude(mut self, goals: &[Goal]) -> Judged {
        let found = if self.lost {
            vec![Seen::default(); goals.len()]
        } else {
            goals.iter().map(|goal| self.goal(goal)).collect()
        };
        let library = self
            .rounding
            .as_ref()
            .is_some_and(Rounding::assumed_library);
        Judged {
            goals: found,
            reasons: self.reasons,
            assumed_library: self.arithmetic.assumed_library || library,
            steps: self.steps,
        }
    }

    fn goal(&mut self, goal: &Goal) -> Seen {
        let out = match goal {
            Goal::Finite(value) => Seen {
                verdict: is_finite(self.operand(value).value, self.arithmetic.reading),
                ..Seen::default()
            },
            Goal::Claim(claim) | Goal::Outside(claim) => self.claim(claim),
        };
        // An operand may be calculated only now, and be more than one evaluation can follow.
        if self.lost { Seen::default() } else { out }
    }

    fn claim(&mut self, claim: &Claim) -> Seen {
        let (lhs, rhs) = (self.operand(&claim.lhs), self.operand(&claim.rhs));
        let op = match claim.cmp {
            CmpOp::EqApprox => None,
            CmpOp::Lt => Some(Binop::Lt),
            CmpOp::Le => Some(Binop::Le),
            CmpOp::Gt => Some(Binop::Gt),
            CmpOp::Ge => Some(Binop::Ge),
        };
        let verdict = if let Some(op) = op {
            let truth = crate::value::compare(op, lhs.value, rhs.value).range;
            truth.is_point().then_some(truth == Interval::ONE)
        } else {
            let close = self.close(lhs.value, rhs.value, claim.tolerance);
            // How close two sides are is followed for the machine only. In the real numbers `==` is for algebra.
            if self.rounding.is_none() {
                return Seen {
                    verdict: close.map(|v| v != claim.negated),
                    ..Seen::default()
                };
            }
            close
        };
        // How far the two sides can be off, taken together.
        let off = self.rounding.is_some().then(|| {
            let (lhs, rhs) = (lhs.rounded.as_ref()?, rhs.rounded.as_ref()?);
            Some(lhs.error.as_ref()?.minus(rhs.error.as_ref()?).size())
        });
        // With an input read in terms of a solution, the two sides share more than their names.
        let gap = if self.substituted.is_empty() {
            self.combine(Binop::Sub, &lhs, &rhs)
        } else {
            self.combine_exactly(Binop::Sub, &lhs, &rhs)
        };
        let difference = match gap.gradient {
            Some(slopes) if !slopes.is_empty() => Some((gap.value.range, slopes.to_vec())),
            _ => None,
        };
        Seen {
            verdict: verdict.map(|v| v != claim.negated),
            difference,
            off: off.flatten(),
        }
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

    /// The one solution of an equation: an enclosure of it for every input of the box, and by the implicit function
    /// theorem how it moves with each of them.
    fn solution(&mut self, equation: &Meaning, which: usize, id: Id) -> Dual {
        if self.arithmetic.reading != Reading::Exact || self.rounding.is_some() {
            return self.give_up(SOLUTION);
        }
        let found =
            crate::solutions::value(self.model, equation, which, self.inputs, &mut self.steps);
        let Some((range, slopes)) = found else {
            return self.give_up(SOLUTION);
        };
        let gradient = slopes.map(|own| {
            let rest = std::iter::repeat(Interval::ZERO);
            own.into_iter().chain(rest).take(self.directions).collect()
        });
        let origin = Some(("solution", u64::from(id), 0));
        let out = self.dual(Value::of(range), gradient, false, origin);
        self.in_terms_of_the_solution(equation, &out);
        out
    }

    /// Where one side of the equation is an input, as in `x - sin(x) = p`, that input *is* the other side at the
    /// solution. Reading it so lets `x - p` become `sin(x)`, which no enclosure of `x` and `p` apart would show.
    fn in_terms_of_the_solution(&mut self, equation: &Meaning, solution: &Dual) {
        let model = self.model;
        let Meaning::Equation {
            unknown, residual, ..
        } = equation
        else {
            // For several unknowns this is not done: the other side would speak of solutions not yet read.
            return;
        };
        let Some((input, other)) = input_side(model, residual) else {
            return;
        };
        if !self.algebra || self.substituted.iter().any(|(i, _)| *i == input) {
            return;
        }
        let Some(place) = self.slots.get_mut(*unknown as usize) else {
            return;
        };
        let before = std::mem::replace(place, solution.clone());
        let there = self.operand(&other);
        self.slots[*unknown as usize] = before;
        let mut as_input = self.read(&Operand::Param(input));
        as_input.value = as_input.value.within(&there.value.range);
        as_input.identity = there.identity;
        as_input.polynomial = there.polynomial;
        as_input.product = there.product;
        self.substituted.push((input, as_input));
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
        // The value that the program reaches by halving is, in the real numbers, the solution itself.
        if let Some((equation, which)) = model.solution(id) {
            let out = self.solution(equation, which, id);
            self.environment[id as usize] = Some(out.clone());
            return out;
        }
        let mut out = match &instruction.kind {
            InstrKind::For { trip, body } => {
                match model.meaning(*body) {
                    // This one only samples an equation, and has nothing for the rest of the program.
                    Some(Meaning::Equation { .. } | Meaning::System { .. }) => {
                        return Dual::unknown();
                    }
                    // In the real numbers the question is about the equation and not about the method.
                    Some(Meaning::Flow {
                        duration, rates, ..
                    }) if self.arithmetic.reading == Reading::Exact => {
                        self.flow(duration, rates);
                        return Dual::unknown();
                    }
                    _ => {}
                }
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
            InstrKind::Call {
                builtin: Builtin::Select,
                args,
            } => self.chosen(args),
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
        if self.rounding.is_some() {
            out.rounded = Some(self.rounded(instruction, &out));
        }
        self.environment[id as usize] = Some(out.clone());
        out
    }

    /// `if c then a else b`.
    fn chosen(&mut self, args: &[Operand]) -> Dual {
        let condition = self.operand(&args[0]).value;
        match truth_of(condition) {
            Some(true) => return self.operand(&args[1]),
            Some(false) => return self.operand(&args[2]),
            None => {}
        }
        let sides = [(true, args[1]), (false, args[2])].map(|(holds, side)| {
            let known = self.operand(&side).value;
            // On `x >= 1` only the x from 1 on matter for the first side.
            match self.where_it(&args[0], holds) {
                Some((input, range)) => self.within(&side, input, range, &mut Map::default()),
                None => known,
            }
        });
        let mut value = Value::either(sides[0], sides[1]);
        if condition.defined != Defined::Everywhere && value.defined == Defined::Everywhere {
            value.defined = Defined::Unknown;
        }
        Dual {
            value,
            ..Dual::unknown()
        }
    }

    /// The part of the box where a condition about one input holds, or does not. It may be a little more.
    fn where_it(&mut self, condition: &Operand, holds: bool) -> Option<(usize, Interval)> {
        let model = self.model;
        let Operand::Node(id) = condition else {
            return None;
        };
        let InstrKind::Bin { op, a, b } = &model.instrs[*id as usize].kind else {
            return None;
        };
        let (input, other, below) = match (a, b) {
            (Operand::Param(i), o) => (*i, *o, matches!(op, Binop::Lt | Binop::Le)),
            (o, Operand::Param(i)) => (*i, *o, matches!(op, Binop::Gt | Binop::Ge)),
            _ => return None,
        };
        if !matches!(op, Binop::Lt | Binop::Le | Binop::Gt | Binop::Ge) {
            return None;
        }
        let limit = self.operand(&other).value;
        if !limit.range.is_point() || limit.defined != Defined::Everywhere {
            return None;
        }
        let at = limit.range.lo;
        let all = *self.inputs.get(input as usize)?;
        let part = if below == holds {
            Interval::new(all.lo, all.hi.min(at).max(all.lo))
        } else {
            Interval::new(all.lo.max(at).min(all.hi), all.hi)
        };
        Some((input as usize, part))
    }

    /// The value of an operand when one input is in `range`. Where a state is read the value from before is
    /// taken, which is right for the whole box.
    fn within(
        &mut self,
        operand: &Operand,
        input: usize,
        range: Interval,
        seen: &mut Map<Id, Value>,
    ) -> Value {
        let id = match operand {
            Operand::Param(i) if *i as usize == input => {
                return self.operand(operand).value.within(&range);
            }
            Operand::Node(id) => *id,
            _ => return self.operand(operand).value,
        };
        if let Some(known) = seen.get(&id) {
            return *known;
        }
        let model = self.model;
        let before = self.operand(operand);
        let instruction = &model.instrs[id as usize];
        let parts: Vec<Operand> = match &instruction.kind {
            InstrKind::Bin { a, b, .. } => vec![*a, *b],
            InstrKind::Un { a, .. } => vec![*a],
            InstrKind::Call { args, .. } => args.clone(),
            _ => Vec::new(),
        };
        self.steps += 1;
        let state = |o: &Operand| matches!(o, Operand::Slot(_));
        let value = if parts.is_empty() || parts.iter().any(state) || before.whole {
            before.value
        } else {
            let parts: Vec<Value> = parts
                .iter()
                .map(|o| self.within(o, input, range, seen))
                .collect();
            let fresh = match (&instruction.kind, &parts[..]) {
                (InstrKind::Bin { op, .. }, [a, b]) if op.is_predicate() => {
                    crate::value::compare(*op, *a, *b)
                }
                (InstrKind::Bin { op, .. }, [a, b]) => self.arithmetic.binary(*op, *a, *b),
                (
                    InstrKind::Un {
                        op: Unop::Cast(NumType::F64),
                        ..
                    },
                    [a],
                ) => *a,
                (
                    InstrKind::Un {
                        op: Unop::Cast(_), ..
                    },
                    _,
                ) => before.value,
                (InstrKind::Un { op, .. }, [a]) => self.arithmetic.unary(*op, *a),
                (InstrKind::Call { builtin, .. }, all) => self.arithmetic.call(*builtin, all),
                _ => before.value,
            };
            // Both are right, and the one from before may know more about how the value came about.
            fresh.within(&before.value.range)
        };
        seen.insert(id, value);
        value
    }

    /// What the machine has where the instruction gives `out`.
    fn rounded(&mut self, instruction: &Instr, out: &Dual) -> Rc<Rounded> {
        let chosen = matches!(
            instruction.kind,
            InstrKind::Call {
                builtin: Builtin::Select,
                ..
            }
        );
        // A choice has the identity of the side that the real numbers take. The machine may take the other.
        let identity = if chosen { 0 } else { out.identity };
        if identity != 0
            && let Some(known) = self.known.get(&identity)
        {
            return known.clone();
        }
        let operands: Vec<Dual> = match &instruction.kind {
            InstrKind::Bin { a, b, .. } => vec![self.operand(a), self.operand(b)],
            InstrKind::Un { a, .. } => vec![self.operand(a)],
            InstrKind::Call { args, .. } => args.iter().map(|a| self.operand(a)).collect(),
            _ => Vec::new(),
        };
        let machine: Option<Vec<Rc<Rounded>>> =
            operands.iter().map(|d| d.rounded.clone()).collect();
        let (Some(rounding), Some(machine)) = (&mut self.rounding, machine) else {
            return Rc::new(Rounded::unknown());
        };
        let both: Vec<rounding::Both<'_>> = operands
            .iter()
            .zip(&machine)
            .map(|(d, m)| (&d.value, &**m))
            .collect();
        let exact = machine.iter().all(|m| {
            m.error
                .as_ref()
                .is_some_and(|e| *e == rounding::Error::default())
        });
        let made = match (&instruction.kind, &both[..]) {
            // Whole numbers are not rounded, and neither is a conversion that changes nothing.
            _ if out.whole && exact => Rounded::exact(out.value),
            _ if out.whole => Rounded::unknown(),
            (
                InstrKind::Un {
                    op: Unop::Cast(NumType::F64),
                    ..
                },
                _,
            ) => (*machine[0]).clone(),
            (InstrKind::Bin { op, .. }, [a, b]) => rounding.binary(*op, *a, *b, &out.value),
            (InstrKind::Un { op, .. }, [a]) => rounding.unary(*op, *a, &out.value),
            (InstrKind::Call { builtin, .. }, args) => rounding.call(*builtin, args, &out.value),
            _ => Rounded::unknown(),
        };
        let made = Rc::new(made);
        if identity != 0 && self.known.len() < MOST_ORIGINS {
            self.known.insert(identity, made.clone());
        }
        made
    }

    fn repeat(&mut self, trip: &Operand, body: BlockId) {
        let passes = self.operand(trip).value;
        let first = passes.range.lo.trunc();
        // The machine has to go round as often.
        let same = self.rounding.is_none()
            || self.operand(trip).rounded.is_some_and(|r| {
                let of = r.value.range.monotone(f64::trunc);
                r.value.defined == Defined::Everywhere && of == Interval::point(first)
            });
        if !same || passes.defined != Defined::Everywhere || first != passes.range.hi.trunc() {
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

    /// Put the solution of a differential equation into the slots it is about.
    fn flow(&mut self, duration: &Operand, rates: &[(SlotId, Operand)]) {
        let states: Vec<SlotId> = rates.iter().map(|(slot, _)| *slot).collect();
        let mut gather = Gather {
            system: System::default(),
            known: Vec::new(),
            given: states.iter().map(|s| Operand::Slot(*s)).collect(),
        };
        let end = self
            .system(&mut gather, duration, rates)
            .and_then(|()| self.followed(&gather));
        if end.is_none() {
            self.reasons.insert(FLOW);
        }
        for (at, slot) in states.iter().enumerate() {
            let next = match &end {
                Some(end) => {
                    let slopes = end.slopes.get(at).cloned().unwrap_or_default();
                    self.dual(
                        Value::of(end.states[at]),
                        Some(slopes.into_iter().collect()),
                        false,
                        None,
                    )
                }
                None => Dual::unknown(),
            };
            self.slots[*slot as usize] = next;
        }
    }

    fn system(
        &mut self,
        gather: &mut Gather,
        duration: &Operand,
        rates: &[(SlotId, Operand)],
    ) -> Option<()> {
        for (_, rate) in rates {
            let rate = self.gather(gather, rate)?;
            gather.system.rates.push(rate);
        }
        // Were it a state, it would change on the way.
        if gather.given.contains(duration) {
            return None;
        }
        gather.system.duration = self.gather(gather, duration)?;
        Some(())
    }

    fn followed(&mut self, gather: &Gather) -> Option<flow::End> {
        let given: Vec<Dual> = gather.given.iter().map(|o| self.operand(o)).collect();
        let bounded = |d: &Dual| {
            let slopes = d.gradient.as_ref();
            d.value.defined == Defined::Everywhere
                && d.value.range.is_bounded()
                && slopes.is_some_and(|s| s.iter().all(Interval::is_bounded))
        };
        if !given.iter().all(bounded) {
            return None;
        }
        let ranges: Vec<Interval> = given.iter().map(|d| d.value.range).collect();
        let slopes = given
            .into_iter()
            .filter_map(|d| d.gradient.map(|g| g.to_vec()))
            .collect();
        let end = flow::follow(&gather.system, &ranges, &slopes)?;
        self.steps += end.work;
        Some(end)
    }

    /// The position of what an operand is in the system, with everything it is made from.
    fn gather(&mut self, to: &mut Gather, operand: &Operand) -> Option<usize> {
        if let Some((_, at)) = to.known.iter().find(|(o, _)| o == operand) {
            return Some(*at);
        }
        let model = self.model;
        let of_the_loop = |id: &Id| !model.blocks[0].instrs.contains(id);
        let node = match operand {
            Operand::Lit(literal) => Node::Number(Interval::point(literal.as_f64()?)),
            Operand::Node(id) if of_the_loop(id) => match &model.instrs.get(*id as usize)?.kind {
                InstrKind::Bin { op, a, b } => {
                    let exponent = match b {
                        Operand::Lit(v) if *op == Binop::Pow => v.as_f64(),
                        _ => None,
                    };
                    let base = self.gather(to, a)?;
                    match exponent {
                        Some(n) if (1.0..=8.0).contains(&n) && n.fract() == 0.0 => {
                            let mut power = base;
                            for _ in 1..n as u32 {
                                power = to.add(Node::Bin(Binop::Mul, power, base));
                            }
                            to.known.push((*operand, power));
                            return Some(power);
                        }
                        Some(n) => Node::Power(base, n),
                        None => {
                            // A power that is calculated from literals, as in x^(3/2).
                            let other = self.gather(to, b)?;
                            match (op, &to.system.nodes[other]) {
                                (Binop::Pow, Node::Number(v)) if v.is_point() => {
                                    Node::Power(base, v.lo)
                                }
                                _ => Node::Bin(*op, base, other),
                            }
                        }
                    }
                }
                InstrKind::Un {
                    op: Unop::Cast(NumType::F64),
                    a,
                } => {
                    let same = self.gather(to, a)?;
                    to.known.push((*operand, same));
                    return Some(same);
                }
                InstrKind::Un { op, a } => {
                    let a = self.gather(to, a)?;
                    Node::Un(*op, a)
                }
                _ => return None,
            },
            // A state of the flow, or something from before it.
            _ => {
                let known = to.given.iter().position(|o| o == operand);
                let outside = self.operand(operand);
                if known.is_none() && constant(&outside) {
                    Node::Number(outside.value.range)
                } else {
                    Node::Given(known.unwrap_or_else(|| {
                        to.given.push(*operand);
                        to.given.len() - 1
                    }))
                }
            }
        };
        let at = to.add(node);
        to.known.push((*operand, at));
        Some(at)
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
            polynomial: None,
            rounded: None,
        }
    }

    fn combine(&mut self, op: Binop, a: &Dual, b: &Dual) -> Dual {
        let mut value = self.arithmetic.binary(op, a.value, b.value);
        if op == Binop::Mul && a.identity == b.identity && a.identity != 0 {
            let square = a.value.range.square(self.arithmetic.reading);
            value = value.within(&square);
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
        self.expand(op, a, b, &mut plain);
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
                plain.value = plain.value.within(&factored.value.range);
                plain.gradient = match (plain.gradient, factored.gradient) {
                    (Some(p), Some(f)) => {
                        Some(p.iter().zip(f.iter()).map(|(p, f)| p.meet(f)).collect())
                    }
                    (p, f) => p.or(f),
                };
                // The chain is cut here: what follows is a new value, and the next step of a loop
                // factors it again.
            }
            _ => {}
        }
        plain
    }

    /// A value as a polynomial: a constant, the one it already has, or itself as a variable.
    fn polynomial(&mut self, d: &Dual) -> Option<Rc<Polynomial>> {
        if constant(d) && !self.variables.contains_key(&d.identity) {
            return Some(Rc::new(Polynomial::constant(d.value.range)));
        }
        if d.polynomial.is_some() {
            return d.polynomial.clone();
        }
        let slopes = d.gradient.as_ref()?;
        if d.identity == 0 || !d.value.range.is_bounded() || self.variables.len() >= MOST_ORIGINS {
            return None;
        }
        self.variables
            .insert(d.identity, (d.value.range, slopes.to_vec()));
        Some(Rc::new(Polynomial::variable(d.identity)))
    }

    /// Write the result of `op` as a polynomial. When terms have met in it, it may say more about the
    /// result than the operation does.
    fn expand(&mut self, op: Binop, a: &Dual, b: &Dual, out: &mut Dual) {
        if !self.algebra || constant(out) {
            return;
        }
        if constant(a) && constant(b) {
            // Two numbers whose sum is none: the larger is kept as a name, so that subtracting it
            // again gives the smaller one back.
            let larger = a.value.range.magnitude() > b.value.range.magnitude();
            let larger = if larger { a } else { b };
            if let (Some(slopes), true) = (&larger.gradient, larger.identity != 0) {
                let known = (larger.value.range, slopes.to_vec());
                self.variables.insert(larger.identity, known);
            }
        }
        let made = match op {
            Binop::Add | Binop::Sub | Binop::Mul => (self.polynomial(a), self.polynomial(b)),
            Binop::Div if constant(b) => {
                let Some(inverse) = Interval::ONE.div(&b.value.range, Reading::Exact) else {
                    return;
                };
                let inverse = Rc::new(Polynomial::constant(inverse));
                (self.polynomial(a), Some(inverse))
            }
            Binop::Pow if constant(b) && [2.0, 3.0, 4.0].contains(&b.value.range.lo) => {
                let base = self.polynomial(a);
                let mut most = base.clone();
                for _ in 2..b.value.range.lo as u32 {
                    let next = most
                        .as_ref()
                        .zip(base.as_ref())
                        .and_then(|(m, b)| m.times(b));
                    most = next.map(Rc::new);
                }
                (most, base)
            }
            _ => return,
        };
        let (Some(x), Some(y)) = made else { return };
        let minus = || Polynomial::constant(Interval::point(-1.0));
        let (sum, met) = match op {
            Binop::Add => match x.plus(&y) {
                Some(sum) => sum,
                None => return,
            },
            Binop::Sub => match y.times(&minus()).and_then(|y| x.plus(&y)) {
                Some(sum) => sum,
                None => return,
            },
            _ => match x.times(&y) {
                Some(product) => (product, false),
                None => return,
            },
        };
        if met && out.value.range.is_bounded() {
            let (range, slopes) = self.evaluated(&sum);
            out.value = out.value.within(&range);
            if let Some(known) = &mut out.gradient {
                for (known, slope) in known.iter_mut().zip(&slopes) {
                    *known = known.meet(slope);
                }
            }
        }
        out.polynomial = Some(Rc::new(sum));
    }

    /// The range of a polynomial and its derivatives.
    fn evaluated(&self, polynomial: &Polynomial) -> (Interval, Vec<Interval>) {
        let exact = Reading::Exact;
        let mut total = Interval::ZERO;
        let mut slopes = vec![Interval::ZERO; self.directions];
        for (monomial, factor) in polynomial.terms() {
            let powers: Vec<(u64, u32, Interval)> = monomial
                .iter()
                .map(|(which, power)| {
                    let range = self.variables[which].0;
                    (*which, *power, elementary::powi(range, *power))
                })
                .collect();
            let term = powers.iter().fold(*factor, |t, p| t.mul(&p.2, exact));
            total = total.add(&term, exact);
            for (at, (which, power, _)) in powers.iter().enumerate() {
                let (range, own) = &self.variables[which];
                let mut outer = factor.mul(&Interval::point(f64::from(*power)), exact);
                outer = outer.mul(&elementary::powi(*range, power - 1), exact);
                for (other, (.., raised)) in powers.iter().enumerate() {
                    if other != at {
                        outer = outer.mul(raised, exact);
                    }
                }
                for (slope, own) in slopes.iter_mut().zip(own) {
                    *slope = slope.add(&outer.mul(own, exact), exact);
                }
            }
        }
        (total, slopes)
    }

    /// The factor two terms have in common, and what each multiplies it with.
    fn shared(&mut self, a: &Dual, b: &Dual) -> Option<(Dual, Dual, Dual)> {
        let one = Dual {
            value: Value::point(1.0),
            gradient: Some(Slopes::zeros(self.directions)),
            whole: false,
            identity: 0,
            product: None,
            polynomial: None,
            rounded: None,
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
        if kind == NumType::I64 && a.whole && b.whole {
            return self.whole(op, a, b);
        }
        let out = if self.arithmetic.reading == Reading::Exact {
            self.combine_exactly(op, a, b)
        } else {
            self.combine(op, a, b)
        };
        if matches!(kind, NumType::F64 | NumType::Unit) {
            return out;
        }
        self.stored(out.value, out.gradient, instruction, None)
    }

    /// Whole numbers are calculated without rounding in both readings, as long as each is one that
    /// binary64 can hold.
    fn whole(&mut self, op: Binop, a: &Dual, b: &Dual) -> Dual {
        let reading = std::mem::replace(&mut self.arithmetic.reading, Reading::Exact);
        let out = if reading == Reading::Exact {
            self.combine_exactly(op, a, b)
        } else {
            self.combine(op, a, b)
        };
        self.arithmetic.reading = reading;
        // The interpreter answers 0 to a division by zero or an overflow, and flags it.
        let certain = out.value.defined == Defined::Everywhere && op != Binop::Div;
        if !certain || out.value.range.magnitude() > LARGEST_WHOLE {
            return self.give_up(WHOLE);
        }
        Dual { whole: true, ..out }
    }

    fn unary(&mut self, op: Unop, a: &Dual, instruction: &Instr) -> Dual {
        // A copy, which is how the value a state had is kept.
        if op == Unop::Cast(if a.whole { NumType::I64 } else { NumType::F64 }) {
            return a.clone();
        }
        if let Unop::Cast(_) = op {
            return self.stored(a.value, a.gradient.clone(), instruction, None);
        }
        let value = self.arithmetic.unary(op, a.value);
        let gradient = gradient::unary(op, (&a.value, &a.gradient), &value);
        let origin = (a.identity != 0).then_some((op.name(), a.identity, 0));
        let mut out = self.stored(value, gradient, instruction, origin);
        if op == Unop::Neg && self.arithmetic.reading == Reading::Exact && !out.whole {
            let minus = self.operand(&Operand::Lit(Lit::F64(-1.0)));
            self.expand(Binop::Mul, a, &minus, &mut out);
        }
        out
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
        let mut out = self.read(operand);
        // The machine reads inputs and literals as they are.
        if self.rounding.is_some() && matches!(operand, Operand::Lit(_) | Operand::Param(_)) {
            out.rounded = Some(Rc::new(Rounded::exact(out.value)));
        }
        out
    }

    fn read(&mut self, operand: &Operand) -> Dual {
        match operand {
            Operand::Lit(Lit::F32(_)) => self.give_up(SINGLE),
            Operand::Lit(literal) => {
                let value = Value::point(literal.as_f64().unwrap_or(f64::NAN));
                let slopes = Some(Slopes::zeros(self.directions));
                let bits = value.range.lo.to_bits();
                self.dual(
                    value,
                    slopes,
                    matches!(literal, Lit::I64(_)),
                    Some(("literal", bits, 0)),
                )
            }
            Operand::Param(i) => {
                if let Some((_, known)) = self.substituted.iter().find(|(s, _)| s == i) {
                    return known.clone();
                }
                let i = *i as usize;
                let (Some(range), Some(input)) = (self.inputs.get(i), self.model.params.get(i))
                else {
                    return Dual::unknown();
                };
                let mut slopes = Slopes::zeros(self.directions);
                if let Some(own) = slopes.get_mut(i) {
                    *own = Interval::ONE;
                }
                Dual {
                    value: Value::of(*range).with_ends(self.ends[i]),
                    gradient: Some(slopes),
                    whole: input.ty.num == NumType::I64,
                    // An input is the same number wherever it is read.
                    identity: u64::MAX - i as u64,
                    product: None,
                    polynomial: None,
                    rounded: None,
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

/// The input that one side of `residual = left - right` is, with the other side, where that side does not read
/// the input itself.
fn input_side(model: &Model, residual: &Operand) -> Option<(u16, Operand)> {
    let Operand::Node(id) = residual else {
        return None;
    };
    let InstrKind::Bin {
        op: Binop::Sub,
        a,
        b,
    } = &model.instrs.get(*id as usize)?.kind
    else {
        return None;
    };
    for (side, other) in [(a, b), (b, a)] {
        if let Operand::Param(input) = side
            && !reads(model, other, *input)
        {
            return Some((*input, *other));
        }
    }
    None
}

fn reads(model: &Model, operand: &Operand, input: u16) -> bool {
    let mut pending = vec![*operand];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(operand) = pending.pop() {
        match operand {
            Operand::Param(p) if p == input => return true,
            Operand::Node(id) if (id as usize) < model.instrs.len() && seen.insert(id) => {
                pending.extend(crate::statement::operands(model, id));
            }
            _ => {}
        }
    }
    false
}
