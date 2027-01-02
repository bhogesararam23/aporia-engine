//! A rule with the lines above it that it needs, as a proposition.
//!
//! Each line of the model becomes a `let` with the same name. A loop is Mathlib's iterate `f^[n]`, a
//! differential equation is a condition on functions of time, and a `solve` counts a set.

use super::Says;
use super::formula::{Text, Writer, escaped, literal, names};
use aporia_dsl::ast::{
    AstModel, DomainSyntax, Expr, FlowLine, InputDecl, Member, RequireKind, SolveStmt,
};
use std::collections::HashSet;

/// What of the model a rule needs.
#[derive(Clone, Debug, Default)]
pub struct Needed {
    /// Lines at the top, in their order.
    pub lines: Vec<usize>,
    /// The inputs that make a difference, in their order.
    pub inputs: Vec<usize>,
    pub writer: Writer,
    /// For each of the lines, the names whose value is needed after it.
    pub live: Vec<HashSet<String>>,
    /// What is assumed about the inputs, each as a proposition.
    pub given: Vec<String>,
}

fn assigned(body: &[Member], into: &mut Vec<String>) {
    for member in body {
        match member {
            Member::Advance(a) if !into.contains(&a.name) => into.push(a.name.clone()),
            Member::Loop(l) => assigned(&l.body, into),
            Member::Flow(f) => {
                for line in &f.body {
                    if let FlowLine::Rate { name, .. } = line
                        && !into.contains(name)
                    {
                        into.push(name.clone());
                    }
                }
            }
            _ => {}
        }
    }
}

/// Change `live`, the names needed after a line, into those needed before it. `false` if it is not needed.
fn before(member: &Member, live: &mut HashSet<String>) -> bool {
    let set = |name: &str, value: &Expr, live: &mut HashSet<String>| {
        let used = live.remove(name);
        if used {
            names(value, live);
        }
        used
    };
    match member {
        Member::Let(l) => set(&l.name, &l.value, live),
        Member::State(s) => set(&s.name, &s.init, live),
        Member::Advance(a) => set(&a.name, &a.value, live),
        Member::Loop(l) => {
            let mut changed = Vec::new();
            assigned(&l.body, &mut changed);
            if !changed.iter().any(|n| live.contains(n)) {
                return false;
            }
            // What a round needs has to be there after the round before.
            loop {
                let known = live.len();
                let mut inside = live.clone();
                for line in l.body.iter().rev() {
                    before(line, &mut inside);
                }
                live.extend(inside);
                if live.len() == known {
                    break;
                }
            }
            names(&l.trip, live);
            true
        }
        Member::Flow(f) => {
            let mut changed = Vec::new();
            assigned(std::slice::from_ref(member), &mut changed);
            if !changed.iter().any(|n| live.contains(n)) {
                return false;
            }
            for line in f.body.iter().rev() {
                match line {
                    FlowLine::Let(l) => {
                        live.remove(&l.name);
                        names(&l.value, live);
                    }
                    FlowLine::Rate { value, .. } => names(value, live),
                }
            }
            live.extend(changed);
            names(&f.duration, live);
            true
        }
        // A later line speaks of the solution: it is about every number of the range that solves the equation.
        Member::Solve(s) => {
            if s.count != 1 || !s.unknowns.iter().any(|u| live.contains(&u.name)) {
                return false;
            }
            for e in s.formulas() {
                names(e, live);
            }
            for u in &s.unknowns {
                live.remove(&u.name);
            }
            true
        }
        _ => false,
    }
}

fn inputs(model: &AstModel) -> Vec<&InputDecl> {
    let all = model.members.iter();
    all.filter_map(|m| match m {
        Member::Input(i) => Some(i),
        _ => None,
    })
    .collect()
}

fn is_whole(input: &InputDecl) -> bool {
    matches!(&input.unit, Some(Expr::Ident { name, .. }) if name == "count")
}

