//! The quantity check, run over the committed record of a real model (issue #129, run 6 of
//! `documentation/live-model.md`).
//!
//! The record's findings are re-checked against the evidence they cite, rebuilt from the journal the way
//! the engine and a resume build it. This is the check's test for **false alarms on real data**: the
//! model's "-0.5" is in the README it read (the demonstration's planted defect says the rule "adds a closing
//! segment of -0.5"), so a correct check flags nothing here. (An earlier version of this repository's
//! documentation said that number was invented; it was not, and this test is what showed it.) The same
//! finding with one digit changed must then be flagged.

use aporia_agent::grounding::unsupported;
use aporia_store::Json;
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn a_real_models_grounded_numbers_are_not_flagged_and_a_changed_one_is() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../documentation/evidence/live-model/qwen3-4b-run6");
    let journal = std::fs::read_to_string(dir.join("journal.jsonl")).expect("the committed record");
    let inspection =
        Json::parse(&std::fs::read_to_string(dir.join("inspection.json")).expect("inspection"))
            .expect("json");

    // The evidence the engine held: facts by id, and each result's full text by its invocation id.
    let mut text: BTreeMap<String, String> = BTreeMap::new();
    for fact in inspection
        .get("facts")
        .and_then(Json::as_array)
        .expect("facts")
    {
        let field = |name: &str| fact.get(name).and_then(Json::as_str).unwrap_or_default();
        text.insert(
            field("id").to_string(),
            format!("{} {}: {}", field("id"), field("path"), field("detail")),
        );
    }
    let mut findings: Vec<(String, Vec<String>)> = Vec::new();
    for line in journal.lines() {
        let event = Json::parse(line).expect("event");
        let kind = event.get("kind").and_then(Json::as_str).unwrap_or_default();
        let payload = event.get("payload").expect("payload");
        match kind {
            "tool.completed" => {
                if let (Some(id), Some(body)) = (
                    payload.get("invocation").and_then(Json::as_str),
                    payload.get("text").and_then(Json::as_str),
                ) {
                    text.insert(id.to_string(), body.to_string());
                }
            }
            "finding.recorded" => {
                let words = payload
                    .get("text")
                    .and_then(Json::as_str)
                    .expect("text")
                    .to_string();
                let cited = payload
                    .get("evidence")
                    .and_then(Json::as_array)
                    .expect("evidence")
                    .iter()
                    .filter_map(|id| id.as_str().map(str::to_string))
                    .collect();
                findings.push((words, cited));
            }
            _ => {}
        }
    }
    assert_eq!(findings.len(), 2, "the record holds two findings");
    let objective = "find out why the integration estimate is wrong, fix it, and check the fix";
    let flagged = |index: usize| {
        let (words, cited) = &findings[index];
        let evidence: Vec<&str> = cited
            .iter()
            .map(|id| {
                text.get(id)
                    .unwrap_or_else(|| panic!("no text for {id}"))
                    .as_str()
            })
            .collect();
        unsupported(words, &evidence, &[objective])
    };
    assert!(
        flagged(0).is_empty(),
        "the -0.5 is in the README the model read: {:?}",
        flagged(0)
    );
    assert!(flagged(1).is_empty(), "{:?}", flagged(1));
    // The same finding with one digit changed is a number the evidence does not contain.
    let (words, cited) = &findings[0];
    let evidence: Vec<&str> = cited.iter().map(|id| text[id].as_str()).collect();
    let changed = words.replace("-0.5", "-0.7");
    assert_ne!(&changed, words, "the finding states -0.5");
    assert_eq!(unsupported(&changed, &evidence, &[objective]), vec!["-0.7"]);
}
