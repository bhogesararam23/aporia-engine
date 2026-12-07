//! The benchmark commands, as a library.
//!
//! This used to be `main.rs`. The behaviour is the same; what changed is that the commands are
//! reachable without being the program, which is the only way `aporia bench` and `aporia-bench` can be
//! one implementation rather than two that have agreed so far. The instrument's front door forwards
//! here; it does not re-derive a plan, select a corpus entry, or format a sweep row.
//!
//! Two shapes are worth stating, because they are the reason a bad measurement is hard to produce here:
//!
//! - **Nothing is measured before the ground truth is checked.** [`run_run`] verifies the selected
//!   entries against direct evaluation of each model's own rules and refuses to sweep when a declared
//!   region does not hold, because a detection rate scored against a wrong claim is worse than no
//!   number.
//! - **A rejected argument is an error, not a default.** [`Args`] leaves unrecognised flags in place so
//!   the caller can refuse the whole command: a benchmark run that silently ignored `--budgets` would
//!   report numbers for an experiment nobody asked for.
//!
//! Output goes to the process's stdout, like any command's. The functions return the exit status the
//! command means, and a `String` error for the caller to print with its own program name -- so the same
//! refusal reads `aporia-bench: …` from the harness and `aporia: …` from the front door.

use crate::corpus;
use crate::harness;
use crate::{out, outln};
use aporia_search::Strategy;
use aporia_store::Environment;
use std::path::PathBuf;

/// Run one benchmark command. `program` is how the caller is being addressed (`aporia-bench`, or
/// `aporia bench`), so a usage line or a hint never points at a command the reader did not type.
///
/// The returned `i32` is the exit status; the `Err` is a message for the caller to print, conventionally
/// followed by [`usage`].
pub fn dispatch(program: &str, command: &str, flags: &[String]) -> Result<i32, String> {
    match command {
        "list" => run_list(flags),
        "verify" => run_verify(flags),
        "audit" => run_audit(flags),
        "reach" => run_reach(flags),
        "run" => run_run(program, flags),
        "verdict" => run_verdict(flags),
        "scan" => run_scan(flags),
        "explain" => run_explain(flags),
        "e2" => run_e2(flags),
        "help" | "--help" | "-h" => {
            out!("{}", usage(program));
            Ok(0)
        }
        other => Err(format!(
            "unknown command {other:?}; {} needs one of {}",
            program,
            COMMANDS.join(", ")
        )),
    }
}

/// The commands this module implements, in the order the usage text lists them.
pub const COMMANDS: [&str; 9] = [
    "list", "verify", "audit", "reach", "run", "verdict", "scan", "explain", "e2",
];

/// The process's arguments after the program name, or the reason one of them cannot be used.
///
/// `std::env::args()` panics on an argument that is not valid Unicode, and a file name on Linux or
/// macOS is an arbitrary byte string, so a path the user can legitimately have would crash the
/// process with exit 101 -- a status outside the documented table. The commands take their
/// arguments as text, so such an argument is refused here, by position and by a lossy rendering the
/// reader can recognise, as a usage error.
///
/// # Errors
///
/// A sentence naming the offending argument.
pub fn arguments() -> Result<Vec<String>, String> {
    text_arguments(std::env::args_os().skip(1))
}