/// Every name that a model gives to something.
fn declared(body: &[Member], known: &mut HashSet<String>) {
    for member in body {
        match member {
            Member::Let(l) => known.insert(l.name.clone()),
            Member::State(s) => known.insert(s.name.clone()),
            Member::Solve(s) => {
                known.extend(s.unknowns.iter().map(|u| u.name.clone()));
                false
            }
            Member::Loop(l) => {
                declared(&l.body, known);
                false
            }
            Member::Flow(f) => {
                for line in &f.body {
                    if let FlowLine::Let(l) = line {
                        known.insert(l.name.clone());
                    }
                }
                false
            }
            _ => false,
        };
    }
}

/// What the rule that stands after `lines` lines needs.
pub fn needed(model: &AstModel, lines: usize, says: &Says) -> Result<Needed, String> {
    let mut live = HashSet::new();
    match says {
        Says::Compare(_, a, b, _) => {
            names(a, &mut live);
            names(b, &mut live);
        }
        Says::Finite(e) => names(e, &mut live),
        Says::Any(all) => {
            for (_, _, a, b) in all {
                names(a, &mut live);
                names(b, &mut live);
            }
        }
        Says::Solutions {
            unknowns,
            equations,
            ..
        } => {
            for (left, right) in equations {
                names(left, &mut live);
                names(right, &mut live);
            }
            for (unknown, ..) in unknowns {
                live.remove(unknown);
            }
        }
    }
    let mut out = Needed::default();
    for at in (0..lines).rev() {
        let after = live.clone();
        if before(&model.members[at], &mut live) {
            out.lines.push(at);
            out.live.push(after);
        }
    }
    out.lines.reverse();
    out.live.reverse();
    let assumed = assumptions(model);
    for (lhs, _, rhs) in &assumed {
        names(lhs, &mut live);
        names(rhs, &mut live);
    }
    for (i, input) in inputs(model).iter().enumerate() {
        out.writer.known.insert(input.name.clone());
        if is_whole(input) {
            out.writer.whole.insert(input.name.clone());
        }
        if live.contains(&input.name) {
            out.inputs.push(i);
        }
    }
    declared(&model.members, &mut out.writer.known);
    for (lhs, cmp, rhs) in &assumed {
        out.given.push(comparison(&out.writer, lhs, cmp, rhs)?);
    }
    Ok(out)
}

/// `lhs cmp rhs`, and that both sides exist.
fn comparison(writer: &Writer, lhs: &Expr, cmp: &str, rhs: &Expr) -> Result<String, String> {
    let mut parts = Vec::new();
    let (a, b) = (
        writer.formula(lhs, &mut parts)?,
        writer.formula(rhs, &mut parts)?,
    );
    parts.push(format!("{} {cmp} {}", a.at(51), b.at(51)));
    Ok(parts.join(" ∧ "))
}

/// The assumptions of a model, with the lines above them put in, so that they are about the inputs alone.
fn assumptions(model: &AstModel) -> Vec<(Expr, String, Expr)> {
    let mut lets: Vec<(&str, Expr)> = Vec::new();
    let mut out = Vec::new();
    for member in &model.members {
        let put_in = |e: &Expr| {
            let mut e = e.clone();
            for (name, value) in lets.iter().rev() {
                aporia_dsl::expand::rename_in(&mut e, name, value);
            }
            e
        };
        match member {
            Member::Let(d) => lets.push((&d.name, d.value.clone())),
            Member::Require(r) if r.assumed => match &r.kind {
                RequireKind::Predicate { value, .. } => {
                    let all = aporia_dsl::clauses::clauses(value).unwrap_or_default();
                    for atom in all.iter().flatten() {
                        // The compiler takes only what is one comparison, or the opposite of one.
                        let cmp = super::symbol(atom.cmp);
                        let cmp = if atom.negated { turned(cmp) } else { cmp };
                        out.push((put_in(atom.lhs), cmp.to_string(), put_in(atom.rhs)));
                    }
                }
                RequireKind::InRange {
                    value,
                    lo,
                    hi,
                    open,
                } => {
                    let below = if open[0] { ">" } else { "≥" };
                    let above = if open[1] { "<" } else { "≤" };
                    for (cmp, end) in [(below, lo), (above, hi)] {
                        if !super::endless(end) {
                            out.push((put_in(value), cmp.to_string(), end.clone()));
                        }
                    }
                }
            },
            _ => {}
        }
    }
    out
}

