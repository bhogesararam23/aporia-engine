//! Semantic analysis and lowering to A-IR, in one pass.
//!
//! Resolution, unit inference and instruction emission happen together because all three need the
//! same thing: a scope that maps a name to a value, a representation and a unit. Splitting them
//! would build an intermediate typed tree only to walk it again, with the same facts stored twice
//! and free to drift apart.
//!
//! Units are checked here, and a mistake in one is always an error:
//!
//! - Another **dimension**: `m + s` is never intended.
//! - Another **scale**: `km/h` and `m/s` are the same kind of quantity and differ by a factor of 3.6. This
//!   was a warning until a sum of kilometres and metres was *proven* with the wrong number (#266). A
//!   conversion that is meant is written, `speed to m/s`.
//!
//! The corpus has one entry about exactly this mistake, with published measurements. It is still read as it
//! was, by [`compile_as_before`].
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
pub(crate) use util::nearest;
mod systems;
mod written;

use crate::ast::AstModel;
use crate::span::{Diagnostic, Diagnostics, Span};
use crate::units::Unit;
use aporia_ir::{BlockId, Model, NumType, Operand, verify};
use std::collections::{HashMap, HashSet};

/// The result of compiling a model.
#[derive(Debug)]
pub struct Compiled {
    pub model: Model,
    pub diagnostics: Diagnostics,
    /// The syntax tree with every unit worked out: plain numbers, factors and operators. What reads a
    /// model from its text has to read this one, or it would read another model.
    pub written_out: Option<AstModel>,
    /// What the two sides of each rule are counted in.
    pub rule_units: Vec<Unit>,
    /// Where in the text each instruction comes from.
    pub places: Vec<Span>,
    /// The line of each rule.
    pub rule_places: Vec<Span>,
    /// What each quantity of the model is counted in.
    pub name_units: Vec<(String, Unit)>,
}

impl Compiled {
    fn refused(diagnostics: Diagnostics) -> Self {
        Self {
            model: Model::new(""),
            diagnostics,
            written_out: None,
            rule_units: Vec::new(),
            places: Vec::new(),
            rule_places: Vec::new(),
            name_units: Vec::new(),
        }
    }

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
pub fn lower(ast: AstModel) -> Compiled {
    lower_with(ast, false)
}

/// Takes the tree, because the one with the units written out is made from it. A copy would be made level
/// by level, and a chain of ten thousand terms is that deep.
fn lower_with(mut ast: AstModel, mixed_scales_allowed: bool) -> Compiled {
    let mut diag = Diagnostics::new();
    crate::expand::expand(&mut ast, &mut diag);
    if diag.has_errors() {
        return Compiled::refused(diag);
    }
    let mut b = Binder {
        m: Model::new(ast.name.clone()),
        scope: HashMap::new(),
        diag,
        block: 0 as BlockId,
        let_count: 0,
        here: ast.name_span,
        line: ast.name_span,
        places: Vec::new(),
        in_loop: false,
        states_will_change: false,
        refused: HashSet::new(),
        read_names: HashSet::new(),
        several: HashMap::new(),
        written: written::Written::default(),
        rule_units: Vec::new(),
        rule_places: Vec::new(),
        mixed_scales_allowed,
    };
    b.m.doc = ast.doc.clone().unwrap_or_default();
    b.declarations(&ast);
    b.body(&ast);
    let written_out = b.written.out(ast);
    let model = b.m;
    let diag = b.diag;
    Compiled {
        model,
        diagnostics: diag,
        written_out: Some(written_out),
        rule_units: b.rule_units,
        places: b.places,
        rule_places: b.rule_places,
        name_units: b.scope.into_iter().map(|(n, b)| (n, b.unit)).collect(),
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
    /// The place in the text that is being lowered, and the one of each instruction.
    here: Span,
    places: Vec<Span>,
    /// The rule that is being lowered.
    line: Span,
    in_loop: bool,
    /// A loop or a flow follows, so a state does not have its last value yet.
    states_will_change: bool,
    /// What the units came to.
    written: written::Written,
    rule_units: Vec<Unit>,
    rule_places: Vec<Span>,
    /// Names whose declaration was refused.
    refused: HashSet<String>,
    /// Every name that some formula reads, so that the solution of an equation is only worked out where it is used.
    read_names: HashSet<String>,
    /// The unknowns of equations that are said to have another number of solutions than one.
    several: HashMap<String, u32>,
    /// Report two scales of one dimension as a warning, as it was before #266.
    mixed_scales_allowed: bool,
}

/// Compile a `.ap` source in one call: lex, parse, lower, verify.
pub fn compile(path: &str, text: &str) -> Compiled {
    compile_with(path, text, false)
}

/// Compile an entry of the corpus, where `km + m` is only warned about: for one entry that mistake is the
/// subject, and its measurements are published.
pub fn compile_as_before(path: &str, text: &str) -> Compiled {
    compile_with(path, text, true)
}

fn compile_with(path: &str, text: &str, mixed_scales_allowed: bool) -> Compiled {
    let src = crate::span::Source::new(path, text);
    let mut diag = Diagnostics::new();
    let Some(tokens) = crate::lexer::lex(&src, &mut diag) else {
        return Compiled::refused(diag);
    };
    let Some(ast) = crate::parser::parse(&tokens, &mut diag) else {
        return Compiled::refused(diag);
    };
    let name = ast.name_span;
    let mut out = lower_with(ast, mixed_scales_allowed);
    diag.items.append(&mut out.diagnostics.items);
    // What the verifier finds in a model that was refused already is a consequence.
    if !diag.has_errors() {
        let report = verify(&out.model);
        let place = |at: Option<aporia_ir::Id>| {
            let known = at.and_then(|i| out.places.get(i as usize).copied());
            known.unwrap_or(name)
        };
        for e in report.errors {
            diag.push(Diagnostic::error(e.message, place(e.at)));
        }
        for w in report.warnings {
            diag.push(Diagnostic::warning(w.message, place(w.at)));
        }
    }
    out.diagnostics = diag;
    out
}

#[cfg(test)]
mod tests;
