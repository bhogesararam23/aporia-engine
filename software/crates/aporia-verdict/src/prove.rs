//! `aporia prove`: does a rule hold for every input, and not only for those that were tried?
//!
//! The proof itself is `aporia-proof`'s; this file reads the words and says the result, for a person
//! and for a program. A rule is judged in the two readings of the model, because they can differ and a
//! reader who is told only one of them would not know.

use crate::explain::{about, explain, proven_on};
use crate::model::{Exit, Loaded, compile_model, load_model, met_somewhere, nobody_meets};
use crate::refuse::unknown_flag;
use crate::{certificate, lean};
use aporia_ir::Model;
use aporia_proof::{
    By, Hypothesis, Interval, LIBRARY_ULPS, Limits, Method, Part, Proof, Reading, applies,
    hypothesis, largest_rounding_error, prove,
};
use aporia_store::Json;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::path::Path;

const FLAGS: &str = "--reading --boxes --certificate --lean --json";

/// Boxes looked at for the bound of the rounding errors.
const ERROR_BOXES: usize = 200;

/// More stretches of one input than this are counted instead of listed.
const MOST_BANDS: usize = 9;

struct Args {
    path: String,
    readings: Vec<Reading>,
    limits: Limits,
    certificate: Option<String>,
    lean: Option<String>,
    json: bool,
}

fn parse(flags: &[String]) -> Result<Args, String> {
    let mut args = Args {
        path: String::new(),
        readings: vec![Reading::Exact, Reading::Computed],
        limits: Limits::default(),
        certificate: None,
        lean: None,
        json: false,
    };
    let mut rest = flags.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--json" => args.json = true,
            "--reading" => {
                args.readings = match rest.next().map(String::as_str) {
                    Some("real") => vec![Reading::Exact],
                    Some("binary64") => vec![Reading::Computed],
                    Some("both") => vec![Reading::Exact, Reading::Computed],
                    _ => return Err("--reading needs `real`, `binary64` or `both`".to_string()),
                };
            }
            "--boxes" => {
                let value = rest.next().and_then(|v| v.parse::<usize>().ok());
                args.limits.boxes = value
                    .filter(|n| *n > 0)
                    .ok_or("--boxes needs a positive number")?;
            }
            "--certificate" => {
                let file = rest.next().filter(|f| !f.starts_with('-'));
                args.certificate = Some(
                    file.ok_or("--certificate needs the name of a new file")?
                        .clone(),
                );
            }
            "--lean" => {
                let file = rest.next().filter(|f| !f.starts_with('-'));
                args.lean = Some(file.ok_or("--lean needs the name of a new file")?.clone());
            }
            "-" if args.path.is_empty() => args.path = "-".to_string(),
            other if other.starts_with('-') => return Err(unknown_flag(other, FLAGS)),
            other if args.path.is_empty() => args.path = other.to_string(),
            _ => return Err("prove takes one model file".to_string()),
        }
    }
    if args.path.is_empty() {
        return Err("prove needs a model file, e.g. aporia prove model.ap".to_string());
    }
    if !args.readings.contains(&Reading::Exact) {
        for (asked, what) in [
            (args.certificate.is_some(), "a certificate"),
            (args.lean.is_some(), "a text in Lean"),
        ] {
            if asked {
                return Err(format!(
                    "{what} is about the real numbers, so --reading binary64 has none"
                ));
            }
        }
    }
    Ok(args)
}

