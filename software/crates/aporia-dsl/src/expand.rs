//! What an author may write and nothing behind this pass has to know: constants, functions, sums,
//! products, and the number of a step.
//!
//! All of it is written out here, in the syntax tree, before the model gets a meaning. So the interpreter,
//! the prover, the second checker and the statement in Lean read a model that was written the long way, and
//! none of them can understand a function differently from the others.

use crate::ast::ShapeSyntax;
use crate::ast::{AdvanceStmt, DomainSyntax, RelationSyntax, RequireKind, StateDecl};
use crate::ast::{AstModel, BinOp, Expr, FlowLine, FnDecl, LetDecl, LitValue, LoopStmt, Member};
use crate::builtins;
use crate::span::{Diagnostic, Diagnostics, Span};
use std::collections::{HashMap, HashSet};

/// The most terms of a `sum` or `product`.
pub const MAX_TERMS: i64 = 1_000;
/// The most pieces all functions and sums of a model may be written out to.
pub const MAX_WRITTEN: usize = 200_000;

/// Write out what `ast` uses of this. Findings go to `out`.
pub(crate) fn expand(ast: &mut AstModel, out: &mut Diagnostics) {
    let others = std::mem::take(&mut ast.others);
    let mut models: HashMap<&str, &AstModel> = HashMap::new();
    for other in &others {
        if models.insert(&other.name, other).is_some() || other.name == ast.name {
            let message = format!("there are two models called `{}`", other.name);
            out.error(message, other.name_span);
        }
    }
    let using = vec![ast.name.clone()];
    let mut pass = Pass::new(&models, using, out);
    for (name, span) in dotted(&ast.members) {
        let message = format!("`{name}` cannot be the name of something here");
        pass.out.push(
            Diagnostic::error(message, span)
                .with_help("a dot stands between a model that is used and a name of its own"),
        );
    }
    pass.taken.extend(names_of(&ast.members));
    counters_of(&ast.members, &mut pass.counters);
    pass.counters.retain(|name| !pass.taken.contains(name));
    let mut members = Vec::with_capacity(ast.members.len());
    for member in std::mem::take(&mut ast.members) {
        match member {
            Member::Const(d) => pass.constant(d),
            Member::Fn(d) => pass.function(d),
            Member::Use(u) => pass.borrow(&u),
            mut other => {
                pass.member(&mut other, &mut members, false);
                members.push(other);
            }
        }
    }
    // Vectors, matrices and complex numbers, once the sums that count through them are written out.
    if crate::shapes::used(&members) {
        crate::shapes::write_out(&mut pass, &mut members);
    }
    ast.members = members;
}

pub(crate) struct Pass<'a> {
    /// The other models of the text, and the names of the ones that are being read, from the outside in.
    pub(crate) models: &'a HashMap<&'a str, &'a AstModel>,
    pub(crate) using: Vec<String>,
    /// For each model that is used, what it has that cannot be used, because it is not made of its inputs alone.
    pub(crate) withheld: HashMap<String, Vec<String>>,
    pub(crate) constants: HashMap<String, Expr>,
    pub(crate) functions: HashMap<String, FnDecl>,
    /// Every name of the model, so that the number of a step does not take one.
    pub(crate) taken: HashSet<String>,
    /// The names that count the rounds of a loop and mean nothing outside it.
    counters: HashSet<String>,
    /// The ones of the loops around the current line.
    counting: Vec<String>,
    /// The functions that are being written out, from the outside in.
    pub(crate) open: Vec<String>,
    ids: u32,
    written: usize,
    /// [`MAX_WRITTEN`] was passed, and it was said.
    full: bool,
    pub(crate) out: &'a mut Diagnostics,
}

/// The names that the lines of a model declare.
fn names_of(members: &[Member]) -> Vec<String> {
    let mut out = Vec::new();
    for member in members {
        match member {
            Member::Input(d) => out.push(d.name.clone()),
            Member::State(d) => out.push(d.name.clone()),
            Member::Output(d) => out.push(d.name.clone()),
            Member::Let(d) => out.push(d.name.clone()),
            Member::Loop(l) => out.extend(names_of(&l.body)),
            _ => {}
        }
    }
    out
}

