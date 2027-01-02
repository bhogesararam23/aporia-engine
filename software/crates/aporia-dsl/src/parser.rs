//! The parser: tokens in, syntax tree out.
//!
//! Recursive descent with a precedence ladder for expressions. Two properties matter more than
//! elegance here.
//!
//! **Recovery.** A statement that fails to parse is reported and then skipped to the next line
//! boundary, so a file with five mistakes yields five messages in one run. Editing a model should
//! feel like editing code, not like talking to a compiler that gives up on the first surprise.
//!
//! **One expression grammar.** Unit annotations, domain bounds and model bodies all parse through
//! the same `expr`, which is why there is only one precedence table to reason about and only one
//! place where `-x^2` is decided.

use crate::ast::ShapeSyntax;
use crate::ast::{
    AdvanceStmt, AstModel, BinOp, CheckStmt, CmpSyntax, DomainSyntax, Expr, FlowLine, FlowStmt,
    FnDecl, FnParam, InputDecl, LetDecl, LitValue, LoopIndex, LoopStmt, Member, MonotoneDir,
    RelationSyntax, RequireKind, RequireStmt, SolveStmt, StateDecl, UnOp, Unknown, UseStmt,
    WatchStmt,
};
use crate::builtins;
use crate::span::{Diagnostic, Diagnostics, Span};
use crate::token::{Keyword, Punct, Token, TokenKind};
use crate::units;

/// A statement or expression that could not be parsed. The diagnostic is already recorded; this
/// just unwinds to the next recovery point.
struct Bail;

type Parsed<T> = Result<T, Bail>;

/// How deeply an expression, or a `loop` inside a `loop`, may nest.
///
/// The parser recurses over what a parenthesis, a call, a unary operator, a power or a `loop`
/// contains, and a model file is untrusted input: without a bound, a few kilobytes of `(` or
/// `1+(1+(` abort the process with a stack overflow instead of reporting a diagnostic. 128 is far
/// past anything a model written by hand reaches, and it leaves a wide margin inside a 2 MiB thread
/// stack even in an unoptimised build, where a level of nested calls costs the most (measured: the
/// debug build overflows that stack at about 186 levels of nested calls).
///
/// A chain of one operator, `1+1+1+...`, is *not* nesting. It builds a tree as deep as it is long, but
/// every pass that walks it (the lowering, the constant folder, the unit resolver, the printers and
/// the destructor) follows the left edge in a loop, so its length costs memory and not stack; it has
/// its own bound, [`MAX_CHAIN`].
pub const MAX_NESTING: usize = 128;

/// How many operators may be chained along the left edge of one expression: `a + b + c + ...`, and
/// every operator of any precedence that stacks on the left. A model of many species or many
/// contributions reaches the hundreds; ten thousand is far past that and still a few megabytes.
pub const MAX_CHAIN: usize = 10_000;

/// Parse a token stream into a model, appending findings to `out`.
pub fn parse(tokens: &[Token], out: &mut Diagnostics) -> Option<AstModel> {
    if tokens.is_empty() {
        out.error("the file is empty", Span::new(0, 0));
        return None;
    }
    let mut p = Parser {
        toks: tokens,
        i: 0,
        errors: Vec::new(),
        depth: 0,
        ids: 0,
    };
    let model = p.models();
    out.items.append(&mut p.errors);
    match model {
        Ok(m) if !out.has_errors() => Some(m),
        _ => None,
    }
}

/// How many binary operators sit on the left edge of `e`, which is the length of the chain it ends.
fn left_edge(e: &Expr) -> usize {
    let mut count = 0;
    let mut at = e;
    while let Expr::Binary { lhs, .. } = at {
        count += 1;
        at = lhs;
    }
    count
}

const STATEMENTS: &str = "statements start with input, state, const, fn, use, let, assume, advance, loop, watch, \
                          flow, require, solve or check";

/// Which way a comparison goes, for those that can stand in a chain.
fn direction(cmp: CmpSyntax) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::{Equal, Greater, Less};
    match cmp {
        CmpSyntax::Lt | CmpSyntax::Le => Some(Less),
        CmpSyntax::Gt | CmpSyntax::Ge => Some(Greater),
        CmpSyntax::Eq => Some(Equal),
        CmpSyntax::Ne | CmpSyntax::Approx => None,
    }
}

/// Equations that are solved together.
const MOST_UNKNOWNS: usize = 3;

struct Parser<'a> {
    toks: &'a [Token],
    i: usize,
    errors: Vec<Diagnostic>,
    /// Current nesting, bounded by [`MAX_NESTING`].
    depth: usize,
    /// How many numbers with a unit and conversions there were.
    ids: u32,
}

