//! What a statement says, looked at from outside: how close its two sides come, and where it stops being
//! true.
//!
//! A proof shows that a statement is true and not that it is the one that was meant. A bound with a
//! factor of two too much is as true as the right one. Two things tell them apart: the right one is
//! mostly reached somewhere, or nearly, and its range ends where it ends for a reason.

use crate::evaluate::sides_at;
use crate::interval::{Interval, Reading};
use crate::prove::{Limits, Sides, enclosure, first_boxes, halve, prove};
use aporia_ir::{CmpOp, ConstraintKind, Domain, Model, NumType};

/// The least distance between the two sides of a rule, counted in the direction in which it holds: where it
/// is negative the rule is broken.
#[derive(Clone, Debug, PartialEq)]
pub struct Closest {
    /// It is not below this for any input.
    pub at_least: f64,
    /// And this is what it is at `place`, which is the smallest that was found.
    pub at_most: f64,
    pub place: Vec<f64>,
    /// The left and the right side there.
    pub sides: (f64, f64),
    /// The largest distance that was met anywhere, to compare it with.
    pub farthest: f64,
}

struct Look<'a> {
    model: &'a Model,
    rule: usize,
    /// The left side is to be the larger one.
    above: bool,
    /// Boxes with what the distance is at least on them.
    parts: Vec<(f64, Sides)>,
    best: Option<Closest>,
    farthest: f64,
}

impl Look<'_> {
    fn directed(&self, gap: Interval) -> Interval {
        if self.above { gap } else { gap.neg() }
    }

    fn point(&mut self, place: Vec<f64>) {
        let points: Vec<Interval> = place.iter().map(|v| Interval::point(*v)).collect();
        let Some((lhs, rhs)) = sides_at(self.model, self.rule, &points) else {
            return;
        };
        let gap = self.directed(lhs.sub(&rhs, Reading::Exact)).hi;
        if self.best.as_ref().is_none_or(|b| gap < b.at_most) {
            self.best = Some(Closest {
                at_least: f64::NEG_INFINITY,
                at_most: gap,
                place,
                sides: (lhs.midpoint(), rhs.midpoint()),
                farthest: 0.0,
            });
        }
        self.farthest = self.farthest.max(gap.abs());
    }

    /// Keep a box, and try the point in its middle.
    fn part(&mut self, sides: Sides, at_least: f64) {
        let middle = sides.iter().map(|s| {
            let m = s.range.midpoint();
            if s.whole { m.round() } else { m }
        });
        self.point(middle.collect());
        // Nothing may be known yet, for example how often a loop runs. Then the box is cut like any other.
        let low = enclosure(self.model, self.rule, &sides)
            .map_or(f64::NEG_INFINITY, |gap| self.directed(gap).lo);
        self.parts.push((low.max(at_least), sides));
    }
}

/// Find where the two sides of rule number `rule` come closest, cutting boxes up to `cuts` times.
///
/// `None` for a rule without two sides, and where they exist at no place that was tried.
#[must_use]
pub fn closest(model: &Model, rule: usize, cuts: usize) -> Option<Closest> {
    let ConstraintKind::Cmp { cmp, .. } = model.constraints.get(rule)?.kind else {
        return None;
    };
    let above = match cmp {
        CmpOp::Gt | CmpOp::Ge => true,
        CmpOp::Lt | CmpOp::Le => false,
        CmpOp::EqApprox => return None,
    };
    if model.equation(rule as u16).is_some() {
        return None;
    }
    let mut look = Look {
        model,
        rule,
        above,
        parts: Vec::new(),
        best: None,
        farthest: 0.0,
    };
    for sides in first_boxes(model, Reading::Exact).ok()? {
        // Two sides are mostly closest at an end.
        for corner in 0..1u32 << sides.len().min(5) {
            let end = |(i, s): (usize, &crate::prove::Side)| {
                if corner >> i.min(31) & 1 == 0 {
                    s.range.lo
                } else {
                    s.range.hi
                }
            };
            look.point(sides.iter().enumerate().map(end).collect());
        }
        look.part(sides, f64::NEG_INFINITY);
    }
    for _ in 0..cuts {
        let order = |a: &usize, b: &usize| look.parts[*a].0.total_cmp(&look.parts[*b].0);
        let at = (0..look.parts.len()).min_by(order)?;
        let (low, sides) = look.parts[at].clone();
        let found = look.best.as_ref()?.at_most;
        if found - low <= 1e-9 * found.abs().max(1e-3) {
            break;
        }
        let Some((_, a, b)) = halve(&sides, None, false) else {
            break;
        };
        look.parts.swap_remove(at);
        look.part(a, low);
        look.part(b, low);
    }
    let least = look.parts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let mut best = look.best?;
    best.at_least = least.min(best.at_most);
    best.farthest = look.farthest;
    Some(best)
}