/// The command. Returns what the process should exit with.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let args = match parse(flags) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "aporia: {message}\nusage: see `aporia help`");
            return Exit::Usage;
        }
    };
    let loaded = if args.path == "-" {
        let mut text = String::new();
        match std::io::stdin().read_to_string(&mut text) {
            Ok(_) => compile_model("standard input", text),
            Err(e) => Err(format!("cannot read standard input: {e}")),
        }
    } else {
        load_model(Path::new(&args.path))
    };
    let loaded = match loaded {
        Ok(loaded) => loaded,
        Err(message) => {
            let _ = writeln!(err, "aporia: {message}");
            return Exit::Input;
        }
    };
    let answer = match answer(&loaded, &args.readings, args.limits) {
        Ok(answer) => answer,
        Err(message) => {
            let _ = writeln!(err, "aporia: {message}");
            return Exit::Input;
        }
    };
    if let Some(file) = &args.certificate
        && let Err(message) = save(file, &answer.certificate(&loaded))
    {
        let _ = writeln!(err, "aporia: {message}");
        return Exit::Input;
    }
    if let Some(file) = &args.lean {
        let saved =
            lean::write(&loaded, &answer.proofs).and_then(|w| save(file, &w.text).map(|()| w));
        match saved {
            Ok(w) => {
                let _ = writeln!(
                    err,
                    "{file}: {} in Lean, with {} for its checker to confirm",
                    counted(w.rules, "rule"),
                    counted(w.theorems, "theorem")
                );
            }
            Err(message) => {
                let _ = writeln!(err, "aporia: {message}");
                return Exit::Input;
            }
        }
    }
    let text = if args.json {
        answer.json(&loaded).to_pretty()
    } else {
        for notice in &loaded.notices {
            let _ = writeln!(out, "{notice}");
        }
        answer.words(&loaded)
    };
    let _ = write!(out, "{text}");
    verdict(&answer.proofs)
}

/// What was found out about the rules of a model.
#[derive(Clone, Debug)]
pub struct Answer {
    /// One for each rule and each reading.
    pub proofs: Vec<Proof>,
    /// How far rounding can move the two sides apart, where the reading is that of the machine.
    pub errors: Vec<Option<f64>>,
    /// For a rule that holds for some inputs and not for others: exactly when, about the real numbers.
    pub hypotheses: Vec<Option<Hypothesis>>,
}

impl Answer {
    #[must_use]
    pub fn words(&self, loaded: &Loaded) -> String {
        describe(loaded, self)
    }

    #[must_use]
    pub fn json(&self, loaded: &Loaded) -> Json {
        json(loaded, self)
    }

    #[must_use]
    pub fn certificate(&self, loaded: &Loaded) -> String {
        certificate::write(loaded, &self.proofs)
    }

    /// The statements in Lean, with theorems where its checker can confirm them.
    ///
    /// # Errors
    /// When the model says something that has no counterpart there.
    pub fn lean(&self, loaded: &Loaded) -> Result<String, String> {
        lean::write(loaded, &self.proofs).map(|w| w.text)
    }
}

/// Decide every rule of a model.
///
/// # Errors
/// When there is nothing to decide, and why.
pub fn answer(loaded: &Loaded, wanted: &[Reading], limits: Limits) -> Result<Answer, String> {
    let model = &loaded.model;
    if model.constraints.is_empty() {
        return Err("the model declares no `require`, so there is nothing to prove".to_string());
    }
    if !met_somewhere(model) {
        return Err(nobody_meets(model));
    }
    let (mut proofs, mut errors, mut hypotheses) = (Vec::new(), Vec::new(), Vec::new());
    for rule in 0..model.constraints.len() {
        // The number of solutions is only asked about in the real numbers.
        let readings = if applies(model, rule, Reading::Computed) {
            wanted
        } else {
            &[Reading::Exact]
        };
        for reading in readings {
            let proof = prove(model, rule, *reading, limits)?;
            hypotheses.push(border(model, rule, &proof));
            proofs.push(proof);
            // The bound is about both readings, so it stands with the one that needs it.
            errors.push(match reading {
                Reading::Exact => None,
                Reading::Computed => largest_rounding_error(model, rule, ERROR_BOXES)
                    .ok()
                    .flatten(),
            });
        }
    }
    Ok(Answer {
        proofs,
        errors,
        hypotheses,
    })
}

/// When the rule is false for some input, and the reading is that of mathematics: exactly when it holds.
pub(crate) fn border(model: &Model, rule: usize, proof: &Proof) -> Option<Hypothesis> {
    let some_false = proof.broken > 0.0 || proof.counterexample.is_some();
    (proof.reading == Reading::Exact && some_false)
        .then(|| hypothesis(model, rule))
        .flatten()
}