impl Parser<'_> {
    // ------------------------------------------------------------------ cursor

    fn peek_kind(&self) -> &TokenKind {
        &self.toks[self.i.min(self.toks.len() - 1)].kind
    }

    fn peek_span(&self) -> Span {
        self.toks[self.i.min(self.toks.len() - 1)].span
    }

    fn at_punct(&self, p: Punct) -> bool {
        matches!(self.peek_kind(), TokenKind::Punct(x) if *x == p)
    }

    fn at_keyword(&self, k: Keyword) -> bool {
        matches!(self.peek_kind(), TokenKind::Keyword(x) if *x == k)
    }

    fn at_newline(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Newline)
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.i.min(self.toks.len() - 1)].clone();
        if self.i < self.toks.len() {
            self.i += 1;
        }
        t
    }

    fn eat_punct(&mut self, p: Punct) -> bool {
        if self.at_punct(p) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_newlines(&mut self) {
        while self.at_newline() {
            self.bump();
        }
    }

    fn expect_punct(&mut self, p: Punct) -> Parsed<Span> {
        if self.at_punct(p) {
            Ok(self.bump().span)
        } else {
            Err(self.unexpected(&format!("`{}`", p.text())))
        }
    }

    fn expect_ident(&mut self) -> Parsed<(String, Span)> {
        match self.peek_kind().clone() {
            TokenKind::Ident(name) => {
                let span = self.bump().span;
                Ok((name, span))
            }
            other => {
                let span = self.peek_span();
                self.errors.push(Diagnostic::error(
                    format!("expected a name, found {}", other.describe()),
                    span,
                ));
                Err(Bail)
            }
        }
    }

    /// Put advice under the last message.
    fn advise(&mut self, help: &str) {
        if let Some(last) = self.errors.last_mut() {
            last.help = Some(help.to_string());
        }
    }

    /// What to write in the place of a word that other languages have, or else `help`.
    fn advise_about_this_word(&mut self, help: &str) {
        let word = match self.peek_kind() {
            TokenKind::Ident(name) => name.as_str(),
            _ => "",
        };
        let known = match word {
            "while" | "until" | "repeat" => {
                "a loop runs a number of times that is known when it begins: `loop 100 { ... }`"
            }
            "for" => "a loop that counts is written `loop k in 1..10 { ... }`",
            "assume" | "given" | "assert" => {
                "a condition between inputs cannot be stated yet; write one with the other, `let b = a + d`"
            }
            "import" | "use" | "include" => {
                "a file holds one model, and nothing is read from another"
            }
            "param" | "parameter" | "var" | "variable" => {
                "a quantity that varies is `input x in [0, 1]`"
            }
            "def" | "function" | "func" => "a function is written `fn f(x) = x^2`",
            "implies" | "when" | "where" | "unless" => {
                "a rule is one comparison, or several joined with `and`; put a condition into the value, \
                 `if c then a else b`"
            }
            "return" | "print" => "every `let` is a result, and is printed",
            _ => help,
        };
        self.advise(known);
    }

    fn unexpected(&mut self, expected: &str) -> Bail {
        let kind = self.peek_kind().clone();
        let span = self.peek_span();
        self.errors.push(Diagnostic::error(
            format!("expected {expected}, found {}", kind.describe()),
            span,
        ));
        Bail
    }

    /// One more level of nesting, or a diagnostic when that would pass [`MAX_NESTING`].
    ///
    /// Callers save `self.depth` first and put it back when they finish, so siblings do not add up;
    /// a failure unwinds to a caller that does so, and `parse` starts every statement from the level
    /// of its block.
    fn descend(&mut self) -> Parsed<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            let span = self.peek_span();
            self.errors.push(
                Diagnostic::error(format!("this nests deeper than {MAX_NESTING} levels"), span)
                    .with_help("name an intermediate result with `let` instead of nesting it"),
            );
            return Err(Bail);
        }
        Ok(())
    }

    /// One more operator on the left edge, or a diagnostic when that would pass [`MAX_CHAIN`].
    fn chain_step(&mut self, steps: &mut usize) -> Parsed<()> {
        *steps += 1;
        if *steps > MAX_CHAIN {
            let span = self.peek_span();
            self.errors.push(
                Diagnostic::error(
                    format!("this expression chains more than {MAX_CHAIN} operators"),
                    span,
                )
                .with_help("name partial results with `let` instead of one very long chain"),
            );
            return Err(Bail);
        }
        Ok(())
    }

    /// After a failed statement, drop tokens until the next plausible statement start.
    fn recover(&mut self) {
        loop {
            if self.at_eof() {
                return;
            }
            // What a line that is not understood has in braces belongs to it.
            if self.at_punct(Punct::LBrace) {
                self.skip_braces();
                continue;
            }
            if self.at_newline() || self.at_punct(Punct::Semi) {
                self.bump();
                return;
            }
            // A `}` on its own line ends the block; do not swallow it.
            if self.at_punct(Punct::RBrace) {
                return;
            }
            self.bump();
        }
    }

    fn skip_braces(&mut self) {
        let mut open = 0usize;
        while !self.at_eof() {
            if self.at_punct(Punct::LBrace) {
                open += 1;
            } else if self.at_punct(Punct::RBrace) {
                open -= 1;
            }
            self.bump();
            if open == 0 {
                return;
            }
        }
    }

    // ------------------------------------------------------------------- model

    /// The first model of a text, with the ones behind it.
    fn models(&mut self) -> Parsed<AstModel> {
        let mut first = self.model()?;
        loop {
            self.eat_newlines();
            if self.at_eof() {
                return Ok(first);
            }
            if !self.at_keyword(Keyword::Model) {
                let bail = self.unexpected("the end of the file, or another `model`");
                self.advise("the model ends with the bracket before this");
                return Err(bail);
            }
            first.others.push(self.model()?);
        }
    }

    fn model(&mut self) -> Parsed<AstModel> {
        self.eat_newlines();
        if !self.at_keyword(Keyword::Model) {
            let bail = self.unexpected("the `model` keyword");
            self.advise_about_this_word("a file begins with `model name \"what it is about\" {`");
            return Err(bail);
        }
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let doc = self.optional_string();
        self.expect_punct(Punct::LBrace)?;
        let mut members = Vec::new();
        loop {
            self.eat_newlines();
            if self.at_punct(Punct::RBrace) {
                break;
            }
            if self.at_eof() {
                let span = self.peek_span().merge(start);
                self.errors.push(
                    Diagnostic::error("the model body is never closed", span)
                        .with_label(start, "`model {name}` starts here"),
                );
                return Err(Bail);
            }
            match self.member(false) {
                Ok(m) => members.push(m),
                // `member` already recorded the diagnostic.
                Err(_) => self.recover(),
            }
        }
        let end = self.bump().span;
        Ok(AstModel {
            name,
            name_span,
            doc,
            span: start.merge(end),
            members,
            others: Vec::new(),
        })
    }

    fn optional_string(&mut self) -> Option<String> {
        if let TokenKind::Str(s) = self.peek_kind().clone() {
            self.bump();
            Some(s)
        } else {
            None
        }
    }

    // ----------------------------------------------------------------- members

    /// Parse one statement. `inside_loop` restricts which members are legal.
    fn member(&mut self, inside_loop: bool) -> Parsed<Member> {
        let span = self.peek_span();
        let keyword = match self.peek_kind() {
            TokenKind::Keyword(k) => Some(*k),
            _ => None,
        };
        let member = match keyword {
            Some(Keyword::Input) => Member::Input(self.input_decl()?),
            Some(Keyword::State) => Member::State(self.state_decl()?),
            Some(Keyword::Output) => Member::Output(self.output_decl()?),
            Some(Keyword::Let) => Member::Let(self.let_decl()?),
            Some(Keyword::Advance) => Member::Advance(self.advance()?),
            Some(Keyword::Loop) => Member::Loop(self.loop_stmt()?),
            Some(Keyword::Watch) => Member::Watch(self.watch()?),
            Some(Keyword::Require) => Member::Require(self.require(false)?),
            Some(Keyword::Check) => Member::Check(self.check()?),
            Some(k) => {
                let found = k.text();
                self.errors.push(
                    Diagnostic::error(format!("`{found}` cannot start a statement"), span)
                        .with_help(STATEMENTS),
                );
                return Err(Bail);
            }
            // Not a keyword, so that a model may still have a quantity of that name.
            None if self.at_word("const") => Member::Const(self.let_decl()?),
            None if self.at_word("fn") => Member::Fn(self.fn_decl()?),
            None if self.at_word("use") => Member::Use(self.use_stmt()?),
            None if self.at_word("assume") => Member::Require(self.require(true)?),
            None if self.at_word("solve") => Member::Solve(self.solve()?),
            None if self.at_word("flow") => Member::Flow(self.flow()?),
            None => {
                let bail = self.unexpected("a statement");
                self.advise_about_this_word(STATEMENTS);
                return Err(bail);
            }
        };
        if inside_loop && member.is_declaration() {
            self.errors.push(
                Diagnostic::error(
                    "a parameter or state cannot be declared inside a loop",
                    member.span(),
                )
                .with_help("declare parameters and state at model level; a loop body computes"),
            );
            return Err(Bail);
        }
        if !inside_loop && member.needs_loop() {
            let what = if matches!(member, Member::Advance(_)) {
                "advance"
            } else {
                "watch"
            };
            self.errors.push(
                Diagnostic::error(
                    format!("`{what}` is only meaningful inside a loop"),
                    member.span(),
                )
                .with_help("wrap the statement in `loop steps { ... }`"),
            );
            return Err(Bail);
        }
        // A semicolon is an accepted, if unnecessary, statement end.
        if self.eat_punct(Punct::Semi) {
            return Ok(member);
        }
        if !self.at_newline() && !self.at_eof() && !self.at_punct(Punct::RBrace) {
            let kind = self.peek_kind().clone();
            self.errors.push(Diagnostic::error(
                format!("unexpected {} after the statement", kind.describe()),
                self.peek_span(),
            ));
            self.advise_about_this_word("statements are separated by line breaks or `;`");
            return Err(Bail);
        }
        Ok(member)
    }

    /// `unit` and domain bounds are ordinary expressions, so they reuse `expr`.
    fn annotated_unit(&mut self) -> Parsed<Option<Expr>> {
        if self.eat_punct(Punct::Colon) {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    /// `: m/s`, or a shape with or without a unit behind `of`: `: vector 3 of m/s`.
    fn annotated(&mut self) -> Parsed<(Option<ShapeSyntax>, Option<Expr>)> {
        if !self.eat_punct(Punct::Colon) {
            return Ok((None, None));
        }
        let Some(shape) = self.shape()? else {
            return Ok((None, Some(self.expr()?)));
        };
        if !self.at_word("of") {
            return Ok((Some(shape), None));
        }
        self.bump();
        Ok((Some(shape), Some(self.expr()?)))
    }

    /// `vector 3`, `matrix 2 by 3`, `symmetric 3`, `complex`, `complex vector 2`. A unit of that name there
    /// is none.
    fn shape(&mut self) -> Parsed<Option<ShapeSyntax>> {
        let start = self.peek_span();
        let complex = self.at_word("complex");
        if complex {
            self.bump();
        }
        let mut shape = ShapeSyntax {
            complex,
            dims: Vec::new(),
            symmetric: false,
            span: start,
        };
        if self.at_word("vector") {
            self.bump();
            shape.dims.push(self.side()?);
        } else if self.at_word("matrix") {
            self.bump();
            shape.dims.push(self.side()?);
            self.word("by", "a matrix has rows and columns: `matrix 2 by 3`")?;
            shape.dims.push(self.side()?);
        } else if self.at_word("symmetric") {
            self.bump();
            let size = self.side()?;
            shape.dims = vec![size.clone(), size];
            shape.symmetric = true;
        } else if !complex {
            return Ok(None);
        }
        shape.span = start.merge(self.look_behind());
        Ok(Some(shape))
    }

    fn input_decl(&mut self) -> Parsed<InputDecl> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let (shape, unit) = self.annotated()?;
        if !self.at_keyword(Keyword::In) {
            let comma = self.at_punct(Punct::Comma);
            let bail = self.unexpected("`in` followed by the domain");
            self.advise(if comma {
                "each input has a line of its own"
            } else {
                "an input has a range, `input x in [0, 1]`, or a few values, `in {0, 1}`"
            });
            return Err(bail);
        }
        self.bump();
        let domain = self.domain()?;
        let doc = self.optional_string();
        Ok(InputDecl {
            name,
            span: start.merge(name_span),
            unit,
            shape,
            domain,
            doc,
        })
    }

    /// `[lo, hi]` for a continuous range, `{a, b, c}` for a fixed set of settings.
    fn domain(&mut self) -> Parsed<DomainSyntax> {
        if self.at_punct(Punct::LBracket) || self.at_punct(Punct::LParen) {
            let (lo, hi, open) = self.range()?;
            return Ok(DomainSyntax::Interval { lo, hi, open });
        }
        if self.at_punct(Punct::LBrace) {
            self.bump();
            let mut items = vec![self.expr()?];
            while self.eat_punct(Punct::Comma) {
                items.push(self.expr()?);
            }
            self.expect_punct(Punct::RBrace)?;
            return Ok(DomainSyntax::Choices(items));
        }
        Err(self.unexpected("a domain: `[low, high]` or `{a, b, c}`"))
    }

    /// `[lo, hi]`, with a round bracket at an end that does not belong to it.
    fn range(&mut self) -> Parsed<(Expr, Expr, [bool; 2])> {
        let below = self.eat_punct(Punct::LParen);
        if !below {
            self.expect_punct(Punct::LBracket)?;
        }
        let lo = self.expr()?;
        self.expect_punct(Punct::Comma)?;
        let hi = self.expr()?;
        let above = self.eat_punct(Punct::RParen);
        if !above {
            self.expect_punct(Punct::RBracket)?;
        }
        Ok((lo, hi, [below, above]))
    }

    fn state_decl(&mut self) -> Parsed<StateDecl> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let (shape, leading) = self.annotated()?;
        self.expect_punct(Punct::Equals)?;
        let init = self.expr()?;
        let trailing = self.annotated_unit()?;
        let unit = match (leading, trailing) {
            (Some(_), Some(_)) => {
                self.errors.push(
                    Diagnostic::error(
                        format!("`{name}` has a unit annotation on both sides of the `=`"),
                        start.merge(init.span()),
                    )
                    .with_help("state is declared as `state name : unit = value`"),
                );
                return Err(Bail);
            }
            (l, t) => l.or(t),
        };
        Ok(StateDecl {
            name,
            span: start.merge(name_span),
            unit,
            shape,
            init,
            hidden: false,
        })
    }

    /// `output name`, optionally followed by `: unit`. No expression, and that is the whole point: a
    /// foreign model is one where the declaration stops at the name and its dimension because the
    /// arithmetic lives in another program.
    fn output_decl(&mut self) -> Parsed<crate::ast::OutputDecl> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let unit = self.annotated_unit()?;
        Ok(crate::ast::OutputDecl {
            name,
            span: start.merge(name_span),
            unit,
        })
    }

    fn let_decl(&mut self) -> Parsed<LetDecl> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let (shape, leading) = self.annotated()?;
        self.expect_punct(Punct::Equals)?;
        let value = self.expr()?;
        let trailing = self.annotated_unit()?;
        let unit = match (leading, trailing) {
            (Some(_), Some(_)) => {
                self.errors.push(Diagnostic::error(
                    format!("`{name}` has a unit annotation on both sides of the `=`"),
                    start.merge(value.span()),
                ));
                return Err(Bail);
            }
            (l, t) => l.or(t),
        };
        Ok(LetDecl {
            name,
            span: start.merge(name_span),
            unit,
            shape,
            value,
        })
    }

    /// `fn name(a : unit, b) : unit = expression`
    fn fn_decl(&mut self) -> Parsed<FnDecl> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        self.expect_punct(Punct::LParen)?;
        let mut params = Vec::new();
        while !self.at_punct(Punct::RParen) {
            if !params.is_empty() {
                self.expect_punct(Punct::Comma)?;
            }
            let (name, span) = self.expect_ident()?;
            let (shape, unit) = self.annotated()?;
            params.push(FnParam {
                name,
                span,
                unit,
                shape,
            });
        }
        self.bump();
        let (shape, leading) = self.annotated()?;
        self.expect_punct(Punct::Equals)?;
        let value = self.expr()?;
        let trailing = self.annotated_unit()?;
        Ok(FnDecl {
            name,
            span: start.merge(name_span),
            params,
            shape,
            unit: leading.or(trailing),
            value,
        })
    }

    fn advance(&mut self) -> Parsed<AdvanceStmt> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        self.expect_punct(Punct::Equals)?;
        let value = self.expr()?;
        Ok(AdvanceStmt {
            name,
            name_span,
            value,
            span: start.merge(name_span),
        })
    }

    fn loop_stmt(&mut self) -> Parsed<LoopStmt> {
        let start = self.bump().span;
        let counted = matches!(self.peek_kind(), TokenKind::Ident(_))
            && self.look(1).kind == TokenKind::Keyword(Keyword::In);
        let (index, trip) = if counted {
            let (name, span) = self.expect_ident()?;
            self.bump();
            let (from, to) = self.whole_range()?;
            (Some(LoopIndex { name, span, from }), to)
        } else {
            (None, self.expr()?)
        };
        self.expect_punct(Punct::LBrace)?;
        let mut body = Vec::new();
        loop {
            self.eat_newlines();
            if self.at_punct(Punct::RBrace) {
                break;
            }
            if self.at_eof() {
                let span = self.peek_span().merge(start);
                self.errors
                    .push(Diagnostic::error("this loop body is never closed", span));
                return Err(Bail);
            }
            let saved = self.depth;
            let member = match self.descend() {
                Ok(()) => self.member(true),
                Err(bail) => Err(bail),
            };
            self.depth = saved;
            match member {
                Ok(m) => body.push(m),
                Err(_) => self.recover(),
            }
        }
        let end = self.bump().span;
        Ok(LoopStmt {
            index,
            trip,
            span: start.merge(end),
            body,
        })
    }

    /// Can the token `ahead` places further on be the first one of a formula? Behind a name it cannot, so
    /// `if` is still a name in a model that has a quantity called that.
    fn begins_an_expression(&self, ahead: usize) -> bool {
        matches!(
            self.look(ahead).kind,
            TokenKind::Ident(_)
                | TokenKind::Number { .. }
                | TokenKind::Keyword(Keyword::Not | Keyword::True | Keyword::False)
                | TokenKind::Punct(Punct::LParen | Punct::Minus)
        )
    }

    /// `if c then a else b`, with the `if` read already.
    #[inline(never)]
    fn cases(&mut self, start: Span) -> Parsed<Expr> {
        let saved = self.depth;
        self.descend()?;
        let condition = self.or_expr()?;
        self.word("then", "`if x > 0 then a else b`")?;
        let then = self.or_expr()?;
        // The other side may stand on a line of its own.
        let here = self.i;
        self.eat_newlines();
        if !self.at_word("else") {
            self.i = here;
        }
        self.word("else", "a formula has a value in every case")?;
        self.eat_newlines();
        let other = self.or_expr()?;
        self.depth = saved;
        let span = start.merge(other.span());
        Ok(Expr::If {
            condition: Box::new(condition),
            then: Box::new(then),
            other: Box::new(other),
            span,
        })
    }

    fn word(&mut self, word: &str, help: &str) -> Parsed<()> {
        if self.at_word(word) {
            self.bump();
            self.eat_newlines_after(word);
            return Ok(());
        }
        let bail = self.unexpected(&format!("`{word}`"));
        if let Some(last) = self.errors.last_mut() {
            last.help = Some(help.to_string());
        }
        Err(bail)
    }

    /// Behind `then` the formula may begin on the next line.
    fn eat_newlines_after(&mut self, word: &str) {
        if word == "then" {
            self.eat_newlines();
        }
    }

    /// `1..n`, both ends included.
    fn whole_range(&mut self) -> Parsed<(Expr, Expr)> {
        let from = self.add_expr()?;
        self.expect_punct(Punct::DotDot)?;
        let to = self.add_expr()?;
        Ok((from, to))
    }

    /// `sum(k in 1..10 : 1 / k^2)`, with the name read already.
    #[inline(never)]
    fn series(&mut self, product: bool, start: Span) -> Parsed<Expr> {
        self.expect_punct(Punct::LParen)?;
        let (name, name_span) = self.expect_ident()?;
        self.bump();
        let (from, to) = self.whole_range()?;
        self.expect_punct(Punct::Colon)?;
        let mut body = self.expr()?;
        let end = self.expect_punct(Punct::RParen)?;
        let index = format!("{name}#{}", self.id());
        let own = Expr::Ident {
            name: index.clone(),
            span: name_span,
        };
        crate::expand::rename_in(&mut body, &name, &own);
        Ok(Expr::Series {
            product,
            index,
            from: Box::new(from),
            to: Box::new(to),
            body: Box::new(body),
            span: start.merge(end),
        })
    }

    /// `watch energy = 0.5*k*x*x` names the traced quantity; `watch energy` traces the value of an
    /// existing expression. The two forms are told apart by what follows the first identifier.
    fn watch(&mut self) -> Parsed<WatchStmt> {
        let start = self.bump().span;
        let named = if matches!(self.peek_kind(), TokenKind::Ident(_)) {
            let mark = self.i;
            let name = self.expect_ident()?.0;
            if self.at_punct(Punct::Equals) {
                self.bump();
                Some(name)
            } else {
                // It was the start of an expression, not a binding name.
                self.i = mark;
                None
            }
        } else {
            None
        };
        let value = self.expr()?;
        let span = start.merge(value.span());
        Ok(WatchStmt {
            name: named,
            value,
            span,
        })
    }

    /// The span of the token that was read last.
    fn look_behind(&self) -> Span {
        self.toks
            .get(self.i.saturating_sub(1))
            .map_or_else(|| self.peek_span(), |t| t.span)
    }

    fn at_word(&self, word: &str) -> bool {
        matches!(self.peek_kind(), TokenKind::Ident(n) if n == word)
    }

    /// `flow <duration> [in <n> steps] { ... }`, where each line is a `let` or the rate of a state.
    fn flow(&mut self) -> Parsed<FlowStmt> {
        const DEFAULT_STEPS: u32 = 1000;
        let start = self.bump().span;
        let duration = self.expr()?;
        let mut steps = DEFAULT_STEPS;
        if self.at_keyword(Keyword::In) {
            self.bump();
            steps = match *self.peek_kind() {
                TokenKind::Number { value, int: true } if (1.0..=1e6).contains(&value) => {
                    value as u32
                }
                _ => return Err(self.unexpected("a number of steps, up to a million")),
            };
            self.bump();
            if !self.at_word("steps") {
                return Err(self.unexpected("`steps`"));
            }
            self.bump();
        }
        self.expect_punct(Punct::LBrace)?;
        let mut body = Vec::new();
        loop {
            self.eat_newlines();
            if self.at_punct(Punct::RBrace) {
                break;
            }
            if self.at_keyword(Keyword::Let) {
                body.push(FlowLine::Let(self.let_decl()?));
                continue;
            }
            let (name, name_span) = self.expect_ident()?;
            if !self.at_punct(Punct::Prime) {
                return Err(
                    self.unexpected("`'`, as in `x' = v`: a flow says how fast a state changes")
                );
            }
            self.bump();
            self.expect_punct(Punct::Equals)?;
            let value = self.expr()?;
            body.push(FlowLine::Rate {
                name,
                name_span,
                value,
            });
        }
        let end = self.bump().span;
        Ok(FlowStmt {
            duration,
            steps,
            body,
            span: start.merge(end),
        })
    }

    fn solve(&mut self) -> Parsed<SolveStmt> {
        let start = self.bump().span;
        let mut unknowns = vec![self.unknown()?];
        while self.at_punct(Punct::Comma) {
            if unknowns.len() >= MOST_UNKNOWNS {
                return Err(
                    self.unexpected("`:` and the equations: at most three unknowns are solved for")
                );
            }
            self.bump();
            unknowns.push(self.unknown()?);
        }
        self.expect_punct(Punct::Colon)?;
        let mut equations = Vec::with_capacity(unknowns.len());
        loop {
            let lhs = self.expr()?;
            self.expect_punct(Punct::Equals)?;
            equations.push((lhs, self.expr()?));
            if equations.len() >= unknowns.len() {
                break;
            }
            if !self.at_punct(Punct::Comma) {
                return Err(
                    self.unexpected("`,` and another equation: there are as many as unknowns")
                );
            }
            self.bump();
        }
        let mut span = start;
        if let Some((_, rhs)) = equations.last() {
            span = start.merge(rhs.span());
        }
        let mut count = 1;
        if self.at_word("has") {
            self.bump();
            let most = if unknowns.len() > 1 { 8.0 } else { 100.0 };
            count = match *self.peek_kind() {
                TokenKind::Number { value, int: true } if value <= most => value as u32,
                _ if unknowns.len() > 1 => {
                    return Err(self.unexpected("how many solutions there are, up to 8"));
                }
                _ => return Err(self.unexpected("how many solutions there are, up to 100")),
            };
            self.bump();
            if !(self.at_word("solutions") || self.at_word("solution")) {
                return Err(self.unexpected("`solutions`"));
            }
            self.bump();
        }
        let doc = self.optional_string();
        Ok(SolveStmt {
            unknowns,
            equations,
            count,
            doc,
            span,
        })
    }

    fn unknown(&mut self) -> Parsed<Unknown> {
        let (name, name_span) = self.expect_ident()?;
        let unit = self.annotated_unit()?;
        if !self.at_keyword(Keyword::In) {
            return Err(self.unexpected("`in` followed by the range to look in"));
        }
        self.bump();
        let DomainSyntax::Interval {
            lo,
            hi,
            open: [false, false],
        } = self.domain()?
        else {
            return Err(self.unexpected("a range `[low, high]` to look in, with both ends in it"));
        };
        Ok(Unknown {
            name,
            name_span,
            unit,
            lo,
            hi,
        })
    }

    /// `use heron_formula`, or `use "parts/beam.ap"` for the model `beam` in that file.
    fn use_stmt(&mut self) -> Parsed<UseStmt> {
        let start = self.bump().span;
        let end = self.peek_span();
        if let Some(path) = self.optional_string() {
            let file = path.rsplit(['/', '\\']).next().unwrap_or_default();
            let name = file.strip_suffix(".ap").unwrap_or(file).replace('-', "_");
            return Ok(UseStmt {
                name,
                path: Some(path),
                span: start.merge(end),
            });
        }
        let (name, _) = self.expect_ident()?;
        Ok(UseStmt {
            name,
            path: None,
            span: start.merge(end),
        })
    }

    /// What a rule says. `a implies b` is `not a or b`, and binds less than everything else.
    fn rule(&mut self) -> Parsed<Expr> {
        let mut all = vec![self.expr()?];
        let mut steps = 0;
        while self.at_word("implies") {
            self.bump();
            self.chain_step(&mut steps)?;
            all.push(self.expr()?);
        }
        let mut out = all.pop().ok_or(Bail)?;
        while let Some(premise) = all.pop() {
            let span = premise.span();
            let whole = span.merge(out.span());
            let not = Expr::Unary {
                op: UnOp::Not,
                expr: Box::new(premise),
                span,
            };
            out = Expr::Binary {
                op: BinOp::Or,
                lhs: Box::new(not),
                rhs: Box::new(out),
                span: whole,
            };
        }
        Ok(out)
    }

    /// `require <rule> [within <number>] [\"doc\"]`, plus the `in [lo, hi]` form. And `assume`, which is
    /// written the same way.
    fn require(&mut self, assumed: bool) -> Parsed<RequireStmt> {
        let start = self.bump().span;
        if matches!(self.peek_kind(), TokenKind::Str(_)) {
            let bail = self.unexpected("the rule itself");
            self.advise("a sentence about a rule comes after it: require speed > 0 \"it moves\"");
            return Err(bail);
        }
        let value = self.rule()?;
        if self.at_punct(Punct::Equals) {
            let bail = self.unexpected("a comparison");
            self.advise("`=` gives a name to a value; that two numbers are the same is `==`");
            return Err(bail);
        }
        let kind = if self.at_keyword(Keyword::In) {
            self.bump();
            let (lo, hi, open) = self.range()?;
            RequireKind::InRange {
                value,
                lo,
                hi,
                open,
            }
        } else {
            let tolerance = if matches!(self.peek_kind(), TokenKind::Ident(n) if n == "within") {
                self.bump();
                Some(self.expr()?)
            } else {
                None
            };
            // A requirement is a boolean expression. These are the shapes that qualify; the
            // checker decides what each one means.
            let boolean_shape = match &value {
                Expr::Compare { .. }
                | Expr::Unary { .. }
                | Expr::Binary {
                    op: BinOp::And | BinOp::Or,
                    ..
                } => true,
                Expr::Call { func, .. } => matches!(
                    func.as_str(),
                    "finite" | "positive_definite" | "positive_semidefinite"
                ),
                _ => false,
            };
            if !boolean_shape {
                self.errors.push(
                    Diagnostic::error(
                        "a require needs a comparison, `in [lo, hi]`, or finite(...)",
                        start.merge(value.span()),
                    )
                    .with_help("for example: require energy >= 0"),
                );
                return Err(Bail);
            }
            if tolerance.is_some() && !matches!(value, Expr::Compare { .. }) {
                self.errors.push(
                    Diagnostic::error(
                        "`within` belongs to a single comparison, not a compound requirement",
                        value.span(),
                    )
                    .with_help("write one requirement per line"),
                );
                return Err(Bail);
            }
            RequireKind::Predicate { value, tolerance }
        };
        let doc = self.optional_string();
        let span = start.merge(kind.span());
        Ok(RequireStmt {
            kind,
            assumed,
            span,
            doc,
        })
    }

    fn comparison_here(&self) -> Option<CmpSyntax> {
        let p = match self.peek_kind() {
            TokenKind::Punct(p) => *p,
            _ => return None,
        };
        Some(match p {
            Punct::Lt => CmpSyntax::Lt,
            Punct::Le => CmpSyntax::Le,
            Punct::Gt => CmpSyntax::Gt,
            Punct::Ge => CmpSyntax::Ge,
            Punct::Eq => CmpSyntax::Eq,
            Punct::Ne => CmpSyntax::Ne,
            Punct::Approx => CmpSyntax::Approx,
            _ => return None,
        })
    }

    /// `check scales_as(range wrt velocity, 2)` and its four siblings.
    ///
    /// One arm per relation: the shapes differ enough that a shared prologue would hide more than
    /// it saves.
    #[expect(clippy::too_many_lines)]
    fn check(&mut self) -> Parsed<CheckStmt> {
        let start = self.bump().span;
        let (name, name_span) = self.expect_ident()?;
        let relation = match name.as_str() {
            "monotone_up" | "monotone_down" => {
                let dir = if name == "monotone_up" {
                    MonotoneDir::Up
                } else {
                    MonotoneDir::Down
                };
                self.expect_punct(Punct::LParen)?;
                let (out, out_span) = self.expect_ident()?;
                self.expect_wrt()?;
                let (wrt, wrt_span) = self.expect_ident()?;
                self.expect_punct(Punct::RParen)?;
                RelationSyntax::Monotone {
                    out,
                    out_span,
                    wrt,
                    wrt_span,
                    dir,
                }
            }
            "scales_as" => {
                self.expect_punct(Punct::LParen)?;
                let (out, out_span) = self.expect_ident()?;
                self.expect_wrt()?;
                let (wrt, wrt_span) = self.expect_ident()?;
                self.expect_punct(Punct::Comma)?;
                let power = self.expr()?;
                self.expect_punct(Punct::RParen)?;
                RelationSyntax::ScalesAs {
                    out,
                    out_span,
                    wrt,
                    wrt_span,
                    power,
                }
            }
            "lipschitz" => {
                self.expect_punct(Punct::LParen)?;
                let (out, out_span) = self.expect_ident()?;
                self.expect_wrt()?;
                let (wrt, wrt_span) = self.expect_ident()?;
                self.expect_punct(Punct::Comma)?;
                let bound = self.expr()?;
                self.expect_punct(Punct::RParen)?;
                RelationSyntax::Lipschitz {
                    out,
                    out_span,
                    wrt,
                    wrt_span,
                    bound,
                }
            }
            "symmetric" => {
                self.expect_punct(Punct::LParen)?;
                let (out, out_span) = self.expect_ident()?;
                self.expect_wrt()?;
                self.expect_punct(Punct::LParen)?;
                let (a, _) = self.expect_ident()?;
                self.expect_punct(Punct::Comma)?;
                let (b, b_span) = self.expect_ident()?;
                self.expect_punct(Punct::RParen)?;
                self.expect_punct(Punct::RParen)?;
                RelationSyntax::Symmetric {
                    out,
                    out_span,
                    a,
                    b,
                    b_span,
                }
            }
            "conserved" => {
                self.expect_punct(Punct::LParen)?;
                let (what, what_span) = self.expect_ident()?;
                let tolerance = if self.eat_punct(Punct::Comma) {
                    Some(self.expr()?)
                } else {
                    None
                };
                self.expect_punct(Punct::RParen)?;
                RelationSyntax::Conserved {
                    what,
                    what_span,
                    tolerance,
                }
            }
            other => {
                self.errors.push(
                    Diagnostic::error(
                        format!("`{other}` is not a relation APORIA checks"),
                        name_span,
                    )
                    .with_help(
                        "the relations are monotone_up, monotone_down, scales_as, symmetric, \
                         conserved and lipschitz",
                    ),
                );
                return Err(Bail);
            }
        };
        let doc = self.optional_string();
        let last = self.toks[(self.i - 1).min(self.toks.len() - 1)].span;
        Ok(CheckStmt {
            relation,
            span: start.merge(last),
            doc,
        })
    }

    /// `wrt` only appears inside a relation, where forgetting it is the commonest mistake.
    fn expect_wrt(&mut self) -> Parsed<Span> {
        if self.at_keyword(Keyword::Wrt) {
            Ok(self.bump().span)
        } else {
            Err(self.unexpected("`wrt <parameter>`"))
        }
    }

    // ------------------------------------------------------------- expressions

    fn expr(&mut self) -> Parsed<Expr> {
        let saved = self.depth;
        self.descend()?;
        let mut parsed = self.or_expr();
        if self.at_word("to")
            && let Ok(e) = parsed
        {
            parsed = self.converted(e);
        }
        self.depth = saved;
        parsed
    }

    /// `expression to unit`, which binds looser than every operator.
    #[inline(never)]
    fn converted(&mut self, e: Expr) -> Parsed<Expr> {
        self.bump();
        let unit = self.mul_expr()?;
        let span = e.span().merge(unit.span());
        Ok(Expr::Convert {
            id: self.id(),
            expr: Box::new(e),
            unit: Box::new(unit),
            span,
        })
    }

    /// The unit behind a number: `9.81 m/s^2`, `4 J/(mol*K)`, or nothing.
    ///
    /// It has no space inside. `2 m / t` divides by a quantity, and `2 m/s` is a speed; a `/` belongs to
    /// the unit only when it stands close and the name of a unit follows it.
    #[inline(never)]
    fn unit_of_a_number(&mut self) -> Parsed<Option<Expr>> {
        let per_unit = matches!(self.peek_kind(), TokenKind::Number { value, int: true } if *value == 1.0)
            && self.look(1).kind == TokenKind::Punct(Punct::Slash)
            && self.close(1)
            && self.close(2)
            && matches!(&self.look(2).kind, TokenKind::Ident(n) if units::is_known(n));
        if per_unit {
            // `50 1/s`: two numbers next to each other can mean nothing else.
            let span = self.bump().span;
            let value = LitValue::Number {
                value: 1.0,
                int: true,
            };
            return self.rest_of_a_unit(Expr::Lit { value, span }).map(Some);
        }
        let TokenKind::Ident(name) = self.peek_kind().clone() else {
            return Ok(None);
        };
        if ["to", "within", "steps", "has", "then", "else", "implies"].contains(&name.as_str()) {
            return Ok(None);
        }
        if !units::is_known(&name) {
            let span = self.peek_span();
            let help = if ["i", "j"].contains(&name.as_str()) {
                "the imaginary unit is `complex(0, 1)`, and an input is declared `input z : complex`"
                    .to_string()
            } else {
                match crate::lower::nearest(&name, units::names()) {
                    Some(near) => format!("did you mean `{near}`? For a product write `* {name}`"),
                    None => {
                        format!("a number is followed by its unit; for a product write `* {name}`")
                    }
                }
            };
            self.errors
                .push(Diagnostic::error(format!("`{name}` is not a unit"), span).with_help(help));
            return Err(Bail);
        }
        let unit = self.unit_factor()?;
        self.rest_of_a_unit(unit).map(Some)
    }

    /// What follows the first name of a unit without a space.
    fn rest_of_a_unit(&mut self, mut unit: Expr) -> Parsed<Expr> {
        loop {
            let op = if self.at_punct(Punct::Star) {
                BinOp::Mul
            } else if self.at_punct(Punct::Slash) {
                BinOp::Div
            } else {
                break;
            };
            let next = match &self.look(1).kind {
                TokenKind::Ident(n) => units::is_known(n),
                TokenKind::Punct(Punct::LParen) => {
                    matches!(&self.look(2).kind, TokenKind::Ident(n) if units::is_known(n))
                }
                _ => false,
            };
            if !(next && self.close(0) && self.close(1)) {
                break;
            }
            self.bump();
            let rhs = if self.at_punct(Punct::LParen) {
                self.bump();
                let inner = self.mul_expr()?;
                self.expect_punct(Punct::RParen)?;
                inner
            } else {
                self.unit_factor()?
            };
            let span = unit.span().merge(rhs.span());
            unit = Expr::Binary {
                op,
                lhs: Box::new(unit),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(unit)
    }

    /// A name with an exponent, `s^2`.
    fn unit_factor(&mut self) -> Parsed<Expr> {
        let (name, span) = self.expect_ident()?;
        let base = Expr::Ident { name, span };
        if !(self.at_punct(Punct::Caret) && self.close(0)) {
            return Ok(base);
        }
        self.bump();
        let exponent = self.unary_expr()?;
        let span = span.merge(exponent.span());
        Ok(Expr::Binary {
            op: BinOp::Pow,
            lhs: Box::new(base),
            rhs: Box::new(exponent),
            span,
        })
    }

    fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }

    /// The token `ahead` places further on.
    fn look(&self, ahead: usize) -> &Token {
        &self.toks[(self.i + ahead).min(self.toks.len() - 1)]
    }

    /// Does the token `ahead` places further on follow the one before it without a space?
    fn close(&self, ahead: usize) -> bool {
        let at = self.i + ahead;
        at > 0 && self.toks[at - 1].span.end == self.look(ahead).span.start
    }

    fn or_expr(&mut self) -> Parsed<Expr> {
        let mut lhs = self.and_expr()?;
        let mut steps = left_edge(&lhs);
        while self.at_keyword(Keyword::Or) {
            let op_span = self.bump().span;
            self.chain_step(&mut steps)?;
            let rhs = self.and_expr()?;
            let span = lhs.span().merge(rhs.span()).merge(op_span);
            lhs = Expr::Binary {
                op: BinOp::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn and_expr(&mut self) -> Parsed<Expr> {
        let mut lhs = self.cmp_expr()?;
        let mut steps = left_edge(&lhs);
        while self.at_keyword(Keyword::And) {
            let op_span = self.bump().span;
            self.chain_step(&mut steps)?;
            let rhs = self.cmp_expr()?;
            let span = lhs.span().merge(rhs.span()).merge(op_span);
            lhs = Expr::Binary {
                op: BinOp::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    /// `a < b <= c` is what it is in mathematics, `a < b and b <= c`. Only comparisons that go the same way
    /// chain: `a < b > c` says nothing about `a` and `c`, and is refused.
    fn cmp_expr(&mut self) -> Parsed<Expr> {
        let lhs = self.add_expr()?;
        let Some(cmp) = self.comparison_here() else {
            return Ok(lhs);
        };
        let op_span = self.bump().span;
        let rhs = self.add_expr()?;
        let span = lhs.span().merge(rhs.span()).merge(op_span);
        let first = Expr::Compare {
            cmp,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            span,
        };
        if self.comparison_here().is_some() {
            return self.chained(first, cmp);
        }
        Ok(first)
    }

    /// The rest of `a < b <= c`. Apart from the common case, which is on the stack once per bracket.
    #[inline(never)]
    fn chained(&mut self, first: Expr, cmp: CmpSyntax) -> Parsed<Expr> {
        let Expr::Compare { rhs, .. } = &first else {
            return Ok(first);
        };
        let mut last = (**rhs).clone();
        let mut out = first;
        let mut steps = 0;
        while let Some(next) = self.comparison_here() {
            if direction(cmp).is_none() || direction(cmp) != direction(next) {
                let span = self.peek_span();
                self.errors.push(
                    Diagnostic::error("these two comparisons do not go the same way", span)
                        .with_help("write them one by one: `a < b and b != c`"),
                );
                return Err(Bail);
            }
            self.bump();
            self.chain_step(&mut steps)?;
            let rhs = self.add_expr()?;
            let span = last.span().merge(rhs.span());
            let link = Expr::Compare {
                cmp: next,
                lhs: Box::new(std::mem::replace(&mut last, rhs.clone())),
                rhs: Box::new(rhs),
                span,
            };
            let span = out.span().merge(link.span());
            out = Expr::Binary {
                op: BinOp::And,
                lhs: Box::new(out),
                rhs: Box::new(link),
                span,
            };
        }
        Ok(out)
    }

    fn add_expr(&mut self) -> Parsed<Expr> {
        let mut lhs = self.mul_expr()?;
        let mut steps = left_edge(&lhs);
        loop {
            let op = if self.at_punct(Punct::Plus) {
                Some(BinOp::Add)
            } else if self.at_punct(Punct::Minus) {
                Some(BinOp::Sub)
            } else {
                None
            };
            let Some(op) = op else { break };
            let op_span = self.bump().span;
            self.chain_step(&mut steps)?;
            let rhs = self.mul_expr()?;
            let span = lhs.span().merge(rhs.span()).merge(op_span);
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn mul_expr(&mut self) -> Parsed<Expr> {
        let mut lhs = self.unary_expr()?;
        let mut steps = left_edge(&lhs);
        loop {
            let op = if self.at_punct(Punct::Star) {
                Some(BinOp::Mul)
            } else if self.at_punct(Punct::Slash) {
                Some(BinOp::Div)
            } else if self.at_punct(Punct::Percent) {
                Some(BinOp::Rem)
            } else {
                None
            };
            let Some(op) = op else { break };
            let op_span = self.bump().span;
            self.chain_step(&mut steps)?;
            let rhs = self.unary_expr()?;
            let span = lhs.span().merge(rhs.span()).merge(op_span);
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }
        Ok(lhs)
    }

    fn unary_expr(&mut self) -> Parsed<Expr> {
        let saved = self.depth;
        let parsed = self.unary_expr_inner();
        self.depth = saved;
        parsed
    }

    fn unary_expr_inner(&mut self) -> Parsed<Expr> {
        if self.at_punct(Punct::Minus) {
            let span = self.bump().span;
            self.descend()?;
            let mut inner = self.unary_expr_inner()?;
            let full = span.merge(inner.span());
            // `-5 km` is one number.
            if let Expr::Quantity { value, span, .. } = &mut inner {
                *value = -*value;
                *span = full;
                return Ok(inner);
            }
            return Ok(Expr::Unary {
                op: UnOp::Neg,
                expr: Box::new(inner),
                span: full,
            });
        }
        if self.at_keyword(Keyword::Not) {
            let span = self.bump().span;
            self.descend()?;
            let inner = self.unary_expr_inner()?;
            let full = span.merge(inner.span());
            return Ok(Expr::Unary {
                op: UnOp::Not,
                expr: Box::new(inner),
                span: full,
            });
        }
        self.power_expr()
    }

    /// `^` binds tighter than unary minus on its left, so `-x^2` is `-(x^2)` as a scientist writes
    /// it, and `2^-1` is still accepted.
    /// The length of a side. The word behind it is not its unit, as it would be in `2 m`.
    fn side(&mut self) -> Parsed<Expr> {
        let span = self.peek_span();
        if let TokenKind::Number { value, int } = self.peek_kind().clone() {
            self.bump();
            return Ok(Expr::Lit {
                value: LitValue::Number { value, int },
                span,
            });
        }
        self.atom()
    }

    fn power_expr(&mut self) -> Parsed<Expr> {
        let mut base = self.atom()?;
        while self.at_punct(Punct::LBracket) {
            self.bump();
            let mut indices = vec![self.expr()?];
            while self.eat_punct(Punct::Comma) {
                indices.push(self.expr()?);
            }
            let close = self.expect_punct(Punct::RBracket)?;
            self.descend()?;
            base = Expr::Index {
                span: base.span().merge(close),
                base: Box::new(base),
                indices,
            };
        }
        if self.eat_punct(Punct::Caret) {
            let op_span = self.peek_span();
            let saved = self.depth;
            self.descend()?;
            let exponent = self.unary_expr()?;
            self.depth = saved;
            let span = base.span().merge(exponent.span()).merge(op_span);
            return Ok(Expr::Binary {
                op: BinOp::Pow,
                lhs: Box::new(base),
                rhs: Box::new(exponent),
                span,
            });
        }
        Ok(base)
    }

    fn atom(&mut self) -> Parsed<Expr> {
        let span = self.peek_span();
        match self.peek_kind().clone() {
            TokenKind::Number { value, int } => {
                self.bump();
                if let Some(unit) = self.unit_of_a_number()? {
                    let span = span.merge(unit.span());
                    return Ok(Expr::Quantity {
                        id: self.id(),
                        value,
                        unit: Box::new(unit),
                        span,
                    });
                }
                Ok(Expr::Lit {
                    value: LitValue::Number { value, int },
                    span,
                })
            }
            TokenKind::Punct(Punct::LBracket) => {
                self.bump();
                self.descend()?;
                let mut items = vec![self.expr()?];
                while self.eat_punct(Punct::Comma) {
                    items.push(self.expr()?);
                }
                let close = self.expect_punct(Punct::RBracket)?;
                Ok(Expr::Array {
                    items,
                    span: span.merge(close),
                })
            }
            TokenKind::Keyword(Keyword::True | Keyword::False) => {
                let value = matches!(self.bump().kind, TokenKind::Keyword(Keyword::True));
                Ok(Expr::Lit {
                    value: LitValue::Bool(value),
                    span,
                })
            }
            TokenKind::Punct(Punct::LParen) => {
                self.bump();
                let inner = self.expr()?;
                self.expect_punct(Punct::RParen)?;
                Ok(inner)
            }
            TokenKind::Ident(name) if name == "if" && self.begins_an_expression(1) => {
                self.bump();
                self.cases(span)
            }
            TokenKind::Ident(name) => {
                self.bump();
                if (name == "sum" || name == "product")
                    && self.at_punct(Punct::LParen)
                    && self.look(2).kind == TokenKind::Keyword(Keyword::In)
                {
                    return self.series(name == "product", span);
                }
                if self.at_punct(Punct::LParen) {
                    return self.call(name, span);
                }
                Ok(Expr::Ident { name, span })
            }
            _ => Err(self.unexpected("a number, a name or `(`")),
        }
    }

    fn call(&mut self, func: String, name_span: Span) -> Parsed<Expr> {
        let open = self.expect_punct(Punct::LParen)?;
        let mut args = Vec::new();
        if !self.at_punct(Punct::RParen) {
            args.push(self.expr()?);
            while self.eat_punct(Punct::Comma) {
                args.push(self.expr()?);
            }
        }
        let close = self.expect_punct(Punct::RParen)?;
        let own = self.toks.windows(2).any(|w| {
            matches!(&w[0].kind, TokenKind::Ident(k) if k == "fn")
                && matches!(&w[1].kind, TokenKind::Ident(n) if *n == func)
        });
        let arity = builtins::lookup(&func)
            .map(|f| f.arity)
            .or_else(|| crate::shapes::operation(&func).filter(|_| !own));
        if let Some(arity) = arity
            && arity != args.len()
        {
            self.errors.push(
                Diagnostic::error(
                    format!(
                        "`{func}` takes {arity} argument{}, found {}",
                        if arity == 1 { "" } else { "s" },
                        args.len()
                    ),
                    name_span.merge(open).merge(close),
                )
                .with_help("the builtins are listed in the language reference"),
            );
            return Err(Bail);
        }
        // Whether `beam.area` is one is known when the other models have been read.
        if arity.is_none() && !own && !func.contains('.') {
            let mut found = Diagnostic::error(
                format!("`{func}` is not a function APORIA knows"),
                name_span,
            );
            found.help = builtins::meant(&func);
            self.errors.push(found);
            return Err(Bail);
        }
        let span = name_span.merge(open).merge(close);
        Ok(Expr::Call {
            func,
            func_span: name_span,
            args,
            span,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    use crate::span::Source;

    /// Lex and parse, failing the test if either stage produced an error.
    fn model(text: &str) -> AstModel {
        let src = Source::new("t.ap", text);
        let mut d = Diagnostics::new();
        let toks = lex(&src, &mut d).unwrap_or_else(|| panic!("lex: {d}"));
        parse(&toks, &mut d).unwrap_or_else(|| panic!("parse: {d}"))
    }

    /// Parse expecting failure, and return every message in order.
    fn messages(text: &str) -> Vec<String> {
        let src = Source::new("t.ap", text);
        let mut d = Diagnostics::new();
        if let Some(toks) = lex(&src, &mut d) {
            parse(&toks, &mut d);
        }
        d.items
            .iter()
            .map(|x| match &x.help {
                Some(h) => format!("{} {}", x.message, h),
                None => x.message.clone(),
            })
            .collect()
    }

    fn members(text: &str) -> Vec<Member> {
        model(&format!("model x \"\" {{\n{text}\n}}\n")).members
    }

    fn one(text: &str) -> Member {
        let mut ms = members(text);
        assert_eq!(ms.len(), 1, "{ms:?}");
        ms.remove(0)
    }

    #[test]
    fn an_output_declaration_parses_without_an_expression() {
        // The shape is the feature: `output` carries a name and optionally a unit, and stops there.
        // If the parser ever swallowed an expression after it, a foreign model could quietly grow
        // equations that no program is bound to.
        let Member::Output(d) = one("output deflection : mm") else {
            panic!("expected an output declaration");
        };
        assert_eq!(d.name, "deflection");
        assert!(d.unit.is_some());
        let Member::Output(plain) = one("output deflection") else {
            panic!("expected an output declaration");
        };
        assert_eq!(plain.name, "deflection");
        assert!(plain.unit.is_none(), "{plain:?}");
    }

    #[test]
    fn a_minimal_model_parses() {
        let m = model("model tiny \"doc\" {\n}\n");
        assert_eq!(m.name, "tiny");
        assert_eq!(m.doc.as_deref(), Some("doc"));
        assert_eq!(m.members, Vec::new(), "a bare model has no members");
    }

    #[test]
    fn input_takes_a_unit_and_a_domain() {
        let Member::Input(d) = one("input velocity : m/s in [0, 1000]") else {
            panic!("not an input");
        };
        assert_eq!(d.name, "velocity");
        assert!(d.unit.is_some());
        match d.domain {
            DomainSyntax::Interval { lo, hi, .. } => {
                assert!(
                    matches!(
                        lo,
                        Expr::Lit {
                            value: LitValue::Number {
                                value: 0.0,
                                int: true
                            },
                            ..
                        }
                    ),
                    "{lo:?}"
                );
                assert!(hi.span().end > lo.span().start);
            }
            DomainSyntax::Choices(v) => panic!("expected an interval, got {} choices", v.len()),
        }
    }

    #[test]
    fn a_choices_domain_is_a_set_of_expressions() {
        let Member::Input(d) = one("input scheme in {1, 2, 3}") else {
            panic!()
        };
        match d.domain {
            DomainSyntax::Choices(v) => assert_eq!(v.len(), 3),
            DomainSyntax::Interval { .. } => panic!("expected a choice set, got an interval"),
        }
    }

    #[test]
    fn a_domain_bound_may_be_an_expression() {
        let Member::Input(d) = one("input angle : rad in [0, pi/2]") else {
            panic!()
        };
        match d.domain {
            DomainSyntax::Interval { hi, .. } => {
                assert!(matches!(hi, Expr::Binary { op: BinOp::Div, .. }), "{hi:?}");
            }
            DomainSyntax::Choices(v) => panic!("expected an interval, got {} choices", v.len()),
        }
    }

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        let e = match one("let y = 1 + 2 * 3") {
            Member::Let(d) => d.value,
            other => panic!("{other:?}"),
        };
        let Expr::Binary { op, lhs, rhs, .. } = &e else {
            panic!()
        };
        assert_eq!(*op, BinOp::Add);
        assert!(matches!(**lhs, Expr::Lit { .. }));
        assert!(matches!(**rhs, Expr::Binary { op: BinOp::Mul, .. }));
    }

    #[test]
    fn exponentiation_is_right_associative() {
        let e = match one("let y = 2 ^ 3 ^ 2") {
            Member::Let(d) => d.value,
            other => panic!("{other:?}"),
        };
        let Expr::Binary { rhs, .. } = &e else {
            panic!()
        };
        assert!(
            matches!(**rhs, Expr::Binary { op: BinOp::Pow, .. }),
            "2^(3^2)"
        );
    }

    #[test]
    fn unary_minus_binds_looser_than_exponent() {
        // A scientist writing `-x^2` means `-(x^2)`; the other reading is a notation error.
        let e = match one("let y = -x^2") {
            Member::Let(d) => d.value,
            other => panic!("{other:?}"),
        };
        let Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } = &e
        else {
            panic!("{e:?}")
        };
        assert!(matches!(**expr, Expr::Binary { op: BinOp::Pow, .. }));
    }

    #[test]
    fn an_exponent_may_be_negative() {
        let e = match one("let y = 2 ^ -1") {
            Member::Let(d) => d.value,
            other => panic!("{other:?}"),
        };
        let Expr::Binary {
            op: BinOp::Pow,
            rhs,
            ..
        } = &e
        else {
            panic!("{e:?}")
        };
        assert!(matches!(**rhs, Expr::Unary { op: UnOp::Neg, .. }));
    }

    #[test]
    fn only_comparisons_that_go_the_same_way_chain() {
        let Member::Require(rule) = one("require 0 < 1 <= 2") else {
            panic!("a rule")
        };
        let RequireKind::Predicate { value, .. } = &rule.kind else {
            panic!("a predicate")
        };
        assert!(matches!(value, Expr::Binary { op: BinOp::And, .. }));
        for text in [
            "require 0 < 1 > 0",
            "require 1 != 2 != 3",
            "require 1 < 2 == 2",
        ] {
            let found = messages(&format!("model m {{\n{text}\n}}\n"));
            assert!(found[0].contains("do not go the same way"), "{found:?}");
        }
    }

    #[test]
    fn and_or_are_expressions_not_statements() {
        let r = match one("require a > 0 and b > 0") {
            Member::Require(s) => s.kind,
            other => panic!("{other:?}"),
        };
        match r {
            RequireKind::Predicate { value, .. } => {
                assert!(
                    matches!(value, Expr::Binary { op: BinOp::And, .. }),
                    "{value:?}"
                );
            }
            RequireKind::InRange { .. } => panic!("expected a predicate, got a range"),
        }
    }

    #[test]
    fn require_accepts_predicate_and_range_forms() {
        let pred = match one("require finite(range)") {
            Member::Require(s) => s.kind,
            _ => unreachable!(),
        };
        assert!(matches!(pred, RequireKind::Predicate { .. }), "{pred:?}");
        let rng = match one("require range in [0, 1000]") {
            Member::Require(s) => s.kind,
            _ => unreachable!(),
        };
        assert!(matches!(rng, RequireKind::InRange { .. }), "{rng:?}");
    }

    #[test]
    fn approximate_requirement_can_carry_a_tolerance() {
        let k = match one("require energy ~ 1 within 1e-6") {
            Member::Require(s) => s.kind,
            _ => unreachable!(),
        };
        match k {
            RequireKind::Predicate {
                value: Expr::Compare { cmp, .. },
                tolerance: Some(t),
                ..
            } => {
                assert_eq!(cmp, CmpSyntax::Approx);
                assert!(matches!(t, Expr::Lit { .. }), "{t:?}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_equation_says_what_is_unknown_where_and_how_often() {
        let Member::Solve(s) = one("solve x : m in [0, 2] : x ^ 2 = 2") else {
            panic!()
        };
        assert_eq!((s.unknowns[0].name.as_str(), s.count), ("x", 1));
        let Member::Solve(s) = one("solve x in [0, 2] : x ^ 2 = 2 has 0 solutions \"none\"") else {
            panic!()
        };
        assert_eq!((s.count, s.doc.as_deref()), (0, Some("none")));
        // The word is still free for a name.
        assert!(matches!(one("let solve = 3"), Member::Let(_)));
    }

    #[test]
    fn state_let_and_advance_are_distinguished() {
        assert!(matches!(one("state x : m = 1.0"), Member::State(_)));
        assert!(matches!(one("let v = x / dt"), Member::Let(_)));
        let Member::Loop(l) = one("loop 10 {\n advance x = x + 1\n}") else {
            panic!()
        };
        assert!(matches!(l.body[0], Member::Advance(_)));
    }

    #[test]
    fn a_loop_body_holds_nested_members() {
        let Member::Loop(l) = one("loop steps {\n let a = -k * x\n advance v = v + a * dt\n}")
        else {
            panic!()
        };
        assert_eq!(l.body.len(), 2);
        assert!(matches!(l.body[1], Member::Advance(_)));
    }

    #[test]
    fn both_watch_forms_parse() {
        let watched = |text: &str| match one(text) {
            Member::Loop(l) => match &l.body[0] {
                Member::Watch(w) => w.clone(),
                other => panic!("expected a watch, got {other:?}"),
            },
            other => panic!("expected a loop, got {other:?}"),
        };
        let w = watched("loop 4 {\n watch energy = 0.5 * k * x\n}");
        assert_eq!(w.name.as_deref(), Some("energy"));
        let w = watched("loop 4 {\n watch energy\n}");
        assert_eq!(w.name, None);
        assert!(matches!(w.value, Expr::Ident { .. }), "{:?}", w.value);
    }

    #[test]
    fn watch_beyond_the_end_of_a_loop_is_rejected() {
        let msgs = messages("model x \"\" {\n watch q\n}\n");
        assert!(
            msgs.iter()
                .any(|m| m.contains("only meaningful inside a loop")),
            "{msgs:?}"
        );
    }

    #[test]
    fn a_parameter_cannot_be_declared_inside_a_loop() {
        let msgs = messages("model x \"\" {\n loop 4 {\n input y in [0, 1]\n }\n}\n");
        assert!(
            msgs.iter()
                .any(|m| m.contains("cannot be declared inside a loop")),
            "{msgs:?}"
        );
    }

    #[test]
    fn each_relation_has_its_own_shape() {
        assert!(matches!(
            match one("check monotone_up(range wrt velocity)") {
                Member::Check(c) => c.relation,
                _ => unreachable!(),
            },
            RelationSyntax::Monotone {
                dir: MonotoneDir::Up,
                ..
            }
        ));
        assert!(matches!(
            match one("check scales_as(range wrt velocity, 2)") {
                Member::Check(c) => c.relation,
                _ => unreachable!(),
            },
            RelationSyntax::ScalesAs { .. }
        ));
        assert!(matches!(
            match one("check symmetric(apex wrt (angle, azimuth))") {
                Member::Check(c) => c.relation,
                _ => unreachable!(),
            },
            RelationSyntax::Symmetric { .. }
        ));
        assert!(matches!(
            match one("check conserved(energy, 0.01)") {
                Member::Check(c) => c.relation,
                _ => unreachable!(),
            },
            RelationSyntax::Conserved {
                tolerance: Some(_),
                ..
            }
        ));
        assert!(matches!(
            match one("check lipschitz(range wrt velocity, 400)") {
                Member::Check(c) => c.relation,
                _ => unreachable!(),
            },
            RelationSyntax::Lipschitz { .. }
        ));
    }

    #[test]
    fn an_unknown_relation_names_the_ones_that_exist() {
        let msgs = messages("model x \"\" {\n check wobbly(a wrt b)\n}\n");
        let joined = msgs.join(" | ");
        assert!(joined.contains("not a relation APORIA checks"), "{joined}");
        assert!(joined.contains("lipschitz"), "{joined}");
    }

    #[test]
    fn a_call_checks_arity_against_the_builtin_table() {
        let msgs = messages("model x \"\" {\n let y = sqrt(1, 2)\n}\n");
        assert!(
            msgs.iter().any(|m| m.contains("takes 1 argument")),
            "{msgs:?}"
        );
    }

    #[test]
    fn an_unknown_function_is_reported() {
        let msgs = messages("model x \"\" {\n let y = frobnicate(1)\n}\n");
        assert!(
            msgs.iter().any(|m| m.contains("not a function")),
            "{msgs:?}"
        );
    }

    #[test]
    fn a_triple_argument_builtin_is_accepted() {
        assert!(matches!(
            one("let y = clamp(x, 0, 1)"),
            Member::Let(LetDecl { .. })
        ));
    }

    #[test]
    fn an_unclosed_body_is_reported_at_the_model() {
        let msgs = messages("model x \"\" {\n input a in [0, 1]\n");
        assert!(msgs.iter().any(|m| m.contains("never closed")), "{msgs:?}");
    }

    #[test]
    fn several_broken_statements_yield_several_messages() {
        // Recovery is the point: one bad line must not hide the mistakes on the next three.
        let text = "model x \"\" {\n input ~ 1\n let = 2\n check wobbly(a)\n state q : m = \n}\n";
        let msgs = messages(text);
        assert!(msgs.len() >= 4, "{msgs:?}");
    }

    #[test]
    fn a_valid_statement_after_a_broken_one_is_still_kept() {
        // Recovery moves to the next line and no further: the good statement after the damage must
        // not be reported as a second problem.
        let msgs = messages(
            "model x \"\" {
 let = 2
input good : m in [0, 1]
}
",
        );
        assert!(
            msgs.iter().any(|m| m.contains("expected a name")),
            "{msgs:?}"
        );
        assert_eq!(
            msgs.len(),
            1,
            "the recovery ate a valid statement: {msgs:?}"
        );
    }

    #[test]
    fn semicolons_are_accepted_as_statement_ends() {
        assert_eq!(members("let a = 1;\nlet b = 2;\n").len(), 2);
    }

    #[test]
    fn a_string_after_a_statement_documents_it() {
        let Member::Input(d) = one("input mass : kg in [1, 10] \"the payload\"") else {
            panic!()
        };
        assert_eq!(d.doc.as_deref(), Some("the payload"));
    }

    #[test]
    fn spans_cover_the_whole_expression() {
        let src = Source::new("t.ap", "model x \"\" {\n let v = 2*a + b\n}\n");
        let mut d = Diagnostics::new();
        let toks = lex(&src, &mut d).unwrap();
        let m = parse(&toks, &mut d).unwrap();
        let Member::Let(l) = &m.members[0] else {
            panic!()
        };
        let text = src.span_text(l.value.span());
        assert_eq!(text.trim(), "2*a + b", "{text:?}");
    }
}
