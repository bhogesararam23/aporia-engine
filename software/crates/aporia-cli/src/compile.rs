//! `aporia compile` writes a model out as C, and with `--check` builds it and sets it against the interpreter
//! (#289). `aporia flags` builds the same arithmetic, or a program of one's own, with one set of compiler flags
//! after another, and says which of them change a verdict, and where (#290).

use aporia_adapter::{Program, ProgramSpec};
use aporia_ir::{Domain, Model, NumType};
use aporia_runtime::c::{self, Row};
use aporia_runtime::{ExecConfig, Executor};
use aporia_verdict::model::{Exit, load_model};
use aporia_verdict::refuse::unknown_flag;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The builds that `--check` compares with the model.
const CHECKED: &[&str] = &["-O0", "-O2", "-O3 -ffp-contract=fast -march=native"];

/// The builds that `flags` tries, the most careful first.
const TRIED: &[&str] = &[
    "-O0",
    "-O2",
    "-O2 -ffp-contract=off",
    "-O2 -ffp-contract=fast -march=native",
    "-O3 -march=native",
    "-O2 -ffast-math",
    "-O3 -march=native -ffast-math",
];

const SAMPLES: usize = 3000;

/// How long a program of one's own may take over one answer.
const ANSWER_MS: u64 = 10_000;

/// What stops a command, and what the process then exits with.
struct Stop(Exit, String);

fn usage(why: impl Into<String>) -> Stop {
    Stop(Exit::Usage, why.into())
}

#[derive(Default)]
struct Options {
    file: Option<String>,
    to: Option<String>,
    check: bool,
    model: Option<String>,
    compilers: Vec<Vec<String>>,
    runner: Vec<String>,
    samples: Option<usize>,
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn options(args: &[String], known: &str) -> Result<Options, Stop> {
    let mut options = Options::default();
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        if !arg.starts_with('-') {
            if options.file.replace(arg.clone()).is_some() {
                return Err(usage("one file at a time"));
            }
            continue;
        }
        if !known.split(' ').any(|flag| flag == arg) {
            return Err(usage(unknown_flag(arg, known)));
        }
        if arg == "--check" {
            options.check = true;
            continue;
        }
        let value = left
            .next()
            .ok_or_else(|| usage(format!("`{arg}` needs a value")))?;
        match arg.as_str() {
            "-o" => options.to = Some(value.clone()),
            "--model" => options.model = Some(value.clone()),
            "--run" => options.runner = words(value),
            "--samples" => {
                let many = value.parse().ok().filter(|&n| (1..=1_000_000).contains(&n));
                options.samples = Some(
                    many.ok_or_else(|| usage("`--samples` needs a number from 1 to 1000000"))?,
                );
            }
            _ => {
                let command = words(value);
                if command.is_empty() {
                    return Err(usage("`--cc` needs a command"));
                }
                options.compilers.push(command);
            }
        }
    }
    Ok(options)
}

/// The first line of what a compiler says it is, if it is there.
fn version(command: &[String]) -> Option<String> {
    let output = Command::new(&command[0])
        .args(&command[1..])
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned(),
    )
}

/// The compilers named, or the ones found here, each with what it says it is.
fn compilers(
    named: &[Vec<String>],
    plus_plus: bool,
) -> Result<Vec<(String, Vec<String>, String)>, Stop> {
    let known =
        |command: &[String]| version(command).map(|v| (command.join(" "), command.to_vec(), v));
    if !named.is_empty() {
        return named
            .iter()
            .map(|command| {
                known(command).ok_or_else(|| {
                    usage(format!(
                        "`{}` is not a compiler that runs here",
                        command.join(" ")
                    ))
                })
            })
            .collect();
    }
    let (usual, last) = if plus_plus {
        (["g++", "clang++"], "c++")
    } else {
        (["gcc", "clang"], "cc")
    };
    let mut found: Vec<_> = usual
        .iter()
        .filter_map(|name| known(&words(name)))
        .collect();
    if found.is_empty() {
        found.extend(known(&words(last)));
    }
    if found.is_empty() {
        return Err(usage(format!(
            "no compiler found here ({}, {last}); name one with --cc",
            usual.join(", ")
        )));
    }
    Ok(found)
}

