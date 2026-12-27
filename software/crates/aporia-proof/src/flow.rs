//! The solution of a differential equation, enclosed: not what a method makes of it, but what it is.
//!
//! Each step of time has two halves. First a box is found that the solution cannot leave: if one step of
//! Picard's iteration maps it into itself, the solution exists and stays inside (the Picard-Lindelof
//! theorem). Then the solution is a Taylor polynomial from the start of the step, plus Lagrange's
//! remainder, which is enclosed over that box.
//!
//! A box that is turned and boxed in again grows, and after some turns there is nothing left of the
//! enclosure (Moore's wrapping effect). So the set is kept as a point plus a small box in a frame that
//! turns with the flow (Lohner, 1987).

use crate::interval::{Interval, Reading::Exact};
use crate::series::{Number, System};

/// The order of the Taylor polynomial: the remainder goes with this power of the step.
const ORDER: usize = 12;
/// Time is measured in parts of this, so that the steps add up without rounding.
const TICKS: f64 = 1_073_741_824.0;
const MOST_STEPS: usize = 4000;

type Vector = Vec<Interval>;
type Matrix = Vec<Vec<Interval>>;

/// What is known at the end of a flow.
#[derive(Clone, Debug)]
pub struct End {
    /// Every value each state can have.
    pub states: Vector,
    /// The derivatives of each state with respect to the inputs of the model.
    pub slopes: Matrix,
    /// How much work it was, about as the steps of a program are counted.
    pub work: u64,
}

/// Follow the system for its whole duration, from every start in `given`, whose derivatives with respect to
/// the inputs are `slopes`.
pub fn follow(system: &System, given: &[Interval], slopes: &Matrix) -> Option<End> {
    follow_with(system, given, slopes, 1.0)
}

/// The same with steps that may be so long that the remainder is `loose` times what is usually allowed. The
/// result is wider and as true.
fn follow_with(system: &System, given: &[Interval], slopes: &Matrix, loose: f64) -> Option<End> {
    let mut set = Set::new(given, slopes);
    set.allowed = loose;
    let mut step = TICKS / 16.0;
    let mut now = 0.0;
    let mut taken = 0;
    while now < TICKS {
        taken += 1;
        if taken > MOST_STEPS {
            return None;
        }
        let most = TICKS - now;
        let (length, better) = set.advance(system, step.min(most))?;
        now += length;
        step = better.max(1.0);
    }
    let states = system.rates.len();
    let each = (system.nodes.len() * ORDER * ORDER * (1 + given.len()) / 5) as u64;
    Some(End {
        slopes: set.derivatives()[..states].to_vec(),
        states: set.all[..states].to_vec(),
        work: taken as u64 * each,
    })
}

/// `centre + frame * rest`, and the derivatives with respect to the inputs as `slopes + frame * loose`.
struct Set {
    centre: Vec<f64>,
    frame: Vec<Vec<f64>>,
    rest: Vector,
    /// The same set as a box.
    all: Vector,
    slopes: Matrix,
    loose: Matrix,
    /// What the remainder of a step may be, as a multiple of what is hardly noticed.
    allowed: f64,
}

fn point(v: f64) -> Interval {
    Interval::point(v)
}

fn dot<'a>(pairs: impl Iterator<Item = (Interval, &'a Interval)>) -> Interval {
    pairs.fold(Interval::ZERO, |sum, (a, b)| {
        if a == Interval::ZERO || *b == Interval::ZERO {
            sum
        } else {
            sum.add(&a.mul(b, Exact), Exact)
        }
    })
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let columns = b.first().map_or(0, Vec::len);
    a.iter()
        .map(|row| {
            (0..columns)
                .map(|j| dot(row.iter().copied().zip(b.iter().map(|r| &r[j]))))
                .collect()
        })
        .collect()
}

fn applied(a: &Matrix, x: &Vector) -> Vector {
    a.iter()
        .map(|row| dot(row.iter().copied().zip(x)))
        .collect()
}

fn points(a: &[Vec<f64>]) -> Matrix {
    a.iter()
        .map(|row| row.iter().map(|v| point(*v)).collect())
        .collect()
}

