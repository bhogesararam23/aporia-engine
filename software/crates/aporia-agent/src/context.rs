//! Keeping the conversation bounded without losing the record.
//!
//! A long investigation accumulates tool outputs faster than any model's context. The host
//! elides the *oldest* tool outputs from the conversation when their total passes a limit; the
//! full text stays in the journal, and the elision says so. The rule is a pure function of the
//! message list, so a resume that rebuilds the full conversation and prunes again arrives at
//! exactly the same transcript -- nothing about pruning needs its own journal event.
//!
//! System, objective, user and assistant messages are never elided: they carry the task, the
//! decisions and the call ids. Only tool results shrink, oldest first, and each keeps its head
//! so a citation's context survives.

use crate::provider::{Message, Role};

/// The conversation's total content budget, in bytes.
pub const CONTEXT_LIMIT: usize = 256 * 1024;
/// What an elided tool output keeps: its head, and the notice.
const KEPT_HEAD: usize = 1500;
/// The notice appended to an elided output.
pub const ELISION_NOTICE: &str =
    "\n[older output elided from the conversation; the full text is in the journal]";

/// Elide the oldest tool outputs until the conversation fits `limit`. Returns how many were
/// elided. Idempotent: an already-elided message is not elided again.
pub fn prune(messages: &mut [Message], limit: usize) -> usize {
    let total: usize = messages.iter().map(|m| m.content.len()).sum();
    if total <= limit {
        return 0;
    }
    let mut excess = total - limit;
    let mut elided = 0;
    for message in messages.iter_mut() {
        if excess == 0 {
            break;
        }
        if message.role != Role::Tool || message.content.ends_with(ELISION_NOTICE) {
            continue;
        }
        if message.content.len() <= KEPT_HEAD + ELISION_NOTICE.len() {
            continue;
        }
        let mut end = KEPT_HEAD.min(message.content.len());
        while !message.content.is_char_boundary(end) {
            end -= 1;
        }
        let mut kept = message.content[..end].to_string();
        kept.push_str(ELISION_NOTICE);
        excess = excess.saturating_sub(message.content.len() - kept.len());
        message.content = kept;
        elided += 1;
    }
    elided
}

/// The smallest limit a conversation is shortened to, which is also the smallest a person may ask for.
pub const SMALLEST_LIMIT: usize = 8 * 1024;

/// Shorten a conversation that did not fit the model's window: the limit that elided something more, which
/// is then the session's limit, or `None` when there is nothing left to elide.
pub fn shorten(messages: &mut [Message], limit: usize) -> Option<usize> {
    let held: usize = messages.iter().map(|m| m.content.len()).sum();
    let mut limit = limit.min(held);
    while limit > SMALLEST_LIMIT {
        limit = (limit / 4 * 3).max(SMALLEST_LIMIT);
        if prune(messages, limit) > 0 {
            return Some(limit);
        }
    }
    None
}

/// How many consecutive turns of calls to one tool, and nothing else, before the host says so.
pub const STALL_TURNS: usize = 6;

/// How many consecutive turns of one tool, and nothing else, before it is withheld: the notice came at
/// [`STALL_TURNS`] and the model went on for two more turns regardless.
pub const WITHHOLD_TURNS: usize = STALL_TURNS + 2;

/// The prefix of the note, which is also how the note is recognised in the conversation.
pub const STALL_PREFIX: &str = "Progress notice:";

/// A note for a model that has called the same tool, and only that tool, on each of its last
/// [`STALL_TURNS`] turns, or `None`.
///
/// A real model (#87) paged through a file to its end and went on asking for the next range for the rest
/// of its budget, whatever each answer said. Each such call is valid and each answer is true, so no
/// per-call check can notice; the pattern is across turns. This is a pure function of the messages, so a
/// resume, which rebuilds the messages from the journal, reaches the same verdict. The note is sent once
/// per stretch: a note already among the messages since the stretch began suppresses it.
#[must_use]
pub fn stalled_note(messages: &[Message]) -> Option<String> {
    let turns: Vec<(usize, &Message)> = messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.role == Role::Assistant && !m.tool_calls.is_empty())
        .collect();
    let recent = turns.get(turns.len().checked_sub(STALL_TURNS)?..)?;
    let mut names = recent
        .iter()
        .flat_map(|(_, m)| m.tool_calls.iter().map(|call| call.name.as_str()));
    let first = names.next()?;
    if !names.all(|name| name == first) {
        return None;
    }
    let stretch_began = recent.first()?.0;
    let already_said = messages[stretch_began..]
        .iter()
        .any(|m| m.role == Role::User && m.content.starts_with(STALL_PREFIX));
    if already_said {
        return None;
    }
    Some(format!(
        "{STALL_PREFIX} your last {STALL_TURNS} turns all called `{first}`. Calling it again will not teach \
         you more: use what it already returned, or use a different tool. If no plan has been approved \
         yet, call `propose_plan` now with what you have found."
    ))
}

