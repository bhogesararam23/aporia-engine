//! Problems with finitely many inputs, decided completely (#248).
//!
//! The question is the one a finite problem asks: are there values for the inputs at which every rule and every
//! assumption holds? Each input has one of a few values. Each rule is evaluated, by the same evaluation as every
//! other proof uses, at every combination of the values of the inputs it depends on, and each combination at which
//! it is false becomes a clause that forbids it. So there is no second account of what a rule means. The clauses
//! go to a solver. What it finds is evaluated again in the model; what it does not find, it has to refute with a
//! proof in the LRAT format, which `check` verifies without the solver's help.

mod check;
mod solver;

use crate::evaluate::{Follow, Goal, judge, together};
use crate::interval::{Interval, Reading};
use aporia_ir::{Claim, ConstraintKind, Domain, InstrKind, Model, NumType, Operand};

pub use check::check;

/// The most values one input may have.
const MOST_VALUES: usize = 256;

/// The most combinations of values that one rule is evaluated at.
const MOST_COMBINATIONS: usize = 1 << 16;

/// The most clauses.
const MOST_CLAUSES: usize = 2_000_000;

/// Numbers of variables are far below where this could lose one.
fn signed(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// A model as clauses. A literal is the number of a variable, counted from 1, negative for "not".
#[derive(Clone, Debug)]
pub struct Problem {
    pub variables: u32,
    pub clauses: Vec<Vec<i32>>,
    inputs: Vec<Input>,
}

#[derive(Clone, Debug)]
struct Input {
    values: Vec<f64>,
    /// The first of its variables. One of two values has one variable, one of `n > 2` has `n`.
    first: i32,
}

impl Input {
    /// The clause part that says "not this value".
    fn not(&self, at: usize) -> Option<i32> {
        match self.values.len() {
            1 => None,
            2 => Some(if at == 0 { self.first } else { -self.first }),
            _ => Some(-(self.first + signed(at))),
        }
    }
}

impl Problem {
    /// The clauses in the DIMACS format, which other solvers and checkers read.
    #[must_use]
    pub fn dimacs(&self) -> String {
        let mut out = format!("p cnf {} {}\n", self.variables, self.clauses.len());
        for clause in &self.clauses {
            for literal in clause {
                out.push_str(&literal.to_string());
                out.push(' ');
            }
            out.push_str("0\n");
        }
        out
    }

    fn values(&self, assignment: &[bool]) -> Vec<f64> {
        let set = |variable: i32| assignment[variable as usize - 1];
        self.inputs
            .iter()
            .map(|input| {
                let n = signed(input.values.len());
                let at = match n {
                    1 => 0,
                    2 => i32::from(set(input.first)),
                    _ => (0..n).find(|&k| set(input.first + k)).unwrap_or(0),
                };
                input.values[at as usize]
            })
            .collect()
    }
}

/// What came of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// Values of the inputs, in the order of the model, at which everything holds.
    Found(Vec<f64>),
    /// There are none: the proof of it, in the LRAT format, about the clauses of the problem.
    Nothing(String),
}

fn values(input: &aporia_ir::Param) -> Result<Vec<f64>, String> {
    let name = &input.name;
    let all = match &input.domain {
        Domain::Choices(of) => of.clone(),
        Domain::Interval { lo, hi } if input.ty.num == NumType::I64 => {
            let (lo, hi) = (lo.ceil(), hi.floor());
            if !(hi - lo < MOST_VALUES as f64 && lo <= hi) {
                return Err(format!(
                    "`{name}` has more than {MOST_VALUES} values, or none"
                ));
            }
            (0..=(hi - lo) as u32).map(|k| lo + f64::from(k)).collect()
        }
        Domain::Interval { .. } => {
            return Err(format!(
                "`{name}` ranges over a continuum: a finite problem has inputs that are whole numbers, as \
                 `input {name} : count in [0, 1]`, or a few values, as `input {name} in {{0, 1}}`"
            ));
        }
    };
    if all.is_empty() || all.len() > MOST_VALUES {
        return Err(format!(
            "`{name}` has more than {MOST_VALUES} values, or none"
        ));
    }
    Ok(all)
}

/// One thing that has to hold: a rule, or an assumption.
struct Demand {
    name: String,
    goals: Vec<Goal>,
    operands: Vec<Operand>,
}

