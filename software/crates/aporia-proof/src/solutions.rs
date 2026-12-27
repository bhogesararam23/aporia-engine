//! How many solutions an equation has, for every input of a box.
//!
//! An iteration that settles shows neither that there is a solution nor that it is the only one. Both
//! are shown here. The range of the unknown is cut into stretches. On a stretch where the equation is
//! never met there is no solution. On one where the slope has one sign there is at most one (Rolle's
//! theorem), and there is one exactly if the signs at its ends differ (Bolzano's intermediate value
//! theorem). If every stretch is of one of the two kinds, the number is known, and it is the same for
//! every input of the box.

use crate::evaluate::residual;
use crate::interval::{Interval, Reading::Exact};
use aporia_ir::{Meaning, Model};

/// Evaluations of the equation for one box, and the narrowest stretch as a share of the range.
const MOST_LOOKS: usize = 100;
const NARROWEST: f64 = 1.0 / 4096.0;

/// What is known about a stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stretch {
    /// The left side is always larger than the right one (or always smaller).
    Apart(bool),
    /// Their difference only rises (or only falls).
    Slope(bool),
    /// Neither is known, so it has to be cut.
    Open,
}

/// The number of solutions, if it is one number for every input of the box.
///
/// With it come the stretches that show it: where each ends, and whether the two sides are never equal on
/// it. On the others their difference has a slope of one sign.
pub fn count(
    model: &Model,
    equation: &Meaning,
    inputs: &[Interval],
    steps: &mut u64,
) -> Option<(u32, Vec<(f64, bool)>)> {
    let Meaning::Equation { lo, hi, .. } = equation else {
        return None;
    };
    let mut look = Look {
        model,
        equation,
        inputs,
        left: MOST_LOOKS,
        steps,
    };
    let range = Interval::new(*lo, *hi);
    let mut stretches: Vec<(Interval, Stretch)> = Vec::new();
    let mut shown: Vec<(f64, bool)> = Vec::new();
    // Depth first and from the left, so the stretches come out in order.
    let mut waiting = vec![range];
    while let Some(part) = waiting.pop() {
        let known = look.stretch(part)?;
        if known != Stretch::Open {
            shown.push((part.hi, matches!(known, Stretch::Apart(_))));
            match stretches.last_mut() {
                Some((before, same)) if *same == known => before.hi = part.hi,
                _ => stretches.push((part, known)),
            }
            continue;
        }
        let middle = part.midpoint();
        if part.width() <= NARROWEST * range.width() || middle <= part.lo || middle >= part.hi {
            return None;
        }
        waiting.push(Interval::new(middle, part.hi));
        waiting.push(Interval::new(part.lo, middle));
    }
    let mut total = 0;
    for (at, (part, known)) in stretches.iter().enumerate() {
        let Stretch::Slope(rises) = known else {
            continue;
        };
        // What the difference is at each end. The sign next to a stretch without a solution is known. Two slopes of different signs cannot
        // be neighbours, unless both are zero there, which neither is.
        let beside =
            |other: Option<&(Interval, Stretch)>, end: f64, look: &mut Look<'_>| match other {
                Some((_, Stretch::Apart(true))) => Some(Interval::ONE),
                Some((_, Stretch::Apart(false))) => Some(Interval::ONE.neg()),
                Some(_) => None,
                None => look.end(end),
            };
        let before = at.checked_sub(1).and_then(|i| stretches.get(i));
        let left = beside(before, part.lo, &mut look)?;
        let right = beside(stretches.get(at + 1), part.hi, &mut look)?;
        let (low, high) = if *rises { (left, right) } else { (right, left) };
        if low.hi <= 0.0 && high.lo >= 0.0 {
            total += 1;
        } else if low.lo <= 0.0 && high.hi >= 0.0 {
            return None;
        }
    }
    Some((total, shown))
}

struct Look<'a> {
    model: &'a Model,
    equation: &'a Meaning,
    inputs: &'a [Interval],
    left: usize,
    steps: &'a mut u64,
}

impl Look<'_> {
    fn residual(&mut self, inputs: &[Interval], x: Interval) -> Option<(Interval, Vec<Interval>)> {
        self.left = self.left.checked_sub(1)?;
        residual(self.model, self.equation, inputs, x, self.steps)
    }

    /// `None` when the equation cannot be followed there, or there were too many looks.
    fn stretch(&mut self, x: Interval) -> Option<Stretch> {
        let (range, slopes) = self.residual(self.inputs, x)?;
        let sign = |v: &Interval| match (v.lo > 0.0, v.hi < 0.0) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        };
        if let Some(above) = sign(&range) {
            return Some(Stretch::Apart(above));
        }
        if let Some(rises) = slopes.last().and_then(sign) {
            return Some(Stretch::Slope(rises));
        }
        let range = self.tighter(x, range, &slopes)?;
        Some(sign(&range).map_or(Stretch::Open, Stretch::Apart))
    }

    /// The difference at one point of the range.
    fn end(&mut self, x: f64) -> Option<Interval> {
        let x = Interval::point(x);
        let (range, slopes) = self.residual(self.inputs, x)?;
        self.tighter(x, range, &slopes)
    }

    /// The mean value theorem, and the ends of every input in which the difference only rises or falls.
    fn tighter(&mut self, x: Interval, range: Interval, slopes: &[Interval]) -> Option<Interval> {
        if slopes.iter().any(|s| !s.is_bounded()) {
            return Some(range);
        }
        let all: Vec<Interval> = self.inputs.iter().copied().chain([x]).collect();
        let middle: Vec<Interval> = all.iter().map(|r| Interval::point(r.midpoint())).collect();
        let at = |look: &mut Self, all: &[Interval]| {
            let (x, inputs) = all.split_last()?;
            look.residual(inputs, *x)
        };
        let mut linear = at(self, &middle)?.0;
        for ((r, m), slope) in all.iter().zip(&middle).zip(slopes) {
            linear = linear.add(&slope.mul(&r.sub(m, Exact), Exact), Exact);
        }
        let mut out = range.meet(&linear);
        for highest in [true, false] {
            let ends: Vec<Interval> = all
                .iter()
                .zip(slopes)
                .map(|(r, s)| match (s.lo >= 0.0, s.hi <= 0.0) {
                    (true, _) => Interval::point(if highest { r.hi } else { r.lo }),
                    (_, true) => Interval::point(if highest { r.lo } else { r.hi }),
                    _ => *r,
                })
                .collect();
            let end = at(self, &ends)?.0;
            if highest {
                out.hi = out.hi.min(end.hi);
            } else {
                out.lo = out.lo.max(end.lo);
            }
        }
        Some(if out.lo <= out.hi { out } else { range })
    }
}
