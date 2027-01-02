//! A model written out as a C function that gives the same bits as the interpreter (#289).
//!
//! The C does each operation of [`crate::ops`] in one statement of its own, in the order of the model. What a C
//! compiler is allowed to do beyond that is taken away from it: every sum, difference, product and quotient passes
//! a barrier, so that none is fused with another or rearranged; the functions of the C library are called through
//! `volatile` pointers, so that none is worked out while compiling or replaced; and a build with `-ffast-math` is
//! refused. With `-DAPORIA_UNPROTECTED` all of that is left out, which is how `aporia flags` shows what a
//! compiler would have done with the same arithmetic written by hand (#290).

use crate::value::{ExecConfig, FpMode};
use aporia_ir::{
    Binop, BlockId, Builtin, CmpOp, ConstraintKind, Domain, Id, InstrKind, Lit, Model, NumType,
    Operand, Unop,
};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Why a model cannot be written out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

fn unsupported<T>(why: &str) -> Result<T, Unsupported> {
    Err(Unsupported(why.to_owned()))
}

/// How a value is held in C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Real,
    Whole,
    Truth,
}

fn kind_of(ty: NumType) -> Result<Kind, Unsupported> {
    match ty {
        NumType::F64 | NumType::F32 => Ok(Kind::Real),
        NumType::I64 => Ok(Kind::Whole),
        NumType::Bool => Ok(Kind::Truth),
        NumType::Unit => unsupported("a value of no type"),
    }
}

/// A value in C: the expression for it, and how it is held.
#[derive(Clone, Debug)]
struct Held {
    text: String,
    kind: Kind,
}

impl Held {
    /// As the interpreter's `as_f64`.
    fn real(&self) -> String {
        match self.kind {
            Kind::Real => self.text.clone(),
            Kind::Whole | Kind::Truth => format!("(double){}", self.text),
        }
    }
}

/// The name of the function, and the stem of the file.
#[must_use]
pub fn name(model: &Model) -> String {
    let stem: String = model
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    // `model_` keeps it apart from the helpers, whatever the model is called.
    format!("aporia_model_{stem}")
}

/// Text that cannot end the comment it is written into.
fn commented(text: &str) -> String {
    text.replace(|c: char| c.is_control(), " ")
        .replace("*/", "* /")
        .replace("??", "? ?")
}

/// A number, exactly.
fn literal(v: f64) -> String {
    if v.is_nan() {
        return "NAN".to_owned();
    }
    let sign = if v.is_sign_negative() { "-" } else { "" };
    if v.is_infinite() {
        return format!("({sign}INFINITY)");
    }
    let bits = v.to_bits();
    let (exponent, mantissa) = ((bits >> 52) & 0x7ff, bits & 0x000f_ffff_ffff_ffff);
    let (digit, power) = match (exponent, mantissa) {
        (0, 0) => (0, 0),
        (0, _) => (0, -1022),
        (e, _) => (1, i64::try_from(e).unwrap_or(0) - 1023),
    };
    format!("({sign}0x{digit}.{mantissa:013x}p{power:+})")
}

fn lit(l: Lit) -> Held {
    let (text, kind) = match l {
        Lit::F64(v) => (literal(v), Kind::Real),
        Lit::F32(v) => (literal(f64::from(v)), Kind::Real),
        Lit::I64(i64::MIN) => ("INT64_MIN".to_owned(), Kind::Whole),
        Lit::I64(v) => (format!("INT64_C({v})"), Kind::Whole),
        Lit::Bool(v) => (u8::from(v).to_string(), Kind::Truth),
    };
    Held { text, kind }
}

