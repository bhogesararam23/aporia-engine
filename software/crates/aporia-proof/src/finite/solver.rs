//! A solver for clauses: conflict-driven clause learning, with the first unique implication point, two watched
//! literals, the VSIDS order and restarts after Luby's sequence. It writes what it learns as LRAT steps. Nothing it
//! says is believed: an assignment is evaluated in the model, and a refutation is checked.

use std::fmt::Write as _;

/// Conflicts after which it gives up.
const MOST_CONFLICTS: u64 = 1_000_000;

pub(super) enum Solved {
    Satisfied(Vec<bool>),
    Refuted(String),
}

/// A step of the proof: the clause learnt, and the clauses it follows from.
struct Step {
    literals: Vec<i32>,
    hints: Vec<usize>,
}

struct Solver {
    /// Input clauses, then learnt ones. A clause's number in the proof is its place here plus one.
    clauses: Vec<Vec<i32>>,
    /// Per literal, the clauses that watch it.
    watches: Vec<Vec<usize>>,
    /// Per variable: 1 true, -1 false, 0 open.
    value: Vec<i8>,
    level: Vec<u32>,
    reason: Vec<usize>,
    /// Where on the trail the variable was set.
    place: Vec<usize>,
    trail: Vec<i32>,
    /// Where on the trail each level begins.
    levels: Vec<usize>,
    propagated: usize,
    activity: Vec<f64>,
    step_up: f64,
    saved: Vec<bool>,
    inputs: usize,
    steps: Vec<Step>,
    /// Per learnt clause, the number of levels its literals were set at when it was learnt (Audemard and Simon).
    spread: Vec<u32>,
    /// Learnt clauses that are no longer watched. They stay, since the proof may rest on them.
    dropped: Vec<bool>,
}

const NONE: usize = usize::MAX;

fn variable(literal: i32) -> usize {
    literal.unsigned_abs() as usize - 1
}

fn slot(literal: i32) -> usize {
    2 * variable(literal) + usize::from(literal < 0)
}

impl Solver {
    fn new(variables: u32, clauses: &[Vec<i32>]) -> Self {
        let n = variables as usize;
        Self {
            clauses: clauses.to_vec(),
            watches: vec![Vec::new(); 2 * n],
            value: vec![0; n],
            level: vec![0; n],
            reason: vec![NONE; n],
            place: vec![0; n],
            trail: Vec::new(),
            levels: Vec::new(),
            propagated: 0,
            activity: vec![0.0; n],
            step_up: 1.0,
            saved: vec![false; n],
            inputs: clauses.len(),
            steps: Vec::new(),
            spread: Vec::new(),
            dropped: Vec::new(),
        }
    }

    fn of(&self, literal: i32) -> i8 {
        self.value[variable(literal)] * if literal < 0 { -1 } else { 1 }
    }

    fn set(&mut self, literal: i32, because: usize) {
        let v = variable(literal);
        self.value[v] = if literal < 0 { -1 } else { 1 };
        self.level[v] = self.levels.len() as u32;
        self.reason[v] = because;
        self.place[v] = self.trail.len();
        self.trail.push(literal);
    }

    /// Watch the input clauses and set the ones of one literal. The clause that is false already, if one is.
    fn start(&mut self) -> Option<usize> {
        for at in 0..self.inputs {
            match self.clauses[at][..] {
                [] => return Some(at),
                [only] => match self.of(only) {
                    0 => self.set(only, at),
                    -1 => return Some(at),
                    _ => {}
                },
                [a, b, ..] => {
                    self.watches[slot(a)].push(at);
                    self.watches[slot(b)].push(at);
                }
            }
        }
        None
    }

    /// Everything that follows from what is set. The clause that became false, if one did.
    fn propagate(&mut self) -> Option<usize> {
        while self.propagated < self.trail.len() {
            let gone = -self.trail[self.propagated];
            self.propagated += 1;
            let mut watching = std::mem::take(&mut self.watches[slot(gone)]);
            let mut kept = 0;
            let mut conflict = None;
            let mut next = 0;
            while next < watching.len() {
                let at = watching[next];
                next += 1;
                if self.clauses[at][0] == gone {
                    self.clauses[at].swap(0, 1);
                }
                let first = self.clauses[at][0];
                if self.of(first) == 1 {
                    watching[kept] = at;
                    kept += 1;
                    continue;
                }
                let other =
                    (2..self.clauses[at].len()).find(|&k| self.of(self.clauses[at][k]) != -1);
                if let Some(k) = other {
                    self.clauses[at].swap(1, k);
                    let now = self.clauses[at][1];
                    self.watches[slot(now)].push(at);
                    continue;
                }
                watching[kept] = at;
                kept += 1;
                if self.of(first) == -1 {
                    conflict = Some(at);
                    break;
                }
                self.set(first, at);
            }
            watching.drain(kept..next);
            self.watches[slot(gone)] = watching;
            if conflict.is_some() {
                return conflict;
            }
        }
        None
    }

