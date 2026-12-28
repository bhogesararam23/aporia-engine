//! Why a rule is not proven, and what would help, in words and with the place in the text (#281).

use crate::model::Loaded;
use aporia_dsl::span::Span;
use aporia_ir::{Binop, Id, InstrKind, Model, NumType, Unop};
use aporia_proof::{Interval, Narrower, Proof, Reading, Side, Why, narrower, why, without_value};

/// Why, and what next, each in a sentence or two.
#[derive(Clone, Debug, PartialEq)]
pub struct Explanation {
    /// One word for a program: `false`, `border`, `meets`, `undefined`, `wide`, `rounding`, `not-followed`, `boxes`.
    pub kind: &'static str,
    pub because: String,
    pub next: String,
    /// What it is about, in the text of the model.
    pub place: Option<Span>,
}

/// `None` for a rule that is proven.
#[must_use]
pub fn explain(loaded: &Loaded, proof: &Proof) -> Option<Explanation> {
    let model = &loaded.model;
    if proof.everywhere() {
        return None;
    }
    let on = proven_on(loaded, proof)
        .map(|(name, range)| format!("{name} in {}", crate::prove::span(range)));
    let one = match (proof.largest_broken(), &proof.counterexample) {
        (Some(part), _) => Some(part.sides.iter().map(inside).collect()),
        (_, other) => other.clone(),
    };
    let missing = one
        .as_ref()
        .and_then(|p: &Vec<f64>| without_value(model, proof.index, p));
    let (kind, because, next, place) = if let (Some(point), Some(at)) = (&one, missing) {
        let (what, next) = needs(loaded, at);
        let at_all = named(model, point.iter().copied());
        let there = if at_all.is_empty() {
            at_all
        } else {
            format!(" at {at_all}")
        };
        (
            "undefined",
            format!(
                "{what} has no value{there}{}, and no rule about it holds there",
                line(loaded, at)
            ),
            next,
            loaded.places.get(at as usize).copied(),
        )
    } else if let Some(part) = proof.largest_broken() {
        let at = named(model, part.sides.iter().map(inside));
        let because = if at.is_empty() {
            "it has no input, and is false".to_string()
        } else {
            format!("it is false for example at {at}")
        };
        (
            "false",
            because,
            "change the rule, or narrow the range to where it holds".to_string(),
            None,
        )
    } else if let Some(point) = &proof.counterexample {
        let at = named(model, point.iter().copied());
        (
            "false",
            format!("it is false at {at}, although not for everything around it"),
            match &model.params[..] {
                [only] => format!(
                    "`require {} != {} implies` before the rule leaves this place out, if that is meant",
                    only.name, point[0]
                ),
                _ => "`assume` what leaves this place out, or change the rule".to_string(),
            },
            None,
        )
    } else {
        undecided(loaded, proof)?
    };
    let next = match on {
        Some(on) => format!("{next}. For {on} it is proven as it stands"),
        None => next,
    };
    Some(Explanation {
        kind,
        because,
        next,
        place,
    })
}

