//! The syntax tree produced by the parser.
//!
//! This is deliberately a *syntax* tree, not a typed one: identifiers are still strings, unit
//! annotations are still expressions, and nothing here has been checked against the model's scope.
//! Keeping resolution out of the parser is what lets the parser report several unrelated mistakes in
//! one file instead of stopping at the first.
//!
//! A unit is an expression (`m/s^2` parses as `m / s ^ 2`) and a domain bound is an expression too
//! (`[0, pi/2]`). There is therefore one expression grammar in the language, not three.

use crate::span::Span;

/// A literal as written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LitValue {
    Number { value: f64, int: bool },
    Bool(bool),
}

/// The comparison operators available in `require`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpSyntax {
    Lt,
    Le,
    Gt,
    Ge,
    /// `==` — exact equality, which APORIA treats as a strict requirement.
    Eq,
    Ne,
    /// `~` — approximate equality, with a tolerance.
    Approx,
}

impl CmpSyntax {
    /// The tolerance used when a `~` requirement does not state one.
    pub const DEFAULT_APPROX_TOLERANCE: f64 = 1.0e-9;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, PartialEq)]
pub enum Expr {
    Lit {
        value: LitValue,
        span: Span,
    },
    Ident {
        name: String,
        span: Span,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    Compare {
        cmp: CmpSyntax,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    Call {
        func: String,
        func_span: Span,
        args: Vec<Expr>,
        span: Span,
    },
    /// `if c then a else b`
    If {
        condition: Box<Expr>,
        then: Box<Expr>,
        other: Box<Expr>,
        span: Span,
    },
    /// `9.81 m/s^2`: a number written with its unit.
    ///
    /// `id` is different for each of them in a model, also where the same text is used twice.
    Quantity {
        id: u32,
        value: f64,
        unit: Box<Expr>,
        span: Span,
    },
    /// `distance to km`: the same quantity, counted in another unit.
    Convert {
        id: u32,
        expr: Box<Expr>,
        unit: Box<Expr>,
        span: Span,
    },
    /// `sum(k in 1..4 : f)` and `product(...)`. Only between the parser and [`crate::expand`].
    Series {
        product: bool,
        /// A name that no author can write, so that it cannot be mixed up with another one.
        index: String,
        from: Box<Expr>,
        to: Box<Expr>,
        body: Box<Expr>,
        span: Span,
    },
    /// Something that was declared to have a unit: an argument of a function, its value, a constant.
    In {
        expr: Box<Expr>,
        unit: Box<Expr>,
        /// How a message calls it.
        what: String,
        span: Span,
    },
    /// The body of a function, in the place of its call.
    Inlined {
        expr: Box<Expr>,
        name: String,
        span: Span,
    },
    /// `[a, b, c]`, and `[[a, b], [c, d]]` for a matrix. Only between the parser and [`crate::shapes`].
    Array {
        items: Vec<Expr>,
        span: Span,
    },
    /// An argument or a value that was declared to have a shape. Only between [`crate::expand`] and
    /// [`crate::shapes`].
    Shaped {
        expr: Box<Expr>,
        shape: Box<ShapeSyntax>,
        /// How a message calls it.
        what: String,
        span: Span,
    },
    /// `x[2]`, `A[1, 2]`. Only between the parser and [`crate::shapes`].
    Index {
        base: Box<Expr>,
        indices: Vec<Expr>,
        span: Span,
    },
}

/// A left-associative chain is copied from its first term on, in a loop: it is as deep as it is long, and the
/// body of a function may have thousands of terms.
impl Clone for Expr {
    fn clone(&self) -> Self {
        let mut spine = Vec::new();
        let mut at = self;
        while let Self::Binary { op, lhs, rhs, span } = at {
            spine.push((*op, rhs, *span));
            at = lhs;
        }
        let mut out = at.copied_alone();
        for (op, rhs, span) in spine.into_iter().rev() {
            out = Self::Binary {
                op,
                lhs: Box::new(out),
                rhs: rhs.clone(),
                span,
            };
        }
        out
    }
}

/// Dropping a tree takes its children apart in a loop. The derived drop would recurse once per level,
/// and a left-associative chain is as deep as it is long, so a model with ten thousand terms would
/// overflow the stack of whichever thread freed it.
impl Drop for Expr {
    fn drop(&mut self) {
        fn take_children(e: &mut Expr, into: &mut Vec<Expr>) {
            let leaf = |span| Expr::Lit {
                value: LitValue::Bool(false),
                span,
            };
            match e {
                Expr::Lit { .. } | Expr::Ident { .. } => {}
                Expr::Unary { expr, span, .. }
                | Expr::Inlined { expr, span, .. }
                | Expr::Shaped { expr, span, .. } => {
                    into.push(std::mem::replace(&mut **expr, leaf(*span)));
                }
                Expr::Binary { lhs, rhs, span, .. } | Expr::Compare { lhs, rhs, span, .. } => {
                    into.push(std::mem::replace(&mut **lhs, leaf(*span)));
                    into.push(std::mem::replace(&mut **rhs, leaf(*span)));
                }
                Expr::Call { args, .. } => into.append(args),
                Expr::Array { items, .. } => into.append(items),
                Expr::Index {
                    base,
                    indices,
                    span,
                } => {
                    into.push(std::mem::replace(&mut **base, leaf(*span)));
                    into.append(indices);
                }
                Expr::Quantity { unit, span, .. } => {
                    into.push(std::mem::replace(&mut **unit, leaf(*span)));
                }
                Expr::Series {
                    from: a,
                    to: b,
                    body: c,
                    span,
                    ..
                }
                | Expr::If {
                    condition: a,
                    then: b,
                    other: c,
                    span,
                } => {
                    for e in [a, b, c] {
                        into.push(std::mem::replace(&mut **e, leaf(*span)));
                    }
                }
                Expr::Convert {
                    expr, unit, span, ..
                }
                | Expr::In {
                    expr, unit, span, ..
                } => {
                    into.push(std::mem::replace(&mut **expr, leaf(*span)));
                    into.push(std::mem::replace(&mut **unit, leaf(*span)));
                }
            }
        }
        let mut pending = Vec::new();
        take_children(self, &mut pending);
        while let Some(mut e) = pending.pop() {
            take_children(&mut e, &mut pending);
        }
    }
}

impl Expr {
    /// A copy of anything that is not a chain.
    #[inline(never)]
    fn copied_alone(&self) -> Self {
        match self {
            Self::Lit { value, span } => Self::Lit {
                value: *value,
                span: *span,
            },
            Self::Ident { name, span } => Self::Ident {
                name: name.clone(),
                span: *span,
            },
            Self::Unary { op, expr, span } => Self::Unary {
                op: *op,
                expr: expr.clone(),
                span: *span,
            },
            Self::Binary { op, lhs, rhs, span } => Self::Binary {
                op: *op,
                lhs: lhs.clone(),
                rhs: rhs.clone(),
                span: *span,
            },
            Self::Compare {
                cmp,
                lhs,
                rhs,
                span,
            } => Self::Compare {
                cmp: *cmp,
                lhs: lhs.clone(),
                rhs: rhs.clone(),
                span: *span,
            },
            Self::Call {
                func,
                func_span,
                args,
                span,
            } => Self::Call {
                func: func.clone(),
                func_span: *func_span,
                args: args.clone(),
                span: *span,
            },
            Self::If {
                condition,
                then,
                other,
                span,
            } => Self::If {
                condition: condition.clone(),
                then: then.clone(),
                other: other.clone(),
                span: *span,
            },
            _ => self.copied_with_unit(),
        }
    }

    /// The forms that [`crate::expand`] and the units are about.
    fn copied_with_unit(&self) -> Self {
        match self {
            Self::Quantity {
                id,
                value,
                unit,
                span,
            } => Self::Quantity {
                id: *id,
                value: *value,
                unit: unit.clone(),
                span: *span,
            },
            Self::Convert {
                id,
                expr,
                unit,
                span,
            } => Self::Convert {
                id: *id,
                expr: expr.clone(),
                unit: unit.clone(),
                span: *span,
            },
            Self::Series {
                product,
                index,
                from,
                to,
                body,
                span,
            } => Self::Series {
                product: *product,
                index: index.clone(),
                from: from.clone(),
                to: to.clone(),
                body: body.clone(),
                span: *span,
            },
            Self::In {
                expr,
                unit,
                what,
                span,
            } => Self::In {
                expr: expr.clone(),
                unit: unit.clone(),
                what: what.clone(),
                span: *span,
            },
            Self::Inlined { expr, name, span } => Self::Inlined {
                expr: expr.clone(),
                name: name.clone(),
                span: *span,
            },
            Self::Shaped {
                expr,
                shape,
                what,
                span,
            } => Self::Shaped {
                expr: expr.clone(),
                shape: shape.clone(),
                what: what.clone(),
                span: *span,
            },
            Self::Array { items, span } => Self::Array {
                items: items.clone(),
                span: *span,
            },
            Self::Index {
                base,
                indices,
                span,
            } => Self::Index {
                base: base.clone(),
                indices: indices.clone(),
                span: *span,
            },
            other => other.copied_alone(),
        }
    }

    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Self::Lit { span, .. }
            | Self::Ident { span, .. }
            | Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Compare { span, .. }
            | Self::Quantity { span, .. }
            | Self::Convert { span, .. }
            | Self::Series { span, .. }
            | Self::If { span, .. }
            | Self::In { span, .. }
            | Self::Inlined { span, .. }
            | Self::Array { span, .. }
            | Self::Shaped { span, .. }
            | Self::Index { span, .. }
            | Self::Call { span, .. } => *span,
        }
    }

