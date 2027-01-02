//! How far what the machine calculates can be from the real number.
//!
//! Interval arithmetic can follow the machine too, but it forgets where an error came from. In
//! `0.5 * (x + 2 / x)` the error of `x` comes in twice, and near the square root of two with opposite
//! signs: that is why Newton's iteration works. So an error is kept as a sum, with one term for each
//! rounding that was made, and equal terms add up before their size is taken. That is affine
//! arithmetic (Comba and Stolfi, 1993), applied to the errors only, as in symbolic Taylor expansions
//! (Solovyev and others, 2015).
//!
//! What one operation adds is what IEEE 754 promises for it: half a unit in the last place for the basic
//! ones and the square root. For library functions it is [`LIBRARY_ULPS`], an assumption.

use crate::gradient::{self, Gradient};
use crate::interval::{Interval, LIBRARY_ULPS, Reading::Exact};
use crate::value::{Arithmetic, Defined, Value, truth_of};
use aporia_ir::{Binop, Builtin, Unop};

/// More terms than this are added up, the smallest ones first.
const MOST_TERMS: usize = 48;

/// Numbers below this are not rounded relative to their size.
const SMALLEST_NORMAL: f64 = f64::MIN_POSITIVE;
const SMALLEST: f64 = 5e-324;

/// The calculated number minus the real one: `sum of factor * e`, where each `e` is a number from -1 to 1
/// that belongs to one rounding, plus or minus `rest`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Error {
    /// In the order of the roundings.
    terms: Vec<(u64, Interval)>,
    rest: f64,
}

fn up(a: f64, b: f64) -> f64 {
    Interval::point(a).add(&Interval::point(b), Exact).hi
}

impl Error {
    /// The largest size it can have.
    pub fn size(&self) -> f64 {
        self.terms
            .iter()
            .fold(self.rest, |total, (_, f)| up(total, f.magnitude()))
    }

    fn enclosed(&self) -> Interval {
        let size = self.size();
        Interval::new(-size, size)
    }

    /// `slope * self + other_slope * other`.
    fn combined(&self, slope: &Interval, other: &Self, other_slope: &Interval) -> Self {
        let mut terms = Vec::with_capacity(self.terms.len() + other.terms.len());
        let mut theirs = other.terms.iter().peekable();
        for (which, factor) in &self.terms {
            while let Some((w, f)) = theirs.next_if(|(w, _)| w < which) {
                terms.push((*w, f.mul(other_slope, Exact)));
            }
            let mut factor = factor.mul(slope, Exact);
            if let Some((_, f)) = theirs.next_if(|(w, _)| w == which) {
                factor = factor.add(&f.mul(other_slope, Exact), Exact);
            }
            terms.push((*which, factor));
        }
        terms.extend(theirs.map(|(w, f)| (*w, f.mul(other_slope, Exact))));
        terms.retain(|(_, f)| *f != Interval::ZERO);
        let scaled = |rest: f64, slope: &Interval| {
            let size = Interval::point(slope.magnitude());
            Interval::point(rest).mul(&size, Exact).hi
        };
        Self {
            terms,
            rest: up(scaled(self.rest, slope), scaled(other.rest, other_slope)),
        }
    }

    fn with(mut self, which: u64, size: f64) -> Self {
        if size > 0.0 {
            self.terms.push((which, Interval::point(size)));
        }
        if self.terms.len() > MOST_TERMS {
            let mut sizes: Vec<f64> = self.terms.iter().map(|(_, f)| f.magnitude()).collect();
            sizes.sort_by(f64::total_cmp);
            let limit = sizes[MOST_TERMS / 2];
            let mut rest = self.rest;
            self.terms.retain(|(_, f)| {
                let small = f.magnitude() <= limit;
                if small {
                    rest = up(rest, f.magnitude());
                }
                !small
            });
            self.rest = rest;
        }
        self
    }

    /// The error of `self - other`.
    pub fn minus(&self, other: &Self) -> Self {
        self.combined(&Interval::ONE, other, &Interval::ONE.neg())
    }
}

/// What the machine has where the real value is known to lie in some interval.
#[derive(Clone, Debug)]
pub struct Rounded {
    /// Every number the machine can have here.
    pub value: Value,
    /// `None` when nothing is known about the distance, which is where a NaN or an infinity may be.
    pub error: Option<Error>,
}

impl Rounded {
    pub fn exact(value: Value) -> Self {
        let known = value.defined == Defined::Everywhere && value.range.is_bounded();
        Self {
            value,
            error: known.then(Error::default),
        }
    }

    pub fn unknown() -> Self {
        Self {
            value: Value::ANY,
            error: None,
        }
    }
}