/// A folder for what is built, which goes when the command is done.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Result<Self, Stop> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let path =
            std::env::temp_dir().join(format!("aporia-build-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&path)
            .map_err(|e| Stop(Exit::Input, format!("cannot make {}: {e}", path.display())))?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One way of building, and one compiler to do it.
struct Build {
    label: String,
    command: Vec<String>,
}

/// Each set of flags with each compiler. `-march=native` is there for the fused multiply-add of x86-64, and is left
/// out on other processors, which have it or not whatever is said, and for a program that runs through `--run`,
/// which is not built for the processor of this machine.
fn builds(compilers: &[(String, Vec<String>, String)], flags: &[&str], cross: bool) -> Vec<Build> {
    let mut sets: Vec<Vec<String>> = Vec::new();
    for set in flags {
        let mut set = words(set);
        if cross || !cfg!(target_arch = "x86_64") {
            set.retain(|flag| flag != "-march=native");
        }
        if !sets.contains(&set) {
            sets.push(set);
        }
    }
    sets.iter()
        .flat_map(|set| {
            compilers.iter().map(move |(name, command, _)| Build {
                label: format!("{name} {}", set.join(" ")),
                command: command.iter().chain(set).cloned().collect(),
            })
        })
        .collect()
}

fn make(build: &Build, source: &Path, to: &Path) -> Result<(), String> {
    let output = Command::new(&build.command[0])
        .args(&build.command[1..])
        .arg(source)
        .arg("-o")
        .arg(to)
        .arg("-lm")
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    let line = said
        .lines()
        .find(|l| l.contains("error"))
        .or_else(|| said.lines().next());
    Err(line.unwrap_or("the compiler failed").to_owned())
}

/// The command line that starts what was built.
fn started(runner: &[String], program: &Path) -> Vec<String> {
    let mut argv = runner.to_vec();
    argv.push(program.to_string_lossy().into_owned());
    argv
}

/// What the program that was built from a model says about each input.
fn ask(model: &Model, argv: &[String], inputs: &[Vec<f64>]) -> Result<Vec<Row>, String> {
    let mut child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let text: String = inputs.iter().map(|x| c::line(x)).collect();
    let stdin = child.stdin.take();
    // From a thread of its own: the program writes while it is still being written to.
    let writer = std::thread::spawn(move || stdin.map(|mut s| s.write_all(text.as_bytes())));
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    let _ = writer.join();
    let rows: Vec<Row> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map_while(|line| c::read(model, line))
        .collect();
    if !output.status.success() || rows.len() != inputs.len() {
        return Err(format!(
            "the program answered {} of {} inputs and ended with {}",
            rows.len(),
            inputs.len(),
            output.status
        ));
    }
    Ok(rows)
}

/// What a program of one's own answers, and what the model's rules say about it.
fn ask_own(model: &Model, argv: Vec<String>, inputs: &[Vec<f64>]) -> Result<Vec<Row>, String> {
    let mut program = Program::new(ProgramSpec::new(argv, ANSWER_MS));
    program
        .start(model.outputs.len())
        .map_err(|e| e.to_string())?;
    let mut rows = Vec::with_capacity(inputs.len());
    for x in inputs {
        let outcome = program.execute(model, x, ExecConfig::default());
        if let Some(failure) = program.failure() {
            return Err(failure.to_string());
        }
        rows.push(
            c::judge(model, x, &outcome.outputs).ok_or("the rules take too long to calculate")?,
        );
    }
    Ok(rows)
}

/// A number as it is written in a model: `1`, not `1.0`.
fn number(v: f64) -> String {
    let text = format!("{v:?}");
    text.strip_suffix(".0").map(str::to_owned).unwrap_or(text)
}

fn at(model: &Model, x: &[f64]) -> String {
    let named: Vec<String> = model
        .params
        .iter()
        .zip(x)
        .map(|(p, v)| format!("{} = {}", p.name, number(*v)))
        .collect();
    named.join(", ")
}

/// A model from a file, with what the front end noticed about it.
fn model_from(path: &str, err: &mut dyn Write) -> Result<Model, Stop> {
    let loaded = load_model(Path::new(path)).map_err(|e| Stop(Exit::Input, e))?;
    for notice in &loaded.notices {
        let _ = writeln!(err, "{notice}");
    }
    Ok(loaded.model)
}

/// The C of a model, and its C with a `main` that reads inputs.
fn written(path: &str, model: &Model) -> Result<(String, String), Stop> {
    let cannot = |why: c::Unsupported| {
        Stop(
            Exit::Input,
            format!("{path} cannot be written out as C: {why}"),
        )
    };
    let source = c::source(model).map_err(cannot)?;
    let driver = c::driver(model).map_err(cannot)?;
    let both = format!("{source}{driver}");
    Ok((source, both))
}

/// Those of these inputs that were not seen before. The ends of a range are drawn over and over, and a count of
/// inputs is a count of different ones.
fn unseen(mut inputs: Vec<Vec<f64>>, seen: &mut HashSet<Vec<u64>>) -> Vec<Vec<f64>> {
    inputs.retain(|x| seen.insert(x.iter().map(|v| v.to_bits()).collect()));
    inputs
}

/// The inputs that the interpreter gets to the end of, and what it says about them.
fn interpreted(model: &Model, inputs: Vec<Vec<f64>>) -> (Vec<Vec<f64>>, Vec<Row>) {
    inputs
        .into_iter()
        .filter_map(|x| c::interpret(model, &x).map(|row| (x, row)))
        .unzip()
}

fn put(out: &mut dyn Write, text: &str) {
    let _ = out.write_all(text.as_bytes());
}

fn check(
    options: &Options,
    model: &Model,
    program: &str,
    out: &mut dyn Write,
) -> Result<Exit, Stop> {
    let compilers = compilers(&options.compilers, false)?;
    let drawn = c::inputs(model, options.samples.unwrap_or(SAMPLES), 1);
    let (inputs, expected) = interpreted(model, unseen(drawn, &mut HashSet::new()));
    let folder = Folder::new()?;
    let source = folder.0.join("model.c");
    std::fs::write(&source, program).map_err(|e| Stop(Exit::Input, e.to_string()))?;
    let mut said = format!("{}: {} inputs\n", c::name(model), inputs.len());
    for (name, _, version) in &compilers {
        let _ = writeln!(said, "  {name} is {version}");
    }
    let mut differing = 0;
    for (i, build) in builds(&compilers, CHECKED, !options.runner.is_empty())
        .iter()
        .enumerate()
    {
        let to = folder.0.join(format!("built{i}"));
        let failed = |why| Stop(Exit::Program, format!("{}: {why}", build.label));
        make(build, &source, &to).map_err(failed)?;
        let rows = ask(model, &started(&options.runner, &to), &inputs).map_err(failed)?;
        match (0..rows.len()).find(|&k| !rows[k].same_bits(&expected[k])) {
            None => {
                let _ = writeln!(said, "  same bits  {}", build.label);
            }
            Some(k) => {
                differing += 1;
                let _ = writeln!(
                    said,
                    "  OTHER      {}  (first at {})",
                    build.label,
                    at(model, &inputs[k])
                );
            }
        }
    }
    said.push_str(if differing == 0 {
        "the same bits as the model in every build\n"
    } else {
        "not the same bits as the model in every build\n"
    });
    put(out, &said);
    Ok(if differing == 0 {
        Exit::Clean
    } else {
        Exit::Suspicious
    })
}

/// Where a build says something else than what it is set against.
#[derive(Default)]
struct Changed {
    /// At how many inputs, and at how many of them it held before and does not now.
    count: usize,
    lost: usize,
    first: Vec<f64>,
    low: Vec<f64>,
    high: Vec<f64>,
}

impl Changed {
    fn add(&mut self, x: &[f64], held: bool) {
        if self.count == 0 {
            self.first = x.to_vec();
            self.low = x.to_vec();
            self.high = x.to_vec();
        }
        self.count += 1;
        self.lost += usize::from(held);
        for ((low, high), v) in self.low.iter_mut().zip(&mut self.high).zip(x) {
            *low = low.min(*v);
            *high = high.max(*v);
        }
    }

    /// Lines about a rule, or nothing if it says the same everywhere.
    fn told(&self, model: &Model, what: &str, against: &str, many: usize) -> String {
        if self.count == 0 {
            return String::new();
        }
        let how = if self.lost == self.count {
            format!("holds {against} and not in this build")
        } else if self.lost == 0 {
            format!("does not hold {against} and does in this build")
        } else {
            format!("is not judged as {against}")
        };
        let region: Vec<String> = model
            .params
            .iter()
            .zip(self.low.iter().zip(&self.high))
            .map(|(p, (low, high))| format!("{} in [{}, {}]", p.name, number(*low), number(*high)))
            .collect();
        format!(
            "  {what} {how}, at {} of {many} inputs\n    for example {}\n    the inputs where it does: {}\n",
            self.count,
            at(model, &self.first),
            region.join(", ")
        )
    }
}

/// What one build says, set against the reference.
struct Difference {
    bits: bool,
    assumed: Changed,
    rules: Vec<Changed>,
}

impl Difference {
    fn new(model: &Model, inputs: &[Vec<f64>], reference: &[Row], built: &[Row]) -> Self {
        let mut difference = Self {
            bits: false,
            assumed: Changed::default(),
            rules: model
                .constraints
                .iter()
                .map(|_| Changed::default())
                .collect(),
        };
        for ((x, before), now) in inputs.iter().zip(reference).zip(built) {
            difference.bits |= !before.same_bits(now);
            if before.meets != now.meets {
                difference.assumed.add(x, before.meets);
            }
            if !(before.meets && now.meets) {
                continue;
            }
            for (k, changed) in difference.rules.iter_mut().enumerate() {
                if before.holds[k] != now.holds[k] {
                    changed.add(x, before.holds[k]);
                }
            }
        }
        difference
    }

    fn verdict(&self) -> bool {
        self.assumed.count > 0 || self.rules.iter().any(|r| r.count > 0)
    }

    fn told(&self, model: &Model, against: &str, many: usize) -> String {
        let mut out = self.assumed.told(model, "what is assumed", against, many);
        for (rule, changed) in model.constraints.iter().zip(&self.rules) {
            out.push_str(&changed.told(model, &format!("`{}`", rule.name), against, many));
        }
        out
    }
}

/// The neighbours of the inputs at which a rule is closest to not holding: that is where a verdict changes first.
fn near_the_rules(model: &Model, inputs: &[Vec<f64>], rows: &[Row]) -> Vec<Vec<f64>> {
    let mut closest: Vec<usize> = Vec::new();
    let pairs = rows.first().map_or(0, |r| r.sides.len());
    for side in 0..pairs.saturating_sub(1) {
        let gap = |k: &usize| {
            let (l, r) = (rows[*k].sides[side], rows[*k].sides[side + 1]);
            (l - r).abs() / r.abs().max(1.0)
        };
        let mut order: Vec<usize> = (0..rows.len()).filter(|k| gap(k).is_finite()).collect();
        order.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
        closest.extend(order.into_iter().take(8));
    }
    closest.sort_unstable();
    closest.dedup();
    let mut out = Vec::new();
    for k in closest {
        for (which, input) in model.params.iter().enumerate() {
            for steps in [-2_i32, -1, 1, 2] {
                let mut x = inputs[k].clone();
                x[which] = if input.ty.num == NumType::I64 {
                    x[which] + f64::from(steps)
                } else {
                    (0..steps.abs()).fold(x[which], |v, _| {
                        if steps > 0 {
                            v.next_up()
                        } else {
                            v.next_down()
                        }
                    })
                };
                let inside = match &input.domain {
                    Domain::Interval { lo, hi } => *lo <= x[which] && x[which] <= *hi,
                    Domain::Choices(of) => of.contains(&x[which]),
                };
                if inside {
                    out.push(x);
                }
            }
        }
    }
    out
}

/// What is built, what it is set against, and how it is asked.
struct Trial<'a> {
    model: &'a Model,
    source: PathBuf,
    inputs: Vec<Vec<f64>>,
    /// The interpreter's rows; for a program of one's own, those of the first build that answers.
    reference: Option<(String, Vec<Row>)>,
    own: bool,
}

impl Trial<'_> {
    /// One line for each build, and what is to be told about the first that changes a verdict.
    fn run(
        &mut self,
        builds: &[Build],
        runner: &[String],
        folder: &Folder,
    ) -> Result<(String, Option<String>), Stop> {
        let mut table = "  bits    verdicts  build\n".to_owned();
        let mut first = None;
        for (i, build) in builds.iter().enumerate() {
            let to = folder.0.join(format!("built{i}"));
            let argv = started(runner, &to);
            let rows = make(build, &self.source, &to).and_then(|()| {
                if self.own {
                    ask_own(self.model, argv, &self.inputs)
                } else {
                    ask(self.model, &argv, &self.inputs)
                }
            });
            let rows = match rows {
                Ok(rows) => rows,
                Err(why) => {
                    let _ = writeln!(table, "  -       -         {}  ({why})", build.label);
                    continue;
                }
            };
            let Some((name, reference)) = &self.reference else {
                let _ = writeln!(
                    table,
                    "  -       -         {}  (the others are set against this one)",
                    build.label
                );
                self.reference = Some((build.label.clone(), rows));
                continue;
            };
            let against = if self.own {
                format!("with {name}")
            } else {
                "in the model".to_owned()
            };
            let difference = Difference::new(self.model, &self.inputs, reference, &rows);
            let word = |differs: bool| if differs { "differ" } else { "same" };
            let _ = writeln!(
                table,
                "  {:<8}{:<10}{}",
                word(difference.bits),
                word(difference.verdict()),
                build.label
            );
            if first.is_none() && difference.verdict() {
                first = Some(format!(
                    "First to change a verdict: {}\n{}",
                    build.label,
                    difference.told(self.model, &against, self.inputs.len())
                ));
            }
        }
        if self.reference.is_none() {
            return Err(Stop(Exit::Program, format!("no build answers:\n{table}")));
        }
        Ok((table, first))
    }
}

