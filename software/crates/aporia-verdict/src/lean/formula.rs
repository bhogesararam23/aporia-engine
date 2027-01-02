//! One formula of a model in Lean, and what it needs so that it has a value.

use aporia_dsl::ast::{BinOp, CmpSyntax, Expr, LitValue, UnOp};
use std::collections::HashSet;
use std::fmt::Write as _;

/// How tightly the outermost operation of a text binds, by Lean's precedences.
pub const SUM: u8 = 65;
pub const PRODUCT: u8 = 70;
pub const POWER: u8 = 75;
pub const ATOM: u8 = 100;

/// A text with its precedence.
#[derive(Clone, Debug)]
pub struct Text {
    pub text: String,
    pub binds: u8,
}

impl Text {
    pub fn new(text: impl Into<String>, binds: u8) -> Self {
        Self {
            text: text.into(),
            binds,
        }
    }

    /// With brackets if it binds less tightly than `at`.
    pub fn at(&self, at: u8) -> String {
        if self.binds < at {
            format!("({})", self.text)
        } else {
            self.text.clone()
        }
    }
}

/// A constant of mathematics or of nature by its name.
pub fn named(name: &str) -> Option<f64> {
    use aporia_dsl::builtins::{named_constant, physical_constant};
    named_constant(name).or_else(|| physical_constant(name).map(|c| c.0))
}

/// The value of a formula without inputs, as binary64 has it.
pub fn constant(e: &Expr) -> Result<f64, String> {
    let no = || "a bound that is not a number".to_string();
    Ok(match e {
        Expr::Lit {
            value: LitValue::Number { value, .. },
            ..
        } => *value,
        Expr::Ident { name, .. } => named(name).ok_or_else(no)?,
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => -constant(expr)?,
        Expr::Binary { op, lhs, rhs, .. } => {
            let (a, b) = (constant(lhs)?, constant(rhs)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
                _ => return Err(no()),
            }
        }
        _ => return Err(no()),
    })
}

/// A number as the shortest decimal that means it: digits and how many of them are behind the point.
pub fn decimal(v: f64) -> (String, i32) {
    let text = format!("{:e}", v.abs());
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let behind = digits.split_once('.').map_or(0, |(_, b)| b.len());
    let digits = digits.replace('.', "");
    (digits, i32::try_from(behind).unwrap_or(i32::MAX) - exponent)
}

/// `0.1`, `300` or `1e-9`, never with a sign.
pub fn number(v: f64) -> String {
    let (digits, behind) = decimal(v);
    if behind <= 0 && -behind <= 12 {
        let zeros = "0".repeat(usize::try_from(-behind).unwrap_or(0));
        format!("{digits}{zeros}")
    } else if (1..=12).contains(&behind) || (behind > 0 && v.abs() >= 1.0) {
        format!("{}", v.abs())
    } else {
        format!("{digits}e{}", -behind)
    }
}

/// The names of a model: all of them, and those that mean whole inputs.
#[derive(Clone, Debug, Default)]
pub struct Writer {
    pub known: HashSet<String>,
    pub whole: HashSet<String>,
    /// Names that stand for the number of rounds of a loop, by where it begins in the text.
    pub rounds: Vec<(u32, String)>,
}

/// Functions of one real number that Mathlib has under a name of its own.
const NAMED: [(&str, &str); 12] = [
    ("sqrt", "Real.sqrt"),
    ("exp", "Real.exp"),
    ("ln", "Real.log"),
    ("log2", "Real.logb 2"),
    ("log10", "Real.logb 10"),
    ("sin", "Real.sin"),
    ("cos", "Real.cos"),
    ("tan", "Real.tan"),
    ("asin", "Real.arcsin"),
    ("acos", "Real.arccos"),
    ("atan", "Real.arctan"),
    ("sinh", "Real.sinh"),
];