fn counters_of(members: &[Member], into: &mut HashSet<String>) {
    for member in members {
        if let Member::Loop(l) = member {
            into.extend(l.index.iter().map(|i| i.name.clone()));
            counters_of(&l.body, into);
        }
    }
}

impl<'a> Pass<'a> {
    pub(crate) fn new(
        models: &'a HashMap<&'a str, &'a AstModel>,
        using: Vec<String>,
        out: &'a mut Diagnostics,
    ) -> Self {
        Self {
            models,
            using,
            withheld: HashMap::new(),
            constants: HashMap::new(),
            functions: HashMap::new(),
            taken: HashSet::new(),
            counters: HashSet::new(),
            counting: Vec::new(),
            open: Vec::new(),
            ids: 1 << 24,
            written: 0,
            full: false,
            out,
        }
    }

    fn new_name(&mut self, name: &str, span: Span) -> bool {
        let twice = self.constants.contains_key(name)
            || self.functions.contains_key(name)
            || self.taken.contains(name);
        if twice {
            self.out.error(format!("`{name}` is defined twice"), span);
        }
        !twice
    }

    pub(crate) fn constant(&mut self, mut d: LetDecl) {
        if !self.new_name(&d.name, d.span) {
            return;
        }
        self.expr(&mut d.value);
        if let Some(name) = first_unknown(&d.value, &HashSet::new()) {
            self.out.push(
                Diagnostic::error(
                    format!("`{}` is a constant, and `{}` is not one", d.name, name.0),
                    name.1,
                )
                .with_help("a constant is made of numbers and of constants above it; for a value of the model write `let`"),
            );
        }
        let value = match (d.unit, d.value) {
            (None, value) => value,
            // `const g : m/s^2 = 9.81` is the number with its unit.
            (Some(unit), value) => in_unit(
                value,
                Some(unit),
                format!("the value of `{}`", d.name),
                self.id(),
            ),
        };
        self.constants.insert(d.name, value);
    }

    pub(crate) fn function(&mut self, d: FnDecl) {
        if builtins::lookup(&d.name).is_some() {
            let message = format!("`{}` is a function of the language already", d.name);
            self.out.error(message, d.span);
            return;
        }
        if !self.new_name(&d.name, d.span) {
            return;
        }
        let mut known: HashSet<String> = HashSet::new();
        for p in &d.params {
            if !known.insert(p.name.clone()) {
                let message = format!("`{}` has two arguments called `{}`", d.name, p.name);
                self.out.error(message, p.span);
            }
        }
        known.extend(self.constants.keys().cloned());
        if let Some((name, span)) = first_unknown(&d.value, &known) {
            self.out.push(
                Diagnostic::error(
                    format!("the function `{}` does not know `{name}`", d.name),
                    span,
                )
                .with_help(
                    "a function sees its arguments and the constants above it; give the value to it \
                     as an argument",
                ),
            );
        }
        self.functions.insert(d.name.clone(), d);
    }

