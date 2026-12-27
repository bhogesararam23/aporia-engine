//! "For every n, however large": mathematical induction over a loop.
//!
//! `loop n { ... }` is followed round by round for each n of the domain, which says nothing about the n
//! after its end. Here the rounds are not carried out. Two ways are tried, and both are induction:
//!
//! 1. *A closed form of the state.* If a round adds a polynomial in the number of rounds, the state is
//!    another polynomial in it (Faulhaber's formulas). That it is the right one is then checked: it is the
//!    start for no rounds, and from k rounds to k + 1 it does what the body does, as an identity.
//! 2. *The rule carries itself.* The rule holds at the smallest n. Assume it after k rounds; then what the
//!    body makes of it has to follow, for every k and every value of the other inputs. Bernoulli proved
//!    his inequality like that.
//!
//! What cannot be shown this way is not said to be false. A stronger rule often works where the one that
//! is wanted does not.

use crate::algebra::{Algebra, Attempt, PARTS_ON_THE_WAY, Quotient, Region, decide};
use crate::evaluate::{Goal, assumed_ends, goals};
use crate::exact::{Form, Rational, Sign, Variable, Written};
use crate::interval::Interval;
use aporia_ir::{
    BlockId, Claim, CmpOp, ConstraintKind, Domain, InstrKind, Model, NumType, Operand, SlotId,
};

/// A rule that is proven for all whole numbers from `from` on, in the place of input number `input`.
#[derive(Clone, Debug, PartialEq)]
pub struct Induction {
    pub input: usize,
    pub from: f64,
    /// The states that have a closed form, and the variable in it that stands for the number of rounds.
    pub states: Vec<(String, Written)>,
    pub rounds: usize,
}

/// Try to prove rule number `rule` for every value of a whole-number input that counts the rounds of a
/// loop, and for the other inputs on their whole domain.
pub fn for_every_number(model: &Model, rule: usize, inputs: &[Interval]) -> Option<Induction> {
    let own = &model.constraints.get(rule)?.kind;
    let goal = *goals(model, rule).first()?;
    let (ConstraintKind::Cmp { cmp, .. }, Some(claim)) = (own, goal.claim().copied()) else {
        return None;
    };
    for (input, param) in model.params.iter().enumerate() {
        let from = match param.domain {
            Domain::Interval { lo, .. } if param.ty.num == NumType::I64 && lo >= 0.0 => lo.ceil(),
            _ => continue,
        };
        let Some(at) = the_loop(model, input) else {
            continue;
        };
        let attempt = Trial {
            model,
            goal,
            claim,
            cmp: *cmp,
            inputs,
            input,
            from,
            at,
        };
        if attempt.closed().is_some() || attempt.carried().is_some() {
            let round = attempt.round()?;
            let states = round.state.iter().filter_map(|part| match &part.known {
                Known::Closed(form) if form.bottom.as_number()? == Rational::one() => {
                    let name = model.slots.get(part.slot as usize)?.name.clone();
                    Some((name, form.top.written()))
                }
                _ => None,
            });
            return Some(Induction {
                input,
                from,
                states: states.collect(),
                rounds: round.rounds,
            });
        }
    }
    None
}

/// Where in the program the loop stands that runs as often as `input` says, if it is the only one that
/// hangs on it.
fn the_loop(model: &Model, input: usize) -> Option<usize> {
    let entry = &model.blocks.first()?.instrs;
    let own = |trip: &Operand| *trip == Operand::Param(input as u16);
    let mut loops = entry.iter().enumerate().filter_map(|(at, id)| {
        let kind = &model.instrs.get(*id as usize)?.kind;
        matches!(kind, InstrKind::For { trip, .. } if own(trip)).then_some(at)
    });
    let first = loops.next()?;
    loops.next().is_none().then_some(first)
}

struct Trial<'a> {
    model: &'a Model,
    goal: Goal,
    claim: Claim,
    cmp: CmpOp,
    inputs: &'a [Interval],
    input: usize,
    from: f64,
    /// The position of the loop in the first block.
    at: usize,
}

/// The program before its loop, and what the loop does to the state in one round.
struct Round<'a> {
    run: Algebra<'a>,
    body: BlockId,
    /// The number of rounds that are done.
    rounds: Variable,
    /// What each changed slot is after `rounds` rounds: a closed form, or a variable of its own.
    state: Vec<Part>,
}

struct Part {
    slot: SlotId,
    /// The interpreter holds it as an integer.
    whole: bool,
    known: Known,
}

