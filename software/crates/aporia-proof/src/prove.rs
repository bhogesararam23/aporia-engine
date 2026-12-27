//! Branch and bound: judge a box, and halve it when it cannot be judged.
//!
//! The boxes tile the declared domain, choices and whole numbers included, and none is ever dropped:
//! each ends as *holds*, *broken* or *undecided*. "Holds everywhere" is therefore claimed only when
//! every single box was proven, which is a statement about all inputs and not a share that rounds to
//! one.

use crate::evaluate::{Judged, judge};
use crate::interval::{Interval, Reading::Exact};
use crate::{Reading, evaluate};
use aporia_ir::{Domain, Model, NumType, Param};
use std::collections::{BTreeSet, BinaryHeap};

/// How much work one proof may do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Boxes judged per rule.
    pub boxes: usize,
    /// Steps of the program per rule, over all boxes.
    pub steps: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            boxes: 20_000,
            steps: 200_000_000,
        }
    }
}

/// The share of the domain that may stay undecided along the border of a rule that is broken elsewhere.
const FINE_ENOUGH: f64 = 1e-6;

/// The steps one evaluation may take, which is also the interpreter's limit.
const STEPS_PER_BOX: u64 = 20_000_000;
/// More combinations of choices than this are refused rather than listed.
const MOST_COMBINATIONS: usize = 100_000;

/// One input's part of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub range: Interval,
    /// Only whole numbers count, so `[2, 3]` is halved into 2 and 3.
    pub whole: bool,
    /// This side's share of the input's domain.
    share: f64,
}

impl Side {
    /// The two halves, or `None` when there is nothing between the end points.
    fn halves(&self) -> Option<(Self, Self)> {
        let Interval { lo, hi } = self.range;
        if self.whole {
            if lo >= hi {
                return None;
            }
            let middle = (lo / 2.0 + hi / 2.0).floor();
            let count = hi - lo + 1.0;
            let left = (middle - lo + 1.0) / count;
            return Some((
                self.part(lo, middle, left),
                self.part(middle + 1.0, hi, 1.0 - left),
            ));
        }
        let middle = self.range.midpoint();
        (lo < middle && middle < hi)
            .then(|| (self.part(lo, middle, 0.5), self.part(middle, hi, 0.5)))
    }

    fn part(&self, lo: f64, hi: f64, share: f64) -> Self {
        Self {
            range: Interval::new(lo, hi),
            whole: self.whole,
            share: self.share * share,
        }
    }
}

/// A box, one side per input in the order they are declared.
pub type Sides = Vec<Side>;

struct Waiting {
    share: f64,
    order: usize,
    sides: Sides,
}

impl PartialEq for Waiting {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Waiting {}
impl PartialOrd for Waiting {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Waiting {
    /// The largest box first, and among equals the one that came first, so a proof is repeatable.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.share
            .total_cmp(&other.share)
            .then(other.order.cmp(&self.order))
    }
}

/// A box with what was found out about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub sides: Sides,
    /// `Some(true)` holds, `Some(false)` broken, `None` undecided.
    pub verdict: Option<bool>,
}

/// The result for one rule.
#[derive(Clone, Debug)]
pub struct Proof {
    pub rule: String,
    pub reading: Reading,
    /// The boxes. Together they are the declared domain.
    pub parts: Vec<Part>,
    /// Shares of the domain, for reading. Whether something is proven is decided on `parts`.
    pub holds: f64,
    pub broken: f64,
    pub undecided: f64,
    /// Boxes judged, including those that were halved afterwards.
    pub judged: usize,
    /// Why undecided boxes could not be judged, beyond being too wide.
    pub reasons: BTreeSet<&'static str>,
    /// The verdict leans on [`crate::LIBRARY_ULPS`].
    pub assumed_library: bool,
}

impl Proof {
    /// Proven for every input of the domain.
    #[must_use]
    pub fn everywhere(&self) -> bool {
        self.parts.iter().all(|p| p.verdict == Some(true))
    }

    /// The largest box in which the rule is proven to be broken for every input.
    #[must_use]
    pub fn largest_broken(&self) -> Option<&Part> {
        self.parts
            .iter()
            .filter(|p| p.verdict == Some(false))
            .max_by(|a, b| size(&a.sides).total_cmp(&size(&b.sides)))
    }

    /// For a model with one input: the verdicts along it, neighbours with the same one joined.
    #[must_use]
    pub fn bands(&self) -> Vec<(Interval, Option<bool>)> {
        let mut parts: Vec<(Interval, Option<bool>)> = self
            .parts
            .iter()
            .filter_map(|p| Some((p.sides.first()?.range, p.verdict)))
            .collect();
        parts.sort_by(|a, b| a.0.lo.total_cmp(&b.0.lo).then(a.0.hi.total_cmp(&b.0.hi)));
        let mut out: Vec<(Interval, Option<bool>)> = Vec::new();
        for (range, verdict) in parts {
            match out.last_mut() {
                Some(last) if last.1 == verdict => last.0.hi = range.hi,
                _ => out.push((range, verdict)),
            }
        }
        out
    }
}

