//! Vectors, matrices and complex numbers, written out into their entries.
//!
//! `input x : vector 3 in [-1, 1]` is the three inputs `x_1`, `x_2`, `x_3`, and `let y = A * x` is one line for each
//! entry of `y`. So the interpreter, the prover, the second checker and the statement in Lean read numbers only, as
//! they did before, and none of them can take a matrix product to mean something else than the others do.
//!
//! This runs after [`crate::expand`]: constants, functions and sums are written out by then, so what is left of a
//! model is made of names, lists, operations and numbers.

use crate::ast::{
    AdvanceStmt, BinOp, CmpSyntax, Expr, FlowLine, InputDecl, LetDecl, LitValue, Member,
    RelationSyntax, RequireKind, RequireStmt, ShapeSyntax, StateDecl, UnOp, WatchStmt,
};
use crate::expand::{Pass, in_unit};
use crate::span::{Diagnostic, Span};
use std::collections::HashMap;

/// The functions of vectors, matrices and complex numbers, with how many arguments each takes. A function of the
/// model with one of these names is that function.
pub const OPERATIONS: &[(&str, usize)] = &[
    ("dot", 2),
    ("cross", 2),
    ("norm", 1),
    ("transpose", 1),
    ("dagger", 1),
    ("det", 1),
    ("trace", 1),
    ("inverse", 1),
    ("identity", 1),
    ("complex", 2),
    ("re", 1),
    ("im", 1),
    ("conj", 1),
    ("arg", 1),
    ("positive_definite", 1),
    ("positive_semidefinite", 1),
];

/// The longest side of a vector or a matrix.
const LONGEST: i64 = 16;
/// The largest determinant by cofactors, which has as many terms as the factorial of its side.
const LARGEST_DETERMINANT: usize = 5;
const LARGEST_INVERSE: usize = 4;
const HIGHEST_POWER: i64 = 16;

/// The arguments of a function of the language that is about shapes.
#[must_use]
pub fn operation(name: &str) -> Option<usize> {
    OPERATIONS.iter().find(|o| o.0 == name).map(|o| o.1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    One,
    Vector(usize),
    Matrix(usize, usize),
}

impl Kind {
    fn said(self) -> String {
        match self {
            Self::One => "one number".to_string(),
            Self::Vector(n) => format!("a vector of {n}"),
            Self::Matrix(r, c) => format!("a {r} by {c} matrix"),
        }
    }
}

/// A number: its real part, and its imaginary part where it is complex.
struct Number {
    re: Expr,
    im: Option<Expr>,
}

/// Row by row.
struct Value {
    kind: Kind,
    entries: Vec<Number>,
}

impl Value {
    fn one(re: Expr) -> Self {
        Self {
            kind: Kind::One,
            entries: vec![Number { re, im: None }],
        }
    }

    fn complex(&self) -> bool {
        self.entries.iter().any(|e| e.im.is_some())
    }

    fn plain(&self) -> bool {
        self.kind == Kind::One && !self.complex()
    }

    fn said(&self) -> String {
        let shape = self.kind.said();
        match (self.complex(), self.kind) {
            (false, _) => shape,
            (true, Kind::One) => "a complex number".to_string(),
            (true, _) => format!("{shape} of complex numbers"),
        }
    }
}

/// What a name with a shape stands for: its shape, and the names of its entries with which of them are complex.
struct Named {
    kind: Kind,
    entries: Vec<(String, bool)>,
}

struct Shapes<'p, 'a> {
    pass: &'p mut Pass<'a>,
    names: HashMap<String, Named>,
    temporaries: u32,
}

/// Whether anything in these lines is about shapes, so that a model without them is left as it is.
pub(crate) fn used(members: &[Member]) -> bool {
    members.iter().any(|m| match m {
        Member::Input(d) => d.shape.is_some(),
        Member::State(d) => d.shape.is_some() || mentions(&d.init, &HashMap::new()),
        Member::Let(d) => d.shape.is_some() || mentions(&d.value, &HashMap::new()),
        Member::Advance(s) => mentions(&s.value, &HashMap::new()),
        Member::Watch(w) => mentions(&w.value, &HashMap::new()),
        Member::Require(r) => match &r.kind {
            RequireKind::Predicate { value, .. } => mentions(value, &HashMap::new()),
            RequireKind::InRange { value, lo, hi, .. } => [value, lo, hi]
                .into_iter()
                .any(|e| mentions(e, &HashMap::new())),
        },
        Member::Loop(l) => used(&l.body),
        Member::Flow(f) => f.body.iter().any(|line| match line {
            FlowLine::Let(d) => d.shape.is_some() || mentions(&d.value, &HashMap::new()),
            FlowLine::Rate { value, .. } => mentions(value, &HashMap::new()),
        }),
        Member::Solve(s) => [&s.lhs, &s.rhs]
            .into_iter()
            .any(|e| mentions(e, &HashMap::new())),
        _ => false,
    })
}

/// Whether a formula has anything in it that this pass writes out.
fn mentions(e: &Expr, names: &HashMap<String, Named>) -> bool {
    let mut pending = vec![e];
    while let Some(e) = pending.pop() {
        match e {
            Expr::Array { .. } | Expr::Index { .. } | Expr::Shaped { .. } => return true,
            Expr::Ident { name, .. } => {
                if names.contains_key(name) {
                    return true;
                }
            }
            Expr::Call { func, args, .. } => {
                if operation(func).is_some() {
                    return true;
                }
                pending.extend(args);
            }
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. } => pending.push(expr),
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                pending.push(lhs);
                pending.push(rhs);
            }
            Expr::If {
                condition,
                then,
                other,
                ..
            } => pending.extend([&**condition, &**then, &**other]),
            Expr::Series { body, .. } => pending.push(body),
            Expr::Lit { .. } | Expr::Quantity { .. } => {}
        }
    }
    false
}

/// Write out the lines of a model.
pub(crate) fn write_out(pass: &mut Pass<'_>, members: &mut Vec<Member>) {
    let mut shapes = Shapes {
        pass,
        names: HashMap::new(),
        temporaries: 0,
    };
    let read = std::mem::take(members);
    shapes.lines(read, members);
}

impl Shapes<'_, '_> {
    fn error(&mut self, message: impl Into<String>, span: Span) {
        self.pass.out.error(message, span);
    }

    fn advised(&mut self, message: impl Into<String>, span: Span, help: &str) {
        self.pass
            .out
            .push(Diagnostic::error(message, span).with_help(help));
    }

    /// A copy whose numbers with a unit are numbers of their own.
    fn copy(&mut self, e: &Expr) -> Expr {
        self.pass.copied(e.clone())
    }

    fn lines(&mut self, read: Vec<Member>, out: &mut Vec<Member>) {
        for member in read {
            self.line(member, out);
        }
    }

