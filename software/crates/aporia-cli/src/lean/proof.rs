//! The theorems about a rule, for Lean's own checker (`software/lean/Aporia/Decide.lean`).
//!
//! The rule is written a second time as a term of the checker's language `Ex`, with the lines above it
//! put in. That it is the same rule is for Lean to see: both are equal by definition. The cuts come
//! from the proof. If something is wrong here no false theorem comes out, but a file that does not build.

use super::Says;
use super::formula::{constant, decimal, escaped, literal};
use super::rounds::{Followed, follow};
use super::statement::{Needed, applied, input, quantified};
use super::trial::Trial;
use aporia_dsl::ast::{AstModel, BinOp, DomainSyntax, Expr, LitValue, Member, UnOp};
use aporia_proof::{Interval, Method, Part, Proof};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

/// A term of `Ex`.
#[derive(Debug)]
pub enum Term {
    Number(f64),
    Pi,
    Input(usize),
    Power(Rc<Term>, u32),
    /// A constructor with its parts.
    Of(&'static str, Vec<Rc<Term>>),
}

impl Term {
    pub fn text(&self) -> String {
        match self {
            Self::Number(v) => {
                let (digits, behind) = decimal(*v);
                let (above, below) = if behind > 0 {
                    (
                        digits,
                        format!("1{}", "0".repeat(behind.unsigned_abs() as usize)),
                    )
                } else {
                    let zeros = "0".repeat(behind.unsigned_abs() as usize);
                    (format!("{digits}{zeros}"), "1".to_string())
                };
                format!(
                    "(.num {} {above} {below} (by norm_num))",
                    super::formula::number(*v)
                )
            }
            Self::Pi => ".pi".to_string(),
            Self::Input(i) => format!("(.var {i})"),
            Self::Power(a, n) => format!("(.pow {} {n})", a.text()),
            Self::Of(name, parts) => {
                let mut out = format!("(.{name}");
                for p in parts {
                    let _ = write!(out, " {}", p.text());
                }
                out + ")"
            }
        }
    }

    /// Where in `Ex.Exists` of this term the condition of `of` stands.
    pub fn way(self: &Rc<Self>, of: &Rc<Self>) -> Option<String> {
        if Rc::ptr_eq(self, of) {
            return Some(
                match &**self {
                    Self::Of("div" | "rpow" | "rem", _) => ".2.2",
                    _ => ".2",
                }
                .to_string(),
            );
        }
        match &**self {
            Self::Power(a, _) => a.way(of),
            Self::Of(name, parts) => {
                let steps: &[&str] = match *name {
                    "sqrt" | "log" | "tan" => &[".1"],
                    "div" | "rpow" | "rem" => &[".1", ".2.1"],
                    _ if parts.len() == 2 => &[".1", ".2"],
                    _ => &[""],
                };
                parts
                    .iter()
                    .zip(steps)
                    .find_map(|(p, step)| p.way(of).map(|way| format!("{step}{way}")))
            }
            _ => None,
        }
    }
}

/// The formulas with everything put in, and the terms that carry a condition in the order in which the
/// statement names them.
pub struct Reader<'a> {
    pub values: HashMap<String, Rc<Term>>,
    wanted: &'a Needed,
    pub needs: Vec<Rc<Term>>,
}

fn of(name: &'static str, parts: Vec<Rc<Term>>) -> Rc<Term> {
    Rc::new(Term::Of(name, parts))
}

