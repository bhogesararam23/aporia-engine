//! The Taylor coefficients of the solution of a differential equation, with their derivatives.
//!
//! If `x' = f(x)`, the coefficient number `k + 1` of `x` is that number `k` of `f(x)`, divided by `k + 1`.
//! The coefficients of `f(x)` follow from those of its parts, one order at a time: a product by Cauchy's
//! formula, and `exp`, `sin` and the others by the differential equations they themselves solve (Moore,
//! 1966). Every number here is an interval, and carries its derivatives with respect to the start.

use crate::elementary as f;
use crate::interval::{Interval, Reading::Exact};
use aporia_ir::{Binop, Unop};
use aporia_kernel::{Ends, Term, products};

/// A number with its derivatives, or without any where nobody asks for them.
///
/// All of them are next to each other, the number itself first, as [`aporia_kernel`] wants them.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    parts: Vec<Ends>,
}

const ZERO: Ends = [0.0; 2];

fn ends(i: &Interval) -> Ends {
    [i.lo, i.hi]
}

fn interval(e: Ends) -> Interval {
    Interval::new(e[0], e[1])
}

/// `sum of terms`, added to `start` or to nothing.
fn total(start: Option<&Number>, terms: &[Term<'_>], length: usize) -> Number {
    let mut parts = start.map_or_else(|| vec![ZERO; length], |s| s.parts.clone());
    products(&mut parts, terms);
    Number { parts }
}

impl Number {
    pub fn constant(value: Interval, directions: usize) -> Self {
        let mut parts = vec![ZERO; directions + 1];
        parts[0] = ends(&value);
        Self { parts }
    }

    /// Input number `i` of `directions`.
    pub fn input(value: Interval, i: usize, directions: usize) -> Self {
        let mut out = Self::constant(value, directions);
        out.parts[i + 1] = [1.0; 2];
        out
    }

    pub fn value(&self) -> Interval {
        interval(self.parts[0])
    }

    pub fn slope(&self, i: usize) -> Interval {
        interval(self.parts[i + 1])
    }

    pub fn slopes(&self) -> impl Iterator<Item = Interval> + '_ {
        self.parts[1..].iter().map(|e| interval(*e))
    }

    fn plus(&self, other: &Self) -> Self {
        let by = [1.0; 2];
        let term = Term {
            s: &other.parts,
            by,
        };
        total(Some(self), &[term], self.parts.len())
    }

    fn minus(&self, other: &Self) -> Self {
        let by = [-1.0; 2];
        let term = Term {
            s: &other.parts,
            by,
        };
        total(Some(self), &[term], self.parts.len())
    }

    fn times(&self, other: &Self) -> Self {
        sum_of_products(std::iter::once((self, other, 1.0)), self.parts.len())
    }

    pub fn by(&self, factor: &Interval) -> Self {
        let by = ends(factor);
        let term = Term { s: &self.parts, by };
        total(None, &[term], self.parts.len())
    }

    /// `g(self)`, given the value of `g` and of its derivative.
    fn through(&self, value: Interval, slope: Interval) -> Self {
        let mut out = self.by(&slope);
        out.parts[0] = ends(&value);
        out
    }

    fn inverse(&self) -> Option<Self> {
        let value = Interval::ONE.div(&self.value(), Exact)?;
        Some(self.through(value, value.square(Exact).neg()))
    }
}

/// `sum of a b n` for numbers with their derivatives and whole `n`: with `(a b)' = a' b + b' a`, each term is
/// a row of products by the value of `b`, and one by that of `a`.
fn sum_of_products<'a>(
    all: impl Iterator<Item = (&'a Number, &'a Number, f64)>,
    length: usize,
) -> Number {
    let (mut by_b, mut by_a) = (Vec::with_capacity(24), Vec::with_capacity(24));
    let times = |n: f64, value: Interval| {
        if n == 1.0 {
            ends(&value)
        } else {
            ends(&value.mul(&Interval::point(n), Exact))
        }
    };
    for (a, b, n) in all {
        by_b.push(Term {
            s: &a.parts[..],
            by: times(n, b.value()),
        });
        if length > 1 {
            by_a.push(Term {
                s: &b.parts[1..],
                by: times(n, a.value()),
            });
        }
    }
    let mut out = total(None, &by_b, length);
    products(&mut out.parts[1..], &by_a);
    out
}