fn try_flags(options: &Options, out: &mut dyn Write, err: &mut dyn Write) -> Result<Exit, Stop> {
    let file = options.file.as_deref().ok_or_else(|| {
        usage(
            "flags needs a model, or a program and its model: aporia flags solver.cpp --model M.ap",
        )
    })?;
    let extension = Path::new(file).extension().and_then(|e| e.to_str());
    let plus_plus = matches!(extension, Some("cpp" | "cc" | "cxx"));
    let own = plus_plus || extension == Some("c");
    let model_path = match (own, &options.model) {
        (true, Some(model)) => model,
        (false, None) => file,
        (true, None) => return Err(usage("a program needs its model: --model M.ap")),
        (false, Some(_)) => return Err(usage("`--model` goes with a C or C++ file")),
    };
    let model = model_from(model_path, err)?;
    let compilers = compilers(&options.compilers, plus_plus)?;
    let folder = Folder::new()?;
    let many = options.samples.unwrap_or(SAMPLES);
    let mut seen = HashSet::new();
    let mut inputs = unseen(c::inputs(&model, many, 1), &mut seen);
    let mut trial = if own {
        Trial {
            model: &model,
            source: PathBuf::from(file),
            inputs,
            reference: None,
            own,
        }
    } else {
        let (_, program) = written(file, &model)?;
        let source = folder.0.join("model.c");
        std::fs::write(&source, format!("#define APORIA_UNPROTECTED 1\n{program}"))
            .map_err(|e| Stop(Exit::Input, e.to_string()))?;
        let (first_inputs, rows) = interpreted(&model, inputs);
        inputs = unseen(near_the_rules(&model, &first_inputs, &rows), &mut seen);
        let (near, near_rows) = interpreted(&model, inputs);
        let (mut all, mut expected) = (first_inputs, rows);
        all.extend(near);
        expected.extend(near_rows);
        Trial {
            model: &model,
            source,
            inputs: all,
            reference: Some(("the model".to_owned(), expected)),
            own,
        }
    };
    let what = if own {
        format!("{file} with the rules of {model_path}")
    } else {
        format!("{file}, its C built without APORIA's protection and set against the model")
    };
    let mut said = format!("{what}: {} inputs\n", trial.inputs.len());
    for (name, _, version) in &compilers {
        let _ = writeln!(said, "  {name} is {version}");
    }
    let all = builds(&compilers, TRIED, !options.runner.is_empty());
    let (table, first) = trial.run(&all, &options.runner, &folder)?;
    let _ = write!(said, "{table}");
    let exit = if first.is_some() {
        Exit::Suspicious
    } else {
        Exit::Clean
    };
    said.push_str(
        first
            .as_deref()
            .unwrap_or("No build changes a verdict at these inputs.\n"),
    );
    put(out, &said);
    Ok(exit)
}

