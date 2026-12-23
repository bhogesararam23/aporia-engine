//! Whether a finding's numbers appear in the evidence it cites.
//!
//! A finding must cite evidence ids, and the host checks that those ids exist. That does not make the
//! finding's *words* follow from the evidence: a real model (#87, #129) wrote "a constant error of -0.5
//! per step" under four real citations, and -0.5 appears in none of them. This module finds the
//! quantities a finding states that none of its cited evidence contains.
//!
//! It is deliberately modest and deliberately a **flag, not a refusal**. A derived number ("twice as
//! many", a sum) is legitimate, and a refusal would teach a model to drop its citations rather than to
//! be careful. So the finding is recorded, the quantities that were not found are recorded with it and
//! shown in the report, and the model is told once. Only quantities that carry information are
//! considered: a number with a decimal point or exponent, a signed number, or one of three or more digits.
//! A lone small integer ("2 files") is too common to mean anything.

/// A number as it was written, and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub text: String,
    pub value: f64,
}

/// Every number in `text`, in order: an optional sign, digits, an optional fraction, an optional
/// exponent. A sign counts only when it does not follow a letter or digit (`x-1` is a subtraction,
/// ` -1` is a negative number).
#[must_use]
pub fn numbers(text: &str) -> Vec<Quantity> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        let signed = matches!(chars[i], '-' | '+')
            && chars.get(i + 1).is_some_and(char::is_ascii_digit)
            && (i == 0 || !chars[i - 1].is_alphanumeric());
        let digit_at = if signed { i + 1 } else { i };
        if !chars.get(digit_at).is_some_and(char::is_ascii_digit) {
            i += 1;
            continue;
        }
        // A digit run that is the tail of a word (`I5`, `x2`, `sha256`) is part of that word.
        if !signed && i > 0 && (chars[i - 1].is_alphabetic() || chars[i - 1] == '_') {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            continue;
        }
        let mut end = digit_at;
        while chars.get(end).is_some_and(char::is_ascii_digit) {
            end += 1;
        }
        // Thousands separators (`1,000`) belong to the number: a comma followed by exactly three digits.
        while chars.get(end) == Some(&',')
            && (1..=3).all(|k| chars.get(end + k).is_some_and(char::is_ascii_digit))
            && !chars.get(end + 4).is_some_and(char::is_ascii_digit)
        {
            end += 4;
        }
        if chars.get(end) == Some(&'.') && chars.get(end + 1).is_some_and(char::is_ascii_digit) {
            end += 1;
            while chars.get(end).is_some_and(char::is_ascii_digit) {
                end += 1;
            }
        }
        if matches!(chars.get(end), Some('e' | 'E')) {
            let mut e = end + 1;
            if matches!(chars.get(e), Some('+' | '-')) {
                e += 1;
            }
            if chars.get(e).is_some_and(char::is_ascii_digit) {
                while chars.get(e).is_some_and(char::is_ascii_digit) {
                    e += 1;
                }
                end = e;
            }
        }
        let token: String = chars[start..end].iter().collect();
        if let Ok(value) = token.replace(',', "").parse::<f64>() {
            out.push(Quantity { text: token, value });
        }
        i = end.max(start + 1);
    }
    out
}

/// Whether a quantity says something: it has a fraction or exponent, a sign, or three or more digits.
#[must_use]
pub fn is_significant(quantity: &Quantity) -> bool {
    let text = quantity.text.trim_start_matches(['-', '+']);
    quantity.text.starts_with(['-', '+'])
        || text.contains(['.', 'e', 'E'])
        || text.chars().filter(char::is_ascii_digit).count() >= 3
}

fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs())
}

/// Whether `quantity` is `value` written with fewer decimals: `-0.4998` and `-0.5` are both readings of
/// `-0.4998372395833333`. A competent model (#87, run 22) rounded, was told the number was nowhere in its
/// evidence, and recorded the same finding five times trying to satisfy the host. Only a number written
/// with a decimal point can be a rounding, the sign must agree, and nothing rounds to zero here: "the error
/// is 0.0" is not a reading of 0.0104.
fn rounds_to(value: f64, quantity: &Quantity) -> bool {
    let Some((_, decimals)) = quantity.text.split_once('.') else {
        return false;
    };
    if quantity.value == 0.0
        || value.is_sign_negative() != quantity.value.is_sign_negative()
        || !decimals.chars().all(|c| c.is_ascii_digit())
    {
        return false;
    }
    let half = 0.5 * 10f64.powi(-i32::try_from(decimals.len()).unwrap_or(i32::MAX));
    (value - quantity.value).abs() <= half * (1.0 + 1e-9)
}