    fn line(&mut self, member: Member, out: &mut Vec<Member>) {
        match member {
            Member::Input(d) => self.input(d, out),
            Member::State(d) => self.state(d, out),
            Member::Let(d) => self.binding(d, &mut |d| out.push(Member::Let(d))),
            Member::Advance(s) => self.advance(&s, out),
            Member::Watch(w) => self.watch(w, out),
            Member::Require(r) => self.require(r, out),
            Member::Loop(mut l) => {
                let body = std::mem::take(&mut l.body);
                self.lines(body, &mut l.body);
                l.trip = self.scalar(&l.trip);
                out.push(Member::Loop(l));
            }
            Member::Flow(mut f) => {
                f.duration = self.scalar(&f.duration);
                let body = std::mem::take(&mut f.body);
                for line in body {
                    match line {
                        FlowLine::Let(d) => self.binding(d, &mut |d| f.body.push(FlowLine::Let(d))),
                        FlowLine::Rate {
                            name,
                            name_span,
                            value,
                        } => {
                            for (name, value) in self.assigned(&name, name_span, &value) {
                                f.body.push(FlowLine::Rate {
                                    name,
                                    name_span,
                                    value,
                                });
                            }
                        }
                    }
                }
                out.push(Member::Flow(f));
            }
            Member::Solve(mut s) => {
                s.lo = self.scalar(&s.lo);
                s.hi = self.scalar(&s.hi);
                s.lhs = self.scalar(&s.lhs);
                s.rhs = self.scalar(&s.rhs);
                out.push(Member::Solve(s));
            }
            Member::Check(c) => {
                let named: Vec<(&String, Span)> = match &c.relation {
                    RelationSyntax::Monotone {
                        out: o,
                        out_span,
                        wrt,
                        wrt_span,
                        ..
                    }
                    | RelationSyntax::ScalesAs {
                        out: o,
                        out_span,
                        wrt,
                        wrt_span,
                        ..
                    }
                    | RelationSyntax::Lipschitz {
                        out: o,
                        out_span,
                        wrt,
                        wrt_span,
                        ..
                    } => vec![(o, *out_span), (wrt, *wrt_span)],
                    RelationSyntax::Symmetric {
                        out: o,
                        out_span,
                        a,
                        b,
                        b_span,
                    } => vec![(o, *out_span), (a, *b_span), (b, *b_span)],
                    RelationSyntax::Conserved {
                        what, what_span, ..
                    } => vec![(what, *what_span)],
                };
                let shaped = named.iter().find(|(n, _)| self.names.contains_key(*n));
                if let Some((name, span)) = shaped {
                    let message = format!("`{name}` is more than one number");
                    let help = format!(
                        "name one of its entries, such as `{}`",
                        self.names[*name].entries[0].0
                    );
                    self.advised(message, *span, &help);
                }
                out.push(Member::Check(c));
            }
            other => out.push(other),
        }
    }

    /// The side lengths of a declared shape.
    fn declared(&mut self, shape: &ShapeSyntax) -> Option<Kind> {
        let mut sides = Vec::new();
        for side in &shape.dims {
            let mut side = side.clone();
            self.pass.expr(&mut side);
            match crate::expand::whole_number(&side) {
                Some(n) if (1..=LONGEST).contains(&n) => sides.push(usize::try_from(n).ok()?),
                _ => {
                    let message =
                        format!("a side is a whole number from 1 to {LONGEST}, known here");
                    self.error(message, side.span());
                    return None;
                }
            }
        }
        Some(match sides[..] {
            [n] => Kind::Vector(n),
            [r, c] => Kind::Matrix(r, c),
            _ => Kind::One,
        })
    }

    /// The names of the entries of `name`, which no other quantity may have.
    fn entry_names(&mut self, name: &str, kind: Kind, complex: bool, span: Span) -> Vec<String> {
        let places: Vec<String> = match kind {
            Kind::One => vec![name.to_string()],
            Kind::Vector(n) => (1..=n).map(|i| format!("{name}_{i}")).collect(),
            Kind::Matrix(r, c) => (1..=r)
                .flat_map(|i| (1..=c).map(move |j| (i, j)))
                .map(|(i, j)| format!("{name}_{i}_{j}"))
                .collect(),
        };
        // A name that is taken is said once. The entry gets another one, so that nothing else is wrong with it.
        let mut said = false;
        places
            .into_iter()
            .map(|mut place| {
                loop {
                    let parts = parts(&place, complex);
                    let taken = parts
                        .iter()
                        .find(|p| *p != name && self.pass.taken.contains(*p));
                    let Some(taken) = taken else {
                        self.pass.taken.extend(parts);
                        return place;
                    };
                    if !said {
                        said = true;
                        let message =
                            format!("`{taken}` is taken, and an entry of `{name}` is called that");
                        self.error(message, span);
                    }
                    place.push('_');
                }
            })
            .collect()
    }

    fn input(&mut self, d: InputDecl, out: &mut Vec<Member>) {
        let Some(shape) = d.shape.clone() else {
            out.push(Member::Input(d));
            return;
        };
        let Some(kind) = self.declared(&shape) else {
            return;
        };
        let places = self.entry_names(&d.name, kind, shape.complex, d.span);
        let side = match kind {
            Kind::Matrix(_, c) => c,
            _ => 1,
        };
        let mut entries = Vec::new();
        for (at, place) in places.iter().enumerate() {
            // Below the diagonal of a symmetric matrix stands what is above it.
            let place = if shape.symmetric && at / side > at % side {
                places[(at % side) * side + at / side].clone()
            } else {
                for name in parts(place, shape.complex) {
                    let mut one = d.clone();
                    one.name = name;
                    one.shape = None;
                    one.unit = d.unit.as_ref().map(|u| self.copy(u));
                    out.push(Member::Input(one));
                }
                place.clone()
            };
            entries.push((place, shape.complex));
        }
        self.names.insert(d.name, Named { kind, entries });
    }

    /// The value for a declaration, which has the declared shape.
    fn fitted(
        &mut self,
        value: &Expr,
        shape: Option<&ShapeSyntax>,
        name: &str,
        broadcast: bool,
    ) -> Option<Value> {
        let mut value_of = self.value(value)?;
        let Some(shape) = shape else {
            return Some(value_of);
        };
        if shape.symmetric {
            self.error("`symmetric` is how an input is declared", shape.span);
            return None;
        }
        let kind = self.declared(shape)?;
        // `state x : vector 3 = 0.0` begins with every entry at nothing.
        if broadcast && value_of.plain() && kind != Kind::One {
            let Kind::Vector(n) = kind else {
                let Kind::Matrix(r, c) = kind else {
                    return None;
                };
                return self.repeated(&value_of, kind, r * c);
            };
            value_of = self.repeated(&value_of, kind, n)?;
        }
        if value_of.kind != kind || value_of.complex() && !shape.complex {
            let message = format!(
                "`{name}` is declared {}, and the value is {}",
                kind.said(),
                value_of.said()
            );
            self.error(message, value.span());
            return None;
        }
        if shape.complex && !value_of.complex() {
            for entry in &mut value_of.entries {
                entry.im = Some(zero(value.span()));
            }
        }
        Some(value_of)
    }

    fn repeated(&mut self, value: &Value, kind: Kind, times: usize) -> Option<Value> {
        let first = &value.entries.first()?.re;
        let entries = (0..times)
            .map(|_| Number {
                re: self.copy(first),
                im: None,
            })
            .collect();
        Some(Value { kind, entries })
    }