/// The helpers that a file may need, each written only if it is used.
const HELPERS: &[(&str, &str)] = &[
    (
        "aporia_whole",
        "/* A number as a whole one, as the interpreter takes it: toward zero, and no further than it can go. */
static inline int64_t aporia_whole(double v) {
    if (isnan(v)) return 0;
    if (v >= 0x1p63) return INT64_MAX;
    if (v <= -0x1p63) return INT64_MIN;
    return (int64_t)v;
}",
    ),
    (
        "aporia_min",
        "/* Of -0 and +0 the first is the smaller, and a number is taken before no number. */
static inline double aporia_min(double a, double b) {
    if (a == 0 && b == 0) return signbit(a) ? a : b;
    if (isnan(a)) return b;
    if (isnan(b)) return a;
    return b < a ? b : a;
}",
    ),
    (
        "aporia_max",
        "static inline double aporia_max(double a, double b) {
    if (a == 0 && b == 0) return signbit(a) ? b : a;
    if (isnan(a)) return b;
    if (isnan(b)) return a;
    return b > a ? b : a;
}",
    ),
    (
        "aporia_cube_root",
        "/* The number nearest to the cube root, on every machine: the library's answer is only where this starts. */
static inline uint64_t aporia_parts(double v, int *exponent) {
    uint64_t bits;
    memcpy(&bits, &v, sizeof bits);
    const int field = (int)(bits >> 52);
    const uint64_t mantissa = bits & ((UINT64_C(1) << 52) - 1);
    *exponent = field == 0 ? -1074 : field - 1075;
    return field == 0 ? mantissa : mantissa | UINT64_C(1) << 52;
}

/* Is the cube of the middle between y and the next number above it larger than x? Exact, in whole numbers. */
static inline int aporia_cube_above(double y, double x) {
    int e, j;
    const uint64_t m = aporia_parts(y, &e), n = aporia_parts(x, &j);
    const unsigned __int128 middle = 2 * (unsigned __int128)m + 1, square = middle * middle;
    const unsigned __int128 low_part = (unsigned __int128)(uint64_t)square * middle, high_part = (square >> 64) * middle;
    const unsigned __int128 low = low_part + (high_part << 64), top = (high_part >> 64) + (low < low_part);
    const int shift = j - 3 * (e - 1);
    unsigned __int128 high, rest;
    if (shift < 0) return 1;
    if (shift < 128) {
        if ((top >> shift) != 0) return 1;
        high = (low >> shift) | (shift ? top << (128 - shift) : 0);
        rest = low & (((unsigned __int128)1 << shift) - 1);
    } else if (shift < 256) {
        high = top >> (shift - 128);
        rest = low | (top & (((unsigned __int128)1 << (shift - 128)) - 1));
    } else {
        return 0;
    }
    return high > n || (high == n && rest != 0);
}

static inline double aporia_cube_root(double x, double guess) {
    if (x == 0.0 || !isfinite(x)) return x;
    const double size = fabs(x);
    double y = guess;
    while (aporia_cube_above(nextafter(y, -INFINITY), size)) y = nextafter(y, -INFINITY);
    while (!aporia_cube_above(y, size)) y = nextafter(y, INFINITY);
    return copysign(y, x);
}",
    ),
    (
        "aporia_rest",
        "/* The remainder that is never negative. */
static inline double aporia_rest(double a, double b) {
    double r = fmod(a, b);
    return r < 0.0 ? r + fabs(b) : r;
}",
    ),
    (
        "aporia_clamp",
        "/* With the ends in the wrong order, or no number for one, there is no value. */
static inline double aporia_clamp(double v, double low, double high) {
    if (!(low <= high)) return NAN;
    return v < low ? low : v > high ? high : v;
}",
    ),
    (
        "aporia_mod_pow",
        "/* base^exponent mod modulus, for whole numbers that a double holds exactly. */
static inline int aporia_is_whole(double v) { return v == trunc(v) && fabs(v) <= 0x1p53; }
static inline double aporia_mod_pow(double base, double exponent, double modulus) {
    if (!aporia_is_whole(base) || !aporia_is_whole(exponent) || !aporia_is_whole(modulus)) return NAN;
    if (exponent < 0.0 || modulus < 1.0) return NAN;
    const uint64_t m = (uint64_t)modulus;
    int64_t reduced = (int64_t)base % (int64_t)m;
    if (reduced < 0) reduced += (int64_t)m;
    unsigned __int128 square = (unsigned __int128)reduced, rest = 1 % m;
    for (uint64_t left = (uint64_t)exponent; left > 0; left /= 2) {
        if (left % 2 == 1) rest = rest * square % m;
        square = square * square % m;
    }
    return (double)rest;
}",
    ),
    (
        "aporia_add",
        "/* Whole numbers: what does not fit gives 0, as in the interpreter. */
static inline int64_t aporia_add(int64_t a, int64_t b) { int64_t r; return __builtin_add_overflow(a, b, &r) ? 0 : r; }",
    ),
    (
        "aporia_sub",
        "static inline int64_t aporia_sub(int64_t a, int64_t b) { int64_t r; return __builtin_sub_overflow(a, b, &r) ? 0 : r; }",
    ),
    (
        "aporia_mul",
        "static inline int64_t aporia_mul(int64_t a, int64_t b) { int64_t r; return __builtin_mul_overflow(a, b, &r) ? 0 : r; }",
    ),
    (
        "aporia_div",
        "static inline int64_t aporia_div(int64_t a, int64_t b) {
    return b == 0 || (a == INT64_MIN && b == -1) ? 0 : a / b;
}",
    ),
    (
        "aporia_mod",
        "static inline int64_t aporia_mod(int64_t a, int64_t b) {
    if (b == 0 || (a == INT64_MIN && b == -1)) return 0;
    int64_t r = a % b;
    return r < 0 ? (b < 0 ? r - b : r + b) : r;
}",
    ),
    (
        "aporia_pow_whole",
        "static inline int64_t aporia_pow_whole(int64_t a, int64_t n) {
    if (n < 0 || n > (int64_t)UINT32_MAX) return 0;
    int64_t result = 1;
    for (uint64_t left = (uint64_t)n; left > 0; left /= 2) {
        if (left % 2 == 1 && __builtin_mul_overflow(result, a, &result)) return 0;
        if (left > 1 && __builtin_mul_overflow(a, a, &a)) return 0;
    }
    return result;
}",
    ),
];

