//! How many points of a box solve as many equations, for every input of a box.
//!
//! Krawczyk's operator, K(X) = m - Y f(m) + (I - Y F'(X)) (X - m), where m is the middle of the box X of the
//! unknowns, F'(X) encloses the derivatives on it and Y is near the inverse of the derivative at m (R. Krawczyk,
//! 1969). Every solution that X has lies in K(X). If K(X) lies inside X, there is one (Brouwer's fixed point
//! theorem), and there is no second one (R. E. Moore, 1977). So each solution is shut into a box of its own, and the
//! rest of the range is cut until each piece is shown to have none.

use crate::evaluate::{Residual, residuals};
use crate::interval::{Interval, Reading::Exact};
use aporia_ir::{Meaning, Model};

/// Pieces of the range that may be looked at.
const MOST_PIECES: usize = 600;
/// Narrower than this share of its range a piece is not cut further.
const NARROWEST: f64 = 1e-7;
/// The half widths tried for the box of a solution, as shares of the range.
const HALVES: [f64; 9] = [0.2, 0.08, 0.03, 1e-2, 3e-3, 1e-3, 1e-4, 1e-6, 1e-8];

/// A box of the unknowns.
pub type Piece = Vec<Interval>;

/// The solutions of a line, for every input of a box.
pub struct Solved {
    /// Those inside the range: an enclosure of each.
    pub roots: Vec<Piece>,
    /// Boxes that have exactly one solution each, also of the ones just outside the range.
    pub shut: Vec<Piece>,
}

struct Look<'a> {
    model: &'a Model,
    equation: &'a Meaning,
    inputs: &'a [Interval],
    range: Piece,
    steps: &'a mut u64,
}