impl Reader<'_> {
    pub fn term(&mut self, e: &Expr) -> Option<Rc<Term>> {
        Some(match e {
            Expr::Lit {
                value: LitValue::Number { value, .. },
                ..
            } => Rc::new(Term::Number(*value)),
            Expr::Ident { name, .. } => match self.values.get(name) {
                Some(v) => v.clone(),
                None if self.wanted.writer.known.contains(name) => return None,
                None => match name.as_str() {
                    "pi" => Rc::new(Term::Pi),
                    "tau" => of("mul", vec![Rc::new(Term::Number(2.0)), Rc::new(Term::Pi)]),
                    "e" => of("exp", vec![Rc::new(Term::Number(1.0))]),
                    "sqrt2" => of("sqrt", vec![Rc::new(Term::Number(2.0))]),
                    _ => Rc::new(Term::Number(super::formula::named(name)?)),
                },
            },
            Expr::Unary {
                op: UnOp::Neg,
                expr,
                ..
            } => of("neg", vec![self.term(expr)?]),
            Expr::Binary { op, lhs, rhs, .. } => self.binary(*op, lhs, rhs)?,
            Expr::Call { func, args, .. } => self.call(func, args)?,
            _ => return None,
        })
    }

    fn binary(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Option<Rc<Term>> {
        let a = self.term(lhs)?;
        if op == BinOp::Pow {
            if let Some(n) = literal(rhs)
                && n.fract() == 0.0
                && n.abs() < 1e6
            {
                let power = Rc::new(Term::Power(a, n.abs() as u32));
                if n >= 0.0 {
                    return Some(power);
                }
                let out = of("div", vec![Rc::new(Term::Number(1.0)), power]);
                self.needs.push(out.clone());
                return Some(out);
            }
            let out = of("rpow", vec![a, self.term(rhs)?]);
            self.needs.push(out.clone());
            return Some(out);
        }
        let b = self.term(rhs)?;
        Some(match op {
            BinOp::Add => of("add", vec![a, b]),
            BinOp::Sub => of("sub", vec![a, b]),
            BinOp::Mul => of("mul", vec![a, b]),
            BinOp::Div | BinOp::Rem => {
                let name = if op == BinOp::Div { "div" } else { "rem" };
                let out = of(name, vec![a, b]);
                if literal(rhs).is_none_or(|v| v == 0.0) {
                    self.needs.push(out.clone());
                }
                out
            }
            _ => return None,
        })
    }

    fn call(&mut self, name: &str, args: &[Expr]) -> Option<Rc<Term>> {
        let mut all = Vec::new();
        for a in args {
            all.push(self.term(a)?);
        }
        let first = args.first().and_then(literal);
        let base = |v: f64| of("log", vec![Rc::new(Term::Number(v))]);
        Some(match name {
            "abs" | "min" | "max" | "exp" | "sin" | "cos" => {
                let name = ["abs", "min", "max", "exp", "sin", "cos"]
                    .into_iter()
                    .find(|n| *n == name)?;
                of(name, all)
            }
            "round" => of("round", all),
            "clamp" => {
                let [x, lo, hi] = all.try_into().ok()?;
                of("min", vec![of("max", vec![x, lo]), hi])
            }
            "sqrt" => {
                let out = of("sqrt", all);
                if first.is_none_or(|v| v < 0.0) {
                    self.needs.push(out.clone());
                }
                out
            }
            "ln" | "log2" | "log10" => {
                let log = of("log", all);
                if first.is_none_or(|v| v <= 0.0) {
                    self.needs.push(log.clone());
                }
                match name {
                    "ln" => log,
                    "log2" => of("div", vec![log, base(2.0)]),
                    _ => of("div", vec![log, base(10.0)]),
                }
            }
            "tan" => {
                let out = of("tan", all);
                self.needs.push(out.clone());
                out
            }
            _ => return None,
        })
    }
}

/// How often in a row a part may be halved at the most. Only what is close to a border needs so many.
const DEEPEST: u32 = 20;

/// A stretch of the only input on which the rule is settled.
struct Stretch {
    holds: bool,
    range: (f64, f64),
    depth: u32,
}