fn size(sides: &Sides) -> f64 {
    sides.iter().map(|s| s.share).product()
}

/// The ways one input can start: one side, or one per choice.
fn starts(input: &Param) -> Vec<Side> {
    let whole = input.ty.num == NumType::I64;
    match &input.domain {
        Domain::Interval { lo, hi } => {
            let (lo, hi) = if whole {
                (lo.ceil(), hi.floor())
            } else {
                (*lo, *hi)
            };
            vec![Side {
                range: Interval::new(lo, hi),
                whole,
                share: 1.0,
            }]
        }
        Domain::Choices(values) => values
            .iter()
            .map(|v| Side {
                range: Interval::point(if whole { v.trunc() } else { *v }),
                whole,
                share: 1.0 / values.len() as f64,
            })
            .collect(),
    }
}

fn first_boxes(model: &Model) -> Result<Vec<Sides>, String> {
    let mut boxes: Vec<Sides> = vec![Vec::new()];
    for input in &model.params {
        let sides = starts(input);
        if sides
            .iter()
            .any(|s| !s.range.is_bounded() || s.range.lo > s.range.hi)
        {
            return Err(format!("input `{}` has no bounded domain", input.name));
        }
        if boxes.len() * sides.len() > MOST_COMBINATIONS {
            return Err(format!(
                "the choices combine to more than {MOST_COMBINATIONS} cases"
            ));
        }
        boxes = boxes
            .into_iter()
            .flat_map(|b| {
                sides.iter().map(move |s| {
                    let mut b = b.clone();
                    b.push(*s);
                    b
                })
            })
            .collect();
    }
    Ok(boxes)
}

/// Prove rule number `rule` of `model` on its whole domain, as far as the limits allow.
///
/// # Errors
/// When there is no such rule, or the domain cannot be divided into finitely many bounded boxes.
pub fn prove(
    model: &Model,
    rule: usize,
    reading: Reading,
    limits: Limits,
) -> Result<Proof, String> {
    let name = &model
        .constraints
        .get(rule)
        .ok_or_else(|| format!("the model has no rule number {rule}"))?
        .name;
    let mut search = Search {
        model,
        rule,
        reading,
        steps: 0,
        judged: 0,
        order: 0,
        waiting: BinaryHeap::new(),
        proof: Proof {
            rule: name.clone(),
            reading,
            parts: Vec::new(),
            holds: 0.0,
            broken: 0.0,
            undecided: 0.0,
            judged: 0,
            reasons: BTreeSet::new(),
            assumed_library: false,
        },
    };
    for sides in first_boxes(model)? {
        search.wait(sides);
    }
    search.run(limits);
    Ok(search.finish())
}

struct Search<'a> {
    model: &'a Model,
    rule: usize,
    reading: Reading,
    steps: u64,
    judged: usize,
    order: usize,
    waiting: BinaryHeap<Waiting>,
    proof: Proof,
}