#[derive(Clone)]
enum Known {
    Closed(Quotient),
    Open(Variable),
}

impl<'a> Trial<'a> {
    fn region(&self, inputs: &[Interval]) -> Region {
        Region::new(inputs, assumed_ends(self.model, inputs))
    }

    /// Follow the program up to the loop, and find closed forms for as much of the state as possible.
    fn round(&self) -> Option<Round<'a>> {
        let entry = &self.model.blocks[0].instrs;
        let InstrKind::For { body, .. } = self.model.instrs[entry[self.at] as usize].kind else {
            return None;
        };
        // The counted input is one number in the first block, and the loop has to do without it: a step
        // of 1/n is another program for every n, and induction goes from one n to the next.
        let mut run = Algebra::new(self.model, &self.region(self.inputs))?;
        run.instead = Some((self.input, None));
        for id in &entry[..self.at] {
            // What needs the number of rounds waits until after the loop. That is only the same when it
            // does not look at the state.
            let kind = &self.model.instrs[*id as usize].kind;
            if run.instruction(*id).is_none() && !waits(kind) {
                return None;
            }
        }
        let rounds = run.unlimited(Some(&Rational::zero()));
        let mut changed = Vec::new();
        written(self.model, body, &mut changed);
        let start: Vec<Quotient> = changed
            .iter()
            .map(|s| run.slots.get(*s as usize).cloned())
            .collect::<Option<_>>()?;
        let mut round = Round {
            state: changed
                .iter()
                .zip(&start)
                .map(|(slot, start)| Part {
                    slot: *slot,
                    whole: start.whole,
                    known: Known::Open(run.unlimited(None)),
                })
                .collect(),
            run,
            body,
            rounds,
        };
        for _ in 0..changed.len() {
            // One at a time: what a round does to the others is another formula once this one is known.
            let after = round.after()?;
            let found = start.iter().enumerate().find_map(|(at, start)| {
                let Known::Open(own) = round.state[at].known else {
                    return None;
                };
                Some((at, round.closed_form(own, start, &after[at])?))
            });
            let Some((at, closed)) = found else {
                break;
            };
            round.state[at].known = Known::Closed(closed);
        }
        // That the closed forms are right is shown here, whatever was thought to find them.
        let after = round.after()?;
        for (part, (start, after)) in round.state.iter().zip(start.iter().zip(&after)) {
            if let Known::Closed(closed) = &part.known {
                let first = at_rounds(closed, rounds, &Form::zero())?;
                let next = at_rounds(closed, rounds, &one_more(rounds))?;
                if !round.same(&first, start) || !round.same(&next, after) {
                    return None;
                }
            }
        }
        Some(round)
    }

    /// The first way: the whole state has a closed form, so the rule is about a polynomial in n.
    fn closed(&self) -> Option<()> {
        let Round {
            mut run,
            body,
            rounds,
            state,
        } = self.round()?;
        run.gone = instructions(self.model, body);
        let n = run.unlimited(Some(&Rational::of(self.from)?));
        for part in &state {
            if matches!(part.known, Known::Open(_)) {
                return None;
            }
            run.slots[part.slot as usize] = at_rounds(&part.formula(), rounds, &Form::variable(n))?;
        }
        run.instead = Some((self.input, Some(Form::variable(n))));
        self.rest(&mut run)?;
        matches!(run.conclude(&self.goal)?, Attempt::Decided(true, _)).then_some(())
    }

    /// The second way: from the rule after k rounds to the rule after k + 1.
    fn carried(&self) -> Option<()> {
        let mut round = self.round()?;
        let after = round.after()?;
        let k = round.run.unlimited(Some(&Rational::of(self.from)?));
        let before: Vec<Quotient> = round.state.iter().map(Part::formula).collect();
        let slots: Vec<SlotId> = round.state.iter().map(|part| part.slot).collect();
        let here = |q: &Quotient| at_rounds(q, round.rounds, &Form::variable(k));
        let now: Vec<Quotient> = before.iter().map(here).collect::<Option<_>>()?;
        let next: Vec<Quotient> = after.iter().map(here).collect::<Option<_>>()?;
        let run = &mut round.run;
        run.gone = instructions(self.model, round.body);
        // What was put off before the loop, and what comes after it.
        let entry = &self.model.blocks[0].instrs;
        let mut again: Vec<u32> = entry[..self.at]
            .iter()
            .copied()
            .filter(|id| !run.known(*id))
            .collect();
        again.extend(&entry[self.at + 1..]);
        let mut gap = |state: &[Quotient], n: &Form| -> Option<Form> {
            for (slot, value) in slots.iter().zip(state) {
                run.slots[*slot as usize] = value.clone();
            }
            // The input stands for k and for k + 1 in turn.
            run.instead = Some((self.input, Some(n.clone())));
            run.forget(&again);
            self.rest(run)?;
            let gap = run.gap(&self.claim)?;
            Some((*gap.top).clone())
        };
        let now = gap(&now, &Form::variable(k))?;
        let next = gap(&next, &one_more(k))?;
        let states: Vec<Variable> = round
            .state
            .iter()
            .filter_map(|part| match part.known {
                Known::Open(v) => Some(v),
                Known::Closed(_) => None,
            })
            .collect();
        if self.cmp == CmpOp::Le
            && let Some((equal, tolerance)) = round.run.inside(&now)
        {
            return self.equality(&round.run, &equal, &next, &tolerance, &states);
        }
        // So that the rule always says "not negative" or "positive".
        let (now, next) = match self.cmp {
            CmpOp::Ge | CmpOp::Gt => (now, next),
            CmpOp::Le | CmpOp::Lt => (now.neg(), next.neg()),
            CmpOp::EqApprox => return None,
        };
        // Write one part of the state in terms of the rule, which is assumed: g = a s + b.
        let run = &mut round.run;
        let assumed = run.unlimited(Some(&Rational::zero()));
        for state in &states {
            let parts = now.along(*state);
            let [rest, factor] = &parts[..] else {
                continue;
            };
            let Some(factor) = factor.as_number() else {
                continue;
            };
            let state_is = Form::variable(assumed)
                .minus(rest)
                .scaled(&Rational::one().over(&factor)?);
            let step = next.with(*state, &state_is)?;
            if step.variables().iter().any(|v| states.contains(v)) {
                continue;
            }
            let follows = match run.sign(&step, PARTS_ON_THE_WAY) {
                Some(Sign::Positive) => true,
                Some(Sign::NotNegative) => matches!(self.cmp, CmpOp::Ge | CmpOp::Le),
                _ => false,
            };
            if follows {
                return self.first();
            }
        }
        None
    }

    /// The rule says that `now` is nearly zero. It is proven that it is zero: for the smallest n, and
    /// after one more round if it was before.
    fn equality(
        &self,
        run: &Algebra<'_>,
        now: &Form,
        next: &Form,
        tolerance: &Rational,
        states: &[Variable],
    ) -> Option<()> {
        let follows = |state: &Variable| -> Option<()> {
            let (next, _) = run.inside(next)?;
            let parts = now.along(*state);
            let [rest, factor] = &parts[..] else {
                return None;
            };
            let factor = factor.as_number()?;
            let state_is = rest.scaled(&Rational::whole(-1).over(&factor)?);
            next.with(*state, &state_is)?.is_zero().then_some(())
        };
        let zero = |form: &Form| form.as_number() == Some(tolerance.neg());
        if !zero(next) {
            states.iter().find_map(follows)?;
        }
        let mut inputs = self.inputs.to_vec();
        inputs[self.input] = Interval::point(self.from);
        let mut first = Algebra::new(self.model, &self.region(&inputs))?;
        first.block(0)?;
        let first = first.gap(&self.claim)?;
        (first.bottom.as_number()? == Rational::one() && zero(&first.top)).then_some(())
    }

    /// The rule at the smallest n, with the rounds carried out.
    fn first(&self) -> Option<()> {
        let mut inputs = self.inputs.to_vec();
        inputs[self.input] = Interval::point(self.from);
        matches!(
            decide(self.model, &self.goal, &self.region(&inputs)).0,
            Attempt::Decided(true, _)
        )
        .then_some(())
    }

    /// What the program does after the loop.
    fn rest(&self, run: &mut Algebra<'a>) -> Option<()> {
        for id in &self.model.blocks[0].instrs[self.at + 1..] {
            run.instruction(*id)?;
        }
        Some(())
    }
}

