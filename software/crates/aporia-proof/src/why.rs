//! Why a rule is not proven, and what would help.
//!
//! "Undecided" says neither that the statement is false nor that it is true. A proof fails for one of a few reasons,
//! and each of them asks for something else: a border cannot be cut finely enough, two sides that meet need algebra,
//! a value that may not exist needs a condition, bounds that are too wide need another way to write the formula, and
//! a search that was still getting somewhere needs more boxes. The prover has what it takes to tell them apart. That
//! trying points separates most failed proofs is an old finding (Petiot and others, "Your proof fails? Testing helps
//! to find the reason", 2015).

use crate::evaluate::{self, Follow, each_value, ends, goals, judge, together};
use crate::interval::{Interval, Reading};
use crate::prove::{Part, Proof, Side, Sides};
use crate::statement::{Closest, closest, uses_of};
use crate::value::Defined;
use aporia_ir::{ConstraintKind, Domain, Id, InstrKind, Model, NumType, Operand, Param};

/// A range of one input on which the rule is proven, for all of the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Narrower {
    pub input: usize,
    pub range: Interval,
    /// Its share of the input's own range.
    pub kept: f64,
}

/// Why the largest undecided part is undecided.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// The rule holds on one side and is broken on the other. A sliver between them always stays.
    Border,
    /// The two sides are the same number at `place`, or nearly, so bounds never come apart there.
    Meets { place: Vec<f64>, value: f64 },
    /// This instruction may have no value for some input of the part.
    Undefined { at: Id, part: Sides },
    /// The bounds of this instruction are `times` as wide as what it was seen to take, and its operands' are not.
    Wide {
        at: Id,
        times: f64,
        /// The inputs that occur more than once in it.
        again: Vec<usize>,
        part: Sides,
    },
    /// The machine rounds by more than what lies between the two sides.
    Rounding { between: f64 },
    /// The program does something that is not followed.
    NotFollowed(&'static str),
    /// Nothing special: the boxes ran out. With so many times as many it may be decided.
    Boxes { judged: usize },
}

/// The largest range of one input in which every part is proven, whatever the other inputs are. For a rule that is
/// proven somewhere and not everywhere.
#[must_use]
pub fn narrower(model: &Model, proof: &Proof) -> Option<Narrower> {
    let mut best: Option<Narrower> = None;
    for (input, param) in model.params.iter().enumerate() {
        let Domain::Interval { .. } = param.domain else {
            continue;
        };
        let whole = param.ty.num == NumType::I64;
        let next = if whole { 1.0 } else { 0.0 };
        let mut all: Vec<Interval> = proof.parts.iter().map(|p| p.sides[input].range).collect();
        all.sort_by(|a, b| a.lo.total_cmp(&b.lo));
        let ends = all.iter().copied().reduce(|a, b| a.hull(&b))?;
        // What is not proven, along this input.
        let mut open: Vec<Interval> = proof
            .parts
            .iter()
            .filter(|p| p.verdict != Some(true))
            .map(|p| p.sides[input].range)
            .collect();
        open.sort_by(|a, b| a.lo.total_cmp(&b.lo));
        let mut from = ends.lo;
        let last = Interval::point(f64::INFINITY);
        for gap in open.into_iter().chain([last]) {
            let to = if gap == last { ends.hi } else { gap.lo - next };
            if from < to || (whole && from <= to) {
                let kept = share(from, to, ends, next);
                if best.as_ref().is_none_or(|b| kept > b.kept) {
                    best = Some(Narrower {
                        input,
                        range: Interval::new(from, to),
                        kept,
                    });
                }
            }
            if gap != last {
                from = from.max(gap.hi + next);
            }
        }
    }
    best.filter(|b| b.kept > 0.01)
}

fn share(from: f64, to: f64, ends: Interval, next: f64) -> f64 {
    let all = ends.width() + next;
    if all.is_finite() && all > 0.0 {
        return (to - from + next) / all;
    }
    // Of a range without an end, a part without one as well is the better answer.
    if from.is_infinite() || to.is_infinite() {
        0.9
    } else {
        0.1
    }
}