impl Search<'_> {
    fn wait(&mut self, sides: Sides) {
        self.order += 1;
        self.waiting.push(Waiting {
            share: size(&sides),
            order: self.order,
            sides,
        });
    }

    fn run(&mut self, limits: Limits) {
        while self.judged < limits.boxes && self.steps < limits.steps {
            let Some(Waiting { sides, .. }) = self.waiting.pop() else {
                return;
            };
            // Once something is proven to be broken the rule does not hold everywhere, and what is left
            // is only how precisely the border is known.
            let known = self.proof.holds + self.proof.broken + self.proof.undecided;
            if self.proof.broken > 0.0 && 1.0 - known < FINE_ENOUGH {
                self.wait(sides);
                return;
            }
            self.judged += 1;
            let (verdict, slopes, reasons) = self.look(&sides);
            if verdict.is_some() {
                self.settle(sides, verdict);
                continue;
            }
            if let Some((a, b)) = halve(&sides, slopes.as_deref()) {
                self.wait(a);
                self.wait(b);
            } else {
                self.proof.reasons.extend(reasons);
                self.settle(sides, None);
            }
        }
    }

    fn finish(mut self) -> Proof {
        // What is still waiting was not decided. It is looked at once more for the reasons only.
        if let Some(largest) = self.waiting.peek() {
            let ranges = ranges(&largest.sides);
            let seen = self.evaluate(&ranges, false);
            self.proof.reasons.extend(seen.reasons);
        }
        while let Some(Waiting { sides, .. }) = self.waiting.pop() {
            self.settle(sides, None);
        }
        self.proof.judged = self.judged;
        self.proof
    }

    fn settle(&mut self, sides: Sides, verdict: Option<bool>) {
        let share = size(&sides);
        *match verdict {
            Some(true) => &mut self.proof.holds,
            Some(false) => &mut self.proof.broken,
            None => &mut self.proof.undecided,
        } += share;
        self.proof.parts.push(Part { sides, verdict });
    }

    fn evaluate(&mut self, ranges: &[Interval], derivatives: bool) -> Judged {
        let seen = judge(
            self.model,
            self.rule,
            ranges,
            self.reading,
            STEPS_PER_BOX,
            derivatives,
        );
        self.steps += seen.steps;
        self.proof.assumed_library |= seen.assumed_library;
        seen
    }

    /// Judge one box: plainly, then with the derivatives.
    #[allow(clippy::type_complexity)]
    fn look(
        &mut self,
        sides: &Sides,
    ) -> (Option<bool>, Option<Vec<Interval>>, BTreeSet<&'static str>) {
        let ranges = ranges(sides);
        let plain = self.evaluate(&ranges, false);
        if plain.verdict.is_some() || self.reading == Reading::Computed {
            return (plain.verdict, None, plain.reasons);
        }
        let seen = self.evaluate(&ranges, true);
        if ranges.iter().all(Interval::is_point) {
            return (seen.verdict, None, seen.reasons);
        }
        let Some((range, slopes)) = seen.difference else {
            return (None, None, plain.reasons);
        };
        let gap = self.tighter(&ranges, range, &slopes);
        (self.decided(gap), Some(slopes), plain.reasons)
    }

    /// The rule as a statement about `lhs - rhs`, which in the real numbers means the same.
    fn decided(&self, gap: Interval) -> Option<bool> {
        use aporia_ir::{CmpOp, ConstraintKind};
        let ConstraintKind::Cmp { cmp, .. } = &self.model.constraints[self.rule].kind else {
            return None;
        };
        let (yes, no) = match cmp {
            CmpOp::Lt => (gap.hi < 0.0, gap.lo >= 0.0),
            CmpOp::Le => (gap.hi <= 0.0, gap.lo > 0.0),
            CmpOp::Gt => (gap.lo > 0.0, gap.hi <= 0.0),
            CmpOp::Ge => (gap.lo >= 0.0, gap.hi < 0.0),
            CmpOp::EqApprox => (false, false),
        };
        match (yes, no) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }

    /// Narrow the enclosure of `lhs - rhs`, first with the mean value theorem, then by going to the
    /// end of every input in which it only rises or only falls.
    fn tighter(&mut self, ranges: &[Interval], range: Interval, slopes: &[Interval]) -> Interval {
        let mut out = range;
        if slopes.iter().any(|s| !s.is_bounded()) {
            return out;
        }
        let middle: Vec<Interval> = ranges
            .iter()
            .map(|r| Interval::point(r.midpoint()))
            .collect();
        if let Some((centre, _)) = self.evaluate(&middle, true).difference {
            let mut linear = centre;
            for ((r, m), slope) in ranges.iter().zip(&middle).zip(slopes) {
                linear = linear.add(&slope.mul(&r.sub(m, Exact), Exact), Exact);
            }
            out = out.meet(&linear);
        }
        if slopes.iter().any(|s| s.lo >= 0.0 || s.hi <= 0.0) {
            let end = |highest: bool| -> Vec<Interval> {
                ranges
                    .iter()
                    .zip(slopes)
                    .map(|(r, s)| match (s.lo >= 0.0, s.hi <= 0.0) {
                        (true, _) => Interval::point(if highest { r.hi } else { r.lo }),
                        (_, true) => Interval::point(if highest { r.lo } else { r.hi }),
                        _ => *r,
                    })
                    .collect()
            };
            if let Some((top, _)) = self.evaluate(&end(true), true).difference {
                out.hi = out.hi.min(top.hi);
            }
            if let Some((bottom, _)) = self.evaluate(&end(false), true).difference {
                out.lo = out.lo.max(bottom.lo);
            }
        }
        if out.lo <= out.hi { out } else { range }
    }
}

/// Halve the side that matters most: with the derivatives, the one along which the difference can
/// change most; without them, the one that is widest for its input.
fn halve(sides: &Sides, slopes: Option<&[Interval]>) -> Option<(Sides, Sides)> {
    let weight = |i: usize| -> f64 {
        let side = &sides[i];
        match slopes {
            Some(s) if s.iter().all(Interval::is_bounded) => s[i].magnitude() * side.range.width(),
            _ => side.share,
        }
    };
    let mut order: Vec<usize> = (0..sides.len()).collect();
    order.sort_by(|a, b| weight(*b).total_cmp(&weight(*a)).then(a.cmp(b)));
    for i in order {
        if let Some((left, right)) = sides[i].halves() {
            let mut a = sides.clone();
            let mut b = sides.clone();
            a[i] = left;
            b[i] = right;
            return Some((a, b));
        }
    }
    None
}

fn ranges(sides: &Sides) -> Vec<Interval> {
    sides.iter().map(|s| s.range).collect()
}

/// Whether the reason is about the model and not about the width of a box, so that no amount of
/// further work would help.
#[must_use]
pub fn hopeless(reason: &str) -> bool {
    [evaluate::EXTERNAL, evaluate::SINGLE].contains(&reason)
}