/// The stretches of an input on which the rule holds or is broken and Lean can see it, with ends that can
/// be read.
fn stretches(told: &Told, proof: &Proof) -> Vec<Stretch> {
    let mut parts: Vec<&Part> = proof.parts.iter().collect();
    parts.sort_by(|a, b| a.sides[0].range.lo.total_cmp(&b.sides[0].range.lo));
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else {
        return Vec::new();
    };
    let whole = first.sides[0].whole;
    let domain = (first.sides[0].range.lo, last.sides[0].range.hi);
    let try_run = |run: &[&Part]| {
        let holds = run[0].verdict?;
        let (lo, hi) = (
            run[0].sides[0].range.lo,
            run[run.len() - 1].sides[0].range.hi,
        );
        // One ten-thousandth of the range at first, as a power of ten, and more where that is too close to the border.
        // An end that is the border itself, like the 10 of log10(x) <= 1, is left by one step.
        let ways = (-4..=-2).flat_map(|digits| [(digits, 0.0), (digits, 1.0)]);
        ways.filter_map(|(digits, back)| {
            let step = ((domain.1 - domain.0).log10().floor() + f64::from(digits)).exp10_exact();
            let end = |v: f64, at_domain: bool, up: bool| {
                let back = if up { back * step } else { -back * step };
                if whole || at_domain {
                    v
                } else {
                    round_to(v + back, step, up)
                }
            };
            let range = (
                end(lo, lo == domain.0, true),
                end(hi, hi == domain.1, false),
            );
            if range.0 > range.1 || (range.0 == range.1 && !whole) {
                return None;
            }
            let depth = told.depth(&[range], holds)?;
            Some(Stretch {
                holds,
                range,
                depth,
            })
        })
        .next()
    };
    let mut out = Vec::new();
    for run in parts.chunk_by(|a, b| a.verdict == b.verdict) {
        if let Some(stretch) = try_run(run) {
            out.push(stretch);
            continue;
        }
        // Two sides that meet somewhere need algebra. What lies beside that place does not.
        out.extend(
            run.chunk_by(|a, b| by_bounds(a) == by_bounds(b))
                .filter_map(try_run),
        );
    }
    out
}

fn by_bounds(part: &Part) -> bool {
    matches!(part.by, Some(Method::Intervals | Method::MeanValue))
}

trait Tens {
    /// Ten to this whole power, as near as binary64 gets.
    fn exp10_exact(self) -> f64;
}

impl Tens for f64 {
    fn exp10_exact(self) -> f64 {
        format!("1e{self}").parse().unwrap_or(1.0)
    }
}

/// The next multiple of `step` above or below.
fn round_to(v: f64, step: f64, up: bool) -> f64 {
    let times = if up {
        (v / step).ceil()
    } else {
        (v / step).floor()
    };
    // Through decimal digits, or it would end in ...0000001.
    let places = usize::try_from((-step.log10().round()).max(0.0) as i64).unwrap_or(0);
    format!("{:.places$}", times * step).parse().unwrap_or(v)
}

fn signed(v: f64) -> String {
    let text = super::formula::number(v);
    if v < 0.0 { format!("(-{text})") } else { text }
}

/// One side of the box, and why the input is in it.
fn side(range: (f64, f64), whole: bool, hypothesis: &str) -> (String, String) {
    let parts = |v: f64| {
        let (digits, behind) = decimal(v);
        (v < 0.0, digits, behind)
    };
    let (a, b) = (parts(range.0), parts(range.1));
    let behind = a.2.max(b.2).max(0);
    let scaled = |(negative, digits, at): (bool, String, i32)| {
        let zeros = "0".repeat(usize::try_from(behind - at).unwrap_or(0));
        let sign = if negative { "-" } else { "" };
        format!("({sign}{digits}{zeros})")
    };
    let below = format!("1{}", "0".repeat(usize::try_from(behind).unwrap_or(0)));
    let text = format!("side {} {} {below}", scaled(a), scaled(b));
    let (low, high) = if whole {
        (
            format!("Nat.cast_le.2 {hypothesis}.1"),
            format!("Nat.cast_le.2 {hypothesis}.2"),
        )
    } else {
        (format!("{hypothesis}.1"), format!("{hypothesis}.2"))
    };
    let why = format!(
        "(has_side (by norm_num) (le_trans (by norm_num) ({low})) (le_trans ({high}) (by norm_num)))"
    );
    (text, why)
}

/// The inputs of a theorem.
struct Placed {
    /// Their names and the hypotheses about them, for `intro`.
    intro: String,
    values: Vec<String>,
    boxes: Vec<String>,
    /// Why each is in its interval.
    inside: String,
    /// Which of them are whole numbers.
    whole: String,
}

pub struct Told<'a> {
    pub model: &'a AstModel,
    pub wanted: &'a Needed,
    pub number: usize,
    /// `a cmp b` with the smaller side first, and whether it has to be smaller.
    sides: (Rc<Term>, Rc<Term>),
    strict: bool,
    /// Where the conditions of the statement stand, in its order.
    ways: Vec<String>,
    /// For a model with loops, the way through them.
    followed: Option<Followed>,
    /// The rule is `finite(…)`: that its left side exists is all of it.
    finite: bool,
}

