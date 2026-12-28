//! A model that somebody named: read, compiled and verified, or refused with the reason.

use aporia_ir::Model;
use std::path::Path;

/// What the process exits with, and what the number is claiming.
///
/// `Clean` and `Suspicious` are both *successful* runs: the analysis happened and the report is on
/// stdout. They are separated because a CI job wants to fail on the second one. `Input` means APORIA
/// never got to look at a model — the file could not be read, or it did not compile, or the A-IR it
/// lowered to failed verification — and `Usage` means no analysis was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Clean,
    Suspicious,
    Usage,
    Input,
    /// The model's values come from a program, and the program stopped answering. The report was
    /// still written, because where a run broke is information, but the map is not a result: after
    /// this point every unanswered point is a non-answer, and the atlas is describing a broken pipe.
    Program,
    /// An archive file no longer matches the digest the manifest recorded for it. This is not a
    /// scientific failure — it means the bytes are not the ones that were written.
    Integrity,
    /// The archive is intact and re-executing it does not agree. Different status on purpose: this
    /// one says the arithmetic moved, which is a result about the build.
    Mismatch,
    /// The analysis succeeded and the archive could not be written. Kept separate from both because a
    /// caller who asked for the artefact and did not get it needs to know, and a report on stdout
    /// that looks complete must not talk them out of it.
    Archive,
    /// Two archives were compared and at least one field disagreed. Separate from `Suspicious`
    /// because it is not a claim about a model: a difference between two runs says nothing about
    /// whether either of them found a region worth trusting less.
    Differing,
    /// Two archives were compared and their comparable fields agreed, but a section could not be
    /// asked at all -- regions from different parameter spaces, for instance. Not `Clean`, because a
    /// comparison that was not completed has not found the pair to be the same.
    Incomplete,
    /// `aporia investigate`: the plan was printed and refused, or approval was unavailable.
    Refused,
    /// `aporia investigate`: the provider or the orchestrator could not finish the investigation.
    Provider,
    /// `aporia investigate`: the budget ran out before a delivery; the record is incomplete.
    Budget,
    /// `aporia investigate`: the record could not be written.
    Record,
}

impl Exit {
    #[must_use]
    pub fn code(self) -> i32 {
        match self {
            Self::Clean => 0,
            Self::Suspicious => 1,
            Self::Usage => 2,
            Self::Input => 3,
            Self::Program => 4,
            Self::Integrity => 5,
            Self::Mismatch => 6,
            Self::Archive => 7,
            Self::Differing => 8,
            Self::Incomplete => 9,
            Self::Refused => 10,
            Self::Provider => 11,
            Self::Budget => 12,
            Self::Record => 13,
        }
    }
}

/// A model that compiled and verified, with everything the input step learned on the way.
#[derive(Debug)]
pub struct Loaded {
    pub model: Model,
    /// The model's own name, as the author wrote it.
    pub name: String,
    /// The source text, kept because an archive stores it and a reader of the archive has to be able
    /// to see the file that produced the numbers, not only the A-IR it lowered to.
    pub text: String,
    /// Warnings from the front end and the verifier. Kept separate from errors because they did not
    /// stop the model from existing, and a run that hides them is a run whose numbers a reader cannot
    /// audit.
    pub notices: Vec<String>,
    /// What the two sides of each rule are counted in.
    pub rule_units: Vec<aporia_dsl::units::Unit>,
    /// Where in `text` each instruction comes from.
    pub places: Vec<aporia_dsl::span::Span>,
    /// The line of each rule in `text`.
    pub rule_places: Vec<aporia_dsl::span::Span>,
    /// The other models that the text uses, and where they came from. They are a part of `text`.
    pub used: Vec<String>,
}

/// Read a `.ap` file and lower it, refusing anything that does not survive both the checker and the
/// A-IR verifier.
pub fn load_model(path: &Path) -> Result<Loaded, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    compile_beside(path, text)
}

/// The same for a text that is not in the file, or not yet: `use "beam.ap"` looks in the folder of `path`.
///
/// # Errors
/// What the compiler has against it.
pub fn compile_beside(path: &Path, text: String) -> Result<Loaded, String> {
    compile_with(&path.display().to_string(), text, Some(folder(path)))
}