    fn bump(&mut self, v: usize) {
        self.activity[v] += self.step_up;
        if self.activity[v] > 1e100 {
            for a in &mut self.activity {
                *a *= 1e-100;
            }
            self.step_up *= 1e-100;
        }
    }

    /// What a conflict teaches: the clause, with the literal of the present level first, and the clauses it follows
    /// from, in the order in which each of them forces a literal.
    fn analyse(&mut self, conflict: usize) -> Step {
        let current = self.levels.len() as u32;
        let mut seen = vec![false; self.value.len()];
        let mut used = Vec::new();
        let mut learnt = vec![0];
        let mut open = 0;
        let mut clause = conflict;
        let mut at = self.trail.len();
        let mut skip = NONE;
        loop {
            for k in 0..self.clauses[clause].len() {
                let literal = self.clauses[clause][k];
                let v = variable(literal);
                if v == skip || seen[v] {
                    continue;
                }
                seen[v] = true;
                if current == 0 || self.level[v] == 0 {
                    self.grounds(v, &mut seen, &mut used);
                } else {
                    self.bump(v);
                    if self.level[v] == current {
                        open += 1;
                    } else {
                        learnt.push(literal);
                    }
                }
            }
            if current == 0 {
                learnt.clear();
                break;
            }
            loop {
                at -= 1;
                if seen[variable(self.trail[at])] {
                    break;
                }
            }
            let literal = self.trail[at];
            skip = variable(literal);
            open -= 1;
            if open == 0 {
                learnt[0] = -literal;
                break;
            }
            clause = self.reason[skip];
            used.push(skip);
        }
        self.shorten(&mut learnt, &mut seen, &mut used);
        used.sort_by_key(|&v| self.place[v]);
        let mut hints: Vec<usize> = used.iter().map(|&v| self.reason[v]).collect();
        hints.push(conflict);
        Step {
            literals: learnt,
            hints,
        }
    }

    /// Leave out a literal whose reason holds nothing that is not in the clause already. The reason becomes one
    /// more of the clauses that the learnt one follows from.
    fn shorten(&self, learnt: &mut Vec<i32>, seen: &mut [bool], used: &mut Vec<usize>) {
        let inside: Vec<bool> = seen.to_vec();
        let mut at = 1;
        while at < learnt.len() {
            let v = variable(learnt[at]);
            let reason = self.reason[v];
            let covered = reason != NONE
                && self.clauses[reason].iter().all(|&l| {
                    let u = variable(l);
                    u == v || inside[u] || self.level[u] == 0
                });
            if !covered {
                at += 1;
                continue;
            }
            learnt.remove(at);
            used.push(v);
            for &literal in &self.clauses[reason] {
                let u = variable(literal);
                if u != v && self.level[u] == 0 && !seen[u] {
                    seen[u] = true;
                    self.grounds(u, seen, used);
                }
            }
        }
    }

    /// A variable set at level 0 rests on its reason, and that on the reasons of the others in it.
    fn grounds(&self, from: usize, seen: &mut [bool], used: &mut Vec<usize>) {
        let mut waiting = vec![from];
        while let Some(v) = waiting.pop() {
            used.push(v);
            for &literal in &self.clauses[self.reason[v]] {
                let other = variable(literal);
                if !seen[other] {
                    seen[other] = true;
                    waiting.push(other);
                }
            }
        }
    }

    fn back_to(&mut self, level: u32) {
        let Some(&keep) = self.levels.get(level as usize) else {
            return;
        };
        for &literal in &self.trail[keep..] {
            let v = variable(literal);
            self.saved[v] = self.value[v] == 1;
            self.value[v] = 0;
        }
        self.trail.truncate(keep);
        self.levels.truncate(level as usize);
        self.propagated = keep;
    }

    /// Take the learnt clause in, go back as far as it allows, and set what it now forces.
    fn learn(&mut self, mut step: Step) {
        let literals = &mut step.literals;
        // The second watched literal is the one set last among the others.
        let back = (1..literals.len())
            .max_by_key(|&k| self.level[variable(literals[k])])
            .map_or(0, |k| {
                literals.swap(1, k);
                self.level[variable(literals[1])]
            });
        let mut levels: Vec<u32> = literals.iter().map(|&l| self.level[variable(l)]).collect();
        levels.sort_unstable();
        levels.dedup();
        self.spread
            .push(u32::try_from(levels.len()).unwrap_or(u32::MAX));
        self.dropped.push(false);
        self.back_to(back);
        let at = self.clauses.len();
        self.clauses.push(step.literals.clone());
        if let [a, b, ..] = step.literals[..] {
            self.watches[slot(a)].push(at);
            self.watches[slot(b)].push(at);
        }
        self.set(step.literals[0], at);
        self.steps.push(step);
        self.step_up /= 0.95;
    }