struct Writer<'m> {
    model: &'m Model,
    body: String,
    nodes: Vec<Option<Kind>>,
    slots: Vec<Kind>,
    helpers: BTreeSet<&'static str>,
    library: BTreeSet<&'static str>,
    /// While the states are set up, a value that is not there yet is calculated when it is asked for, as the
    /// interpreter does.
    starting: bool,
}

impl<'m> Writer<'m> {
    fn new(model: &'m Model) -> Self {
        Self {
            model,
            body: String::new(),
            nodes: vec![None; model.instrs.len()],
            slots: Vec::new(),
            helpers: BTreeSet::new(),
            library: BTreeSet::new(),
            starting: false,
        }
    }

    fn help(&mut self, helper: &'static str) -> &'static str {
        self.helpers.insert(helper);
        helper
    }

    /// A function of the C library that a compiler must not work out itself.
    fn libm(&mut self, function: &'static str) -> String {
        self.library.insert(function);
        format!("aporia_{function}")
    }

    fn operand(&mut self, o: &Operand) -> Result<Held, Unsupported> {
        match o {
            Operand::Lit(l) => Ok(lit(*l)),
            Operand::Param(i) => {
                let Some(input) = self.model.params.get(usize::from(*i)) else {
                    return unsupported("an input that is not declared");
                };
                let kind = if input.ty.num == NumType::I64 {
                    Kind::Whole
                } else {
                    Kind::Real
                };
                Ok(Held {
                    text: format!("p{i}"),
                    kind,
                })
            }
            Operand::Slot(i) => match self.slots.get(usize::from(*i)) {
                Some(&kind) => Ok(Held {
                    text: format!("s{i}"),
                    kind,
                }),
                None => unsupported("a state that is not declared"),
            },
            Operand::Node(id) => {
                if self.starting && self.nodes.get(*id as usize) == Some(&None) {
                    self.instruction(1, *id)?;
                }
                match self.nodes.get(*id as usize).copied().flatten() {
                    Some(kind) => Ok(Held {
                        text: format!("n{id}"),
                        kind,
                    }),
                    None => unsupported("a value that is used before it is calculated"),
                }
            }
        }
    }

    fn line(&mut self, depth: usize, text: &str) {
        for _ in 0..depth {
            self.body.push_str("    ");
        }
        self.body.push_str(text);
        self.body.push('\n');
    }

    /// `n7` with the value of a real expression, taken as the type of the instruction says.
    fn define(
        &mut self,
        depth: usize,
        id: Id,
        ty: NumType,
        real: &str,
        rounds: bool,
    ) -> Result<(), Unsupported> {
        let kind = kind_of(ty)?;
        let text = match (kind, ty) {
            (Kind::Real, NumType::F32) => format!("double n{id} = (double)(float)({real});"),
            (Kind::Real, _) => format!("double n{id} = {real};"),
            (Kind::Whole, _) => {
                let whole = self.help("aporia_whole");
                format!("int64_t n{id} = {whole}({real});")
            }
            (Kind::Truth, _) => format!("int n{id} = ({real}) != 0.0;"),
        };
        self.line(depth, &text);
        if rounds && kind == Kind::Real {
            self.line(depth, &format!("APORIA_KEEP(n{id});"));
        }
        self.nodes[id as usize] = Some(kind);
        Ok(())
    }

    fn block(&mut self, depth: usize, block: BlockId) -> Result<(), Unsupported> {
        let model: &'m Model = self.model;
        let Some(block) = model.blocks.get(block as usize) else {
            return Ok(());
        };
        for &id in &block.instrs {
            // What a state started from is there already.
            if self.nodes.get(id as usize).is_some_and(Option::is_some) {
                continue;
            }
            self.instruction(depth, id)?;
        }
        Ok(())
    }

    fn instruction(&mut self, depth: usize, id: Id) -> Result<(), Unsupported> {
        let model: &'m Model = self.model;
        let Some(instr) = model.instrs.get(id as usize) else {
            return unsupported("an instruction that is not there");
        };
        let ty = instr.ty.num;
        match &instr.kind {
            InstrKind::For { trip, body } => {
                let trip = self.operand(trip)?;
                let trips = if trip.kind == Kind::Whole {
                    trip.text
                } else {
                    let whole = self.help("aporia_whole");
                    format!("{whole}({})", trip.real())
                };
                let head =
                    format!("for (int64_t i{id} = 0, t{id} = {trips}; i{id} < t{id}; i{id}++) {{");
                self.line(depth, &head);
                self.block(depth + 1, *body)?;
                self.line(depth, "}");
                Ok(())
            }
            InstrKind::Write { slot, value } => {
                let value = self.operand(value)?;
                if self.slots.get(usize::from(*slot)) != Some(&value.kind) {
                    return unsupported("a state that changes its type");
                }
                self.line(depth, &format!("s{slot} = {};", value.text));
                Ok(())
            }
            InstrKind::Opaque => unsupported(
                "an output that a program outside the model computes, which cannot be written out",
            ),
            InstrKind::Bin { op, a, b } => {
                let (a, b) = (self.operand(a)?, self.operand(b)?);
                self.binary(depth, id, ty, *op, &a, &b)
            }
            InstrKind::Un { op, a } => {
                let a = self.operand(a)?;
                self.unary(depth, id, ty, *op, &a)
            }
            InstrKind::Call { builtin, args } => {
                let args = args
                    .iter()
                    .map(|a| self.operand(a).map(|held| held.real()))
                    .collect::<Result<Vec<_>, _>>()?;
                self.call(depth, id, ty, *builtin, &args)
            }
        }
    }

    fn binary(
        &mut self,
        depth: usize,
        id: Id,
        ty: NumType,
        op: Binop,
        a: &Held,
        b: &Held,
    ) -> Result<(), Unsupported> {
        let (x, y) = (a.real(), b.real());
        if ty == NumType::Bool {
            let text = match op {
                Binop::Lt => format!("{x} < {y}"),
                Binop::Le => format!("{x} <= {y}"),
                Binop::Gt => format!("{x} > {y}"),
                Binop::Ge => format!("{x} >= {y}"),
                Binop::Eq => format!("{x} == {y}"),
                Binop::Ne => format!("{x} != {y}"),
                Binop::And => format!("{x} != 0.0 && {y} != 0.0"),
                Binop::Or => format!("{x} != 0.0 || {y} != 0.0"),
                _ => return unsupported("arithmetic that gives a truth value"),
            };
            self.line(depth, &format!("int n{id} = {text};"));
            self.nodes[id as usize] = Some(Kind::Truth);
            return Ok(());
        }
        if a.kind == Kind::Whole && b.kind == Kind::Whole && ty == NumType::I64 {
            let (x, y) = (&a.text, &b.text);
            let helper = match op {
                Binop::Add => "aporia_add",
                Binop::Sub => "aporia_sub",
                Binop::Mul => "aporia_mul",
                Binop::Div => "aporia_div",
                Binop::Rem => "aporia_mod",
                Binop::Pow => "aporia_pow_whole",
                Binop::Min | Binop::Max => {
                    let sign = if op == Binop::Min { "<" } else { ">" };
                    self.line(
                        depth,
                        &format!("int64_t n{id} = {y} {sign} {x} ? {y} : {x};"),
                    );
                    self.nodes[id as usize] = Some(Kind::Whole);
                    return Ok(());
                }
                _ => return unsupported("a comparison of whole numbers that gives a number"),
            };
            let helper = self.help(helper);
            self.line(depth, &format!("int64_t n{id} = {helper}({x}, {y});"));
            self.nodes[id as usize] = Some(Kind::Whole);
            return Ok(());
        }
        let (text, rounds) = match op {
            Binop::Add => (format!("{x} + {y}"), true),
            Binop::Sub => (format!("{x} - {y}"), true),
            Binop::Mul => (format!("{x} * {y}"), true),
            Binop::Div => (format!("{x} / {y}"), true),
            Binop::Rem => (format!("{}({x}, {y})", self.help("aporia_rest")), false),
            Binop::Pow => (format!("{}({x}, {y})", self.libm("pow")), false),
            Binop::Min => (format!("{}({x}, {y})", self.help("aporia_min")), false),
            Binop::Max => (format!("{}({x}, {y})", self.help("aporia_max")), false),
            _ => return unsupported("a comparison that gives a number"),
        };
        self.define(depth, id, ty, &text, rounds)
    }

    fn unary(
        &mut self,
        depth: usize,
        id: Id,
        ty: NumType,
        op: Unop,
        a: &Held,
    ) -> Result<(), Unsupported> {
        if a.kind == Kind::Truth && matches!(op, Unop::Not | Unop::IsFinite) {
            let text = if op == Unop::Not {
                format!("int n{id} = !{};", a.text)
            } else {
                format!("int n{id} = 1;")
            };
            self.line(depth, &text);
            self.nodes[id as usize] = Some(Kind::Truth);
            return Ok(());
        }
        let x = a.real();
        if let Unop::Cast(to) = op {
            return self.define(depth, id, to, &x, false);
        }
        let text = match op {
            Unop::Neg => format!("-({x})"),
            Unop::Abs => format!("fabs({x})"),
            Unop::Sqrt => format!("sqrt({x})"),
            Unop::Floor => format!("floor({x})"),
            Unop::Ceil => format!("ceil({x})"),
            Unop::Round => format!("round({x})"),
            Unop::Trunc => format!("trunc({x})"),
            Unop::Not => format!("{x} == 0.0 ? 1.0 : 0.0"),
            Unop::IsFinite => format!("isfinite({x}) ? 1.0 : 0.0"),
            Unop::Cbrt => {
                let (nearest, guess) = (self.help("aporia_cube_root"), self.libm("cbrt"));
                format!("{nearest}({x}, {guess}(fabs({x})))")
            }
            other => {
                // The rest have the names that the C library has.
                let function = self.libm(match other {
                    Unop::Exp => "exp",
                    Unop::Ln => "log",
                    Unop::Log2 => "log2",
                    Unop::Log10 => "log10",
                    Unop::Sin => "sin",
                    Unop::Cos => "cos",
                    Unop::Tan => "tan",
                    Unop::Asin => "asin",
                    Unop::Acos => "acos",
                    Unop::Atan => "atan",
                    Unop::Sinh => "sinh",
                    Unop::Cosh => "cosh",
                    Unop::Tanh => "tanh",
                    _ => return unsupported("an operation that has no form in C"),
                });
                format!("{function}({x})")
            }
        };
        self.define(depth, id, ty, &text, false)
    }

    fn call(
        &mut self,
        depth: usize,
        id: Id,
        ty: NumType,
        builtin: Builtin,
        args: &[String],
    ) -> Result<(), Unsupported> {
        let text = match (builtin, args) {
            (Builtin::Atan2, [y, x]) => format!("{}({y}, {x})", self.libm("atan2")),
            (Builtin::Hypot, [x, y]) => format!("{}({x}, {y})", self.libm("hypot")),
            (Builtin::Fma, [a, b, c]) => format!("fma({a}, {b}, {c})"),
            (Builtin::Clamp, [v, low, high]) => {
                format!("{}({v}, {low}, {high})", self.help("aporia_clamp"))
            }
            (Builtin::Lerp, [a, b, t]) => {
                for text in [
                    format!("double d{id} = {b} - {a};"),
                    format!("APORIA_KEEP(d{id});"),
                    format!("double q{id} = d{id} * {t};"),
                    format!("APORIA_KEEP(q{id});"),
                ] {
                    self.line(depth, &text);
                }
                return self.define(depth, id, ty, &format!("{a} + q{id}"), true);
            }
            (Builtin::Select, [when, then, or]) => format!("{when} == 0.0 ? {or} : {then}"),
            (Builtin::ModPow, [base, exponent, modulus]) => {
                let helper = self.help("aporia_mod_pow");
                format!("{helper}({base}, {exponent}, {modulus})")
            }
            _ => return unsupported("a function with the wrong number of arguments"),
        };
        self.define(depth, id, ty, &text, false)
    }

    /// Whether one comparison holds, as the interpreter judges it.
    fn compared(
        &mut self,
        lhs: &Operand,
        cmp: CmpOp,
        rhs: &Operand,
        tolerance: f64,
    ) -> Result<String, Unsupported> {
        let (l, r) = (self.operand(lhs)?.real(), self.operand(rhs)?.real());
        Ok(match cmp {
            CmpOp::Lt => format!("{l} < {r}"),
            CmpOp::Le => format!("{l} <= {r}"),
            CmpOp::Gt => format!("{l} > {r}"),
            CmpOp::Ge => format!("{l} >= {r}"),
            CmpOp::EqApprox => {
                let within = literal(if tolerance == 0.0 { 1e-9 } else { tolerance });
                let larger = self.help("aporia_max");
                format!("fabs({l} - {r}) <= {within} * {larger}(fabs({r}), 1.0)")
            }
        })
    }

    /// The declarations and the whole body, and then what is asked of the model.
    fn run(&mut self) -> Result<(), Unsupported> {
        let model: &'m Model = self.model;
        for (i, input) in model.params.iter().enumerate() {
            let text = if input.ty.num == NumType::I64 {
                let whole = self.help("aporia_whole");
                format!("const int64_t p{i} = {whole}(in[{i}]);")
            } else {
                format!("const double p{i} = in[{i}];")
            };
            self.line(1, &text);
            self.line(1, &format!("(void)p{i};"));
        }
        for (i, slot) in model.slots.iter().enumerate() {
            self.starting = true;
            let init = self.operand(&slot.init);
            self.starting = false;
            let init = init?;
            let ty = match init.kind {
                Kind::Real => "double",
                Kind::Whole => "int64_t",
                Kind::Truth => "int",
            };
            self.slots.push(init.kind);
            self.line(1, &format!("{ty} s{i} = {};", init.text));
        }
        self.block(1, 0)?;
        for (i, output) in model.outputs.iter().enumerate() {
            let value = self.operand(&output.value)?.real();
            self.line(1, &format!("out[{i}] = {value};"));
        }
        let mut side = 0;
        for (i, rule) in model.constraints.iter().enumerate() {
            let holds = match &rule.kind {
                ConstraintKind::Cmp {
                    lhs,
                    cmp,
                    rhs,
                    tolerance,
                } => self.compared(lhs, *cmp, rhs, *tolerance)?,
                ConstraintKind::Finite { value } => {
                    format!("isfinite({})", self.operand(value)?.real())
                }
                ConstraintKind::Any { of } => {
                    let mut any = Vec::new();
                    for claim in of {
                        let one =
                            self.compared(&claim.lhs, claim.cmp, &claim.rhs, claim.tolerance)?;
                        let not = if claim.negated { "!" } else { "" };
                        any.push(format!("{not}({one})"));
                    }
                    any.join(" || ")
                }
            };
            self.line(1, &format!("holds[{i}] = ({holds}) != 0;"));
            for value in sides(&rule.kind) {
                let value = self.operand(value)?.real();
                self.line(1, &format!("if (sides) sides[{side}] = {value};"));
                side += 1;
            }
        }
        let mut meets = vec!["1".to_owned()];
        for assumption in &model.assumptions {
            let claim = &assumption.claim;
            let one = self.compared(&claim.lhs, claim.cmp, &claim.rhs, claim.tolerance)?;
            let not = if claim.negated { "!" } else { "" };
            meets.push(format!("{not}({one})"));
        }
        self.line(1, &format!("return {};", meets.join(" && ")));
        Ok(())
    }
}

/// What a rule compares, in the order in which it is given back.
fn sides(rule: &ConstraintKind) -> Vec<&Operand> {
    rule.operands()
}

/// What the file says about itself.
fn heading(model: &Model) -> String {
    let mut out = format!(
        "/*\n * The model \"{}\", written out by APORIA. Do not change it: change the model and write it out again.\n *\n * Inputs, each counted as the model declares it:\n",
        commented(&model.name)
    );
    for (i, input) in model.params.iter().enumerate() {
        let range = match &input.domain {
            Domain::Interval { lo, hi } => format!("in [{lo}, {hi}]"),
            Domain::Choices(of) => format!("one of {of:?}"),
        };
        let whole = if input.ty.num == NumType::I64 {
            ", a whole number"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            " *   in[{i}]  {} {range}{whole}",
            commented(&input.name)
        );
    }
    out.push_str(" * Outputs:\n");
    for (i, output) in model.outputs.iter().enumerate() {
        let _ = writeln!(out, " *   out[{i}]  {}", commented(&output.name));
    }
    out.push_str(" * Rules (holds[i] is 1 where rule i holds):\n");
    for (i, rule) in model.constraints.iter().enumerate() {
        let _ = writeln!(out, " *   {i}  {}", commented(&rule.name));
    }
    out.push_str(
        " *\n * The function returns 1 if the inputs are among those that the model assumes, and 0 if not. The same bits\n * as `aporia` calculates come out of it when gcc or clang builds it, with any of their options except\n * -ffast-math and -ffinite-math-only, which are refused. What a proof of the model says about binary64 holds for\n * this function as far as the compiler does what the C standard says: the compiler is not proven.\n */\n",
    );
    out
}

const PRELUDE: &str = r#"#include <float.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#ifndef APORIA_UNPROTECTED
#if defined(__FAST_MATH__) || (defined(__FINITE_MATH_ONLY__) && __FINITE_MATH_ONLY__)
#error "build this without -ffast-math and -ffinite-math-only: they change what it calculates"
#endif
/* A `double` is done in `double` with 0 and 1, and with 16, 32 and 64, which are about narrower numbers. */
#if FLT_EVAL_METHOD != 0 && FLT_EVAL_METHOD != 1 && FLT_EVAL_METHOD != 16 && \
    FLT_EVAL_METHOD != 32 && FLT_EVAL_METHOD != 64
#error "this needs arithmetic that is done in double, and not in something wider"
#endif
#endif

/* A value that has passed here is rounded and done with: it is not fused with what comes next, nor rearranged. */
#if defined(APORIA_UNPROTECTED)
#define APORIA_KEEP(v) ((void)0)
#elif defined(__GNUC__) && defined(__x86_64__)
#define APORIA_KEEP(v) __asm__ volatile("" : "+x"(v))
#elif defined(__GNUC__) && defined(__aarch64__)
#define APORIA_KEEP(v) __asm__ volatile("" : "+w"(v))
#else
#define APORIA_KEEP(v) do { volatile double aporia_kept = (v); (v) = aporia_kept; } while (0)
#endif
"#;

/// The model as one C function:
/// `int aporia_NAME(const double *in, double *out, int *holds, double *sides)`.
///
/// # Errors
///
/// A model with an output that a program outside it computes, or one that the front end would not have made.
pub fn source(model: &Model) -> Result<String, Unsupported> {
    let mut writer = Writer::new(model);
    writer.run()?;
    let mut out = heading(model);
    out.push_str(PRELUDE);
    for function in &writer.library {
        let parameters = match *function {
            "pow" | "atan2" | "hypot" => "double, double",
            _ => "double",
        };
        let _ = write!(
            out,
            "\n#ifdef APORIA_UNPROTECTED\n#define aporia_{function} {function}\n#else\nstatic double (*const volatile aporia_{function})({parameters}) = {function};\n#endif\n"
        );
    }
    for (helper, text) in HELPERS {
        if writer.helpers.contains(helper) {
            let _ = write!(out, "\n{text}\n");
        }
    }
    let _ = write!(
        out,
        "\nint {}(const double *in, double *out, int *holds, double *sides) {{\n    (void)holds;\n    (void)sides;\n{}}}\n",
        name(model),
        writer.body
    );
    Ok(out)
}

/// A `main` for [`source`], which reads inputs and writes what the function gives back, each number as its 64
/// bits in base 16.
///
/// # Errors
///
/// A model without inputs, which there is nothing to ask about.
pub fn driver(model: &Model) -> Result<String, Unsupported> {
    let inputs = model.params.len();
    if inputs == 0 {
        return unsupported("a model without inputs");
    }
    let outputs = model.outputs.len();
    let rules = model.constraints.len();
    let sides: usize = model.constraints.iter().map(|r| sides(&r.kind).len()).sum();
    let function = name(model);
    Ok(format!(
        r#"
#include <inttypes.h>
#include <stdio.h>
#include <string.h>

static void aporia_print(double v) {{
    uint64_t bits;
    memcpy(&bits, &v, sizeof bits);
    printf(" %016" PRIx64, bits);
}}

int main(void) {{
    double in[{inputs}], out[{}], sides[{}];
    int holds[{}];
    for (;;) {{
        for (int i = 0; i < {inputs}; i++) {{
            uint64_t bits;
            if (scanf("%" SCNx64, &bits) != 1) return 0;
            memcpy(&in[i], &bits, sizeof bits);
        }}
        printf("%d", {function}(in, out, holds, sides));
        for (int i = 0; i < {outputs}; i++) aporia_print(out[i]);
        for (int i = 0; i < {rules}; i++) printf(" %d", holds[i]);
        for (int i = 0; i < {sides}; i++) aporia_print(sides[i]);
        printf("\n");
    }}
}}
"#,
        outputs.max(1),
        sides.max(1),
        rules.max(1),
    ))
}

/// One line of what [`driver`] reads.
#[must_use]
pub fn line(x: &[f64]) -> String {
    let mut out = String::new();
    for v in x {
        let _ = write!(out, "{:016x} ", v.to_bits());
    }
    out.push('\n');
    out
}

/// What a model says about one input.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub meets: bool,
    pub outputs: Vec<f64>,
    pub holds: Vec<bool>,
    /// What the rules compare, one rule after the other.
    pub sides: Vec<f64>,
}