/// The opposite of a comparison of two numbers.
fn turned(cmp: &str) -> &str {
    match cmp {
        "<" => "≥",
        "≤" => ">",
        ">" => "≤",
        "≥" => "<",
        other => other,
    }
}

/// A line of the proposition: a definition for what follows, or something that has to be true as well.
enum Line {
    Let(String),
    And(String),
}

fn indented(text: &str, by: usize) -> String {
    let room = " ".repeat(by);
    let lines: Vec<String> = text.lines().map(|l| format!("{room}{l}")).collect();
    lines.join("\n")
}

fn joined(lines: &[Line], last: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        out.push(match line {
            Line::Let(text) => text.clone(),
            Line::And(text) => format!("{text} ∧"),
        });
    }
    out.push(last.to_string());
    out.join("\n")
}

/// The definitions alone.
fn values(lines: Vec<Line>) -> Vec<Line> {
    let keep = |l: &Line| matches!(l, Line::Let(_));
    lines.into_iter().filter(keep).collect()
}

/// What of these lines has to be true, or `None` when nothing has to.
fn conditions(mut lines: Vec<Line>) -> Option<String> {
    while let Some(line) = lines.pop() {
        if let Line::And(last) = line {
            return Some(joined(&lines, &last));
        }
    }
    None
}

fn define(writer: &Writer, name: &str, value: &Expr, out: &mut Vec<Line>) -> Result<(), String> {
    let mut needs = Vec::new();
    let text = writer.formula(value, &mut needs)?;
    out.extend(needs.into_iter().map(Line::And));
    out.push(Line::Let(format!(
        "let {} : ℝ := {}",
        escaped(name),
        text.text
    )));
    Ok(())
}

/// How the values of several names travel together.
struct Pack {
    names: Vec<String>,
}

impl Pack {
    fn of(&self) -> String {
        vec!["ℝ"; self.names.len()].join(" × ")
    }

    fn all(&self) -> String {
        match self.names.as_slice() {
            [one] => one.clone(),
            many => format!("({})", many.join(", ")),
        }
    }

    fn label(&self) -> String {
        match self.names.as_slice() {
            [one] => one.clone(),
            _ => "state'".to_string(),
        }
    }

    /// The names again, from `state'`.
    fn unpacked(&self) -> Vec<Line> {
        let last = self.names.len() - 1;
        if last == 0 {
            return Vec::new();
        }
        let part = |i: usize| {
            let to = ".2".repeat(i);
            if i == last { to } else { to + ".1" }
        };
        let all = self.names.iter().enumerate();
        all.map(|(i, n)| Line::Let(format!("let {n} : ℝ := state'{}", part(i))))
            .collect()
    }
}

/// A loop, taken apart.
pub struct Repeated<'a> {
    pack: Pack,
    /// The number of rounds as a natural number, and what it needs.
    pub trip: String,
    needs: Vec<String>,
    /// The lines of the body that make a difference, with the names needed after each.
    pub body: Vec<(&'a Member, HashSet<String>)>,
    /// `fun state' : ℝ × ℝ => …`
    pub function: String,
    /// What has to be true in every round, about `state'`.
    pub conditions: Option<String>,
}

impl Repeated<'_> {
    /// The names that go from round to round.
    pub fn names(&self) -> &[String] {
        &self.pack.names
    }

    pub fn start(&self) -> String {
        self.pack.all()
    }

    pub fn label(&self) -> String {
        self.pack.label()
    }
}