impl Told<'_> {
    /// Every input with its range, and 0 in the slots behind them.
    fn placed(&self, ranges: &[(f64, f64)]) -> Placed {
        let more = self
            .followed
            .as_ref()
            .map_or(0, |f| f.slots - self.wanted.inputs.len());
        let mut out = Placed {
            intro: String::new(),
            values: Vec::new(),
            boxes: Vec::new(),
            inside: "inside_nil".to_string(),
            whole: "whole_nil".to_string(),
        };
        for _ in 0..more {
            out.inside = format!("(inside_cons Iv.has_zero {})", out.inside);
            out.whole = format!("(whole_real {})", out.whole);
        }
        for (at, i) in self.wanted.inputs.iter().enumerate().rev() {
            let (decl, is_whole) = input(self.model, *i);
            let (name, hypothesis) = (escaped(&decl.name), format!("h{}", at + 1));
            let (text, why) = side(ranges[at], is_whole, &hypothesis);
            out.intro.insert_str(0, &format!(" {name} {hypothesis}"));
            out.inside = format!("(inside_cons {why} {})", out.inside);
            out.boxes.insert(0, text);
            let (whole, value) = if is_whole {
                (
                    format!("(whole_nat {name} {})", out.whole),
                    format!("({name} : ℝ)"),
                )
            } else {
                (format!("(whole_real {})", out.whole), name)
            };
            out.whole = whole;
            out.values.insert(0, value);
        }
        out.boxes.extend(vec!["Iv.at' 0".to_string(); more]);
        out.values.extend(vec!["0".to_string(); more]);
        out
    }

    /// The rule for the checker, or its opposite: that of `a < b` is `b ≤ a`.
    fn comparison(&self, holds: bool) -> Option<String> {
        let (a, b) = (self.sides.0.text(), self.sides.1.text());
        Some(match (holds, self.finite) {
            (true, true) => format!("Rule.finite\n      {a}"),
            (false, true) => return None,
            (true, false) => {
                let what = if self.strict { "lt" } else { "le" };
                format!("Rule.{what}\n      {a}\n      {b}")
            }
            (false, false) => {
                let what = if self.strict { "le" } else { "lt" };
                format!("Rule.{what}\n      {b}\n      {a}")
            }
        })
    }

    /// How deep Lean's checker has to go for these ranges, if it can settle them.
    fn depth(&self, ranges: &[(f64, f64)], holds: bool) -> Option<u32> {
        if self.finite && !holds {
            return None;
        }
        let whole: Vec<bool> = self
            .wanted
            .inputs
            .iter()
            .map(|i| input(self.model, *i).1)
            .collect();
        let (left, right) = if holds {
            (&self.sides.0, &self.sides.1)
        } else {
            (&self.sides.1, &self.sides.0)
        };
        let trial = Trial {
            left,
            right,
            strict: self.strict == holds,
            finite: self.finite,
            acts: self.followed.as_ref().map_or(&[], |f| &f.acts),
            whole: &whole,
            spent: std::cell::Cell::new(0),
        };
        let slots = self.followed.as_ref().map_or(ranges.len(), |f| f.slots);
        let mut region: Vec<Interval> = ranges.iter().map(|r| Interval::new(r.0, r.1)).collect();
        region.resize(slots, Interval::point(0.0));
        let out = trial.depth(&region, DEEPEST);
        if std::env::var_os("COST").is_some() {
            eprintln!("COST {} {:?} {}", self.model.name, out, trial.spent.get());
        }
        out
    }

    /// One theorem: on these ranges the rule holds, or it is broken.
    fn theorem(
        &self,
        name: &str,
        holds: bool,
        ranges: &[(f64, f64)],
        depth: u32,
        own: bool,
    ) -> Option<String> {
        let Placed {
            intro,
            values,
            boxes,
            inside,
            whole,
        } = self.placed(ranges);
        let (names, texts) = (values, boxes);
        let other = |i: usize| {
            let at = self.wanted.inputs.iter().position(|w| *w == i)?;
            own.then(|| (signed(ranges[at].0), signed(ranges[at].1)))
        };
        let given = quantified(self.model, self.wanted, other).ok()?;
        let rule = applied(self.model, self.wanted, self.number);
        let comparison = self.comparison(holds)?;
        if let Some(followed) = &self.followed {
            return Some(self.with_loops(
                followed,
                &Shown {
                    name,
                    holds,
                    given: &given,
                    intro: &intro,
                    rule: &rule,
                    comparison: &comparison,
                    depth,
                    inside: &inside,
                    whole: &whole,
                    boxes: &texts.join(", "),
                    values: &names.join(", "),
                },
            ));
        }
        let last = if self.finite { "trivial" } else { "h.2.2" };
        let mut out = format!(
            "theorem {name} : {given}{}{rule} := by\n",
            if holds { "" } else { "¬ " }
        );
        let _ = write!(
            out,
            "  intro{intro}{}\n  have h : ({comparison}).Holds (values [{}]) :=\n    Rule.bySearch _ {depth}\n    (box := [{}])\n    {inside}\n    {whole}\n    (by decide +kernel)\n",
            if holds { "" } else { " told" },
            names.join(", "),
            texts.join(", ")
        );
        if holds {
            let ways: Vec<String> = self.ways.iter().map(|w| format!("h{w}")).collect();
            if ways.is_empty() {
                let _ = writeln!(out, "  exact {last}");
            } else {
                let _ = writeln!(out, "  exact ⟨{}, {last}⟩", ways.join(", "));
            }
        } else {
            let last = ".2".repeat(self.ways.len());
            let not = if self.strict { "not_lt" } else { "not_le" };
            let _ = writeln!(out, "  exact absurd told{last} ({not}.2 h.2.2)");
        }
        Some(out)
    }
}