/// Why the rule is not decided everywhere. `None` when it is.
#[must_use]
pub fn why(model: &Model, rule: usize, proof: &Proof) -> Option<Why> {
    let undecided = proof.parts.iter().filter(|p| p.verdict.is_none());
    let part = undecided.max_by(|a, b| volume(a, model).total_cmp(&volume(b, model)))?;
    let limits = [
        evaluate::EXTERNAL,
        evaluate::SINGLE,
        evaluate::STEPS,
        evaluate::PASSES,
        evaluate::FLOW,
        evaluate::WHOLE,
    ];
    if let Some(reason) = limits.into_iter().find(|r| proof.reasons.contains(r)) {
        return Some(Why::NotFollowed(reason));
    }
    let ranges: Vec<Interval> = part.sides.iter().map(|s| s.range).collect();
    if let Some(at) = undefined(model, rule, &ranges) {
        return Some(Why::Undefined {
            at,
            part: part.sides.clone(),
        });
    }
    if proof.broken > 0.0 && proof.undecided < 0.01 {
        return Some(Why::Border);
    }
    if let Some(found) = meets(model, rule, proof, part) {
        return Some(match proof.reading {
            Reading::Exact => found,
            Reading::Computed => rounding(model, rule, &ranges).unwrap_or(found),
        });
    }
    if let Some(found) = wide(model, rule, part) {
        return Some(found);
    }
    Some(Why::Boxes {
        judged: proof.judged,
    })
}

fn volume(part: &Part, model: &Model) -> f64 {
    let one = |(side, input): (&Side, &Param)| match &input.domain {
        Domain::Interval { lo, hi } if (hi - lo).is_finite() => {
            (side.range.width() + 1e-300) / (hi - lo)
        }
        _ => 1.0,
    };
    part.sides.iter().zip(&model.params).map(one).product()
}

/// The first instruction that the rule needs and that may have no value on the box, although all it is made of has.
fn undefined(model: &Model, rule: usize, ranges: &[Interval]) -> Option<Id> {
    let needed = uses_of(model, rule);
    let (left_out, _) = ends(model, &goals(model, rule), ranges);
    let values = each_value(model, ranges, &left_out);
    let exists = |o: &Operand| match o {
        Operand::Node(id) => values[*id as usize].is_none_or(|v| v.defined == Defined::Everywhere),
        _ => true,
    };
    (0..model.instrs.len() as Id).find(|id| {
        let Some(value) = values[*id as usize] else {
            return false;
        };
        needed.contains(id)
            && model.solution(*id).is_none()
            && value.defined != Defined::Everywhere
            && operands(model, *id).iter().all(exists)
    })
}

fn operands(model: &Model, id: Id) -> Vec<Operand> {
    match &model.instrs[id as usize].kind {
        InstrKind::Bin { a, b, .. } => vec![*a, *b],
        InstrKind::Un { a, .. } => vec![*a],
        InstrKind::Call { args, .. } => args.clone(),
        _ => Vec::new(),
    }
}

/// Whether the two sides are the same at some point of what is undecided.
fn meets(model: &Model, rule: usize, proof: &Proof, largest: &Part) -> Option<Why> {
    let same = |part: &Part, near: f64| {
        let found = closest_in(model, rule, part)?;
        let size = found.sides.0.abs().max(found.sides.1.abs());
        let near = near * size.max(found.farthest).max(f64::MIN_POSITIVE);
        (found.at_most.abs() <= near).then_some(Why::Meets {
            place: found.place,
            value: found.sides.0,
        })
    };
    simple_places(proof)
        .iter()
        .find_map(|part| same(part, 1e-15))
        .or_else(|| same(largest, 1e-9))
}

/// For some undecided parts the point in them that is written with the fewest digits. A search ends near the place that
/// makes trouble, which is mostly a number with few digits, and then it is there exactly.
fn simple_places(proof: &Proof) -> Vec<Part> {
    let digits = |v: f64| format!("{v}").len();
    let undecided = proof.parts.iter().filter(|p| p.verdict.is_none());
    let mut simple: Vec<(usize, Part)> = undecided
        .map(|part| {
            let mut at = part.clone();
            for side in &mut at.sides {
                side.range = Interval::point(simplest(side));
            }
            let all = at.sides.iter().map(|s| digits(s.range.lo)).sum();
            (all, at)
        })
        .collect();
    simple.sort_by_key(|(digits, _)| *digits);
    simple.truncate(PARTS_TRIED);
    simple.into_iter().map(|(_, at)| at).collect()
}