impl Set {
    fn new(given: &[Interval], slopes: &Matrix) -> Self {
        let n = given.len();
        let centre: Vec<f64> = given.iter().map(Interval::midpoint).collect();
        let inputs = slopes.first().map_or(0, Vec::len);
        Self {
            rest: given
                .iter()
                .zip(&centre)
                .map(|(g, c)| g.sub(&point(*c), Exact))
                .collect(),
            centre,
            frame: (0..n)
                .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
                .collect(),
            all: given.to_vec(),
            slopes: slopes.clone(),
            loose: vec![vec![Interval::ZERO; inputs]; n],
            allowed: 1.0,
        }
    }

    fn derivatives(&self) -> Matrix {
        let loose = product(&points(&self.frame), &self.loose);
        self.slopes
            .iter()
            .zip(&loose)
            .map(|(a, b)| a.iter().zip(b).map(|(a, b)| a.add(b, Exact)).collect())
            .collect()
    }

    /// One step of at most `length` ticks. Returns how long it was, and what to try next.
    fn advance(&mut self, system: &System, mut length: f64) -> Option<(f64, f64)> {
        let n = self.all.len();
        let units = |values: &[Interval]| -> Vec<Number> {
            values
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let mut out = Number::constant(*v, n);
                    out.slopes[i] = Interval::ONE;
                    out
                })
                .collect()
        };
        let states = system.rates.len();
        loop {
            if length < 1.0 {
                return None;
            }
            length = length.floor();
            let h = point(length / TICKS);
            let inside = self.stays_in(system, &h);
            let last = inside
                .as_ref()
                .and_then(|b| system.solution(&units(b), ORDER));
            let (Some(inside), Some(last)) = (inside, last) else {
                length /= 2.0;
                continue;
            };
            let power = (0..ORDER).fold(Interval::ONE, |p, _| p.mul(&h, Exact));
            // Lagrange's remainder: the last coefficient, somewhere in the box, times h^ORDER.
            let remainder: Vector = last
                .iter()
                .map(|c| c[ORDER].value.mul(&power, Exact))
                .collect();
            let excess = remainder
                .iter()
                .zip(&self.all)
                .map(|(r, all)| {
                    let allowed = 2e-17 * all.magnitude().max(1e-3) + 1e-3 * all.width();
                    r.magnitude() / (allowed * self.allowed)
                })
                .fold(1e-30_f64, f64::max);
            let change = 0.8 * excess.powf(-1.0 / ORDER as f64);
            if excess > 1.0 {
                length *= change.clamp(0.1, 0.8);
                continue;
            }
            // The derivatives of the remainder: of the coefficient, times those of the solution on the way.
            let growth = growth(&last, states, &h)?;
            let mut jacobian: Matrix = (0..n)
                .map(|i| {
                    (0..n)
                        .map(|j| {
                            if i >= states {
                                return if i == j {
                                    Interval::ONE
                                } else {
                                    Interval::ZERO
                                };
                            }
                            let own = &last[i][ORDER].slopes;
                            let spread = own.iter().fold(Interval::ZERO, |sum, s| {
                                sum.add(&s.mul(&growth, Exact), Exact)
                            });
                            own[j].add(&spread, Exact).mul(&power, Exact)
                        })
                        .collect()
                })
                .collect();
            // The mean value theorem is used between the centre and every point, so both belong to the box.
            let wide: Vector = self
                .all
                .iter()
                .zip(&self.centre)
                .map(|(all, c)| all.hull(&point(*c)))
                .collect();
            let whole = system.solution(&units(&wide), ORDER - 1)?;
            for (row, coefficients) in jacobian.iter_mut().zip(&whole) {
                for (j, entry) in row.iter_mut().enumerate() {
                    *entry = entry.add(&horner(coefficients, &h, |c| c.slopes[j]), Exact);
                }
            }
            let centre: Vec<Number> = self
                .centre
                .iter()
                .map(|c| Number::constant(point(*c), 0))
                .collect();
            let centre = system.solution(&centre, ORDER - 1)?;
            let mut middle: Vector = self.centre.iter().map(|c| point(*c)).collect();
            for (i, coefficients) in centre.iter().enumerate() {
                middle[i] = horner(coefficients, &h, |c| c.value).add(&remainder[i], Exact);
            }
            self.moved(&middle, &jacobian, &inside)?;
            return Some((length, length * change.clamp(0.8, 2.0)));
        }
    }

    /// A box that no solution from the set leaves for as long as `h`.
    fn stays_in(&self, system: &System, h: &Interval) -> Option<Vector> {
        let time = Interval::new(0.0, h.hi);
        let after = |all: &Vector| -> Option<Vector> {
            let given: Vec<Number> = all.iter().map(|v| Number::constant(*v, 0)).collect();
            let rates = system.solution(&given, 1)?;
            let mut out = self.all.clone();
            for (o, rate) in out.iter_mut().zip(&rates) {
                *o = o.add(&time.mul(&rate[1].value, Exact), Exact);
            }
            Some(out)
        };
        let mut guess = after(&self.all)?;
        for _ in 0..4 {
            for (g, start) in guess.iter_mut().zip(&self.all) {
                *g = g.hull(start);
                let room = 0.1 * g.width() + 1e-300;
                *g = Interval::new(g.lo - room, g.hi + room);
            }
            let next = after(&guess)?;
            let states = system.rates.len();
            let mut pairs = next.iter().zip(&guess).take(states);
            if pairs.all(|(n, g)| g.lo <= n.lo && n.hi <= g.hi) {
                return Some(next);
            }
            guess = next;
        }
        None
    }

    /// The set after a step that takes the centre to `middle` and has the derivatives `jacobian`.
    fn moved(&mut self, middle: &Vector, jacobian: &Matrix, inside: &Vector) -> Option<()> {
        let turned = product(jacobian, &points(&self.frame));
        let sizes: Vec<f64> = self.rest.iter().map(Interval::magnitude).collect();
        let frame = orthogonal(&turned, &sizes);
        let back = inverse(&frame)?;
        self.centre = middle.iter().map(Interval::midpoint).collect();
        let off: Vector = middle
            .iter()
            .zip(&self.centre)
            .map(|(m, c)| m.sub(&point(*c), Exact))
            .collect();
        let step = product(&back, &turned);
        let add = |a: Vec<Interval>, b: Vec<Interval>| -> Vec<Interval> {
            a.iter().zip(&b).map(|(a, b)| a.add(b, Exact)).collect()
        };
        self.rest = add(applied(&step, &self.rest), applied(&back, &off));

        let slopes = product(jacobian, &self.slopes);
        let near: Vec<Vec<f64>> = slopes
            .iter()
            .map(|row| row.iter().map(Interval::midpoint).collect())
            .collect();
        let off: Matrix = slopes
            .iter()
            .zip(&near)
            .map(|(row, near)| {
                row.iter()
                    .zip(near)
                    .map(|(v, m)| v.sub(&point(*m), Exact))
                    .collect()
            })
            .collect();
        self.loose = product(&step, &self.loose)
            .into_iter()
            .zip(product(&back, &off))
            .map(|(a, b)| add(a, b))
            .collect();
        self.slopes = points(&near);

        self.frame = frame;
        let turned = applied(&points(&self.frame), &self.rest);
        for (i, all) in self.all.iter_mut().enumerate() {
            let next = point(self.centre[i]).add(&turned[i], Exact);
            *all = next.meet(&inside[i]);
        }
        self.all.iter().all(Interval::is_bounded).then_some(())
    }
}