fn counted(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// Write a new file. One that is there may be somebody's proof of something else.
fn save(file: &str, text: &str) -> Result<(), String> {
    let mut to =
        std::fs::File::create_new(file).map_err(|e| format!("{file} was not written: {e}"))?;
    to.write_all(text.as_bytes())
        .map_err(|e| format!("{file} was not written: {e}"))
}

/// `Clean` only when every rule is proven everywhere in every reading that was asked for.
fn verdict(proofs: &[Proof]) -> Exit {
    let mut parts = proofs.iter().flat_map(|p| &p.parts);
    if proofs.iter().all(Proof::everywhere) {
        Exit::Clean
    } else if parts.any(|p| p.verdict == Some(false))
        || proofs.iter().any(|p| p.counterexample.is_some())
    {
        Exit::Suspicious
    } else {
        Exit::Incomplete
    }
}

fn describe(loaded: &Loaded, found: &Answer) -> String {
    let (proofs, errors) = (&found.proofs, &found.errors);
    let (model, used) = (&loaded.model, &loaded.used);
    let mut out = String::new();
    let _ = writeln!(out, "model  {}  {}", model.name, model.doc);
    if !used.is_empty() {
        let _ = writeln!(out, "uses   {}", used.join(", "));
    }
    if !model.assumptions.is_empty() {
        let all: Vec<&str> = model.assumptions.iter().map(|a| a.name.as_str()).collect();
        let _ = writeln!(out, "given  {}", all.join(", "));
    }
    let mut rule = "";
    for ((proof, error), when) in proofs.iter().zip(errors).zip(&found.hypotheses) {
        if proof.rule != rule {
            let _ = writeln!(out, "\nrule   {}", proof.rule);
            rule = &proof.rule;
        }
        one(&mut out, model, proof);
        if let Some(when) = when {
            let _ = writeln!(out, "  {:<23} exactly when  {}", "", when.text);
        }
        if let Some(error) = error {
            let line = if *error > 0.0 {
                format!("rounding moves left minus right by at most {error:.1e}")
            } else {
                "nothing is rounded".to_string()
            };
            let _ = writeln!(out, "  {:<23} {line}", "");
        }
    }
    // About one rule. One that is false comes first, and the others wait until it is proven.
    let is_false = |p: &&Proof| p.broken > 0.0 || p.counterexample.is_some();
    let first = proofs.iter().find(is_false);
    if let Some(proof) = first.or_else(|| proofs.iter().find(|p| !p.everywhere()))
        && let Some(said) = explain(loaded, proof)
    {
        let _ = writeln!(out, "\nwhy    {}{}", about(proof, proofs), said.because);
        let _ = writeln!(out, "next   {}", said.next);
    }
    if proofs.iter().any(|p| p.assumed_library) {
        let _ = writeln!(
            out,
            "\nassumed  that this machine's exp, sin and the like are right to {LIBRARY_ULPS} units in \
             the last place\n         and in their sign. IEEE 754 does not promise that; `aporia doctor` measures it."
        );
    }
    out.push_str(
        "\nnote   Proven means for every input, and not for samples. No proof assistant has checked it; `--lean` \
         writes\n       it for one. Whether the rule is the right one is another question: `aporia examine`.\n",
    );
    out
}

fn reading_name(reading: Reading) -> &'static str {
    match reading {
        Reading::Exact => "in the real numbers",
        Reading::Computed => "as binary64 calculates",
    }
}