/// [`arguments`] over any sequence, so the refusal can be tested without a process.
///
/// # Errors
///
/// A sentence naming the first argument that is not valid Unicode.
pub fn text_arguments(
    raw: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<Vec<String>, String> {
    raw.into_iter()
        .enumerate()
        .map(|(index, argument)| {
            argument.into_string().map_err(|bad| {
                format!(
                    "argument {} ({:?}) is not valid Unicode; rename the file or pass a path that is",
                    index + 1,
                    bad.to_string_lossy()
                )
            })
        })
        .collect()
}

#[must_use]
pub fn usage(program: &str) -> String {
    // The arm names come from the enum that owns them, the same discipline that killed the `halton`
    // alias: help text that lists a vocabulary the parser has stopped accepting is a second name.
    let strategies = aporia_search::Strategy::names().join(",");
    format!(
        "usage: {program} <command> [flags]\n\
     \x20 list                      entries, faults and declared regions\n\
     \x20 verify [--grid N]         check the declarations against direct evaluation\n\
     \x20 audit  [--grid N]         check the corpus as a corpus: duplicates, difficulty rungs,\n\
     \x20                             unmapped discrete values, refusals that did not refuse\n\
     \x20 reach                     can the atlas enclose what each entry declares? Decided from\n\
     \x20                             the partition rule and the depth cap, before any run\n\
     \x20 run [--budgets a,b,..] [--strategies {strategies}]\n\
     \x20     [--seeds n,..] [--grid N] [--out DIR] [--only family/name,..]\n\
     \x20     [--plan protocols/<id>.json --arm <name>]  run a frozen experiment definition;\n\
     \x20        with --plan every flag that shapes what is measured is refused, because an\n\
     \x20        override of a pre-registration is what a pre-registration forbids\n\
     \x20     [--pilot]  with --plan, run the reduced scope that file freezes: the pilot is\n\
     \x20        part of the pre-registration, so its size is read from the file and not\n\
     \x20        from a command line, and a file that froze none is refused\n\
     \x20     [--archive DIR] [--differential-every N] [--numerical-every N]\n\
     \x20     [--ablate channel,..]  drop a channel's READINGS, not its evaluations:\n\
     \x20        every arm still runs the same points at the same cost, so the arms are\n\
     \x20        comparable on cost and differ only in what was concluded. Names:\n\
     \x20        behavioral, physical, numerical, differential, sensitivity\n\
     \x20 verdict <results.json>   print the comparison from a recorded run\n\
     \x20 scan <family/name> [--samples N]  measure where the model's own rule switches\n\
     \x20 explain <family/name> [--budget N] [--strategy S] [--seed N]\n\
     \x20     one run opened up: the atlas, the bands, the findings and where the risk landed\n\
     \x20 e2 <full.json> <arm.json> [arm.json...] [--json]\n\
     \x20     compare ablation arms against the full arm, from committed results files;\n\
     \x20     refuses to pair documents that were not one experiment with two masks\n"
    )
}

/// Reads `--name value` pairs out of a mutable argument list, so an unknown flag survives to be
/// rejected by the caller rather than being silently consumed.
struct Args {
    items: Vec<String>,
}

impl Args {
    fn new(flags: &[String]) -> Self {
        Self {
            items: flags.to_vec(),
        }
    }

    fn value(&mut self, name: &str) -> Result<Option<String>, String> {
        let Some(at) = self.items.iter().position(|a| a == name) else {
            return Ok(None);
        };
        let Some(v) = self.items.get(at + 1) else {
            return Err(format!("{name} needs a value"));
        };
        if v.starts_with("--") {
            return Err(format!("{name} needs a value, not another flag"));
        }
        let value = v.clone();
        self.items.remove(at + 1);
        self.items.remove(at);
        Ok(Some(value))
    }

    fn list(&mut self, name: &str) -> Result<Vec<String>, String> {
        match self.value(name)? {
            Some(v) => Ok(v
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()),
            None => Ok(Vec::new()),
        }
    }

    /// A flag that stands alone, with no value. Its presence is the whole question, so it is
    /// consumed and reported rather than reaching for a value it never takes.
    fn flag(&mut self, name: &str) -> bool {
        if let Some(at) = self.items.iter().position(|a| a == name) {
            self.items.remove(at);
            true
        } else {
            false
        }
    }

    /// Anything left that looks like a flag was not understood.
    fn reject_unknown(&self) -> Result<(), String> {
        match self.items.iter().find(|a| a.starts_with("--")) {
            Some(flag) => Err(format!("unknown flag {flag}")),
            None => Ok(()),
        }
    }
}

fn load_corpus() -> Result<Vec<corpus::Entry>, String> {
    let root = crate::corpus_root();
    if !root.exists() {
        return Err(format!(
            "no corpus at {}; set APORIA_BENCHMARKS or run from the software directory",
            root.display()
        ));
    }
    corpus::load(&root)
}

pub fn run_list(_flags: &[String]) -> Result<i32, String> {
    let entries = load_corpus()?;
    outln!(
        "{:<34} {:<24} {:<10} {:>7} {:>7}",
        "entry",
        "fault",
        "method",
        "regions",
        "truth %"
    );
    for e in &entries {
        let percent = match e.model.as_ref() {
            Some(m) => e.truth.total_fraction(m) * 100.0,
            None => 0.0,
        };
        outln!(
            "{:<34} {:<24} {:<10} {:>7} {:>6.3}%",
            e.id(),
            e.truth.fault,
            e.truth.method,
            e.truth.regions.len(),
            percent
        );
        if e.model.is_none() {
            outln!(
                "    does not compile: {}",
                e.diagnostics.first().cloned().unwrap_or_default()
            );
        }
    }
    outln!("\n{} entries", entries.len());
    Ok(0)
}

pub fn run_verify(flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let grid = parse_grid(args.value("--grid")?)?;
    args.reject_unknown()?;
    let entries = load_corpus()?;
    let problems = corpus::verify(&entries, grid);
    for e in &entries {
        let status = if e.truth.static_expected {
            match e.diagnostics.first() {
                Some(d) => format!("caught before execution: {d}"),
                None => "compiled quietly, which a static entry must not do".to_string(),
            }
        } else if e.truth.control {
            "control, no declared region".to_string()
        } else {
            format!("{} declared region(s)", e.truth.regions.len())
        };
        outln!("{:<34} {status}", e.id());
    }
    if problems.is_empty() {
        outln!("\nall declarations hold on a {grid}-point-per-axis grid");
        return Ok(0);
    }
    outln!("\n{} declaration problem(s):", problems.len());
    for p in &problems {
        outln!("  {p}");
    }
    Ok(1)
}

/// The corpus-quality gate: what has to be true of the declarations *as a set*, which `verify`
/// cannot see because it reads each entry on its own.
fn run_audit(flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let grid = parse_grid(args.value("--grid")?)?;
    args.reject_unknown()?;
    let entries = load_corpus()?;
    let problems = crate::audit::audit(&entries, grid);
    for e in &entries {
        if e.truth.static_expected {
            outln!("{:<34} refused before execution, as declared", e.id());
            continue;
        }
        if let Some(model) = e.model.as_ref() {
            // A control claims nothing, and the arithmetic returns `-0.0` for it, which prints as a
            // negative share of a domain and reads like a bug in the measure.
            let share = e.truth.total_fraction(model).abs();
            outln!(
                "{:<34} {:<12} {:>9.4}% of its domain, {} region(s), {}",
                e.id(),
                e.truth.method,
                share * 100.0,
                e.truth.regions.len(),
                crate::audit::family_role(e)
            );
        }
    }
    if problems.is_empty() {
        outln!(
            "\n{} entries pass the corpus audit on a {grid}-point-per-axis grid",
            entries.len()
        );
        return Ok(0);
    }
    outln!("\n{} audit problem(s):", problems.len());
    for p in &problems {
        outln!("  {p}");
    }
    Ok(1)
}

/// Whether the atlas could enclose what each entry declares, under the depth cap this build's policy
/// carries.
///
/// The command exists because the answer is arithmetic rather than opinion, and a claim an experiment
/// refuses to run on has to be checkable by a reader without one. It reports every entry the registry
/// names, including the ones no protocol lists, because an unclassified entry is how a corpus quietly
/// loses a case.
fn run_reach(flags: &[String]) -> Result<i32, String> {
    let args = Args::new(flags);
    args.reject_unknown()?;
    let entries = load_corpus()?;
    let plan = harness::Plan::default();
    let policy = plan.trust.policy();
    outln!(
        "reachability under the atlas's own axis order, depth cap {}, localisation bar {}\n",
        policy.max_depth,
        crate::metrics::LOCALISATION_BAR
    );
    // Computed once and read twice: a curved region's carved share is sampled on the metric's lattice,
    // and a table that measured the same entry twice could disagree with itself.
    let records = crate::reach::reaches(&entries, &policy);
    for reach in &records {
        outln!("{}", reach.row());
    }
    outln!();
    for class in crate::reach::Class::ALL {
        let count = records.iter().filter(|r| r.class == class).count();
        if count > 0 {
            outln!("{count:>3} entries classified {}", class.name());
        }
    }
    Ok(0)
}

fn parse_grid(value: Option<String>) -> Result<usize, String> {
    match value {
        None => Ok(harness::Plan::default().grid),
        Some(text) => {
            let n = text
                .parse::<usize>()
                .map_err(|_| format!("--grid needs a number, got {text}"))?;
            if n < 3 {
                return Err("--grid must be at least 3 so the domain edges are covered".to_string());
            }
            Ok(n)
        }
    }
}

/// The channel names `--ablate` accepts, refused by name rather than defaulted.
///
/// A typo in an ablation list is not a harmless mistake: `--ablate behaviour` accepted as "nothing"
/// would report a full-instrument arm under an ablated arm's identity. So the vocabulary is
/// `Channel::parse`, the type that owns it, and a refusal lists it.
fn parse_channels(texts: &[String]) -> Result<Vec<aporia_evidence::Channel>, String> {
    let mut out = Vec::new();
    for text in texts {
        let Some(channel) = aporia_evidence::Channel::parse(text) else {
            return Err(format!(
                "--ablate does not know the channel {text:?}; the names are {}",
                aporia_evidence::Channel::names().join(", ")
            ));
        };
        if !out.contains(&channel) {
            out.push(channel);
        }
    }
    // A repeated name is a no-op on the mask, so saying so is better than silently accepting an
    // argument list that looks like it is doing more than it is.
    if out.len() == aporia_evidence::Channel::ALL.len() {
        return Err(
            "--ablate cannot silence every channel: an instrument with no evidence has nothing to \
             search on, and the campaign would report a domain of TRUSTED cells built on nothing"
                .to_string(),
        );
    }
    Ok(out)
}

/// The two axes an arm is allowed to move, on the line that says which pre-registration is being run.
///
/// A trust variant reachable only through a frozen file is deliberate: there is no `--trust` flag, so an
/// ad-hoc command cannot produce a variant row that no protocol said it was measuring.
#[must_use]
fn announce_axes(plan: &harness::Plan) -> String {
    let silenced = if plan.ablate.is_empty() {
        "nothing".to_string()
    } else {
        plan.ablate
            .iter()
            .copied()
            .map(aporia_evidence::Channel::name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "  trust rule {}  resolution {} ({}: share {:#}, density {})  silences {}",
        plan.trust.name(),
        plan.resolution.name(),
        plan.certify.name(),
        plan.certify_share,
        plan.certify_density,
        silenced
    )
}

pub fn run_run(program: &str, flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let plan_path = args.value("--plan")?;
    let arm_name = args.value("--arm")?;
    let budgets = parse_budgets(&args.list("--budgets")?)?;
    let strategies = parse_strategies(&args.list("--strategies")?)?;
    let seeds = parse_seeds(&args.list("--seeds")?)?;
    let only = args.list("--only")?;
    let grid = parse_grid(args.value("--grid")?)?;
    let out_dir = args.value("--out")?.map(PathBuf::from);
    let archive_dir = args
        .value("--archive")?
        .map_or_else(crate::archives_dir, PathBuf::from);
    // The evidence-sampling rates cost evaluations, so they are part of a measurement's definition
    // rather than a constant: being able to set them to zero is what separates "this channel changed
    // the result" from "the budget moved".
    let mut rate = |flag: &str, fallback: u64| -> Result<u64, String> {
        match args.value(flag)? {
            None => Ok(fallback),
            Some(t) => t
                .parse()
                .map_err(|_| format!("{flag} needs a number of evaluations, got {t}")),
        }
    };
    let defaults = harness::Plan::default();
    let differential_every = rate("--differential-every", defaults.differential_every)?;
    let numerical_every = rate("--numerical-every", defaults.numerical_every)?;
    let ablated = args.list("--ablate")?;
    let ablate = parse_channels(&ablated)?;
    // Not an override: `--pilot` selects the reduced scope *the frozen file itself* declares, and a
    // protocol that froze none is refused. The alternative was a pilot planned on a command line,
    // which is what left E1.4 running the full ladder while its stopping rule described a smaller run.
    let pilot = args.flag("--pilot");
    args.reject_unknown()?;
    let entries = load_corpus()?;

    // A frozen protocol is a different kind of run. Its file states the arms, the entry list, the
    // ladder and the rates *before* the corpus it names exists, so the only way the measurement can
    // be trusted to match the pre-registration is for the runner to read the file rather than a
    // command line that could have drifted from it. Every flag that shapes what is measured is
    // therefore refused beside `--plan`; `--out` and `--archive`, which only say where bytes land,
    // are not.
    let (selected, mut plan, frozen) = if let Some(path) = plan_path {
        let frozen_run = frozen_run(&path, arm_name, archive_dir, flags, &entries, pilot)?;
        announce_frozen(&frozen_run);
        (frozen_run.entries, frozen_run.plan, Some(frozen_run.frozen))
    } else {
        if arm_name.is_some() {
            return Err("--arm selects an arm of a --plan, and no --plan was given".to_string());
        }
        if pilot {
            return Err(
                "--pilot runs the reduced scope a frozen protocol declares, and an ad-hoc plan has no \
                 frozen scope. Give --plan protocols/<id>.json."
                    .to_string(),
            );
        }
        let defaults = harness::Plan::default();
        (
            select(&only, &entries)?,
            harness::Plan {
                budgets: if budgets.is_empty() {
                    defaults.budgets
                } else {
                    budgets
                },
                strategies,
                seeds,
                grid,
                numerical_every,
                differential_every,
                ablate,
                archive_dir,
                ..harness::Plan::default()
            },
            None,
        )
    };
    let grid = plan.grid;

    // A corpus that has not been verified cannot produce a measurement, so the check runs first and
    // a failure stops the run rather than being noted afterwards.
    let problems = corpus::verify(&selected, grid);
    if !problems.is_empty() {
        eprintln!("ground truth does not hold, refusing to measure against it:");
        for p in &problems {
            eprintln!("  {p}");
        }
        return Ok(1);
    }
    // The corpus-quality gate is enforced rather than advisory. An entry that duplicates a mechanism,
    // sits at an unclaimed difficulty, or leaves a discrete value unclaimed produces rows that look
    // like data and are not — and a sweep is the expensive place to find that out.
    //
    // It runs over the whole corpus and not over the selection, because the properties it checks are
    // corpus-wide: an entry's difficulty rung names another entry, and a duplicate is a duplicate of
    // something. Auditing only the selection would refuse a `--only` run because the entry that pins
    // its difficulty was left out of it — which is the pilot's first lesson, and the wrong reason.
    // The stricter reading is the honest one: a subset of a corpus that is not sound is not sound
    // either, and the sweep inherits whatever the corpus got wrong.
    let unfit = crate::audit::audit(&entries, grid);
    if !unfit.is_empty() {
        eprintln!("the corpus fails its own audit, refusing to measure against it:");
        for p in &unfit {
            eprintln!("  {p}");
        }
        return Ok(1);
    }

    // Before the guard can be exact, the plan has to know which measurement it is. The identity digests
    // the plan section and the entry list and nothing else, so stating it here cannot change what is
    // measured -- it only says, in the bytes each archive writes, which measurement those bytes are.
    plan.provenance = harness::Provenance {
        protocol: frozen.as_ref().map(|f| f.id.clone()),
        arm: frozen.as_ref().map(|f| f.arm.clone()),
        protocol_digest: frozen.as_ref().and_then(|f| f.protocol_digest.clone()),
        // Carried into every archive so a pilot's bytes say in their own manifest that they are not
        // the experiment's, beside the identity that already differs from it.
        pilot: frozen.as_ref().is_some_and(|f| f.pilot),
        measurement_identity: Some(harness::run_identity(&plan, &selected)),
    };

    // An archive is the bytes a reported number is later opened from, and `archive_name` does not name
    // the experiment, so a run whose archives would sit on another measurement's is refused here — before
    // a single campaign runs, and before the warning `sweep` prints has replaced anything.
    archive_namespace_guard(&plan, &selected)?;

    let sweeps = harness::run_corpus(&selected, &plan);
    report_run(program, &plan, frozen.as_ref(), &sweeps, &selected);

    write_results(&sweeps, &selected, &plan, out_dir, frozen.as_ref())
}

/// What a finished run says about itself, in the one sentence its plan can support.
///
/// A protocol arm and an ad-hoc ablation arm both have a single arm, so the strategy verdict would be
/// a sentence about a comparison that did not happen; and the strategy verdict itself is only correct
/// for a plan that measured more than one strategy.
fn report_run(
    program: &str,
    plan: &harness::Plan,
    frozen: Option<&harness::Frozen>,
    sweeps: &[harness::Sweep],
    selected: &[corpus::Entry],
) {
    for s in sweeps {
        outln!("{}", s.row());
    }
    outln!();
    match (frozen, plan.ablate.is_empty()) {
        (Some(frozen), _) => outln!(
            "protocol {} arm {} — this file is one arm of a frozen comparison, not a strategy \
             verdict. Compare it against the protocol's full arm with `{program} e2 \
             <full-results.json> <this file>`.",
            frozen.id,
            frozen.arm
        ),
        (None, true) => out!(
            "{}",
            harness::verdict(sweeps, &|id: &str| {
                selected
                    .iter()
                    .find(|e| e.id() == id)
                    .map(|e| e.truth.clone())
            })
        ),
        (None, false) => {
            // The strategy verdict is the wrong sentence for an arm whose only difference from the run
            // beside it is the evidence it was allowed to keep: it would read "adaptive resolved,
            // neither baseline did" about an experiment with one arm. The ablation-aware line says
            // what this file is and how to compare it, which is the question the caller actually has.
            let silenced = plan
                .ablate
                .iter()
                .copied()
                .map(aporia_evidence::Channel::name)
                .collect::<Vec<_>>()
                .join(",");
            outln!(
                "ablation arm: silenced {silenced}. This file is one arm of an ablation comparison, \
                 not a strategy comparison — compare it against the full arm's results with \
                 `{program} e2 <full-results.json> <this file>`"
            );
        }
    }
}

/// The flags that decide *what* a run measures, as opposed to where its bytes land. Beside `--plan`
/// they are refused rather than honoured: a pre-registration that can be overruled from the command
/// line is not a pre-registration.
const FROZEN_OVERRIDES: [&str; 8] = [
    "--budgets",
    "--strategies",
    "--seeds",
    "--grid",
    "--only",
    "--ablate",
    "--numerical-every",
    "--differential-every",
];

/// The corpus rows one command will measure.
fn select(only: &[String], entries: &[corpus::Entry]) -> Result<Vec<corpus::Entry>, String> {
    let selected: Vec<_> = entries
        .iter()
        .filter(|e| only.is_empty() || only.contains(&e.id()))
        .cloned()
        .collect();
    if selected.is_empty() {
        return Err("no corpus entry matched the selection".to_string());
    }
    Ok(selected)
}

/// What a `--plan` command resolves to.
struct FrozenRun {
    entries: Vec<corpus::Entry>,
    plan: harness::Plan,
    frozen: harness::Frozen,
    arms: usize,
    /// What the instrument noticed about the corpus the file named, which is printed rather than
    /// refused: see [`frozen_run`]'s asymmetry between an entry claimed resolvable and an entry
    /// expected to be unresolvable.
    notes: Vec<String>,
}

/// What a `--plan` command means: the file's plan, one arm chosen by name, the entries the file
/// names, and the provenance that says which protocol and arm produced the numbers.
///
/// An entry the protocol names and the corpus lacks is an error rather than a smaller run: a
/// measurement taken over nine of seventeen entries is a different experiment, and the file that
/// froze it says seventeen.
/// Say what a frozen run decided to measure, before it measures it — including whether it is the
/// pilot the freeze scoped rather than the experiment.
fn announce_frozen(run: &FrozenRun) {
    outln!(
        "protocol {} arm {} — {} entries, {} arm(s) frozen, budgets {:?}, seeds {:?}",
        run.frozen.id,
        run.frozen.arm,
        run.entries.len(),
        run.arms,
        run.plan.budgets,
        run.plan.seeds
    );
    if run.frozen.pilot {
        outln!("  PILOT RUN: the reduced scope this protocol froze, not the experiment");
    }
    outln!("{}", announce_axes(&run.plan));
    // The protocol's rows, and what the instrument noticed about them on the way in.
    for note in &run.notes {
        outln!("  note: {note}");
    }
}

fn frozen_run(
    path: &str,
    arm: Option<String>,
    archive_dir: PathBuf,
    flags: &[String],
    entries: &[corpus::Entry],
    pilot: bool,
) -> Result<FrozenRun, String> {
    if let Some(flag) = FROZEN_OVERRIDES
        .iter()
        .find(|flag| flags.iter().any(|a| a == *flag))
    {
        return Err(format!(
            "{flag} cannot be used with --plan. The protocol file is the definition that was frozen \
             before this corpus existed, and overriding a piece of it from the command line is what \
             --plan exists to make impossible. Drop --plan to run an ad-hoc plan."
        ));
    }
    let protocol = harness::Protocol::load(&PathBuf::from(path))?;
    // The arm is chosen by name or the run does not happen: a file with eleven arms does not say
    // which measurement was wanted, and defaulting to the full instrument would let a run claim to
    // be an ablation arm it was not. `Protocol::arm` names the arms that do exist when the one
    // asked for is not among them.
    let (mut plan, frozen, scope) = match arm {
        Some(text) => {
            if pilot {
                let (plan, scope, frozen) = protocol.pilot(&text)?;
                (plan, frozen, scope)
            } else {
                let (plan, frozen) = protocol.arm(&text)?;
                let scope = protocol.entries.clone();
                (plan, frozen, scope)
            }
        }
        None => {
            return Err(format!(
                "--plan needs --arm, because a protocol with more than one arm does not say which \
                 measurement is wanted. {} has: {}",
                protocol.id,
                protocol.arm_names().join(", ")
            ));
        }
    };
    plan.archive_dir = archive_dir;
    let missing: Vec<&String> = scope
        .iter()
        .filter(|name| !entries.iter().any(|e| e.id() == **name))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "protocol {} names entries the corpus does not have: {}",
            protocol.id,
            missing
                .iter()
                .map(|name| (*name).as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let selected: Vec<_> = entries
        .iter()
        .filter(|e| scope.iter().any(|name| *name == e.id()))
        .cloned()
        .collect();
    let notes = reachability_gate(&protocol, &selected, &plan)?;
    Ok(FrozenRun {
        entries: selected,
        plan,
        frozen,
        arms: protocol.arms.len(),
        notes,
    })
}

/// Check a frozen protocol's claims about what its corpus can resolve, against the arithmetic the
/// instrument performs rather than the prose the file was written with.
///
/// Refused, by name and with the numbers behind it:
///
/// - an entry the file lists as resolvable that no permitted leaf could enclose. This is the mistake
///   0038 found in 0037: a safety condition scored on rows whose localisation was unreachable for
///   geometry, which a trust rule cannot fix and a reader cannot tell from a failed row.
/// - an entry the instrument cannot classify at all — no model, or a partition too deep to enumerate.
///   An unclassified row is not a row that passed.
///
/// Not refused, but reported: an entry the file expects to be unresolvable that the instrument finds
/// enclosed. That asymmetry is deliberate. A control the atlas can reach is news about 0038's account,
/// and refusing the run for it would let the experiment's control set be edited by the reading the
/// experiment was written to test.
///
/// A schema-1 protocol states no such lists, and its committed rows are not re-sorted by a rule that
/// did not exist when they were measured: the gate is inert for those files, which is what lets the
/// reproduction gate run them unchanged.
fn reachability_gate(
    protocol: &harness::Protocol,
    selected: &[corpus::Entry],
    plan: &harness::Plan,
) -> Result<Vec<String>, String> {
    let mut policy = plan.trust.policy();
    // The same policy the run labels with, assembled the same way `Plan::config` assembles it. The
    // reachability classes do not read either field today — enclosure is a question about the depth cap,
    // not about certification — and a gate that reconstructed a *near* copy of the measured policy
    // would be one new field away from classifying a run the instrument never made.
    policy.resolution = plan.resolution;
    policy.certify_share = plan.certify_share;
    let mut notes = Vec::new();
    let mut refused: Vec<String> = Vec::new();
    for entry in selected {
        let reach = crate::reach::reach(entry, &policy);
        let claimed = protocol.resolvable.contains(&reach.entry);
        let expected_unreachable = protocol.sub_granular.contains(&reach.entry);
        if protocol.control.contains(&reach.entry) {
            // An entry the file names a control declares no region, so there is nothing for a leaf to
            // enclose and the reachability question does not arise. What has to hold about it instead —
            // that `control` is set and no region is declared — is a claim about the record, and the
            // corpus audit refuses it there. Skipping the classification check is not skipping the
            // entry: it stays in `entries.run` and is measured by every arm like any other row.
            continue;
        }
        if !claimed && !expected_unreachable && protocol.resolvable.is_empty() {
            // A file with no resolvable set makes no claim to check.
            continue;
        }
        if claimed {
            if !reach.class.resolvable() {
                refused.push(format!(
                    "{} is listed as resolvable and the atlas cannot enclose it: {}",
                    reach.entry,
                    unresolvable_reason(&reach)
                ));
            }
            continue;
        }
        // Not claimed as resolvable. An entry the instrument cannot classify at all is a refusal
        // whatever the file expected: an unclassified row is not a row that passed.
        if matches!(
            reach.class,
            crate::reach::Class::Uncappable | crate::reach::Class::NoModel
        ) {
            refused.push(format!(
                "{} cannot be classified by the reachability check at all: {}. An entry whose \
                 resolvability is unknown is not an entry that passed.",
                reach.entry,
                unresolvable_reason(&reach)
            ));
        } else if expected_unreachable && reach.class.resolvable() {
            notes.push(format!(
                "{} is listed as sub-granular and the atlas can enclose it: reported, not refused, \
                 because a control the instrument reaches is a finding about the account that \
                 expected it",
                reach.entry
            ));
        }
    }
    if !refused.is_empty() {
        return Err(format!(
            "protocol {} names entries its own corpus cannot answer:\n  {}",
            protocol.id,
            refused.join("\n  ")
        ));
    }
    Ok(notes)
}

/// The arithmetic behind a reachability refusal, spelled out so the message is actionable rather than
/// a label: which class, how close the best permitted leaf came to the bar the metric scores on, how
/// many candidate leaves existed and how many were measured, and how fine the finest leaf the depth
/// cap permits actually is. A reader who disagrees with a class has the numbers to recompute it from.
#[must_use]
fn unresolvable_reason(reach: &crate::reach::Reach) -> String {
    let finest = reach
        .regions
        .first()
        .and_then(|r| {
            r.finest_leaf_share
                .iter()
                .copied()
                .reduce(f64::min)
                .map(|w| format!("{w:.6}"))
        })
        .unwrap_or_else(|| "not enumerated".to_string());
    format!(
        "class {}, best envelope share {:.6} of a leaf against a bar of {}, best declared share \
         {:.6}, {} of {} candidate leaf(s) measured, {} permitted leaf/leaves at depth cap {}, \
         finest permitted leaf {} of the axis",
        reach.class.name(),
        reach
            .regions
            .iter()
            .map(|r| r.best_envelope_share)
            .fold(0.0f64, f64::max),
        crate::metrics::LOCALISATION_BAR,
        reach
            .regions
            .iter()
            .map(|r| r.best_declared_share)
            .fold(0.0f64, f64::max),
        reach.regions.iter().map(|r| r.examined).sum::<usize>(),
        reach.regions.iter().map(|r| r.candidates).sum::<usize>(),
        reach.permitted_cells,
        reach.max_depth,
        finest,
    )
}

/// The fields where a written archive and a pending run disagree, over the keys both state.
///
/// Recursing over the intersection rather than comparing two documents whole is the same history rule
/// [`harness::Plan::from_json`] reads an omitted `trust` by: a key an older manifest does not carry is a
/// key that did not exist when it was written, not a difference in what was measured. This build added
/// `trust`, `min_channels_required` and `blocks_non_finite` to the recorded atlas block, so a
/// byte-for-byte comparison would refuse to re-run E1.x's own archive — a refusal with nothing behind it
/// but a wider provenance statement.
fn shared_differences(
    written: &aporia_store::Json,
    pending: &aporia_store::Json,
    path: &str,
    out: &mut Vec<String>,
) {
    match (written, pending) {
        (aporia_store::Json::Obj(left), aporia_store::Json::Obj(right)) => {
            for (key, value) in left {
                if let Some((_, other)) = right.iter().find(|(name, _)| name == key) {
                    shared_differences(value, other, &format!("{path}.{key}"), out);
                }
            }
        }
        // Anything that is not a pair of objects is compared whole. `silenced` is the mask, and a mask
        // in a different order is the same arm but a different claim about what was withheld.
        (a, b) if a != b => out.push(path.to_string()),
        _ => {}
    }
}

/// Refuse a run that would write its archives over a differently-configured measurement.
///
/// [`harness::archive_name`] encodes the axes a plan moves — entry, strategy, seed, mask and trust rule —
/// and not the experiment, because when it was written one protocol's arms were the only thing that could
/// collide. E1.3b breaks that assumption: its `full-current-trust` arm shares an entry, a seed, a
/// strategy, an empty mask and the current rule with E1.x's committed `full` arm, so the two ask for the
/// same three directories at the three control entries, at a different largest budget. Replacing them
/// would destroy the bytes a published number is opened from, and nothing in the repository would notice,
/// because the replacement archive is self-consistent — it digests its own artefacts and replays its own
/// records. So the runner looks before it measures.
///
/// Two comparisons are made, in order of exactness. First the identity: an archive written by this build
/// records the measurement identity of the run that made it, so a directory can be recognised for what it
/// is, the same measurement is a rerun (which [`harness::sweep`] already warns about while writing the
/// same bytes again), and a different one is refused. An archive that predates that record cannot be
/// shown to belong to this measurement, and is refused with its own name in the message rather than
/// replaced on an assumption. Then the configuration, which still catches a rate, a mask or a scale rule
/// that a *different* identity would not have had to be recorded to differ.
///
/// The namespace itself is not re-derived from the experiment, and that is a deliberate half-measure:
/// moving where committed archives live would break the readers that open a published number's archive
/// today, so separation is enforced at the door instead of encoded in the path. What the door now checks
/// is the whole identity of a measurement, which is the thing the path could not express.
pub fn archive_namespace_guard(
    plan: &harness::Plan,
    entries: &[corpus::Entry],
) -> Result<(), String> {
    if plan.archive_dir.as_os_str().is_empty() {
        return Ok(()); // nothing is archived, so nothing can be replaced
    }
    // The archived campaign is the one at the largest budget and the first seed — see the `archiving`
    // condition in `harness::sweep`. A guard that looked at any other pair would be checking directories
    // that are never written.
    let (Some(&seed), Some(&budget)) = (plan.seeds.first(), plan.budgets.last()) else {
        return Ok(());
    };
    for strategy in &plan.strategies {
        for entry in entries {
            let dir = plan
                .archive_dir
                .join(harness::archive_name(entry, plan, *strategy, seed));
            let manifest = dir.join("manifest.json");
            if !manifest.exists() {
                continue;
            }
            let text = std::fs::read_to_string(&manifest)
                .map_err(|e| format!("{}: {e}", manifest.display()))?;
            let written = aporia_store::Json::parse(&text)
                .map_err(|e| format!("{} is not JSON: {e}", manifest.display()))?;
            // Read it as a manifest rather than as a bag of keys, twice over: the identity comes from
            // the type that owns the note list, and an archive that is not an archive under this
            // tool's schema is refused here instead of being skipped as though it held nothing.
            let record = aporia_store::Manifest::from_json(&written)
                .map_err(|e| format!("{} is not a readable manifest: {e}", manifest.display()))?;
            // The exact test first: does the directory say which measurement it holds? A manifest from
            // this build records the identity of the run that wrote it, so a comparison is a fact rather
            // than an inference, and two runs whose arms share an entry, a strategy, a seed, a mask, a
            // trust rule and a scale rule still cannot be mistaken for each other if their plans digest
            // differently. An archive that predates that record cannot be shown to belong to this
            // measurement, and replacing evidence on that assumption is the failure mode the guard exists
            // for -- so it is refused by name, with the reason, rather than read charitably.
            let written_identity = record.measurement_identity();
            match (
                written_identity,
                plan.provenance.measurement_identity.as_deref(),
            ) {
                (None, _) => {
                    return Err(format!(
                        "{} holds an archive that records no measurement identity: it predates the point at which an archive could name the measurement it belongs to, so nothing here can prove this run would reproduce it rather than replace it. Pass --archive DIR to give this experiment its own namespace.",
                        dir.display()
                    ));
                }
                (Some(w), Some(p)) if w != p => {
                    return Err(format!(
                        "{} belongs to measurement {w}, and this run is measurement {p}. A directory name carries the entry, the strategy, the seed and the axes an arm states, not the experiment, so this is where two protocols that share those five are told apart. Pass --archive DIR.",
                        dir.display()
                    ));
                }
                // Same identity (a rerun of the measurement the directory already holds), or a caller
                // that recorded none: the configuration compare below still stands, and it is the check
                // that catches a threshold an identity would not have had to be recorded to differ over.
                _ => {}
            }
            let Some(config) = written.get("config") else {
                return Err(format!(
                    "{} holds a manifest that records no configuration, so this run cannot tell whether \
                     it would be replacing the measurement that directory belongs to",
                    manifest.display()
                ));
            };
            let pending = plan.config(*strategy, budget, seed).json();
            let mut differences = Vec::new();
            shared_differences(config, &pending, "config", &mut differences);
            if !differences.is_empty() {
                return Err(format!(
                    "{} already holds an archive configured differently from this run: {} differ. \
                     `archive_name` names the entry, strategy, seed, mask and rule but not the \
                     experiment, so two protocols whose arms share those five ask for one directory. The \
                     bytes a published number is opened from would be replaced by a run that means \
                     something else; pass --archive DIR to give this measurement its own namespace.",
                    dir.display(),
                    differences.join(", ")
                ));
            }
        }
    }
    Ok(())
}

/// What this build recorded about where the measurement happened. Provenance for the numbers, and
/// deliberately not part of their identity: the same plan measured elsewhere is the same experiment.
fn measurement_environment() -> Environment {
    let mut environment = Environment::current()
        .with_toolchain()
        .with_source_version();
    environment.notes.push((
        "gpu".to_string(),
        "no NVIDIA device on this machine, so no CUDA path was measured".to_string(),
    ));
    environment.notes.push((
        "corpus".to_string(),
        crate::corpus_root().display().to_string(),
    ));
    environment
}

/// Write the results document, under the name the measurement itself determines.
///
/// A rerun of a plan that was already measured is refused rather than written twice, because two files
/// with the same numbers and different names invite a reader to compare them, and silently replacing
/// one published number with another is how a measurement stops being evidence. `--out` to a fresh
/// directory is the way to keep both.
fn write_results(
    sweeps: &[harness::Sweep],
    selected: &[corpus::Entry],
    plan: &harness::Plan,
    out_dir: Option<PathBuf>,
    frozen: Option<&harness::Frozen>,
) -> Result<i32, String> {
    let results = harness::results_json(sweeps, selected, plan, &measurement_environment(), frozen);
    let dir = out_dir.unwrap_or_else(crate::results_dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let identity = harness::results_identity(&results)
        .ok_or("the results document carries no plan or entries, so it cannot be named")?;
    let path = dir.join(format!("results-{identity}.json"));
    if path.exists() {
        return Err(format!(
            "{} already holds this measurement (identity {identity}). The plan, the strategies, the \
             seeds and the ground truth are identical, so a second run could only differ in wall_ms; \
             pass --out DIR to keep both.",
            path.display()
        ));
    }
    std::fs::write(&path, results.to_pretty()).map_err(|e| format!("{}: {e}", path.display()))?;
    outln!(
        "\nresults written to {}  identity {identity}",
        path.display()
    );
    Ok(0)
}

fn parse_budgets(items: &[String]) -> Result<Vec<u64>, String> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for text in items {
        let v = text
            .parse::<u64>()
            .map_err(|_| format!("--budgets needs numbers, got {text}"))?;
        if v == 0 {
            return Err("a budget of zero evaluates nothing".to_string());
        }
        out.push(v);
    }
    out.sort_unstable();
    Ok(out)
}

fn parse_strategies(items: &[String]) -> Result<Vec<Strategy>, String> {
    if items.is_empty() {
        return Ok(Strategy::ALL.to_vec());
    }
    items
        .iter()
        // The enum parses its own names, so the harness and `aporia bench` cannot drift into two
        // vocabularies for one strategy — which is what `halton` was, accepted here in one reader of
        // `Strategy` and refused in the other.
        .map(|text| {
            Strategy::parse(text).ok_or_else(|| {
                format!(
                    "unknown strategy {text:?}; this tool knows {}",
                    Strategy::names().join(", ")
                )
            })
        })
        .collect()
}

fn parse_seeds(items: &[String]) -> Result<Vec<u64>, String> {
    if items.is_empty() {
        return Ok(vec![1]);
    }
    items
        .iter()
        .map(|text| {
            text.parse::<u64>()
                .map_err(|_| format!("--seeds needs numbers, got {text}"))
        })
        .collect()
}

pub fn run_verdict(flags: &[String]) -> Result<i32, String> {
    // The path is a positional argument here, unlike every other flag in this tool, because
    // `verdict <file>` is what a person types when they want to read a run back.
    let Some(path) = flags.first().cloned() else {
        return Err("verdict needs a results file".to_string());
    };
    if flags.len() > 1 {
        return Err(format!(
            "verdict takes one argument, got {}",
            flags.join(" ")
        ));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let value = aporia_store::Json::parse(&text).map_err(|e| format!("{path}: {e}"))?;
    let Some(sweeps) = value.get("sweeps").and_then(aporia_store::Json::as_array) else {
        return Err(format!("{path} has no sweeps section"));
    };
    // The file's own name is the measurement's identity, so a results file written before the field
    // existed can still be asked "which experiment are you" -- the answer comes from the schema, plan
    // and entries recorded inside it, not from the filename it happens to have.
    if let Some(identity) = harness::results_identity(&value) {
        let recorded = value.get("identity").is_some();
        outln!(
            "identity  {identity}  {}",
            if recorded {
                "(as written)"
            } else {
                "(derived from the schema, plan and entries it records)"
            }
        );
    }
    for s in sweeps {
        let entry = s
            .get("entry")
            .and_then(aporia_store::Json::as_str)
            .unwrap_or("?");
        let strategy = s
            .get("strategy")
            .and_then(aporia_store::Json::as_str)
            .unwrap_or("?");
        let budget = |k: &str| s.get(k).and_then(aporia_store::Json::as_u64);
        outln!(
            "{entry:<34} {strategy:<11} detect {:>6}  localise {:>6}  clean {:>6}",
            text_of(budget("detected_at_budget")),
            text_of(budget("localised_at_budget")),
            text_of(budget("clean_at_budget")),
        );
    }
    Ok(0)
}

/// Measure where each parameter's own rule flips. The numbers this prints are what a `truth.json`
/// boundary should quote, so a corpus entry's ground truth comes out of the model rather than from
/// somebody's algebra on a napkin.
pub fn run_scan(flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let samples = match args.value("--samples")? {
        Some(text) => text
            .parse::<usize>()
            .map_err(|_| format!("--samples needs a number, got {text}"))?,
        None => 2000,
    };
    args.reject_unknown()?;
    let Some(selector) = flags.first().cloned() else {
        return Err("scan needs an entry, e.g. scan ode/euler_decay".to_string());
    };
    let entries = load_corpus()?;
    let Some(entry) = entries.iter().find(|e| e.id() == selector) else {
        return Err(format!("no corpus entry {selector}"));
    };
    let Some(model) = entry.model.as_ref() else {
        return Err(format!("{} does not compile", entry.id()));
    };
    outln!(
        "{}: fault {}, {} declared region(s)",
        entry.id(),
        entry.truth.fault,
        entry.truth.regions.len()
    );
    for (axis, p) in model.params.iter().enumerate() {
        let crossings = corpus::scan_axis(model, axis, samples, 1e-6);
        // Only the outermost crossings are printed: a cancellation boundary is quantised by
        // floating-point granularity, so it flickers over a wide band, and the list is thousands
        // long. The first and last are the ones a declaration needs.
        let shown: Vec<String> = match crossings.len() {
            0 => Vec::new(),
            n if n <= 6 => crossings.iter().map(|c| format!("{c}")).collect(),
            n => {
                let mut v = vec![format!("{}", crossings[0]), format!(".. {n} crossings ..")];
                v.push(format!("{}", crossings[n - 1]));
                if n > 6 {
                    v.push(format!("last three: {:?}", &crossings[n - 3..]));
                }
                v
            }
        };
        outln!("  {:<8} crossings {shown:?}", p.name);
        for (i, declared) in entry.truth.boundaries.iter().enumerate() {
            if declared.axis != p.name {
                continue;
            }
            let nearest = crossings
                .iter()
                .map(|c| (c - declared.at).abs())
                .fold(f64::INFINITY, f64::min);
            outln!(
                "      boundary {i} declared at {} with tolerance {}: nearest measured crossing is {nearest:.6} away",
                declared.at,
                declared.tolerance
            );
        }
    }
    Ok(0)
}

/// One run, printed in full: the atlas, the bands, the findings and where the risk landed.
pub fn run_explain(flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let budget = match args.value("--budget")? {
        Some(t) => t
            .parse::<u64>()
            .map_err(|_| format!("--budget needs a number, got {t}"))?,
        None => 640,
    };
    let strategy = match args.value("--strategy")? {
        Some(t) => parse_strategies(&[t])?,
        None => vec![aporia_search::Strategy::Adaptive],
    };
    let seed = match args.value("--seed")? {
        Some(t) => t
            .parse::<u64>()
            .map_err(|_| format!("--seed needs a number, got {t}"))?,
        None => 1,
    };
    args.reject_unknown()?;
    let Some(selector) = flags.first().cloned() else {
        return Err(
            "explain needs an entry, e.g. explain electromagnetics/rlc_resonance".to_string(),
        );
    };
    let entries = load_corpus()?;
    let Some(entry) = entries.iter().find(|e| e.id() == selector) else {
        return Err(format!("no corpus entry {selector}"));
    };
    let plan = harness::Plan {
        budgets: vec![budget],
        ..Default::default()
    };
    match harness::explain(entry, &plan, strategy[0], seed) {
        Some(text) => {
            out!("{text}");
            Ok(0)
        }
        None => Err(format!("{} cannot be run", entry.id())),
    }
}

fn text_of(value: Option<u64>) -> String {
    value.map_or_else(|| "-".to_string(), |v| v.to_string())
}

/// Compare ablation arms against the full arm, from committed results files.
///
/// The files are the source of truth rather than the console: every number printed here was read
/// back out of a document the harness wrote, so the comparison a researcher quotes months later is
/// the one the files support. The first path is the full arm; every later path is paired against
/// it, and a document that was not the same experiment with a different mask is refused.
pub fn run_e2(flags: &[String]) -> Result<i32, String> {
    let mut args = Args::new(flags);
    let machine = args.flag("--json");
    args.reject_unknown()?;
    let paths = args.items.clone();
    if paths.len() < 2 {
        return Err(
            "e2 needs the full arm's results file and at least one arm to compare with it"
                .to_string(),
        );
    }
    let mut arms = Vec::new();
    for path in &paths {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let value = aporia_store::Json::parse(&text).map_err(|e| format!("{path}: {e}"))?;
        arms.push(crate::e2::Arm::from_document(path, &value)?);
    }
    let (full, rest) = arms
        .split_first()
        .expect("at least two paths were checked above");
    let mut comparisons = Vec::new();
    for arm in rest {
        comparisons.push(crate::e2::compare(full, arm)?);
    }
    if machine {
        outln!("{}", crate::e2::to_json(&comparisons).to_pretty());
    } else {
        out!("{}", crate::e2::report(full, &comparisons));
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::text_arguments;
    use std::ffi::OsString;

    fn os(words: &[&str]) -> Vec<OsString> {
        words.iter().map(OsString::from).collect()
    }

    #[test]
    fn ordinary_arguments_pass_through_unchanged() {
        assert_eq!(
            text_arguments(os(&["run", "model.ap", "--budget", "10"])),
            Ok(vec![
                "run".to_string(),
                "model.ap".to_string(),
                "--budget".to_string(),
                "10".to_string()
            ])
        );
        assert_eq!(text_arguments(os(&[])), Ok(Vec::new()));
    }

    #[cfg(unix)]
    #[test]
    fn the_first_non_unicode_argument_is_named_by_position() {
        use std::os::unix::ffi::OsStringExt;
        let mut raw = os(&["run"]);
        raw.push(OsString::from_vec(b"\xff.ap".to_vec()));
        raw.push(OsString::from_vec(b"\xfe".to_vec()));
        let error = text_arguments(raw).expect_err("not Unicode");
        assert!(error.starts_with("argument 2 ("), "{error}");
        assert!(error.contains("is not valid Unicode"), "{error}");
    }
}