/// What happens beyond one end of an input's range, with every other input in its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Beyond {
    pub input: usize,
    /// Above the largest value, or below the smallest.
    pub up: bool,
    /// The rule is proven up to here.
    pub holds_to: f64,
    /// From here on it is proven to be broken, for some value of the other inputs. `None` when no such place was
    /// found up to `looked_to`.
    pub broken_from: Option<f64>,
    pub looked_to: f64,
}

/// The ranges that are looked at beyond an end, as multiples of the input's own.
const FARTHER: [f64; 3] = [1.0, 10.0, 100.0];
/// How often the border is looked at more closely.
const CLOSER: usize = 6;

/// For a rule that holds on its whole domain: how far beyond each end of each input it goes on holding.
#[must_use]
pub fn beyond(model: &Model, rule: usize) -> Vec<Beyond> {
    let mut out = Vec::new();
    let all = crate::prove::domain(model);
    for (input, param) in model.params.iter().enumerate() {
        let Domain::Interval { lo, hi } = param.domain else {
            continue;
        };
        let ends = crate::evaluate::assumed_ends(model, &all);
        for up in [false, true] {
            // An end that is left out, or missing, was not chosen by mistake.
            if ends[input][usize::from(up)] || (if up { hi } else { lo }).is_infinite() {
                continue;
            }
            out.extend(one_end(model, rule, input, (lo, hi), up));
        }
    }
    out
}

/// The least coordinate, away from the end, of the parts of each kind: not proven, and broken.
fn first(
    model: &Model,
    rule: usize,
    input: usize,
    range: (f64, f64),
    up: bool,
) -> Option<[Option<f64>; 2]> {
    let mut wider = model.clone();
    let (lo, hi) = if range.0 <= range.1 {
        range
    } else {
        (range.1, range.0)
    };
    wider.params[input].domain = Domain::Interval { lo, hi };
    let limits = Limits {
        boxes: 400,
        steps: 4_000_000,
    };
    let proof = prove(&wider, rule, Reading::Exact, limits).ok()?;
    let nearest = |test: fn(Option<bool>) -> bool| {
        let parts = proof.parts.iter().filter(|p| test(p.verdict));
        let ends = parts.map(|p| {
            let side = p.sides[input].range;
            if up { side.lo } else { side.hi }
        });
        ends.reduce(|a, b| if (a < b) == up { a } else { b })
    };
    Some([nearest(|v| v != Some(true)), nearest(|v| v == Some(false))])
}

fn one_end(
    model: &Model,
    rule: usize,
    input: usize,
    (lo, hi): (f64, f64),
    up: bool,
) -> Option<Beyond> {
    let whole = model.params[input].ty.num == NumType::I64;
    let step = if whole { 1.0 } else { 0.0 };
    let outward = if up { 1.0 } else { -1.0 };
    let end = if up { hi } else { lo };
    // A number of things is not negative.
    if whole && !up && lo <= 0.0 {
        return None;
    }
    let least = if whole && lo > 0.0 {
        0.0
    } else {
        f64::NEG_INFINITY
    };
    let start = end + outward * step;
    let mut out = Beyond {
        input,
        up,
        holds_to: end,
        broken_from: None,
        looked_to: end,
    };
    for times in FARTHER {
        let to = (end + outward * times * (hi - lo)).max(least);
        let [open, broken] = first(model, rule, input, (start, to), up)?;
        out.looked_to = to;
        out.holds_to = open.map_or(to, |v| v - outward * step);
        out.broken_from = broken;
        if broken.is_some() || to <= least {
            break;
        }
    }
    // Between the last place where it is proven and the first where it is broken lies the border.
    for _ in 0..CLOSER {
        let Some(broken) = out.broken_from else { break };
        let from = out.holds_to + outward * step;
        if (broken - from).abs() <= 1e-6 * (hi - lo) {
            break;
        }
        let Some([Some(open), Some(nearer)]) =
            first(model, rule, input, (from, broken + outward * step), up)
        else {
            break;
        };
        let before = (out.holds_to, broken);
        out.holds_to = open - outward * step;
        out.broken_from = Some(nearer);
        if (out.holds_to, nearer) == before {
            break;
        }
    }
    Some(out)
}

/// The inputs that make no difference to a rule: its two sides are the same whatever they are.
#[must_use]
pub fn without_effect(model: &Model, rule: usize) -> Vec<usize> {
    let used = reached(model, rule).0;
    (0..used.len()).filter(|i| !used[*i]).collect()
}

/// The instructions that a rule needs, in the order of the program.
#[must_use]
pub fn uses_of(model: &Model, rule: usize) -> std::collections::BTreeSet<u32> {
    reached(model, rule).1
}

