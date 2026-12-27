//! Theorems about a model with loops.
//!
//! The checker carries out a program: slots with numbers, assignments, and assignments that are repeated
//! (`software/lean/Aporia/Program.lean`). The statement speaks of names and of `f^[n]`. The proof goes through
//! both, line by line, and keeps for each name that is still needed the fact which slot has its value.

use super::formula::escaped;
use super::proof::{Reader, Term, Told};
use super::statement::{Needed, taken_apart};
use super::trial::{Act, Rounds};
use aporia_dsl::ast::{AstModel, Expr, Member};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;

/// The program for the checker, and the proof that goes along it.
pub struct Followed {
    /// Definitions that come before the theorem: the bodies of the loops.
    pub bodies: String,
    /// The program as a term of `Step`.
    pub step: String,
    /// The same once more, for a trial.
    pub acts: Vec<Act>,
    /// The loops with a number of rounds that the text names: where each begins, and its name in the proof.
    pub rounds: Vec<(u32, String)>,
    /// Those numbers.
    pub fixed: Vec<u32>,
    /// How many slots there are, with those of the inputs.
    pub slots: usize,
    /// The steps of the proof, from `h : Program.Holds w …`, up to the rule itself.
    pub proof: String,
    /// What is known about it, for `simp`.
    pub facts: String,
}

/// The assignments of one round: slots and what they get.
type Assignments = Vec<(usize, Rc<Term>)>;

struct Script<'a> {
    model: &'a AstModel,
    wanted: &'a Needed,
    number: usize,
    slots: HashMap<String, usize>,
    reader: Reader<'a>,
    /// The slots whose content has a name now, with that name as Lean has it.
    known: Vec<(usize, String)>,
    at: usize,
    out: String,
    bodies: String,
    rounds: Vec<(u32, String)>,
    fixed: Vec<u32>,
    room: usize,
}

impl<'a> Script<'a> {
    fn line(&mut self, text: &str) {
        for l in text.lines() {
            let _ = writeln!(self.out, "{}{l}", " ".repeat(self.room));
        }
    }

    fn slot(&mut self, name: &str) -> usize {
        let next = self.slots.len();
        let slot = *self.slots.entry(name.to_string()).or_insert(next);
        self.reader
            .values
            .insert(name.to_string(), Rc::new(Term::Input(slot)));
        slot
    }

    fn facts(&self) -> String {
        let all = self
            .known
            .iter()
            .map(|(slot, _)| format!("x{slot}_{}", self.at));
        all.collect::<Vec<_>>().join(", ")
    }

    /// The term of a formula and where its conditions stand.
    fn term(&mut self, e: &Expr) -> Option<(Rc<Term>, Vec<String>)> {
        self.reader.needs.clear();
        let term = self.reader.term(e)?;
        let ways: Option<Vec<String>> = self.reader.needs.iter().map(|n| term.way(n)).collect();
        Some((term, ways?))
    }

    /// The state after the step `h` or `f` has just been freed of: what was known still is.
    fn moved(&mut self, written: Option<usize>, held: &str) {
        let before = self.at;
        self.at += 1;
        let now = self.at;
        self.line(&format!(
            "generalize hw : Step.exec (Step.set _ _) w{before} = w{now} at {held}"
        ));
        self.known.retain(|(slot, _)| Some(*slot) != written);
        for (slot, name) in self.known.clone() {
            self.line(&format!(
                "have x{slot}_{now} : w{now} {slot} = {name} := by rw [← hw]; exact x{slot}_{before}"
            ));
        }
    }

    /// `let name := value`, with `held` standing for what is left of the program. `None` ends at the last
    /// condition that is asked for.
    fn assign(
        &mut self,
        name: &str,
        value: &Expr,
        held: &str,
        conditions: &mut Option<usize>,
    ) -> Option<bool> {
        let (_, ways) = self.term(value)?;
        let old = self.facts();
        for way in &ways {
            let shown = format!("simpa only [Ex.eval, {old}] using f{way}");
            if let Some(left) = conditions {
                *left -= 1;
                if *left == 0 {
                    self.line(&shown);
                    return Some(false);
                }
            }
            self.line(&format!("refine ⟨by {shown}, ?_⟩"));
        }
        let slot = self.slot(name);
        let (name, before) = (escaped(name), self.at);
        self.line(&format!("intro {name}"));
        self.moved(Some(slot), held);
        let now = self.at;
        self.line(&format!(
            "have x{slot}_{now} : w{now} {slot} = {name} := by\n  rw [← hw]\n  show Ex.eval w{before} _ = _\n  simp only [Ex.eval, {old}] <;> rfl"
        ));
        self.known.push((slot, name));
        self.line("clear hw");
        Some(true)
    }

