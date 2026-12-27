//! Would the checker in Lean accept it?
//!
//! The same steps as in `software/lean/Aporia`, in binary64 with bounds that are rounded outwards. Lean has more digits, so
//! what holds here holds there. This decides nothing: it keeps theorems out of the file that would not
//! build, and finds how often a part has to be halved.

use super::proof::Term;
use aporia_proof::{Interval, Reading, elementary};
use std::cell::Cell;
use std::rc::Rc;

/// What a step of the program does, as in `Step`.
#[derive(Debug)]
pub enum Act {
    Set(usize, Rc<Term>),
    /// The number of rounds, and the assignments of one round.
    Loop(Rounds, Vec<(usize, Rc<Term>)>),
}

#[derive(Debug)]
pub enum Rounds {
    Fixed(u32),
    Of(Rc<Term>),
}

/// More than this takes Lean's kernel longer than a few minutes.
const MOST: u64 = 2_000_000;

/// A rule `left ≤ right`, or `left < right`, after some steps.
pub struct Trial<'a> {
    pub left: &'a Rc<Term>,
    pub right: &'a Rc<Term>,
    pub strict: bool,
    pub finite: bool,
    pub acts: &'a [Act],
    pub whole: &'a [bool],
    /// What Lean's kernel needs for the steps so far, in tenths of a millisecond. Measured on a runner of GitHub.
    pub spent: Cell<u64>,
}

type Region = [Interval];
const E: Reading = Reading::Exact;

/// A sum or product with what was lost in rounding it: exact when nothing was.
fn outwards(low: (f64, f64), high: (f64, f64)) -> Interval {
    let down = if low.1 >= 0.0 {
        low.0
    } else {
        low.0.next_down()
    };
    let up = if high.1 <= 0.0 {
        high.0
    } else {
        high.0.next_up()
    };
    Interval::new(down, up)
}

/// The sum and its rounding error (Knuth's two-sum).
fn sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let part = s - a;
    (s, (a - (s - part)) + (b - part))
}

fn added(a: Interval, b: Interval) -> Interval {
    outwards(sum(a.lo, b.lo), sum(a.hi, b.hi))
}

fn multiplied(a: Interval, b: Interval) -> Interval {
    let corner = |x: f64, y: f64| {
        let p = x * y;
        let lost = if x == 0.0 || y == 0.0 {
            0.0
        } else {
            x.mul_add(y, -p)
        };
        (if x == 0.0 || y == 0.0 { 0.0 } else { p }, lost)
    };
    let corners = [
        corner(a.lo, b.lo),
        corner(a.lo, b.hi),
        corner(a.hi, b.lo),
        corner(a.hi, b.hi),
    ];
    let order = |p: &&(f64, f64), q: &&(f64, f64)| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1));
    let low = corners.iter().min_by(order).unwrap_or(&corners[0]);
    let high = corners.iter().max_by(order).unwrap_or(&corners[0]);
    outwards(*low, *high)
}

fn both(a: Interval, b: Interval, f: impl Fn(f64, f64) -> f64) -> Interval {
    Interval::new(f(a.lo, b.lo), f(a.hi, b.hi))
}

fn wave(x: Interval, f: impl Fn(Interval) -> Interval) -> Interval {
    let middle = x.midpoint();
    let radius = (x.hi - middle).max(middle - x.lo);
    let near = added(f(Interval::point(middle)), Interval::new(-radius, radius));
    near.meet(&Interval::new(-1.0, 1.0))
}

fn nearest(x: f64) -> f64 {
    if x >= 0.0 {
        (x + 0.5).floor()
    } else {
        (x - 0.5).ceil()
    }
}

fn power(a: Interval, n: u32) -> Interval {
    let up = |a: Interval| (0..n).fold(Interval::ONE, |out, _| multiplied(out, a));
    if n.is_multiple_of(2) {
        up(a.abs())
    } else if a.hi <= 0.0 {
        up(a.neg()).neg()
    } else {
        up(a)
    }
}