    /// Stop watching the half of the learnt clauses that bind the most levels, and are no reason of what is set.
    fn reduce(&mut self) {
        let mut locked = vec![false; self.steps.len()];
        for &literal in &self.trail {
            let because = self.reason[variable(literal)];
            if because != NONE && because >= self.inputs {
                locked[because - self.inputs] = true;
            }
        }
        let mut weak: Vec<usize> = (0..self.steps.len())
            .filter(|&k| !self.dropped[k] && !locked[k] && self.spread[k] > 2)
            .collect();
        weak.sort_by_key(|&k| std::cmp::Reverse((self.spread[k], self.steps[k].literals.len())));
        weak.truncate(weak.len() / 2);
        for k in weak {
            self.dropped[k] = true;
        }
        let (inputs, dropped) = (self.inputs, &self.dropped);
        for watching in &mut self.watches {
            watching.retain(|&at| at < inputs || !dropped[at - inputs]);
        }
    }

    /// The open variable that has taken part in the most conflicts lately.
    fn pick(&self) -> Option<usize> {
        (0..self.value.len())
            .filter(|&v| self.value[v] == 0)
            .max_by(|&a, &b| {
                self.activity[a]
                    .total_cmp(&self.activity[b])
                    .then(b.cmp(&a))
            })
    }

    /// The steps that the empty clause rests on, as LRAT lines.
    fn proof(&self, last: &Step) -> String {
        let mut needed = vec![false; self.steps.len()];
        let mark = |hints: &[usize], needed: &mut Vec<bool>| {
            for &h in hints {
                if h >= self.inputs {
                    needed[h - self.inputs] = true;
                }
            }
        };
        mark(&last.hints, &mut needed);
        for at in (0..self.steps.len()).rev() {
            if needed[at] {
                mark(&self.steps[at].hints, &mut needed);
            }
        }
        let mut out = String::new();
        let mut line = |id: usize, step: &Step| {
            let _ = write!(out, "{id}");
            for literal in &step.literals {
                let _ = write!(out, " {literal}");
            }
            out.push_str(" 0");
            for hint in &step.hints {
                let _ = write!(out, " {}", hint + 1);
            }
            out.push_str(" 0\n");
        };
        for (at, step) in self.steps.iter().enumerate() {
            if needed[at] {
                line(self.inputs + at + 1, step);
            }
        }
        line(self.clauses.len() + 1, last);
        out
    }
}

/// Luby, Sinclair and Zuckerman's sequence 1 1 2 1 1 2 4 …, at place `i` counted from 1.
fn luby(mut i: u64) -> u64 {
    loop {
        let size = (i + 1).next_power_of_two() - 1;
        if i == size {
            return size.div_ceil(2);
        }
        i -= size / 2;
    }
}

pub(super) fn solve(variables: u32, clauses: &[Vec<i32>]) -> Result<Solved, String> {
    let mut solver = Solver::new(variables, clauses);
    if let Some(conflict) = solver.start() {
        let step = solver.analyse(conflict);
        return Ok(Solved::Refuted(solver.proof(&step)));
    }
    let (mut conflicts, mut restarts, mut since, mut reductions) = (0, 1, 0, 0);
    loop {
        if let Some(conflict) = solver.propagate() {
            let step = solver.analyse(conflict);
            if step.literals.is_empty() {
                return Ok(Solved::Refuted(solver.proof(&step)));
            }
            solver.learn(step);
            conflicts += 1;
            since += 1;
            if conflicts >= MOST_CONFLICTS {
                return Err(format!(
                    "undecided after {MOST_CONFLICTS} conflicts: the problem is too hard for this solver. Write the \
                     clauses with `--cnf` and give them to another"
                ));
            }
        } else if since >= 64 * luby(restarts) {
            restarts += 1;
            since = 0;
            solver.back_to(0);
            if conflicts >= (reductions + 1) * 2000 + reductions * reductions * 150 {
                reductions += 1;
                solver.reduce();
            }
        } else if let Some(v) = solver.pick() {
            solver.levels.push(solver.trail.len());
            let literal = i32::try_from(v + 1).unwrap_or(i32::MAX);
            let literal = if solver.saved[v] { literal } else { -literal };
            solver.set(literal, NONE);
        } else {
            return Ok(Solved::Satisfied(
                solver.value.iter().map(|&v| v == 1).collect(),
            ));
        }
    }
}
