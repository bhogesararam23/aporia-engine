//! # The language and the prover for a page in a browser
//!
//! Compiled to WebAssembly this is all that the page needs, and it needs nothing itself: no file, no clock, no network.
//! A question is an object in JSON whose `ask` says what is wanted, and so is the answer. Places in a text are counted
//! in units of UTF-16, as JavaScript does.
//!
//! What is answered comes from `aporia-verdict`, which also answers on the command line and in an editor.

mod memory;

use aporia_ir::{Domain, Model, NumType};
use aporia_proof::{Limits, Proof, Reading};
use aporia_store::Json;
use aporia_verdict::editor::{self, Kind, Note};
use aporia_verdict::model::{Loaded, compile_model};
use aporia_verdict::{domains, examine, explain, fmt, prove};

/// More boxes than this for one rule are not drawn.
const MOST_PARTS: usize = 20_000;

/// Nor are more than this looked at, whatever is asked for.
const MOST_BOXES: usize = 1_000_000;

/// Answer one question.
#[must_use]
pub fn ask(question: &str) -> String {
    let answer = match Json::parse(question) {
        Ok(json) => answer(&json),
        Err(_) => Err("this is no question in JSON".to_string()),
    };
    let answer = answer.unwrap_or_else(|e| Json::object(vec![("error", Json::text(e))]));
    answer.to_compact()
}

fn answer(question: &Json) -> Result<Json, String> {
    let word = |key: &str| question.get(key).and_then(Json::as_str);
    let text = word("text").unwrap_or("").replace("\r\n", "\n");
    let units = Units::of(&text);
    let at = question.get("at").and_then(Json::as_u64);
    let at = units.byte(at.unwrap_or(0));
    Ok(match word("ask").unwrap_or("") {
        "colours" => {
            let all = editor::colours(&text).into_iter();
            let one = |(from, to, what)| {
                Json::Arr(vec![units.place(from), units.place(to), Json::text(what)])
            };
            Json::Arr(all.map(one).collect())
        }
        "messages" => notes(&editor::messages("model.ap", &text, None), &units),
        "hover" => {
            editor::hover("model.ap", &text, None, at).map_or(Json::Null, |(from, to, words)| {
                Json::object(vec![
                    ("from", units.place(from)),
                    ("to", units.place(to)),
                    ("words", Json::text(words)),
                ])
            })
        }
        "offers" => {
            let all = editor::offers(&text, at).into_iter().map(|o| {
                Json::object(vec![
                    ("word", Json::text(o.word)),
                    ("what", Json::text(o.what)),
                    ("form", Json::text(o.form)),
                    ("meaning", Json::text(o.meaning)),
                ])
            });
            Json::Arr(all.collect())
        }
        "format" => Json::text(fmt::formatted("model.ap", &text)?),
        "examine" => Json::text(examine::words(&compile_model("model.ap", text)?)?),
        "prove" => {
            let (loaded, found) = proven(question, &text)?;
            verdicts(&loaded, &found, &text, &units)
        }
        "certificate" => {
            let (loaded, found) = proven(question, &text)?;
            Json::text(found.certificate(&loaded))
        }
        "lean" => {
            let (loaded, found) = proven(question, &text)?;
            Json::text(found.lean(&loaded)?)
        }
        "laws" => {
            let all = domains::catalogue().1.into_iter().map(|law| {
                Json::object(vec![
                    ("id", Json::text(law.id)),
                    ("field", Json::text(law.field)),
                    ("name", Json::text(law.name)),
                    ("says", Json::text(law.says)),
                    ("text", Json::text(law.model)),
                ])
            });
            Json::Arr(all.collect())
        }
        "version" => Json::text(env!("CARGO_PKG_VERSION")),
        other => return Err(format!("nobody knows what `{other}` asks for")),
    })
}

fn proven(question: &Json, text: &str) -> Result<(Loaded, prove::Answer), String> {
    let boxes = question.get("boxes").and_then(Json::as_u64);
    let limits = Limits {
        boxes: boxes.map_or(Limits::default().boxes, |b| {
            usize::try_from(b)
                .unwrap_or(MOST_BOXES)
                .clamp(1, MOST_BOXES)
        }),
        ..Limits::default()
    };
    let loaded = compile_model("model.ap", text.to_string())?;
    let found = prove::answer(&loaded, &[Reading::Exact, Reading::Computed], limits)?;
    Ok((loaded, found))
}

fn notes(all: &[Note], units: &Units) -> Json {
    let one = |note: &Note| {
        let kind = match note.kind {
            Kind::Error => "error",
            Kind::Warning => "warning",
            Kind::Broken => "false",
            Kind::Open => "open",
            Kind::Proven => "proven",
        };
        Json::object(vec![
            ("from", units.place(note.from)),
            ("to", units.place(note.to)),
            ("kind", Json::text(kind)),
            ("text", Json::text(&note.text)),
        ])
    };
    Json::Arr(all.iter().map(one).collect())
}