/// One step of the calculation of the rates. The numbers are positions of earlier ones.
#[derive(Clone, Debug)]
pub enum Node {
    /// A quantity that is given at the start: a state, or something that does not change.
    Given(usize),
    Number(Interval),
    Bin(Binop, usize, usize),
    Un(Unop, usize),
    /// To a power that is one number and no small whole one.
    Power(usize, f64),
}

/// The right side of a differential equation.
#[derive(Clone, Debug, Default)]
pub struct System {
    pub nodes: Vec<Node>,
    /// The rate of each state, which are the first of the given quantities. The others stay the same.
    pub rates: Vec<usize>,
    /// The length of the flow, which every rate is multiplied by, so that time runs from 0 to 1.
    pub duration: usize,
}

/// The coefficients of one node, and of what is calculated along with it.
#[derive(Clone, Debug, Default)]
struct Series {
    own: Vec<Number>,
    second: Vec<Number>,
    third: Vec<Number>,
}

/// Cauchy's product: `sum of a_i b_(k - i)` for `i` from `from` to `to`.
fn cauchy(a: &[Number], b: &[Number], k: usize, from: usize, to: usize) -> Option<Number> {
    let length = a.first()?.parts.len();
    let all = (from..=to).map(|i| (&a[i], &b[k - i], 1.0));
    (from <= to).then(|| sum_of_products(all, length))
}

/// `(1 / k) sum of i a_i b_(k - i)`: the coefficient of a function whose derivative is `a' b`.
fn chain(a: &[Number], b: &[Number], k: usize) -> Option<Number> {
    let length = a.first()?.parts.len();
    let all = (1..=k).map(|i| (&a[i], &b[k - i], i as f64));
    per(&sum_of_products(all, length), k)
}

fn whole(v: usize) -> Interval {
    Interval::point(v as f64)
}

fn per(n: &Number, k: usize) -> Option<Number> {
    Some(n.by(&Interval::ONE.div(&whole(k), Exact)?))
}

impl System {
    /// The coefficients number 0 to `order` of every state, for a start in `given`. `None` where the right
    /// side is not smooth, or not defined.
    pub fn solution(&self, given: &[Number], order: usize) -> Option<Vec<Vec<Number>>> {
        let mut states: Vec<Vec<Number>> = given[..self.rates.len()]
            .iter()
            .map(|g| vec![g.clone()])
            .collect();
        let mut series: Vec<Series> = vec![Series::default(); self.nodes.len()];
        for k in 0..order {
            for at in 0..self.nodes.len() {
                let (before, rest) = series.split_at_mut(at);
                self.extend(at, k, before, &mut rest[0], given, &states)?;
            }
            // Constant, or given and not a state: its first coefficient is all there is.
            let duration = series[self.duration].own[0].clone();
            for (state, rate) in states.iter_mut().zip(&self.rates) {
                state.push(per(&series[*rate].own[k].times(&duration), k + 1)?);
            }
        }
        Some(states)
    }