    /// True for the forms the constant folder can evaluate: literals, named constants, and the
    /// arithmetic over them. Used for domains and unit annotations.
    #[must_use]
    pub fn is_constant_shape(&self) -> bool {
        // An explicit stack, not recursion: a chain of several hundred terms is as deep as it is long.
        let mut pending = vec![self];
        while let Some(e) = pending.pop() {
            match e {
                Self::Lit { .. } | Self::Ident { .. } | Self::Quantity { .. } => {}
                Self::Unary { expr, .. }
                | Self::Convert { expr, .. }
                | Self::In { expr, .. }
                | Self::Inlined { expr, .. }
                | Self::Shaped { expr, .. } => pending.push(expr),
                Self::Binary { lhs, rhs, op, .. } => {
                    if *op == BinOp::And || *op == BinOp::Or {
                        return false;
                    }
                    pending.push(lhs);
                    pending.push(rhs);
                }
                Self::Compare { .. } | Self::Series { .. } | Self::If { .. } => return false,
                Self::Array { items, .. } => pending.extend(items),
                Self::Index { base, indices, .. } => {
                    pending.push(base);
                    pending.extend(indices);
                }
                Self::Call { func, args, .. } => {
                    if !crate::builtins::is_constant_callable(func) {
                        return false;
                    }
                    pending.extend(args);
                }
            }
        }
        true
    }
}

