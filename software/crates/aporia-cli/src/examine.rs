//! `aporia examine`: is the statement in the file the one that was meant?
//!
//! No program can answer that. This one says the statement back from the compiled model, and shows what a wrong one
//! gives away: a counterexample, an input that makes no difference, a bound that is never nearly reached,
//! and a statement that goes on being true far beyond its range.

use crate::refuse::unknown_flag;
use crate::run::{Exit, Loaded, load_model};
use aporia_ir::{ConstraintKind, Domain, Model, NumType, Operand};
use aporia_proof::{
    Beyond, Closest, Limits, Proof, Reading, beyond, closest, prove, without_effect,
};
use aporia_store::Json;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

/// Enough to see whether a rule holds. `aporia prove` has the last word.
const BOXES: usize = 4000;
const STEPS: u64 = 50_000_000;
const CUTS: usize = 400;

struct Seen {
    proof: Proof,
    closest: Option<Closest>,
    beyond: Vec<Beyond>,
    unused: Vec<usize>,
}

/// The command. Returns what the process should exit with.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let mut path = None;
    let mut as_json = false;
    for flag in flags {
        match flag.as_str() {
            "--json" => as_json = true,
            other if other.starts_with('-') => {
                let _ = writeln!(err, "aporia: {}", unknown_flag(other, "--json"));
                return Exit::Usage;
            }
            other if path.is_none() => path = Some(other.to_string()),
            _ => {
                let _ = writeln!(err, "aporia: examine takes one model file");
                return Exit::Usage;
            }
        }
    }
    let Some(path) = path else {
        let _ = writeln!(
            err,
            "aporia: examine needs a model file, e.g. aporia examine model.ap"
        );
        return Exit::Usage;
    };
    let loaded = match load_model(Path::new(&path)) {
        Ok(loaded) if loaded.model.constraints.is_empty() => {
            let _ = writeln!(err, "aporia: the model states nothing: it has no `require`");
            return Exit::Input;
        }
        Ok(loaded) => loaded,
        Err(message) => {
            let _ = writeln!(err, "aporia: {message}");
            return Exit::Input;
        }
    };
    let mut seen = Vec::new();
    for rule in 0..loaded.model.constraints.len() {
        match look(&loaded.model, rule) {
            Ok(one) => seen.push(one),
            Err(message) => {
                let _ = writeln!(err, "aporia: {message}");
                return Exit::Input;
            }
        }
    }
    let text = if as_json {
        json(&loaded, &seen).to_pretty()
    } else {
        describe(&loaded.model, &seen)
    };
    let _ = write!(out, "{text}");
    if seen.iter().all(|s| s.proof.everywhere()) {
        Exit::Clean
    } else if seen.iter().any(|s| s.proof.broken > 0.0) {
        Exit::Suspicious
    } else {
        Exit::Incomplete
    }
}

fn look(model: &Model, rule: usize) -> Result<Seen, String> {
    let limits = Limits {
        boxes: BOXES,
        steps: STEPS,
    };
    let proof = prove(model, rule, Reading::Exact, limits)?;
    Ok(Seen {
        closest: closest(model, rule, CUTS),
        // Where a rule fails inside its range, its border is there and not beyond.
        beyond: if proof.everywhere() {
            beyond(model, rule)
        } else {
            Vec::new()
        },
        unused: without_effect(model, rule),
        proof,
    })
}

/// A number as somebody would write it down.
fn number(v: f64) -> String {
    let short = format!("{v:.6}");
    let short = short.trim_end_matches('0').trim_end_matches('.');
    if v == 0.0 {
        "0".to_string()
    } else if v.abs() >= 1e7 || v.abs() < 1e-4 {
        format!("{v:.4e}")
    } else if v.abs() >= 1.0 || short.len() < 8 {
        short.to_string()
    } else {
        format!("{v:.6}")
    }
}

fn unit(model: &Model, input: usize) -> String {
    let ty = model.params[input].ty;
    if ty.num == NumType::I64 || ty.dim.is_dimensionless() {
        String::new()
    } else {
        format!(" {}", ty.dim)
    }
}

