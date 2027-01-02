//! Branch and bound: judge a box, and halve it when it cannot be judged.
//!
//! The boxes tile the declared domain, choices and whole numbers included, and none is ever dropped:
//! each ends as *holds*, *broken* or *undecided*. "Holds everywhere" is therefore claimed only when
//! every single box was proven, which is a statement about all inputs and not a share that rounds to
//! one.

use crate::algebra::{self, Attempt, Help, Region};
use crate::evaluate::{Follow, Goal, Judged, assumed_ends, ends, goals, judge, together};
use crate::exact::with_budget;
use crate::induction::{Induction, for_every_number};
use crate::interval::{Interval, Reading::Exact};
use crate::statement::uses_of;
use crate::why;
use crate::{Reading, evaluate, solutions, system};
use aporia_ir::{CmpOp, Domain, Meaning, Model, NumType, Param};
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

/// Algebra is slower than intervals. After this many boxes it could not decide it is left out, and
/// what it may do for one box and for one rule is limited (see [`with_budget`]).
const ALGEBRA_TRIES: usize = 12;
const ALGEBRA_PER_BOX: u64 = 1_000_000;
const ALGEBRA_PER_RULE: u64 = 6_000_000;

/// The steps one evaluation may take, which is also the interpreter's limit.
const STEPS_PER_BOX: u64 = 20_000_000;
/// More combinations of choices than this are refused rather than listed.
const MOST_COMBINATIONS: usize = 100_000;

/// How something was shown. In the order of how much it takes, so that the last one is worth naming.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    /// An enclosure of both sides (Moore, 1966).
    Intervals,
    /// An enclosure by the derivatives, and the ends of what only rises or only falls.
    MeanValue,
    /// The rule for the real numbers, and a bound of all rounding errors together.
    Rounding,
    /// The solution of a differential equation, by Taylor's theorem and Lohner's method.
    Flow,
    /// Both sides are the same polynomial, or differ by a number.
    Algebra,
    /// The derivative, as a formula, has one sign, so the rule was decided at an end.
    Slope,
    /// The Bernstein coefficients of a polynomial have one sign.
    Bernstein,
    /// The same, after a factor that occurs twice was taken out.
    Square,
    /// A sum of squares, by Putinar's Positivstellensatz.
    SumOfSquares,
    /// One of several comparisons, or of the assumptions, is false, and that is written into the inputs.
    Given,
    /// Mathematical induction over the rounds of a loop.
    Induction,
    /// The number of solutions of an equation, from the signs at the ends of every stretch on which the
    /// slope has one sign.
    Solutions,
    /// The number of solutions of several equations, each shut into a box of its own.
    Krawczyk,
}

impl Method {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Intervals => "interval arithmetic",
            Self::MeanValue => "the mean value theorem",
            Self::Rounding => "a bound of the rounding errors",
            Self::Flow => "an enclosure of the differential equation (Taylor, Lohner)",
            Self::Algebra => "algebra",
            Self::Slope => "the sign of the derivative",
            Self::Bernstein => "Bernstein polynomials",
            Self::Square => "a squared factor that was taken out",
            Self::Solutions => "the intermediate value theorem and Rolle's theorem",
            Self::Krawczyk => "Krawczyk's operator and Brouwer's fixed point theorem",
            Self::Given => "a substitution that writes the condition in",
            Self::Induction => "mathematical induction",
            Self::SumOfSquares => "a sum of squares (Putinar's Positivstellensatz)",
        }
    }
}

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
        // The machine's largest number stands for a range without an end.
        if (lo <= f64::MIN || hi >= f64::MAX)
            && let Some(halves) = self.halves_without_end()
        {
            return Some(halves);
        }
        if !self.range.is_bounded() {
            return None;
        }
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
        let middle = simplest_near_the_middle(self.range);
        let left = (middle - lo) / (hi - lo);
        (lo < middle && middle < hi).then(|| {
            (
                self.part(lo, middle, left),
                self.part(middle, hi, 1.0 - left),
            )
        })
    }

    /// `[0, inf)` is cut at 1, then at 16, at 256 and so on, and each cut is said to be in the middle.
    fn halves_without_end(&self) -> Option<(Self, Self)> {
        let Interval { lo, hi } = self.range;
        let farther = |v: f64| if v < 1.0 { 1.0 } else { (v * 16.0).floor() };
        let at = match (lo > f64::MIN, hi < f64::MAX) {
            (false, false) => 0.0,
            (true, _) => farther(lo),
            _ => -farther(-hi),
        };
        let next = if self.whole { at + 1.0 } else { at };
        (lo < at && next < hi && at.is_finite())
            .then(|| (self.part(lo, at, 0.5), self.part(next, hi, 0.5)))
    }

    fn part(&self, lo: f64, hi: f64, share: f64) -> Self {
        Self {
            range: Interval::new(lo, hi),
            whole: self.whole,
            share: self.share * share,
        }
    }
}