/// How many replies in a row without a tool call end the session. Each one is answered with what is
/// expected, so this many say that no call is coming.
pub const SILENT_REPLIES: usize = 6;

/// Why a session should stop asking, when the model's last [`SILENT_REPLIES`] replies held no tool call.
///
/// A real server (#87) turned every call into the text `functions.list_files:`, because of a fault in its
/// generic chat format; the session spent its whole budget being told the same thing and the record did
/// not say why. That is usually the server and not the model, so the reason names both and quotes the
/// reply, which is what tells them apart.
#[must_use]
pub fn silence(messages: &[Message]) -> Option<String> {
    let replies: Vec<&Message> = messages
        .iter()
        .filter(|message| message.role == Role::Assistant)
        .collect();
    let recent = replies.get(replies.len().checked_sub(SILENT_REPLIES)?..)?;
    if recent.iter().any(|reply| !reply.tool_calls.is_empty()) {
        return None;
    }
    let last = recent.last()?.content.trim();
    let said = if last.is_empty() {
        "nothing at all".to_string()
    } else {
        format!(
            "`{}`",
            last.chars()
                .take(160)
                .collect::<String>()
                .replace('\n', " ")
        )
    };
    Some(format!(
        "the last {SILENT_REPLIES} replies held no tool call; the last one said {said}. Either the model does not call \
         tools or the server is not turning its calls into `tool_calls`: check that the server is started with \
         a tool-calling chat format for this model (llama.cpp's own server: `--jinja`)"
    ))
}

/// The only tools offered while a plan is overdue: the plan itself, and what a model can do without more
/// looking. Everything else (every tool that reads, searches, inspects, compares or runs) is left out;
/// a list of what to withhold missed `read_results` and `compare_results` in the first live run.
pub const PLAN_PHASE_TOOLS: [&str; 5] = [
    "propose_plan",
    "revise_plan",
    "record_finding",
    "propose_experiment",
    "finish",
];

/// The prefix of the planning notice, which is how it is recognised in the conversation.
pub const PLANNING_PREFIX: &str = "Planning notice:";

/// Whether the model has spent `limit` turns on tools since it last attempted a plan (or since the start),
/// with no plan recorded yet.
///
/// Real models (#87: a 4B and a 30B in a dozen runs) read and searched until the budget ended and never
/// proposed a plan, and a notice about *one repeated tool* does not see a model that alternates between
/// two. Every investigation is meant to end in a plan a person can approve, so a plan that is overdue
/// is the one thing worth forcing: every tool but [`PLAN_PHASE_TOOLS`] is withheld until it is proposed.
/// An attempt, even a refused one, gives the other tools back (the model is then correcting it) and
/// restarts the count, so a model that sends one empty `propose_plan` and goes back to reading is forced
/// again after `limit` more turns. `plan_recorded` is whether the investigation holds a plan, which the
/// caller knows and a pure function of the conversation (rebuilt on resume) can be given.
#[must_use]
pub fn planning_due(messages: &[Message], limit: usize, plan_recorded: bool) -> bool {
    if plan_recorded {
        return false;
    }
    let mut turns = 0;
    for message in messages {
        if message.role != Role::Assistant || message.tool_calls.is_empty() {
            continue;
        }
        if message
            .tool_calls
            .iter()
            .any(|call| matches!(call.name.as_str(), "propose_plan" | "revise_plan"))
        {
            turns = 0;
        } else {
            turns += 1;
        }
    }
    turns >= limit
}

/// The note that says a plan is overdue, once for each stretch of looking (a stretch ends at a plan
/// attempt), or `None`.
#[must_use]
pub fn planning_note(messages: &[Message], limit: usize, plan_recorded: bool) -> Option<String> {
    if !planning_due(messages, limit, plan_recorded) {
        return None;
    }
    let last_attempt = messages
        .iter()
        .rposition(|m| {
            m.role == Role::Assistant
                && m.tool_calls
                    .iter()
                    .any(|call| matches!(call.name.as_str(), "propose_plan" | "revise_plan"))
        })
        .unwrap_or(0);
    if messages[last_attempt..]
        .iter()
        .any(|m| m.role == Role::User && m.content.starts_with(PLANNING_PREFIX))
    {
        return None;
    }
    Some(format!(
        "{PLANNING_PREFIX} you have spent several turns looking at the project and have not proposed a plan. Every tool but the plan's own is withheld until you call `propose_plan`, with the gaps you have found (each citing evidence you already have, such as F1 or I2), the tasks that would close them and the scope they need. You may also `record_finding`, `propose_experiment` or `finish`."
    ))
}