fn input_is_whole(model: &AstModel, i: usize) -> bool {
    input(model, i).1
}

/// The pieces of a theorem.
struct Shown<'a> {
    name: &'a str,
    holds: bool,
    given: &'a str,
    intro: &'a str,
    rule: &'a str,
    comparison: &'a str,
    depth: u32,
    inside: &'a str,
    whole: &'a str,
    boxes: &'a str,
    values: &'a str,
}

impl Told<'_> {
    fn with_loops(&self, followed: &Followed, s: &Shown) -> String {
        let number = self.number;
        // The opposite is shown as a rule of its own, line by line like the rule.
        let (name, goal) = if s.holds {
            (s.name.to_string(), format!("Rule{number}"))
        } else {
            (format!("opposite{}", s.name), format!("Broken{number}"))
        };
        let applied = s.rule.replacen(&format!("Rule{number}"), &goal, 1);
        let facts = &followed.facts;
        // What the kernel calculates has a theorem of its own. The rest is about what the calculation means.
        let program = format!("Program_{name}");
        let whole: Vec<&str> = (0..followed.slots)
            .map(|slot| {
                let input = self.wanted.inputs.get(slot);
                let whole = input.is_some_and(|i| input_is_whole(self.model, *i));
                if whole { "true" } else { "false" }
            })
            .collect();
        let whole = whole.join(", ");
        let mut out = format!(
            "/-- The steps and the rule at their end, for the checker. -/\nnoncomputable def {program} : Program :=\n  ⟨{},\n     {}⟩\n\ntheorem checked_{name} :\n    search (finish [{whole}] {program}.rule {program}.step) [{whole}] {}\n      [{}] = true := by\n  decide +kernel\n\n",
            followed.step, s.comparison, s.depth, s.boxes
        );
        let _ = write!(
            out,
            "theorem {name} : {}{applied} := by\n  intro{}\n  have h := {program}.bySearch {}\n    {}\n    {}\n    checked_{name}\n",
            s.given, s.intro, s.depth, s.inside, s.whole
        );
        let mut inputs = String::new();
        for (slot, i) in self.wanted.inputs.iter().enumerate() {
            let (decl, whole) = input(self.model, *i);
            let name = escaped(&decl.name);
            let name = if whole {
                format!("({name} : ℝ)")
            } else {
                name
            };
            let _ = writeln!(
                out,
                "  have x{slot}_0 : values [{}] {slot} = {name} := rfl",
                s.values
            );
            let _ = write!(inputs, " x{slot}_0");
        }
        let _ = write!(
            out,
            "  generalize values [{}] = w0 at h{inputs}\n  unfold {goal}\n{}  have r := h.2\n",
            s.values, followed.proof
        );
        for way in &self.ways {
            let _ = writeln!(
                out,
                "  refine ⟨by simpa only [Ex.eval, Step.exec, {facts}] using r{way}, ?_⟩"
            );
        }
        if self.finite {
            out.push_str("  trivial\n");
        } else {
            let _ = writeln!(
                out,
                "  simpa only [Ex.eval, Step.exec, {facts}] using r.2.2"
            );
        }
        if !s.holds {
            // Both say the same up to the comparison at their ends.
            let last = ".2".repeat(self.before_the_comparison());
            let not = if self.strict { "not_lt" } else { "not_le" };
            let hypotheses: Vec<String> = (1..=self.wanted.inputs.len())
                .map(|i| format!("_ h{i}"))
                .collect();
            let _ = write!(
                out,
                "\ntheorem {} : {}¬ {} := by\n  intro{} told\n  exact absurd told{last} ({not}.2 ({name} {}){last})\n",
                s.name,
                s.given,
                s.rule,
                s.intro,
                hypotheses.join(" ")
            );
        }
        out
    }

    /// How many conditions stand before the comparison.
    fn before_the_comparison(&self) -> usize {
        super::statement::conditions_before(self.model, self.wanted) + self.ways.len()
    }
}