    /// Write out one line. `before` takes the lines that have to come in front of it.
    fn member(&mut self, member: &mut Member, before: &mut Vec<Member>, inside: bool) {
        match member {
            Member::Input(d) => match &mut d.domain {
                DomainSyntax::Interval { lo, hi, .. } => self.each([lo, hi]),
                DomainSyntax::Choices(all) => {
                    for e in all {
                        self.expr(e);
                    }
                }
            },
            Member::State(d) => self.expr(&mut d.init),
            Member::Output(_) | Member::Const(_) | Member::Fn(_) | Member::Use(_) => {}
            Member::Let(d) => self.expr(&mut d.value),
            Member::Advance(s) => {
                if self.counters.contains(&s.name) {
                    let message = format!("`{}` is counted by its loop and not advanced", s.name);
                    self.out.error(message, s.name_span);
                }
                self.expr(&mut s.value);
            }
            Member::Loop(l) => self.repeated(l, before, inside),
            Member::Watch(w) => self.expr(&mut w.value),
            Member::Require(r) => match &mut r.kind {
                RequireKind::Predicate { value, tolerance } => {
                    self.expr(value);
                    if let Some(e) = tolerance {
                        self.expr(e);
                    }
                }
                RequireKind::InRange { value, lo, hi, .. } => self.each([value, lo, hi]),
            },
            Member::Solve(s) => self.each([&mut s.lo, &mut s.hi, &mut s.lhs, &mut s.rhs]),
            Member::Flow(f) => {
                self.expr(&mut f.duration);
                for line in &mut f.body {
                    match line {
                        FlowLine::Let(d) => self.expr(&mut d.value),
                        FlowLine::Rate { value, .. } => self.expr(value),
                    }
                }
            }
            Member::Check(c) => match &mut c.relation {
                RelationSyntax::ScalesAs { power: e, .. }
                | RelationSyntax::Lipschitz { bound: e, .. }
                | RelationSyntax::Conserved {
                    tolerance: Some(e), ..
                } => self.expr(e),
                RelationSyntax::Conserved { .. }
                | RelationSyntax::Monotone { .. }
                | RelationSyntax::Symmetric { .. } => {}
            },
        }
    }

    /// `loop k in a..b { ... }` is a loop with a whole state `k` that the last line moves on.
    fn repeated(&mut self, l: &mut LoopStmt, before: &mut Vec<Member>, inside: bool) {
        self.expr(&mut l.trip);
        let index = l.index.take();
        let mut step = None;
        if let Some(mut index) = index {
            self.expr(&mut index.from);
            let span = index.span;
            let mut name = index.name.clone();
            // Two loops may both count with `k`, and a quantity of the model may be called that.
            let mut n = 2;
            while !self.taken.insert(name.clone()) {
                name = format!("{}_{n}", index.name);
                n += 1;
            }
            let own = || Expr::Ident {
                name: name.clone(),
                span,
            };
            for m in &mut l.body {
                rename(m, &index.name, &own());
            }
            let first = take(&mut index.from);
            before.push(Member::State(StateDecl {
                name: name.clone(),
                span,
                unit: None,
                shape: None,
                init: first.clone(),
                hidden: true,
            }));
            if inside {
                // The loop runs again, and so it counts again.
                before.push(advance(&name, span, first.clone()));
            }
            // From a to b with both ends: b - a + 1 rounds.
            l.trip = rounds(take(&mut l.trip), first, span);
            self.counting.push(name.clone());
            step = Some(advance(&name, span, sum_of(own(), whole(1, span), span)));
        }
        let mut body = Vec::with_capacity(l.body.len());
        for mut m in std::mem::take(&mut l.body) {
            let mut declared = Vec::new();
            self.member(&mut m, &mut declared, true);
            // A state is declared for the whole model, also the one that counts an inner loop.
            for d in declared {
                if matches!(d, Member::State(_)) {
                    before.push(d);
                } else {
                    body.push(d);
                }
            }
            body.push(m);
        }
        if step.is_some() {
            self.counting.pop();
        }
        body.extend(step);
        l.body = body;
    }

    fn each<const N: usize>(&mut self, all: [&mut Expr; N]) {
        for e in all {
            self.expr(e);
        }
    }