impl Look<'_> {
    fn at(&mut self, x: &[Interval]) -> Option<Vec<Residual>> {
        residuals(self.model, self.equation, self.inputs, x, self.steps)
    }

    /// K(X), with the residuals on X that were found on the way.
    fn krawczyk(&mut self, x: &[Interval]) -> Option<(Piece, Vec<Residual>)> {
        let n = x.len();
        let centre: Vec<Interval> = x.iter().map(|v| Interval::point(v.midpoint())).collect();
        let there = self.at(&centre)?;
        let across = self.at(x)?;
        let from = self.inputs.len();
        let middle: Vec<Vec<f64>> = (across.iter())
            .map(|(_, slopes)| slopes[from..].iter().map(Interval::midpoint).collect())
            .collect();
        let inverse = inverted(middle)?;
        let mut out = Vec::with_capacity(n);
        for (i, row) in inverse.iter().enumerate() {
            let mut value = centre[i];
            for (y, (f, _)) in row.iter().zip(&there) {
                value = value.sub(&Interval::point(*y).mul(f, Exact), Exact);
            }
            for j in 0..n {
                let mut factor = Interval::point(f64::from(u8::from(i == j)));
                for (y, (_, slopes)) in row.iter().zip(&across) {
                    let part = Interval::point(*y).mul(&slopes[from + j], Exact);
                    factor = factor.sub(&part, Exact);
                }
                let off = x[j].sub(&centre[j], Exact);
                value = value.add(&factor.mul(&off, Exact), Exact);
            }
            out.push(value);
        }
        Some((out, across))
    }

    /// Newton's method in binary64 for the inputs in the middle of their ranges, from one start.
    fn near(&mut self, mut x: Vec<f64>) -> Option<Vec<f64>> {
        let from = self.inputs.len();
        let middle: Vec<Interval> = (self.inputs.iter())
            .map(|r| Interval::point(r.midpoint()))
            .collect();
        for _ in 0..40 {
            let at: Piece = x.iter().map(|v| Interval::point(*v)).collect();
            let found = residuals(self.model, self.equation, &middle, &at, self.steps)?;
            let slopes = (found.iter())
                .map(|(_, s)| s[from..].iter().map(Interval::midpoint).collect())
                .collect();
            let inverse = inverted(slopes)?;
            let mut arrived = true;
            for ((v, row), range) in x.iter_mut().zip(&inverse).zip(&self.range) {
                let by: f64 = row
                    .iter()
                    .zip(&found)
                    .map(|(y, f)| y * f.0.midpoint())
                    .sum();
                let next = (*v - by).clamp(
                    range.lo - 0.1 * range.width(),
                    range.hi + 0.1 * range.width(),
                );
                arrived &= (next - *v).abs() <= 1e-10 * range.width();
                *v = next;
            }
            if arrived {
                return Some(x);
            }
        }
        None
    }

    /// The places where Newton's method settles, from a grid of starts.
    fn places(&mut self) -> Vec<Vec<f64>> {
        let n = self.range.len();
        let along: usize = if n < 3 { 5 } else { 3 };
        let mut out: Vec<Vec<f64>> = Vec::new();
        for start in 0..along.pow(n as u32) {
            let from = (self.range.iter().enumerate())
                .map(|(j, r)| {
                    let digit = start / along.pow(j as u32) % along;
                    r.lo + (digit as f64 + 0.5) / along as f64 * r.width()
                })
                .collect();
            let Some(found) = self.near(from) else {
                continue;
            };
            let same = |other: &Vec<f64>| {
                let apart = other.iter().zip(&found).zip(&self.range);
                apart
                    .into_iter()
                    .all(|((a, b), r)| (a - b).abs() <= 1e-6 * r.width())
            };
            if !out.iter().any(same) {
                out.push(found);
            }
        }
        out
    }

    /// A box around `place` that is shown to have exactly one solution, apart from the ones before it, and an
    /// enclosure of that solution.
    fn shut(&mut self, place: &[f64], before: &[Piece]) -> Option<(Piece, Piece)> {
        for half in HALVES {
            let around: Piece = (place.iter().zip(&self.range))
                .map(|(v, r)| Interval::new(v - half * r.width(), v + half * r.width()))
                .collect();
            if before.iter().any(|other| overlap(other, &around)) {
                continue;
            }
            let Some((image, _)) = self.krawczyk(&around) else {
                continue;
            };
            let inside = (image.iter().zip(&around)).all(|(k, x)| k.lo > x.lo && k.hi < x.hi);
            if inside {
                let root = self.narrowed(image);
                return Some((around, root));
            }
        }
        None
    }

    /// The solution in `x`, which has one, cut down while that helps.
    fn narrowed(&mut self, mut x: Piece) -> Piece {
        for _ in 0..12 {
            let Some((image, _)) = self.krawczyk(&x) else {
                break;
            };
            let next: Piece = x.iter().zip(&image).map(|(x, k)| x.meet(k)).collect();
            let narrower = next
                .iter()
                .zip(&x)
                .any(|(a, b)| a.width() < 0.9 * b.width());
            x = next;
            if !narrower {
                break;
            }
        }
        x
    }

    /// Whether no solution is in the piece that is not in one of the shut boxes.
    fn without(&mut self, shut: &[Piece]) -> Option<()> {
        let mut waiting = vec![self.range.clone()];
        let mut looked = 0;
        while let Some(piece) = waiting.pop() {
            if shut.iter().any(|b| within(&piece, b)) {
                continue;
            }
            looked += 1;
            if looked > MOST_PIECES {
                return None;
            }
            let whole = self.at(&piece)?;
            if whole.iter().any(|(f, _)| f.lo > 0.0 || f.hi < 0.0) {
                continue;
            }
            if let Some((image, _)) = self.krawczyk(&piece)
                && image
                    .iter()
                    .zip(&piece)
                    .any(|(k, x)| k.hi < x.lo || k.lo > x.hi)
            {
                continue;
            }
            // Cut the side that is widest for its range.
            let share = |j: usize| piece[j].width() / self.range[j].width();
            let widest = (0..piece.len()).max_by(|a, b| share(*a).total_cmp(&share(*b)))?;
            let middle = piece[widest].midpoint();
            let Interval { lo, hi } = piece[widest];
            if share(widest) <= NARROWEST || middle <= lo || middle >= hi {
                return None;
            }
            for half in [Interval::new(lo, middle), Interval::new(middle, hi)] {
                let mut part = piece.clone();
                part[widest] = half;
                waiting.push(part);
            }
        }
        Some(())
    }
}

fn overlap(a: &[Interval], b: &[Interval]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.lo <= b.hi && b.lo <= a.hi)
}

