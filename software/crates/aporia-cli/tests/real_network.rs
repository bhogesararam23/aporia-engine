//! Each host preset, measured against the real service with the toolchain it is for.
//!
//! A preset (`@rust`, `@python`, `@node`, `@go`) claims that these hosts, and no others, are what that
//! toolchain's default registry needs. This is the test of that claim: the real client, inside the real
//! view built by the agent's own policy, behind the real allow-list, fetching a small real package from
//! the real registry. Every test is `#[ignore]`d because it needs the internet and the toolchain; run it
//! by hand, on Linux, with `cargo test --release -p aporia-cli --test real_network -- --ignored --nocapture`.
//! Where this host reaches the internet through a proxy, `HTTPS_PROXY` must name it (the allow-list
//! chains through it). Each test also runs the same command with one host of the preset removed and
//! requires that it fail naming that host, so a preset is shown to need every host it lists.
#![cfg(target_os = "linux")]

use aporia_agent::isolation::{IsolationConfig, IsolationSettings, Role};
use aporia_sandbox::{ExecOutcome, ExecSpec, NetworkFilter};
use std::path::Path;

mod common;
use common::Temp;

fn aporia_binary() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_aporia"))
}

/// Run `argv` in a workspace seeded with `files`, under the allow-list `hosts`.
fn run(files: &[(&str, &str)], hosts: &[&str], argv: &[&str]) -> ExecOutcome {
    let temp = Temp::new("real-network");
    let workspace = temp.path().join("workspace");
    let record = temp.path().join("record");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(&record).expect("record");
    for (name, content) in files {
        let path = workspace.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(path, content).expect("file");
    }
    // A host that reaches the internet through a TLS-intercepting proxy hands its tools the proxy's CA by
    // environment variable and a path outside the view. The certificate is public, so it is copied in and
    // the same variables name the copy.
    let mut certificates = Vec::new();
    for name in [
        "SSL_CERT_FILE",
        "CARGO_HTTP_CAINFO",
        "PIP_CERT",
        "REQUESTS_CA_BUNDLE",
        "NODE_EXTRA_CA_CERTS",
        "CURL_CA_BUNDLE",
        "GIT_SSL_CAINFO",
    ] {
        if let Some(from) = std::env::var_os(name).map(std::path::PathBuf::from)
            && from.is_file()
        {
            let copy = workspace.join(format!("ca-{name}.pem"));
            std::fs::copy(&from, &copy).expect("copy the CA bundle");
            certificates.push((name, copy));
        }
    }
    let config = IsolationConfig {
        network_hosts: Some(NetworkFilter::parse(hosts).expect("hosts")),
        ..IsolationConfig::default()
    };
    let settings = IsolationSettings::new(config, &record);
    let policy = settings
        .policy(Role::Project, &workspace, &workspace, aporia_binary(), None)
        .expect("a policy");
    let mut spec = ExecSpec::new(argv.iter().map(|word| (*word).to_string()).collect())
        .with_timeout(240_000)
        .with_isolation(policy, aporia_binary());
    // The view's home is writable and the host's cargo home (read-only, where the toolchain is) is not.
    spec = spec.with_env("CARGO_HOME", "/home/aporia/.cargo");
    for (name, copy) in &certificates {
        spec = spec.with_env(name, &copy.to_string_lossy());
    }
    aporia_sandbox::exec_in(&workspace, &spec)
}

fn require_internet(outcome: &ExecOutcome, what: &str) {
    assert_eq!(
        outcome.exit_code,
        Some(0),
        "{what} failed: {}\n{}\n{}",
        outcome.stdout.text,
        outcome.stderr.text,
        outcome.isolation.describe()
    );
}

/// The preset's own hosts, as the filter holds them.
fn hosts_of(preset: &str) -> Vec<String> {
    NetworkFilter::parse([preset]).expect("a preset").describe()
}