/// `sum of c_k h^k` over the coefficients.
fn horner(coefficients: &[Number], h: &Interval, of: impl Fn(&Number) -> Interval) -> Interval {
    let mut parts = coefficients.iter().rev();
    let last = parts.next().map_or(Interval::ZERO, &of);
    parts.fold(last, |sum, c| sum.mul(h, Exact).add(&of(c), Exact))
}

/// How far the derivatives of the solution can be from the identity during the step. They solve
/// `V' = f'(x) V`, so by Gronwall's inequality the distance is at most `exp(L h) - 1`, where `L` bounds the
/// sums of the rows of `f'`.
fn growth(last: &[Vec<Number>], states: usize, h: &Interval) -> Option<Interval> {
    let mut most = Interval::ZERO;
    for state in last.iter().take(states) {
        let row = state[1].slopes.iter().fold(Interval::ZERO, |sum, s| {
            sum.add(&point(s.magnitude()), Exact)
        });
        most.hi = most.hi.max(row.hi);
    }
    let exponent = point(most.hi).mul(h, Exact);
    let size = crate::elementary::exp(exponent)
        .sub(&Interval::ONE, Exact)
        .hi;
    size.is_finite().then(|| Interval::new(-size, size))
}

/// Columns at right angles that follow those of the matrix, the ones with the largest part of the set first
/// (Gram and Schmidt).
fn orthogonal(a: &Matrix, sizes: &[f64]) -> Vec<Vec<f64>> {
    let n = a.len();
    let column = |j: usize| -> Vec<f64> { a.iter().map(|row| row[j].midpoint()).collect() };
    let length = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mut order: Vec<usize> = (0..n).collect();
    let weight: Vec<f64> = (0..n).map(|j| length(&column(j)) * sizes[j]).collect();
    order.sort_by(|a, b| weight[*b].total_cmp(&weight[*a]).then(a.cmp(b)));
    let mut out: Vec<Vec<f64>> = Vec::new();
    // Where two columns are nearly parallel, a unit vector takes the place of the second.
    let units = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect());
    let candidates = order.iter().map(|j| column(*j)).chain(units);
    for candidate in candidates.collect::<Vec<Vec<f64>>>() {
        if out.len() == n {
            break;
        }
        let whole = length(&candidate);
        let mut v = candidate;
        for _ in 0..2 {
            for q in &out {
                let part: f64 = v.iter().zip(q).map(|(a, b)| a * b).sum();
                v.iter_mut().zip(q).for_each(|(a, b)| *a -= part * b);
            }
        }
        let left = length(&v);
        if left.is_finite() && left > 1e-9 * whole {
            out.push(v.iter().map(|x| x / left).collect());
        }
    }
    // They were made as rows.
    (0..n)
        .map(|i| (0..n).map(|j| out[j][i]).collect())
        .collect()
}

