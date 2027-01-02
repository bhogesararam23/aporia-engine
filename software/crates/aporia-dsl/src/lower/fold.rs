//! Numbers that are known before the model runs: the ends of a range, tolerances, exponents, constants.

use super::{Binder, Bound};
use crate::ast::{BinOp, Expr, LitValue, UnOp};
use crate::builtins;
use crate::span::Span;
use crate::units::Unit;
use aporia_ir::{Lit, NumType, Operand};

/// A number worked out by the compiler.
#[derive(Clone, Copy, Debug)]
pub(super) struct Known {
    pub value: f64,
    /// Written without a point, and made of such numbers only.
    pub whole: bool,
    /// `None` for a plain number, which takes the unit of what it meets.
    pub unit: Option<Unit>,
}

impl Known {
    fn plain(value: f64) -> Self {
        Self {
            value,
            whole: false,
            unit: None,
        }
    }

    /// Counted in `unit`, which has to be of the same dimension.
    pub fn number_in(&self, unit: &Unit) -> f64 {
        let (up, down) = self.unit.map_or((1.0, 1.0), |own| own.factors_to(unit));
        self.value * up / down
    }

    /// As a value of the model.
    pub fn bound(&self, unit: Unit) -> Bound {
        let value = self.number_in(&unit);
        let whole = (self.whole && self.unit.is_none()) || unit.integral;
        if whole && value.fract() == 0.0 && value.abs() < 9e15 {
            return Bound {
                value: Operand::Lit(Lit::I64(value as i64)),
                num: NumType::I64,
                unit,
            };
        }
        Bound {
            value: Operand::Lit(Lit::F64(value)),
            num: NumType::F64,
            unit,
        }
    }
}

impl Binder {
    /// A plain number.
    pub(super) fn constant(&mut self, e: &Expr, what: &str) -> Option<f64> {
        let known = self.known(e, what)?;
        match known.unit {
            None => Some(known.value),
            Some(u) if u.is_dimensionless() => {
                let value = known.number_in(&Unit::dimensionless());
                self.written.ends.insert(e.span(), value);
                Some(value)
            }
            Some(u) => {
                let message = format!("this is in {}, and {what} is a plain number", u.describe());
                self.error(message, e.span());
                None
            }
        }
    }

    /// A number counted in `unit`. One without a unit is taken to be in it already.
    pub(super) fn constant_in(&mut self, e: &Expr, what: &str, unit: Unit) -> Option<f64> {
        let known = self.known(e, what)?;
        if let Some(own) = known.unit
            && own.dim != unit.dim
        {
            let (a, b) = (own.describe(), unit.describe());
            self.error(format!("this is in {a}, and {what} is in {b}"), e.span());
            return None;
        }
        let value = known.number_in(&unit);
        if known.unit.is_some() {
            self.written.ends.insert(e.span(), value);
        }
        Some(value)
    }

    /// Work out an expression of numbers, units and constants.
    pub(super) fn known(&mut self, e: &Expr, what: &str) -> Option<Known> {
        match e {
            Expr::Lit { value, .. } => match value {
                LitValue::Number { value, int } => Some(Known {
                    whole: *int,
                    ..Known::plain(*value)
                }),
                LitValue::Bool(_) => {
                    let message = format!("a boolean is not a number, and {what} has to be one");
                    self.error(message, e.span());
                    None
                }
            },
            Expr::Quantity { value, unit, .. } => {
                let unit = self.unit_of_a_number(unit)?;
                Some(Known {
                    unit: Some(unit),
                    ..Known::plain(*value)
                })
            }
            Expr::Convert {
                expr, unit, span, ..
            } => {
                let known = self.known(expr, what)?;
                let unit = self.resolve_unit(unit).ok()?;
                if known.unit.is_some_and(|own| own.dim != unit.dim) {
                    let message = format!("this cannot be converted to {}", unit.describe());
                    self.error(message, *span);
                    return None;
                }
                Some(Known {
                    unit: Some(unit),
                    ..Known::plain(known.number_in(&unit))
                })
            }
            Expr::In { expr, unit, .. } => {
                let known = self.known(expr, what)?;
                let unit = self.resolve_unit(unit).ok()?;
                if known.unit.is_some_and(|own| own.dim != unit.dim) {
                    self.error(format!("this is not in {}", unit.describe()), e.span());
                    return None;
                }
                Some(Known {
                    unit: Some(unit),
                    ..Known::plain(known.number_in(&unit))
                })
            }
            Expr::Inlined { expr, .. } => self.known(expr, what),
            Expr::Series { span, .. } => {
                self.error(format!("{what} cannot be a sum"), *span);
                None
            }
            Expr::Array { span, .. } | Expr::Index { span, .. } | Expr::Shaped { span, .. } => {
                self.error(format!("{what} cannot be a list"), *span);
                None
            }
            Expr::Ident { name, span } => self.known_name(name, *span, what),
            Expr::Unary { op, expr, .. } => {
                let known = self.known(expr, what)?;
                match op {
                    UnOp::Neg => Some(Known {
                        value: -known.value,
                        ..known
                    }),
                    UnOp::Not => {
                        self.error(format!("{what} cannot be a boolean"), e.span());
                        None
                    }
                }
            }
            Expr::Binary { .. } => self.known_chain(e, what),
            Expr::Call { func, args, .. } => self.known_call(func, args, e.span(), what),
            Expr::If { .. } => {
                self.error(format!("{what} cannot have cases"), e.span());
                None
            }
            Expr::Compare { .. } => {
                self.error(format!("{what} cannot be a comparison"), e.span());
                None
            }
        }
    }