/// How much rounding to nearest can change a number of at most this size. Sums are exact among the
/// smallest numbers, and products are not.
fn half_ulp(size: f64, sum: bool) -> f64 {
    if size == 0.0 {
        return 0.0;
    }
    if size < SMALLEST_NORMAL {
        return if sum { 0.0 } else { SMALLEST };
    }
    // The power of two below the size, by clearing the fraction, times 2^-53.
    let power = f64::from_bits(size.to_bits() & 0x7ff0_0000_0000_0000);
    (power * f64::EPSILON / 2.0).max(SMALLEST)
}

/// The roundings of one run, each with a number.
#[derive(Debug)]
pub struct Rounding {
    machine: Arithmetic,
    made: u64,
}

/// One operand: its real value and what the machine has.
pub type Both<'a> = (&'a Value, &'a Rounded);

impl Rounding {
    pub fn new() -> Self {
        Self {
            machine: Arithmetic::new(crate::Reading::Computed),
            made: 0,
        }
    }

    pub fn assumed_library(&self) -> bool {
        self.machine.assumed_library
    }

    /// Put together what an operation makes of the errors of its operands and what it adds.
    ///
    /// `f(a + e) - f(a) = f'(somewhere between) e`, by the mean value theorem, with the derivative enclosed
    /// over everything the operand can be in either reading.
    fn through(
        &mut self,
        computed: Value,
        real: &Value,
        own: f64,
        parts: &[(&Rounded, Interval)],
    ) -> Rounded {
        let mut out = Rounded {
            value: computed,
            error: None,
        };
        if computed.defined != Defined::Everywhere
            || !computed.range.is_bounded()
            || real.defined != Defined::Everywhere
        {
            return out;
        }
        let mut error = Error::default();
        for (part, slope) in parts {
            let (Some(from), true) = (&part.error, slope.is_bounded()) else {
                return out;
            };
            error = error.combined(&Interval::ONE, from, slope);
        }
        self.made += 1;
        let mut error = error.with(self.made, own);
        // The distance between the two ranges bounds it as well, and is better for a constant.
        let apart = computed.range.sub(&real.range, Exact).magnitude();
        if apart < error.size() {
            error = Error {
                terms: Vec::new(),
                rest: apart,
            };
        }
        let size = error.size();
        if size.is_finite() {
            let near = real.range.add(&error.enclosed(), Exact);
            out.value.range = out.value.range.meet(&near);
            out.error = Some(error);
        }
        out
    }

    pub fn binary(&mut self, op: Binop, a: Both<'_>, b: Both<'_>, real: &Value) -> Rounded {
        let computed = self.machine.binary(op, a.1.value, b.1.value);
        let steps = matches!(op, Binop::Rem) || op.is_predicate();
        if steps {
            return Self::step(computed, real);
        }
        let mut exact = Arithmetic::new(Exact);
        let (x, y) = (hull(a), hull(b));
        let both = exact.binary(op, x, y);
        let one = Interval::ONE;
        let da: Gradient = Some([one, Interval::ZERO].into_iter().collect());
        // An exponent that is one number leaves the power defined for a negative base.
        let fixed = op == Binop::Pow && y.range.is_point();
        let db: Gradient = Some(
            [Interval::ZERO, if fixed { Interval::ZERO } else { one }]
                .into_iter()
                .collect(),
        );
        let Some(slopes) = gradient::binary(op, (&x, &da), (&y, &db), &both) else {
            return Rounded {
                value: computed,
                error: None,
            };
        };
        // What is rounded is the exact result of the numbers the machine has.
        let size = exact.binary(op, a.1.value, b.1.value).range.magnitude();
        let own = match op {
            Binop::Min | Binop::Max => 0.0,
            Binop::Add | Binop::Sub if Self::is_exact(op, a.1, b.1) => 0.0,
            Binop::Add | Binop::Sub => half_ulp(size, true),
            Binop::Mul if [a, b].iter().any(|v| power_of_two(v.1)) && size > SMALLEST_NORMAL => 0.0,
            Binop::Mul | Binop::Div => half_ulp(size, false),
            _ => library_error(size),
        };
        self.through(computed, real, own, &[(a.1, slopes[0]), (b.1, slopes[1])])
    }

    /// Sterbenz' lemma: the difference of two numbers of which neither is more than twice the other is not
    /// rounded.
    fn is_exact(op: Binop, a: &Rounded, b: &Rounded) -> bool {
        let x = a.value.range;
        let y = if op == Binop::Add {
            b.value.range.neg()
        } else {
            b.value.range
        };
        let (x, y) = if x.hi < 0.0 {
            (x.neg(), y.neg())
        } else {
            (x, y)
        };
        x.lo > 0.0 && y.lo > 0.0 && y.hi / 2.0 <= x.lo && x.hi / 2.0 <= y.lo
    }