impl Writer {
    /// What has to be true of a formula. One without a name of the model would be read as a whole number.
    fn condition(&self, before: &str, formula: &Text, e: &Expr, after: &str) -> String {
        let mut used = HashSet::new();
        names(e, &mut used);
        if used.iter().any(|n| self.known.contains(n)) {
            format!("{before}{}{after}", formula.at(SUM))
        } else {
            format!("{before}({} : ℝ){after}", formula.text)
        }
    }

    /// The text of a formula, and behind `needs` what has to be true so that it has a value.
    pub fn formula(&self, e: &Expr, needs: &mut Vec<String>) -> Result<Text, String> {
        match e {
            Expr::Lit {
                value: LitValue::Number { value, .. },
                ..
            } => Ok(Text::new(number(*value), ATOM)),
            Expr::Lit { .. } => Err("a value that is true or false".to_string()),
            Expr::Ident { name, .. } => self.name(name),
            Expr::Unary {
                op: UnOp::Neg,
                expr,
                ..
            } => {
                let inner = self.formula(expr, needs)?;
                Ok(Text::new(format!("-{}", inner.at(POWER)), POWER - 1))
            }
            Expr::Unary { .. } => Err("`not`".to_string()),
            Expr::Binary { op, lhs, rhs, .. } => self.binary(*op, lhs, rhs, needs),
            Expr::Compare { .. } => Err("a comparison in the middle of a formula".to_string()),
            Expr::Call { func, args, .. } => self.call(func, args, needs),
            Expr::If {
                condition,
                then,
                other,
                ..
            } => self.cases(condition, then, other, needs),
            // The tree that is read here has its units worked out.
            Expr::Quantity { .. }
            | Expr::Convert { .. }
            | Expr::In { .. }
            | Expr::Inlined { .. }
            | Expr::Series { .. }
            | Expr::Array { .. }
            | Expr::Index { .. }
            | Expr::Shaped { .. } => {
                Err("a unit or a function in the middle of a formula".to_string())
            }
        }
    }

    /// `if a < b then x else y`. What a side needs is needed only where that side is taken.
    fn cases(
        &self,
        condition: &Expr,
        then: &Expr,
        other: &Expr,
        needs: &mut Vec<String>,
    ) -> Result<Text, String> {
        let truth = self.truth(condition, needs)?;
        let mut both = Vec::new();
        for (side, sign) in [(then, ""), (other, "¬")] {
            let mut own = Vec::new();
            both.push(self.formula(side, &mut own)?);
            needs.extend(
                own.into_iter()
                    .map(|need| format!("({sign}({truth}) → {need})")),
            );
        }
        let text = format!("if {truth} then {} else {}", both[0].text, both[1].text);
        Ok(Text::new(text, 1))
    }

    /// A condition as a proposition.
    fn truth(&self, e: &Expr, needs: &mut Vec<String>) -> Result<String, String> {
        match e {
            Expr::Compare { cmp, lhs, rhs, .. } => {
                let sign = match cmp {
                    CmpSyntax::Lt => "<",
                    CmpSyntax::Le => "≤",
                    CmpSyntax::Gt => ">",
                    CmpSyntax::Ge => "≥",
                    CmpSyntax::Eq => "=",
                    CmpSyntax::Ne => "≠",
                    CmpSyntax::Approx => return Err("`~` in a condition".to_string()),
                };
                let a = self.formula(lhs, needs)?;
                let b = self.formula(rhs, needs)?;
                Ok(self.condition(&format!("{} {sign} ", a.at(SUM)), &b, e, ""))
            }
            Expr::Binary {
                op: op @ (BinOp::And | BinOp::Or),
                lhs,
                rhs,
                ..
            } => {
                let sign = if *op == BinOp::And { "∧" } else { "∨" };
                let (a, b) = (self.truth(lhs, needs)?, self.truth(rhs, needs)?);
                Ok(format!("({a}) {sign} ({b})"))
            }
            Expr::Unary {
                op: UnOp::Not,
                expr,
                ..
            } => Ok(format!("¬({})", self.truth(expr, needs)?)),
            _ => Err("a condition that is not a comparison".to_string()),
        }
    }