    pub(crate) fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    pub(crate) fn expr(&mut self, e: &mut Expr) {
        // Down the left edge in a loop: a chain is as deep as it is long.
        let mut at = e;
        loop {
            match at {
                Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                    self.expr(rhs);
                    at = lhs;
                }
                Expr::Unary { expr, .. }
                | Expr::Convert { expr, .. }
                | Expr::In { expr, .. }
                | Expr::Inlined { expr, .. }
                | Expr::Shaped { expr, .. } => at = expr,
                Expr::Lit { .. } | Expr::Quantity { .. } => return,
                Expr::Ident { name, span } => {
                    if let Some(value) = self.constants.get(name).cloned() {
                        *at = self.copied(value);
                    } else if name.contains('.') {
                        let (name, span) = (name.clone(), *span);
                        self.not_borrowed(&name, span);
                        *at = whole(0, span);
                    } else if self.counters.contains(name) && !self.counting.contains(name) {
                        let message = format!(
                            "`{name}` counts the rounds of a loop, and is only known there"
                        );
                        self.out.push(Diagnostic::error(message, *span).with_help(
                            "keep what you need in a state, with `advance` inside the loop",
                        ));
                    }
                    return;
                }
                Expr::Call { func, args, .. } => {
                    for a in args.iter_mut() {
                        self.expr(a);
                    }
                    if self.functions.contains_key(func) {
                        self.called(at);
                    } else if func.contains('.') {
                        let (name, span) = (func.clone(), at.span());
                        self.not_borrowed(&name, span);
                        *at = whole(0, span);
                    }
                    return;
                }
                Expr::Series { .. } => {
                    self.series(at);
                    return;
                }
                Expr::Array { items, .. } => {
                    for a in items {
                        self.expr(a);
                    }
                    return;
                }
                Expr::Index { base, indices, .. } => {
                    for a in indices {
                        self.expr(a);
                    }
                    at = base;
                }
                Expr::If {
                    condition,
                    then,
                    other,
                    ..
                } => {
                    self.expr(condition);
                    self.expr(then);
                    at = other;
                }
            }
        }
    }

    /// A copy whose numbers with a unit are numbers of their own.
    pub(crate) fn copied(&mut self, mut e: Expr) -> Expr {
        self.renumber(&mut e);
        e
    }

    fn renumber(&mut self, e: &mut Expr) {
        let mut at = e;
        loop {
            self.written += 1;
            match at {
                Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                    self.renumber(rhs);
                    at = lhs;
                }
                Expr::Convert { id, expr, .. } => {
                    self.ids += 1;
                    *id = self.ids;
                    at = expr;
                }
                Expr::Quantity { id, .. } => {
                    self.ids += 1;
                    *id = self.ids;
                    return;
                }
                Expr::Unary { expr, .. }
                | Expr::In { expr, .. }
                | Expr::Inlined { expr, .. }
                | Expr::Shaped { expr, .. } => {
                    at = expr;
                }
                Expr::Call { args, .. } => {
                    for a in args {
                        self.renumber(a);
                    }
                    return;
                }
                Expr::Series { body, .. } => at = body,
                Expr::Array { items, .. } => {
                    for a in items {
                        self.renumber(a);
                    }
                    return;
                }
                Expr::Index { base, indices, .. } => {
                    for a in indices {
                        self.renumber(a);
                    }
                    at = base;
                }
                Expr::If {
                    condition,
                    then,
                    other,
                    ..
                } => {
                    self.renumber(condition);
                    self.renumber(then);
                    at = other;
                }
                Expr::Lit { .. } | Expr::Ident { .. } => return,
            }
        }
    }

    /// Too much would be written out. Said once.
    pub(crate) fn too_long(&mut self, span: Span) -> bool {
        if self.written <= MAX_WRITTEN {
            return false;
        }
        if !self.full {
            self.full = true;
            self.out.push(
                Diagnostic::error(
                    format!(
                        "written out, the functions and sums have more than {MAX_WRITTEN} parts"
                    ),
                    span,
                )
                .with_help("give a partial result a name with `let`, or use a `loop`"),
            );
        }
        true
    }

    /// Put the body of a function in the place of its call.
    fn called(&mut self, at: &mut Expr) {
        let Expr::Call {
            func, args, span, ..
        } = at
        else {
            return;
        };
        let (name, span) = (func.clone(), *span);
        if self.open.contains(&name) {
            let message = format!("`{name}` calls itself, which a function here cannot do");
            self.out.push(
                Diagnostic::error(message, span).with_help("repeat with `loop`, or with `sum`"),
            );
            return;
        }
        let Some(f) = self.functions.get(&name).cloned() else {
            return;
        };
        if f.params.len() != args.len() || self.too_long(span) {
            if f.params.len() != args.len() {
                let message = format!(
                    "`{name}` takes {} argument{}, found {}",
                    f.params.len(),
                    if f.params.len() == 1 { "" } else { "s" },
                    args.len()
                );
                self.out.error(message, span);
            }
            return;
        }
        let mut given = HashMap::new();
        for (p, value) in f.params.iter().zip(args.iter_mut()) {
            let what = format!(
                "the argument `{}` of `{name}`",
                p.name.trim_end_matches('\'')
            );
            let id = self.id();
            let value = shaped(take(value), p.shape.as_ref(), &what);
            given.insert(p.name.clone(), in_unit(value, p.unit.clone(), what, id));
        }
        // The arguments first: one of them may have the name of a constant, and then it is the argument.
        let mut body = self.copied(f.value.clone());
        self.put_in(&mut body, &given);
        self.open.push(name.clone());
        self.expr(&mut body);
        self.open.pop();
        let what = format!("the value of `{name}`");
        let body = shaped(body, f.shape.as_ref(), &what);
        let body = in_unit(body, f.unit.clone(), what, self.id());
        *at = Expr::Inlined {
            expr: Box::new(body),
            name,
            span,
        };
    }

    /// Put values in the place of names.
    fn put_in(&mut self, e: &mut Expr, given: &HashMap<String, Expr>) {
        let mut at = e;
        loop {
            match at {
                Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                    self.put_in(rhs, given);
                    at = lhs;
                }
                Expr::Unary { expr, .. }
                | Expr::Convert { expr, .. }
                | Expr::In { expr, .. }
                | Expr::Inlined { expr, .. }
                | Expr::Shaped { expr, .. } => at = expr,
                Expr::Call { args, .. } => {
                    for a in args {
                        self.put_in(a, given);
                    }
                    return;
                }
                Expr::Ident { name, .. } => {
                    if let Some(value) = given.get(name)
                        && !self.too_long(value.span())
                    {
                        *at = self.copied(value.clone());
                    }
                    return;
                }
                Expr::Series { from, to, body, .. } => {
                    self.put_in(from, given);
                    self.put_in(to, given);
                    at = body;
                }
                Expr::Array { items, .. } => {
                    for a in items {
                        self.put_in(a, given);
                    }
                    return;
                }
                Expr::Index { base, indices, .. } => {
                    for a in indices {
                        self.put_in(a, given);
                    }
                    at = base;
                }
                Expr::If {
                    condition,
                    then,
                    other,
                    ..
                } => {
                    self.put_in(condition, given);
                    self.put_in(then, given);
                    at = other;
                }
                Expr::Lit { .. } | Expr::Quantity { .. } => return,
            }
        }
    }

    /// `sum(k in 1..4 : f)` as `f + f + f + f` with the numbers in the place of `k`.
    fn series(&mut self, at: &mut Expr) {
        let Expr::Series {
            product,
            index,
            from,
            to,
            body,
            span,
        } = at
        else {
            return;
        };
        let span = *span;
        self.expr(from);
        self.expr(to);
        let (Some(a), Some(b)) = (whole_number(from), whole_number(to)) else {
            self.out.push(
                Diagnostic::error(
                    "the ends of a sum are whole numbers that are known here",
                    span,
                )
                .with_help("for a number of terms that depends on an input use `loop k in 1..n`"),
            );
            return;
        };
        if b - a >= MAX_TERMS {
            let message = format!("a sum is written out, and has at most {MAX_TERMS} terms");
            self.out
                .push(Diagnostic::error(message, span).with_help("use `loop k in 1..n`"));
            return;
        }
        let op = if *product { BinOp::Mul } else { BinOp::Add };
        let index = index.clone();
        let body = take(body);
        // Nothing added up is 0, and nothing multiplied is 1.
        let mut out: Option<Expr> = None;
        for k in a..=b {
            if self.too_long(span) {
                break;
            }
            let given = HashMap::from([(index.clone(), signed(k, span))]);
            let mut term = self.copied(body.clone());
            self.put_in(&mut term, &given);
            self.expr(&mut term);
            out = Some(match out {
                None => term,
                Some(sum) => Expr::Binary {
                    op,
                    lhs: Box::new(sum),
                    rhs: Box::new(term),
                    span,
                },
            });
        }
        *at = out.unwrap_or_else(|| whole(i64::from(op == BinOp::Mul), span));
    }
}