/// The inverse of a matrix whose columns are nearly orthonormal: its transpose, up to a factor that is
/// nearly one and is enclosed by Neumann's series.
fn inverse(q: &[Vec<f64>]) -> Option<Matrix> {
    let n = q.len();
    let transposed: Matrix = (0..n)
        .map(|i| (0..n).map(|j| point(q[j][i])).collect())
        .collect();
    let near_one = product(&transposed, &points(q));
    let mut off = 0.0_f64;
    for (i, row) in near_one.iter().enumerate() {
        let sum = row.iter().enumerate().fold(Interval::ZERO, |sum, (j, v)| {
            let one = if i == j {
                Interval::ONE
            } else {
                Interval::ZERO
            };
            sum.add(&point(v.sub(&one, Exact).magnitude()), Exact)
        });
        off = off.max(sum.hi);
    }
    let size = point(off).div(&Interval::ONE.sub(&point(off), Exact), Exact)?;
    if off >= 0.5 {
        return None;
    }
    let loose = Interval::new(-size.hi, size.hi);
    let factor: Matrix = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    if i == j {
                        Interval::ONE.add(&loose, Exact)
                    } else {
                        loose
                    }
                })
                .collect()
        })
        .collect();
    Some(product(&factor, &transposed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::series::Node;
    use aporia_ir::{Binop, Unop};

    /// A system whose nodes begin with the given quantities, for a time that is one number.
    fn system(given: usize, mut nodes: Vec<Node>, rates: Vec<usize>, time: f64) -> System {
        let mut all: Vec<Node> = (0..given).map(Node::Given).collect();
        all.append(&mut nodes);
        all.push(Node::Number(point(time)));
        System {
            duration: all.len() - 1,
            nodes: all,
            rates,
        }
    }

    fn identity(n: usize) -> Matrix {
        (0..n)
            .map(|i| (0..n).map(|j| point(f64::from(u8::from(i == j)))).collect())
            .collect()
    }

    fn from(system: &System, start: &[Interval]) -> End {
        follow(system, start, &identity(start.len())).expect("there is a solution")
    }

    fn holds(range: Interval, v: f64, most: f64, what: &str) {
        assert!(range.contains(v), "{what}: {v} is not in {range:?}");
        assert!(range.width() <= most, "{what}: {range:?} is wide");
    }

    /// The right side of a system of two states, in plain numbers.
    type Rates = fn(&[f64]) -> [f64; 2];

    /// x' = v, v' = -x
    fn oscillator(time: f64) -> System {
        system(2, vec![Node::Un(Unop::Neg, 0)], vec![1, 2], time)
    }

    #[test]
    fn known_solutions() {
        // x' = -r x, where r is given.
        let decay = system(
            2,
            vec![Node::Bin(Binop::Mul, 0, 1), Node::Un(Unop::Neg, 2)],
            vec![3],
            3.0,
        );
        let end = from(&decay, &[point(1.0), point(0.7)]);
        let exact = (-2.1_f64).exp();
        holds(end.states[0], exact, 1e-14, "decay");
        holds(end.slopes[0][0], exact, 1e-13, "with respect to the start");
        holds(
            end.slopes[0][1],
            -3.0 * exact,
            1e-13,
            "with respect to the rate",
        );
        // x' = x^2 from 1 is 1/(1 - t).
        let growing = system(1, vec![Node::Bin(Binop::Mul, 0, 0)], vec![1], 0.75);
        let end = from(&growing, &[point(1.0)]);
        holds(end.states[0], 4.0, 1e-11, "1/(1 - t)");
        holds(end.slopes[0][0], 16.0, 1e-9, "its slope");
    }

    #[test]
    fn the_remainder_carries_what_long_steps_leave_out() {
        // With a remainder of up to a hundredth the polynomial alone misses the solution.
        let end = |system: &System, start: &[Interval]| {
            follow_with(system, start, &identity(start.len()), 1e15).expect("there is a solution")
        };
        let turn = end(&oscillator(3.0), &[point(1.0), point(0.0)]);
        let growing = system(1, vec![Node::Bin(Binop::Mul, 0, 0)], vec![1], 0.75);
        let grown = end(&growing, &[point(1.0)]);
        for (range, exact) in [
            (turn.states[0], 3.0_f64.cos()),
            (turn.states[1], -(3.0_f64.sin())),
            (turn.slopes[0][0], 3.0_f64.cos()),
            (grown.states[0], 4.0),
            (grown.slopes[0][0], 16.0),
        ] {
            assert!(range.contains(exact), "{exact} is not in {range:?}");
            assert!(range.width() > 1e-11, "{range:?}: the steps were not long");
        }
    }

    #[test]
    fn a_box_that_is_left_is_no_enclosure() {
        // From 1 the solution 1/(1 - t) is at 2 after half a second, and on the way it leaves every box that
        // one step of Picard's iteration suggests at first.
        let growing = system(1, vec![Node::Bin(Binop::Mul, 0, 0)], vec![1], 1.0);
        let set = Set::new(&[point(1.0)], &identity(1));
        for h in [0.05, 0.1, 0.2, 0.5, 0.9] {
            if let Some(all) = set.stays_in(&growing, &point(h)) {
                assert!(all[0].contains(1.0 / (1.0 - h)), "{h}: {all:?}");
            }
        }
        assert!(set.stays_in(&growing, &point(0.05)).is_some());
        assert!(set.stays_in(&growing, &point(1.0)).is_none());
    }

    #[test]
    fn where_the_solution_ends_nothing_is_claimed() {
        // 1/(1 - t) does not exist at t = 1.
        let growing = system(1, vec![Node::Bin(Binop::Mul, 0, 0)], vec![1], 1.0);
        assert!(follow(&growing, &[point(1.0)], &identity(1)).is_none());
    }

    #[test]
    fn a_box_that_turns_does_not_grow() {
        // Ten turns of an oscillator, for a box of starts that is a thousandth wide.
        let turns = 20.0 * std::f64::consts::PI;
        let start = [Interval::new(1.0, 1.001), Interval::new(-0.0005, 0.0005)];
        let end = from(&oscillator(turns), &start);
        holds(end.states[0], 1.0005, 0.0025, "the place");
        holds(end.states[1], 0.0, 0.0025, "the speed");
        holds(end.slopes[0][0], 1.0, 0.01, "its slope");
        // Backwards in time it comes back.
        let back = oscillator(-turns);
        let end = from(&back, &[point(0.3), point(-0.4)]);
        holds(end.states[0], 0.3, 1e-11, "backwards");
    }

    #[test]
    fn the_same_as_many_small_steps_of_another_method() {
        // Lotka and Volterra: x' = x (a - y), y' = y (x - b), and Van der Pol: x' = y, y' = m (1 - x^2) y - x.
        let hunters = system(
            4,
            vec![
                Node::Bin(Binop::Sub, 2, 1),
                Node::Bin(Binop::Mul, 0, 4),
                Node::Bin(Binop::Sub, 0, 3),
                Node::Bin(Binop::Mul, 1, 6),
            ],
            vec![5, 7],
            6.0,
        );
        let vibration = system(
            3,
            vec![
                Node::Bin(Binop::Mul, 0, 0),
                Node::Number(Interval::ONE),
                Node::Bin(Binop::Sub, 4, 3),
                Node::Bin(Binop::Mul, 5, 1),
                Node::Bin(Binop::Mul, 6, 2),
                Node::Bin(Binop::Sub, 7, 0),
            ],
            vec![1, 8],
            6.0,
        );
        let cases: [(&System, Rates, Vec<Interval>); 2] = [
            (
                &hunters,
                |z| [z[0] * (z[2] - z[1]), z[1] * (z[0] - z[3])],
                vec![
                    Interval::new(1.0, 1.001),
                    Interval::new(0.5, 0.501),
                    Interval::new(1.0, 1.001),
                    point(0.8),
                ],
            ),
            (
                &vibration,
                |z| [z[1], z[2] * (1.0 - z[0] * z[0]) * z[1] - z[0]],
                vec![
                    Interval::new(0.5, 0.501),
                    point(0.1),
                    Interval::new(1.0, 1.001),
                ],
            ),
        ];
        for (system, rates, start) in cases {
            let end = from(system, &start);
            // Runge and Kutta's method with steps so small that its error is below 1e-9.
            let run = |z: &[f64]| -> Vec<f64> {
                let steps = 20_000;
                let h = 6.0 / f64::from(steps);
                let mut z = z.to_vec();
                for _ in 0..steps {
                    let at = |k: [f64; 2], by: f64| {
                        let mut to = z.clone();
                        to[0] += k[0] * by;
                        to[1] += k[1] * by;
                        rates(&to)
                    };
                    let a = rates(&z);
                    let b = at(a, h / 2.0);
                    let c = at(b, h / 2.0);
                    let d = at(c, h);
                    for i in 0..2 {
                        z[i] += h / 6.0 * (a[i] + 2.0 * (b[i] + c[i]) + d[i]);
                    }
                }
                z
            };
            for corner in 0..16u32 {
                let z: Vec<f64> = start
                    .iter()
                    .enumerate()
                    .map(|(i, s)| if corner >> i & 1 == 0 { s.lo } else { s.hi })
                    .collect();
                let found = run(&z);
                for i in 0..2 {
                    let range = end.states[i];
                    let near = Interval::new(range.lo - 1e-9, range.hi + 1e-9);
                    assert!(
                        near.contains(found[i]),
                        "{i}: {found:?} is not in {range:?}"
                    );
                    assert!(range.width() < 0.1, "{range:?} says little");
                }
                // The derivatives, from two runs that start close to each other.
                for j in 0..start.len() {
                    let mut other = z.clone();
                    other[j] += 1e-6;
                    let slope = (run(&other)[0] - found[0]) / 1e-6;
                    let range = end.slopes[0][j];
                    let near = Interval::new(range.lo - 1e-3, range.hi + 1e-3);
                    assert!(near.contains(slope), "{j}: {slope} is not in {range:?}");
                }
            }
        }
    }
}