    fn binding(&mut self, d: LetDecl, push: &mut dyn FnMut(LetDecl)) {
        if d.shape.is_none() && !mentions(&d.value, &self.names) {
            push(d);
            return;
        }
        let Some(value) = self.fitted(&d.value, d.shape.as_ref(), &d.name, false) else {
            return;
        };
        if value.plain() {
            let mut one = d;
            one.shape = None;
            one.value = value
                .entries
                .into_iter()
                .next()
                .map_or_else(|| zero(one.span), |e| e.re);
            push(one);
            return;
        }
        let complex = value.complex();
        // A name may be given again in another loop, and stands for the same entries.
        let places = match self.names.get(&d.name) {
            Some(known) if known.kind == value.kind => {
                known.entries.iter().map(|e| e.0.clone()).collect()
            }
            _ => self.entry_names(&d.name, value.kind, complex, d.span),
        };
        let kind = value.kind;
        for (place, entry) in places.iter().zip(value.entries) {
            let both = [Some(entry.re), entry.im];
            for (name, value) in parts(place, complex)
                .into_iter()
                .zip(both.into_iter().flatten())
            {
                push(LetDecl {
                    name,
                    span: d.span,
                    unit: d.unit.as_ref().map(|u| self.copy(u)),
                    shape: None,
                    value,
                });
            }
        }
        let entries = places.into_iter().map(|p| (p, complex)).collect();
        self.names.insert(d.name, Named { kind, entries });
    }

    fn state(&mut self, d: StateDecl, out: &mut Vec<Member>) {
        if d.shape.is_none() && !mentions(&d.init, &self.names) {
            out.push(Member::State(d));
            return;
        }
        let Some(value) = self.fitted(&d.init, d.shape.as_ref(), &d.name, true) else {
            return;
        };
        let complex = value.complex();
        let places = self.entry_names(&d.name, value.kind, complex, d.span);
        let kind = value.kind;
        for (place, entry) in places.iter().zip(value.entries) {
            let both = [Some(entry.re), entry.im];
            for (name, init) in parts(place, complex)
                .into_iter()
                .zip(both.into_iter().flatten())
            {
                out.push(Member::State(StateDecl {
                    name,
                    span: d.span,
                    unit: d.unit.as_ref().map(|u| self.copy(u)),
                    shape: None,
                    init,
                    hidden: d.hidden,
                }));
            }
        }
        if kind != Kind::One || complex {
            let entries = places.into_iter().map(|p| (p, complex)).collect();
            self.names.insert(d.name, Named { kind, entries });
        }
    }

    /// What is given to each entry of a state that `name = value` is about.
    fn assigned(&mut self, name: &str, name_span: Span, value: &Expr) -> Vec<(String, Expr)> {
        let Some((kind, targets)) = self.names.get(name).map(|n| (n.kind, n.entries.clone()))
        else {
            return vec![(name.to_string(), self.scalar(value))];
        };
        let Some(mut value_of) = self.value(value) else {
            return Vec::new();
        };
        let complex = targets.iter().any(|t| t.1);
        if value_of.kind != kind || value_of.complex() && !complex {
            let message = format!(
                "`{name}` is {}, and the value is {}",
                kind.said(),
                value_of.said()
            );
            self.error(message, value.span().merge(name_span));
            return Vec::new();
        }
        let mut out = Vec::new();
        for ((place, complex), entry) in targets
            .into_iter()
            .zip(std::mem::take(&mut value_of.entries))
        {
            let im = complex.then(|| entry.im.unwrap_or_else(|| zero(value.span())));
            let both = [Some(entry.re), im];
            out.extend(
                parts(&place, complex)
                    .into_iter()
                    .zip(both.into_iter().flatten()),
            );
        }
        out
    }

    /// The entries of a state take their new values at once: `x = A * x` is about the old `x` on the right.
    fn advance(&mut self, s: &AdvanceStmt, out: &mut Vec<Member>) {
        let given = self.assigned(&s.name, s.name_span, &s.value);
        // An entry that is read behind the line that changed it would be the new one.
        let late = given
            .iter()
            .enumerate()
            .any(|(at, (_, value))| given[..at].iter().any(|(earlier, _)| reads(value, earlier)));
        let advance = |name: String, value: Expr| {
            Member::Advance(AdvanceStmt {
                name,
                name_span: s.name_span,
                value,
                span: s.span,
            })
        };
        if !late {
            out.extend(given.into_iter().map(|(name, value)| advance(name, value)));
            return;
        }
        let mut kept = Vec::new();
        for (name, value) in given {
            self.temporaries += 1;
            let mut temporary = format!("{name}_new");
            while !self.pass.taken.insert(temporary.clone()) {
                self.temporaries += 1;
                temporary = format!("{name}_new{}", self.temporaries);
            }
            out.push(Member::Let(LetDecl {
                name: temporary.clone(),
                span: s.span,
                unit: None,
                shape: None,
                value,
            }));
            kept.push((name, temporary));
        }
        out.extend(kept.into_iter().map(|(name, temporary)| {
            advance(
                name,
                Expr::Ident {
                    name: temporary,
                    span: s.span,
                },
            )
        }));
    }

    fn watch(&mut self, w: WatchStmt, out: &mut Vec<Member>) {
        if !mentions(&w.value, &self.names) {
            out.push(Member::Watch(w));
            return;
        }
        let base = w.name.clone().or_else(|| match &w.value {
            Expr::Ident { name, .. } => Some(name.clone()),
            _ => None,
        });
        let Some(value) = self.value(&w.value) else {
            return;
        };
        let (kind, complex) = (value.kind, value.complex());
        if kind == Kind::One && !complex {
            out.push(Member::Watch(WatchStmt {
                name: w.name,
                value: value
                    .entries
                    .into_iter()
                    .next()
                    .map_or_else(|| zero(w.span), |e| e.re),
                span: w.span,
            }));
            return;
        }
        let Some(base) = base else {
            self.advised(
                "this is more than one number",
                w.span,
                "give it a name: `watch e = …`",
            );
            return;
        };
        let places = places(&base, kind);
        for (place, entry) in places.iter().zip(value.entries) {
            let both = [Some(entry.re), entry.im];
            for (name, value) in parts(place, complex)
                .into_iter()
                .zip(both.into_iter().flatten())
            {
                out.push(Member::Watch(WatchStmt {
                    name: Some(name),
                    value,
                    span: w.span,
                }));
            }
        }
    }

    fn require(&mut self, mut r: RequireStmt, out: &mut Vec<Member>) {
        match &mut r.kind {
            RequireKind::Predicate { value, tolerance } => {
                if let Some(t) = tolerance {
                    *t = self.scalar(t);
                }
                if !mentions(value, &self.names) {
                    out.push(Member::Require(r));
                    return;
                }
                let Some(truth) = self.truth(value) else {
                    return;
                };
                // A tolerance belongs to one comparison, so each entry has a line of its own. Without one the
                // parts of an `and` are told apart later, as they are when written by hand.
                let Some(tolerance) = tolerance.as_ref() else {
                    *value = truth;
                    out.push(Member::Require(r));
                    return;
                };
                for part in conjuncts(truth) {
                    let tolerance = Some(self.copy(tolerance));
                    out.push(Member::Require(RequireStmt {
                        kind: RequireKind::Predicate {
                            value: part,
                            tolerance,
                        },
                        assumed: r.assumed,
                        span: r.span,
                        doc: r.doc.clone(),
                    }));
                }
            }
            RequireKind::InRange {
                value,
                lo,
                hi,
                open,
            } => {
                let (lo, hi, open) = (self.scalar(lo), self.scalar(hi), *open);
                if !mentions(value, &self.names) {
                    out.push(Member::Require(r));
                    return;
                }
                let Some(all) = self.value(value) else {
                    return;
                };
                if all.complex() {
                    self.error("complex numbers are not in an order", value.span());
                    return;
                }
                // Every entry is in the range.
                for entry in all.entries {
                    out.push(Member::Require(RequireStmt {
                        kind: RequireKind::InRange {
                            value: entry.re,
                            lo: self.copy(&lo),
                            hi: self.copy(&hi),
                            open,
                        },
                        assumed: r.assumed,
                        span: r.span,
                        doc: r.doc.clone(),
                    }));
                }
            }
        }
    }