/// "for every speed from 20 to 50 m/s and every whole n from 1 to 9"
fn sentence(model: &Model) -> String {
    let each = model.params.iter().enumerate().map(|(i, p)| {
        let whole = if p.ty.num == NumType::I64 {
            "whole "
        } else {
            ""
        };
        match &p.domain {
            Domain::Interval { lo, hi } => format!(
                "every {whole}{} from {} to {}{}",
                p.name,
                number(*lo),
                number(*hi),
                unit(model, i)
            ),
            Domain::Choices(values) => {
                let values: Vec<String> = values.iter().map(|v| number(*v)).collect();
                format!(
                    "every {} among {}{}",
                    p.name,
                    values.join(", "),
                    unit(model, i)
                )
            }
        }
    });
    let each: Vec<String> = each.collect();
    match each.split_last() {
        Some((last, [])) => format!("for {last}"),
        Some((last, rest)) => format!("for {} and {last}", rest.join(", ")),
        None => "without any input".to_string(),
    }
}

fn place(model: &Model, at: &[f64]) -> String {
    let each = model.params.iter().zip(at);
    let each: Vec<String> = each
        .map(|(p, v)| format!("{} = {}", p.name, number(*v)))
        .collect();
    each.join(", ")
}

/// The dimension of the left side, which is that of the right one, or the model would not compile.
fn measured(model: &Model, rule: usize) -> Option<String> {
    let ConstraintKind::Cmp { lhs, rhs, .. } = &model.constraints[rule].kind else {
        return None;
    };
    let of = |o: &Operand| match o {
        Operand::Param(i) => Some(model.params[*i as usize].ty.dim),
        Operand::Slot(i) => Some(model.slots[*i as usize].ty.dim),
        Operand::Node(i) => Some(model.instrs[*i as usize].ty.dim),
        Operand::Lit(_) => None,
    };
    let dim = of(lhs).or_else(|| of(rhs))?;
    Some(if dim.is_dimensionless() {
        "both sides are plain numbers".to_string()
    } else {
        format!("both sides are measured in {dim}")
    })
}

fn describe(model: &Model, seen: &[Seen]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "model  {}  {}", model.name, model.doc);
    for (rule, seen) in seen.iter().enumerate() {
        let name = &model.constraints[rule].name;
        let _ = writeln!(
            out,
            "\nrule   {name}\n  says      {}: {name}",
            sentence(model)
        );
        if let Some(units) = measured(model, rule) {
            let _ = writeln!(out, "  units     {units}");
        }
        verdict(&mut out, model, seen);
        nearness(&mut out, model, seen);
        for input in &seen.unused {
            let name = &model.params[*input].name;
            let _ = writeln!(out, "  LOOK AT   `{name}` makes no difference to this rule");
        }
        for end in &seen.beyond {
            let _ = writeln!(out, "  beyond    {}", border(model, end));
        }
        let endless = |b: &Beyond| b.broken_from.is_none() && b.holds_to == b.looked_to;
        if !seen.beyond.is_empty() && seen.beyond.iter().all(endless) {
            let _ = writeln!(
                out,
                "  LOOK AT   it stays true a hundred times beyond its range on every side. If the source gives a\n\
                 \x20           condition, this rule does not have it"
            );
        }
    }
    out.push_str(
        "\nnote   Whether this is the statement that was meant is for you to say. Compare the border and the\n       \
         closest place with your source: a slip mostly moves one of them.\n",
    );
    out
}

fn verdict(out: &mut String, model: &Model, seen: &Seen) {
    if seen.proof.everywhere() {
        let _ = writeln!(out, "  holds     for every input");
        return;
    }
    let percent = |v: f64| format!("{:.2}%", 100.0 * v);
    let _ = writeln!(
        out,
        "  holds     for {} of the inputs, and is broken for {}",
        percent(seen.proof.holds),
        percent(seen.proof.broken)
    );
    if let Some(part) = seen.proof.largest_broken() {
        let at: Vec<f64> = part
            .sides
            .iter()
            .map(|s| {
                let middle = s.range.midpoint();
                if s.whole { middle.round() } else { middle }
            })
            .collect();
        let _ = writeln!(out, "  BROKEN    for example at {}", place(model, &at));
    }
}

