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
/// Steps towards the solution, and then halvings towards each end of its enclosure.
const NARROWING: usize = 60;
const FEW_HALVINGS: usize = 12;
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

/// Where a solution is, in the order of the range, and whether the difference rises through it.
type Root = (Interval, bool);

/// The roots, and the stretches that show them: where each ends, and whether the two sides are never equal on it.
type Found = (Vec<Root>, Vec<(f64, bool)>);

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
    find(model, equation, inputs, steps).map(|(roots, shown)| (roots.len() as u32, shown))
}

/// An enclosure of the one solution for every input of the box, and how it moves with each input: by the implicit
/// function theorem, minus the slope of the difference in that input over its slope in the unknown.
pub(crate) fn value(
    model: &Model,
    equation: &Meaning,
    which: usize,
    inputs: &[Interval],
    steps: &mut u64,
) -> Option<(Interval, Option<Vec<Interval>>)> {
    if matches!(equation, Meaning::System { .. }) {
        let solved = crate::system::solve(model, equation, inputs, steps)?;
        let [root] = &solved.roots[..] else {
            return None;
        };
        let moves = crate::system::moves(model, equation, inputs, root, steps);
        let own = moves.and_then(|mut all| (which < all.len()).then(|| all.swap_remove(which)));
        return Some((*root.get(which)?, own));
    }
    let (roots, _) = find(model, equation, inputs, steps)?;
    let [(stretch, rises)] = roots[..] else {
        return None;
    };
    let mut look = Look {
        model,
        equation,
        inputs,
        // A sign takes the value, and for the mean value theorem three more.
        left: 8 * NARROWING + 1,
        steps,
    };
    // Newton's method with intervals first, which doubles the digits at each step where the inputs are narrow.
    let stretch = look.newton(stretch)?;
    // Where that has stopped, a few halvings take off what is left at the ends; far more where it got nowhere.
    let narrow = stretch.width() < 1e-6 * look.range().width();
    let halvings = if narrow { FEW_HALVINGS } else { NARROWING };
    // The difference only rises (or only falls) on the stretch. Where it is still below (above) for every input,
    // the solution is further on.
    let mut end = |upper: bool| {
        let (mut left, mut right) = (stretch.lo, stretch.hi);
        for _ in 0..halvings {
            let middle = f64::midpoint(left, right);
            if middle <= left || middle >= right {
                break;
            }
            let there = look.end(middle)?;
            let before = if rises {
                there.hi < 0.0
            } else {
                there.lo > 0.0
            };
            let after = if rises {
                there.lo > 0.0
            } else {
                there.hi < 0.0
            };
            if upper && after || !upper && !before {
                right = middle;
            } else {
                left = middle;
            }
        }
        Some(if upper { right } else { left })
    };
    let range = Interval::new(end(false)?, end(true)?);
    let (_, slopes) = residual(model, equation, inputs, range, look.steps)?;
    let (own, by_inputs) = slopes.split_last()?;
    let moved = by_inputs.iter().map(|s| s.neg().div(own, Exact));
    let moves: Option<Vec<Interval>> = moved.collect();
    let moves = moves.filter(|_| own.lo > 0.0 || own.hi < 0.0);
    Some((range, moves))
}

fn find(model: &Model, equation: &Meaning, inputs: &[Interval], steps: &mut u64) -> Option<Found> {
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
    let mut roots = Vec::new();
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
            roots.push((*part, *rises));
        } else if low.lo <= 0.0 && high.hi >= 0.0 {
            return None;
        }
    }
    Some((roots, shown))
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

    fn range(&self) -> Interval {
        match self.equation {
            Meaning::Equation { lo, hi, .. } => Interval::new(*lo, *hi),
            Meaning::System { .. } | Meaning::Flow { .. } => Interval::ZERO,
        }
    }

    /// `x` cut down by `m - f(m) / f'(x)`, which holds every solution in `x`, as long as that makes it much
    /// narrower.
    fn newton(&mut self, mut x: Interval) -> Option<Interval> {
        for _ in 0..NARROWING {
            let middle = x.midpoint();
            let there = self.end(middle)?;
            let (_, slopes) = self.residual(self.inputs, x)?;
            let step = slopes.last().and_then(|own| there.div(own, Exact));
            let Some(step) = step.filter(Interval::is_bounded) else {
                break;
            };
            let next = x.meet(&Interval::point(middle).sub(&step, Exact));
            if next.lo > next.hi {
                break;
            }
            let much = next.width() < 0.5 * x.width();
            x = next;
            if !much {
                break;
            }
        }
        Some(x)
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