/// Whether an instruction can be carried out later just as well: it has no effect, and reads no state.
fn waits(kind: &InstrKind) -> bool {
    let steady = |o: &Operand| !matches!(o, Operand::Slot(_));
    match kind {
        InstrKind::Bin { a, b, .. } => steady(a) && steady(b),
        InstrKind::Un { a, .. } => steady(a),
        InstrKind::Call { args, .. } => args.iter().all(steady),
        _ => false,
    }
}

impl Part {
    fn formula(&self) -> Quotient {
        let mut out = match &self.known {
            Known::Closed(q) => q.clone(),
            Known::Open(v) => Quotient::of(Form::variable(*v)),
        };
        out.whole = self.whole;
        out
    }
}

impl Round<'_> {
    /// The state after one more round.
    fn after(&mut self) -> Option<Vec<Quotient>> {
        for part in &self.state {
            self.run.slots[part.slot as usize] = part.formula();
        }
        self.run.block(self.body)?;
        let after = self.state.iter();
        after
            .map(|part| self.run.slots.get(part.slot as usize).cloned())
            .collect()
    }

    /// If a round adds something that only hangs on the number of rounds, the sum over all rounds.
    fn closed_form(&self, own: Variable, start: &Quotient, after: &Quotient) -> Option<Quotient> {
        let open = |form: &Form| {
            let variables = form.variables();
            let mut state = self.state.iter().map(|part| &part.known);
            state.any(|k| matches!(k, Known::Open(v) if variables.contains(v)))
        };
        let own = Quotient::of(Form::variable(own));
        let added = self.run.add(after, &Algebra::neg(&own))?;
        if added.bottom.as_number()? != Rational::one() || open(&added.top) {
            return None;
        }
        let sum = sum_below(&added.top, self.rounds)?;
        self.run.add(start, &Quotient::of(sum))
    }

    fn same(&self, a: &Quotient, b: &Quotient) -> bool {
        let gap = self.run.add(a, &Algebra::neg(b));
        gap.is_some_and(|gap| gap.top.is_zero())
    }
}