    fn name(&self, name: &str) -> Result<Text, String> {
        if self.whole.contains(name) {
            return Ok(Text::new(format!("({} : ℝ)", escaped(name)), ATOM));
        }
        if self.known.contains(name) {
            return Ok(Text::new(escaped(name), ATOM));
        }
        Ok(match (name, named(name)) {
            ("pi", _) => Text::new("Real.pi", ATOM),
            ("tau", _) => Text::new("2 * Real.pi", PRODUCT),
            ("e", _) => Text::new("Real.exp 1", ATOM - 1),
            ("sqrt2", _) => Text::new("Real.sqrt 2", ATOM - 1),
            (_, Some(v)) if v.is_finite() => Text::new(number(v), ATOM),
            _ => return Err(format!("`{name}` has no translation")),
        })
    }

    fn binary(
        &self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        needs: &mut Vec<String>,
    ) -> Result<Text, String> {
        let a = self.formula(lhs, needs)?;
        if op == BinOp::Pow {
            return self.power(&a, lhs, rhs, needs);
        }
        let b = self.formula(rhs, needs)?;
        Ok(match op {
            BinOp::Add => Text::new(format!("{} + {}", a.at(SUM), b.at(SUM + 1)), SUM),
            BinOp::Sub => Text::new(format!("{} - {}", a.at(SUM), b.at(SUM + 1)), SUM),
            BinOp::Mul => Text::new(
                format!("{} * {}", a.at(PRODUCT), b.at(PRODUCT + 1)),
                PRODUCT,
            ),
            BinOp::Div | BinOp::Rem => {
                if literal(rhs).is_none_or(|v| v == 0.0) {
                    needs.push(self.condition("", &b, rhs, " ≠ 0"));
                }
                if op == BinOp::Div {
                    Text::new(
                        format!("{} / {}", a.at(PRODUCT), b.at(PRODUCT + 1)),
                        PRODUCT,
                    )
                } else {
                    Text::new(format!("remainder {} {}", a.at(ATOM), b.at(ATOM)), ATOM - 1)
                }
            }
            _ => return Err("`and` or `or` in the middle of a formula".to_string()),
        })
    }

    fn power(
        &self,
        a: &Text,
        base: &Expr,
        exponent: &Expr,
        needs: &mut Vec<String>,
    ) -> Result<Text, String> {
        if let Some(n) = literal(exponent)
            && n.fract() == 0.0
            && n.abs() < 1e6
        {
            let power = format!("{} ^ {}", a.at(POWER + 1), n.abs());
            return Ok(if n >= 0.0 {
                Text::new(power, POWER)
            } else {
                needs.push(self.condition("", &Text::new(power.clone(), POWER), base, " ≠ 0"));
                Text::new(format!("1 / {power}"), PRODUCT)
            });
        }
        let b = self.formula(exponent, needs)?;
        needs.push(self.condition("0 < ", a, base, ""));
        let base = if a.text.starts_with(|c: char| c.is_ascii_digit()) {
            format!("({} : ℝ)", a.text)
        } else {
            a.at(POWER + 1)
        };
        Ok(Text::new(format!("{base} ^ ({} : ℝ)", b.text), POWER))
    }