    /// A function that jumps: nothing is known unless both readings give one number.
    fn step(computed: Value, real: &Value) -> Rounded {
        let one = computed.range.is_point() && real.range == computed.range;
        let defined = computed.defined == Defined::Everywhere && real.defined == computed.defined;
        Rounded {
            value: computed,
            error: (one && defined).then(Error::default),
        }
    }

    pub fn unary(&mut self, op: Unop, a: Both<'_>, real: &Value) -> Rounded {
        let computed = self.machine.unary(op, a.1.value);
        if matches!(
            op,
            Unop::Floor | Unop::Ceil | Unop::Round | Unop::Trunc | Unop::Not | Unop::IsFinite
        ) {
            return Self::step(computed, real);
        }
        let mut exact = Arithmetic::new(Exact);
        let x = hull(a);
        let both = exact.unary(op, x);
        let slope = gradient::unary(
            op,
            (&x, &Some([Interval::ONE].into_iter().collect())),
            &both,
        );
        let size = exact.unary(op, a.1.value).range.magnitude();
        let own = match op {
            Unop::Neg | Unop::Abs => 0.0,
            Unop::Sqrt => half_ulp(size, false),
            _ => library_error(size),
        };
        if op == Unop::Sqrt
            && slope.is_none()
            && let Some(error) = &a.1.error
        {
            // At zero the slope is infinite, and still sqrt(a) - sqrt(b) is at most sqrt(|a - b|).
            let most = Interval::point(error.size()).sqrt(Exact).hi;
            let error = Error {
                terms: Vec::new(),
                rest: most,
            };
            let through = Rounded {
                error: Some(error),
                ..a.1.clone()
            };
            return self.through(computed, real, own, &[(&through, Interval::ONE)]);
        }
        match slope {
            Some(slopes) => self.through(computed, real, own, &[(a.1, slopes[0])]),
            None => Rounded {
                value: computed,
                error: None,
            },
        }
    }

    pub fn call(&mut self, builtin: Builtin, args: &[Both<'_>], real: &Value) -> Rounded {
        let values: Vec<Value> = args.iter().map(|a| a.1.value).collect();
        let computed = self.machine.call(builtin, &values);
        if builtin == Builtin::ModPow {
            return Self::step(computed, real);
        }
        if let (Builtin::Select, [condition, a, b]) = (builtin, args) {
            // The machine and the real numbers have to take the same side.
            let machine = truth_of(condition.1.value);
            return match (truth_of(*condition.0), machine) {
                (Some(true), Some(true)) => a.1.clone(),
                (Some(false), Some(false)) => b.1.clone(),
                _ => Rounded {
                    value: computed,
                    error: None,
                },
            };
        }
        if let (Builtin::Clamp, [x, lo, hi]) = (builtin, args) {
            let mut exact = Arithmetic::new(Exact);
            let real_low = exact.binary(Binop::Max, *x.0, *lo.0);
            let low = self.binary(Binop::Max, *x, *lo, &real_low);
            return self.binary(Binop::Min, (&real_low, &low), *hi, real);
        }
        let mut exact = Arithmetic::new(Exact);
        let hulls: Vec<Value> = args.iter().map(|a| hull(*a)).collect();
        let both = exact.call(builtin, &hulls);
        let size = exact.call(builtin, &values).range.magnitude();
        let own = match (builtin, args) {
            (Builtin::Fma, _) => half_ulp(size, false),
            (Builtin::Lerp, [a, b, _]) => {
                // Three roundings: of the span, of its part, and of the sum.
                let span = up(a.1.value.range.magnitude(), b.1.value.range.magnitude());
                let part = args[2].1.value.range.magnitude().max(1.0) * span * 1.000_001;
                5.0 * half_ulp(up(size, part), false)
            }
            _ => library_error(size),
        };
        let with_unit: Vec<(Value, Gradient)> = hulls
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let unit = (0..args.len()).map(|j| Interval::point(f64::from(u8::from(i == j))));
                (*v, Some(unit.collect()))
            })
            .collect();
        let Some(slopes) = gradient::call(builtin, &with_unit, &both) else {
            return Rounded {
                value: computed,
                error: None,
            };
        };
        let parts: Vec<(&Rounded, Interval)> = args
            .iter()
            .zip(slopes.iter())
            .map(|(a, s)| (a.1, *s))
            .collect();
        self.through(computed, real, own, &parts)
    }
}

/// Everything the operand can be, in either reading.
fn hull((real, rounded): Both<'_>) -> Value {
    Value {
        range: real.range.hull(&rounded.value.range),
        defined: real.defined,
        // The machine's number may be the end that the real one never reaches.
        open: [false, false],
    }
}

fn power_of_two(v: &Rounded) -> bool {
    let range = v.value.range;
    range.is_point() && range.lo.is_normal() && range.lo.to_bits() << 12 == 0
}

fn library_error(size: f64) -> f64 {
    f64::from(2 * LIBRARY_ULPS) * half_ulp(size, false)
}