    /// Down the left edge first, so a chain of several hundred terms is a loop and not that many nested
    /// calls. An `and` or `or` anywhere on the edge is refused before any operand is read.
    fn known_chain(&mut self, e: &Expr, what: &str) -> Option<Known> {
        let mut spine: Vec<(BinOp, &Expr)> = Vec::new();
        let mut at = e;
        while let Expr::Binary { op, lhs, rhs, .. } = at {
            if matches!(op, BinOp::And | BinOp::Or) {
                self.error(format!("{what} cannot be a boolean expression"), at.span());
                return None;
            }
            spine.push((*op, rhs));
            at = lhs;
        }
        let mut a = self.known(at, what)?;
        for (op, rhs) in spine.into_iter().rev() {
            let c = self.known(rhs, what)?;
            a = self.known_step(op, a, c, e.span())?;
        }
        Some(a)
    }

    fn known_step(&mut self, op: BinOp, a: Known, c: Known, span: Span) -> Option<Known> {
        let one = Unit::dimensionless();
        let whole = a.whole && c.whole;
        let both = |f: fn(&Unit, &Unit) -> Unit| {
            (a.unit.is_some() || c.unit.is_some())
                .then(|| f(&a.unit.unwrap_or(one), &c.unit.unwrap_or(one)))
        };
        let (value, unit, whole) = match op {
            BinOp::Add | BinOp::Sub | BinOp::Rem => {
                let unit = a.unit.or(c.unit);
                let mut right = c.value;
                if let Some(unit) = unit {
                    if c.unit.is_some_and(|own| own.dim != unit.dim) {
                        let own = c.unit.unwrap_or(one).describe();
                        self.error(format!("this mixes {} and {own}", unit.describe()), span);
                        return None;
                    }
                    right = c.number_in(&unit);
                }
                let value = match op {
                    BinOp::Add => a.value + right,
                    BinOp::Sub => a.value - right,
                    _ => a.value.rem_euclid(right),
                };
                (value, unit, whole)
            }
            BinOp::Mul => (a.value * c.value, both(Unit::mul), whole),
            BinOp::Div => (a.value / c.value, both(Unit::div), false),
            BinOp::Pow => {
                if c.unit.is_some() {
                    self.error("an exponent is a plain number", span);
                    return None;
                }
                let k = c.value;
                let unit = match a.unit {
                    None => None,
                    Some(u) if k.fract() == 0.0 && k.abs() < 100.0 => Some(u.pow(k as i32)),
                    Some(_) => {
                        let message = "a unit can only be raised to a whole power";
                        self.error(message, span);
                        return None;
                    }
                };
                (a.value.powf(k), unit, whole && k >= 0.0)
            }
            BinOp::And | BinOp::Or => unreachable!("refused by the caller"),
        };
        Some(Known { value, whole, unit })
    }

    fn known_call(&mut self, func: &str, args: &[Expr], span: Span, what: &str) -> Option<Known> {
        let mut known = Vec::with_capacity(args.len());
        for a in args {
            known.push(self.known(a, what)?);
        }
        if let (
            "sqrt" | "cbrt" | "abs",
            [
                Known {
                    value,
                    unit: Some(u),
                    ..
                },
            ],
        ) = (func, known.as_slice())
        {
            let (value, unit) = match func {
                "abs" => (value.abs(), Some(*u)),
                "sqrt" => (value.sqrt(), u.root(2)),
                _ => (value.cbrt(), u.root(3)),
            };
            if unit.is_none() {
                self.error(
                    format!("the unit {} has no clean {func}", u.describe()),
                    span,
                );
            }
            return unit.map(|unit| Known {
                unit: Some(unit),
                ..Known::plain(value)
            });
        }
        if let Some(u) = known.iter().find_map(|k| k.unit) {
            self.error(
                format!(
                    "`{func}` of a constant needs plain numbers, not {}",
                    u.describe()
                ),
                span,
            );
            return None;
        }
        let v = |i: usize| known[i].value;
        Some(Known::plain(match func {
            "abs" => v(0).abs(),
            "sqrt" => v(0).sqrt(),
            "cbrt" => v(0).cbrt(),
            "exp" => v(0).exp(),
            "ln" => v(0).ln(),
            "log2" => v(0).log2(),
            "log10" => v(0).log10(),
            "sin" => v(0).sin(),
            "cos" => v(0).cos(),
            "tan" => v(0).tan(),
            "floor" => v(0).floor(),
            "ceil" => v(0).ceil(),
            "round" => v(0).round(),
            "trunc" => v(0).trunc(),
            "min" => v(0).min(v(1)),
            "max" => v(0).max(v(1)),
            "pow" => v(0).powf(v(1)),
            other => {
                self.error(format!("`{other}` cannot be folded into {what}"), span);
                return None;
            }
        }))
    }

    /// What the model declares wins, as it does in an expression. Reading the constant here would check a
    /// rule against 2.718 where its author wrote their own `e`.
    fn known_name(&mut self, name: &str, span: Span, what: &str) -> Option<Known> {
        let why = if self.scope.contains_key(name) {
            format!(
                "`{name}` is a value of this model and not a constant, so {what} cannot be worked \
                 out at compile time"
            )
        } else if let Some(v) = builtins::named_constant(name) {
            return Some(Known::plain(v));
        } else if let Some((value, unit)) = builtins::physical_constant(name) {
            return Some(Known {
                unit: Some(unit),
                ..Known::plain(value)
            });
        } else {
            format!("`{name}` is not a constant, so {what} cannot be worked out at compile time")
        };
        self.error(why, span);
        None
    }
}