/// Where to cut a range: in its middle half, at the number with the fewest binary digits.
///
/// Two sides of an inequality mostly meet at a number like 0, 1/2 or 1. A box that has it inside stays
/// undecided however small it gets, and one that ends there does not.
fn simplest_near_the_middle(range: Interval) -> f64 {
    let middle = range.midpoint();
    let quarter = range.hi / 4.0 - range.lo / 4.0;
    let (lo, hi) = (middle - quarter, middle + quarter);
    if lo <= 0.0 && 0.0 <= hi {
        return 0.0;
    }
    // The largest power of two that is not wider than the half has a multiple in it.
    let step = 2f64.powi((hi - lo).log2().floor() as i32);
    let cut = (middle / step).round() * step;
    if lo <= cut && cut <= hi { cut } else { middle }
}

/// A box, one side per input in the order they are declared.
pub type Sides = Vec<Side>;

struct Waiting {
    share: f64,
    order: usize,
    /// Its place in the tree.
    node: usize,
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
    /// What decided it, and what a reader needs to see that without searching.
    pub by: Option<Method>,
    pub help: Help,
    /// For an equation: where each stretch of the range ends, and whether its two sides are never equal there.
    pub stretches: Vec<(f64, bool)>,
    /// For several unknowns: boxes of them that have exactly one solution each.
    pub boxes: Vec<Vec<(f64, f64)>>,
    pub sides: Sides,
    /// `Some(true)` holds, `Some(false)` broken, `None` undecided.
    pub verdict: Option<bool>,
    /// The model is not about any input of the box, because an assumption is false on all of it. So the rule holds
    /// there, and says nothing.
    pub outside: bool,
}

/// How the domain was cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Node {
    /// Input number `input` was cut at `at`, and these are the numbers of the two halves. For whole numbers the
    /// second half begins one later.
    Cut {
        input: usize,
        at: f64,
        halves: [usize; 2],
    },
    /// The number of a part.
    Part(usize),
}