fn one(out: &mut String, model: &Model, proof: &Proof) {
    let whole = |wanted| proof.parts.iter().all(|p| p.verdict == wanted);
    // Nothing, something or everything: a share that is rounded cannot tell them apart.
    let some = |wanted| proof.parts.iter().any(|p| p.verdict == wanted);
    let percent = |part: f64, wanted| match (some(wanted), whole(wanted)) {
        (_, true) => "100%".to_string(),
        (false, _) => "0%".to_string(),
        _ => share(part),
    };
    let summary = if whole(Some(true)) {
        if model.assumptions.is_empty() {
            "PROVEN for every input".to_string()
        } else {
            "PROVEN for every input that meets what is given".to_string()
        }
    } else if model.endless().is_some() && !whole(Some(false)) {
        // Half of the numbers from zero on is no share that means anything.
        let parts = [
            (proof.holds, "proven for a part"),
            (proof.broken, "broken for a part"),
            (proof.undecided, "undecided for a part"),
        ];
        let parts = parts.iter().filter(|p| p.0 > 0.0).map(|p| p.1);
        parts.collect::<Vec<_>>().join(", ")
    } else if whole(Some(false)) {
        "BROKEN for every input".to_string()
    } else {
        format!(
            "proven for {}, broken for {}, undecided for {}",
            percent(proof.holds, Some(true)),
            percent(proof.broken, Some(false)),
            percent(proof.undecided, None)
        ) + &if proof.outside > 0.0 {
            format!(
                " (what is given is false for {} of these)",
                share(proof.outside)
            )
        } else {
            String::new()
        }
    };
    let _ = writeln!(out, "  {:<23} {summary}", reading_name(proof.reading));
    let continuous = matches!(&model.params[..], [only]
        if matches!(only.domain, aporia_ir::Domain::Interval { .. }));
    if continuous {
        bands(out, &model.params[0].name, proof);
    } else if let Some(part) = proof.largest_broken() {
        let _ = writeln!(out, "  {:<23} broken     {}", "", region(model, part));
    }
    if let Some(all) = &proof.induction {
        let _ = writeln!(
            out,
            "  {:<23} and for every whole number {} from {} on, by mathematical induction",
            "", model.params[all.input].name, all.from
        );
    }
    let named: Vec<&str> = proof
        .methods
        .iter()
        .filter(|m| **m > Method::MeanValue && **m != Method::Induction)
        .map(|m| m.name())
        .collect();
    if !named.is_empty() {
        let simple = [Method::Intervals, Method::MeanValue];
        let also = if simple.iter().any(|m| proof.methods.contains(m)) {
            "also "
        } else {
            ""
        };
        let _ = writeln!(out, "  {:<23} {also}by {}", "", named.join(", "));
    }
    for reason in &proof.reasons {
        let _ = writeln!(out, "  {:<23} not followed: {reason}", "");
    }
}