    /// A condition, with what it says about every entry.
    fn truth(&mut self, e: &Expr) -> Option<Expr> {
        if !mentions(e, &self.names) {
            return Some(self.copy(e));
        }
        match e {
            Expr::Binary {
                op: op @ (BinOp::And | BinOp::Or),
                lhs,
                rhs,
                span,
            } => Some(joined(*op, vec![self.truth(lhs)?, self.truth(rhs)?], *span)),
            Expr::Unary {
                op: UnOp::Not,
                expr,
                span,
            } => Some(Expr::Unary {
                op: UnOp::Not,
                expr: Box::new(self.truth(expr)?),
                span: *span,
            }),
            Expr::Compare {
                cmp,
                lhs,
                rhs,
                span,
            } => self.compared(*cmp, lhs, rhs, *span),
            Expr::Call {
                func,
                func_span,
                args,
                span,
            } if func == "finite" => {
                let all = self.value(args.first()?)?;
                let each = all
                    .entries
                    .into_iter()
                    .flat_map(|n| [Some(n.re), n.im])
                    .flatten();
                let each = each
                    .map(|arg| Expr::Call {
                        func: func.clone(),
                        func_span: *func_span,
                        args: vec![arg],
                        span: *span,
                    })
                    .collect();
                Some(joined(BinOp::And, each, *span))
            }
            Expr::Call {
                func, args, span, ..
            } if func == "positive_definite" || func == "positive_semidefinite" => {
                self.definite(args.first()?, func == "positive_definite", *span)
            }
            _ => {
                let value = self.value(e)?;
                if !value.plain() {
                    let message =
                        format!("a condition is true or false, and this is {}", value.said());
                    self.error(message, e.span());
                    return None;
                }
                value.entries.into_iter().next().map(|n| n.re)
            }
        }
    }

    fn compared(&mut self, cmp: CmpSyntax, lhs: &Expr, rhs: &Expr, span: Span) -> Option<Expr> {
        let (a, b) = (self.value(lhs)?, self.value(rhs)?);
        let compare = |lhs: Expr, rhs: Expr| Expr::Compare {
            cmp,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            span,
        };
        if a.plain() && b.plain() {
            let (a, b) = (a.entries.into_iter().next()?, b.entries.into_iter().next()?);
            return Some(compare(a.re, b.re));
        }
        if !matches!(cmp, CmpSyntax::Eq | CmpSyntax::Ne | CmpSyntax::Approx) {
            self.advised(
                format!("{} is not smaller or larger than {}", a.said(), b.said()),
                span,
                "compare an entry, such as `x[1]`, a `norm`, or a `det`; `require x in [0, 1]` is about every entry",
            );
            return None;
        }
        if a.kind != b.kind {
            let message = format!("{} is compared with {}", a.said(), b.said());
            self.error(message, span);
            return None;
        }
        let complex = a.complex() || b.complex();
        let mut each = Vec::new();
        for (x, y) in a.entries.into_iter().zip(b.entries) {
            each.push(compare(x.re, y.re));
            if complex {
                let part = |im: Option<Expr>| im.unwrap_or_else(|| zero(span));
                each.push(compare(part(x.im), part(y.im)));
            }
        }
        // Different in one entry is different.
        let op = if cmp == CmpSyntax::Ne {
            BinOp::Or
        } else {
            BinOp::And
        };
        Some(joined(op, each, span))
    }

    /// Sylvester's criterion: a symmetric matrix is positive definite when its leading minors are positive,
    /// and positive semidefinite when none of its principal minors is negative.
    fn definite(&mut self, e: &Expr, strictly: bool, span: Span) -> Option<Expr> {
        let a = self.value(e)?;
        let Kind::Matrix(n, m) = a.kind else {
            self.error(
                format!("a matrix is needed here, and this is {}", a.said()),
                e.span(),
            );
            return None;
        };
        let symmetric = n == m
            && !a.complex()
            && (0..n).all(|i| {
                (0..i).all(|j| {
                    canonical(&a.entries[i * n + j].re) == canonical(&a.entries[j * n + i].re)
                })
            });
        if !symmetric {
            self.advised(
                "Sylvester's criterion is about a symmetric matrix of real numbers",
                e.span(),
                "declare the input `symmetric`, or take `(A + transpose(A)) / 2`",
            );
            return None;
        }
        if n > LARGEST_DETERMINANT {
            self.error(
                format!("a determinant has at most {LARGEST_DETERMINANT} rows here"),
                e.span(),
            );
            return None;
        }
        let sets: Vec<Vec<usize>> = if strictly {
            (1..=n).map(|k| (0..k).collect()).collect()
        } else {
            (1..1usize << n)
                .map(|set| (0..n).filter(|i| set >> i & 1 == 1).collect())
                .collect()
        };
        let mut each = Vec::new();
        for rows in sets {
            let minor = self.determinant(&a, n, &rows, &rows, span)?;
            let cmp = if strictly {
                CmpSyntax::Gt
            } else {
                CmpSyntax::Ge
            };
            each.push(Expr::Compare {
                cmp,
                lhs: Box::new(minor.re),
                rhs: Box::new(zero(span)),
                span,
            });
        }
        Some(joined(BinOp::And, each, span))
    }

    /// The determinant of the rows and columns named, by Laplace's expansion along the first row.
    fn determinant(
        &mut self,
        a: &Value,
        side: usize,
        rows: &[usize],
        columns: &[usize],
        span: Span,
    ) -> Option<Number> {
        if self.pass.too_long(span) {
            return None;
        }
        let row = *rows.first()?;
        if rows.len() == 1 {
            let entry = &a.entries[row * side + columns[0]];
            return Some(self.number(entry));
        }
        let mut total: Option<Number> = None;
        for (at, &column) in columns.iter().enumerate() {
            let rest: Vec<usize> = columns.iter().copied().filter(|c| *c != column).collect();
            let minor = self.determinant(a, side, &rows[1..], &rest, span)?;
            let entry = self.number(&a.entries[row * side + column]);
            let term = self.times(entry, minor, span);
            total = Some(match total {
                None => term,
                Some(sum) => added(
                    if at % 2 == 0 { BinOp::Add } else { BinOp::Sub },
                    sum,
                    term,
                    span,
                ),
            });
        }
        total
    }

    fn number(&mut self, n: &Number) -> Number {
        Number {
            re: self.copy(&n.re),
            im: n.im.as_ref().map(|e| self.copy(e)),
        }
    }