pub fn taken_apart<'a>(
    writer: &Writer,
    l: &'a aporia_dsl::ast::LoopStmt,
    after: &HashSet<String>,
) -> Result<Repeated<'a>, String> {
    let mut live = after.clone();
    before(&Member::Loop(l.clone()), &mut live);
    let mut changed = Vec::new();
    assigned(&l.body, &mut changed);
    let names = changed.iter();
    let names = names.filter(|n| live.contains(*n) || after.contains(*n));
    let pack = Pack {
        names: names.map(|n| escaped(n)).collect(),
    };
    let mut needs = Vec::new();
    let named = writer.rounds.iter().find(|r| r.0 == l.span.start);
    let trip = match (&l.trip, literal(&l.trip)) {
        (_, Some(_)) if named.is_some() => named.map_or(String::new(), |r| r.1.clone()),
        (_, Some(v)) if v >= 0.0 && v.fract() == 0.0 => format!("{v}"),
        (Expr::Ident { name, .. }, _) if writer.whole.contains(name) => escaped(name),
        (e, _) => format!("⌊{}⌋₊", writer.formula(e, &mut needs)?.text),
    };
    // What is needed after each line of the body: the state, and what the rest of the body uses.
    let mut inside: HashSet<String> = live.union(after).cloned().collect();
    let mut body = Vec::new();
    for line in l.body.iter().rev() {
        let wanted = inside.clone();
        if before(line, &mut inside) {
            body.push((line, wanted));
        }
    }
    body.reverse();
    let written = || {
        let mut lines = pack.unpacked();
        for (line, after) in &body {
            one_line(writer, line, after, &mut lines)?;
        }
        Ok::<_, String>(lines)
    };
    let function = format!(
        "fun {} : {} =>\n{}",
        pack.label(),
        pack.of(),
        indented(&joined(&values(written()?), &pack.all()), 4)
    );
    let conditions = conditions(written()?);
    Ok(Repeated {
        pack,
        trip,
        needs,
        body,
        function,
        conditions,
    })
}

/// `∀ round < n, …` for what has to be true in every round, and the state after all of them.
fn repeated(
    writer: &Writer,
    l: &aporia_dsl::ast::LoopStmt,
    after: &HashSet<String>,
    out: &mut Vec<Line>,
) -> Result<(), String> {
    let r = taken_apart(writer, l, after)?;
    out.extend(r.needs.iter().cloned().map(Line::And));
    let (of, all, label) = (r.pack.of(), r.pack.all(), r.pack.label());
    let rounds = |trip: &str| format!("({})^[{trip}] {all}", r.function);
    if let Some(all_true) = &r.conditions {
        out.push(Line::And(format!(
            "(∀ round < {},\n  let {label} : {of} := {}\n{})",
            r.trip,
            rounds("round").replace('\n', "\n  "),
            indented(all_true, 2)
        )));
    }
    out.push(Line::Let(format!(
        "let {label} : {of} := {}",
        rounds(&r.trip)
    )));
    out.extend(r.pack.unpacked());
    Ok(())
}

/// Functions of time that start where the state is and change at the rates of the equation.
fn followed(
    writer: &Writer,
    f: &aporia_dsl::ast::FlowStmt,
    out: &mut Vec<Line>,
) -> Result<(), String> {
    let mut states = Vec::new();
    assigned(&[Member::Flow(f.clone())], &mut states);
    let mut needs = Vec::new();
    let duration = writer.formula(&f.duration, &mut needs)?.at(100);
    out.extend(needs.into_iter().map(Line::And));
    let at = |n: &str| format!("{n}At");
    let functions: Vec<String> = states.iter().map(|n| at(n)).collect();
    out.push(Line::Let(format!("∀ {} : ℝ → ℝ,", functions.join(" "))));
    for n in &states {
        out.push(Line::Let(format!("{} 0 = {} →", at(n), escaped(n))));
    }
    let mut lines: Vec<Line> = states
        .iter()
        .map(|n| Line::Let(format!("let {} : ℝ := {} t'", escaped(n), at(n))))
        .collect();
    let mut rates = Vec::new();
    for line in &f.body {
        match line {
            FlowLine::Let(l) => define(writer, &l.name, &l.value, &mut lines)?,
            FlowLine::Rate { name, value, .. } => {
                let mut needs = Vec::new();
                let rate = writer.formula(value, &mut needs)?;
                lines.extend(needs.into_iter().map(Line::And));
                rates.push(format!(
                    "HasDerivWithinAt {} {} (Set.Icc 0 {duration}) t'",
                    at(name),
                    rate.at(100)
                ));
            }
        }
    }
    let texts: Vec<&str> = lines
        .iter()
        .filter_map(|l| match l {
            Line::Let(t) => Some(t.as_str()),
            Line::And(_) => None,
        })
        .collect();
    out.push(Line::Let(format!(
        "(∀ t' ∈ Set.Icc (0 : ℝ) {duration},\n{}\n{}) →",
        indented(&texts.join("\n"), 2),
        indented(&rates.join(" ∧\n"), 2)
    )));
    if let Some(all_true) = conditions(lines) {
        out.push(Line::And(format!(
            "(∀ t' ∈ Set.Icc (0 : ℝ) {duration},\n{})",
            indented(&all_true, 2)
        )));
    }
    for n in &states {
        out.push(Line::Let(format!(
            "let {} : ℝ := {} {duration}",
            escaped(n),
            at(n)
        )));
    }
    Ok(())
}