/// The significant quantities in `finding` that appear in none of `evidence` (nor in `context`, such as
/// the objective, where a person may have stated a number). Each is reported once, as written.
#[must_use]
pub fn unsupported(finding: &str, evidence: &[&str], context: &[&str]) -> Vec<String> {
    let known: Vec<f64> = evidence
        .iter()
        .chain(context)
        .flat_map(|text| numbers(text))
        .map(|quantity| quantity.value)
        .collect();
    let mut out: Vec<String> = Vec::new();
    for quantity in numbers(finding).into_iter().filter(is_significant) {
        let grounded = known
            .iter()
            .any(|value| same(*value, quantity.value) || rounds_to(*value, &quantity));
        if !grounded && !out.contains(&quantity.text) {
            out.push(quantity.text);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(found: &[Quantity]) -> Vec<&str> {
        found.iter().map(|q| q.text.as_str()).collect()
    }

    #[test]
    fn numbers_are_found_with_their_signs_fractions_and_exponents() {
        let found =
            numbers("error -0.5 per step, 12.5%, 3e-9 and +7, 1,000 of x-1 or y2 and sha256");
        // `1,000` is one number; the `1` at the end is what is left of `x-1` (a subtraction, so no sign).
        assert_eq!(
            texts(&found),
            vec!["-0.5", "12.5", "3e-9", "+7", "1,000", "1"]
        );
        assert_eq!(found[4].value, 1000.0);
        // A digit run on the end of a word (`y2`, `sha256`) is part of the word.
        assert!(!texts(&found).contains(&"2"));
        assert!(!texts(&found).contains(&"256"));
    }

    #[test]
    fn only_quantities_that_say_something_are_significant() {
        let significant = |text: &str| numbers(text).first().is_some_and(is_significant);
        assert!(significant("0.5"));
        assert!(significant("-3"));
        assert!(significant("1e9"));
        assert!(significant("1166 bytes"));
        assert!(!significant("2 files"));
        assert!(!significant("line 33"));
    }

    #[test]
    fn a_quantity_in_the_cited_evidence_is_supported_however_it_is_written() {
        let evidence = ["the estimate is 0.50000 and n = 8", "error 1.0e-3"];
        assert!(unsupported("the estimate is 0.5", &evidence, &[]).is_empty());
        assert!(unsupported("the error is 0.001", &evidence, &[]).is_empty());
        // The objective may state a number the person gave.
        assert!(unsupported("limit 250", &[], &["keep it under 250"]).is_empty());
    }

    #[test]
    fn a_quantity_that_is_in_no_evidence_is_reported_once_as_written() {
        let found = unsupported(
            "a constant error of -0.5 per step, still -0.5, and 12.25 elsewhere, 2 files",
            &["the rule adds a closing segment", "lines 1 to 33"],
            &[],
        );
        assert_eq!(found, vec!["-0.5", "12.25"]);
    }

    #[test]
    fn a_rounded_reading_of_the_evidence_is_not_an_invention() {
        // Run 22's own finding, and the output it cites.
        let evidence =
            [r#""n": 33, "error": -0.4998372395833333, "observed_order": 0.9990231195050472"#];
        assert!(
            unsupported(
                "the error is approximately -0.4998 at n = 33, very close to -0.5",
                &evidence,
                &[]
            )
            .is_empty()
        );
        // Not a licence: a different digit, the other sign, a rounding to nothing, and an integer are not.
        for (claim, flagged) in [
            ("the error is -0.4988", "-0.4988"),
            ("the error is -0.6", "-0.6"),
            ("the error is +0.5", "+0.5"),
            ("the error is -0.0", "-0.0"),
            ("it took 100 steps", "100"),
        ] {
            assert_eq!(unsupported(claim, &evidence, &[]), vec![flagged], "{claim}");
        }
        assert_eq!(
            unsupported("the error is 0.0", &["error 0.0104"], &[]),
            vec!["0.0"]
        );
    }

    #[test]
    fn the_sign_matters() {
        assert_eq!(
            unsupported("an error of -0.5", &["it is 0.5 too high"], &[]),
            vec!["-0.5"]
        );
    }

    #[test]
    fn text_with_no_quantities_has_nothing_unsupported() {
        assert!(unsupported("the loop closes back to the first sample", &[], &[]).is_empty());
        assert!(unsupported("", &["0.5"], &[]).is_empty());
    }
}