type Said = (&'static str, String, String, Option<Span>);

fn undecided(loaded: &Loaded, proof: &Proof) -> Option<Said> {
    let model = &loaded.model;
    let place = |at: Id| loaded.places.get(at as usize).copied();
    let more = proof.judged.max(1) * 10;
    let said = match why(model, proof.index, proof)? {
        Why::Border => (
            "border",
            "what is undecided is a sliver at the border between where it holds and where not".to_string(),
            "no number of boxes settles that".to_string(),
            None,
        ),
        Why::Meets { place, value } => (
            "meets",
            format!(
                "the two sides are the same at {} (both are {}), or nearly, and bounds of two things that meet always \
                 overlap",
                named(model, place.into_iter()),
                short(value)
            ),
            "write the difference of the two sides as something that cannot be negative, such as a square, or \
             `assume` what leaves the place out"
                .to_string(),
            None,
        ),
        Why::Undefined { at, .. } => {
            let (what, next) = needs(loaded, at);
            (
                "undefined",
                format!("{what} may have no value{}, and then no rule about it holds", line(loaded, at)),
                next,
                place(at),
            )
        }
        Why::Wide { at, times, again, .. } => {
            let names: Vec<String> = again.iter().map(|i| format!("`{}`", model.params[*i].name)).collect();
            let is = if names.len() == 1 { "is" } else { "are" };
            let names = names.join(" and ");
            let times = if times.is_finite() && times < 1e6 {
                format!("{} times", short(times))
            } else {
                "many times".to_string()
            };
            (
                "wide",
                format!(
                    "the bounds of {}{} come out {times} as wide as its values, because {names} {is} read more than \
                     once in it",
                    quoted(loaded, at),
                    line(loaded, at)
                ),
                format!("write it with {names} in fewer places, narrow {names}, or look closer with `--boxes {more}`"),
                place(at),
            )
        }
        Why::Rounding { between } => (
            "rounding",
            format!(
                "the two sides come closer to each other than this calculation is exact, which is off by up to {between:.1e}"
            ),
            "leave that much room in the rule, or ask about the real numbers only with `--reading real`".to_string(),
            None,
        ),
        Why::NotFollowed(reason) => (
            "not-followed",
            reason.to_string(),
            "narrow the range of the inputs, or write this part in another way".to_string(),
            None,
        ),
        Why::Boxes { judged } => (
            "boxes",
            format!("the search ended after {judged} boxes, and nothing was found that is wrong with the rule"),
            format!("undecided is not false: `--boxes {more}` looks closer, and so does a narrower range"),
            None,
        ),
    };
    Some(said)
}

/// A range of one input on which the rule is proven for all of the others, in few digits.
#[must_use]
pub fn proven_on(loaded: &Loaded, proof: &Proof) -> Option<(String, Interval)> {
    let Narrower { input, range, .. } = narrower(&loaded.model, proof)?;
    // Everything but a single place, or but the largest numbers of the machine: nobody would write it so.
    let odd = |v: &f64| *v != 0.0 && v.is_finite() && !(1e-300..1e300).contains(&v.abs());
    if [range.lo, range.hi].iter().any(odd) {
        return None;
    }
    let param = &loaded.model.params[input];
    let ends = match param.domain {
        aporia_ir::Domain::Interval { lo, hi } => (lo, hi),
        aporia_ir::Domain::Choices(_) => return None,
    };
    if param.ty.num == NumType::I64 {
        return Some((param.name.clone(), range));
    }
    let digits = |v: f64, digits: u8, up: bool| -> f64 {
        if v.abs() < 1e-300 {
            return v;
        }
        let written = |v: f64| format!("{v:.*e}", usize::from(digits)).parse().unwrap_or(v);
        let near: f64 = written(v);
        if (up && near >= v) || (!up && near <= v) {
            return near;
        }
        let last = 10f64.powi(v.abs().log10().floor() as i32 - i32::from(digits));
        let next = if up { near + last } else { near - last };
        written(next)
    };
    // Inside of what is proven, so it is proven too.
    let short = (1..16).find_map(|n| {
        let lo = if range.lo == ends.0 {
            range.lo
        } else {
            digits(range.lo, n, true)
        };
        let hi = if range.hi == ends.1 {
            range.hi
        } else {
            digits(range.hi, n, false)
        };
        let inside = range.lo <= lo && lo < hi && hi <= range.hi;
        (inside && (hi - lo >= 0.97 * range.width() || !range.is_bounded()))
            .then(|| Interval::new(lo, hi))
    });
    Some((param.name.clone(), short.unwrap_or(range)))
}

/// An instruction, and how to see to it that it has a value.
fn needs(loaded: &Loaded, at: Id) -> (String, String) {
    let what = quoted(loaded, at);
    let text = |o: &aporia_ir::Operand| match o {
        aporia_ir::Operand::Param(i) => Some(loaded.model.params[*i as usize].name.clone()),
        aporia_ir::Operand::Node(id) => source(loaded, *id),
        _ => None,
    };
    let needs = match &loaded.model.instrs[at as usize].kind {
        InstrKind::Un { op: Unop::Sqrt, a } => text(a).map(|a| format!("{a} >= 0")),
        InstrKind::Un { op: Unop::Ln, a } => text(a).map(|a| format!("{a} > 0")),
        InstrKind::Bin {
            op: Binop::Div, b, ..
        } => text(b).map(|b| format!("{b} != 0")),

        _ => None,
    };
    let next = match needs {
        // An assumption is an inequality, and this is two.
        Some(needs) if needs.ends_with("!= 0") => {
            format!("write `{needs} implies` before the rule, or narrow the range of the inputs")
        }
        Some(needs) => format!("`assume {needs}`, or narrow the range of the inputs"),
        None => "`assume` what it needs, or narrow the range of the inputs".to_string(),
    };
    (what, next)
}

fn source(loaded: &Loaded, at: Id) -> Option<String> {
    let span = loaded.places.get(at as usize)?;
    let text = loaded.text.get(span.start as usize..span.end as usize)?;
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    // A place in the text ends with its last name, and a bracket may follow.
    while text.matches('(').count() > text.matches(')').count() {
        text.push(')');
    }
    (!text.is_empty() && text.len() <= 60).then_some(text)
}

fn quoted(loaded: &Loaded, at: Id) -> String {
    source(loaded, at).map_or_else(|| "a value".to_string(), |text| format!("`{text}`"))
}

fn line(loaded: &Loaded, at: Id) -> String {
    let Some(span) = loaded.places.get(at as usize) else {
        return String::new();
    };
    let before = loaded.text.get(..span.start as usize).unwrap_or("");
    format!(" (line {})", before.matches('\n').count() + 1)
}

fn named(model: &Model, values: impl Iterator<Item = f64>) -> String {
    let at = model.params.iter().zip(values);
    let at: Vec<String> = at
        .map(|(input, v)| format!("{} = {}", input.name, short(v)))
        .collect();
    at.join(", ")
}

/// A number in the middle of a side, where there is no doubt about rounding at its border.
#[must_use]
pub fn inside(side: &Side) -> f64 {
    let Interval { lo, hi } = side.range;
    match (lo > f64::MIN, hi < f64::MAX) {
        (true, false) => lo + 1.0 + lo.abs(),
        (false, true) => hi - 1.0 - hi.abs(),
        (false, false) => 0.0,
        _ if side.whole => side.range.midpoint().floor(),
        _ => side.range.midpoint(),
    }
}

/// Four digits are enough to try it.
fn short(v: f64) -> String {
    if v == 0.0 || (1e-3..1e7).contains(&v.abs()) {
        let digits = (3 - v.abs().max(1e-3).log10().floor() as i32).clamp(0, 6);
        let text = format!("{v:.*}", usize::try_from(digits).unwrap_or(0));
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    } else {
        format!("{v:.3e}")
    }
}

/// Which reading a sentence is about, when only one of the two is not proven.
#[must_use]
pub fn about(proof: &Proof, others: &[Proof]) -> &'static str {
    let mut twins = others.iter().filter(|o| o.index == proof.index);
    match proof.reading {
        Reading::Computed if twins.any(|o| o.reading == Reading::Exact && o.everywhere()) => {
            "as binary64 calculates, "
        }
        _ => "",
    }
}