fn one_line(
    writer: &Writer,
    member: &Member,
    after: &HashSet<String>,
    out: &mut Vec<Line>,
) -> Result<(), String> {
    match member {
        Member::Let(l) => define(writer, &l.name, &l.value, out),
        Member::State(s) => define(writer, &s.name, &s.init, out),
        Member::Advance(a) => define(writer, &a.name, &a.value, out),
        Member::Loop(l) => repeated(writer, l, after, out),
        Member::Flow(f) => followed(writer, f, out),
        Member::Solve(s) => solved(writer, s, out),
        _ => Ok(()),
    }
}

/// `∀ x ∈ Set.Icc lo hi, lhs = rhs →`: what follows is said of every solution in the range. That there is one, and no
/// second one, is what the rule of the `solve` line says. Several unknowns are bound one after the other.
fn solved(writer: &Writer, s: &SolveStmt, out: &mut Vec<Line>) -> Result<(), String> {
    use std::fmt::Write as _;
    let mut line = String::new();
    for u in &s.unknowns {
        let mut needs = Vec::new();
        let lo = writer.formula(&u.lo, &mut needs)?;
        let hi = writer.formula(&u.hi, &mut needs)?;
        out.extend(needs.into_iter().map(Line::And));
        let name = escaped(&u.name);
        let _ = write!(line, "∀ {name} ∈ Set.Icc {} {}, ", real(&lo), hi.at(100));
    }
    for (lhs, rhs) in &s.equations {
        let mut inside = Vec::new();
        let left = writer.formula(lhs, &mut inside)?;
        let right = writer.formula(rhs, &mut inside)?;
        for premise in inside {
            let _ = write!(line, "{premise} → ");
        }
        let _ = write!(line, "{} = {} → ", left.at(51), right.at(51));
    }
    out.push(Line::Let(line.trim_end().to_string()));
    Ok(())
}

/// How many things have to be true before the rule itself begins.
pub fn conditions_before(model: &AstModel, wanted: &Needed) -> usize {
    let mut out = Vec::new();
    for (at, after) in wanted.lines.iter().zip(&wanted.live) {
        // It was written like that before, so it has a translation.
        let _ = one_line(&wanted.writer, &model.members[*at], after, &mut out);
    }
    out.iter().filter(|l| matches!(l, Line::And(_))).count()
}