fn demands(model: &Model) -> Vec<Demand> {
    let rules = model.constraints.iter().map(|c| {
        let goals = match &c.kind {
            ConstraintKind::Finite { value } => vec![Goal::Finite(*value)],
            ConstraintKind::Cmp {
                lhs,
                cmp,
                rhs,
                tolerance,
            } => vec![Goal::Claim(Claim {
                lhs: *lhs,
                cmp: *cmp,
                rhs: *rhs,
                tolerance: *tolerance,
                negated: false,
            })],
            ConstraintKind::Any { of } => of.iter().copied().map(Goal::Claim).collect(),
        };
        Demand {
            name: c.name.clone(),
            goals,
            operands: c.kind.operands().into_iter().copied().collect(),
        }
    });
    let assumed = model.assumptions.iter().map(|a| Demand {
        name: a.name.clone(),
        goals: vec![Goal::Claim(a.claim)],
        operands: a.claim.operands().into_iter().copied().collect(),
    });
    rules.chain(assumed).collect()
}

/// Whether the demand is met at these values.
fn met(model: &Model, demand: &Demand, point: &[f64]) -> Result<bool, String> {
    let ends = vec![[false; 2]; point.len()];
    let sides: Vec<Interval> = point.iter().map(|&v| Interval::point(v)).collect();
    let seen = judge(
        model,
        (&demand.goals, &ends),
        &sides,
        Reading::Exact,
        200_000_000,
        Follow::Values,
    );
    together(&seen.verdicts()).ok_or_else(|| {
        format!(
            "whether `{}` holds at {point:?} cannot be told: its two sides are too close, or it has no value there",
            demand.name
        )
    })
}

/// The clauses of a model.
///
/// # Errors
/// When an input is not finite, a rule depends on too many of them at once, or a rule cannot be told at some values.
pub fn encode(model: &Model) -> Result<Problem, String> {
    if !model.meanings.is_empty() {
        return Err("`solve` and `flow` are not part of a finite problem".to_string());
    }
    let mut problem = Problem {
        variables: 0,
        clauses: Vec::new(),
        inputs: Vec::new(),
    };
    for param in &model.params {
        let values = values(param)?;
        let first = problem.variables.cast_signed() + 1;
        let n = signed(values.len());
        match n {
            1 => {}
            2 => problem.variables += 1,
            _ => {
                problem.variables += n.cast_unsigned();
                problem.clauses.push((first..first + n).collect());
                for a in 0..n {
                    for b in a + 1..n {
                        problem.clauses.push(vec![-(first + a), -(first + b)]);
                    }
                }
            }
        }
        problem.inputs.push(Input { values, first });
    }
    for demand in demands(model) {
        forbid(model, &demand, &mut problem)?;
    }
    Ok(problem)
}

/// The inputs that these operands are made of, and how many combinations of values they have.
fn support(model: &Model, operands: &[Operand], problem: &Problem) -> (Vec<usize>, Option<usize>) {
    let used = crate::statement::inputs_of(model, operands);
    let on: Vec<usize> = (0..used.len()).filter(|&i| used[i]).collect();
    let combinations = on
        .iter()
        .try_fold(1_usize, |n, &i| {
            n.checked_mul(problem.inputs[i].values.len())
        })
        .filter(|&n| n <= MOST_COMBINATIONS);
    (on, combinations)
}

