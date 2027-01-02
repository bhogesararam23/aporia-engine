//! `aporia recognise <number>`: which constants a number is made of (#249).

use aporia_proof::recognise::{Constant, Found, recognise};
use aporia_store::Json;
use aporia_verdict::model::Exit;
use aporia_verdict::refuse::unknown_flag;
use std::fmt::Write as _;
use std::io::Write;

const FLAGS: &str = "--with --degree --together --confirm --json";

struct Options {
    number: String,
    constants: Vec<Constant>,
    degree: u32,
    together: usize,
    confirm: Option<String>,
    json: bool,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut number = None;
    let mut out = Options {
        number: String::new(),
        constants: Constant::ALL.to_vec(),
        degree: 2,
        together: 2,
        confirm: None,
        json: false,
    };
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or_else(|| format!("{word} needs a value"));
        let count = |text: &str, most: u32| {
            text.parse()
                .ok()
                .filter(|n| (1..=most).contains(n))
                .ok_or_else(|| format!("{word} needs a number from 1 to {most}"))
        };
        match word.as_str() {
            "--with" => out.constants = constants(value()?)?,
            "--degree" => out.degree = count(value()?, 4)?,
            "--together" => out.together = count(value()?, 3)? as usize,
            "--confirm" => out.confirm = Some(value()?.clone()),
            "--json" => out.json = true,
            // A number may begin with a minus sign.
            flag if flag.starts_with("--") => {
                return Err(unknown_flag(flag, FLAGS));
            }
            _ if number.is_none() => number = Some(word.clone()),
            _ => return Err("one number at a time".to_string()),
        }
    }
    out.number = number.ok_or("a number is needed, such as 1.6449340668482264365")?;
    Ok(out)
}

fn constants(list: &str) -> Result<Vec<Constant>, String> {
    let mut out = Vec::new();
    for name in list.split(',') {
        let constant = Constant::named(name).ok_or_else(|| {
            let all: Vec<&str> = Constant::ALL.iter().map(|c| c.name()).collect();
            format!("unknown constant `{name}`: there are {}", all.join(", "))
        })?;
        if !out.contains(&constant) {
            out.push(constant);
        }
    }
    Ok(out)
}

/// Whether `longer` begins as `number` does, but for the last place of `number`.
fn same_number(number: &str, longer: &str) -> bool {
    let Some(head) = number.get(..number.len() - 1) else {
        return false;
    };
    let last = |text: &str| text.as_bytes().get(number.len() - 1).copied();
    longer.len() > number.len()
        && longer.starts_with(head)
        && last(longer)
            .zip(last(number))
            .is_some_and(|(a, b)| a.abs_diff(b) <= 1)
}

/// What came of more digits: how many there are, and whether the same form holds to them.
type Confirmed = Option<(usize, bool)>;

fn words(options: &Options, found: Option<&Found>, confirmed: Confirmed) -> String {
    let Some(found) = found else {
        let names: Vec<&str> = options.constants.iter().map(|c| c.name()).collect();
        return format!(
            "nothing: no form with {} (each up to the power {}, {} at a time) leaves enough of the digits of {} \
             over to mean anything.\n",
            names.join(", "),
            options.degree,
            options.together,
            options.number
        );
    };
    let mut out = format!(
        "{} = {}\n  a conjecture: it agrees to all {} digits given. {:.1} of them are what the whole numbers in it \
         take,\n  {:.1} what choosing it among the {} forms tried takes, and {:.1} are left over.\n",
        options.number, found.text, found.digits, found.used, found.chosen, found.tried, found.left
    );
    match confirmed {
        Some((digits, true)) => {
            let _ = writeln!(out, "  the same form holds to {digits} digits.");
        }
        Some((digits, false)) => {
            let _ = writeln!(
                out,
                "  it does not hold to {digits} digits: it was a coincidence."
            );
        }
        None => {}
    }
    out
}

fn json(options: &Options, found: Option<&Found>, confirmed: Confirmed) -> Json {
    let number = |v: f64| Json::Num((v * 100.0).round() / 100.0);
    let of = |value: fn(&Found) -> f64| found.map_or(Json::Null, |f| number(value(f)));
    Json::object(vec![
        ("schema", Json::text("aporia.recognition/1")),
        ("number", Json::text(&options.number)),
        ("is", found.map_or(Json::Null, |f| Json::text(&f.text))),
        ("digits", of(|f| f.digits as f64)),
        ("digits_used", of(|f| f.used)),
        ("digits_chosen", of(|f| f.chosen)),
        ("digits_left", of(|f| f.left)),
        ("forms_tried", of(|f| f.tried as f64)),
        (
            "confirmed",
            confirmed.map_or(Json::Null, |(digits, holds)| {
                Json::object(vec![
                    ("digits", number(digits as f64)),
                    ("holds", Json::Bool(holds)),
                ])
            }),
        ),
    ])
}

fn answer(options: &Options, out: &mut dyn Write) -> Result<Exit, String> {
    let search =
        |number: &str| recognise(number, &options.constants, options.degree, options.together);
    let found = search(&options.number)?;
    let mut confirmed = None;
    if let (Some(longer), Some(found)) = (&options.confirm, &found) {
        if !same_number(&options.number, longer) {
            return Err(format!(
                "--confirm takes more digits of the same number, and {longer} does not begin as {} does",
                options.number
            ));
        }
        let again = search(longer)?;
        let digits = longer
            .trim_start_matches(['-', '0', '.'])
            .replace('.', "")
            .len();
        confirmed = Some((digits, again.is_some_and(|a| a.text == found.text)));
    }
    let text = if options.json {
        json(options, found.as_ref(), confirmed).to_pretty()
    } else {
        words(options, found.as_ref(), confirmed)
    };
    let _ = write!(out, "{text}");
    Ok(match (found, confirmed) {
        (None, _) => Exit::Incomplete,
        (_, Some((_, false))) => Exit::Suspicious,
        _ => Exit::Clean,
    })
}

/// `aporia recognise`.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let (result, code) = match options(args) {
        Ok(options) => (answer(&options, out), Exit::Input),
        Err(message) => (Err(message), Exit::Usage),
    };
    result.unwrap_or_else(|message| {
        let _ = writeln!(err, "aporia: {message}");
        code
    })
}
