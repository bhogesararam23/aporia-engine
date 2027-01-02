//! Exactly when a rule holds, as a theorem in both directions (#247).
//!
//! It is written where the rule and the condition are linear in the inputs, so that Lean's linear arithmetic can
//! check the one against the other. Lean trusts nothing of how the condition was found.

use super::formula::escaped;
use super::statement::{self, Needed};
use crate::model::Loaded;
use aporia_dsl::ast::{AstModel, DomainSyntax};
use aporia_proof::Proof;
use std::fmt::Write as _;

/// `x ⟨mem_lo1, mem_hi1⟩` for each input, or `None` where one is not a real number between two ends.
fn introductions(model: &AstModel, wanted: &Needed) -> Option<String> {
    let mut out = String::new();
    for (at, &i) in wanted.inputs.iter().enumerate() {
        let (input, whole) = statement::input(model, i);
        let DomainSyntax::Interval { lo, hi, .. } = &input.domain else {
            return None;
        };
        // A name that Lean keeps for itself would have to be written apart in the condition too.
        if whole || super::endless(lo) || super::endless(hi) || escaped(&input.name) != input.name {
            return None;
        }
        let number = at + 1;
        let _ = write!(out, " {} ⟨mem_lo{number}, mem_hi{number}⟩", input.name);
    }
    Some(out)
}

pub(super) fn theorem(
    loaded: &Loaded,
    model: &AstModel,
    wanted: &Needed,
    proof: &Proof,
    number: usize,
) -> Result<Option<String>, String> {
    let Some(atoms) =
        crate::prove::border(&loaded.model, proof.index, proof).and_then(|h| h.linear)
    else {
        return Ok(None);
    };
    let Some(mut names) = introductions(model, wanted) else {
        return Ok(None);
    };
    let mut claim = statement::quantified(model, wanted, |_| None)?;
    for (at, given) in wanted.given.iter().enumerate() {
        let _ = write!(claim, "({given}) → ");
        let _ = write!(names, " given{}", at + 1);
    }
    Ok(Some(format!(
        "theorem exactly{number} : {claim}({} ↔ {}) := by\n  intro{names}\n  \
         simp only [Rule{number}, abs_le, abs_lt, gt_iff_lt, ge_iff_le]\n  \
         try norm_num only at *\n  \
         constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num\n",
        statement::applied(model, wanted, number),
        atoms.join(" ∧ ")
    )))
}