    /// `(a + bi)(c + di)` is `ac - bd + (ad + bc)i`.
    fn times(&mut self, x: Number, y: Number, span: Span) -> Number {
        let mul = |a: Expr, b: Expr| binary(BinOp::Mul, a, b, span);
        match (x.im, y.im) {
            (None, None) => Number {
                re: mul(x.re, y.re),
                im: None,
            },
            (Some(b), None) => {
                let c = self.copy(&y.re);
                Number {
                    re: mul(x.re, y.re),
                    im: Some(mul(b, c)),
                }
            }
            (None, Some(d)) => {
                let a = self.copy(&x.re);
                Number {
                    re: mul(x.re, y.re),
                    im: Some(mul(a, d)),
                }
            }
            (Some(b), Some(d)) => {
                let (a, c) = (self.copy(&x.re), self.copy(&y.re));
                let (b2, d2) = (self.copy(&b), self.copy(&d));
                Number {
                    re: binary(BinOp::Sub, mul(x.re, y.re), mul(b, d), span),
                    im: Some(binary(BinOp::Add, mul(a, d2), mul(b2, c), span)),
                }
            }
        }
    }

    /// `x / y`: for complex numbers, times the conjugate over the square of the size.
    fn over(&mut self, x: Number, y: &Number, span: Span) -> Number {
        let div = |a: Expr, b: Expr| binary(BinOp::Div, a, b, span);
        let Some(d) = &y.im else {
            let by = self.copy(&y.re);
            let im = x.im.map(|b| {
                let by = self.copy(&y.re);
                div(b, by)
            });
            return Number {
                re: div(x.re, by),
                im,
            };
        };
        let conjugate = Number {
            re: self.copy(&y.re),
            im: Some(negated(self.copy(d), span)),
        };
        let top = self.times(x, conjugate, span);
        let size = |s: &mut Self| {
            let square = |e: Expr, e2: Expr| binary(BinOp::Mul, e, e2, span);
            let (a, a2) = (s.copy(&y.re), s.copy(&y.re));
            let (b, b2) = (s.copy(d), s.copy(d));
            binary(BinOp::Add, square(a, a2), square(b, b2), span)
        };
        let re = div(top.re, size(self));
        let im = top.im.map(|im| div(im, size(self)));
        Number { re, im }
    }

    /// An expression that has to be one real number.
    fn scalar(&mut self, e: &Expr) -> Expr {
        if !mentions(e, &self.names) {
            return self.copy(e);
        }
        let Some(value) = self.value(e) else {
            return zero(e.span());
        };
        if !value.plain() {
            let message = format!(
                "one real number is needed here, and this is {}",
                value.said()
            );
            self.error(message, e.span());
            return zero(e.span());
        }
        value
            .entries
            .into_iter()
            .next()
            .map_or_else(|| zero(e.span()), |n| n.re)
    }

    /// What a formula comes to, entry by entry.
    fn value(&mut self, e: &Expr) -> Option<Value> {
        if !mentions(e, &self.names) {
            return Some(Value::one(self.copy(e)));
        }
        if self.pass.too_long(e.span()) {
            return None;
        }
        match e {
            Expr::Lit { .. } | Expr::Quantity { .. } => Some(Value::one(self.copy(e))),
            Expr::Ident { name, span } => Some(self.named(name, *span)),
            Expr::Array { items, span } => self.list(items, *span),
            Expr::Index {
                base,
                indices,
                span,
            } => self.entry(base, indices, *span),
            Expr::Shaped {
                expr, shape, what, ..
            } => {
                let value = self.value(expr)?;
                let kind = self.declared(shape)?;
                if value.kind != kind || value.complex() && !shape.complex {
                    let message =
                        format!("{what} is {}, and {} is given", kind.said(), value.said());
                    self.error(message, expr.span());
                    return None;
                }
                Some(value)
            }
            Expr::In {
                expr, unit, what, ..
            } => {
                let value = self.value(expr)?;
                Some(self.each(value, |s, part| {
                    let unit = s.copy(unit);
                    let id = s.pass.id();
                    in_unit(part, Some(unit), what.clone(), id)
                }))
            }
            Expr::Inlined { expr, name, span } => {
                let value = self.value(expr)?;
                Some(self.each(value, |_, part| Expr::Inlined {
                    expr: Box::new(part),
                    name: name.clone(),
                    span: *span,
                }))
            }
            Expr::Convert {
                expr, unit, span, ..
            } => {
                let value = self.value(expr)?;
                Some(self.each(value, |s, part| {
                    let unit = s.copy(unit);
                    Expr::Convert {
                        id: s.pass.id(),
                        expr: Box::new(part),
                        unit: Box::new(unit),
                        span: *span,
                    }
                }))
            }
            Expr::Unary {
                op: UnOp::Neg,
                expr,
                span,
            } => {
                let value = self.value(expr)?;
                Some(self.each(value, |_, part| negated(part, *span)))
            }
            Expr::Binary { op, lhs, rhs, span } => self.binary(*op, lhs, rhs, *span),
            Expr::If {
                condition,
                then,
                other,
                span,
            } => self.cases(condition, then, other, *span),
            Expr::Call {
                func,
                func_span,
                args,
                span,
            } => self.call(func, *func_span, args, *span),
            Expr::Unary { .. } | Expr::Compare { .. } => {
                let truth = self.truth(e)?;
                Some(Value::one(truth))
            }
            Expr::Series { span, .. } => {
                self.error("a sum is written out before this", *span);
                None
            }
        }
    }

    /// A name, with the names of its entries where it has a shape.
    fn named(&mut self, name: &str, span: Span) -> Value {
        let ident = |name: String| Expr::Ident { name, span };
        let Some(named) = self.names.get(name) else {
            return Value::one(ident(name.to_string()));
        };
        let entries = named
            .entries
            .iter()
            .map(|(place, complex)| {
                let mut parts = parts(place, *complex).into_iter().map(ident);
                Number {
                    re: parts.next().unwrap_or_else(|| zero(span)),
                    im: parts.next(),
                }
            })
            .collect();
        Value {
            kind: named.kind,
            entries,
        }
    }

    /// `if c then a else b`, entry by entry.
    fn cases(&mut self, condition: &Expr, then: &Expr, other: &Expr, span: Span) -> Option<Value> {
        let condition = self.truth(condition)?;
        let (a, b) = (self.value(then)?, self.value(other)?);
        if a.kind != b.kind {
            let message = format!("one side is {}, and the other {}", a.said(), b.said());
            self.error(message, span);
            return None;
        }
        let complex = a.complex() || b.complex();
        let mut entries = Vec::new();
        for (x, y) in a.entries.into_iter().zip(b.entries) {
            let choose = |s: &mut Self, then: Expr, other: Expr| Expr::If {
                condition: Box::new(s.copy(&condition)),
                then: Box::new(then),
                other: Box::new(other),
                span,
            };
            let re = choose(self, x.re, y.re);
            let im = complex.then(|| {
                let part = |im: Option<Expr>| im.unwrap_or_else(|| zero(span));
                choose(self, part(x.im), part(y.im))
            });
            entries.push(Number { re, im });
        }
        Some(Value {
            kind: a.kind,
            entries,
        })
    }

    /// The same done to every part of every entry.
    fn each(&mut self, value: Value, mut to: impl FnMut(&mut Self, Expr) -> Expr) -> Value {
        let entries = value
            .entries
            .into_iter()
            .map(|n| Number {
                re: to(self, n.re),
                im: n.im.map(|im| to(self, im)),
            })
            .collect();
        Value {
            kind: value.kind,
            entries,
        }
    }

