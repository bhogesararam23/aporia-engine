//! The approval prompt: what a person is shown before they decide what may run.
//!
//! The plan is the model's words, so every field of it is printed as one line with nothing hidden: a title
//! that could add a line could add a `scope:` line of its own.

use crate::terminal::line;
use aporia_agent::scope::Decision;
use aporia_store::Json;
use std::io::Write;

/// The scope a plan asks for, in the words a person approves: the programs, whether it edits, the
/// network it asks for (shown only when asked for, so what a person reads is unchanged for a plan that
/// does not), and what a program will inherit.
fn render_scope(
    out: &mut dyn Write,
    scope: &aporia_agent::json::Fields,
    child_environment: Option<&aporia_agent::json::Fields>,
) {
    let programs = aporia_agent::json::string_array(scope, "allow_exec").unwrap_or_default();
    let write = aporia_agent::json::field(scope, "allow_write")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let network = aporia_agent::json::field(scope, "allow_network")
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let hosts = aporia_agent::json::string_array(scope, "network_hosts").unwrap_or_default();
    let _ = writeln!(
        out,
        "scope: run [{}], edit workspace: {write}{}{}",
        line(&programs.join(", ")),
        if network {
            ", HOST NETWORK for those programs: asked for"
        } else {
            ""
        },
        if hosts.is_empty() {
            String::new()
        } else {
            format!(
                ", NETWORK to only these hosts for those programs: {}",
                line(&hosts.join(", "))
            )
        }
    );
    if let (Some(environment), false) = (child_environment, programs.is_empty()) {
        let names = aporia_agent::json::string_array(environment, "inherits").unwrap_or_default();
        let home = match aporia_agent::json::field(environment, "home").and_then(Json::as_str) {
            Some("private") => "an empty directory of its own",
            _ => "your own",
        };
        let _ = writeln!(
            out,
            "a program inherits only: {} (HOME is {home})",
            names.join(", ")
        );
    }
}

pub fn render_approval(out: &mut dyn Write, title: &str, detail: &Json) {
    let _ = writeln!(out, "\n--- approval needed: {}", line(title));
    let Some(fields) = aporia_agent::json::fields(detail) else {
        return;
    };
    if let Some(program) = aporia_agent::json::field(fields, "program").and_then(Json::as_str) {
        let _ = writeln!(out, "program: {}", line(program));
        if let Some(reason) = aporia_agent::json::field(fields, "reason").and_then(Json::as_str) {
            let _ = writeln!(out, "reason: {}", line(reason));
        }
        return;
    }
    // An export asks with what the host saw when the change was run.
    if let Some(check) = aporia_agent::json::field(fields, "change_check").and_then(Json::as_str) {
        let _ = writeln!(out, "changes, checked by the host: {check}");
    }
    // What a program the plan runs will inherit, shown next to the programs it asks for.
    let child_environment =
        aporia_agent::json::field(fields, "child_environment").and_then(aporia_agent::json::fields);
    // A plan decision must show the plan: a person cannot approve what they cannot see.
    let Some(plan) = aporia_agent::json::field(fields, "plan").and_then(aporia_agent::json::fields)
    else {
        return;
    };
    if let Some(objective) = aporia_agent::json::field(plan, "objective").and_then(Json::as_str) {
        let _ = writeln!(out, "objective: {}", line(objective));
    }
    if let Some(gaps) = aporia_agent::json::field(plan, "gaps").and_then(Json::as_array) {
        let _ = writeln!(out, "gaps:");
        for gap in gaps {
            let Some(gap) = aporia_agent::json::fields(gap) else {
                continue;
            };
            let id = aporia_agent::json::field(gap, "id")
                .and_then(Json::as_str)
                .unwrap_or("?");
            let priority = aporia_agent::json::field(gap, "priority")
                .and_then(Json::as_str)
                .unwrap_or("?");
            let title = aporia_agent::json::field(gap, "title")
                .and_then(Json::as_str)
                .unwrap_or("");
            let evidence = aporia_agent::json::string_array(gap, "evidence").unwrap_or_default();
            let _ = writeln!(
                out,
                "  {} [{}] {} (evidence: {})",
                line(id),
                line(priority),
                line(title),
                line(&evidence.join(", "))
            );
        }
    }
    if let Some(tasks) = aporia_agent::json::field(plan, "tasks").and_then(Json::as_array) {
        let _ = writeln!(out, "tasks:");
        for task in tasks {
            let Some(task) = aporia_agent::json::fields(task) else {
                continue;
            };
            let id = aporia_agent::json::field(task, "id")
                .and_then(Json::as_str)
                .unwrap_or("?");
            let title = aporia_agent::json::field(task, "title")
                .and_then(Json::as_str)
                .unwrap_or("");
            let method = aporia_agent::json::field(task, "method")
                .and_then(Json::as_str)
                .unwrap_or("");
            let _ = writeln!(out, "  {} {} -- {}", line(id), line(title), line(method));
        }
    }
    if let Some(scope) =
        aporia_agent::json::field(plan, "scope").and_then(aporia_agent::json::fields)
    {
        render_scope(out, scope, child_environment);
    }
    if let Some(criteria) =
        aporia_agent::json::field(plan, "success_criteria").and_then(Json::as_str)
    {
        let _ = writeln!(out, "success: {}", line(criteria));
    }
}

pub fn ask_approval(out: &mut dyn Write, err: &mut dyn Write) -> Option<Decision> {
    let _ = write!(out, "approve? [y/N] ");
    let _ = out.flush();
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) => None,
        Ok(_) => {
            let answer = line.trim().to_ascii_lowercase();
            if answer == "y" || answer == "yes" {
                Some(Decision::Approve)
            } else {
                Some(Decision::Refuse)
            }
        }
        Err(error) => {
            let _ = writeln!(err, "aporia agent: cannot read the answer: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approval_text(home: &str, programs: &[&str]) -> String {
        let programs: Vec<Json> = programs.iter().map(|name| Json::text(*name)).collect();
        let detail = Json::object(vec![
            (
                "plan",
                Json::object(vec![(
                    "scope",
                    Json::object(vec![
                        ("allow_exec", Json::Arr(programs)),
                        ("allow_write", Json::Bool(false)),
                    ]),
                )]),
            ),
            (
                "child_environment",
                Json::object(vec![
                    (
                        "inherits",
                        Json::Arr(vec![Json::text("PATH"), Json::text("HOME")]),
                    ),
                    ("home", Json::text(home)),
                ]),
            ),
        ]);
        let mut out: Vec<u8> = Vec::new();
        render_approval(&mut out, "approve plan version 1", &detail);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn the_approval_names_what_a_program_inherits_and_whose_home_it_is() {
        let yours = approval_text("yours", &["python"]);
        assert!(
            yours.contains("a program inherits only: PATH, HOME (HOME is your own)"),
            "{yours}"
        );
        let private = approval_text("private", &["python"]);
        assert!(
            private.contains("HOME is an empty directory of its own"),
            "{private}"
        );
    }

    #[test]
    fn a_plan_that_runs_nothing_does_not_describe_an_environment() {
        let text = approval_text("yours", &[]);
        assert!(!text.contains("inherits only"), "{text}");
    }
}