impl Trial<'_> {
    fn pay(&self, cost: u64) {
        self.spent.set(self.spent.get().saturating_add(cost));
    }

    /// `Ex.bound`
    fn bound(&self, t: &Term, region: &Region) -> Option<Interval> {
        let out = match t {
            Term::Number(v) => {
                // Lean has the decimal number itself, and binary64 mostly the one next to it.
                let exact = format!("{v:.80}");
                let same = exact.trim_end_matches('0').trim_end_matches('.') == format!("{v}");
                let v = Interval::point(*v);
                if same { v } else { v.widened(1) }
            }
            Term::Pi => elementary::pi(),
            Term::Input(i) => *region.get(*i)?,
            Term::Power(a, n) => {
                self.pay(2 * u64::from(*n));
                power(self.bound(a, region)?, *n)
            }
            Term::Of(name @ ("ifle" | "iflt"), parts) => {
                let (a, b) = (
                    self.bound(&parts[0], region)?,
                    self.bound(&parts[1], region)?,
                );
                let strict = *name == "iflt";
                if a.hi < b.lo || (!strict && a.hi <= b.lo) {
                    self.bound(&parts[2], region)?
                } else if b.hi < a.lo || (strict && b.hi <= a.lo) {
                    self.bound(&parts[3], region)?
                } else {
                    self.bound(&parts[2], region)?
                        .hull(&self.bound(&parts[3], region)?)
                }
            }
            Term::Of(name, parts) => {
                let a = self.bound(&parts[0], region)?;
                let b = match parts.get(1) {
                    Some(b) => Some(self.bound(b, region)?),
                    None => None,
                };
                self.of(name, a, b)?
            }
        };
        self.pay(3);
        // Lean's bounds are whole numbers of units of 2^-320, which is little of a product of tiny constants. For
        // everything else binary64 is the coarser one.
        let units = |v: f64| {
            if v != 0.0 && v.abs() < 2_f64.powi(-200) {
                2_f64.powi(-318)
            } else {
                0.0
            }
        };
        let out = Interval::new(out.lo - units(out.lo), out.hi + units(out.hi));
        // Too large for binary64 is not too large for Lean.
        (!out.lo.is_nan() && !out.hi.is_nan()).then_some(out)
    }

    fn of(&self, name: &str, a: Interval, b: Option<Interval>) -> Option<Interval> {
        let b = b.unwrap_or(Interval::ONE);
        let log = |x: Interval| {
            self.pay(800);
            (x.lo > 0.0).then(|| elementary::ln(x).widened(4))
        };
        let exp = |x: Interval| {
            self.pay(200);
            elementary::exp(x).widened(4)
        };
        Some(match name {
            "add" => added(a, b),
            "sub" => added(a, b.neg()),
            "mul" => multiplied(a, b),
            "div" => a.div(&b, E)?,
            "neg" => a.neg(),
            "abs" => a.abs(),
            "min" => both(a, b, f64::min),
            "max" => both(a, b, f64::max),
            "round" => Interval::new(nearest(a.lo), nearest(a.hi)),
            "rem" => {
                let times = (a.lo / b.lo).floor();
                if b.lo <= 0.0 || b.lo != b.hi || times != (a.hi / b.lo).floor() {
                    return None;
                }
                let back = multiplied(Interval::point(times), b);
                Interval::new(a.lo - back.lo, a.hi - back.lo)
            }
            "sqrt" => {
                self.pay(50);
                (a.lo >= 0.0).then(|| a.sqrt(E))?
            }
            "exp" => exp(a),
            "log" => log(a)?,
            "rpow" => exp(multiplied(log(a)?, b)),
            "sin" | "cos" | "tan" => {
                self.pay(370);
                let (sin, cos) = (wave(a, elementary::sin), wave(a, elementary::cos));
                match name {
                    "sin" => sin,
                    "cos" => cos,
                    _ => sin.div(&cos, E)?,
                }
            }
            _ => return None,
        })
    }

    /// `Ex.slope`: the derivative along slot `i`.
    fn slope(&self, t: &Rc<Term>, i: usize, region: &Region) -> Option<Rc<Term>> {
        let number = |v: f64| Rc::new(Term::Number(v));
        let of = |name: &'static str, parts: Vec<Rc<Term>>| Rc::new(Term::Of(name, parts));
        Some(match &**t {
            Term::Number(_) | Term::Pi => number(0.0),
            Term::Input(j) => number(f64::from(u8::from(i == *j))),
            Term::Power(a, n) => {
                let lower = Rc::new(Term::Power(a.clone(), n.saturating_sub(1)));
                let outer = of("mul", vec![number(f64::from(*n)), lower]);
                of("mul", vec![outer, self.slope(a, i, region)?])
            }
            Term::Of(name, parts) => {
                let a = &parts[0];
                if *name == "abs" {
                    let s = self.bound(a, region)?;
                    return if s.lo > 0.0 {
                        self.slope(a, i, region)
                    } else if s.hi < 0.0 {
                        Some(of("neg", vec![self.slope(a, i, region)?]))
                    } else {
                        None
                    };
                }
                if ["rem", "rpow", "round", "min", "max", "ifle", "iflt"].contains(name) {
                    return None;
                }
                let da = self.slope(a, i, region)?;
                let two = || (parts[1].clone(), self.slope(&parts[1], i, region));
                match *name {
                    "add" => of("add", vec![da, two().1?]),
                    "sub" => of("sub", vec![da, two().1?]),
                    "neg" => of("neg", vec![da]),
                    "mul" => {
                        let (b, db) = two();
                        let (first, second) =
                            (of("mul", vec![da, b]), of("mul", vec![a.clone(), db?]));
                        of("add", vec![first, second])
                    }
                    "div" => {
                        let (b, db) = two();
                        let first = of("mul", vec![da, b.clone()]);
                        let second = of("mul", vec![a.clone(), db?]);
                        let above = of("sub", vec![first, second]);
                        of("div", vec![above, Rc::new(Term::Power(b, 2))])
                    }
                    "exp" => of("mul", vec![t.clone(), da]),
                    "log" => of("div", vec![da, a.clone()]),
                    "sin" => of("mul", vec![of("cos", vec![a.clone()]), da]),
                    "cos" => of("mul", vec![of("neg", vec![of("sin", vec![a.clone()])]), da]),
                    "tan" => {
                        let square = Rc::new(Term::Power(of("cos", vec![a.clone()]), 2));
                        of("mul", vec![of("div", vec![number(1.0), square]), da])
                    }
                    "sqrt" => of("div", vec![da, of("mul", vec![number(2.0), t.clone()])]),
                    _ => return None,
                }
            }
        })
    }

    /// `Rule.onBox`
    fn on_box(&self, region: &Region) -> bool {
        let Some(a) = self.bound(self.left, region) else {
            return false;
        };
        if self.finite {
            return true;
        }
        let Some(b) = self.bound(self.right, region) else {
            return false;
        };
        if self.strict {
            a.hi < b.lo
        } else {
            a.hi <= b.lo
        }
    }

    /// `Rule.decide`
    fn decide(&self, n: usize, region: &Region) -> bool {
        if self.on_box(region) {
            return true;
        }
        if n == 0 || self.finite {
            return false;
        }
        let i = widest(region);
        let gap = Rc::new(Term::Of("sub", vec![self.right.clone(), self.left.clone()]));
        let Some(slope) = self.slope(&gap, i, region) else {
            return false;
        };
        let (Some(s), Some(_)) = (self.bound(&slope, region), self.bound(&gap, region)) else {
            return false;
        };
        let at = |v: f64| {
            let mut end = region.to_vec();
            end[i] = Interval::point(v);
            self.decide(n - 1, &end)
        };
        (s.lo >= 0.0 && at(region[i].lo)) || (s.hi <= 0.0 && at(region[i].hi))
    }

    /// `finish`
    fn finish(&self, acts: &[Act], region: &Region) -> bool {
        let Some((first, rest)) = acts.split_first() else {
            return self.on_box(region);
        };
        let mut after = region.to_vec();
        match first {
            Act::Set(slot, value) => match self.bound(value, region) {
                Some(v) => {
                    after[*slot] = v;
                    self.finish(rest, &after)
                }
                None => false,
            },
            Act::Loop(rounds, body) => {
                if let Rounds::Of(t) = rounds
                    && let Term::Input(i) = &**t
                    && self.whole.get(*i) == Some(&true)
                    && region[*i].lo != region[*i].hi
                {
                    return self.sweep(*i, body, rest, after);
                }
                let count = match rounds {
                    Rounds::Fixed(n) => f64::from(*n),
                    Rounds::Of(t) => match self.bound(t, region) {
                        Some(n) if n.is_point() && n.lo >= 0.0 && n.lo.fract() == 0.0 => n.lo,
                        _ => return false,
                    },
                };
                for _ in 0..count as u64 {
                    if self.round(body, &mut after).is_none() {
                        return false;
                    }
                }
                self.finish(rest, &after)
            }
        }
    }

    fn round(&self, body: &[(usize, Rc<Term>)], region: &mut [Interval]) -> Option<()> {
        self.pay(5 + 2 * region.len() as u64);
        for (slot, value) in body {
            region[*slot] = self.bound(value, region)?;
        }
        (self.spent.get() < MOST).then_some(())
    }

    /// `sweep`: the rest of the program for each number of rounds.
    fn sweep(
        &self,
        i: usize,
        body: &[(usize, Rc<Term>)],
        rest: &[Act],
        mut now: Vec<Interval>,
    ) -> bool {
        let side = now[i];
        let mut k = 0.0;
        loop {
            if k >= side.lo {
                let mut here = now.clone();
                here[i] = Interval::point(k);
                if !self.finish(rest, &here) {
                    return false;
                }
            }
            if k >= side.hi {
                return true;
            }
            if self.round(body, &mut now).is_none() {
                return false;
            }
            k += 1.0;
        }
    }

    fn settles(&self, region: &Region) -> bool {
        if self.acts.is_empty() {
            self.decide(self.whole.len(), region)
        } else {
            self.finish(self.acts, region)
        }
    }

    /// How often this part has to be halved in a row until every piece is settled, `most` at the most.
    pub fn depth(&self, region: &Region, most: u32) -> Option<u32> {
        if self.settles(region) {
            return Some(0);
        }
        if most == 0 || self.spent.get() > MOST {
            return None;
        }
        // Slots behind the inputs hold one number.
        let i = widest(region);
        let (lo, hi) = (region[i].lo, region[i].hi);
        let middle = region[i].midpoint();
        let (left, right) = if self.whole.get(i) == Some(&true) {
            if lo >= hi {
                return None;
            }
            let m = middle.floor();
            (Interval::new(lo, m), Interval::new(m + 1.0, hi))
        } else {
            (Interval::new(lo, middle), Interval::new(middle, hi))
        };
        let mut deepest = 0;
        for half in [left, right] {
            let mut part = region.to_vec();
            part[i] = half;
            deepest = deepest.max(self.depth(&part, most - 1)?);
        }
        Some(deepest + 1)
    }
}

/// `widest`: the first of the widest ones.
fn widest(region: &Region) -> usize {
    let mut best = 0;
    for (i, side) in region.iter().enumerate() {
        if side.hi - side.lo > region[best].hi - region[best].lo {
            best = i;
        }
    }
    best
}
