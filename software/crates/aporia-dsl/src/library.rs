//! `use`: what another model defines, in this one.
//!
//! A model is a function from its inputs to its `let` lines. So `use beam` gives `beam.area(width, height)`, with the
//! inputs of `beam` in their order as the arguments, and its constants and functions as `beam.density` and
//! `beam.stiffness(...)`. All of it is written out like a function of one's own, and nothing behind this pass
//! knows that there was another model.
//!
//! What a line needs of a state or a loop is not a function of the inputs that could be written out, and is not
//! offered. Nor is anything proven of the other model carried over: its rules are about its ranges.

use crate::ast::{Expr, FnDecl, FnParam, Member, UseStmt};
use crate::builtins;
use crate::expand::{Pass, in_unit, rename_in};
use crate::span::{Diagnostic, Diagnostics, Source, Span};
use std::collections::HashSet;

/// What a text says it uses, and which models are in it.
#[derive(Debug, Default)]
pub struct Wanted {
    pub uses: Vec<UseStmt>,
    pub models: Vec<String>,
}

/// Read a text for its `use` lines.
///
/// # Errors
/// What keeps it from being read, shown with its place under `path`.
pub fn wanted(path: &str, text: &str) -> Result<Wanted, String> {
    let source = Source::new(path, text);
    let mut diag = Diagnostics::new();
    let tokens = crate::lexer::lex(&source, &mut diag);
    let ast = tokens.and_then(|tokens| crate::parser::parse(&tokens, &mut diag));
    let Some(ast) = ast.filter(|_| !diag.has_errors()) else {
        return Err(diag.render_all(&source));
    };
    let mut out = Wanted::default();
    for model in std::iter::once(&ast).chain(&ast.others) {
        out.models.push(model.name.clone());
        for member in &model.members {
            if let Member::Use(u) = member {
                out.uses.push(u.clone());
            }
        }
    }
    Ok(out)
}

/// What another model has to offer.
#[derive(Default)]
struct Offered {
    constants: Vec<(String, Expr)>,
    functions: Vec<FnDecl>,
    withheld: Vec<String>,
}

