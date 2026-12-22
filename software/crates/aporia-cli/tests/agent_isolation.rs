//! The isolation flags, through the real binary: what is refused at the command line, and what
//! a grant leaves in the record.

use aporia_cli::run::Exit;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, aporia, isolation_flags};

fn demo_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("agent-demo-node")
        .canonicalize()
        .expect("the demonstration project")
}

fn base_flags(workdir: &Path) -> Vec<String> {
    let project = demo_project();
    vec![
        "agent".to_string(),
        project.display().to_string(),
        "--objective".to_string(),
        "find out why the variance is wrong, fix the estimator, and check the fix".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", project.join("transcript.json").display()),
        "--allow-exec".to_string(),
        "node".to_string(),
        "--allow-write".to_string(),
        "--workdir".to_string(),
        workdir.join("investigations").display().to_string(),
        "--batch".to_string(),
    ]
}

#[test]
fn an_exposure_that_would_defeat_the_view_is_refused_before_anything_starts() {
    let workdir = Temp::new("work");
    let fake_home = Temp::new("home");
    std::fs::create_dir_all(fake_home.path().join(".ssh")).expect("ssh");
    let mut cases = vec![(
        fake_home.path().join(".ssh").display().to_string(),
        "credentials",
    )];
    // `/` is the filesystem root only on Unix, which is also the only place a view is built.
    if cfg!(unix) {
        cases.push(("/".to_string(), "root"));
    }
    cases.push(("/nonexistent-aporia-cache".to_string(), "a missing path"));
    for (exposure, why) in cases {
        let mut flags = base_flags(workdir.path());
        flags.extend(["--expose-ro".to_string(), exposure]);
        let ran = aporia(&flags);
        assert_eq!(
            ran.code,
            Some(Exit::Usage.code()),
            "{why} should be a usage error; stderr: {}",
            ran.stderr
        );
    }
    assert!(
        !workdir.path().join("investigations").exists(),
        "a refused exposure must not have started an investigation"
    );
}