/// `value` as an argument or a result with a declared unit.
///
/// A plain number is one in that unit, and gets `id` for it.
pub(crate) fn in_unit(value: Expr, unit: Option<Expr>, what: String, id: u32) -> Expr {
    let span = value.span();
    if let Expr::Lit {
        value: LitValue::Number { value: v, .. },
        ..
    } = &value
        && let Some(unit) = unit
    {
        return Expr::Quantity {
            id,
            value: *v,
            unit: Box::new(unit),
            span,
        };
    }
    match unit {
        None => value,
        Some(unit) => Expr::In {
            expr: Box::new(value),
            unit: Box::new(unit),
            what,
            span,
        },
    }
}

/// `value` as an argument or a result with a declared shape, which [`crate::shapes`] checks.
fn shaped(value: Expr, shape: Option<&ShapeSyntax>, what: &str) -> Expr {
    let Some(shape) = shape else {
        return value;
    };
    let span = value.span();
    Expr::Shaped {
        expr: Box::new(value),
        shape: Box::new(shape.clone()),
        what: what.to_string(),
        span,
    }
}

/// Take an expression out of the tree. What stays is thrown away.
fn take(e: &mut Expr) -> Expr {
    let span = e.span();
    std::mem::replace(e, whole(0, span))
}

fn whole(value: i64, span: Span) -> Expr {
    Expr::Lit {
        value: LitValue::Number {
            value: value as f64,
            int: true,
        },
        span,
    }
}

