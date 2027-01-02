//! `aporia antiderivative`: whether a closed form is right, and on which range (#250).

use aporia_proof::antiderivative::{Examined, examine};
use aporia_proof::{Limits, Reading, prove};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Defined over the whole range, and the derivative is proven to be the integrand.
    Right,
    /// It breaks inside the range, or its derivative is something else somewhere.
    Wrong,
    /// Nothing is wrong with it that was found, and it is not proven.
    NotShown,
}

#[derive(Clone, Debug)]
pub struct Checked {
    pub verdict: Verdict,
    pub found: Examined,
}

fn compiled(
    variable: &str,
    lo: f64,
    hi: f64,
    rules: &[String],
) -> Result<aporia_ir::Model, String> {
    let mut text = format!("model candidate \"\" {{\n  input {variable} in [{lo:?}, {hi:?}]\n");
    // Two constants are folded away, and a model has to observe something.
    let _ = writeln!(text, "  let observed_input = {variable}");
    for rule in rules {
        text.push_str("  require ");
        text.push_str(rule);
        text.push('\n');
    }
    text.push_str("}\n");
    let out = aporia_dsl::lower::compile("check.ap", &text);
    if out.diagnostics.has_errors() {
        return Err(format!(
            "the formulas are not something the language reads:\n{}",
            out.diagnostics
                .render_all(&aporia_dsl::span::Source::new("check.ap", &text))
        ));
    }
    Ok(out.model)
}

/// Whether the derivative by `variable` of `formula` is `integrand` over `[lo, hi]`.
///
/// # Errors
/// When the formulas do not read, or hold something that cannot be differentiated.
pub fn check(
    formula: &str,
    integrand: &str,
    variable: &str,
    lo: f64,
    hi: f64,
) -> Result<Checked, String> {
    // A line break would let a formula say more than a formula.
    if [formula, integrand, variable]
        .iter()
        .any(|t| t.contains(['\n', ';', '{', '}']))
    {
        return Err("one formula at a time".to_string());
    }
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return Err("the range needs two ends, the smaller first".to_string());
    }
    let model = compiled(variable, lo, hi, &[format!("({formula}) >= ({integrand})")])?;
    let found = examine(&model)?;
    let verdict = if found.refuted(lo, hi) {
        Verdict::Wrong
    } else if found.breaks.is_empty() && identical(&found.derivative, integrand, variable, lo, hi)?
    {
        Verdict::Right
    } else {
        Verdict::NotShown
    };
    Ok(Checked { verdict, found })
}

/// Whether the prover shows the two to be the same number everywhere.
fn identical(a: &str, b: &str, variable: &str, lo: f64, hi: f64) -> Result<bool, String> {
    let rules = [format!("({a}) - ({b}) <= 0"), format!("({a}) - ({b}) >= 0")];
    let model = compiled(variable, lo, hi, &rules)?;
    for rule in 0..model.constraints.len() {
        if !prove(&model, rule, Reading::Exact, Limits::default())?.everywhere() {
            return Ok(false);
        }
    }
    Ok(true)
}