/// The number of a range that is written with the fewest digits.
fn simplest(side: &Side) -> f64 {
    let Interval { lo, hi } = side.range;
    if lo <= 0.0 && hi >= 0.0 {
        return 0.0;
    }
    let middle = side.range.midpoint();
    (0..17)
        .filter_map(|digits| format!("{middle:.digits$e}").parse().ok())
        .find(|v| lo <= *v && *v <= hi)
        .unwrap_or(middle)
}

/// What has no value at a point, of all that the rule needs: the first one, on which the others hang.
#[must_use]
pub fn without_value(model: &Model, rule: usize, point: &[f64]) -> Option<Id> {
    let at: Vec<Interval> = point.iter().map(|v| Interval::point(*v)).collect();
    let values = each_value(model, &at, &vec![[false, false]; at.len()]);
    let mut needed = uses_of(model, rule).into_iter();
    needed.find(|id| values[*id as usize].is_some_and(|v| v.defined == Defined::Nowhere))
}

/// How far the machine can be off on the box where the two sides meet.
fn rounding(model: &Model, rule: usize, ranges: &[Interval]) -> Option<Why> {
    let goals = goals(model, rule);
    let free = vec![[false, false]; ranges.len()];
    let seen = judge(
        model,
        (&goals[..1], &free),
        ranges,
        Reading::Exact,
        20_000_000,
        Follow::Rounding,
    );
    let off = seen.goals[0].off?;
    (off > 0.0).then_some(Why::Rounding { between: off })
}

/// The instruction whose bounds grow wider than those of what it is made of explain.
fn wide(model: &Model, rule: usize, part: &Part) -> Option<Why> {
    let ranges: Vec<Interval> = part.sides.iter().map(|s| s.range).collect();
    if ranges.iter().any(|r| !r.is_bounded()) {
        return None;
    }
    let needed = uses_of(model, rule);
    let free = vec![[false, false]; ranges.len()];
    let bounds = each_value(model, &ranges, &free);
    let mut seen: Vec<Option<Interval>> = vec![None; model.instrs.len()];
    for point in points(part, 200) {
        let point: Vec<Interval> = point.into_iter().map(Interval::point).collect();
        for (at, value) in seen.iter_mut().zip(each_value(model, &point, &free)) {
            if let Some(v) = value.filter(|v| v.defined == Defined::Everywhere) {
                *at = Some(at.map_or(v.range, |a: Interval| a.hull(&v.range)));
            }
        }
    }
    let loose = |id: Id| -> f64 {
        let (Some(b), Some(s)) = (bounds[id as usize], seen[id as usize]) else {
            return 1.0;
        };
        if s.width() > 0.0 {
            (b.range.width() / s.width()).max(1.0)
        } else if b.range.width() > 0.0 {
            f64::INFINITY
        } else {
            1.0
        }
    };
    let mut best: Option<(Id, f64)> = None;
    for id in needed {
        let own = loose(id);
        let inner = operands(model, id)
            .iter()
            .map(|o| match o {
                Operand::Node(n) => loose(*n),
                _ => 1.0,
            })
            .fold(1.0, f64::max);
        let more = own / inner;
        if own > 1.5 && more.is_finite() && best.is_none_or(|(_, b)| more > b) {
            best = Some((id, more));
        }
    }
    let (at, more) = best?;
    let again: Vec<usize> = (0..model.params.len())
        .filter(|i| occurrences(model, at, *i, 0) > 1)
        .collect();
    (more > 1.5 && !again.is_empty()).then(|| Why::Wide {
        at,
        times: loose(at),
        again,
        part: part.sides.clone(),
    })
}

