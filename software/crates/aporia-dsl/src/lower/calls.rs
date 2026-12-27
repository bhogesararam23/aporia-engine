//! Calls to built-in functions.

use super::util::int_value;
use super::{Binder, Bound};
use crate::ast::{BinOp, Expr};
use crate::builtins;
use crate::span::Span;
use crate::units::Unit;
use aporia_ir::{Binop, Builtin, InstrKind, NumType, Ty, Unop};

impl Binder {
    #[expect(clippy::too_many_lines)]
    pub(super) fn call(&mut self, func: &str, args: &[Expr], span: Span) -> Option<Bound> {
        let Some(f) = builtins::lookup(func) else {
            self.error(format!("`{func}` is not a function APORIA knows"), span);
            return None;
        };
        if f.arity != args.len() {
            self.error(format!("`{func}` takes {} arguments", f.arity), span);
            return None;
        }
        let mut a = Vec::with_capacity(args.len());
        for arg in args {
            a.push(self.expr(arg)?);
        }
        let dimensionless_out = Unit::dimensionless();
        match func {
            "abs" => {
                let u = a[0].unit;
                Some(Bound {
                    value: self.emit(
                        Ty {
                            num: a[0].num,
                            dim: u.dim,
                        },
                        InstrKind::Un {
                            op: Unop::Abs,
                            a: a[0].value,
                        },
                    ),
                    num: a[0].num,
                    unit: u,
                })
            }
            "sqrt" | "cbrt" => {
                let u = a[0].unit;
                let lowered = if func == "sqrt" {
                    u.dim.sqrt()
                } else {
                    u.dim.cbrt()
                };
                let Some(dim) = lowered else {
                    self.error(
                        format!("the unit {} has no clean {func}", u.describe()),
                        span,
                    );
                    return None;
                };
                let scale = if func == "sqrt" {
                    u.scale.sqrt()
                } else {
                    u.scale.cbrt()
                };
                let op = if func == "sqrt" {
                    Unop::Sqrt
                } else {
                    Unop::Cbrt
                };
                Some(Bound {
                    value: self.emit(Ty::float(dim), InstrKind::Un { op, a: a[0].value }),
                    num: NumType::F64,
                    unit: Unit {
                        dim,
                        scale,
                        integral: false,
                    },
                })
            }
            "exp" | "ln" | "log2" | "log10" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan"
            | "sinh" | "cosh" | "tanh" => {
                self.require_pure_number(&a[0], func, span);
                let op = match func {
                    "exp" => Unop::Exp,
                    "ln" => Unop::Ln,
                    "log2" => Unop::Log2,
                    "log10" => Unop::Log10,
                    "sin" => Unop::Sin,
                    "cos" => Unop::Cos,
                    "tan" => Unop::Tan,
                    "asin" => Unop::Asin,
                    "acos" => Unop::Acos,
                    "atan" => Unop::Atan,
                    "sinh" => Unop::Sinh,
                    "cosh" => Unop::Cosh,
                    _ => Unop::Tanh,
                };
                Some(Bound {
                    value: self.emit(Ty::dimensionless_f64(), InstrKind::Un { op, a: a[0].value }),
                    num: NumType::F64,
                    unit: dimensionless_out,
                })
            }
            "floor" | "ceil" | "round" | "trunc" => {
                let u = a[0].unit;
                if !u.is_dimensionless() && (u.scale - 1.0).abs() > 1e-15 {
                    self.warning(
                        format!(
                            "`{func}` rounds the number in {}, which is probably not what you meant",
                            u.describe()
                        ),
                        span,
                    );
                }
                let op = match func {
                    "floor" => Unop::Floor,
                    "ceil" => Unop::Ceil,
                    "round" => Unop::Round,
                    _ => Unop::Trunc,
                };
                Some(Bound {
                    value: self.emit(
                        Ty {
                            num: a[0].num,
                            dim: u.dim,
                        },
                        InstrKind::Un { op, a: a[0].value },
                    ),
                    num: a[0].num,
                    unit: u,
                })
            }
            "min" | "max" => {
                self.compare_units(
                    a[0].unit,
                    a[1].unit,
                    span,
                    &format!("the two arguments of `{func}`"),
                );
                let irop = if func == "min" {
                    Binop::Min
                } else {
                    Binop::Max
                };
                let (x, y, num) = self.widen(BinOp::Mul, a[0], a[1], span);
                x?;
                Some(Bound {
                    value: self.emit(
                        Ty {
                            num,
                            dim: a[0].unit.dim,
                        },
                        InstrKind::Bin {
                            op: irop,
                            a: x?,
                            b: y?,
                        },
                    ),
                    num,
                    unit: a[0].unit,
                })
            }
            "pow" => {
                let unit = match int_value(&a[1]) {
                    Some(k) => a[0].unit.pow(k),
                    None => Unit {
                        dim: aporia_ir::Dimension::unknown(),
                        scale: 1.0,
                        integral: false,
                    },
                };
                let (x, y, num) = self.widen(BinOp::Pow, a[0], a[1], span);
                x?;
                Some(Bound {
                    value: self.emit(
                        Ty { num, dim: unit.dim },
                        InstrKind::Bin {
                            op: Binop::Pow,
                            a: x?,
                            b: y?,
                        },
                    ),
                    num,
                    unit,
                })
            }
            "atan2" | "hypot" => {
                self.compare_units(
                    a[0].unit,
                    a[1].unit,
                    span,
                    &format!("the two arguments of `{func}`"),
                );
                if func == "atan2" {
                    Some(Bound {
                        value: self.emit(
                            Ty::dimensionless_f64(),
                            InstrKind::Call {
                                builtin: Builtin::Atan2,
                                args: vec![a[0].value, a[1].value],
                            },
                        ),
                        num: NumType::F64,
                        unit: dimensionless_out,
                    })
                } else {
                    let u = a[0].unit;
                    Some(Bound {
                        value: self.emit(
                            Ty::float(u.dim),
                            InstrKind::Call {
                                builtin: Builtin::Hypot,
                                args: vec![a[0].value, a[1].value],
                            },
                        ),
                        num: NumType::F64,
                        unit: u,
                    })
                }
            }
            "fma" => {
                let produced = a[0].unit.mul(&a[1].unit);
                self.compare_units(
                    produced,
                    a[2].unit,
                    span,
                    "`fma` adds a product to another quantity",
                );
                Some(Bound {
                    value: self.emit(
                        Ty::float(produced.dim),
                        InstrKind::Call {
                            builtin: Builtin::Fma,
                            args: a.iter().map(|v| v.value).collect(),
                        },
                    ),
                    num: NumType::F64,
                    unit: produced,
                })
            }
            "clamp" | "lerp" => {
                self.compare_units(
                    a[0].unit,
                    a[1].unit,
                    span,
                    &format!("the arguments of `{func}`"),
                );
                if func == "clamp" {
                    self.compare_units(a[0].unit, a[2].unit, span, "the arguments of `clamp`");
                } else {
                    self.require_pure_number(&a[2], "lerp", span);
                }
                let u = a[0].unit;
                let builtin = if func == "clamp" {
                    Builtin::Clamp
                } else {
                    Builtin::Lerp
                };
                Some(Bound {
                    value: self.emit(
                        Ty::float(u.dim),
                        InstrKind::Call {
                            builtin,
                            args: a.iter().map(|v| v.value).collect(),
                        },
                    ),
                    num: NumType::F64,
                    unit: u,
                })
            }
            "mod_pow" => {
                if a.iter()
                    .any(|v| v.num != NumType::I64 || !v.unit.is_dimensionless())
                {
                    self.error("`mod_pow` takes three whole numbers", span);
                    return None;
                }
                let args = a.iter().map(|v| v.value).collect();
                let ty = Ty {
                    num: NumType::I64,
                    dim: dimensionless_out.dim,
                };
                let builtin = Builtin::ModPow;
                Some(Bound {
                    value: self.emit(ty, InstrKind::Call { builtin, args }),
                    num: NumType::I64,
                    unit: dimensionless_out,
                })
            }
            "finite" => {
                if !a[0].num.is_float() {
                    self.error("`finite` applies to a measured quantity", span);
                    return None;
                }
                Some(Bound {
                    value: self.emit(
                        Ty::boolean(),
                        InstrKind::Un {
                            op: Unop::IsFinite,
                            a: a[0].value,
                        },
                    ),
                    num: NumType::Bool,
                    unit: dimensionless_out,
                })
            }
            other => {
                self.error(
                    format!("`{other}` is not implemented by the lowering yet"),
                    span,
                );
                None
            }
        }
    }

    pub(super) fn require_pure_number(&mut self, arg: &Bound, func: &str, span: Span) {
        if !arg.unit.is_dimensionless() {
            self.error(
                format!(
                    "`{func}` needs a pure number; the argument is {}",
                    arg.unit.describe()
                ),
                span,
            );
        } else if (arg.unit.scale - 1.0).abs() > 1e-15 {
            self.error(
                format!(
                    "`{func}` needs its argument as a plain ratio or in radians, not {}",
                    arg.unit.describe()
                ),
                span,
            );
        }
    }
}