/// With one host of the preset left out the same command must fail, and the report must name it.
fn each_host_is_needed(
    preset: &str,
    files: &[(&str, &str)],
    argv: &[&str],
    expect_denied: &[&str],
) {
    let all = hosts_of(preset);
    for left_out in expect_denied {
        let rest: Vec<&str> = all
            .iter()
            .map(String::as_str)
            .filter(|host| host != left_out)
            .collect();
        // A preset of one host has nothing left, and an empty list is not a grant: some other host is.
        let rest = if rest.is_empty() {
            vec!["example.org"]
        } else {
            rest
        };
        let outcome = run(files, &rest, argv);
        assert_ne!(
            outcome.exit_code,
            Some(0),
            "{preset} without {left_out} still worked, so the preset lists a host it does not need"
        );
        let denied = outcome
            .isolation
            .fact("net_filter_denied_hosts")
            .unwrap_or("");
        assert!(
            denied.contains(left_out),
            "{preset} without {left_out}: the report names `{denied}`\n{}",
            outcome.stderr.text
        );
    }
}

const RUST_PROJECT: [(&str, &str); 2] = [
    (
        "Cargo.toml",
        "[package]\nname = \"fetch-check\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n[dependencies]\nitoa = \"1\"\n",
    ),
    ("src/lib.rs", ""),
];

#[test]
#[ignore = "needs the internet and cargo"]
fn rust_fetches_a_crate_with_exactly_its_two_hosts() {
    let outcome = run(
        &RUST_PROJECT,
        &hosts_of("@rust")
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        &["cargo", "fetch"],
    );
    require_internet(&outcome, "cargo fetch");
    assert_eq!(outcome.isolation.fact("net_filter_denied"), Some("0"));
    eprintln!("{}", outcome.isolation.describe());
    each_host_is_needed(
        "@rust",
        &RUST_PROJECT,
        &["cargo", "fetch"],
        &["index.crates.io", "static.crates.io"],
    );
}

#[test]
#[ignore = "needs the internet and pip"]
fn python_downloads_a_package_with_exactly_its_two_hosts() {
    let argv = [
        "pip",
        "download",
        "--no-deps",
        "--quiet",
        "--dest",
        "dl",
        "six",
    ];
    let outcome = run(
        &[],
        &hosts_of("@python")
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        &argv,
    );
    require_internet(&outcome, "pip download");
    assert_eq!(outcome.isolation.fact("net_filter_denied"), Some("0"));
    eprintln!("{}", outcome.isolation.describe());
    each_host_is_needed(
        "@python",
        &[],
        &argv,
        &["pypi.org", "files.pythonhosted.org"],
    );
}

#[test]
#[ignore = "needs the internet and npm"]
fn node_reads_the_registry_with_its_one_host() {
    let argv = ["npm", "view", "left-pad", "version"];
    let outcome = run(
        &[],
        &hosts_of("@node")
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        &argv,
    );
    require_internet(&outcome, "npm view");
    assert_eq!(outcome.isolation.fact("net_filter_denied"), Some("0"));
    eprintln!("{}", outcome.isolation.describe());
    each_host_is_needed("@node", &[], &argv, &["registry.npmjs.org"]);
}

#[test]
#[ignore = "needs the internet and go"]
fn go_downloads_a_module_with_exactly_its_two_hosts() {
    let files = [(
        "go.mod",
        "module fetchcheck\n\ngo 1.20\n\nrequire github.com/google/uuid v1.6.0\n",
    )];
    let argv = ["go", "mod", "download", "github.com/google/uuid"];
    let outcome = run(
        &files,
        &hosts_of("@go")
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        &argv,
    );
    require_internet(&outcome, "go mod download");
    assert_eq!(outcome.isolation.fact("net_filter_denied"), Some("0"));
    eprintln!("{}", outcome.isolation.describe());
    each_host_is_needed(
        "@go",
        &files,
        &argv,
        &["proxy.golang.org", "sum.golang.org"],
    );
}