/// The tool to leave out of the next request, if the model has used it and nothing else on each of its
/// last [`WITHHOLD_TURNS`] turns, ignoring the notice at [`STALL_TURNS`].
///
/// A notice is advice and a small model can ignore it (a real one did, twice, #87); the tool list is the
/// one thing the host controls absolutely. The tool stays withheld for as long as the streak lasts, so
/// the model's way back is to make a different call, which is the point. Like the notice it is a pure
/// function of the messages: a resume rebuilds them and reaches the same answer.
#[must_use]
pub fn withheld_tool(messages: &[Message]) -> Option<String> {
    let turns: Vec<&Message> = messages
        .iter()
        .filter(|m| m.role == Role::Assistant && !m.tool_calls.is_empty())
        .collect();
    let recent = turns.get(turns.len().checked_sub(WITHHOLD_TURNS)?..)?;
    let mut names = recent
        .iter()
        .flat_map(|m| m.tool_calls.iter().map(|call| call.name.as_str()));
    let first = names.next()?;
    names.all(|name| name == first).then(|| first.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(id: &str, bytes: usize) -> Message {
        Message::tool(id, "x".repeat(bytes))
    }

    fn turn(name: &str, n: usize) -> [Message; 2] {
        let id = format!("call-{name}-{n}");
        [
            Message::assistant(
                "",
                vec![crate::provider::ToolCall {
                    id: id.clone(),
                    name: name.to_string(),
                    arguments: "{}".to_string(),
                }],
            ),
            Message::tool(id, "ok"),
        ]
    }

    fn conversation(names: &[&str]) -> Vec<Message> {
        let mut messages = vec![Message::system("rules"), Message::user("objective")];
        for (n, name) in names.iter().enumerate() {
            messages.extend(turn(name, n));
        }
        messages
    }

    #[test]
    fn six_turns_of_one_tool_are_noticed_and_fewer_or_mixed_are_not() {
        let same = conversation(&["read_file_range"; STALL_TURNS]);
        let note = stalled_note(&same).expect("a stalled model is told");
        assert!(note.starts_with(STALL_PREFIX), "{note}");
        assert!(note.contains("`read_file_range`"), "{note}");
        assert!(note.contains("propose_plan"), "{note}");
        // One turn short, or one different tool among them, is not a stall.
        assert!(stalled_note(&conversation(&["read_file_range"; STALL_TURNS - 1])).is_none());
        let mut mixed = vec!["read_file_range"; STALL_TURNS];
        mixed[STALL_TURNS / 2] = "list_files";
        assert!(stalled_note(&conversation(&mixed)).is_none());
    }

    #[test]
    fn a_tool_used_alone_for_eight_turns_is_withheld_until_the_model_does_something_else() {
        assert_eq!(
            withheld_tool(&conversation(&["read_file_range"; WITHHOLD_TURNS])),
            Some("read_file_range".to_string())
        );
        // Seven is a notice but not yet a withdrawal.
        assert_eq!(
            withheld_tool(&conversation(&["read_file_range"; WITHHOLD_TURNS - 1])),
            None
        );
        // Any other call at all ends it, and the tool is offered again.
        let mut moved_on = conversation(&["read_file_range"; WITHHOLD_TURNS]);
        moved_on.extend(turn("list_files", 99));
        assert_eq!(withheld_tool(&moved_on), None);
        // And it stays withheld while the model only talks (no tool call is not a different move).
        let mut talking = conversation(&["read_file_range"; WITHHOLD_TURNS]);
        talking.push(Message::assistant("I will keep going", Vec::new()));
        assert_eq!(withheld_tool(&talking), Some("read_file_range".to_string()));
    }

    #[test]
    fn the_note_is_sent_once_per_stretch_and_again_only_after_a_new_one() {
        let mut messages = conversation(&["read_file_range"; STALL_TURNS]);
        messages.push(Message::user(stalled_note(&messages).expect("first")));
        assert!(stalled_note(&messages).is_none(), "said once, not again");
        // The model carries on regardless for another full stretch: it is told again.
        for n in 0..STALL_TURNS {
            messages.extend(turn("read_file_range", 100 + n));
        }
        assert!(
            stalled_note(&messages).is_some(),
            "a second stretch is a second note"
        );
        // A turn of anything else ends a stretch.
        let mut broken = conversation(&["read_file_range"; STALL_TURNS]);
        broken.extend(turn("list_files", 99));
        assert!(stalled_note(&broken).is_none());
    }

    #[test]
    fn a_small_conversation_is_untouched() {
        let mut messages = vec![
            Message::system("rules"),
            Message::user("objective"),
            tool("c1", 1000),
        ];
        assert_eq!(prune(&mut messages, CONTEXT_LIMIT), 0);
        assert_eq!(messages[2].content.len(), 1000);
    }

    #[test]
    fn the_oldest_tool_outputs_shrink_first_and_say_so() {
        let mut messages = vec![
            Message::system("rules"),
            Message::user("objective"),
            tool("c1", 100_000),
            tool("c2", 100_000),
            tool("c3", 100_000),
        ];
        let elided = prune(&mut messages, 250_000);
        assert!(elided >= 1);
        assert!(messages[2].content.ends_with(ELISION_NOTICE));
        assert!(messages[2].content.len() < 100_000);
        // The newest output is intact while the total fits.
        let total: usize = messages.iter().map(|m| m.content.len()).sum();
        assert!(total <= 250_000 + KEPT_HEAD);
        assert_eq!(messages[0].content, "rules");
        assert_eq!(messages[1].content, "objective");
    }

    #[test]
    fn pruning_is_idempotent_and_never_touches_non_tool_messages() {
        let mut messages = vec![
            Message::system("s".repeat(10_000)),
            Message::user("u".repeat(10_000)),
            Message::assistant("a".repeat(10_000), Vec::new()),
            tool("c1", 300_000),
        ];
        let first = prune(&mut messages, 100_000);
        assert_eq!(first, 1);
        let snapshot = messages.clone();
        assert_eq!(prune(&mut messages, 100_000), 0);
        assert_eq!(messages, snapshot);
        assert_eq!(messages[0].content.len(), 10_000);
        assert_eq!(messages[1].content.len(), 10_000);
        assert_eq!(messages[2].content.len(), 10_000);
    }

    #[test]
    fn a_plan_is_due_after_the_limit_in_turns_of_tools_and_never_once_one_was_attempted() {
        let names = ["read_file", "search_text"];
        let looking: Vec<&str> = (0..6).map(|n| names[n % 2]).collect();
        // Five turns of looking: not yet. Six: due.
        assert!(!planning_due(&conversation(&looking[..5]), 6, false));
        assert!(planning_due(&conversation(&looking), 6, false));
        // A plan on record ends it for good.
        assert!(!planning_due(&conversation(&looking), 6, true));
        // Alternating tools do not hide it (the stall notice needs one tool six times).
        assert!(stalled_note(&conversation(&looking)).is_none());
        // An attempt, even a refused one, restarts the count: not due straight after it, due again after
        // `limit` more turns of looking, and the note is sent again for the new stretch.
        for plan in ["propose_plan", "revise_plan"] {
            let mut with_plan = looking.clone();
            with_plan.insert(2, plan);
            assert!(!planning_due(&conversation(&with_plan), 6, false), "{plan}");
            let mut again = looking.clone();
            again.push(plan);
            again.extend(&looking);
            assert!(
                planning_due(&conversation(&again), 6, false),
                "{plan}: due again after six more turns"
            );
        }
        let noted = |messages: &mut Vec<Message>| {
            let note = planning_note(messages, 6, false);
            if let Some(text) = &note {
                messages.push(Message::user(text.clone()));
            }
            note.is_some()
        };
        let mut messages = conversation(&looking);
        assert!(noted(&mut messages), "first stretch: told");
        assert!(!noted(&mut messages), "and only once");
        messages.extend(turn("propose_plan", 99));
        for (n, name) in looking.iter().enumerate() {
            messages.extend(turn(name, 100 + n));
        }
        assert!(
            noted(&mut messages),
            "a new stretch after an attempt: told again"
        );
        // A conversation of messages without tool calls is not turns of tools.
        assert!(!planning_due(
            &[Message::system("rules"), Message::user("go")],
            1,
            false
        ));
        // What stays offered is the plan and what needs no more looking, and nothing that reads.
        for kept in ["propose_plan", "finish", "record_finding"] {
            assert!(PLAN_PHASE_TOOLS.contains(&kept), "{kept}");
        }
        for left_out in [
            "read_file",
            "search_text",
            "read_results",
            "compare_results",
            "run_command",
            "source_git",
        ] {
            assert!(!PLAN_PHASE_TOOLS.contains(&left_out), "{left_out}");
        }
    }
}