#[test]
fn a_network_grant_is_recorded_and_shown_on_every_result() {
    if !Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        eprintln!("skipped: this machine has no node interpreter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.push("--allow-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);

    let record = std::fs::read_dir(workdir.path().join("investigations"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    assert!(
        journal.contains("\"network\":\"allowed\""),
        "the grant is part of session.started"
    );
    if common::view_expected() {
        // The view was still built; only the network differs from the default.
        assert!(
            journal.contains("isolation enforced"),
            "a network grant is not a reason to drop the rest of the view"
        );
        assert!(
            !journal.contains("network denied"),
            "a result must not claim a denied network under a grant"
        );
    }
}

/// The demonstration's transcript, with the plan's scope also asking for the host's network.
fn transcript_asking_for_the_network(into: &Path) -> PathBuf {
    let original =
        std::fs::read_to_string(demo_project().join("transcript.json")).expect("transcript");
    let asked = original.replacen(
        "\"scope\": {",
        "\"scope\": {\n                \"allow_network\": true,",
        1,
    );
    assert_ne!(asked, original, "the transcript has no scope to extend");
    let path = into.join("transcript-asks-network.json");
    std::fs::write(&path, asked).expect("write");
    path
}

/// The demonstration's transcript, with the plan's scope asking for named hosts only.
fn transcript_asking_for_hosts(into: &Path, hosts: &str) -> PathBuf {
    let original =
        std::fs::read_to_string(demo_project().join("transcript.json")).expect("transcript");
    let asked = original.replacen(
        "\"scope\": {",
        &format!("\"scope\": {{\n                \"network_hosts\": {hosts},"),
        1,
    );
    assert_ne!(asked, original, "the transcript has no scope to extend");
    let path = into.join("transcript-asks-hosts.json");
    std::fs::write(&path, asked).expect("write");
    path
}

fn only_journal(workdir: &Path) -> String {
    let record = std::fs::read_dir(workdir.join("investigations"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    std::fs::read_to_string(record.join("journal.jsonl")).expect("journal")
}

/// Whether any command in the journal reports its network protection as `degraded`, which is how the
/// summary line says "the host's network, by an explicit grant" on every platform (`degraded (network)`
/// on Linux, `degraded (seatbelt_network, ...)` on macOS). A denied network is `enforced`, so it never
/// appears in that list.
fn network_was_granted(journal: &str) -> bool {
    journal.match_indices("degraded (").any(|(at, _)| {
        let rest = &journal[at + "degraded (".len()..];
        rest.split(')')
            .next()
            .is_some_and(|names| names.contains("network"))
    })
}

fn node_available() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn ask_network_grants_nothing_to_a_plan_that_does_not_ask() {
    if !node_available() {
        eprintln!("skipped: this machine has no node interpreter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.push("--ask-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);
    let journal = only_journal(workdir.path());
    assert!(
        journal.contains("\"ask_network\":true"),
        "the ceiling is part of session.started"
    );
    if common::view_expected() {
        assert!(
            journal.contains("isolation enforced"),
            "the view was still built"
        );
        assert!(
            !network_was_granted(&journal),
            "a plan that did not ask for the network must not get it"
        );
    }
}

#[test]
fn ask_network_grants_the_network_when_the_approved_plan_asks_for_it() {
    if !node_available() {
        eprintln!("skipped: this machine has no node interpreter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    let transcript = transcript_asking_for_the_network(workdir.path());
    let at = flags
        .iter()
        .position(|flag| flag == "--provider")
        .expect("provider flag")
        + 1;
    flags[at] = format!("scripted:{}", transcript.display());
    flags.push("--ask-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);
    let journal = only_journal(workdir.path());
    assert!(
        journal.contains("\"allow_network\":true"),
        "the approved scope records that the network was asked for and granted"
    );
    if common::view_expected() {
        assert!(
            journal.contains("isolation enforced"),
            "the view was still built"
        );
        assert!(
            network_was_granted(&journal),
            "the approved plan asked for the network, so the results must say it was granted"
        );
    }
}

#[test]
fn a_plan_cannot_ask_for_the_network_in_a_session_that_did_not_enable_asking() {
    if !node_available() {
        eprintln!("skipped: this machine has no node interpreter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    let transcript = transcript_asking_for_the_network(workdir.path());
    let at = flags
        .iter()
        .position(|flag| flag == "--provider")
        .expect("provider flag")
        + 1;
    flags[at] = format!("scripted:{}", transcript.display());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let journal = only_journal(workdir.path());
    assert!(
        !journal.contains("task.completed"),
        "no task may run when the plan asked for what the session never allowed; exit {:?}: {}",
        ran.code,
        ran.stderr
    );
    assert!(
        journal.contains("--ask-network"),
        "the refusal names the flag that would permit it"
    );
}

#[test]
fn allow_host_is_a_narrow_grant_that_the_record_and_every_result_name() {
    if !node_available() || !cfg!(target_os = "linux") || !common::view_expected() {
        eprintln!("skipped: a host allow-list needs Linux, a view and node");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.extend(["--allow-host".to_string(), "crates.io".to_string()]);
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);
    let journal = only_journal(workdir.path());
    assert!(
        journal.contains("\"network_hosts\":[\"crates.io\"]"),
        "the grant is part of session.started"
    );
    assert!(
        journal.contains("network filtered to crates.io"),
        "every result states the filter in the words of its report"
    );
    assert!(
        journal.contains("filtered to crates.io (0 allowed, 0 denied)"),
        "a program that made no request is counted as one that made none"
    );
    assert!(
        !network_was_granted(&journal),
        "a host list is not the host's whole network, and must not be reported as it"
    );
}

#[test]
fn allow_host_is_refused_where_there_is_no_proxy_to_enforce_it() {
    if !node_available() || cfg!(target_os = "linux") || !common::view_expected() {
        eprintln!("skipped: this is the check for a platform with a view and no filter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.extend(["--allow-host".to_string(), "crates.io".to_string()]);
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let journal = only_journal(workdir.path());
    assert!(
        !journal.contains("task.completed"),
        "a program must not run with more network than the list granted; exit {:?}",
        ran.code
    );
    assert!(journal.contains("Linux only"), "the refusal says why");
}

#[test]
fn allow_host_contradictions_and_mistakes_are_usage_errors_before_anything_starts() {
    let workdir = Temp::new("work");
    for extra in [
        vec!["--allow-host", "crates.io", "--allow-network"],
        vec!["--allow-host", "crates.io", "--ask-network"],
        vec!["--allow-host", "localhost"],
        vec!["--allow-host", "*"],
        vec!["--allow-private-addresses"],
    ] {
        let mut flags = base_flags(workdir.path());
        flags.extend(extra.iter().map(|word| (*word).to_string()));
        let ran = aporia(&flags);
        assert_eq!(
            ran.code,
            Some(Exit::Usage.code()),
            "{extra:?}: {}",
            ran.stderr
        );
    }
    assert!(!workdir.path().join("investigations").exists());
}

#[test]
fn a_plan_that_asks_for_hosts_gets_those_hosts_and_the_results_say_so() {
    if !node_available() || !cfg!(target_os = "linux") || !common::view_expected() {
        eprintln!("skipped: a host allow-list needs Linux, a view and node");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    let transcript =
        transcript_asking_for_hosts(workdir.path(), "[\"crates.io\", \"*.crates.io\"]");
    let at = flags
        .iter()
        .position(|flag| flag == "--provider")
        .expect("provider flag")
        + 1;
    flags[at] = format!("scripted:{}", transcript.display());
    flags.push("--ask-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);
    let journal = only_journal(workdir.path());
    assert!(
        journal.contains("\"network_hosts\":[\"crates.io\",\"*.crates.io\"]"),
        "the approved scope records the hosts that were asked for and granted"
    );
    assert!(
        journal.contains("filtered to crates.io, *.crates.io"),
        "the results say the programs ran with those hosts and no others: {:?}",
        journal
            .lines()
            .filter(|line| line.contains("isolation") || line.contains("refus"))
            .map(|line| line.chars().take(600).collect::<String>())
            .take(4)
            .collect::<Vec<_>>()
    );
    assert!(
        !network_was_granted(&journal),
        "hosts are not the host's whole network and must not be reported as it"
    );
}

#[test]
fn the_approval_prompt_names_the_hosts_a_plan_asks_for() {
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    let transcript = transcript_asking_for_hosts(workdir.path(), "[\"crates.io\"]");
    let at = flags
        .iter()
        .position(|flag| flag == "--provider")
        .expect("provider flag")
        + 1;
    flags[at] = format!("scripted:{}", transcript.display());
    flags.push("--ask-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert!(
        ran.stdout
            .contains("NETWORK to only these hosts for those programs: crates.io"),
        "a person approving must be told which hosts: {}",
        ran.stdout
    );
    assert!(
        !ran.stdout.contains("HOST NETWORK for those programs"),
        "{}",
        ran.stdout
    );
}

#[test]
fn a_plan_cannot_ask_for_hosts_in_a_session_that_did_not_enable_asking_or_ask_for_bad_ones() {
    let workdir = Temp::new("work");
    let at = |flags: &[String]| {
        flags
            .iter()
            .position(|flag| flag == "--provider")
            .expect("provider")
            + 1
    };
    // Without --ask-network.
    let mut flags = base_flags(workdir.path());
    let transcript = transcript_asking_for_hosts(workdir.path(), "[\"crates.io\"]");
    let index = at(&flags);
    flags[index] = format!("scripted:{}", transcript.display());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let journal = only_journal(workdir.path());
    assert!(
        !journal.contains("task.completed"),
        "exit {:?}: {}",
        ran.code,
        ran.stderr
    );
    assert!(
        journal.contains("--ask-network"),
        "the refusal names the flag that would permit it"
    );
    // With it, but naming a host the grammar refuses: the model is told why, and no task runs.
    let other = Temp::new("work2");
    let mut flags = base_flags(other.path());
    let bad = transcript_asking_for_hosts(other.path(), "[\"localhost\"]");
    let index = at(&flags);
    flags[index] = format!("scripted:{}", bad.display());
    flags.push("--ask-network".to_string());
    flags.extend(isolation_flags());
    aporia(&flags);
    let journal = only_journal(other.path());
    assert!(!journal.contains("task.completed"));
    assert!(
        journal.contains("network_hosts"),
        "the refusal names the field"
    );
}

#[test]
fn ask_network_and_allow_network_are_exclusive_and_investigate_has_no_use_for_asking() {
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.extend(["--ask-network".to_string(), "--allow-network".to_string()]);
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Usage.code()), "{}", ran.stderr);
    assert!(ran.stderr.contains("contradict"), "{}", ran.stderr);

    let ran = aporia(&[
        "investigate".to_string(),
        workdir.path().display().to_string(),
        "--objective".to_string(),
        "x".to_string(),
        "--provider".to_string(),
        "scripted:none.json".to_string(),
        "--ask-network".to_string(),
    ]);
    assert_eq!(ran.code, Some(Exit::Usage.code()), "{}", ran.stderr);
    assert!(ran.stderr.contains("aporia agent"), "{}", ran.stderr);
}