fn signed(value: i64, span: Span) -> Expr {
    if value >= 0 {
        return whole(value, span);
    }
    Expr::Unary {
        op: crate::ast::UnOp::Neg,
        expr: Box::new(whole(-value, span)),
        span,
    }
}

fn sum_of(lhs: Expr, rhs: Expr, span: Span) -> Expr {
    Expr::Binary {
        op: BinOp::Add,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
        span,
    }
}

fn advance(name: &str, span: Span, value: Expr) -> Member {
    Member::Advance(AdvanceStmt {
        name: name.to_string(),
        name_span: span,
        value,
        span,
    })
}

/// How many whole numbers there are from `first` to `last`, as short as it can be said.
fn rounds(last: Expr, first: Expr, span: Span) -> Expr {
    match (whole_number(&first), whole_number(&last)) {
        (Some(a), Some(b)) => signed((b - a + 1).max(0), span),
        (Some(1), None) => last,
        (Some(0), None) => sum_of(last, whole(1, span), span),
        _ => {
            let less = Expr::Binary {
                op: BinOp::Sub,
                lhs: Box::new(last),
                rhs: Box::new(first),
                span,
            };
            sum_of(less, whole(1, span), span)
        }
    }
}

/// The whole number that an expression of whole numbers comes to.
pub(crate) fn whole_number(e: &Expr) -> Option<i64> {
    let small = |v: i64| (v.abs() < 1 << 52).then_some(v);
    match e {
        Expr::Lit {
            value: LitValue::Number { value, int: true },
            ..
        } => small(*value as i64),
        Expr::Unary {
            op: crate::ast::UnOp::Neg,
            expr,
            ..
        } => Some(-whole_number(expr)?),
        Expr::Binary { op, lhs, rhs, .. } => {
            let (a, b) = (whole_number(lhs)?, whole_number(rhs)?);
            small(match op {
                BinOp::Add => a.checked_add(b)?,
                BinOp::Sub => a.checked_sub(b)?,
                BinOp::Mul => a.checked_mul(b)?,
                BinOp::Pow => a.checked_pow(u32::try_from(b).ok()?)?,
                _ => return None,
            })
        }
        _ => None,
    }
}

