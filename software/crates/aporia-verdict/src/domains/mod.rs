//! `aporia domains`: laws with a proper name, as models whose rules are decided for every input.
//!
//! The catalogue is `software/domains`: one `.ap` file per law and an index that says what is known about it.
//! It is compiled in, so the command works wherever the program is. The benchmark corpus is something
//! else: its entries are frozen by experiments that were registered before they ran.

mod models;

use crate::model::{Exit, compile_model};
use crate::refuse::unknown_flag;
use aporia_proof::{Limits, Reading, applies, prove};
use aporia_store::Json;
use std::fmt::Write as _;
use std::io::Write;

const INDEX: &str = include_str!("../../../../domains/index.json");

/// Enough for a border in two dimensions to be known to about a hundredth of the domain.
const LIMITS: Limits = Limits {
    boxes: 4000,
    steps: 50_000_000,
};
/// Rounding in the sum of the shares, and in the number that was worked out by hand.
const ROUNDING: f64 = 1e-9;

/// One law of the catalogue.
#[derive(Clone, Debug, PartialEq)]
pub struct Law {
    pub id: String,
    pub field: String,
    pub name: String,
    pub says: String,
    /// The share of the domain where the rule holds, for the real numbers and for binary64.
    pub holds: [f64; 2],
    pub known_to: f64,
    pub why: String,
    pub note: Option<String>,
    pub model: &'static str,
}

/// The fields, in groups.
pub type Group = (String, Vec<String>);

/// The whole catalogue.
///
/// # Panics
/// When the compiled-in index is not what this program expects, which a test rules out.
#[must_use]
pub fn catalogue() -> (Vec<Group>, Vec<Law>) {
    let index = Json::parse(INDEX).expect("the index is JSON");
    let list = |json: &Json, key: &str| -> Vec<Json> {
        json.get(key)
            .and_then(Json::as_array)
            .unwrap_or(&[])
            .to_vec()
    };
    let text = |json: &Json, key: &str| -> String {
        let found = json.get(key).and_then(Json::as_str);
        found
            .unwrap_or_else(|| panic!("no `{key}` in {json:?}"))
            .to_string()
    };
    let groups = list(&index, "groups")
        .iter()
        .map(|group| {
            let fields = list(group, "fields");
            let fields = fields.iter().filter_map(|f| f.as_str().map(String::from));
            (text(group, "name"), fields.collect())
        })
        .collect();
    let laws = list(&index, "laws")
        .iter()
        .map(|law| {
            let number = |key: &str| law.get(key).and_then(Json::as_f64);
            let holds = number("holds").expect("every law says where it holds");
            let id = text(law, "id");
            Law {
                field: text(law, "field"),
                name: text(law, "name"),
                says: text(law, "says"),
                holds: [holds, number("binary64").unwrap_or(holds)],
                known_to: number("known_to").unwrap_or(ROUNDING),
                why: text(law, "why"),
                note: law.get("note").and_then(Json::as_str).map(String::from),
                // The list is generated from the index, and a test compares them.
                model: models::MODELS
                    .iter()
                    .find(|(known, _)| *known == id)
                    .map_or("", |(_, text)| *text),
                id,
            }
        })
        .collect();
    (groups, laws)
}

/// What a proof of a law came to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Found {
    /// The share that is proven to hold, and the share where that is possible, for each reading. With
    /// several rules it is the one that holds least.
    pub proven: [f64; 2],
    pub possible: [f64; 2],
    /// What was worked out by hand lies between the two, and a law without exception was proven to
    /// have none in the real numbers.
    pub agrees: bool,
}

/// Prove a law and compare it with what is known.
///
/// # Errors
/// When its model does not compile or cannot be followed.
pub fn check(law: &Law) -> Result<Found, String> {
    let loaded = compile_model(&format!("{}.ap", law.id), law.model.to_string())?;
    let (mut proven, mut possible) = ([1.0_f64; 2], [1.0_f64; 2]);
    let mut everywhere = true;
    for rule in 0..loaded.model.constraints.len() {
        for (at, reading) in [Reading::Exact, Reading::Computed].into_iter().enumerate() {
            // Where only the real numbers are asked about, their answer stands for both.
            let reading = if applies(&loaded.model, rule, reading) {
                reading
            } else {
                Reading::Exact
            };
            let proof = prove(&loaded.model, rule, reading, LIMITS)?;
            proven[at] = proven[at].min(proof.holds);
            possible[at] = possible[at].min(1.0 - proof.broken);
            everywhere &= at == 1 || proof.everywhere();
        }
    }
    #[allow(
        clippy::float_cmp,
        reason = "exactly one is what the index says of such a law"
    )]
    let without_exception = law.holds[0] == 1.0;
    let agrees = (0..2).all(|at| {
        proven[at] - law.known_to <= law.holds[at] && law.holds[at] <= possible[at] + law.known_to
    });
    Ok(Found {
        proven,
        possible,
        agrees: agrees && (everywhere || !without_exception),
    })
}