impl Pass<'_> {
    pub(crate) fn borrow(&mut self, stmt: &UseStmt) {
        let UseStmt { name, span, .. } = stmt;
        if self.using.contains(name) {
            let message = format!("`{name}` would use itself");
            self.out.error(message, *span);
            return;
        }
        if self.withheld.contains_key(name) {
            self.out.error(format!("`{name}` is used twice"), *span);
            return;
        }
        let Some(model) = self.models.get(name.as_str()).copied() else {
            self.out.push(
                Diagnostic::error(format!("there is no model `{name}` to use"), *span).with_help(
                    "a law of the catalogue goes by its name, `use heron_formula`, and a file beside this one \
                     by its path, `use \"beam.ap\"`",
                ),
            );
            self.withheld.insert(name.clone(), Vec::new());
            return;
        };
        let mut using = self.using.clone();
        using.push(name.clone());
        let offered = Pass::new(self.models, using, self.out).offer(&model.members);
        // A name of nature in a formula there must not become a quantity of this model.
        let mut meant = HashSet::new();
        for e in (offered.constants.iter().map(|c| &c.1))
            .chain(offered.functions.iter().map(|f| &f.value))
        {
            names(e, &mut meant);
        }
        let mut both: Vec<&String> = meant
            .iter()
            .filter(|n| self.taken.contains(*n) || self.constants.contains_key(*n))
            .collect();
        both.sort();
        if let Some(both) = both.first() {
            let message = format!(
                "`{both}` is a constant of nature or of mathematics in `{name}`, and something else here"
            );
            self.out.push(
                Diagnostic::error(message, *span).with_help("give the one here another name"),
            );
        }
        for (own, value) in offered.constants {
            self.constants.insert(format!("{name}.{own}"), value);
        }
        for f in offered.functions {
            let full = format!("{name}.{}", f.name);
            self.functions
                .insert(full.clone(), FnDecl { name: full, ..f });
        }
        self.withheld.insert(name.clone(), offered.withheld);
    }

    /// Read the lines of another model for what can be used of them.
    fn offer(mut self, members: &[Member]) -> Offered {
        let mut out = Offered::default();
        let mut inputs = Vec::new();
        for member in members {
            if let Member::Input(d) = member {
                self.taken.insert(d.name.clone());
                inputs.push(FnParam {
                    name: d.name.clone(),
                    span: d.span,
                    unit: d.unit.clone(),
                    shape: d.shape.clone(),
                });
            }
        }
        let known: HashSet<String> = inputs.iter().map(|p| p.name.clone()).collect();
        let mut lets: Vec<FnDecl> = Vec::new();
        for member in members {
            match member.clone() {
                Member::Use(u) => self.borrow(&u),
                Member::Const(d) => self.constant(d),
                Member::Fn(d) => self.function(d),
                Member::Let(mut d) => {
                    self.expr(&mut d.value);
                    for before in lets.iter().rev() {
                        let what = format!("`{}`", before.name);
                        let id = self.id();
                        let value = in_unit(before.value.clone(), before.unit.clone(), what, id);
                        rename_in(&mut d.value, &before.name, &value);
                    }
                    if only_of(&d.value, &known) {
                        lets.push(FnDecl {
                            name: d.name,
                            span: d.span,
                            params: inputs.clone(),
                            unit: d.unit,
                            shape: d.shape,
                            value: d.value,
                        });
                    } else {
                        out.withheld.push(d.name);
                    }
                }
                Member::State(d) => out.withheld.push(d.name),
                _ => {}
            }
        }
        let own: Vec<FnDecl> = self
            .functions
            .values()
            .filter(|f| !f.name.contains('.'))
            .cloned()
            .collect();
        for mut f in own {
            // What the formula calls and which constants it has is settled here, and not where it is used.
            put_aside(&mut f);
            self.open.push(f.name.clone());
            self.expr(&mut f.value);
            self.open.pop();
            out.functions.push(f);
        }
        for mut f in lets {
            put_aside(&mut f);
            out.functions.push(f);
        }
        out.constants = std::mem::take(&mut self.constants)
            .into_iter()
            .filter(|(name, _)| !name.contains('.'))
            .collect();
        out
    }

    /// A name with a dot that nothing is known about.
    pub(crate) fn not_borrowed(&mut self, name: &str, span: Span) {
        let (model, own) = name.split_once('.').unwrap_or((name, ""));
        if let Some(f) = self.functions.get(name) {
            let all: Vec<&str> = f
                .params
                .iter()
                .map(|p| p.name.trim_end_matches('\''))
                .collect();
            let message = format!("`{name}` is a function and needs its arguments");
            let help = format!("`{name}({})`", all.join(", "));
            self.out
                .push(Diagnostic::error(message, span).with_help(help));
            return;
        }
        let Some(withheld) = self.withheld.get(model) else {
            self.out.push(
                Diagnostic::error(format!("the model `{model}` is not used here"), span)
                    .with_help(format!("`use {model}` at the beginning")),
            );
            return;
        };
        if withheld.iter().any(|n| n == own) {
            self.out.push(
                Diagnostic::error(
                    format!("`{own}` of `{model}` comes out of a state and cannot be used"),
                    span,
                )
                .with_help("only what is a formula of its inputs can"),
            );
            return;
        }
        let prefix = format!("{model}.");
        let mut all: Vec<&str> = self
            .functions
            .keys()
            .chain(self.constants.keys())
            .filter_map(|n| n.strip_prefix(prefix.as_str()))
            .collect();
        all.sort_unstable();
        let mut found = Diagnostic::error(format!("`{model}` has no `{own}`"), span);
        found.help = (!all.is_empty()).then(|| format!("it has {}", all.join(", ")));
        // When the model was not found, that was said.
        if !all.is_empty() || self.models.contains_key(model) {
            self.out.push(found);
        }
    }
}

/// Give the arguments names that nobody can write, so that a constant with the same name elsewhere is none of them.
fn put_aside(f: &mut FnDecl) {
    for p in &mut f.params {
        let aside = format!("{}'", p.name);
        let to = Expr::Ident {
            name: aside.clone(),
            span: p.span,
        };
        rename_in(&mut f.value, &p.name, &to);
        p.name = aside;
    }
}

fn only_of(e: &Expr, known: &HashSet<String>) -> bool {
    let mut all = HashSet::new();
    names(e, &mut all);
    all.iter().all(|n| {
        known.contains(n)
            || builtins::named_constant(n).is_some()
            || builtins::physical_constant(n).is_some()
    })
}

/// Every name in an expression that stands for a value, but not those that nobody can write.
fn names(e: &Expr, into: &mut HashSet<String>) {
    let mut at = e;
    loop {
        match at {
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                names(rhs, into);
                at = lhs;
            }
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. }
            | Expr::Shaped { expr, .. } => at = expr,
            Expr::Call { args, .. } => {
                for a in args {
                    names(a, into);
                }
                return;
            }
            Expr::Series { from, to, body, .. } => {
                names(from, into);
                names(to, into);
                at = body;
            }
            Expr::If {
                condition,
                then,
                other,
                ..
            } => {
                names(condition, into);
                names(then, into);
                at = other;
            }
            Expr::Array { items, .. } => {
                for a in items {
                    names(a, into);
                }
                return;
            }
            Expr::Index { base, indices, .. } => {
                for a in indices {
                    names(a, into);
                }
                at = base;
            }
            Expr::Ident { name, .. } => {
                if !name.ends_with('\'') {
                    into.insert(name.clone());
                }
                return;
            }
            Expr::Lit { .. } | Expr::Quantity { .. } => return,
        }
    }
}