impl Row {
    /// The same to the last bit. No number is no number, whichever bits it has: processors differ in them.
    #[must_use]
    pub fn same_bits(&self, other: &Self) -> bool {
        let same = |a: &[f64], b: &[f64]| {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(a, b)| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()))
        };
        self.meets == other.meets
            && self.holds == other.holds
            && same(&self.outputs, &other.outputs)
            && same(&self.sides, &other.sides)
    }
}

/// The steps that one run may take before it is given up.
const STEPS: u64 = 10_000_000;

/// What the interpreter says about this input. `None` if it does not get to the end of the model.
#[must_use]
pub fn interpret(model: &Model, x: &[f64]) -> Option<Row> {
    row(model, x, &[])
}

/// What the rules of a model say about outputs that a program gave for this input.
#[must_use]
pub fn judge(model: &Model, x: &[f64], outputs: &[f64]) -> Option<Row> {
    row(model, x, outputs)
}

fn row(model: &Model, x: &[f64], answers: &[f64]) -> Option<Row> {
    let operands: Vec<Operand> = model
        .constraints
        .iter()
        .flat_map(|r| sides(&r.kind).into_iter().copied())
        .collect();
    let config = ExecConfig {
        fp: FpMode::F64,
        max_steps: STEPS,
    };
    let (outcome, values) = crate::interp::run_reading(model, x, answers, config, &operands);
    if outcome.flags.step_budget {
        return None;
    }
    let mut left = values.as_slice();
    let holds = model
        .constraints
        .iter()
        .map(|rule| {
            let (here, rest) = left.split_at(sides(&rule.kind).len());
            left = rest;
            holds(&rule.kind, here)
        })
        .collect();
    Some(Row {
        meets: crate::interp::meets(model, x),
        outputs: outcome.outputs,
        holds,
        sides: values,
    })
}