/// Everything about the rules at once: in words, and in numbers for a picture.
fn verdicts(loaded: &Loaded, found: &prove::Answer, text: &str, units: &Units) -> Json {
    let rules = found
        .proofs
        .iter()
        .map(|proof| rule(loaded, proof, text, units));
    Json::object(vec![
        ("words", Json::text(found.words(loaded))),
        ("inputs", Json::Arr(inputs(&loaded.model))),
        ("rules", Json::Arr(rules.collect())),
    ])
}

fn inputs(model: &Model) -> Vec<Json> {
    let one = |p: &aporia_ir::Param| {
        let (lo, hi, choices) = match &p.domain {
            Domain::Interval { lo, hi } => (*lo, *hi, Json::Null),
            Domain::Choices(all) => {
                let least = all.iter().copied().fold(f64::INFINITY, f64::min);
                let most = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let all = all.iter().map(|v| Json::Num(*v)).collect();
                (least, most, Json::Arr(all))
            }
        };
        let whole = p.ty.num == NumType::I64;
        let unit = if whole {
            String::new()
        } else {
            aporia_dsl::units::Unit::scaled(p.ty.dim, p.to_si).suffix()
        };
        Json::object(vec![
            ("name", Json::text(&p.name)),
            ("lo", Json::Num(lo)),
            ("hi", Json::Num(hi)),
            ("unit", Json::text(unit.trim())),
            ("whole", Json::Bool(whole)),
            ("choices", choices),
        ])
    };
    model.params.iter().map(one).collect()
}

fn rule(loaded: &Loaded, proof: &Proof, text: &str, units: &Units) -> Json {
    let said = explain::explain(loaded, proof);
    let state = if proof.everywhere() {
        "proven"
    } else if proof.broken > 0.0 || proof.counterexample.is_some() {
        "false"
    } else {
        "open"
    };
    let mark = |v: Option<bool>| match v {
        Some(true) => 1.0,
        Some(false) => -1.0,
        None => 0.0,
    };
    let part = |p: &aporia_proof::Part| {
        let sides = p.sides.iter().flat_map(|s| [s.range.lo, s.range.hi]);
        Json::Arr(sides.chain([mark(p.verdict)]).map(Json::Num).collect())
    };
    let place = loaded.rule_places.get(proof.index);
    let place = place.filter(|p| (p.end as usize) <= text.len());
    let point = proof.counterexample.as_ref();
    Json::object(vec![
        ("rule", Json::text(&proof.rule)),
        ("index", Json::count(proof.index as u64)),
        (
            "from",
            place.map_or(Json::Null, |p| units.place(p.start as usize)),
        ),
        (
            "to",
            place.map_or(Json::Null, |p| units.place(p.end as usize)),
        ),
        (
            "reading",
            Json::text(match proof.reading {
                Reading::Exact => "real",
                Reading::Computed => "binary64",
            }),
        ),
        ("state", Json::text(state)),
        ("holds", Json::Num(proof.holds)),
        ("broken", Json::Num(proof.broken)),
        ("undecided", Json::Num(proof.undecided)),
        (
            "because",
            said.as_ref().map_or(Json::Null, |s| Json::text(&s.because)),
        ),
        (
            "next",
            said.as_ref().map_or(Json::Null, |s| Json::text(&s.next)),
        ),
        (
            "point",
            point.map_or(Json::Null, |p| {
                Json::Arr(p.iter().map(|v| Json::Num(*v)).collect())
            }),
        ),
        (
            "parts",
            Json::Arr(proof.parts.iter().take(MOST_PARTS).map(part).collect()),
        ),
    ])
}

/// Places in a text, in bytes and in units of UTF-16.
struct Units {
    /// For each character where it begins in both.
    all: Vec<(usize, usize)>,
}

impl Units {
    fn of(text: &str) -> Self {
        let mut all = Vec::with_capacity(text.len() + 1);
        let mut units = 0;
        for (at, ch) in text.char_indices() {
            all.push((at, units));
            units += ch.len_utf16();
        }
        all.push((text.len(), units));
        Self { all }
    }

    fn place(&self, byte: usize) -> Json {
        let at = self.all.partition_point(|(b, _)| *b < byte);
        let at = at.min(self.all.len() - 1);
        Json::count(self.all[at].1 as u64)
    }

    fn byte(&self, unit: u64) -> usize {
        let at = self.all.partition_point(|(_, u)| (*u as u64) < unit);
        self.all[at.min(self.all.len() - 1)].0
    }
}