    /// `[a, b, c]` is a vector, and a list of vectors of one length is a matrix, row by row.
    fn list(&mut self, items: &[Expr], span: Span) -> Option<Value> {
        let mut values = Vec::new();
        for item in items {
            values.push(self.value(item)?);
        }
        let first = values.first()?.kind;
        let kind = match first {
            Kind::One if values.iter().all(|v| v.kind == Kind::One) => Kind::Vector(values.len()),
            Kind::Vector(n) if values.iter().all(|v| v.kind == first) => {
                Kind::Matrix(values.len(), n)
            }
            _ => {
                self.error(
                    "the entries of a list are all numbers, or all rows of one length",
                    span,
                );
                return None;
            }
        };
        let longest = usize::try_from(LONGEST).ok()?;
        let too_long = match kind {
            Kind::One => false,
            Kind::Vector(n) => n > longest,
            Kind::Matrix(r, c) => r > longest || c > longest,
        };
        if too_long {
            self.error(format!("a side has at most {LONGEST} entries"), span);
            return None;
        }
        let entries = values.into_iter().flat_map(|v| v.entries).collect();
        Some(Value { kind, entries })
    }

    /// `x[2]` and `A[1, 2]`, counted from 1.
    fn entry(&mut self, base: &Expr, indices: &[Expr], span: Span) -> Option<Value> {
        let value = self.value(base)?;
        let mut at = Vec::new();
        for index in indices {
            let mut index = index.clone();
            self.pass.expr(&mut index);
            let Some(n) = crate::expand::whole_number(&index) else {
                self.advised(
                    "an index is a whole number that is known when the model is read",
                    index.span(),
                    "`sum(k in 1..3 : x[k]^2)` counts through the entries",
                );
                return None;
            };
            at.push(n);
        }
        // From 1 to `most`, counted from 0.
        let from = |i: i64, most: usize| usize::try_from(i - 1).ok().filter(|i| *i < most);
        let found = match (value.kind, at.as_slice()) {
            (Kind::Vector(n), [i]) => from(*i, n),
            (Kind::Matrix(r, c), [i, j]) => from(*i, r).zip(from(*j, c)).map(|(i, j)| i * c + j),
            _ => None,
        };
        let Some(place) = found else {
            let written: Vec<String> = at.iter().map(ToString::to_string).collect();
            let message = format!("{} has no entry [{}]", value.said(), written.join(", "));
            self.advised(
                message,
                span,
                "entries are counted from 1: `x[1]`, `A[2, 3]`",
            );
            return None;
        };
        let mut entries = value.entries;
        let entry = entries.swap_remove(place);
        Some(Value {
            kind: Kind::One,
            entries: vec![entry],
        })
    }

    fn binary(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, span: Span) -> Option<Value> {
        if matches!(op, BinOp::And | BinOp::Or) {
            let (a, b) = (self.truth(lhs)?, self.truth(rhs)?);
            return Some(Value::one(joined(op, vec![a, b], span)));
        }
        let (a, b) = (self.value(lhs)?, self.value(rhs)?);
        let refused = |s: &mut Self, help: &str| {
            let message = format!("{} and {} do not go together here", a.said(), b.said());
            s.advised(message, span, help);
        };
        match op {
            BinOp::Add | BinOp::Sub => {
                if a.kind != b.kind {
                    refused(self, "both sides have the same shape");
                    return None;
                }
                let kind = a.kind;
                let complex = a.complex() || b.complex();
                let entries = a
                    .entries
                    .into_iter()
                    .zip(b.entries)
                    .map(|(x, y)| {
                        let fill = |n: Number| Number {
                            im: complex.then(|| n.im.unwrap_or_else(|| zero(span))),
                            re: n.re,
                        };
                        added(op, fill(x), fill(y), span)
                    })
                    .collect();
                Some(Value { kind, entries })
            }
            BinOp::Mul => self.product(a, b, span),
            BinOp::Div => {
                if b.kind != Kind::One {
                    refused(self, "a matrix is not divided by: take `inverse(A) * b`");
                    return None;
                }
                let by = b.entries.into_iter().next()?;
                let kind = a.kind;
                let mut entries = Vec::new();
                for x in a.entries {
                    let by = self.number(&by);
                    entries.push(self.over(x, &by, span));
                }
                Some(Value { kind, entries })
            }
            BinOp::Pow => self.power(a, b, span),
            _ => {
                if a.plain() && b.plain() {
                    let (x, y) = (a.entries.into_iter().next()?, b.entries.into_iter().next()?);
                    return Some(Value::one(binary(op, x.re, y.re, span)));
                }
                refused(self, "this is for one real number");
                None
            }
        }
    }

    /// A number times anything, a matrix times a vector, and a matrix times a matrix.
    fn product(&mut self, a: Value, b: Value, span: Span) -> Option<Value> {
        if a.kind == Kind::One || b.kind == Kind::One {
            let (factor, other, first) = if a.kind == Kind::One {
                (a, b, true)
            } else {
                (b, a, false)
            };
            let factor = factor.entries.into_iter().next()?;
            let kind = other.kind;
            let mut entries = Vec::new();
            for x in other.entries {
                let f = self.number(&factor);
                entries.push(if first {
                    self.times(f, x, span)
                } else {
                    self.times(x, f, span)
                });
            }
            return Some(Value { kind, entries });
        }
        let (rows, inner, columns, kind) = match (a.kind, b.kind) {
            (Kind::Matrix(r, n), Kind::Vector(m)) if n == m => (r, n, 1, Kind::Vector(r)),
            (Kind::Matrix(r, n), Kind::Matrix(m, c)) if n == m => (r, n, c, Kind::Matrix(r, c)),
            _ => {
                let message = format!("{} is not multiplied by {}", a.said(), b.said());
                let help = match (a.kind, b.kind) {
                    (Kind::Vector(_), Kind::Vector(_)) => {
                        "`dot(x, y)` is the scalar product, and `cross(x, y)` the other one"
                    }
                    _ => "the columns of the first are as many as the rows of the second",
                };
                self.advised(message, span, help);
                return None;
            }
        };
        let mut entries = Vec::new();
        for i in 0..rows {
            for j in 0..columns {
                let mut sum: Option<Number> = None;
                for k in 0..inner {
                    let x = self.number(&a.entries[i * inner + k]);
                    let y = self.number(&b.entries[k * columns + j]);
                    let term = self.times(x, y, span);
                    sum = Some(match sum {
                        None => term,
                        Some(sum) => added(BinOp::Add, sum, term, span),
                    });
                }
                entries.push(sum?);
            }
        }
        Some(Value { kind, entries })
    }

    fn power(&mut self, a: Value, b: Value, span: Span) -> Option<Value> {
        if a.plain() && b.plain() {
            let (x, y) = (a.entries.into_iter().next()?, b.entries.into_iter().next()?);
            return Some(Value::one(binary(BinOp::Pow, x.re, y.re, span)));
        }
        let square = matches!(a.kind, Kind::One) || matches!(a.kind, Kind::Matrix(r, c) if r == c);
        let exponent = if b.plain() {
            b.entries
                .first()
                .and_then(|n| crate::expand::whole_number(&n.re))
        } else {
            None
        };
        let Some(n @ 1..=HIGHEST_POWER) = exponent else {
            let message = format!(
                "the power of {} is a whole number from 1 to {HIGHEST_POWER}",
                a.said()
            );
            self.error(message, span);
            return None;
        };
        if !square {
            self.advised(
                format!("{} has no powers", a.said()),
                span,
                "`dot(x, x)` is the square of the length of a vector",
            );
            return None;
        }
        let mut out = Value {
            kind: a.kind,
            entries: a.entries.iter().map(|e| self.number(e)).collect(),
        };
        for _ in 1..n {
            if self.pass.too_long(span) {
                return None;
            }
            let again = Value {
                kind: a.kind,
                entries: a.entries.iter().map(|e| self.number(e)).collect(),
            };
            out = self.product(out, again, span)?;
        }
        Some(out)
    }

