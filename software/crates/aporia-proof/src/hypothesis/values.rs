//! Every value of every input, decided one by one.

use super::{By, Hypothesis, MOST_LISTED, MOST_POINTS, MOST_RUNS};
use crate::evaluate::{Follow, goals, judge, together};
use crate::interval::{Interval, Reading};
use aporia_ir::{Domain, Model};

/// The values of an input from the smallest on, if there are not too many. A list is written in any order, and
/// ranges are only read off values that are in theirs.
pub(super) fn values(input: &aporia_ir::Param) -> Option<Vec<f64>> {
    match &input.domain {
        Domain::Choices(of) => {
            let mut sorted = of.clone();
            sorted.sort_by(f64::total_cmp);
            sorted.dedup();
            Some(sorted)
        }
        Domain::Interval { lo, hi } => {
            let (lo, hi) = (lo.ceil(), hi.floor());
            if hi - lo >= MOST_POINTS as f64 {
                return None;
            }
            Some((0..=(hi - lo) as u32).map(|k| lo + f64::from(k)).collect())
        }
    }
}

/// Whether the rule holds at each point of the domain, leaving out what the model is not about.
pub(super) fn decided(
    model: &Model,
    rule: usize,
    axes: &[Vec<f64>],
) -> Option<Vec<(Vec<f64>, bool)>> {
    let goals = goals(model, rule);
    let own = goals.len() - model.assumptions.len();
    let ends = vec![[false; 2]; model.params.len()];
    let total: usize = axes.iter().map(Vec::len).product();
    let mut out = Vec::with_capacity(total);
    for number in 0..total {
        let mut left = number;
        let mut point = vec![0.0; axes.len()];
        for (at, axis) in axes.iter().enumerate().rev() {
            point[at] = axis[left % axis.len()];
            left /= axis.len();
        }
        let sides: Vec<Interval> = point.iter().map(|&v| Interval::point(v)).collect();
        let seen = judge(
            model,
            (&goals, &ends),
            &sides,
            Reading::Exact,
            200_000_000,
            Follow::Values,
        );
        let verdicts = seen.verdicts();
        // An assumption that is false leaves the point out; one that cannot be told leaves all of it out.
        match together(&verdicts[own..]) {
            Some(true) if own < verdicts.len() => continue,
            None if own < verdicts.len() => return None,
            _ => {}
        }
        out.push((point, together(&verdicts[..own])?));
    }
    Some(out)
}

pub(super) fn plain(v: f64) -> String {
    format!("{v}")
}

/// `n <= 39`, `n <= 1 or n >= 6`, or a list.
pub(super) fn whole_text(name: &str, points: &[(Vec<f64>, bool)]) -> Option<String> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (at, (_, holds)) in points.iter().enumerate() {
        if *holds {
            match runs.last_mut() {
                Some(run) if run.1 + 1 == at => run.1 = at,
                _ => runs.push((at, at)),
            }
        }
    }
    let value = |at: usize| plain(points[at].0[0]);
    let last = points.len() - 1;
    let list = |wanted: bool| {
        let all = points.iter().filter(|p| p.1 == wanted);
        all.map(|p| plain(p.0[0])).collect::<Vec<_>>().join(", ")
    };
    let broken = points.iter().filter(|p| !p.1).count();
    Some(match runs[..] {
        [(0, b)] => format!("{name} <= {}", value(b)),
        [(a, b)] if b == last => format!("{name} >= {}", value(a)),
        [(a, b)] if a == b => format!("{name} = {}", value(a)),
        [(a, b)] => format!("{name} >= {} and {name} <= {}", value(a), value(b)),
        [(0, b), (c, d)] if d == last => {
            format!("{name} <= {} or {name} >= {}", value(b), value(c))
        }
        _ if broken.min(points.len() - broken) <= MOST_LISTED => {
            if broken < points.len() - broken {
                format!("{name} is none of {}", list(false))
            } else {
                format!("{name} is one of {}", list(true))
            }
        }
        _ if runs.len() <= MOST_RUNS => {
            let parts = runs.iter().map(|&(a, b)| {
                if a == b {
                    format!("{name} = {}", value(a))
                } else {
                    format!("({name} >= {} and {name} <= {})", value(a), value(b))
                }
            });
            parts.collect::<Vec<_>>().join(" or ")
        }
        _ => return None,
    })
}

/// The points as points of one input, if whether the rule holds hangs on that one alone.
fn alone(points: &[(Vec<f64>, bool)], at: usize) -> Option<Vec<(Vec<f64>, bool)>> {
    let mut of: Vec<(f64, bool)> = points.iter().map(|(p, holds)| (p[at], *holds)).collect();
    of.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    of.dedup();
    let one_answer_each = of
        .windows(2)
        .all(|pair| pair[0].0.to_bits() != pair[1].0.to_bits());
    one_answer_each.then(|| of.into_iter().map(|(v, holds)| (vec![v], holds)).collect())
}

/// What came of deciding every value.
pub(super) enum Listed {
    Said(Hypothesis),
    /// Every value was decided, and the rule is the same at all of them.
    NoBorder,
}

/// `None` when the values could not all be decided, or are too many to name: then something else is tried.
pub(super) fn every_value(model: &Model, rule: usize) -> Option<Listed> {
    let axes: Vec<Vec<f64>> = model.params.iter().map(values).collect::<Option<_>>()?;
    let total = axes
        .iter()
        .try_fold(1_usize, |n, axis| n.checked_mul(axis.len()))?;
    if total == 0 || total > MOST_POINTS {
        return None;
    }
    let points = decided(model, rule, &axes)?;
    let holding = points.iter().filter(|p| p.1).count();
    if holding == 0 || holding == points.len() {
        return Some(Listed::NoBorder);
    }
    let alone = (0..model.params.len()).find_map(|at| Some((at, alone(&points, at)?)));
    let text = if let Some((at, projected)) = alone {
        whole_text(&model.params[at].name, &projected)?
    } else {
        let names: Vec<&str> = model.params.iter().map(|p| p.name.as_str()).collect();
        let list = |wanted: bool| {
            let all = points.iter().filter(|p| p.1 == wanted);
            all.map(|p| {
                let at: Vec<String> = p.0.iter().map(|&v| plain(v)).collect();
                format!("({})", at.join(", "))
            })
            .collect::<Vec<_>>()
            .join(", ")
        };
        let who = format!("({})", names.join(", "));
        let broken = points.len() - holding;
        if holding.min(broken) > MOST_LISTED {
            return None;
        } else if holding <= broken {
            format!("{who} is one of {}", list(true))
        } else {
            format!("{who} is none of {}", list(false))
        }
    };
    Some(Listed::Said(Hypothesis {
        text,
        by: By::EveryValue,
        linear: None,
    }))
}