/// Whether a rule holds, given what it compares.
fn holds(rule: &ConstraintKind, sides: &[f64]) -> bool {
    match (rule, sides) {
        (ConstraintKind::Cmp { cmp, tolerance, .. }, [l, r]) => {
            let within = if *tolerance == 0.0 { 1e-9 } else { *tolerance };
            cmp.holds(*l, *r, within)
        }
        (ConstraintKind::Finite { .. }, [v]) => v.is_finite(),
        (ConstraintKind::Any { of }, both) => of
            .iter()
            .zip(both.as_chunks::<2>().0)
            .any(|(claim, side)| claim.holds(side[0], side[1])),
        _ => false,
    }
}

/// A line that [`driver`] wrote. `None` if it is not one.
#[must_use]
pub fn read(model: &Model, line: &str) -> Option<Row> {
    let mut words = line.split_ascii_whitespace();
    let number = |word: Option<&str>| u64::from_str_radix(word?, 16).ok().map(f64::from_bits);
    let truth = |word: Option<&str>| match word? {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    };
    let meets = truth(words.next())?;
    let outputs = model
        .outputs
        .iter()
        .map(|_| number(words.next()))
        .collect::<Option<_>>()?;
    let holds = model
        .constraints
        .iter()
        .map(|_| truth(words.next()))
        .collect::<Option<_>>()?;
    let sides = model
        .constraints
        .iter()
        .flat_map(|r| sides(&r.kind))
        .map(|_| number(words.next()))
        .collect::<Option<_>>()?;
    words.next().is_none().then_some(Row {
        meets,
        outputs,
        holds,
        sides,
    })
}