    fn call(&mut self, func: &str, func_span: Span, args: &[Expr], span: Span) -> Option<Value> {
        let mut values = Vec::new();
        for a in args {
            values.push(self.value(a)?);
        }
        let call = |name: &str, args: Vec<Expr>| Expr::Call {
            func: name.to_string(),
            func_span,
            args,
            span,
        };
        let Some(_) = operation(func) else {
            return self.function(func, values, span, &call);
        };
        let mut values = values.into_iter();
        let first = values.next()?;
        match func {
            "dot" => {
                let second = values.next()?;
                self.scalar_product(first, second, span).map(one_value)
            }
            "norm" => {
                let squares = self.squares(first, span)?;
                Some(Value::one(call("sqrt", vec![squares])))
            }
            "cross" => {
                let second = values.next()?;
                self.cross(&first, &second, span)
            }
            "transpose" | "dagger" => self.transposed(func, &first, span),
            "trace" => self.trace(&first, span),
            "det" | "inverse" => self.inverted(func, &first, span),
            "identity" => self.identity(&first, span),
            "complex" => {
                let second = values.next()?;
                if !first.plain() || !second.plain() {
                    self.error("`complex(a, b)` is made of two real numbers", span);
                    return None;
                }
                let (a, b) = (
                    first.entries.into_iter().next()?,
                    second.entries.into_iter().next()?,
                );
                Some(one_value(Number {
                    re: a.re,
                    im: Some(b.re),
                }))
            }
            "re" | "im" | "conj" => {
                let kind = first.kind;
                let entries = first
                    .entries
                    .into_iter()
                    .map(|n| match func {
                        "re" => Number { re: n.re, im: None },
                        "im" => Number {
                            re: n.im.unwrap_or_else(|| zero(span)),
                            im: None,
                        },
                        _ => conjugate(n, span),
                    })
                    .collect();
                Some(Value { kind, entries })
            }
            "arg" => {
                if first.kind != Kind::One {
                    self.error("`arg` is about one complex number", span);
                    return None;
                }
                let n = first.entries.into_iter().next()?;
                let im = n.im.unwrap_or_else(|| zero(span));
                Some(Value::one(call("atan2", vec![im, n.re])))
            }
            _ => {
                let message =
                    format!("`{func}` is a condition, and stands in a `require` or an `assume`");
                self.error(message, span);
                None
            }
        }
    }

    /// The squares of the parts of every entry, added up.
    fn squares(&mut self, a: Value, span: Span) -> Option<Expr> {
        let mut sum: Option<Expr> = None;
        for n in a.entries {
            for part in [Some(n.re), n.im].into_iter().flatten() {
                let again = self.copy(&part);
                let square = binary(BinOp::Mul, part, again, span);
                sum = Some(match sum {
                    None => square,
                    Some(sum) => binary(BinOp::Add, sum, square, span),
                });
            }
        }
        sum
    }

    fn cross(&mut self, a: &Value, b: &Value, span: Span) -> Option<Value> {
        if a.kind != Kind::Vector(3) || b.kind != Kind::Vector(3) {
            self.error("`cross` is about two vectors of 3", span);
            return None;
        }
        let mut entries = Vec::new();
        for (i, j) in [(1, 2), (2, 0), (0, 1)] {
            let (x, y) = (self.number(&a.entries[i]), self.number(&b.entries[j]));
            let (z, w) = (self.number(&a.entries[j]), self.number(&b.entries[i]));
            let (left, right) = (self.times(x, y, span), self.times(z, w, span));
            entries.push(added(BinOp::Sub, left, right, span));
        }
        Some(Value {
            kind: Kind::Vector(3),
            entries,
        })
    }

    /// `transpose(A)`, and `dagger(A)`, which takes the complex conjugate as well.
    fn transposed(&mut self, func: &str, a: &Value, span: Span) -> Option<Value> {
        let Kind::Matrix(r, c) = a.kind else {
            self.advised(
                format!("`{func}` is about a matrix, and this is {}", a.said()),
                span,
                "`dot(x, y)` is the scalar product of two vectors",
            );
            return None;
        };
        let mut entries = Vec::new();
        for j in 0..c {
            for i in 0..r {
                let n = self.number(&a.entries[i * c + j]);
                entries.push(if func == "dagger" {
                    conjugate(n, span)
                } else {
                    n
                });
            }
        }
        Some(Value {
            kind: Kind::Matrix(c, r),
            entries,
        })
    }

    fn trace(&mut self, a: &Value, span: Span) -> Option<Value> {
        let side = match a.kind {
            Kind::Matrix(r, c) if r == c => r,
            _ => {
                self.error("`trace` is about a square matrix", span);
                return None;
            }
        };
        let mut sum: Option<Number> = None;
        for i in 0..side {
            let n = self.number(&a.entries[i * side + i]);
            sum = Some(match sum {
                None => n,
                Some(sum) => added(BinOp::Add, sum, n, span),
            });
        }
        sum.map(one_value)
    }

    fn identity(&mut self, side: &Value, span: Span) -> Option<Value> {
        let n = side
            .entries
            .first()
            .and_then(|n| crate::expand::whole_number(&n.re));
        let Some(n @ 1..=LONGEST) = n.filter(|_| side.plain()) else {
            self.error(format!("`identity` takes a side from 1 to {LONGEST}"), span);
            return None;
        };
        let n = usize::try_from(n).ok()?;
        let entries = (0..n * n)
            .map(|at| Number {
                re: number(i64::from(at / n == at % n), span),
                im: None,
            })
            .collect();
        Some(Value {
            kind: Kind::Matrix(n, n),
            entries,
        })
    }

    /// A function of the language. `abs` and `exp` are defined for a complex number as well.
    fn function(
        &mut self,
        func: &str,
        values: Vec<Value>,
        span: Span,
        call: &dyn Fn(&str, Vec<Expr>) -> Expr,
    ) -> Option<Value> {
        if values.iter().all(Value::plain) {
            let args = values
                .into_iter()
                .filter_map(|v| v.entries.into_iter().next().map(|n| n.re))
                .collect();
            return Some(Value::one(call(func, args)));
        }
        let said = values.iter().find(|v| !v.plain()).map(Value::said)?;
        let mut values = values.into_iter();
        let first = values.next().filter(|v| v.kind == Kind::One);
        if let (Some(first), None, "abs" | "exp") = (first, values.next(), func) {
            let n = first.entries.into_iter().next()?;
            let b = n.im?;
            if func == "abs" {
                return Some(Value::one(call("hypot", vec![n.re, b])));
            }
            // Euler's formula: e^(a + bi) is e^a (cos b + i sin b).
            let (a2, b2) = (self.copy(&n.re), self.copy(&b));
            let re = binary(
                BinOp::Mul,
                call("exp", vec![n.re]),
                call("cos", vec![b]),
                span,
            );
            let im = binary(
                BinOp::Mul,
                call("exp", vec![a2]),
                call("sin", vec![b2]),
                span,
            );
            return Some(one_value(Number { re, im: Some(im) }));
        }
        let message = format!("`{func}` is about one real number, and this is {said}");
        self.error(message, span);
        None
    }