/// The first name in a formula that is neither known nor a constant of the language.
fn first_unknown(e: &Expr, known: &HashSet<String>) -> Option<(String, Span)> {
    let mut at = e;
    loop {
        match at {
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                if let Some(found) = first_unknown(rhs, known) {
                    return Some(found);
                }
                at = lhs;
            }
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. }
            | Expr::Shaped { expr, .. } => at = expr,
            Expr::Call { args, .. } => return args.iter().find_map(|a| first_unknown(a, known)),
            Expr::Series {
                index,
                from,
                to,
                body,
                ..
            } => {
                let ends = [from, to].into_iter().find_map(|e| first_unknown(e, known));
                let mut inside = known.clone();
                inside.insert(index.clone());
                return ends.or_else(|| first_unknown(body, &inside));
            }
            Expr::Array { items, .. } => {
                return items.iter().find_map(|a| first_unknown(a, known));
            }
            Expr::Index { base, indices, .. } => {
                if let Some(found) = indices.iter().find_map(|a| first_unknown(a, known)) {
                    return Some(found);
                }
                at = base;
            }
            Expr::Ident { name, span } => {
                let fine = known.contains(name)
                    || builtins::named_constant(name).is_some()
                    || builtins::physical_constant(name).is_some();
                return (!fine).then(|| (name.clone(), *span));
            }
            Expr::If {
                condition,
                then,
                other,
                ..
            } => {
                let found = [condition, then]
                    .into_iter()
                    .find_map(|e| first_unknown(e, known));
                if found.is_some() {
                    return found;
                }
                at = other;
            }
            Expr::Lit { .. } | Expr::Quantity { .. } => return None,
        }
    }
}

/// Declared names with a dot in them.
fn dotted(members: &[Member]) -> Vec<(String, Span)> {
    let mut out = Vec::new();
    for member in members {
        let name = match member {
            Member::Input(d) => &d.name,
            Member::State(d) => &d.name,
            Member::Output(d) => &d.name,
            Member::Let(d) | Member::Const(d) => &d.name,
            Member::Fn(d) => &d.name,
            Member::Loop(l) => {
                out.extend(dotted(&l.body));
                continue;
            }
            _ => continue,
        };
        if name.contains('.') {
            out.push((name.clone(), member.span()));
        }
    }
    out
}

/// Put the name of a loop's number into the lines of its body.
fn rename(member: &mut Member, from: &str, to: &Expr) {
    let expr = |e: &mut Expr| rename_in(e, from, to);
    match member {
        Member::Let(d) => expr(&mut d.value),
        Member::Advance(s) => expr(&mut s.value),
        Member::Watch(w) => expr(&mut w.value),
        Member::Require(r) => match &mut r.kind {
            RequireKind::Predicate { value, .. } | RequireKind::InRange { value, .. } => {
                expr(value);
            }
        },
        Member::Loop(l) => {
            expr(&mut l.trip);
            if let Some(index) = &mut l.index {
                expr(&mut index.from);
                if index.name == from {
                    return;
                }
            }
            for m in &mut l.body {
                rename(m, from, to);
            }
        }
        _ => {}
    }
}

/// Put `to` in the place of a name.
pub fn rename_in(e: &mut Expr, from: &str, to: &Expr) {
    let mut at = e;
    loop {
        match at {
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                rename_in(rhs, from, to);
                at = lhs;
            }
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. }
            | Expr::Shaped { expr, .. } => at = expr,
            Expr::Call { args, .. } => {
                for a in args {
                    rename_in(a, from, to);
                }
                return;
            }
            Expr::Series {
                index,
                from: a,
                to: b,
                body,
                ..
            } => {
                rename_in(a, from, to);
                rename_in(b, from, to);
                if index == from {
                    return;
                }
                at = body;
            }
            Expr::Array { items, .. } => {
                for a in items {
                    rename_in(a, from, to);
                }
                return;
            }
            Expr::Index { base, indices, .. } => {
                for a in indices {
                    rename_in(a, from, to);
                }
                at = base;
            }
            Expr::Ident { name, span } => {
                if name == from {
                    *at = match to {
                        // A name stays where it was written.
                        Expr::Ident { name, .. } => Expr::Ident {
                            name: name.clone(),
                            span: *span,
                        },
                        other => other.clone(),
                    };
                }
                return;
            }
            Expr::If {
                condition,
                then,
                other,
                ..
            } => {
                rename_in(condition, from, to);
                rename_in(then, from, to);
                at = other;
            }
            Expr::Lit { .. } | Expr::Quantity { .. } => return,
        }
    }
}
