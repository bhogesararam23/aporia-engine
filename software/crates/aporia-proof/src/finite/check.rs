//! Whether a proof in the LRAT format refutes the clauses. Nothing here comes from the solver.
//!
//! Each line is a clause that follows from earlier ones, with their numbers. Suppose it false; then each of the
//! clauses named, in order, has one literal left that can be true, and the last has none. Only this rule (reverse
//! unit propagation) is taken: no deletion lines, and no resolution asymmetric tautology steps, which our solver
//! does not make. The last line is the empty clause.

use super::Problem;
use std::collections::HashMap;

/// # Errors
/// The first line that does not follow, and why.
pub fn check(problem: &Problem, proof: &str) -> Result<(), String> {
    let mut clauses: HashMap<u64, Vec<i32>> = problem
        .clauses
        .iter()
        .enumerate()
        .map(|(at, c)| (at as u64 + 1, c.clone()))
        .collect();
    let mut last = problem.clauses.len() as u64;
    let mut refuted = false;
    for (number, line) in proof.lines().enumerate() {
        let wrong = |why: &str| format!("line {}: {why}", number + 1);
        if line.trim().is_empty() {
            continue;
        }
        if refuted {
            return Err(wrong("something follows the empty clause"));
        }
        let (id, literals, hints) =
            read(line, problem.variables).ok_or_else(|| wrong("not a step"))?;
        if id <= last {
            return Err(wrong("the numbers do not go up"));
        }
        follows(&literals, &hints, &clauses).map_err(wrong)?;
        refuted = literals.is_empty();
        clauses.insert(id, literals);
        last = id;
    }
    if refuted {
        Ok(())
    } else {
        Err("the proof does not end in the empty clause".to_string())
    }
}

/// `number literal … 0 hint … 0`.
fn read(line: &str, variables: u32) -> Option<(u64, Vec<i32>, Vec<u64>)> {
    let mut words = line.split_ascii_whitespace();
    let id = words.next()?.parse().ok()?;
    let mut literals = Vec::new();
    loop {
        let literal: i32 = words.next()?.parse().ok()?;
        if literal == 0 {
            break;
        }
        if literal.unsigned_abs() > variables {
            return None;
        }
        literals.push(literal);
    }
    let mut hints = Vec::new();
    loop {
        let hint: u64 = words.next()?.parse().ok()?;
        if hint == 0 {
            break;
        }
        hints.push(hint);
    }
    words.next().is_none().then_some((id, literals, hints))
}

fn follows(
    literals: &[i32],
    hints: &[u64],
    clauses: &HashMap<u64, Vec<i32>>,
) -> Result<(), &'static str> {
    if hints.iter().any(|h| !clauses.contains_key(h)) {
        return Err("it names a clause that is not there");
    }
    // The literals that are true: the opposites of the clause's.
    let mut held: std::collections::HashSet<i32> = literals.iter().map(|l| -l).collect();
    for hint in hints {
        let mut open = None;
        for &literal in &clauses[hint] {
            if held.contains(&literal) {
                return Err("a clause that it names is already true");
            }
            if !held.contains(&-literal) {
                if open.is_some_and(|other| other != literal) {
                    return Err("a clause that it names leaves two literals open");
                }
                open = Some(literal);
            }
        }
        match open {
            Some(literal) => {
                held.insert(literal);
            }
            None => return Ok(()),
        }
    }
    Err("the clauses that it names do not contradict it")
}