/// The folder that a file is in.
#[must_use]
pub fn folder(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Lower the text of a model that came from `path`, or from somewhere else that has a name.
pub fn compile_model(path: &str, text: String) -> Result<Loaded, String> {
    compile_with(path, text, None)
}

/// A text as the compiler sees it, with what it uses behind it and everything that is wrong with it.
#[derive(Debug)]
pub struct Read {
    pub source: aporia_dsl::span::Source,
    pub compiled: aporia_dsl::lower::Compiled,
    pub used: Vec<String>,
}

/// Compile a text and keep what is wrong with it, for an editor.
///
/// # Errors
/// When a file that it uses cannot be read.
pub fn read(path: &str, text: String, beside: Option<&Path>) -> Result<Read, String> {
    let (text, used) = crate::uses::gather(path, text, beside)?;
    let named = Path::new(path)
        .file_name()
        .map_or_else(|| "model.ap".to_string(), |n| n.display().to_string());
    let source = aporia_dsl::span::Source::new(&named, text);
    let compiled = aporia_dsl::lower::compile(&named, source.text());
    Ok(Read {
        source,
        compiled,
        used,
    })
}

/// `beside` is the folder in which `use "beam.ap"` may look.
fn compile_with(path: &str, text: String, beside: Option<&Path>) -> Result<Loaded, String> {
    let Read {
        source,
        compiled,
        used,
    } = read(path, text, beside)?;
    let text_for_archive = source.text().to_string();
    if compiled.diagnostics.has_errors() {
        return Err(format!(
            "{path} did not compile:\n{}",
            compiled.diagnostics.render_all(&source)
        ));
    }
    // Anything short of an error still gets shown: a warning is the front end saying it had to make a
    // judgement, and a report whose reader cannot see that judgement is not inspectable.
    let mut notices: Vec<String> = Vec::new();
    if !compiled.diagnostics.is_empty() {
        notices.push(compiled.diagnostics.render_all(&source));
    }
    let rule_units = compiled.rule_units.clone();
    let places = compiled.places.clone();
    let rule_places = compiled.rule_places.clone();
    let model = compiled
        .into_model()
        .ok_or_else(|| format!("{path} produced no model"))?;
    let report = aporia_ir::verify(&model);
    if !report.is_ok() {
        return Err(format!(
            "{path} lowered to A-IR that does not verify:\n{}",
            report
                .errors
                .iter()
                .map(|e| format!("  {e}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    Ok(Loaded {
        text: text_for_archive,
        name: model.name.clone(),
        model,
        notices,
        rule_units,
        places,
        rule_places,
        used,
    })
}

/// Whether points can be drawn from the domain of a model.
///
/// # Errors
/// What stands against it: a range without an end, or assumptions that no point meets.
pub fn can_be_sampled(model: &Model) -> Result<(), String> {
    if let Some(input) = model.endless() {
        return Err(format!(
            "the range of `{}` has no end, and a map is made of samples, which cannot be drawn from it. \
             `aporia prove` can be about such a range; for `run` write how far you want to look",
            input.name
        ));
    }
    if met_somewhere(model) {
        Ok(())
    } else {
        Err(nobody_meets(model))
    }
}

/// What to say when no input was found that a model is about.
pub fn nobody_meets(model: &Model) -> String {
    let all: Vec<&str> = model.assumptions.iter().map(|a| a.name.as_str()).collect();
    format!(
        "no input was found that meets what is assumed: {}. A rule about nothing is always true, so \
         there is nothing to look at",
        all.join(", ")
    )
}

/// Whether some input meets the assumptions: the corners and the middle of the domain, and then points at random.
#[must_use]
pub fn met_somewhere(model: &Model) -> bool {
    use aporia_ir::{Domain, NumType};
    if model.assumptions.is_empty() {
        return true;
    }
    let mut rng = aporia_numerics::Rng::seeded(274);
    let n = model.params.len();
    let corners = 3usize.pow(n.min(8) as u32);
    (0..corners + 200_000).any(|i| {
        let one = |(at, p): (usize, &aporia_ir::Param)| {
            let share = if i < corners {
                (i / 3usize.pow(at.min(8) as u32) % 3) as f64 / 2.0
            } else {
                rng.next_f64()
            };
            let v = match &p.domain {
                // Where a range has no end, numbers of every size are tried.
                Domain::Interval { lo, hi } => match (lo.is_finite(), hi.is_finite()) {
                    (true, true) => lo + (hi - lo) * share,
                    (true, false) => lo + (share * 40.0).exp_m1(),
                    (false, true) => hi - (share * 40.0).exp_m1(),
                    _ => ((share - 0.5) * 80.0).sinh(),
                },
                Domain::Choices(all) => {
                    all[((share * all.len() as f64) as usize).min(all.len() - 1)]
                }
            };
            if p.ty.num == NumType::I64 {
                v.round()
            } else {
                v
            }
        };
        let x: Vec<f64> = model.params.iter().enumerate().map(one).collect();
        aporia_runtime::meets(model, &x)
    })
}