    /// Coefficient number `k` of node `at`.
    fn extend(
        &self,
        at: usize,
        k: usize,
        before: &[Series],
        out: &mut Series,
        given: &[Number],
        states: &[Vec<Number>],
    ) -> Option<()> {
        let directions = given.first().map_or(0, |g| g.parts.len() - 1);
        let zero = || Number::constant(Interval::ZERO, directions);
        let next = match &self.nodes[at] {
            Node::Given(i) if *i < states.len() => states[*i][k].clone(),
            Node::Given(i) if k == 0 => given[*i].clone(),
            Node::Number(v) if k == 0 => Number::constant(*v, directions),
            Node::Given(_) | Node::Number(_) => zero(),
            Node::Bin(op, a, b) => {
                let (a, b) = (&before[*a].own, &before[*b].own);
                match op {
                    Binop::Add => a[k].plus(&b[k]),
                    Binop::Sub => a[k].minus(&b[k]),
                    Binop::Mul => cauchy(a, b, k, 0, k)?,
                    Binop::Div => {
                        if k == 0 {
                            out.second.push(b[0].inverse()?);
                        }
                        let mut top = a[k].clone();
                        if k > 0 {
                            top = top.minus(&cauchy(&out.own, b, k, 0, k - 1)?);
                        }
                        top.times(&out.second[0])
                    }
                    Binop::Min | Binop::Max => {
                        let (x, y) = (a[0].value(), b[0].value());
                        let first = if x.hi < y.lo {
                            *op == Binop::Min
                        } else if y.hi < x.lo {
                            *op == Binop::Max
                        } else {
                            return None;
                        };
                        if first { a[k].clone() } else { b[k].clone() }
                    }
                    _ => return None,
                }
            }
            Node::Un(op, a) => Self::function(*op, &before[*a].own, k, out)?,
            Node::Power(a, exponent) => Self::power(&before[*a].own, *exponent, k, out)?,
        };
        out.own.push(next);
        Some(())
    }

    fn function(op: Unop, a: &[Number], k: usize, out: &mut Series) -> Option<Number> {
        let x = a[0].value();
        match op {
            Unop::Neg => Some(a[k].by(&Interval::ONE.neg())),
            Unop::Abs if x.lo > 0.0 => Some(a[k].clone()),
            Unop::Abs if x.hi < 0.0 => Some(a[k].by(&Interval::ONE.neg())),
            Unop::Sqrt => {
                if k == 0 {
                    if x.lo <= 0.0 {
                        return None;
                    }
                    let root = x.sqrt(Exact);
                    let slope = Interval::ONE.div(&root.add(&root, Exact), Exact)?;
                    let first = a[0].through(root, slope);
                    out.second.push(first.plus(&first).inverse()?);
                    return Some(first);
                }
                // s s = a, solved for the coefficient that is new.
                let mut top = a[k].clone();
                if k > 1 {
                    top = top.minus(&cauchy(&out.own, &out.own, k, 1, k - 1)?);
                }
                Some(top.times(&out.second[0]))
            }
            Unop::Exp if k == 0 => Some(a[0].through(f::exp(x), f::exp(x))),
            Unop::Exp => chain(a, &out.own, k),
            Unop::Ln => {
                if k == 0 {
                    if x.lo <= 0.0 {
                        return None;
                    }
                    let inverse = a[0].inverse()?;
                    out.second.push(inverse.clone());
                    return Some(a[0].through(f::ln(x), inverse.value()));
                }
                // l' a = a'
                let mut top = a[k].by(&whole(k));
                for i in 1..k {
                    top = top.minus(&out.own[i].times(&a[k - i]).by(&whole(i)));
                }
                per(&top.times(&out.second[0]), k)
            }
            Unop::Sin | Unop::Cos | Unop::Sinh | Unop::Cosh => Self::couple(op, a, k, out),
            Unop::Tan | Unop::Tanh => {
                // t' = a' (1 + t^2), and with a minus for tanh.
                let first = |t: Interval| {
                    let square = t.square(Exact);
                    if op == Unop::Tan {
                        Interval::ONE.add(&square, Exact)
                    } else {
                        Interval::ONE.sub(&square, Exact)
                    }
                };
                let next = if k == 0 {
                    let t = if op == Unop::Tan {
                        f::tan(x)?
                    } else {
                        f::tanh(x)
                    };
                    a[0].through(t, first(t))
                } else {
                    chain(a, &out.second, k)?
                };
                let mut all = out.own.clone();
                all.push(next.clone());
                let mut square = cauchy(&all, &all, k, 0, k)?;
                if op == Unop::Tanh {
                    square = square.by(&Interval::ONE.neg());
                }
                if k == 0 {
                    square.parts[0] = ends(&first(next.value()));
                }
                out.second.push(square);
                Some(next)
            }
            Unop::Atan => {
                // t' = a' q with q (1 + a^2) = 1.
                let mut below = cauchy(a, a, k, 0, k)?;
                if k == 0 {
                    below.parts[0] = ends(&Interval::ONE.add(&x.square(Exact), Exact));
                }
                out.second.push(below);
                let quotient = if k == 0 {
                    out.second[0].inverse()?
                } else {
                    let rest = cauchy(&out.third, &out.second, k, 0, k - 1)?;
                    rest.by(&Interval::ONE.neg()).times(&out.third[0])
                };
                out.third.push(quotient);
                if k == 0 {
                    Some(a[0].through(f::atan(x), out.third[0].value()))
                } else {
                    chain(a, &out.third, k)
                }
            }
            _ => None,
        }
    }

