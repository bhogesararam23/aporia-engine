//! `aporia antiderivative <formula> --of <integrand> --from A --to B` (#250).

use aporia_store::Json;
use aporia_verdict::antiderivative::{Checked, Verdict, check};
use aporia_verdict::model::Exit;
use aporia_verdict::refuse::unknown_flag;
use std::fmt::Write as _;
use std::io::Write;

const FLAGS: &str = "--of --from --to --variable --json";

struct Options {
    formula: String,
    integrand: String,
    variable: String,
    from: f64,
    to: f64,
    json: bool,
}

fn options(args: &[String]) -> Result<Options, String> {
    let (mut formula, mut integrand, mut from, mut to) = (None, None, None, None);
    let mut variable = "x".to_string();
    let mut json = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or_else(|| format!("{word} needs a value"));
        let end = |text: &str| {
            text.parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("{word} needs a number"))
        };
        match word.as_str() {
            "--of" => integrand = Some(value()?.clone()),
            "--from" => from = Some(end(value()?)?),
            "--to" => to = Some(end(value()?)?),
            "--variable" => variable.clone_from(value()?),
            "--json" => json = true,
            flag if flag.starts_with("--") => return Err(unknown_flag(flag, FLAGS)),
            _ if formula.is_none() => formula = Some(word.clone()),
            _ => return Err("one formula at a time: put it in quotes".to_string()),
        }
    }
    Ok(Options {
        formula: formula.ok_or("a formula is needed, such as \"atan(x)\"")?,
        integrand: integrand.ok_or("--of says what it is to be an antiderivative of")?,
        variable,
        from: from.ok_or("--from says where the range begins")?,
        to: to.ok_or("--to says where the range ends")?,
        json,
    })
}

/// An end of a part of the range, as finely as ends are found: to a hundred millionth of its width.
fn about(v: f64, width: f64) -> String {
    let places = (-(width * 1e-8).log10().floor()).clamp(0.0, 17.0) as usize;
    let text = format!("{v:.places$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    if text == "-0" { "0" } else { text }.to_string()
}

fn listed(ranges: &[(f64, f64)], width: f64) -> String {
    let parts: Vec<String> = ranges
        .iter()
        .map(|&(a, b)| format!("from {} to {}", about(a, width), about(b, width)))
        .collect();
    parts.join(" and ")
}

fn words(o: &Options, checked: &Checked) -> String {
    let found = &checked.found;
    let (f, g, x) = (&o.formula, &o.integrand, &o.variable);
    let over = format!("for {x} from {} to {}", o.from, o.to);
    let mut out = String::new();
    match checked.verdict {
        Verdict::Right => {
            let _ = writeln!(
                out,
                "right: {f} is an antiderivative of {g} {over}\n  proven: it is defined over the whole range, and \
                 its derivative is the integrand"
            );
        }
        Verdict::Wrong => {
            let _ = writeln!(out, "wrong: {f} is not an antiderivative of {g} {over}");
            let width = o.to - o.from;
            for &(a, b) in &found.breaks {
                if b - a <= width * 1e-6 {
                    let _ = writeln!(
                        out,
                        "  it breaks near {x} = {}: it is not shown to be defined there, and may jump",
                        about(f64::midpoint(a, b), width)
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "  it is not shown to be defined {}",
                        listed(&[(a, b)], width)
                    );
                }
            }
            if !found.differs.is_empty() {
                let _ = writeln!(
                    out,
                    "  its derivative is {}, which is not the integrand {}",
                    found.derivative,
                    listed(&found.differs, width)
                );
            }
            if !found.right.is_empty() && found.differs.is_empty() {
                let constants = if found.right.len() > 1 {
                    ", with a constant that may differ from one part to the next"
                } else {
                    ""
                };
                let _ = writeln!(out, "  right {}{constants}", listed(&found.right, width));
            } else if !found.right.is_empty() {
                let _ = writeln!(out, "  no difference found {}", listed(&found.right, width));
            }
        }
        Verdict::NotShown => {
            let _ = writeln!(
                out,
                "not shown either way: {f} as an antiderivative of {g} {over}\n  no break and no difference was \
                 found, and the derivative is not proven to be the integrand. The derivative is\n  {}",
                found.derivative
            );
        }
    }
    out
}

fn json(o: &Options, checked: &Checked) -> Json {
    let found = &checked.found;
    let ranges = |all: &[(f64, f64)]| {
        Json::Arr(
            all.iter()
                .map(|&(a, b)| Json::Arr(vec![Json::Num(a), Json::Num(b)]))
                .collect(),
        )
    };
    let verdict = match checked.verdict {
        Verdict::Right => "right",
        Verdict::Wrong => "wrong",
        Verdict::NotShown => "not shown",
    };
    Json::object(vec![
        ("schema", Json::text("aporia.antiderivative/1")),
        ("formula", Json::text(&o.formula)),
        ("integrand", Json::text(&o.integrand)),
        ("variable", Json::text(&o.variable)),
        ("verdict", Json::text(verdict)),
        ("derivative", Json::text(&found.derivative)),
        ("breaks", ranges(&found.breaks)),
        ("differs", ranges(&found.differs)),
        ("right", ranges(&found.right)),
    ])
}

/// `aporia antiderivative`.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let mut fail = |message: String, code: Exit| {
        let _ = writeln!(err, "aporia: {message}");
        code
    };
    let o = match options(args) {
        Ok(options) => options,
        Err(message) => return fail(message, Exit::Usage),
    };
    let checked = match check(&o.formula, &o.integrand, &o.variable, o.from, o.to) {
        Ok(checked) => checked,
        Err(message) => return fail(message, Exit::Input),
    };
    let text = if o.json {
        json(&o, &checked).to_pretty()
    } else {
        words(&o, &checked)
    };
    let _ = write!(out, "{text}");
    match checked.verdict {
        Verdict::Right => Exit::Clean,
        Verdict::Wrong => Exit::Suspicious,
        Verdict::NotShown => Exit::Incomplete,
    }
}
