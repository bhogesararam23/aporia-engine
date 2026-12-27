//! Semantic analysis and lowering to A-IR, in one pass.
//!
//! Resolution, unit inference and instruction emission happen together because all three need the
//! same thing: a scope that maps a name to a value, a representation and a unit. Splitting them
//! would build an intermediate typed tree only to walk it again, with the same facts stored twice
//! and free to drift apart.
//!
//! How a finding is graded is the interesting part of the design, so it is stated once here:
//!
//! - A **dimension** mismatch is an error. `m + s` is never intended.
//! - A **scale** mismatch is a warning. `km/h` and `m/s` are the same kind of quantity, and a
//!   factor of 3.6 between them is very often a deliberate conversion. Refusing conversions would
//!   make the checker something authors work around; staying silent about them would discard the
//!   one static signal that catches the "unit and dimension mistakes" fault class. So the message
//!   names both units and the factor, and the author decides.
//!
//! A numeric literal written where a unit was declared adopts that unit, which is what makes
//! `state x : m = 1.0` mean one metre rather than one of nothing.

mod calls;
mod constraints;
mod declarations;
mod equations;
mod expressions;
mod flows;
mod fold;
mod passes;
mod relations;
mod statements;
mod units;
mod util;

use crate::ast::AstModel;
use crate::span::{Diagnostic, Diagnostics, Span};
use crate::units::Unit;
use aporia_ir::{BlockId, Model, NumType, Operand, verify};
use std::collections::HashMap;

/// The result of compiling a model.
#[derive(Debug)]
pub struct Compiled {
    pub model: Model,
    pub diagnostics: Diagnostics,
}

impl Compiled {
    /// The model, unless something was recorded at error severity.
    #[must_use]
    pub fn into_model(self) -> Option<Model> {
        if self.diagnostics.has_errors() {
            None
        } else {
            Some(self.model)
        }
    }
}

/// Lower an AST into an A-IR model.
///
/// `model` is best effort: when the input contains errors it may be incomplete. Callers should look
/// at `diagnostics` first, then run [`aporia_ir::verify`] on the model even when nothing failed —
/// the verifier is the boundary every backend relies on.
#[must_use]
pub fn lower(ast: &AstModel) -> Compiled {
    let mut b = Binder {
        m: Model::new(ast.name.clone()),
        scope: HashMap::new(),
        diag: Diagnostics::new(),
        block: 0 as BlockId,
        let_count: 0,
        in_loop: false,
        states_will_change: false,
    };
    b.m.doc = ast.doc.clone().unwrap_or_default();
    b.declarations(ast);
    b.body(ast);
    let model = b.m;
    let diag = b.diag;
    Compiled {
        model,
        diagnostics: diag,
    }
}

/// A resolved name: what to load, how it is stored, and what it is.
#[derive(Clone, Copy, Debug)]
struct Bound {
    value: Operand,
    num: NumType,
    unit: Unit,
}

struct Binder {
    m: Model,
    scope: HashMap<String, Bound>,
    diag: Diagnostics,
    block: BlockId,
    let_count: usize,
    in_loop: bool,
    /// A loop or a flow follows, so a state does not have its last value yet.
    states_will_change: bool,
}

/// Compile a `.ap` source in one call: lex, parse, lower, verify.
pub fn compile(path: &str, text: &str) -> Compiled {
    let src = crate::span::Source::new(path, text);
    let mut diag = Diagnostics::new();
    let Some(tokens) = crate::lexer::lex(&src, &mut diag) else {
        return Compiled {
            model: Model::new(""),
            diagnostics: diag,
        };
    };
    let Some(ast) = crate::parser::parse(&tokens, &mut diag) else {
        return Compiled {
            model: Model::new(""),
            diagnostics: diag,
        };
    };
    let Compiled { model, diagnostics } = lower(&ast);
    diag.items.extend(diagnostics.items);
    let report = verify(&model);
    for e in report.errors {
        diag.push(Diagnostic::error(e.message, Span::new(0, 0)));
    }
    for w in report.warnings {
        diag.push(Diagnostic::warning(w.message, Span::new(0, 0)));
    }
    Compiled {
        model,
        diagnostics: diag,
    }
}

#[cfg(test)]
mod tests;
