//! What only matters when a condition holds.
//!
//! `if x > 0 then ln(x) else 0` is lowered to a logarithm, a comparison and a choice, and every interpreter
//! carries out all three. For `x = -1` the logarithm has no value, and nobody asked for it. This says for
//! which instructions that is so, because they are only used by one side of a choice.

use crate::ir::{Builtin, Id, InstrKind, Model, Operand};

/// The choice an instruction is for, and on which side of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    pub choice: Id,
    /// Used where the condition is true, and not where it is false.
    pub when: bool,
}

impl Model {
    /// For each instruction the innermost choice it is only used by, or `None`. Empty when the model has no
    /// choice in it.
    #[must_use]
    pub fn guards(&self) -> Vec<Option<Guard>> {
        let chooses = |kind: &InstrKind| {
            matches!(
                kind,
                InstrKind::Call {
                    builtin: Builtin::Select,
                    ..
                }
            )
        };
        if !self.instrs.iter().any(|i| chooses(&i.kind)) {
            return Vec::new();
        }
        // `None`: not used so far. `Some(None)`: used by something that always counts.
        let mut found: Vec<Option<Option<Guard>>> = vec![None; self.instrs.len()];
        let mut always = |o: &Operand| {
            if let Operand::Node(id) = o {
                found[*id as usize] = Some(None);
            }
        };
        self.outputs.iter().for_each(|o| always(&o.value));
        self.traces.iter().for_each(|t| always(&t.value));
        self.slots.iter().for_each(|s| always(&s.init));
        for id in self.rule_nodes() {
            always(&Operand::Node(id));
        }
        // What uses an instruction comes behind it, so one pass from the end is enough.
        for (at, instr) in self.instrs.iter().enumerate().rev() {
            let own = found[at].unwrap_or(None);
            let mut uses = |o: &Operand, guard: Option<Guard>| {
                if let Operand::Node(id) = o {
                    let place = &mut found[*id as usize];
                    *place = match *place {
                        None => Some(guard),
                        Some(before) if before == guard => Some(before),
                        Some(_) => Some(None),
                    };
                }
            };
            match &instr.kind {
                InstrKind::Call {
                    builtin: Builtin::Select,
                    args,
                } if args.len() == 3 => {
                    let choice = at as Id;
                    uses(&args[0], own);
                    uses(&args[1], Some(Guard { choice, when: true }));
                    uses(
                        &args[2],
                        Some(Guard {
                            choice,
                            when: false,
                        }),
                    );
                }
                InstrKind::Call { args, .. } => args.iter().for_each(|a| uses(a, own)),
                InstrKind::Bin { a, b, .. } => {
                    uses(a, own);
                    uses(b, own);
                }
                InstrKind::Un { a, .. } => uses(a, own),
                InstrKind::For { trip, .. } => uses(trip, None),
                InstrKind::Write { value, .. } => uses(value, None),
                InstrKind::Opaque => {}
            }
        }
        found.into_iter().map(|g| g.unwrap_or(None)).collect()
    }
}