fn write_out(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<Exit, Stop> {
    let options = options(args, "-o --check --cc --run --samples")?;
    let file = options
        .file
        .as_deref()
        .ok_or_else(|| usage("compile needs a model file, e.g. aporia compile model.ap"))?;
    let model = model_from(file, err)?;
    let (source, program) = written(file, &model)?;
    if let Some(to) = &options.to {
        std::fs::write(to, &source)
            .map_err(|e| Stop(Exit::Input, format!("cannot write {to}: {e}")))?;
    }
    if options.check {
        return check(&options, &model, &program, out);
    }
    if !options.compilers.is_empty() || !options.runner.is_empty() || options.samples.is_some() {
        return Err(usage("`--cc`, `--run` and `--samples` go with `--check`"));
    }
    if options.to.is_none() {
        put(out, &source);
    }
    Ok(Exit::Clean)
}

fn finished(result: Result<Exit, Stop>, err: &mut dyn Write) -> Exit {
    result.unwrap_or_else(|Stop(exit, why)| {
        let _ = writeln!(err, "aporia: {why}");
        exit
    })
}

/// `aporia compile`.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let result = write_out(args, out, err);
    finished(result, err)
}

/// `aporia flags`.
pub fn flags_command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let result = options(args, "--model --cc --run --samples")
        .and_then(|options| try_flags(&options, out, err));
    finished(result, err)
}