fn nearness(out: &mut String, model: &Model, seen: &Seen) {
    let Some(c) = &seen.closest else { return };
    let (l, r) = c.sides;
    let at = place(model, &c.place);
    let size = l.abs().max(r.abs());
    if !seen.proof.everywhere() {
        let _ = writeln!(
            out,
            "  worst     at {at}: {} against {}",
            number(l),
            number(r)
        );
    } else if c.at_most <= 1e-6 * c.farthest {
        let _ = writeln!(out, "  closest   the two sides meet at {at}");
    } else {
        let _ = writeln!(
            out,
            "  closest   at {at}: {} against {}",
            number(l),
            number(r)
        );
        // Only what is proven to be a distance is called one.
        if c.at_least > 0.0 {
            let part = c.at_least / size;
            let _ = writeln!(
                out,
                "            so there are always at least {} between them{}",
                number(c.at_least),
                if part > 0.05 {
                    format!(
                        ", {:.0}% of the larger. The bound may be weaker than what was meant",
                        100.0 * part
                    )
                } else {
                    String::new()
                }
            );
        }
    }
}

fn border(model: &Model, b: &Beyond) -> String {
    let name = &model.params[b.input].name;
    let side = if b.up { "above" } else { "below" };
    let Domain::Interval { lo, hi } = model.params[b.input].domain else {
        return String::new();
    };
    let end = number(if b.up { hi } else { lo });
    match b.broken_from {
        Some(broken) if (broken - b.holds_to).abs() <= 1e-3 * (hi - lo).max(1e-300) => {
            format!(
                "{name} {side} {end}: it stops being true at {}",
                number(broken)
            )
        }
        Some(broken) if b.holds_to == if b.up { hi } else { lo } => {
            format!("{name} {side} {end}: broken from {} on", number(broken))
        }
        Some(broken) => format!(
            "{name} {side} {end}: true to {}, broken from {} on",
            number(b.holds_to),
            number(broken)
        ),
        None if b.holds_to == b.looked_to => format!(
            "{name} {side} {end}: still true at {}, and nobody looked further",
            number(b.looked_to)
        ),
        None => format!(
            "{name} {side} {end}: true to {}, and open from there on",
            number(b.holds_to)
        ),
    }
}

fn json(loaded: &Loaded, seen: &[Seen]) -> Json {
    let model = &loaded.model;
    let name = |i: usize| Json::text(&model.params[i].name);
    let rules = seen.iter().enumerate().map(|(rule, seen)| {
        let closest = seen.closest.as_ref().map_or(Json::Null, |c| {
            let at = model.params.iter().zip(&c.place);
            Json::object(vec![
                ("at_least", Json::Num(c.at_least)),
                ("at_most", Json::Num(c.at_most)),
                ("farthest", Json::Num(c.farthest)),
                ("left", Json::Num(c.sides.0)),
                ("right", Json::Num(c.sides.1)),
                (
                    "at",
                    Json::Arr(
                        at.map(|(p, v)| Json::Arr(vec![Json::text(&p.name), Json::Num(*v)]))
                            .collect(),
                    ),
                ),
            ])
        });
        let beyond = seen.beyond.iter().map(|b| {
            Json::object(vec![
                ("input", name(b.input)),
                ("side", Json::text(if b.up { "above" } else { "below" })),
                ("holds_to", Json::Num(b.holds_to)),
                ("broken_from", b.broken_from.map_or(Json::Null, Json::Num)),
                ("looked_to", Json::Num(b.looked_to)),
            ])
        });
        Json::object(vec![
            ("rule", Json::text(&model.constraints[rule].name)),
            ("says", Json::text(sentence(model))),
            (
                "units",
                measured(model, rule).map_or(Json::Null, Json::text),
            ),
            ("everywhere", Json::Bool(seen.proof.everywhere())),
            ("holds", Json::Num(seen.proof.holds)),
            ("broken", Json::Num(seen.proof.broken)),
            ("closest", closest),
            (
                "without_effect",
                Json::Arr(seen.unused.iter().map(|i| name(*i)).collect()),
            ),
            ("beyond", Json::Arr(beyond.collect())),
        ])
    });
    Json::object(vec![
        ("schema", Json::text("aporia.statement/1")),
        ("model", Json::text(&model.name)),
        ("rules", Json::Arr(rules.collect())),
    ])
}