/// What a rule has in the file beyond its statement.
#[derive(Debug, Default)]
pub struct Shows {
    /// What the theorems need: a round of each loop, and the opposite of the rule.
    pub before: String,
    pub theorems: Vec<String>,
}

/// What can be proven about the rule in Lean. Nothing where bounds are not enough, because the two sides meet.
pub fn theorems(
    model: &AstModel,
    says: &Says,
    wanted: &Needed,
    proof: &Proof,
    number: usize,
) -> Shows {
    all(model, says, wanted, proof, number).unwrap_or_default()
}

fn all(
    model: &AstModel,
    says: &Says,
    wanted: &Needed,
    proof: &Proof,
    number: usize,
) -> Option<Shows> {
    let (cmp, left, right) = match says {
        Says::Compare(cmp, left, right, _) => (cmp.as_str(), left, right),
        Says::Finite(e) => ("finite", e, e),
        Says::Solutions { .. } => return None,
    };
    let mut reader = Reader {
        values: HashMap::new(),
        wanted,
        needs: Vec::new(),
    };
    let mut domain = Vec::new();
    let mut whole = Vec::new();
    for (at, i) in wanted.inputs.iter().enumerate() {
        let (decl, is_whole) = input(model, *i);
        let DomainSyntax::Interval { lo, hi } = &decl.domain else {
            return None;
        };
        literal(lo).zip(literal(hi))?;
        domain.push((constant(lo).ok()?, constant(hi).ok()?));
        whole.push(is_whole);
        reader
            .values
            .insert(decl.name.clone(), Rc::new(Term::Input(at)));
    }
    let loops = wanted
        .lines
        .iter()
        .any(|at| matches!(model.members[*at], Member::Loop(_)));
    let mut told = Told {
        model,
        wanted,
        number,
        sides: (Rc::new(Term::Pi), Rc::new(Term::Pi)),
        strict: false,
        ways: Vec::new(),
        followed: None,
        finite: cmp == "finite",
    };
    if loops {
        let (followed, back) = follow(&told, reader)?;
        told.followed = Some(followed);
        reader = back;
        reader.needs.clear();
    }
    for at in wanted.lines.iter().filter(|_| !loops) {
        let (name, value) = match &model.members[*at] {
            Member::Let(l) => (&l.name, &l.value),
            Member::State(s) => (&s.name, &s.init),
            _ => return None,
        };
        let term = reader.term(value)?;
        reader.values.insert(name.clone(), term);
    }
    let left = reader.term(left)?;
    let right = if cmp == "finite" {
        left.clone()
    } else {
        reader.term(right)?
    };
    let (sides, strict) = match cmp {
        "finite" | "≤" => ((left, right), false),
        "<" => ((left, right), true),
        "≥" => ((right, left), false),
        ">" => ((right, left), true),
        _ => return None,
    };
    let mut ways = Vec::new();
    for need in &reader.needs {
        let way = sides.0.way(need).map(|w| format!(".1{w}"));
        let way = if told.finite { sides.0.way(need) } else { way };
        ways.push(way.or_else(|| sides.1.way(need).map(|w| format!(".2.1{w}")))?);
    }
    (told.sides, told.strict, told.ways) = (sides, strict, ways);
    let theorems = about(&told, proof, &domain)?;
    let mut before = String::new();
    if let Some(followed) = &told.followed
        && !theorems.is_empty()
    {
        before.push_str(&followed.bodies);
        if theorems.iter().any(|t| t.contains("theorem opposite")) {
            let _ = write!(
                before,
                "\n/-- The opposite of `Rule{number}`, with everything it needs. -/\ndef Broken{number}{} : Prop :=\n{}\n",
                super::statement::binders(model, wanted),
                super::statement::rule(model, says, wanted, true).ok()?
            );
        }
    }
    Some(Shows { before, theorems })
}