/// The body of the definition of a rule, or of its opposite.
pub fn rule(
    model: &AstModel,
    says: &Says,
    wanted: &Needed,
    opposite: bool,
) -> Result<String, String> {
    let writer = &wanted.writer;
    let mut out = Vec::new();
    let solves = |at: &usize| matches!(model.members[*at], Member::Solve(_));
    // "Every solution has the opposite" is not the opposite of "every solution has it" where there is none.
    if opposite && wanted.lines.iter().any(solves) {
        return Err("the opposite of a rule about a solution".to_string());
    }
    for (at, after) in wanted.lines.iter().zip(&wanted.live) {
        one_line(writer, &model.members[*at], after, &mut out)?;
    }
    let mut needs = Vec::new();
    let last = match says {
        Says::Compare(cmp, a, b, tolerance) => {
            let a = writer.formula(a, &mut needs)?;
            let b = writer.formula(b, &mut needs)?;
            let (a, b) = (a.at(51), b.at(51));
            match if opposite { turned(cmp) } else { cmp.as_str() } {
                "=" => format!(
                    "|({a}) - ({b})| ≤ {} * max |{b}| 1",
                    super::formula::number(*tolerance)
                ),
                "≠" => return Err("a rule that two numbers differ".to_string()),
                cmp => format!("{a} {cmp} {b}"),
            }
        }
        Says::Finite(e) => {
            writer.formula(e, &mut needs)?;
            "True".to_string()
        }
        Says::Any(all) => {
            // What is denied stands in front, as what has to be true first.
            let mut premises = Vec::new();
            let mut claims = Vec::new();
            for (negated, cmp, a, b) in all {
                let text = comparison(writer, a, cmp, b)?;
                if *negated {
                    premises.push(text);
                } else {
                    claims.push(text);
                }
            }
            let end = if claims.is_empty() {
                "False".to_string()
            } else {
                claims
                    .iter()
                    .map(|c| {
                        if claims.len() > 1 && c.contains('∧') {
                            format!("({c})")
                        } else {
                            c.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ∨ ")
            };
            premises
                .iter()
                .rev()
                .fold(end, |text, p| format!("({p} → {text})"))
        }
        Says::Solutions {
            unknowns,
            equations,
            count,
        } => solutions(writer, unknowns, equations, *count, &mut needs)?,
    };
    out.extend(needs.into_iter().map(Line::And));
    Ok(indented(&joined(&out, &last), 2))
}

/// `{x : ℝ | x ∈ Set.Icc 0 1 ∧ lhs = rhs}.ncard = n`, and for several unknowns a set of tuples of them.
fn solutions(
    writer: &Writer,
    unknowns: &[(String, Expr, Expr)],
    equations: &[(Expr, Expr)],
    count: u32,
    needs: &mut Vec<String>,
) -> Result<String, String> {
    let mut within = Vec::new();
    let mut bound = Vec::new();
    for (name, lo, hi) in unknowns {
        let (lo, hi) = (writer.formula(lo, needs)?, writer.formula(hi, needs)?);
        let name = escaped(name);
        let range = format!("Set.Icc {} {}", real(&lo), hi.at(100));
        bound.push(format!("∀ {name} ∈ {range}, "));
        within.push(format!("{name} ∈ {range}"));
    }
    let mut inside = Vec::new();
    let mut equal = Vec::new();
    for (left, right) in equations {
        let left = writer.formula(left, &mut inside)?;
        let right = writer.formula(right, &mut inside)?;
        equal.push(format!("{} = {}", left.at(51), right.at(51)));
    }
    if !inside.is_empty() {
        needs.push(format!("({}{})", bound.concat(), inside.join(" ∧ ")));
    }
    within.extend(equal);
    let within = within.join(" ∧ ");
    if let [(name, ..)] = unknowns {
        let name = escaped(name);
        return Ok(format!("{{{name} : ℝ | {within}}}.ncard = {count}"));
    }
    // A point of the box is a tuple, and its parts have the names of the unknowns.
    let last = unknowns.len() - 1;
    let lets: Vec<String> = unknowns
        .iter()
        .enumerate()
        .map(|(i, (name, ..))| {
            let path = ".2".repeat(i);
            let path = if i < last { format!("{path}.1") } else { path };
            format!("let {} : ℝ := point{path}; ", escaped(name))
        })
        .collect();
    let kind = vec!["ℝ"; unknowns.len()].join(" × ");
    Ok(format!(
        "{{point : {kind} | {}{within}}}.ncard = {count}",
        lets.concat()
    ))
}

/// `(20 : ℝ)`
fn real(text: &Text) -> String {
    format!("({} : ℝ)", text.text)
}

/// The names of the inputs with their kinds: ` (speed angle : ℝ) (n : ℕ)`.
pub fn binders(model: &AstModel, wanted: &Needed) -> String {
    use std::fmt::Write as _;
    let all = inputs(model);
    let mut out = String::new();
    for i in &wanted.inputs {
        let kind = if is_whole(all[*i]) { "ℕ" } else { "ℝ" };
        let _ = write!(out, " ({} : {kind})", escaped(&all[*i].name));
    }
    out
}

/// `∀ x ∈ Set.Icc (0 : ℝ) 2, …`, with other ranges for some inputs, and the last part put behind it.
pub fn quantified(
    model: &AstModel,
    wanted: &Needed,
    other: impl Fn(usize) -> Option<(String, String)>,
) -> Result<String, String> {
    use std::fmt::Write as _;
    let all = inputs(model);
    let mut out = String::new();
    for i in &wanted.inputs {
        let input = all[*i];
        let kind = if is_whole(input) { "ℕ" } else { "ℝ" };
        let text = |e: &Expr| {
            if is_whole(input) {
                let v = super::formula::constant(e)?;
                if v < 0.0 || v.fract() != 0.0 {
                    return Err("a whole input that may be negative".to_string());
                }
                return Ok(Text::new(format!("{v}"), 100));
            }
            wanted.writer.formula(e, &mut Vec::new())
        };
        let set = match (&input.domain, other(*i)) {
            (_, Some((lo, hi))) => format!("Set.Icc ({lo} : {kind}) {hi}"),
            (DomainSyntax::Interval { lo, hi, open }, None) => {
                let ends = [lo, hi].map(|e| (!super::endless(e)).then(|| text(e)));
                let [lo, hi] = ends.map(Option::transpose);
                // Of whole numbers the ones between two ends that are left out would be other ends.
                if is_whole(input)
                    && open != &[false, false]
                    && !super::endless(match &input.domain {
                        DomainSyntax::Interval { hi, .. } => hi,
                        DomainSyntax::Choices(_) => return Err("choices".to_string()),
                    })
                {
                    return Err("a range of whole numbers with an end that is left out".to_string());
                }
                let round = |open: bool| if open { "o" } else { "c" };
                match (lo?, hi?) {
                    (Some(lo), Some(hi)) => format!(
                        "Set.I{}{} ({} : {kind}) {}",
                        round(open[0]),
                        round(open[1]),
                        lo.text,
                        hi.at(100)
                    ),
                    (Some(lo), None) => {
                        format!(
                            "Set.I{}i ({} : {kind})",
                            if open[0] { "o" } else { "c" },
                            lo.text
                        )
                    }
                    (None, Some(hi)) => {
                        format!("Set.Ii{} ({} : {kind})", round(open[1]), hi.text)
                    }
                    (None, None) => format!("(Set.univ : Set {kind})"),
                }
            }
            (DomainSyntax::Choices(values), None) => {
                let mut each = Vec::new();
                for v in values {
                    each.push(text(v)?.text);
                }
                format!("({{{}}} : Set {kind})", each.join(", "))
            }
        };
        let _ = write!(out, "∀ {} ∈ {set}, ", escaped(&input.name));
    }
    Ok(out)
}

/// The rule with its inputs: `Rule1 speed angle`.
pub fn applied(model: &AstModel, wanted: &Needed, number: usize) -> String {
    let all = inputs(model);
    let names = wanted.inputs.iter().map(|i| escaped(&all[*i].name));
    let mut out = vec![format!("Rule{number}")];
    out.extend(names);
    out.join(" ")
}

pub fn claim(model: &AstModel, wanted: &Needed, number: usize) -> Result<String, String> {
    let mut out = quantified(model, wanted, |_| None)?;
    for given in &wanted.given {
        out.push('(');
        out.push_str(given);
        out.push_str(") → ");
    }
    Ok(out + &applied(model, wanted, number))
}

/// The declaration of an input.
pub fn input(model: &AstModel, i: usize) -> (&InputDecl, bool) {
    let input = inputs(model)[i];
    (input, is_whole(input))
}