/// The right-hand side of an `input` declaration: what the sampler is allowed to draw.
#[derive(Clone, Debug, PartialEq)]
pub enum DomainSyntax {
    /// `open` says of each end that it does not belong to the range: `(0, 1]`.
    Interval {
        lo: Expr,
        hi: Expr,
        open: [bool; 2],
    },
    Choices(Vec<Expr>),
}

/// What a name stands for where it is more than one number: `vector 3`, `matrix 2 by 3 of N/m`,
/// `symmetric 3`, `complex`, `complex vector 2`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeSyntax {
    pub complex: bool,
    /// None for one number, the length of a vector, or the rows and columns of a matrix.
    pub dims: Vec<Expr>,
    /// The two entries on both sides of the diagonal are one.
    pub symmetric: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InputDecl {
    pub name: String,
    pub span: Span,
    /// Unit annotation, still an expression, resolved by the checker.
    pub unit: Option<Expr>,
    pub shape: Option<ShapeSyntax>,
    pub domain: DomainSyntax,
    pub doc: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StateDecl {
    pub name: String,
    pub span: Span,
    pub unit: Option<Expr>,
    pub shape: Option<ShapeSyntax>,
    pub init: Expr,
    /// Made by the compiler to count a loop, so it is not reported as a result.
    pub hidden: bool,
}

/// `fn kinetic(m : kg, v : m/s) : J = m * v^2 / 2`
#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub name: String,
    pub span: Span,
    pub params: Vec<FnParam>,
    /// The unit of its value.
    pub unit: Option<Expr>,
    /// The shape of its value.
    pub shape: Option<ShapeSyntax>,
    pub value: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FnParam {
    pub name: String,
    pub span: Span,
    /// Without one it takes whatever it is given.
    pub unit: Option<Expr>,
    pub shape: Option<ShapeSyntax>,
}

/// A quantity the model declares but does not compute: an external program produces it.
///
/// This is the adapter boundary written in the language the analyst already uses. Keeping it in the
/// DSL instead of a separate spec format means everything downstream of the declaration — units and
/// dimensions, domains, `require` rules, `check` relations, the verifier and the canonical `.air`
/// text — applies to a foreign program exactly as it does to a model APORIA interprets itself. A
/// second description format would only have been a second chance to describe one quantity twice.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputDecl {
    pub name: String,
    pub span: Span,
    /// The unit the program's answer arrives in. With no equation to infer a dimension from, an
    /// unannotated output is a pure number, the same way an unannotated parameter is.
    pub unit: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LetDecl {
    pub name: String,
    pub span: Span,
    pub unit: Option<Expr>,
    pub shape: Option<ShapeSyntax>,
    pub value: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AdvanceStmt {
    pub name: String,
    pub name_span: Span,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LoopStmt {
    /// `loop k in a..b`: then `trip` is `b`.
    pub index: Option<LoopIndex>,
    pub trip: Expr,
    pub span: Span,
    pub body: Vec<Member>,
}

/// The name that counts the rounds of a loop, and where it begins.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopIndex {
    pub name: String,
    pub span: Span,
    pub from: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WatchStmt {
    /// Explicit name when written as `watch energy = ...`.
    pub name: Option<String>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RequireKind {
    /// Any boolean expression: `require gravity > 0`, `require finite(range)`, or
    /// `require a > 0 and b < 1`. The checker decides what it is.
    ///
    /// Keeping the whole expression here rather than pre-splitting it into comparison parts is
    /// what lets `and`/`or` nest arbitrarily without a second grammar.
    Predicate {
        value: Expr,
        tolerance: Option<Expr>,
    },
    /// `require range in [0, 1000]`
    InRange {
        value: Expr,
        lo: Expr,
        hi: Expr,
        open: [bool; 2],
    },
}

impl RequireKind {
    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Self::Predicate { value, tolerance } => match tolerance {
                Some(t) => value.span().merge(t.span()),
                None => value.span(),
            },
            Self::InRange { value, lo, hi, .. } => value.span().merge(lo.span()).merge(hi.span()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequireStmt {
    pub kind: RequireKind,
    /// `assume`: it is not claimed, and every rule is about the inputs for which it is true.
    pub assumed: bool,
    pub span: Span,
    pub doc: Option<String>,
}

/// `solve x : unit in [lo, hi] : lhs = rhs [has N solutions]`: how many numbers in the range solve the
/// equation. Without a number it is one. Several unknowns take as many equations:
/// `solve x in [..], y in [..] : f = 0, g = 0`.
#[derive(Clone, Debug, PartialEq)]
pub struct SolveStmt {
    pub unknowns: Vec<Unknown>,
    /// As many as there are unknowns: the two sides of each.
    pub equations: Vec<(Expr, Expr)>,
    pub count: u32,
    pub doc: Option<String>,
    pub span: Span,
}

/// `x : unit in [lo, hi]`, what an equation is solved for and where it is looked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Unknown {
    pub name: String,
    pub name_span: Span,
    pub unit: Option<Expr>,
    pub lo: Expr,
    pub hi: Expr,
}

impl SolveStmt {
    /// Every formula of the line, in the order it is written.
    pub fn formulas(&self) -> impl Iterator<Item = &Expr> {
        let ranges = self.unknowns.iter().flat_map(|u| [&u.lo, &u.hi]);
        ranges.chain(self.equations.iter().flat_map(|(l, r)| [l, r]))
    }

    pub fn formulas_mut(&mut self) -> impl Iterator<Item = &mut Expr> {
        let ranges = self
            .unknowns
            .iter_mut()
            .flat_map(|u| [&mut u.lo, &mut u.hi]);
        ranges.chain(self.equations.iter_mut().flat_map(|(l, r)| [l, r]))
    }
}

/// `flow 10 s in 1000 steps { x' = v ... }`: the state follows a differential equation for that long.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowStmt {
    pub duration: Expr,
    /// The steps of the numerical method that samples it.
    pub steps: u32,
    pub body: Vec<FlowLine>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FlowLine {
    Let(LetDecl),
    /// `name' = value`
    Rate {
        name: String,
        name_span: Span,
        value: Expr,
    },
}

/// Direction of a monotonicity relation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonotoneDir {
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RelationSyntax {
    Monotone {
        out: String,
        out_span: Span,
        wrt: String,
        wrt_span: Span,
        dir: MonotoneDir,
    },
    ScalesAs {
        out: String,
        out_span: Span,
        wrt: String,
        wrt_span: Span,
        power: Expr,
    },
    Symmetric {
        out: String,
        out_span: Span,
        a: String,
        b: String,
        b_span: Span,
    },
    Conserved {
        what: String,
        what_span: Span,
        tolerance: Option<Expr>,
    },
    Lipschitz {
        out: String,
        out_span: Span,
        wrt: String,
        wrt_span: Span,
        bound: Expr,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckStmt {
    pub relation: RelationSyntax,
    pub span: Span,
    pub doc: Option<String>,
}

/// Anything that can appear in a model body or a loop body.
#[derive(Clone, Debug, PartialEq)]
pub enum Member {
    Input(InputDecl),
    State(StateDecl),
    Output(OutputDecl),
    /// `const g = 9.81 m/s^2`
    Const(LetDecl),
    Fn(FnDecl),
    Let(LetDecl),
    Advance(AdvanceStmt),
    Loop(LoopStmt),
    Watch(WatchStmt),
    Require(RequireStmt),
    Use(UseStmt),
    Solve(SolveStmt),
    Flow(FlowStmt),
    Check(CheckStmt),
}

impl Member {
    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Self::Input(d) => d.span,
            Self::State(d) => d.span,
            Self::Output(d) => d.span,
            Self::Const(d) | Self::Let(d) => d.span,
            Self::Fn(d) => d.span,
            Self::Advance(s) => s.span,
            Self::Loop(s) => s.span,
            Self::Watch(s) => s.span,
            Self::Require(s) => s.span,
            Self::Use(s) => s.span,
            Self::Solve(s) => s.span,
            Self::Flow(s) => s.span,
            Self::Check(s) => s.span,
        }
    }

    /// The name an input, a state or an output brings into the model.
    #[must_use]
    pub fn declares(&self) -> Option<&str> {
        match self {
            Self::Input(d) => Some(&d.name),
            Self::State(d) => Some(&d.name),
            Self::Output(d) => Some(&d.name),
            _ => None,
        }
    }

    /// Statements that are only legal inside a `loop`.
    #[must_use]
    pub fn needs_loop(&self) -> bool {
        matches!(self, Self::Advance(_) | Self::Watch(_))
    }

    /// Statements that describe the model rather than compute in it, and so are not allowed in a
    /// loop body.
    #[must_use]
    pub fn is_declaration(&self) -> bool {
        matches!(
            self,
            Self::Input(_)
                | Self::State(_)
                | Self::Output(_)
                | Self::Const(_)
                | Self::Fn(_)
                | Self::Use(_)
        )
    }
}

/// `use heron_formula` and `use "parts/beam.ap"`: what another model defines, by its name and a dot.
#[derive(Clone, Debug, PartialEq)]
pub struct UseStmt {
    /// The name of the model.
    pub name: String,
    /// The file it is in, as it is written.
    pub path: Option<String>,
    pub span: Span,
}

/// A parsed model.
#[derive(Clone, Debug, PartialEq)]
pub struct AstModel {
    pub name: String,
    pub name_span: Span,
    pub doc: Option<String>,
    pub span: Span,
    pub members: Vec<Member>,
    /// The models behind it in the same text, which it may use. They are no part of it otherwise.
    pub others: Vec<AstModel>,
}