fn about(told: &Told, proof: &Proof, domain: &[(f64, f64)]) -> Option<Vec<String>> {
    let number = told.number;
    if proof.everywhere()
        && proof.starts == 1
        && let Some(depth) = told.depth(domain, true)
    {
        let name = format!("claim{number}");
        return Some(vec![told.theorem(&name, true, domain, depth, false)?]);
    }
    if told.wanted.inputs.len() != 1 || model_inputs(proof) != 1 {
        return largest(told, proof);
    }
    let mut out = Vec::new();
    for (at, s) in stretches(told, proof).iter().enumerate() {
        let word = if s.holds { "holds" } else { "broken" };
        let name = format!("{word}{number}_{}", at + 1);
        out.push(told.theorem(&name, s.holds, &[s.range], s.depth, true)?);
    }
    Some(out)
}

/// With several inputs the border is no point. The largest box of each kind stands for the others.
fn largest(told: &Told, proof: &Proof) -> Option<Vec<String>> {
    if proof.starts != 1 || told.wanted.inputs.len() != model_inputs(proof) || proof.everywhere() {
        return None;
    }
    // How wide the whole domain is along each input.
    let domain: Vec<f64> = (0..told.wanted.inputs.len())
        .map(|i| {
            let ends = proof.parts.iter().map(|p| p.sides[i].range);
            let all = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), r| {
                (lo.min(r.lo), hi.max(r.hi))
            });
            all.1 - all.0
        })
        .collect();
    let size = |p: &Part| -> f64 {
        let sides = p.sides.iter().zip(&domain);
        sides
            .map(|(s, d)| (s.range.width() + 1e-9) / (d + 1e-9))
            .product()
    };
    let mut out = Vec::new();
    for (holds, word) in [(true, "holds"), (false, "broken")] {
        let mut kind: Vec<&Part> = proof
            .parts
            .iter()
            .filter(|p| p.verdict == Some(holds))
            .collect();
        kind.sort_by(|a, b| size(b).total_cmp(&size(a)));
        let found = kind.iter().take(20).find_map(|part| {
            let ranges: Vec<(f64, f64)> = part
                .sides
                .iter()
                .map(|s| {
                    let (lo, hi) = (s.range.lo, s.range.hi);
                    if s.whole {
                        return (lo, hi);
                    }
                    let step = ((hi - lo).log10().floor() - 2.0).exp10_exact();
                    (round_to(lo, step, true), round_to(hi, step, false))
                })
                .collect();
            told.depth(&ranges, holds).map(|depth| (ranges, depth))
        });
        if let Some((ranges, depth)) = found {
            let name = format!("{word}{}_box", told.number);
            out.push(told.theorem(&name, holds, &ranges, depth, true)?);
        }
    }
    Some(out)
}

fn model_inputs(proof: &Proof) -> usize {
    proof.parts.first().map_or(0, |p| p.sides.len())
}