/// Everything whose field, name or id contains `word`, or all of it.
fn matching(laws: Vec<Law>, word: Option<&str>) -> Vec<Law> {
    let Some(word) = word.map(str::to_lowercase) else {
        return laws;
    };
    // An exact field or id means only that.
    let same = |law: &Law| law.id == word || law.field.to_lowercase() == word;
    if laws.iter().any(same) {
        return laws.into_iter().filter(same).collect();
    }
    laws.into_iter()
        .filter(|law| {
            let texts = [&law.id, &law.field, &law.name];
            texts.iter().any(|t| t.to_lowercase().contains(&word))
        })
        .collect()
}

/// The command. Returns what the process should exit with.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    if let Some(flag) = args.iter().find(|a| a.starts_with('-')) {
        let _ = writeln!(
            err,
            "aporia: {}\nusage: see `aporia help`",
            unknown_flag(flag, "")
        );
        return Exit::Usage;
    }
    let (action, rest) = match args.first().map(String::as_str) {
        Some(action @ ("list" | "show" | "prove")) => (action, &args[1..]),
        _ => ("list", args),
    };
    let word = (!rest.is_empty()).then(|| rest.join(" "));
    let (groups, laws) = catalogue();
    let chosen = matching(laws, word.as_deref());
    if chosen.is_empty() {
        let word = word.unwrap_or_default();
        let _ = writeln!(
            err,
            "aporia: no field and no law is called `{word}`; `aporia domains` lists them all"
        );
        return Exit::Input;
    }
    match action {
        "show" => show(&chosen, out, err),
        "prove" => prove_all(&chosen, out),
        _ => {
            let _ = write!(out, "{}", listing(&groups, &chosen));
            Exit::Clean
        }
    }
}

fn listing(groups: &[Group], chosen: &[Law]) -> String {
    let mut out = String::new();
    for (group, fields) in groups {
        let mut title = Some(group.to_uppercase());
        for field in fields {
            let laws: Vec<&Law> = chosen.iter().filter(|l| l.field == *field).collect();
            if laws.is_empty() {
                continue;
            }
            if let Some(title) = title.take() {
                let _ = writeln!(out, "{title}");
            }
            let _ = writeln!(out, "  {field}");
            for law in laws {
                let _ = writeln!(out, "    {:<32} {}", law.id, law.name);
            }
        }
    }
    let _ = writeln!(
        out,
        "\n{} laws. `aporia domains show NAME` prints one as a model, `aporia domains prove [NAME]` \
         decides them for every input.",
        chosen.len()
    );
    out
}

fn show(chosen: &[Law], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    if let [law] = chosen {
        let _ = write!(out, "{}", law.model);
        return Exit::Clean;
    }
    let names: Vec<&str> = chosen.iter().map(|l| l.id.as_str()).collect();
    let _ = writeln!(
        err,
        "aporia: that names {} laws, and one model is printed at a time: {}",
        names.len(),
        names.join(", ")
    );
    Exit::Usage
}

fn prove_all(chosen: &[Law], out: &mut dyn Write) -> Exit {
    let mut wrong = 0;
    let _ = writeln!(
        out,
        "{:<32} {:<25} {:<25} known",
        "", "real numbers", "binary64"
    );
    for law in chosen {
        let line = match check(law) {
            Ok(found) => {
                wrong += usize::from(!found.agrees);
                let between = |at: usize| between(found.proven[at], found.possible[at]);
                format!(
                    "{:<25} {:<25} {}  {}",
                    between(0),
                    between(1),
                    percent(law.holds[0]),
                    if found.agrees {
                        "agrees"
                    } else {
                        "DOES NOT AGREE"
                    }
                )
            }
            Err(message) => {
                wrong += 1;
                message
            }
        };
        let _ = writeln!(out, "{:<32} {line}", law.id);
    }
    let _ = writeln!(
        out,
        "\nThe shares of the inputs for which a law holds: what is proven, and to what is possible. \
         {} of {} agree\nwith what is known.",
        chosen.len() - wrong,
        chosen.len()
    );
    if wrong == 0 {
        Exit::Clean
    } else {
        Exit::Suspicious
    }
}

fn percent(share: f64) -> String {
    let text = format!("{:.3}", share * 100.0);
    format!("{}%", text.trim_end_matches('0').trim_end_matches('.'))
}

fn between(low: f64, high: f64) -> String {
    if low <= 0.0 && high >= 1.0 {
        return "undecided".to_string();
    }
    let (low, high) = (percent(low), percent(high));
    if low == high {
        low
    } else {
        format!("{low} to {high}")
    }
}
