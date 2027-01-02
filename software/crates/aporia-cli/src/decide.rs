//! `aporia decide <model.ap>`: finite problems, decided completely (#248).

use aporia_proof::finite::{Answer, Problem, check, decide, encode};
use aporia_store::Json;
use aporia_verdict::model::{Exit, load_model};
use aporia_verdict::refuse::unknown_flag;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

const FLAGS: &str = "--cnf --proof --check --json";

#[derive(Default)]
struct Options {
    model: String,
    cnf: Option<String>,
    proof: Option<String>,
    check: Option<String>,
    json: bool,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || {
            words
                .next()
                .cloned()
                .ok_or_else(|| format!("{word} needs a file"))
        };
        match word.as_str() {
            "--cnf" => o.cnf = Some(value()?),
            "--proof" => o.proof = Some(value()?),
            "--check" => o.check = Some(value()?),
            "--json" => o.json = true,
            flag if flag.starts_with("--") => return Err(unknown_flag(flag, FLAGS)),
            _ if o.model.is_empty() => o.model.clone_from(word),
            _ => return Err("one model at a time".to_string()),
        }
    }
    if o.model.is_empty() {
        return Err("a model is needed, such as examples/finite/ramsey-3-3-on-6.ap".to_string());
    }
    Ok(o)
}

fn written(file: Option<&String>, text: &str) -> Result<(), String> {
    match file {
        Some(file) => std::fs::write(file, text).map_err(|e| format!("cannot write {file}: {e}")),
        None => Ok(()),
    }
}

fn words(names: &[&str], problem: &Problem, answer: &Answer) -> String {
    let mut out = String::new();
    match answer {
        Answer::Found(values) => {
            let _ = writeln!(
                out,
                "found: every rule holds at these values, which were put back into the model"
            );
            for (name, value) in names.iter().zip(values) {
                let _ = writeln!(out, "  {name} = {value}");
            }
        }
        Answer::Nothing(proof) => {
            let _ = writeln!(
                out,
                "none: there are no values of the {} inputs at which every rule holds\n  proven: {} clauses, refuted \
                 in {} steps that a checker which shares nothing with the solver accepts",
                names.len(),
                problem.clauses.len(),
                proof.lines().count()
            );
        }
    }
    out
}

fn json(names: &[&str], problem: &Problem, answer: &Answer) -> Json {
    let (word, values, steps) = match answer {
        Answer::Found(values) => {
            let values = names
                .iter()
                .zip(values)
                .map(|(name, &v)| (*name, Json::Num(v)))
                .collect();
            ("found", Json::object(values), Json::Null)
        }
        Answer::Nothing(proof) => ("none", Json::Null, Json::Num(proof.lines().count() as f64)),
    };
    Json::object(vec![
        ("schema", Json::text("aporia.decision/1")),
        ("answer", Json::text(word)),
        ("values", values),
        ("variables", Json::Num(f64::from(problem.variables))),
        ("clauses", Json::Num(problem.clauses.len() as f64)),
        ("proof_steps", steps),
    ])
}

fn run(o: &Options) -> Result<(String, Exit), (String, Exit)> {
    let input = |m: String| (m, Exit::Input);
    let loaded = load_model(Path::new(&o.model)).map_err(input)?;
    if let Some(file) = &o.check {
        let proof =
            std::fs::read_to_string(file).map_err(|e| input(format!("cannot read {file}: {e}")))?;
        let problem = encode(&loaded.model).map_err(input)?;
        written(o.cnf.as_ref(), &problem.dimacs()).map_err(input)?;
        return Ok(match check(&problem, &proof) {
            Ok(()) => (
                "accepted: the proof refutes the clauses of the model: there are no values at which every rule \
                 holds\n"
                    .to_string(),
                Exit::Clean,
            ),
            Err(why) => (format!("refused: {why}\n"), Exit::Suspicious),
        });
    }
    // The clauses are written before they are solved, so that another solver can have them when ours gives up.
    if o.cnf.is_some() {
        let problem = encode(&loaded.model).map_err(input)?;
        written(o.cnf.as_ref(), &problem.dimacs()).map_err(input)?;
    }
    let (problem, answer) = decide(&loaded.model).map_err(|m| (m, Exit::Incomplete))?;
    if let Answer::Nothing(proof) = &answer {
        written(o.proof.as_ref(), proof).map_err(input)?;
    }
    let names: Vec<&str> = loaded
        .model
        .params
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    let text = if o.json {
        json(&names, &problem, &answer).to_pretty()
    } else {
        words(&names, &problem, &answer)
    };
    let code = match answer {
        Answer::Found(_) => Exit::Clean,
        Answer::Nothing(_) => Exit::Suspicious,
    };
    Ok((text, code))
}

/// `aporia decide`.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let o = match options(args) {
        Ok(o) => o,
        Err(message) => {
            let _ = writeln!(err, "aporia: {message}\nusage: see `aporia help`");
            return Exit::Usage;
        }
    };
    match run(&o) {
        Ok((text, code)) => {
            let _ = write!(out, "{text}");
            code
        }
        Err((message, code)) => {
            let _ = writeln!(err, "aporia: {message}");
            code
        }
    }
}