/// The inputs and the instructions that a rule is made of.
fn reached(model: &Model, rule: usize) -> (Vec<bool>, std::collections::BTreeSet<u32>) {
    let mut waiting: Vec<aporia_ir::Operand> = Vec::new();
    match model.constraints.get(rule).map(|c| &c.kind) {
        Some(kind) => waiting.extend(kind.operands().into_iter().copied()),
        None => {
            return (
                vec![true; model.params.len()],
                std::collections::BTreeSet::default(),
            );
        }
    }
    // What an assumption is about makes a difference to every rule.
    for assumption in &model.assumptions {
        waiting.extend(assumption.claim.operands().into_iter().copied());
    }
    walk(model, waiting)
}

/// The instructions that these operands are made of.
pub(crate) fn nodes_of(
    model: &Model,
    operands: &[aporia_ir::Operand],
) -> std::collections::BTreeSet<u32> {
    walk(model, operands.to_vec()).1
}

/// The inputs that these operands are made of.
pub(crate) fn inputs_of(model: &Model, operands: &[aporia_ir::Operand]) -> Vec<bool> {
    walk(model, operands.to_vec()).0
}

/// What an operand is made of. A slot is made of everything that is ever written to it, and what is written inside a
/// loop also hangs on how often it runs.
fn walk(
    model: &Model,
    mut waiting: Vec<aporia_ir::Operand>,
) -> (Vec<bool>, std::collections::BTreeSet<u32>) {
    let mut used = vec![false; model.params.len()];
    let mut nodes = std::collections::BTreeSet::new();
    let mut seen = std::collections::HashSet::new();
    while let Some(operand) = waiting.pop() {
        match operand {
            aporia_ir::Operand::Lit(_) => {}
            aporia_ir::Operand::Param(i) => used[i as usize] = true,
            aporia_ir::Operand::Node(id) => {
                nodes.insert(id);
                // A solution is made of its equation, and not of the steps that halve towards it.
                let equations = match model.solution(id).map(|s| s.0) {
                    Some(aporia_ir::Meaning::Equation {
                        unknown, residual, ..
                    }) => Some((vec![*unknown], vec![*residual])),
                    Some(aporia_ir::Meaning::System {
                        unknowns,
                        residuals,
                        ..
                    }) => Some((unknowns.iter().map(|u| u.0).collect(), residuals.clone())),
                    _ => None,
                };
                if let Some((unknowns, residuals)) = equations {
                    for unknown in unknowns {
                        seen.insert(u64::from(unknown) | 1 << 40);
                    }
                    if seen.insert(u64::from(id)) {
                        waiting.extend(residuals);
                    }
                } else if seen.insert(u64::from(id)) {
                    waiting.extend(operands(model, id));
                }
            }
            aporia_ir::Operand::Slot(slot) => {
                if !seen.insert(u64::from(slot) | 1 << 40) {
                    continue;
                }
                waiting.push(model.slots[slot as usize].init);
                for (block, content) in model.blocks.iter().enumerate() {
                    let writes = content.instrs.iter().filter_map(|id| {
                        match &model.instrs[*id as usize].kind {
                            aporia_ir::InstrKind::Write { slot: to, value } if *to == slot => {
                                Some(*value)
                            }
                            _ => None,
                        }
                    });
                    let writes: Vec<_> = writes.collect();
                    if !writes.is_empty() {
                        waiting.extend(writes);
                        waiting.extend(rounds(model, block as u32));
                    }
                }
            }
        }
    }
    (used, nodes)
}

pub(crate) fn operands(model: &Model, id: u32) -> Vec<aporia_ir::Operand> {
    use aporia_ir::InstrKind;
    match &model.instrs[id as usize].kind {
        InstrKind::Bin { a, b, .. } => vec![*a, *b],
        InstrKind::Un { a, .. } => vec![*a],
        InstrKind::Call { args, .. } => args.clone(),
        InstrKind::For { trip, .. } => vec![*trip],
        InstrKind::Write { value, .. } => vec![*value],
        InstrKind::Opaque => (0..model.params.len())
            .map(|i| aporia_ir::Operand::Param(i as u16))
            .collect(),
    }
}

/// How often the block runs, and each loop around it.
fn rounds(model: &Model, block: u32) -> Vec<aporia_ir::Operand> {
    let mut out = Vec::new();
    let mut inner = block;
    while let Some((outer, trip)) = model.blocks.iter().enumerate().find_map(|(b, content)| {
        content
            .instrs
            .iter()
            .find_map(|id| match &model.instrs[*id as usize].kind {
                aporia_ir::InstrKind::For { trip, body } if *body == inner => {
                    Some((b as u32, *trip))
                }
                _ => None,
            })
    }) {
        out.push(trip);
        inner = outer;
    }
    out
}