    fn call(&self, name: &str, args: &[Expr], needs: &mut Vec<String>) -> Result<Text, String> {
        let mut all = Vec::new();
        for a in args {
            all.push(self.formula(a, needs)?);
        }
        let apply = |f: &str| {
            let mut out = f.to_string();
            for a in &all {
                let _ = write!(out, " {}", a.at(ATOM));
            }
            Text::new(out, ATOM - 1)
        };
        let positive = args.first().and_then(literal);
        match name {
            "ln" | "log2" | "log10" if positive.is_none_or(|v| v <= 0.0) => {
                needs.push(self.condition("0 < ", &all[0], &args[0], ""));
            }
            "sqrt" if positive.is_none_or(|v| v < 0.0) => {
                needs.push(self.condition("0 ≤ ", &all[0], &args[0], ""));
            }
            "tan" => needs.push(format!("Real.cos {} ≠ 0", all[0].at(ATOM))),
            _ => {}
        }
        if let Some((_, lean)) = NAMED.iter().find(|n| n.0 == name) {
            return Ok(apply(lean));
        }
        Ok(match name {
            // Two bars next to each other are something else in Lean.
            "abs" if all[0].text.contains('|') => apply("abs"),
            "abs" => Text::new(format!("|{}|", all[0].text), ATOM),
            "min" | "max" => apply(name),
            "cosh" => apply("Real.cosh"),
            "tanh" => apply("Real.tanh"),
            "floor" => Text::new(format!("(⌊{}⌋ : ℝ)", all[0].text), ATOM),
            "ceil" => Text::new(format!("(⌈{}⌉ : ℝ)", all[0].text), ATOM),
            "round" => apply("nearest"),
            "mod_pow" => apply("modularPower"),
            "clamp" => Text::new(
                format!(
                    "min (max {} {}) {}",
                    all[0].at(ATOM),
                    all[1].at(ATOM),
                    all[2].at(ATOM)
                ),
                ATOM - 1,
            ),
            "hypot" => Text::new(
                format!(
                    "Real.sqrt ({} ^ 2 + {} ^ 2)",
                    all[0].at(ATOM),
                    all[1].at(ATOM)
                ),
                ATOM - 1,
            ),
            _ => return Err(format!("the function `{name}` has no translation yet")),
        })
    }
}

/// The number that is written there, also with a sign.
pub fn literal(e: &Expr) -> Option<f64> {
    match e {
        Expr::Lit {
            value: LitValue::Number { value, .. },
            ..
        } => Some(*value),
        Expr::Unary {
            op: UnOp::Neg,
            expr,
            ..
        } => literal(expr).map(|v| -v),
        _ => None,
    }
}

/// Words of Lean that a model may use as names.
const TAKEN: [&str; 32] = [
    "at",
    "by",
    "def",
    "do",
    "else",
    "end",
    "example",
    "export",
    "from",
    "fun",
    "have",
    "if",
    "import",
    "in",
    "inductive",
    "instance",
    "let",
    "match",
    "namespace",
    "notation",
    "open",
    "private",
    "section",
    "show",
    "structure",
    "then",
    "theorem",
    "variable",
    "where",
    "with",
    "prefix",
    "universe",
];

pub fn escaped(name: &str) -> String {
    if TAKEN.contains(&name) {
        format!("«{name}»")
    } else {
        name.to_string()
    }
}

/// Every name that a formula uses.
pub fn names(e: &Expr, into: &mut HashSet<String>) {
    match e {
        Expr::Lit { .. } | Expr::Quantity { .. } | Expr::Series { .. } => {}
        Expr::Ident { name, .. } => {
            into.insert(name.clone());
        }
        Expr::Unary { expr, .. }
        | Expr::Convert { expr, .. }
        | Expr::In { expr, .. }
        | Expr::Inlined { expr, .. }
        | Expr::Shaped { expr, .. } => names(expr, into),
        Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
            names(lhs, into);
            names(rhs, into);
        }
        Expr::Call { args, .. } => args.iter().for_each(|a| names(a, into)),
        Expr::Array { items, .. } => items.iter().for_each(|a| names(a, into)),
        Expr::Index { base, indices, .. } => {
            names(base, into);
            for a in indices {
                names(a, into);
            }
        }
        Expr::If {
            condition,
            then,
            other,
            ..
        } => {
            for e in [condition, then, other] {
                names(e, into);
            }
        }
    }
}