/// A small generator of numbers that is the same everywhere.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// In [0, 1).
    fn part(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / (1_u64 << 53) as f64)
    }

    fn one_of(&mut self, of: &[f64]) -> f64 {
        of[(self.next() % of.len() as u64) as usize]
    }
}

/// A number of any size between the ends: its power of ten is what is drawn at random, mostly a moderate one.
fn of_any_size(random: &mut Random, low: f64, high: f64) -> f64 {
    let span = if random.next() % 4 == 0 { 300.0 } else { 9.0 };
    let size = 10_f64.powf((2.0 * random.part() - 1.0) * span) * (1.0 + random.part());
    let sign = if low >= 0.0 {
        1.0
    } else if high <= 0.0 || random.next() % 2 == 0 {
        -1.0
    } else {
        1.0
    };
    // From the end that there is, so that `[5, inf)` is drawn from 5 up.
    let from = if low > 0.0 {
        low
    } else if high < 0.0 {
        high
    } else {
        0.0
    };
    (from + sign * size).clamp(low, high)
}

/// `many` inputs of the model: the ends of every range and their neighbours, the zeros and ones that lie in it, and
/// numbers at random.
#[must_use]
pub fn inputs(model: &Model, many: usize, seed: u64) -> Vec<Vec<f64>> {
    let edges: Vec<Vec<f64>> = model
        .params
        .iter()
        .map(|input| match &input.domain {
            Domain::Choices(of) => of.clone(),
            Domain::Interval { lo, hi } => {
                // A range without an end ends where the numbers do: infinity is not in it.
                let (lo, hi) = (lo.max(f64::MIN), hi.min(f64::MAX));
                let mut edges = vec![
                    lo,
                    hi,
                    lo.next_up().min(hi),
                    hi.next_down().max(lo),
                    (lo / 2.0 + hi / 2.0).clamp(lo, hi),
                ];
                for special in [0.0, -0.0, 1.0, -1.0, 0.5, f64::MIN_POSITIVE] {
                    if lo <= special && special <= hi {
                        edges.push(special);
                    }
                }
                edges
            }
        })
        .collect();
    let mut random = Random(seed);
    let draw = |which: usize, random: &mut Random| {
        let input = &model.params[which];
        let v = match &input.domain {
            _ if edges[which].is_empty() => 0.0,
            Domain::Interval { lo, hi } if random.next() % 4 != 0 => {
                // Evenly across a range of ordinary width; by size across one that is wider than that.
                if hi - lo <= 1e9 {
                    lo + (hi - lo) * random.part()
                } else {
                    of_any_size(random, lo.max(f64::MIN), hi.min(f64::MAX))
                }
            }
            _ => random.one_of(&edges[which]),
        };
        if input.ty.num == NumType::I64 {
            v.round()
        } else {
            v
        }
    };
    (0..many)
        .map(|_| {
            (0..model.params.len())
                .map(|which| draw(which, &mut random))
                .collect()
        })
        .collect()
}