/// How often an input is read in the formula of an instruction, up to a few.
fn occurrences(model: &Model, id: Id, input: usize, depth: usize) -> usize {
    if depth > 40 {
        return 0;
    }
    let mut out = 0;
    for o in operands(model, id) {
        out += match o {
            Operand::Param(i) if i as usize == input => 1,
            Operand::Node(n) => occurrences(model, n, input, depth + 1),
            _ => 0,
        };
        if out > 4 {
            break;
        }
    }
    out
}

/// A point at which the rule is false, where no box around it is broken as a whole. Trying points is not a proof that
/// a rule holds, and one point is a proof that it does not.
pub(crate) fn counterexample(model: &Model, rule: usize, proof: &Proof) -> Option<Vec<f64>> {
    if model.equation(rule as u16).is_some() || proof.parts.iter().any(|p| p.verdict == Some(false))
    {
        return None;
    }
    let mut undecided: Vec<&Part> = proof.parts.iter().filter(|p| p.verdict.is_none()).collect();
    undecided.sort_by(|a, b| volume(b, model).total_cmp(&volume(a, model)));
    let goals = goals(model, rule);
    let mut steps = 0;
    let mut false_at = |point: &[f64]| {
        let at: Vec<Interval> = point.iter().map(|v| Interval::point(*v)).collect();
        let free = vec![[false, false]; at.len()];
        let what = (&goals[..], &free[..]);
        let seen = judge(model, what, &at, proof.reading, 1_000_000, Follow::Values);
        steps += seen.steps;
        (together(&seen.verdicts()) == Some(false), steps < 5_000_000)
    };
    for at in simple_places(proof) {
        let point: Vec<f64> = at.sides.iter().map(|s| s.range.lo).collect();
        if within(&point, &at) && false_at(&point).0 {
            return Some(point);
        }
    }
    for (n, part) in undecided.into_iter().take(PARTS_TRIED).enumerate() {
        let place = if n == 0 {
            closest_in(model, rule, part)
        } else {
            None
        };
        let place = place.map(|c| c.place).filter(|p| within(p, part));
        let simple: Vec<f64> = part.sides.iter().map(simplest).collect();
        let simple = Some(simple).filter(|p| within(p, part));
        for point in place
            .into_iter()
            .chain(simple)
            .chain(points(part, POINTS_TRIED).filter(|p| within(p, part)))
        {
            let (found, more) = false_at(&point);
            if found {
                return Some(point);
            }
            if !more {
                return None;
            }
        }
    }
    None
}

const PARTS_TRIED: usize = 40;
const POINTS_TRIED: usize = 40;

fn within(point: &[f64], part: &Part) -> bool {
    let mut both = point.iter().zip(&part.sides);
    both.all(|(v, side)| {
        // Without an end is not a number.
        v.is_finite()
            && side.range.lo <= *v
            && *v <= side.range.hi
            && (!side.whole || v.fract() == 0.0)
    })
}

/// The middle of a part, its corners, and points between them that are the same every time.
fn points(part: &Part, most: usize) -> impl Iterator<Item = Vec<f64>> {
    let sides = part.sides.clone();
    let corners = 1usize << sides.len().min(4);
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..most).map(move |n| {
        let one = |(i, side): (usize, &Side)| {
            let t = match n {
                0 => 0.5,
                n if n <= corners => ((n - 1) >> i.min(31) & 1) as f64,
                _ => random(),
            };
            // A range without an end is looked at near the end that it has.
            let lo = side.range.lo.max(side.range.hi.min(1e6) - 2e6);
            let hi = side.range.hi.min(lo + 2e6);
            let v = lo + (hi - lo) * t;
            let v = if side.whole { v.round() } else { v };
            v.clamp(side.range.lo, side.range.hi)
        };
        sides.iter().enumerate().map(one).collect()
    })
}

/// Where the two sides come closest on one part.
fn closest_in(model: &Model, rule: usize, part: &Part) -> Option<Closest> {
    if !matches!(model.constraints[rule].kind, ConstraintKind::Cmp { .. }) {
        return None;
    }
    let mut here = model.clone();
    for (param, side) in here.params.iter_mut().zip(&part.sides) {
        param.domain = Domain::Interval {
            lo: side.range.lo,
            hi: side.range.hi,
        };
    }
    if here.endless().is_some() {
        return None;
    }
    closest(&here, rule, 60)
}
