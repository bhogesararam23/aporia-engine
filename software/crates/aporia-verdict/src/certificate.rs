//! `aporia prove --certificate FILE`: the proof in a form that somebody else's program can check.
//!
//! The file holds the text of the model, the cuts of its domain, and for each box the claim and what was
//! hard to find: a polynomial as a square times something, a sum of squares, the closed form of a
//! state, the stretches that separate the solutions of an equation. It holds nothing that a reader has
//! to believe. `software/checker/aporia_check.py` shows every claim again from the text, in another
//! language and with arithmetic of its own.

use crate::model::Loaded;
use aporia_proof::{Help, Method, Node, Part, Proof, Reading, Written};
use aporia_store::Json;

fn whole(v: usize) -> Json {
    Json::count(v as u64)
}

fn polynomial(p: &Written) -> Json {
    let term = |(factor, monomial): &(String, Vec<(usize, u32)>)| {
        let powers = monomial
            .iter()
            .map(|(v, n)| Json::Arr(vec![whole(*v), Json::count((*n).into())]));
        Json::Arr(vec![Json::text(factor), Json::Arr(powers.collect())])
    };
    Json::Arr(p.iter().map(term).collect())
}

/// The entries that say how to see the claim. A reader may ignore them and look for itself.
fn help(help: &Help, into: &mut Vec<(&'static str, Json)>) {
    if help.squares.is_empty() && help.sums.is_empty() {
        return;
    }
    let variables = help
        .variables
        .iter()
        .map(|(name, of)| Json::Arr(vec![Json::text(*name), polynomial(of)]));
    into.push(("variables", Json::Arr(variables.collect())));
    let squares = help.squares.iter().map(|(square, rest)| {
        Json::object(vec![
            ("square", polynomial(square)),
            ("rest", polynomial(rest)),
        ])
    });
    into.push(("squares", Json::Arr(squares.collect())));
    let sums = help.sums.iter().map(|(form, variables, summands)| {
        let terms = summands.iter().map(|s| {
            Json::object(vec![
                ("weight", polynomial(&s.weight)),
                ("basis", Json::Arr(s.basis.iter().map(polynomial).collect())),
                (
                    "matrix",
                    Json::Arr(s.matrix.iter().map(Json::text).collect()),
                ),
            ])
        });
        Json::object(vec![
            ("form", polynomial(form)),
            (
                "variables",
                Json::Arr(variables.iter().map(|v| whole(*v)).collect()),
            ),
            ("terms", Json::Arr(terms.collect())),
        ])
    });
    into.push(("sums", Json::Arr(sums.collect())));
}

fn leaf(part: &Part) -> Json {
    let mut out = vec![("holds", part.verdict.map_or(Json::Null, Json::Bool))];
    if let Some(by) = part.by {
        out.push((
            "by",
            Json::text(match by {
                Method::Intervals => "bounds",
                Method::MeanValue | Method::Flow => "slopes",
                Method::Solutions => "stretches",
                Method::Krawczyk => "boxes",
                _ => "formula",
            }),
        ));
    }
    if !part.stretches.is_empty() {
        let stretch = |(end, apart): &(f64, bool)| {
            let kind = if *apart { "apart" } else { "slope" };
            Json::Arr(vec![Json::Num(*end), Json::text(kind)])
        };
        let all = part.stretches.iter().map(stretch).collect();
        out.push(("stretches", Json::Arr(all)));
    }
    if part.by == Some(Method::Krawczyk) {
        let side = |(lo, hi): &(f64, f64)| Json::Arr(vec![Json::Num(*lo), Json::Num(*hi)]);
        let one = |b: &Vec<(f64, f64)>| Json::Arr(b.iter().map(side).collect());
        out.push(("boxes", Json::Arr(part.boxes.iter().map(one).collect())));
    }
    help(&part.help, &mut out);
    Json::object(out)
}

/// A place in the tree with everything under it. The deepest ones come last, so they are made first.
fn tree(proof: &Proof) -> Vec<Json> {
    let mut made: Vec<Option<Json>> = vec![None; proof.tree.len()];
    for (at, node) in proof.tree.iter().enumerate().rev() {
        made[at] = Some(match node {
            Node::Part(part) => proof.parts.get(*part).map_or(Json::Null, leaf),
            Node::Cut { input, at, halves } => {
                let halves = halves.iter().map(|h| made[*h].take().unwrap_or(Json::Null));
                Json::object(vec![
                    ("parts", Json::Arr(halves.collect())),
                    ("cut", Json::Arr(vec![whole(*input), Json::Num(*at)])),
                ])
            }
        });
    }
    made.truncate(proof.starts);
    made.into_iter().flatten().collect()
}

/// The certificate of the proofs about the real numbers among these, in the order of the rules.
pub fn write(loaded: &Loaded, proofs: &[Proof]) -> String {
    let exact = proofs.iter().filter(|p| p.reading == Reading::Exact);
    let rules = exact.enumerate().map(|(rule, proof)| {
        let mut entry = vec![("rule", whole(rule)), ("name", Json::text(&proof.rule))];
        match &proof.induction {
            Some(all) => {
                let states = all
                    .states
                    .iter()
                    .map(|(name, form)| Json::Arr(vec![Json::text(name), polynomial(form)]));
                let induction = Json::object(vec![
                    ("input", whole(all.input)),
                    ("from", Json::Num(all.from)),
                    ("rounds", whole(all.rounds)),
                    ("states", Json::Arr(states.collect())),
                ]);
                entry.push(("induction", induction));
            }
            None => entry.push(("starts", Json::Arr(tree(proof)))),
        }
        Json::object(entry)
    });
    let certificate = Json::object(vec![
        ("schema", Json::text("aporia.certificate/1")),
        ("reading", Json::text("real")),
        ("model", Json::text(&loaded.text)),
        ("rules", Json::Arr(rules.collect())),
    ]);
    let mut text = certificate.to_compact();
    text.push('\n');
    text
}