fn within(a: &[Interval], b: &[Interval]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.lo >= b.lo && a.hi <= b.hi)
}

/// The inverse of a small matrix, by elimination with pivots, in binary64. It only has to be near.
fn inverted(mut matrix: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    let mut out: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect())
        .collect();
    for column in 0..n {
        let best = (column..n).max_by(|a, b| {
            matrix[*a][column]
                .abs()
                .total_cmp(&matrix[*b][column].abs())
        })?;
        matrix.swap(column, best);
        out.swap(column, best);
        let pivot = matrix[column][column];
        if !pivot.is_finite() || pivot.abs() < 1e-300 {
            return None;
        }
        for k in 0..n {
            matrix[column][k] /= pivot;
            out[column][k] /= pivot;
        }
        for row in (0..n).filter(|r| *r != column) {
            let factor = matrix[row][column];
            for k in 0..n {
                matrix[row][k] -= factor * matrix[column][k];
                out[row][k] -= factor * out[column][k];
            }
        }
    }
    out.iter().flatten().all(|v| v.is_finite()).then_some(out)
}

/// Every solution of the equations in their range, for every input of the box: `None` where that is not shown.
pub fn solve(
    model: &Model,
    equation: &Meaning,
    inputs: &[Interval],
    steps: &mut u64,
) -> Option<Solved> {
    let Meaning::System { unknowns, .. } = equation else {
        return None;
    };
    let range: Piece = (unknowns.iter())
        .map(|(_, lo, hi)| Interval::new(*lo, *hi))
        .collect();
    let mut look = Look {
        model,
        equation,
        inputs,
        range: range.clone(),
        steps,
    };
    let mut shut: Vec<Piece> = Vec::new();
    let mut roots = Vec::new();
    for place in look.places() {
        if shut
            .iter()
            .any(|b| b.iter().zip(&place).all(|(r, v)| r.contains(*v)))
        {
            continue;
        }
        let (around, root) = look.shut(&place, &shut)?;
        shut.push(around);
        if within(&root, &range) {
            roots.push(root);
        } else if overlap(&root, &range) {
            // At a side of the range: whether it is in is not known.
            return None;
        }
    }
    look.without(&shut)?;
    Some(Solved { roots, shut })
}

/// How the one solution moves with each input, unknown by unknown: by the implicit function theorem the derivatives
/// of the solution are `-F_x^-1 F_p`. `None` where `F_x` may not be invertible.
pub fn moves(
    model: &Model,
    equation: &Meaning,
    inputs: &[Interval],
    root: &[Interval],
    steps: &mut u64,
) -> Option<Vec<Vec<Interval>>> {
    let found = residuals(model, equation, inputs, root, steps)?;
    let from = inputs.len();
    let n = root.len();
    let own: Vec<Vec<Interval>> = found.iter().map(|(_, s)| s[from..].to_vec()).collect();
    let whole = determinant(&own);
    if whole.lo <= 0.0 && whole.hi >= 0.0 {
        return None;
    }
    let mut out = vec![Vec::with_capacity(from); n];
    for input in 0..from {
        // Cramer's rule.
        for (column, row) in out.iter_mut().enumerate() {
            let mut replaced = own.clone();
            for (line, (_, slopes)) in replaced.iter_mut().zip(&found) {
                line[column] = slopes[input].neg();
            }
            row.push(determinant(&replaced).div(&whole, Exact)?);
        }
    }
    Some(out)
}

/// Of at most three rows, by cofactors.
fn determinant(rows: &[Vec<Interval>]) -> Interval {
    if let [row] = rows {
        return row[0];
    }
    let mut total = Interval::ZERO;
    for (column, first) in rows[0].iter().enumerate() {
        let rest: Vec<Vec<Interval>> = rows[1..]
            .iter()
            .map(|row| {
                let kept = row.iter().enumerate().filter(|(c, _)| *c != column);
                kept.map(|(_, v)| *v).collect()
            })
            .collect();
        let term = first.mul(&determinant(&rest), Exact);
        total = if column % 2 == 0 {
            total.add(&term, Exact)
        } else {
            total.sub(&term, Exact)
        };
    }
    total
}