    /// The body of a loop as a term.
    fn body(
        &mut self,
        lines: &[(&'a Member, HashSet<String>)],
    ) -> Option<(String, usize, Assignments)> {
        let mut out = String::new();
        let mut acts = Vec::new();
        let mut conditions = 0;
        for (line, _) in lines {
            let (name, value) = assignment(line)?;
            let (term, ways) = self.term(value)?;
            conditions += ways.len();
            let slot = self.slot(name);
            let _ = write!(out, ".seq (.set {slot} {})\n  (", term.text());
            acts.push((slot, term));
        }
        out.push_str(".skip");
        out.push_str(&")".repeat(lines.len()));
        Some((out, conditions, acts))
    }

    /// The names that come out of a loop, with the slots that hold them.
    fn unpacked(&mut self, names: &[(usize, String)]) {
        if names.len() > 1 {
            let all: Vec<&str> = names.iter().map(|n| n.1.as_str()).collect();
            self.line(&format!("intro {}", all.join(" ")));
        }
        let now = self.at;
        for (slot, name) in names {
            self.line(&format!(
                "have x{slot}_{now} : w{now} {slot} = {name} := y{slot}"
            ));
        }
        self.known.retain(|k| names.iter().all(|n| n.0 != k.0));
        self.known.extend(names.iter().cloned());
    }

    fn repeat(
        &mut self,
        l: &'a aporia_dsl::ast::LoopStmt,
        after: &HashSet<String>,
        which: usize,
    ) -> Option<(String, Act)> {
        let (times, count) = match super::formula::literal(&l.trip) {
            Some(v) => {
                let name = format!("times{}", self.rounds.len() + 1);
                self.rounds.push((l.span.start, name.clone()));
                self.fixed.push(v as u32);
                (format!(".fix {name}"), Rounds::Fixed(v as u32))
            }
            None => {
                let term = self.term(&l.trip)?.0;
                (format!(".of {}", term.text()), Rounds::Of(term))
            }
        };
        let mut writer = self.wanted.writer.clone();
        writer.rounds.clone_from(&self.rounds);
        let parts = taken_apart(&writer, l, after).ok()?;
        let (body, conditions, acts) = self.body(&parts.body)?;
        let name = format!("Body{}_{which}", self.number);
        let _ = write!(
            self.bodies,
            "\n/-- One round of the loop, for the checker. -/\nnoncomputable def {name} : Step :=\n  {body}\n"
        );
        let states: Vec<(usize, String)> = parts
            .names()
            .iter()
            .map(|n| Some((*self.slots.get(n.trim_matches(['«', '»']))?, n.clone())))
            .collect::<Option<_>>()?;
        let now = self.at;
        let still: Vec<(usize, String)> = self
            .known
            .iter()
            .filter(|k| states.iter().all(|s| s.0 != k.0))
            .cloned()
            .collect();
        let part = |i: usize| match (states.len(), i) {
            (1, _) => String::new(),
            (n, i) if i + 1 == n => ".2".repeat(i),
            (_, i) => ".2".repeat(i) + ".1",
        };
        let all: Vec<usize> = still.iter().chain(&states).map(|k| k.0).collect();
        let same: Vec<String> = still
            .iter()
            .map(|(slot, name)| format!("u {slot} = {name}"))
            .chain(
                states
                    .iter()
                    .enumerate()
                    .map(|(i, (slot, _))| format!("u {slot} = s{}", part(i))),
            )
            .collect();
        let each =
            |f: &dyn Fn(usize) -> String| all.iter().map(|s| f(*s)).collect::<Vec<_>>().join(", ");
        let trip = &parts.trip;
        self.line(&format!(
            "have count : Times.count w{now} ({times}) = {trip} := by {}",
            if times.starts_with(".fix") {
                "rfl".to_string()
            } else if matches!(l.trip, Expr::Ident { .. }) {
                format!("simp [Times.count, Ex.eval, {}]", self.facts())
            } else {
                format!("simp only [Times.count, Ex.eval, {}]", self.facts())
            }
        ));
        self.line(&format!(
            "have key := iterate_same (f := Step.exec {name})\n  (g := {})\n  (J := fun u s => {})\n  (by\n    rintro u s ⟨{}⟩\n    refine ⟨{}⟩ <;> simp [{name}, Step.exec, Ex.eval, {}])\n  (v := w{now}) (t := {}) ⟨{}⟩",
            parts.function.replace('\n', "\n  "),
            same.join(" ∧ "),
            each(&|s| format!("a{s}")),
            each(&|_| "?_".to_string()),
            each(&|s| format!("a{s}")),
            parts.start(),
            each(&|s| format!("x{s}_{now}")),
        ));
        let facts = each(&|s| format!("y{s}"));
        if conditions > 0 {
            self.in_each_round(&name, &parts, &still, &states, conditions)?;
        }
        self.line(&format!(
            "have all : Step.exec (Step.loop ({times}) {name}) w{now} = (Step.exec {name})^[{trip}] w{now} := by\n  show (Step.exec {name})^[_] w{now} = _\n  rw [count]\nrw [all] at h\nobtain ⟨{facts}⟩ := key {}",
            if trip.starts_with('⌊') { format!("({trip})") } else { trip.clone() }
        ));
        // Names are never used twice, also not after the lines inside.
        self.at += 100;
        let next = self.at;
        self.line(&format!(
            "generalize (Step.exec {name})^[{trip}] w{now} = w{next} at h {}\nclear all key count",
            facts.replace(',', "")
        ));
        self.line(&format!("intro {}", parts.label()));
        self.same(&still);
        self.unpacked(&states);
        Some((format!(".loop ({times}) {name}"), Act::Loop(count, acts)))
    }

    /// What has to be true in every round, for a round of which nothing is known but its number.
    fn in_each_round(
        &mut self,
        name: &str,
        parts: &super::statement::Repeated<'a>,
        still: &[(usize, String)],
        states: &[(usize, String)],
        conditions: usize,
    ) -> Option<()> {
        let facts: Vec<String> = still
            .iter()
            .chain(states)
            .map(|k| format!("y{}", k.0))
            .collect();
        let (known, before, slots) = (self.known.clone(), self.at, self.reader.values.clone());
        self.line("refine ⟨?_, ?_⟩");
        self.line(&format!("· intro round below {}", parts.label()));
        self.room += 2;
        self.line(&format!(
            "have f := f round (by rw [count]; exact below)\nobtain ⟨{}⟩ := key round",
            facts.join(", ")
        ));
        self.at += 1;
        let inner = self.at;
        self.line(&format!(
            "generalize (Step.exec {name})^[round] w{before} = w{inner} at f {}",
            facts.join(" ")
        ));
        self.same(still);
        self.unpacked(states);
        let mut left = Some(conditions);
        for (line, _) in &parts.body {
            let (name, value) = assignment(line)?;
            self.line("obtain ⟨f, g⟩ := f");
            if !self.assign(name, value, "g", &mut left)? {
                break;
            }
            self.line("have f := g");
        }
        self.room -= 2;
        (self.known, self.at, self.reader.values) = (known, before, slots);
        Some(())
    }

    /// The slots that a loop leaves alone.
    fn same(&mut self, still: &[(usize, String)]) {
        let now = self.at;
        for (slot, name) in still {
            self.line(&format!(
                "have x{slot}_{now} : w{now} {slot} = {name} := y{slot}"
            ));
        }
    }
}

fn assignment(line: &Member) -> Option<(&String, &Expr)> {
    match line {
        Member::Let(l) => Some((&l.name, &l.value)),
        Member::State(s) => Some((&s.name, &s.init)),
        Member::Advance(a) => Some((&a.name, &a.value)),
        _ => None,
    }
}

/// Follow the lines that a rule needs. `None` when there is something else than assignments and simple loops.
pub fn follow<'a>(told: &Told<'a>, reader: Reader<'a>) -> Option<(Followed, Reader<'a>)> {
    let mut script = Script {
        model: told.model,
        wanted: told.wanted,
        number: told.number,
        slots: HashMap::new(),
        reader,
        known: Vec::new(),
        at: 0,
        out: String::new(),
        bodies: String::new(),
        rounds: Vec::new(),
        fixed: Vec::new(),
        room: 2,
    };
    for i in &told.wanted.inputs {
        let (decl, whole) = super::statement::input(told.model, *i);
        let slot = script.slot(&decl.name);
        let name = escaped(&decl.name);
        let name = if whole {
            format!("({name} : ℝ)")
        } else {
            name
        };
        script.known.push((slot, name));
    }
    let (mut steps, mut acts) = (Vec::new(), Vec::new());
    for (at, after) in told.wanted.lines.iter().zip(&told.wanted.live) {
        script.line("obtain ⟨f, h⟩ := h.peel");
        let member = &script.model.members[*at];
        if let Member::Loop(l) = member {
            let (step, act) = script.repeat(l, after, steps.len() + 1)?;
            steps.push(step);
            acts.push(act);
            continue;
        }
        let (name, value) = assignment(member)?;
        let (term, _) = script.term(value)?;
        script.assign(name, value, "h", &mut None)?;
        let slot = script.slot(name);
        steps.push(format!(".set {slot} {}", term.text()));
        acts.push(Act::Set(slot, term));
    }
    let mut step = String::new();
    for s in &steps {
        let _ = write!(step, ".seq ({s})\n      (");
    }
    step.push_str(".skip");
    step.push_str(&")".repeat(steps.len()));
    let facts = script.facts();
    Some((
        Followed {
            bodies: script.bodies,
            step,
            acts,
            rounds: script.rounds,
            fixed: script.fixed,
            slots: script.slots.len(),
            proof: script.out,
            facts,
        },
        script.reader,
    ))
}