/// The part of the model that a demand is made of, and the demand about it: evaluating it then costs what the rule
/// is, and not what the whole model is. Only for a model that runs straight through; `None` otherwise.
fn part(model: &Model, demand: &Demand) -> Option<(Model, Demand)> {
    if model.blocks.len() != 1 || !model.slots.is_empty() || !model.meanings.is_empty() {
        return None;
    }
    let nodes: Vec<u32> = crate::statement::nodes_of(model, &demand.operands)
        .into_iter()
        .collect();
    let moved = |operand: Operand| match operand {
        Operand::Node(id) => nodes
            .binary_search(&id)
            .ok()
            .and_then(|at| u32::try_from(at).ok())
            .map(Operand::Node),
        other => Some(other),
    };
    let mut small = Model::new(model.name.clone());
    small.params.clone_from(&model.params);
    for &id in &nodes {
        let mut instr = model.instrs.get(id as usize)?.clone();
        match &mut instr.kind {
            InstrKind::Bin { a, b, .. } => {
                *a = moved(*a)?;
                *b = moved(*b)?;
            }
            InstrKind::Un { a, .. } => *a = moved(*a)?,
            InstrKind::Call { args, .. } => {
                for arg in args {
                    *arg = moved(*arg)?;
                }
            }
            InstrKind::Opaque => {}
            InstrKind::For { .. } | InstrKind::Write { .. } => return None,
        }
        small.blocks[0]
            .instrs
            .push(u32::try_from(small.instrs.len()).ok()?);
        small.instrs.push(instr);
    }
    let goals = demand
        .goals
        .iter()
        .map(|goal| {
            let claim = |c: &Claim| {
                Some(Claim {
                    lhs: moved(c.lhs)?,
                    rhs: moved(c.rhs)?,
                    ..*c
                })
            };
            Some(match goal {
                Goal::Finite(value) => Goal::Finite(moved(*value)?),
                Goal::Claim(c) => Goal::Claim(claim(c)?),
                Goal::Outside(c) => Goal::Outside(claim(c)?),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let operands = demand
        .operands
        .iter()
        .map(|&o| moved(o))
        .collect::<Option<_>>()?;
    let demand = Demand {
        name: demand.name.clone(),
        goals,
        operands,
    };
    Some((small, demand))
}

/// The clauses of one demand. One that says `or` about more inputs than can be tried together gets a variable for
/// each of its alternatives: the variable being true forbids what makes the alternative false, and one of the
/// variables has to be true.
fn forbid(model: &Model, demand: &Demand, problem: &mut Problem) -> Result<(), String> {
    let (on, combinations) = support(model, &demand.operands, problem);
    if let Some(combinations) = combinations {
        return table(model, demand, (&on, combinations), None, problem);
    }
    let too_many = || {
        format!(
            "`{}` depends on too many inputs at once: split it into rules about fewer",
            demand.name
        )
    };
    if demand.goals.len() < 2 {
        return Err(too_many());
    }
    let mut one_of = Vec::with_capacity(demand.goals.len());
    for goal in &demand.goals {
        let operands = match goal {
            Goal::Finite(value) => vec![*value],
            Goal::Claim(claim) | Goal::Outside(claim) => {
                claim.operands().into_iter().copied().collect()
            }
        };
        let (on, combinations) = support(model, &operands, problem);
        let combinations = combinations.ok_or_else(too_many)?;
        problem.variables += 1;
        let holds = problem.variables.cast_signed();
        let alternative = Demand {
            name: demand.name.clone(),
            goals: vec![*goal],
            operands,
        };
        table(
            model,
            &alternative,
            (&on, combinations),
            Some(-holds),
            problem,
        )?;
        one_of.push(holds);
    }
    problem.clauses.push(one_of);
    Ok(())
}

/// A clause for every combination of values at which the demand is not met, each with `unless` added.
fn table(
    model: &Model,
    demand: &Demand,
    (on, combinations): (&[usize], usize),
    unless: Option<i32>,
    problem: &mut Problem,
) -> Result<(), String> {
    let small = part(model, demand);
    let (model, demand) = small
        .as_ref()
        .map_or((model, demand), |(model, demand)| (model, demand));
    let mut point: Vec<f64> = problem.inputs.iter().map(|i| i.values[0]).collect();
    for number in 0..combinations {
        let mut left = number;
        let mut clause = Vec::with_capacity(on.len() + 1);
        for &i in on.iter().rev() {
            let input = &problem.inputs[i];
            let at = left % input.values.len();
            left /= input.values.len();
            point[i] = input.values[at];
            clause.extend(input.not(at));
        }
        if !met(model, demand, &point)? {
            clause.extend(unless);
            clause.reverse();
            problem.clauses.push(clause);
            if problem.clauses.len() > MOST_CLAUSES {
                return Err(format!("more than {MOST_CLAUSES} clauses"));
            }
        }
    }
    Ok(())
}

/// Values at which every rule and assumption of the model holds, or the proof that there are none.
///
/// # Errors
/// What `encode` refuses, and when the solver gives up.
pub fn decide(model: &Model) -> Result<(Problem, Answer), String> {
    let problem = encode(model)?;
    let answer = match solver::solve(problem.variables, &problem.clauses)? {
        solver::Solved::Satisfied(assignment) => {
            let point = problem.values(&assignment);
            for demand in demands(model) {
                if !met(model, &demand, &point)? {
                    return Err(format!(
                        "the values found do not meet `{}`: this is a fault of APORIA's",
                        demand.name
                    ));
                }
            }
            Answer::Found(point)
        }
        solver::Solved::Refuted(proof) => {
            check(&problem, &proof).map_err(|e| {
                format!("the refutation does not check: {e}: this is a fault of APORIA's")
            })?;
            Answer::Nothing(proof)
        }
    };
    Ok((problem, answer))
}