/// A share of the domain. What is not everything is never printed as 100%, nor something as 0%.
fn share(v: f64) -> String {
    let percent = v * 100.0;
    if percent < 0.0001 {
        "less than 0.0001%".to_string()
    } else if percent > 99.9999 {
        "more than 99.9999%".to_string()
    } else {
        let text = format!("{percent:.4}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        format!("{text}%")
    }
}

fn bands(out: &mut String, input: &str, proof: &Proof) {
    let bands = proof.bands();
    if bands.len() < 2 {
        return;
    }
    for (range, verdict) in bands.iter().take(MOST_BANDS) {
        let word = match verdict {
            Some(true) => "holds",
            Some(false) => "broken",
            None => "undecided",
        };
        let _ = writeln!(out, "  {:<23} {word:<10} {input} in {}", "", span(*range));
    }
    if bands.len() > MOST_BANDS {
        let _ = writeln!(
            out,
            "  {:<23} and {} more stretches",
            "",
            bands.len() - MOST_BANDS
        );
    }
}

pub(crate) fn span(range: Interval) -> String {
    if range.is_point() {
        format!("{{{}}}", range.lo)
    } else {
        // Three hundred digits say less than an exponent.
        let end = |v: f64| {
            if v.is_finite() && v != 0.0 && !(1e-7..1e16).contains(&v.abs()) {
                format!("{v:e}")
            } else {
                v.to_string()
            }
        };
        let below = if range.lo.is_finite() { "[" } else { "(" };
        let above = if range.hi.is_finite() { "]" } else { ")" };
        format!("{below}{}, {}{above}", end(range.lo), end(range.hi))
    }
}

fn region(model: &Model, part: &Part) -> String {
    let sides = model.params.iter().zip(&part.sides);
    sides
        .map(|(input, side)| format!("{} in {}", input.name, span(side.range)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Why a rule is not proven, and the range on which it is, for a program.
fn help(loaded: &Loaded, proof: &Proof) -> [Json; 2] {
    let said = explain(loaded, proof).map_or(Json::Null, |said| {
        let line = said.place.and_then(|p| loaded.text.get(..p.start as usize));
        let line = line.map(|t| t.matches('\n').count() as u64 + 1);
        Json::object(vec![
            ("kind", Json::text(said.kind)),
            ("because", Json::text(&said.because)),
            ("next", Json::text(&said.next)),
            ("line", line.map_or(Json::Null, Json::count)),
        ])
    });
    let on = proven_on(loaded, proof).filter(|_| !proof.everywhere());
    let on = on.map_or(Json::Null, |(input, range)| {
        Json::object(vec![
            ("input", Json::text(&input)),
            ("lo", Json::Num(range.lo)),
            ("hi", Json::Num(range.hi)),
        ])
    });
    [said, on]
}

fn exactly(when: Option<&Hypothesis>) -> Json {
    when.map_or(Json::Null, |when| {
        let shown_by = match when.by {
            By::Solving => "solving",
            By::EveryValue => "every value",
        };
        Json::object(vec![
            ("condition", Json::text(&when.text)),
            ("shown_by", Json::text(shown_by)),
        ])
    })
}

/// The same for a program. `everywhere` is the claim; the shares are for a picture of it.
fn json(loaded: &Loaded, found: &Answer) -> Json {
    let model = &loaded.model;
    let all = found
        .proofs
        .iter()
        .zip(&found.errors)
        .zip(&found.hypotheses);
    let rules = all.map(|((proof, error), when)| {
        let broken = proof.largest_broken().map_or(Json::Null, |part| {
            let sides = model.params.iter().zip(&part.sides);
            Json::Arr(
                sides
                    .map(|(input, side)| {
                        Json::object(vec![
                            ("input", Json::text(&input.name)),
                            ("lo", Json::Num(side.range.lo)),
                            ("hi", Json::Num(side.range.hi)),
                        ])
                    })
                    .collect(),
            )
        });
        let [said, on] = help(loaded, proof);
        let point = proof.counterexample.as_ref().map_or(Json::Null, |point| {
            let all = model.params.iter().zip(point);
            Json::object(all.map(|(p, v)| (p.name.as_str(), Json::Num(*v))).collect())
        });
        let reasons = proof.reasons.iter().map(|r| Json::text(*r)).collect();
        Json::object(vec![
            ("rule", Json::text(&proof.rule)),
            (
                "reading",
                Json::text(match proof.reading {
                    Reading::Exact => "real",
                    Reading::Computed => "binary64",
                }),
            ),
            ("everywhere", Json::Bool(proof.everywhere())),
            ("holds", Json::Num(proof.holds)),
            ("broken", Json::Num(proof.broken)),
            ("undecided", Json::Num(proof.undecided)),
            ("assumption_false", Json::Num(proof.outside)),
            ("broken_region", broken),
            ("boxes", Json::count(proof.judged as u64)),
            (
                "largest_rounding_error",
                error.map_or(Json::Null, Json::Num),
            ),
            (
                "assumes_library_accuracy",
                Json::Bool(proof.assumed_library),
            ),
            (
                "for_every_whole_number",
                proof.induction.as_ref().map_or(Json::Null, |all| {
                    Json::object(vec![
                        ("input", Json::text(&model.params[all.input].name)),
                        ("from", Json::Num(all.from)),
                    ])
                }),
            ),
            (
                "methods",
                Json::Arr(proof.methods.iter().map(|m| Json::text(m.name())).collect()),
            ),
            ("not_followed", Json::Arr(reasons)),
            ("counterexample", point),
            ("explanation", said),
            ("proven_on", on),
            ("holds_exactly_when", exactly(when.as_ref())),
        ])
    });
    Json::object(vec![
        ("schema", Json::text("aporia.proof/1")),
        ("model", Json::text(&model.name)),
        (
            "notices",
            Json::Arr(loaded.notices.iter().map(Json::text).collect()),
        ),
        (
            "given",
            Json::Arr(
                model
                    .assumptions
                    .iter()
                    .map(|a| Json::text(&a.name))
                    .collect(),
            ),
        ),
        ("method", Json::text("interval branch and bound")),
        ("rules", Json::Arr(rules.collect())),
    ])
}
