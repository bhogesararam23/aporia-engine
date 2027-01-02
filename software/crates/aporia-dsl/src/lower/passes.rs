//! The binder's plumbing (errors, emission, lookup) and its two passes over a model.

use super::nearest;
use super::{Binder, Bound};
use crate::ast::{AstModel, Member};
use crate::builtins;
use crate::span::{Diagnostic, Span};
use crate::units::Unit;
use aporia_ir::{Instr, InstrKind, Lit, NumType, Operand, Ty, Unop};

impl Binder {
    pub(super) fn error(&mut self, message: impl Into<String>, span: Span) {
        self.diag.push(Diagnostic::error(message, span));
    }

    pub(super) fn warning(&mut self, message: impl Into<String>, span: Span) {
        self.diag.push(Diagnostic::warning(message, span));
    }

    /// A name nobody declared, or one whose declaration was refused: about that one enough was said.
    pub(super) fn unknown_name(&mut self, name: &str, span: Span) {
        if self.refused.contains(name) {
            return;
        }
        if let Some(count) = self.several.get(name) {
            let message = format!(
                "`{name}` has no one value: its equation is said to have {count} solutions"
            );
            self.error(message, span);
            return;
        }
        let mut names: Vec<&str> = self.scope.keys().map(String::as_str).collect();
        names.extend(builtins::NAMED_CONSTANTS.iter().map(|c| c.0));
        names.extend(builtins::PHYSICAL_CONSTANTS.iter().map(|c| c.0));
        let mut found = Diagnostic::error(format!("`{name}` is not defined here"), span);
        found.help = nearest(name, names).map(|near| format!("did you mean `{near}`?"));
        self.diag.push(found);
    }

    pub(super) fn emit(&mut self, ty: Ty, kind: InstrKind) -> Operand {
        let id = self.m.instrs.len() as u32;
        self.m.instrs.push(Instr { ty, kind });
        self.places.push(self.here);
        self.m.blocks[self.block as usize].instrs.push(id);
        Operand::Node(id)
    }

    /// The value a state has here. Its slot would be read again wherever the name is used, and by then a
    /// loop may have changed it (#263).
    pub(super) fn as_it_is_now(&mut self, mut b: Bound) -> Bound {
        if self.states_will_change && !self.in_loop && matches!(b.value, Operand::Slot(_)) {
            let ty = Ty {
                num: b.num,
                dim: b.unit.dim,
            };
            let kind = InstrKind::Un {
                op: Unop::Cast(b.num),
                a: b.value,
            };
            b.value = self.emit(ty, kind);
        }
        b
    }

    pub(super) fn lookup(&self, name: &str) -> Option<Bound> {
        if let Some(b) = self.scope.get(name) {
            return Some(*b);
        }
        // A named constant is what a name means when the model declares nothing of that name. `e` is
        // too common a letter to take away from an author, so the declared one wins, everywhere.
        builtins::named_constant(name)
            .map(|v| (v, Unit::dimensionless()))
            .or_else(|| builtins::physical_constant(name))
            .map(|(v, unit)| Bound {
                value: Operand::Lit(Lit::F64(v)),
                num: NumType::F64,
                unit,
            })
    }

    // ------------------------------------------------------------------- passes

    /// Parameters and state come first: a loop body mentions state declared above it, and a domain
    /// bound may mention a parameter declared before it.
    pub(super) fn declarations(&mut self, ast: &AstModel) {
        for member in &ast.members {
            match member {
                Member::Input(d) => self.input(d),
                Member::State(d) => self.state(d),
                Member::Output(d) => self.output(d),
                _ => {}
            }
            if let Some(name) = member.declares() {
                self.note_refused(name);
            }
        }
        // A model either computes its outputs or declares them external. Both at once is refused,
        // and the reason is a lie waiting to happen: the analysis path executes a model as a whole,
        // so a foreign program answering for `deflection` in a model that also writes `let stress =
        // deflection / area` would leave that equation unread. Either the equations belong to the
        // program -- in which case APORIA should not be shown a decorative copy of them -- or they
        // belong to the model, in which case the outputs are not external. Relaxing this needs an
        // execution path that can answer per value, and nothing has that yet.
        if ast.members.iter().any(|m| matches!(m, Member::Output(_))) {
            for member in &ast.members {
                match member {
                    Member::Let(d) => self.error(
                        format!(
                            "`{}` computes a value, but this model declares external outputs; \
                             a program supplies every output or the model does",
                            d.name
                        ),
                        d.span,
                    ),
                    Member::State(_) | Member::Loop(_) | Member::Advance(_) => self.error(
                        "state and loops belong to the model's own arithmetic, which an external \
                         output cannot have",
                        member.span(),
                    ),
                    Member::Watch(w) => self.error(
                        "`watch` records a value the model computes inside its loop, and an \
                         external model has no loop to record",
                        w.span,
                    ),
                    _ => {}
                }
            }
        }
    }

    pub(super) fn body(&mut self, ast: &AstModel) {
        self.in_loop = false;
        self.read_names = super::equations::read_names(&ast.members);
        let last = ast
            .members
            .iter()
            .rposition(|m| matches!(m, Member::Loop(_) | Member::Flow(_)));
        for (at, member) in ast.members.iter().enumerate() {
            self.states_will_change = last.is_some_and(|last| at < last);
            match member {
                Member::Input(_) | Member::State(_) | Member::Output(_) => {}
                other => self.statement(other),
            }
            if let Member::Let(d) = member {
                self.note_refused(&d.name);
            }
        }
        // Rules about the inputs alone are a model too. What they compare is its result.
        if self.m.outputs.is_empty() && !self.m.constraints.is_empty() {
            for (i, rule) in self.m.constraints.clone().iter().enumerate() {
                let Some(value) = rule.kind.operands().first().copied().copied() else {
                    continue;
                };
                let ty = match value {
                    Operand::Param(p) => self.m.params[p as usize].ty,
                    Operand::Node(n) => self.m.instrs[n as usize].ty,
                    Operand::Slot(_) | Operand::Lit(_) => continue,
                };
                self.push_output(&format!("rule_{}", i + 1), ty, value, ast.name_span);
            }
        }
        // A model with nothing observed is a model APORIA cannot analyse.
        if self.m.outputs.is_empty() && !self.diag.has_errors() {
            self.error(
                "this model observes nothing: add a `let`, a `state` or a `require`",
                ast.name_span,
            );
        }
    }

    /// After a declaration: when it did not bind its name, an error has been reported, and the lines that
    /// use the name are not to blame.
    pub(super) fn note_refused(&mut self, name: &str) {
        if !self.scope.contains_key(name) {
            self.refused.insert(name.to_string());
        }
    }

    pub(super) fn statement(&mut self, member: &Member) {
        match member {
            Member::Let(d) => self.let_decl(d),
            Member::Advance(s) => self.advance(s),
            Member::Loop(l) => self.loop_stmt(l),
            Member::Watch(w) => self.watch(w),
            Member::Require(r) => {
                self.line = r.span;
                self.require(r);
            }
            Member::Solve(s) => {
                self.line = s.span;
                self.solve(s);
            }
            Member::Flow(f) => self.flow(f),
            Member::Check(c) => self.check(c),
            Member::Input(_)
            | Member::State(_)
            | Member::Output(_)
            | Member::Const(_)
            | Member::Fn(_)
            | Member::Use(_) => {
                self.error(
                    "a declaration appeared where a statement was expected",
                    member.span(),
                );
            }
        }
    }
}