fn one_more(v: Variable) -> Form {
    Form::variable(v).plus(&Form::one())
}

fn at_rounds(q: &Quotient, rounds: Variable, instead: &Form) -> Option<Quotient> {
    let bottom = q.bottom.with(rounds, instead)?;
    let mut out = Quotient::of(q.top.with(rounds, instead)?);
    // The divisor was shown to be positive for every number of rounds.
    out.bottom = std::rc::Rc::new(bottom);
    out.whole = q.whole;
    Some(out)
}

/// The sum of `form` for the variable from 0 to `v - 1`, as a polynomial in `v`.
///
/// The sums of the powers follow from each other: `(j + 1)^(p + 1) - j^(p + 1)` adds up to `v^(p + 1)`,
/// and by the binomial theorem it is a combination of the powers up to `p`.
fn sum_below(form: &Form, v: Variable) -> Option<Form> {
    let mut sums: Vec<Form> = Vec::new();
    let mut out = Form::zero();
    for (p, part) in form.along(v).iter().enumerate() {
        let p = p as u32;
        let mut sum = Form::variable(v).power(p + 1)?;
        let mut binomial = Rational::one();
        for (i, lower) in (0..).zip(&sums) {
            sum = sum.minus(&lower.scaled(&binomial));
            binomial = binomial
                .times(&Rational::whole((p + 1 - i).into()))
                .over(&Rational::whole((i + 1).into()))?;
        }
        sums.push(sum.scaled(&Rational::one().over(&Rational::whole((p + 1).into()))?));
        out = out.plus(&part.times(sums.last()?)?);
    }
    Some(out)
}

/// The slots a block writes, with those of the loops in it.
fn written(model: &Model, block: BlockId, out: &mut Vec<SlotId>) {
    for id in instructions(model, block) {
        if let InstrKind::Write { slot, .. } = &model.instrs[id as usize].kind
            && !out.contains(slot)
        {
            out.push(*slot);
        }
    }
}

fn instructions(model: &Model, block: BlockId) -> Vec<u32> {
    let mut out = Vec::new();
    for id in &model.blocks[block as usize].instrs {
        out.push(*id);
        if let InstrKind::For { body, .. } = &model.instrs[*id as usize].kind {
            out.extend(instructions(model, *body));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exact::with_budget;

    #[test]
    fn sums_of_powers() {
        // 0^3 + 1^3 + ... + (n - 1)^3 = (n (n - 1) / 2)^2, which Nicomachus knew.
        let n = Form::variable(0);
        let sum = with_budget(1_000_000, || sum_below(&n.power(3)?, 0)).0;
        let half = with_budget(1_000_000, || {
            let square = n.times(&n.minus(&Form::one()))?.power(2)?;
            Some(square.scaled(&Rational::ratio(1, 4)))
        });
        assert_eq!(sum, half.0);
    }
}