    /// `x` with the complex conjugate of each entry, times `y`, added up.
    fn scalar_product(&mut self, x: Value, y: Value, span: Span) -> Option<Number> {
        if !matches!(x.kind, Kind::Vector(_)) || x.kind != y.kind {
            let message = format!(
                "`dot` is about two vectors of one length, and these are {} and {}",
                x.said(),
                y.said()
            );
            self.error(message, span);
            return None;
        }
        let mut sum: Option<Number> = None;
        for (a, b) in x.entries.into_iter().zip(y.entries) {
            let term = self.times(conjugate(a, span), b, span);
            sum = Some(match sum {
                None => term,
                Some(sum) => added(BinOp::Add, sum, term, span),
            });
        }
        sum
    }

    /// `det(A)`, and `inverse(A)` as the adjugate over the determinant (Cramer's rule).
    fn inverted(&mut self, func: &str, a: &Value, span: Span) -> Option<Value> {
        let most = if func == "det" {
            LARGEST_DETERMINANT
        } else {
            LARGEST_INVERSE
        };
        let n = match a.kind {
            Kind::Matrix(r, c) if r == c && r <= most => r,
            _ => {
                let message = format!("`{func}` is about a square matrix of at most {most} rows");
                self.error(message, span);
                return None;
            }
        };
        let all: Vec<usize> = (0..n).collect();
        if func == "det" {
            return self.determinant(a, n, &all, &all, span).map(one_value);
        }
        let mut entries = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let rows: Vec<usize> = all.iter().copied().filter(|r| *r != j).collect();
                let columns: Vec<usize> = all.iter().copied().filter(|c| *c != i).collect();
                let mut cofactor = if n == 1 {
                    Number {
                        re: number(1, span),
                        im: None,
                    }
                } else {
                    self.determinant(a, n, &rows, &columns, span)?
                };
                if (i + j) % 2 == 1 {
                    cofactor = Number {
                        re: negated(cofactor.re, span),
                        im: cofactor.im.map(|im| negated(im, span)),
                    };
                }
                let determinant = self.determinant(a, n, &all, &all, span)?;
                entries.push(self.over(cofactor, &determinant, span));
            }
        }
        Some(Value {
            kind: Kind::Matrix(n, n),
            entries,
        })
    }
}

/// A formula as text, with the two sides of every sum and product in one order, so that
/// `a*b + c*d` and `b*a + d*c` are the same.
fn canonical(e: &Expr) -> String {
    match e {
        Expr::Ident { name, .. } => name.clone(),
        Expr::Lit {
            value: LitValue::Number { value, .. },
            ..
        } => format!("{value}"),
        Expr::Binary { op, lhs, rhs, .. } => {
            let (mut a, mut b) = (canonical(lhs), canonical(rhs));
            if matches!(op, BinOp::Add | BinOp::Mul) && b < a {
                std::mem::swap(&mut a, &mut b);
            }
            format!("({a} {op:?} {b})")
        }
        Expr::Unary { op, expr, .. } => format!("({op:?} {})", canonical(expr)),
        Expr::Call { func, args, .. } => {
            let args: Vec<String> = args.iter().map(canonical).collect();
            format!("{func}({})", args.join(", "))
        }
        Expr::Inlined { expr, .. } | Expr::In { expr, .. } => canonical(expr),
        // Anything else is the same as nothing but itself.
        other => format!("{other:?}"),
    }
}

/// The names of the entries of something of this shape.
fn places(name: &str, kind: Kind) -> Vec<String> {
    match kind {
        Kind::One => vec![name.to_string()],
        Kind::Vector(n) => (1..=n).map(|i| format!("{name}_{i}")).collect(),
        Kind::Matrix(r, c) => (1..=r)
            .flat_map(|i| (1..=c).map(move |j| (i, j)))
            .map(|(i, j)| format!("{name}_{i}_{j}"))
            .collect(),
    }
}

/// The parts of `a and b and c`.
fn conjuncts(e: Expr) -> Vec<Expr> {
    // Down the left edge in a loop, as deep as the entries are many.
    let mut out = Vec::new();
    let mut pending = vec![e];
    while let Some(mut e) = pending.pop() {
        if let Expr::Binary {
            op: BinOp::And,
            lhs,
            rhs,
            ..
        } = &mut e
        {
            pending.push(std::mem::replace(&mut **rhs, number(0, lhs.span())));
            pending.push(std::mem::replace(&mut **lhs, number(0, rhs.span())));
        } else {
            out.push(e);
        }
    }
    out
}

/// The names of the parts of one entry.
fn parts(place: &str, complex: bool) -> Vec<String> {
    if complex {
        vec![format!("{place}_re"), format!("{place}_im")]
    } else {
        vec![place.to_string()]
    }
}

/// Whether a formula of entries reads this name.
fn reads(e: &Expr, name: &str) -> bool {
    let mut pending = vec![e];
    while let Some(e) = pending.pop() {
        match e {
            Expr::Ident { name: n, .. } if n == name => return true,
            Expr::Unary { expr, .. }
            | Expr::Convert { expr, .. }
            | Expr::In { expr, .. }
            | Expr::Inlined { expr, .. } => pending.push(expr),
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                pending.push(lhs);
                pending.push(rhs);
            }
            Expr::Call { args, .. } => pending.extend(args),
            Expr::If {
                condition,
                then,
                other,
                ..
            } => pending.extend([&**condition, &**then, &**other]),
            _ => {}
        }
    }
    false
}

fn number(value: i64, span: Span) -> Expr {
    Expr::Lit {
        value: LitValue::Number {
            value: value as f64,
            int: true,
        },
        span,
    }
}

fn zero(span: Span) -> Expr {
    number(0, span)
}

fn binary(op: BinOp, lhs: Expr, rhs: Expr, span: Span) -> Expr {
    Expr::Binary {
        op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
        span,
    }
}

fn negated(e: Expr, span: Span) -> Expr {
    Expr::Unary {
        op: UnOp::Neg,
        expr: Box::new(e),
        span,
    }
}

fn conjugate(n: Number, span: Span) -> Number {
    Number {
        re: n.re,
        im: n.im.map(|im| negated(im, span)),
    }
}

/// Adding and taking away, part by part. Both have an imaginary part or neither.
fn added(op: BinOp, x: Number, y: Number, span: Span) -> Number {
    let im = match (x.im, y.im) {
        (Some(a), Some(b)) => Some(binary(op, a, b, span)),
        (Some(a), None) => Some(a),
        (None, Some(b)) if op == BinOp::Sub => Some(negated(b, span)),
        (None, b) => b,
    };
    Number {
        re: binary(op, x.re, y.re, span),
        im,
    }
}

fn one_value(n: Number) -> Value {
    Value {
        kind: Kind::One,
        entries: vec![n],
    }
}

/// `a and b and c`, grouped from the left.
fn joined(op: BinOp, parts: Vec<Expr>, span: Span) -> Expr {
    let mut parts = parts.into_iter();
    let first = parts
        .next()
        .unwrap_or_else(|| number(i64::from(op == BinOp::And), span));
    parts.fold(first, |all, next| binary(op, all, next, span))
}