    /// Two functions of which each is the derivative of the other, up to a sign.
    fn couple(op: Unop, a: &[Number], k: usize, out: &mut Series) -> Option<Number> {
        let x = a[0].value();
        let circular = matches!(op, Unop::Sin | Unop::Cos);
        let sine_first = matches!(op, Unop::Sin | Unop::Sinh);
        let minus = Interval::ONE.neg();
        if k == 0 {
            let (s, c) = if circular {
                (f::sin(x), f::cos(x))
            } else {
                (f::sinh(x), f::cosh(x))
            };
            let sine = a[0].through(s, c);
            let cosine = a[0].through(c, if circular { s.neg() } else { s });
            let (own, other) = if sine_first {
                (sine, cosine)
            } else {
                (cosine, sine)
            };
            out.second.push(other);
            return Some(own);
        }
        let mut own = chain(a, &out.second, k)?;
        let mut other = chain(a, &out.own, k)?;
        // The cosine is the one whose derivative has the minus.
        if circular && sine_first {
            other = other.by(&minus);
        } else if circular {
            own = own.by(&minus);
        }
        out.second.push(other);
        Some(own)
    }

    /// `p = a^r` solves `p' a = r a' p`.
    fn power(a: &[Number], r: f64, k: usize, out: &mut Series) -> Option<Number> {
        let x = a[0].value();
        if x.lo <= 0.0 {
            return None;
        }
        let exponent = Interval::point(r);
        if k == 0 {
            let value = f::exp(f::ln(x).mul(&exponent, Exact));
            let slope = value.mul(&exponent, Exact).div(&x, Exact)?;
            out.second.push(a[0].inverse()?);
            return Some(a[0].through(value, slope));
        }
        let mut top: Option<Number> = None;
        for i in 1..=k {
            // (r + 1) i - k
            let factor = exponent
                .add(&Interval::ONE, Exact)
                .mul(&whole(i), Exact)
                .sub(&whole(k), Exact);
            let part = a[i].times(&out.own[k - i]).by(&factor);
            top = Some(match top {
                Some(top) => top.plus(&part),
                None => part,
            });
        }
        per(&top?.times(&out.second[0]), k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The solution of `x' = g(x)` from `x = start`, as its coefficients at time 0.
    fn coefficients(nodes: Vec<Node>, start: f64, order: usize) -> Vec<Interval> {
        let mut nodes = nodes;
        nodes.push(Node::Number(Interval::ONE));
        let system = System {
            rates: vec![nodes.len() - 2],
            duration: nodes.len() - 1,
            nodes,
        };
        let given = [Number::input(Interval::point(start), 0, 1)];
        let states = system.solution(&given, order).expect("it is smooth");
        states[0].iter().map(Number::value).collect()
    }

    fn near(found: &[Interval], wanted: &[f64]) {
        for (k, (f, w)) in found.iter().zip(wanted).enumerate() {
            let close = (f.lo - w).abs().max((f.hi - w).abs());
            assert!(close <= 1e-13 * w.abs().max(1.0), "{k}: {f:?} and {w}");
        }
    }

    #[test]
    fn known_series() {
        // x' = x from 1 is e^t.
        near(
            &coefficients(vec![Node::Given(0)], 1.0, 5),
            &[1.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0, 1.0 / 120.0],
        );
        // x' = 1 + x^2 from 0 is tan t = t + t^3/3 + 2 t^5/15 + 17 t^7/315.
        let square = vec![
            Node::Given(0),
            Node::Bin(Binop::Mul, 0, 0),
            Node::Number(Interval::ONE),
            Node::Bin(Binop::Add, 1, 2),
        ];
        near(
            &coefficients(square, 0.0, 7),
            &[0.0, 1.0, 0.0, 1.0 / 3.0, 0.0, 2.0 / 15.0, 0.0, 17.0 / 315.0],
        );
        // x' = -x^2 from 1 is 1/(1 + t), whatever way it is written.
        let ways = [
            vec![Node::Given(0), Node::Power(0, 2.0), Node::Un(Unop::Neg, 1)],
            vec![
                Node::Given(0),
                Node::Un(Unop::Ln, 0),
                Node::Bin(Binop::Add, 1, 1),
                Node::Un(Unop::Exp, 2),
                Node::Un(Unop::Neg, 3),
            ],
            vec![
                Node::Given(0),
                Node::Number(Interval::ONE),
                Node::Bin(Binop::Div, 1, 0),
                Node::Bin(Binop::Div, 0, 2),
                Node::Un(Unop::Neg, 3),
            ],
            vec![
                Node::Given(0),
                Node::Un(Unop::Sqrt, 0),
                Node::Bin(Binop::Mul, 0, 1),
                Node::Bin(Binop::Mul, 2, 1),
                Node::Un(Unop::Neg, 3),
            ],
        ];
        for nodes in ways {
            near(
                &coefficients(nodes, 1.0, 5),
                &[1.0, -1.0, 1.0, -1.0, 1.0, -1.0],
            );
        }
    }

    #[test]
    fn functions_agree_with_each_other() {
        // Each of these is zero for every x, so adding them to the rate x changes no coefficient.
        let mut nodes = vec![Node::Given(0), Node::Number(Interval::ONE)];
        let mut add = |node: Node| {
            nodes.push(node);
            nodes.len() - 1
        };
        let mut total = 0;
        let (x, one) = (0, 1);
        let [sin, cos, tan, sinh, cosh, tanh, atan] = [
            Unop::Sin,
            Unop::Cos,
            Unop::Tan,
            Unop::Sinh,
            Unop::Cosh,
            Unop::Tanh,
            Unop::Atan,
        ]
        .map(|op| add(Node::Un(op, x)));
        let back = add(Node::Un(Unop::Tan, atan));
        let root = add(Node::Power(x, 0.5));
        let log = add(Node::Un(Unop::Ln, x));
        let exp = add(Node::Un(Unop::Exp, log));
        // a b + c d - e f
        for [a, b, c, d, e, f] in [
            [sin, sin, cos, cos, one, one],
            [sinh, sinh, one, one, cosh, cosh],
            [tan, cos, tan, cos, sin, one],
            [tanh, cosh, tanh, cosh, sinh, one],
            [back, one, back, one, x, one],
            [root, root, root, root, x, one],
            [exp, one, exp, one, x, one],
        ] {
            let first = add(Node::Bin(Binop::Mul, a, b));
            let second = add(Node::Bin(Binop::Mul, c, d));
            let third = add(Node::Bin(Binop::Mul, e, f));
            // Where the first two are the same, the third counts twice.
            let sum = if (a, b) == (c, d) {
                add(Node::Bin(Binop::Sub, first, third))
            } else {
                let sum = add(Node::Bin(Binop::Add, first, second));
                add(Node::Bin(Binop::Sub, sum, third))
            };
            total = add(Node::Bin(Binop::Add, total, sum));
        }
        let found = coefficients(nodes, 0.5, 6);
        let mut wanted = 0.5;
        for (k, c) in found.iter().enumerate() {
            assert!(
                c.contains(wanted) && c.width() < 1e-10,
                "{k}: {c:?} and {wanted}"
            );
            wanted /= k as f64 + 1.0;
        }
    }
}