/// The result for one rule.
#[derive(Clone, Debug)]
pub struct Proof {
    pub rule: String,
    /// Which rule of the model it is.
    pub index: usize,
    pub reading: Reading,
    /// The boxes. Together they are the declared domain.
    pub parts: Vec<Part>,
    /// The cuts that led to them. The first ones are the whole domain, one for each combination of choices.
    pub tree: Vec<Node>,
    pub starts: usize,
    /// Shares of the domain, for reading. Whether something is proven is decided on `parts`.
    pub holds: f64,
    pub broken: f64,
    pub undecided: f64,
    /// The share where an assumption is shown to be false. It is part of `holds`.
    pub outside: f64,
    /// Boxes judged, including those that were halved afterwards.
    pub judged: usize,
    /// Why undecided boxes could not be judged, beyond being too wide.
    pub reasons: BTreeSet<&'static str>,
    /// A point at which the rule is false, when no box is broken as a whole: `abs(x) > 0` is false at one number.
    pub counterexample: Option<Vec<f64>>,
    /// The rule holds beyond the domain as well: for every whole number in the place of this input.
    pub induction: Option<Induction>,
    /// What the parts were decided with.
    pub methods: BTreeSet<Method>,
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

/// The ways one input can start: one side, or one per choice. The machine has a largest number, and next to an
/// end that is left out it has another one.
fn starts(input: &Param, ends: [bool; 2], reading: Reading) -> Vec<Side> {
    let whole = input.ty.num == NumType::I64;
    match &input.domain {
        Domain::Interval { lo, hi } => {
            let (lo, hi) = if whole {
                (lo.ceil(), hi.floor())
            } else if reading == Reading::Computed {
                (
                    if ends[0] {
                        lo.next_up()
                    } else {
                        lo.max(f64::MIN)
                    },
                    if ends[1] {
                        hi.next_down()
                    } else {
                        hi.min(f64::MAX)
                    },
                )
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

pub fn first_boxes(model: &Model, reading: Reading) -> Result<Vec<Sides>, String> {
    let mut boxes: Vec<Sides> = vec![Vec::new()];
    let ends = assumed_ends(model, &domain(model));
    for (input, ends) in model.params.iter().zip(ends) {
        let sides = starts(input, ends, reading);
        if sides
            .iter()
            .any(|s| s.range.lo.is_nan() || s.range.hi.is_nan() || s.range.lo > s.range.hi)
        {
            return Err(format!(
                "the domain of input `{}` holds no number",
                input.name
            ));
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

/// Whether the question makes sense in this reading. How many solutions an equation has is a question
/// about real numbers: among binary64 numbers it mostly has none. A rule that uses a solution is about that
/// real number as well.
#[must_use]
pub fn applies(model: &Model, rule: usize, reading: Reading) -> bool {
    reading == Reading::Exact
        || model.equation(rule as u16).is_none()
            && (uses_of(model, rule).iter()).all(|id| model.solution(*id).is_none())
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
    if !applies(model, rule, reading) {
        return Err("equations are solved in the real numbers only".to_string());
    }
    if rule >= model.constraints.len() {
        return Err(format!("the model has no rule number {rule}"));
    }
    let mut search = Search::new(model, rule, reading);
    let boxes = first_boxes(model, reading)?;
    let about_values = model.equation(rule as u16).is_none();
    if about_values && reading == Reading::Exact && search.by_induction() {
        for sides in boxes {
            let node = search.node();
            search.settle(node, sides, Found::of(Some(true), Method::Induction));
        }
    } else {
        for sides in boxes {
            let node = search.node();
            search.wait(node, sides);
        }
    }
    search.proof.starts = search.proof.tree.len();
    search.run(limits);
    let mut proof = search.finish();
    proof.counterexample = why::counterexample(model, rule, &proof);
    Ok(proof)
}

/// What a look at a box came to.
#[derive(Clone, Debug, Default)]
struct Found {
    verdict: Option<bool>,
    by: Option<Method>,
    outside: bool,
    help: Help,
    stretches: Vec<(f64, bool)>,
    boxes: Vec<Vec<(f64, f64)>>,
}

impl Found {
    fn of(verdict: Option<bool>, by: Method) -> Self {
        Self {
            verdict,
            by: verdict.map(|_| by),
            ..Self::default()
        }
    }
}

struct Search<'a> {
    model: &'a Model,
    rule: usize,
    goals: Vec<Goal>,
    reading: Reading,
    steps: u64,
    judged: usize,
    order: usize,
    waiting: BinaryHeap<Waiting>,
    proof: Proof,
    /// How many more boxes algebra is tried on without success.
    tries: usize,
    /// How much exact arithmetic is left.
    budget: u64,
    /// Algebra could go on if a whole-number input were one number.
    fix_whole: bool,
    /// The model has a differential equation.
    flows: bool,
    /// Where a condition of an `if` changes: an input, and a number.
    edges: Vec<(usize, f64)>,
}

impl<'a> Search<'a> {
    fn new(model: &'a Model, rule: usize, reading: Reading) -> Self {
        let goals = goals(model, rule);
        Self {
            edges: crate::evaluate::edges(model, &goals, &domain(model)),
            goals,
            model,
            rule,
            reading,
            steps: 0,
            judged: 0,
            order: 0,
            waiting: BinaryHeap::new(),
            proof: Proof {
                rule: model
                    .constraints
                    .get(rule)
                    .map_or_else(String::new, |c| c.name.clone()),
                index: rule,
                reading,
                parts: Vec::new(),
                tree: Vec::new(),
                starts: 0,
                holds: 0.0,
                broken: 0.0,
                undecided: 0.0,
                outside: 0.0,
                judged: 0,
                reasons: BTreeSet::new(),
                methods: BTreeSet::new(),
                induction: None,
                counterexample: None,
                assumed_library: false,
            },
            tries: ALGEBRA_TRIES,
            budget: ALGEBRA_PER_RULE,
            fix_whole: false,
            flows: model
                .meanings
                .iter()
                .any(|m| matches!(m, Meaning::Flow { .. })),
        }
    }

    /// A new place in the tree. What it is becomes known later.
    fn node(&mut self) -> usize {
        self.proof.tree.push(Node::Part(usize::MAX));
        self.proof.tree.len() - 1
    }

    fn wait(&mut self, node: usize, sides: Sides) {
        self.order += 1;
        self.waiting.push(Waiting {
            node,
            share: size(&sides),
            order: self.order,
            sides,
        });
    }

    fn run(&mut self, limits: Limits) {
        while self.judged < limits.boxes && self.steps < limits.steps {
            let Some(Waiting { sides, node, .. }) = self.waiting.pop() else {
                return;
            };
            // Once something is proven to be broken the rule does not hold everywhere, and what is left
            // is only how precisely the border is known.
            let known = self.proof.holds + self.proof.broken + self.proof.undecided;
            if self.proof.broken > 0.0 && 1.0 - known < FINE_ENOUGH {
                self.wait(node, sides);
                return;
            }
            self.judged += 1;
            let (found, slopes, reasons) = self.look(&sides);
            if let Some(by) = found.by {
                self.proof.methods.insert(by);
                if self.reading == Exact && self.flows {
                    self.proof.methods.insert(Method::Flow);
                }
                self.settle(node, sides, found);
                continue;
            }
            let cut = at_an_edge(&sides, &self.edges)
                .or_else(|| halve(&sides, slopes.as_deref(), self.fix_whole));
            if let Some((input, a, b)) = cut {
                let halves = [self.node(), self.node()];
                let at = a[input].range.hi;
                self.proof.tree[node] = Node::Cut { input, at, halves };
                self.wait(halves[0], a);
                self.wait(halves[1], b);
            } else {
                self.proof.reasons.extend(reasons);
                self.settle(node, sides, Found::default());
            }
        }
    }

    fn finish(mut self) -> Proof {
        // What is still waiting was not decided. It is looked at once more for the reasons only.
        let about_values = self.model.equation(self.rule as u16).is_none();
        if let Some(largest) = self.waiting.peek().filter(|_| about_values) {
            let ranges = ranges(&largest.sides);
            let seen = self.evaluate(&ranges, self.reading, Follow::Values);
            self.proof.reasons.extend(seen.reasons);
        }
        while let Some(Waiting { sides, node, .. }) = self.waiting.pop() {
            self.settle(node, sides, Found::default());
        }
        // The parts are the whole domain, and the rounding in their shares should not say otherwise.
        let all = self.proof.holds + self.proof.broken + self.proof.undecided;
        self.proof.holds /= all;
        self.proof.broken /= all;
        self.proof.undecided /= all;
        self.proof.outside /= all;
        self.proof.judged = self.judged;
        self.proof
    }

    fn settle(&mut self, node: usize, sides: Sides, found: Found) {
        let share = size(&sides);
        self.proof.tree[node] = Node::Part(self.proof.parts.len());
        *match found.verdict {
            Some(true) => &mut self.proof.holds,
            Some(false) => &mut self.proof.broken,
            None => &mut self.proof.undecided,
        } += share;
        if found.outside {
            self.proof.outside += share;
        }
        self.proof.parts.push(Part {
            sides,
            verdict: found.verdict,
            by: found.by,
            help: found.help,
            stretches: found.stretches,
            boxes: found.boxes,
            outside: found.outside,
        });
    }

    fn evaluate(&mut self, ranges: &[Interval], reading: Reading, follow: Follow) -> Judged {
        let own = self.reading == Exact || follow != Follow::Values;
        let ends = if own {
            ends(self.model, &self.goals, ranges).0
        } else {
            vec![[false, false]; ranges.len()]
        };
        let seen = judge(
            self.model,
            (&self.goals, &ends),
            ranges,
            reading,
            STEPS_PER_BOX,
            follow,
        );
        self.steps += seen.steps;
        self.proof.assumed_library |= seen.assumed_library;
        seen
    }

    /// A verdict, and whether it is only that the box is none the model is about.
    fn found(&self, verdicts: &[Option<bool>], by: Method) -> Found {
        let first = verdicts.iter().position(|v| *v == Some(true));
        Found {
            outside: first.is_some_and(|at| matches!(self.goals[at], Goal::Outside(_))),
            ..Found::of(together(verdicts), by)
        }
    }

    /// How many solutions an equation has on a box.
    fn solutions(&mut self, equation: &Meaning, wanted: u32, ranges: &[Interval]) -> Found {
        let outside: Vec<Option<bool>> = if self.goals.len() > 1 {
            let seen = self.evaluate(ranges, Exact, Follow::Values);
            seen.verdicts()[1..].to_vec()
        } else {
            Vec::new()
        };
        if outside.contains(&Some(true)) {
            return Found {
                outside: true,
                ..Found::of(Some(true), Method::Intervals)
            };
        }
        let (found, mut out) = if matches!(equation, Meaning::System { .. }) {
            let Some(solved) = system::solve(self.model, equation, ranges, &mut self.steps) else {
                return Found::default();
            };
            let mut out = Found::of(Some(true), Method::Krawczyk);
            out.boxes = (solved.shut.iter())
                .map(|b| b.iter().map(|r| (r.lo, r.hi)).collect())
                .collect();
            (solved.roots.len() as u32, out)
        } else {
            let found = solutions::count(self.model, equation, ranges, &mut self.steps);
            let Some((found, stretches)) = found else {
                return Found::default();
            };
            let mut out = Found::of(Some(true), Method::Solutions);
            out.stretches = stretches;
            (found, out)
        };
        let holds = found == wanted;
        if !holds && outside.contains(&None) {
            return Found::default();
        }
        out.verdict = Some(holds);
        out
    }

    /// Judge one box: plainly, then with the derivatives.
    #[allow(clippy::type_complexity)]
    fn look(&mut self, sides: &Sides) -> (Found, Option<Vec<Interval>>, BTreeSet<&'static str>) {
        let ranges = ranges(sides);
        if let Some(equation) = self.model.equation(self.rule as u16)
            && let Meaning::Equation { count: wanted, .. } | Meaning::System { count: wanted, .. } =
                equation
        {
            let found = self.solutions(equation, *wanted, &ranges);
            return (found, None, BTreeSet::new());
        }
        // At an end that a comparison of the rule leaves out the rule holds, so it is not broken on all of the box.
        let (_, mostly) = ends(self.model, &self.goals, &ranges);
        let plain = self.evaluate(&ranges, self.reading, Follow::Values);
        let mut verdicts = plain.verdicts();
        if mostly && self.reading == Exact && together(&verdicts) == Some(false) {
            return (Found::default(), None, plain.reasons);
        }
        if together(&verdicts).is_some() {
            let found = self.found(&verdicts, Method::Intervals);
            return (found, None, plain.reasons);
        }
        if self.reading == Reading::Computed {
            let slopes = self.by_rounding(&ranges, &mut verdicts);
            return (
                self.found(&verdicts, Method::Rounding),
                slopes,
                plain.reasons,
            );
        }
        let seen = self.evaluate(&ranges, Exact, Follow::Derivatives);
        let mut slopes = Slopes::default();
        for (at, goal) in seen.goals.into_iter().enumerate() {
            verdicts[at] = verdicts[at].or(goal.verdict);
            if verdicts[at].is_none()
                && let Some((range, found)) = goal.difference
                && !ranges.iter().all(Interval::is_point)
            {
                let gap = self.tighter(at, &ranges, range, &found);
                verdicts[at] = self.decided(at, gap);
                slopes.add(found, &ranges);
            }
        }
        let mut found = self.found(&verdicts, Method::MeanValue);
        if found.verdict.is_none() {
            found = self.by_algebra(&ranges, &mut verdicts);
        }
        if mostly && found.verdict == Some(false) {
            found = Found::default();
        }
        (found, slopes.out(), plain.reasons)
    }

    /// The machine's rule by way of the real one: the difference of the two sides in the real numbers, and
    /// how far the machine can be from it. Which of two binary64 numbers is larger is not rounded.
    fn by_rounding(
        &mut self,
        ranges: &[Interval],
        verdicts: &mut [Option<bool>],
    ) -> Option<Vec<Interval>> {
        let seen = self.evaluate(ranges, Exact, Follow::Rounding);
        let mut all = Slopes::default();
        for (at, goal) in seen.goals.into_iter().enumerate() {
            let (None, Some((range, slopes)), Some(off)) =
                (verdicts[at], goal.difference, goal.off)
            else {
                continue;
            };
            let off = Interval::new(-off, off);
            let mut gap = self.tighter(at, ranges, range, &slopes);
            if self.decided(at, gap.add(&off, Exact)).is_none() && self.budget > 0 {
                let most = self.budget.min(ALGEBRA_PER_BOX / 10);
                let region = Region::new(ranges, ends(self.model, &self.goals, ranges).0);
                let formula = || algebra::difference(self.model, &self.goals[at], &region);
                let (formula, used) = with_budget(most, formula);
                self.budget -= used;
                gap = formula.map_or(gap, |formula| gap.meet(&formula));
            }
            verdicts[at] = self.decided(at, gap.add(&off, Exact));
            all.add(slopes, ranges);
        }
        all.out()
    }

    /// Every value of a counted input at once, those above its domain included.
    fn by_induction(&mut self) -> bool {
        let hull = |input: &Param| match &input.domain {
            Domain::Interval { lo, hi } => Interval::new(*lo, *hi),
            Domain::Choices(values) => values
                .iter()
                .map(|v| Interval::point(*v))
                .reduce(|a, b| a.hull(&b))
                .unwrap_or(Interval::WHOLE),
        };
        let inputs: Vec<Interval> = self.model.params.iter().map(hull).collect();
        let attempt = || for_every_number(self.model, self.rule, &inputs);
        let (found, used) = with_budget(ALGEBRA_PER_BOX, attempt);
        self.budget -= used;
        if found.is_some() {
            self.proof.methods.insert(Method::Induction);
        }
        self.proof.induction = found;
        self.proof.induction.is_some()
    }

    fn by_algebra(&mut self, ranges: &[Interval], verdicts: &mut [Option<bool>]) -> Found {
        self.fix_whole = false;
        let nothing = Found::default();
        if self.tries == 0 || self.budget == 0 {
            return nothing;
        }
        let region = Region::new(ranges, ends(self.model, &self.goals, ranges).0);
        let mut open = false;
        let mut best: Option<(Method, Help)> = None;
        for at in 0..self.goals.len() {
            if verdicts[at].is_some() {
                continue;
            }
            let most = self.budget.min(ALGEBRA_PER_BOX);
            let attempt = || algebra::decide(self.model, &self.goals[at], &region);
            let ((attempt, help), used) = with_budget(most, attempt);
            self.budget -= used;
            match attempt {
                Attempt::Decided(verdict, method) => {
                    verdicts[at] = Some(verdict);
                    if verdict {
                        self.tries = ALGEBRA_TRIES;
                        return Found {
                            help,
                            ..self.found(verdicts, method)
                        };
                    }
                    if best.as_ref().is_none_or(|(before, _)| *before < method) {
                        best = Some((method, help));
                    }
                }
                Attempt::Open => open = true,
                Attempt::NotFixed => self.fix_whole = true,
                // It may be another matter on a narrower box, and finding out was cheap.
                Attempt::NotAlgebra => {}
            }
        }
        if together(verdicts) == Some(false) {
            self.tries = ALGEBRA_TRIES;
            let (method, help) = best.unwrap_or((Method::Algebra, Help::default()));
            return Found {
                help,
                ..Found::of(Some(false), method)
            };
        }
        // None of them holds on all of the box. Where the others do not, one may.
        if verdicts.iter().filter(|v| v.is_none()).count() > 1 {
            let most = self.budget.min(ALGEBRA_PER_BOX);
            let attempt = || algebra::given_the_others(self.model, &self.goals, verdicts, &region);
            let (found, used) = with_budget(most, attempt);
            self.budget -= used;
            if let Some((method, help)) = found {
                self.tries = ALGEBRA_TRIES;
                return Found {
                    help,
                    ..Found::of(Some(true), method)
                };
            }
        }
        if open {
            self.tries -= 1;
        }
        nothing
    }

    /// A goal as a statement about `lhs - rhs`, which in the real numbers means the same.
    fn decided(&self, goal: usize, gap: Interval) -> Option<bool> {
        let claim = self.goals[goal].claim()?;
        let (yes, no) = match claim.cmp {
            CmpOp::Lt => (gap.hi < 0.0, gap.lo >= 0.0),
            CmpOp::Le => (gap.hi <= 0.0, gap.lo > 0.0),
            CmpOp::Gt => (gap.lo > 0.0, gap.hi <= 0.0),
            CmpOp::Ge => (gap.lo >= 0.0, gap.hi < 0.0),
            // `|lhs - rhs| <= tolerance * max(|rhs|, 1)`, where the machine rounds the difference and the product
            // once each. Whether they are far enough apart is not decided this way.
            CmpOp::EqApprox if self.reading == Reading::Computed => {
                let tolerance = if claim.tolerance == 0.0 {
                    1e-9
                } else {
                    claim.tolerance
                };
                let far = gap.lo.abs().max(gap.hi.abs());
                (far * (1.0 + 1e-15) <= tolerance * (1.0 - 1e-15), false)
            }
            CmpOp::EqApprox => (false, false),
        };
        match (yes, no) {
            (true, _) => Some(!claim.negated),
            (_, true) => Some(claim.negated),
            _ => None,
        }
    }

    fn derivatives(
        &mut self,
        goal: usize,
        ranges: &[Interval],
    ) -> Option<(Interval, Vec<Interval>)> {
        let seen = self.evaluate(ranges, Exact, Follow::Derivatives);
        seen.goals.into_iter().nth(goal)?.difference
    }

    /// Narrow the enclosure of `lhs - rhs`, first with the mean value theorem, then by going to the
    /// end of every input in which it only rises or only falls.
    fn tighter(
        &mut self,
        goal: usize,
        ranges: &[Interval],
        range: Interval,
        slopes: &[Interval],
    ) -> Interval {
        let mut out = range;
        if slopes.iter().any(|s| !s.is_bounded()) {
            return out;
        }
        let middle: Vec<Interval> = ranges
            .iter()
            .map(|r| Interval::point(r.midpoint()))
            .collect();
        if ranges.iter().all(Interval::is_bounded)
            && let Some((centre, _)) = self.derivatives(goal, &middle)
        {
            let mut linear = centre;
            for ((r, m), slope) in ranges.iter().zip(&middle).zip(slopes) {
                linear = linear.add(&slope.mul(&r.sub(m, Exact), Exact), Exact);
            }
            out = out.meet(&linear);
        }
        if slopes.iter().any(|s| s.lo >= 0.0 || s.hi <= 0.0) {
            // An end that is missing is as far as one gets, and then the input keeps its range.
            let at = |v: f64, r: &Interval| {
                if v.is_finite() {
                    Interval::point(v)
                } else {
                    *r
                }
            };
            let end = |highest: bool| -> Vec<Interval> {
                ranges
                    .iter()
                    .zip(slopes)
                    .map(|(r, s)| match (s.lo >= 0.0, s.hi <= 0.0) {
                        (true, _) => at(if highest { r.hi } else { r.lo }, r),
                        (_, true) => at(if highest { r.lo } else { r.hi }, r),
                        _ => *r,
                    })
                    .collect()
            };
            if let Some((top, _)) = self.derivatives(goal, &end(true)) {
                out.hi = out.hi.min(top.hi);
            }
            if let Some((bottom, _)) = self.derivatives(goal, &end(false)) {
                out.lo = out.lo.max(bottom.lo);
            }
        }
        if out.lo <= out.hi { out } else { range }
    }
}

/// Where to cut a box: the derivatives of what is open on it.
#[derive(Default)]
struct Slopes {
    first: Option<Vec<Interval>>,
    /// For more than one goal: how much of the change of each comes from each input, added up.
    shares: Vec<f64>,
    widths: Vec<f64>,
    several: bool,
}

impl Slopes {
    fn add(&mut self, slopes: Vec<Interval>, ranges: &[Interval]) {
        let parts = slopes.iter().zip(ranges);
        let parts: Vec<f64> = parts.map(|(s, r)| s.magnitude() * r.width()).collect();
        let all: f64 = parts.iter().sum();
        if self.shares.is_empty() {
            self.shares = vec![0.0; ranges.len()];
            self.widths = ranges.iter().map(Interval::width).collect();
        }
        if all.is_finite() && all > 0.0 {
            for (to, part) in self.shares.iter_mut().zip(parts) {
                *to += part / all;
            }
        }
        self.several |= self.first.is_some();
        self.first.get_or_insert(slopes);
    }

    fn out(self) -> Option<Vec<Interval>> {
        if !self.several {
            return self.first;
        }
        let one = |(share, width): (f64, f64)| {
            Interval::point(if width > 0.0 { share / width } else { 0.0 })
        };
        Some(self.shares.into_iter().zip(self.widths).map(one).collect())
    }
}

/// The whole domain as one box, with all choices of an input in it.
pub fn domain(model: &Model) -> Vec<Interval> {
    let hull = |input: &Param| {
        let all = starts(input, [false, false], Exact)
            .into_iter()
            .map(|s| s.range);
        all.reduce(|a, b| a.hull(&b)).unwrap_or(Interval::WHOLE)
    };
    model.params.iter().map(hull).collect()
}

/// Cut where a condition of the model changes, so that a box needs only one side of an `if`.
fn at_an_edge(sides: &Sides, edges: &[(usize, f64)]) -> Option<(usize, Sides, Sides)> {
    edges.iter().find_map(|(i, at)| {
        let side = &sides[*i];
        let Interval { lo, hi } = side.range;
        let (end, next, count) = if side.whole {
            (at.floor(), at.floor() + 1.0, hi - lo + 1.0)
        } else {
            (*at, *at, hi - lo)
        };
        let inside = if side.whole {
            lo <= end && next <= hi
        } else {
            lo < end && next < hi
        };
        inside.then(|| {
            // Of a range without an end, or one whose width is no number, each part is said to be a half.
            let left = if count.is_finite() {
                (next - lo) / count
            } else {
                0.5
            };
            let mut a = sides.clone();
            let mut b = sides.clone();
            a[*i] = side.part(lo, end, left);
            b[*i] = side.part(next, hi, 1.0 - left);
            (*i, a, b)
        })
    })
}

/// Halve the side that matters most: with the derivatives, the one along which the difference can
/// change most; without them, the one that is widest for its input. Whole numbers come first when
/// something waits for them to be fixed.
///
/// With the halves comes the number of the input that was cut.
pub fn halve(
    sides: &Sides,
    slopes: Option<&[Interval]>,
    whole: bool,
) -> Option<(usize, Sides, Sides)> {
    let weight = |i: usize| -> f64 {
        let side = &sides[i];
        match slopes {
            _ if whole && side.whole => f64::MAX,
            Some(s) if s.iter().all(Interval::is_bounded) => {
                let change = s[i].magnitude() * side.range.width();
                // An input without an end that changes nothing is `0 * inf`. That has a sign, which differs
                // between processors, and the order would with it.
                if change.is_nan() { 0.0 } else { change }
            }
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
            return Some((i, a, b));
        }
    }
    None
}

/// A bound of how far the machine's left side minus its right side is from the real one, for every input:
/// the largest distance that is possible, and not the largest that was seen.
///
/// `None` when there is none, because the machine may have a NaN, an infinity or another number of
/// rounds somewhere. The boxes where the bound is largest are cut until `boxes` were looked at.
///
/// # Errors
/// When there is no such rule, or the domain cannot be divided into finitely many bounded boxes.
pub fn largest_rounding_error(
    model: &Model,
    rule: usize,
    boxes: usize,
) -> Result<Option<f64>, String> {
    if rule >= model.constraints.len() {
        return Err(format!("the model has no rule number {rule}"));
    }
    if model.equation(rule as u16).is_some() {
        return Ok(None);
    }
    let goals = goals(model, rule);
    let own = goals.len() - model.assumptions.len();
    let off = |sides: &Sides| {
        let ranges = ranges(sides);
        let free = vec![[false, false]; ranges.len()];
        if own < goals.len() {
            // Where the model is about none of the box there is nothing to bound.
            let (reading, values) = (Reading::Computed, Follow::Values);
            let goals = (&goals[own..], &free[..]);
            let seen = judge(model, goals, &ranges, reading, STEPS_PER_BOX, values);
            if seen.verdicts().contains(&Some(true)) {
                return Some(0.0);
            }
        }
        let goals = (&goals[..own], &free[..]);
        let seen = judge(
            model,
            goals,
            &ranges,
            Exact,
            STEPS_PER_BOX,
            Follow::Rounding,
        );
        let all = seen.goals.iter().map(|g| g.off);
        all.reduce(|a, b| Some(a?.max(b?))).flatten()
    };
    // Nothing known counts as worse than any number.
    let look = |sides: Sides| (off(&sides).unwrap_or(f64::INFINITY), sides);
    let mut parts: Vec<(f64, Sides)> = first_boxes(model, Reading::Computed)?
        .into_iter()
        .map(look)
        .collect();
    let worst = |parts: &[(f64, Sides)]| {
        let order = |a: &usize, b: &usize| {
            let (x, y) = (&parts[*a], &parts[*b]);
            x.0.total_cmp(&y.0)
                .then(size(&x.1).total_cmp(&size(&y.1)))
                .then(b.cmp(a))
        };
        (0..parts.len()).max_by(order)
    };
    while parts.len() < boxes {
        let Some(at) = worst(&parts) else { break };
        let Some((_, a, b)) = halve(&parts[at].1, None, false) else {
            break;
        };
        parts[at] = look(a);
        parts.push(look(b));
    }
    let largest = worst(&parts).map(|at| parts[at].0);
    Ok(largest.filter(|v| v.is_finite()))
}

/// Everything the left side minus the right side can be for the inputs of a box.
pub fn enclosure(model: &Model, rule: usize, sides: &Sides) -> Option<Interval> {
    let mut search = Search::new(model, rule, Exact);
    // Only the rule itself.
    search.goals.truncate(1);
    let ranges = ranges(sides);
    let (range, slopes) = search.derivatives(0, &ranges)?;
    Some(if ranges.iter().all(Interval::is_point) {
        range
    } else {
        search.tighter(0, &ranges, range, &slopes)
    })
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
