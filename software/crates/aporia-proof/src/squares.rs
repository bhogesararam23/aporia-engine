//! "Never negative on this box", shown by writing the polynomial as a sum of squares.
//!
//! On the box `-1 <= t <= 1` a polynomial that is positive can be written as
//! `s_0 + s_1 g_1 + ... + s_k g_k`, where each `g` is one of `1 - t`, `1 + t` and `1 - t^2`, and each `s`
//! is a sum of squares (Putinar's Positivstellensatz, 1993). A sum of squares is `m' Q m` for a vector
//! of polynomials `m` and a matrix `Q` without negative eigenvalues, so finding one is a
//! semidefinite program.
//!
//! The work is divided. A numerical method, which may be wrong, proposes the matrices. They are
//! rounded to fractions and corrected until the identity holds exactly, and then each matrix is
//! decomposed in fractions, which shows whether it has a negative eigenvalue. Only that last part
//! counts as proof. When nothing is found, nothing is said: there are polynomials that are
//! never negative and are no sum of squares (Motzkin, 1967).

use crate::exact::{Form, Monomial, Rational, Side, Written, simplest_between, spend};
use std::collections::BTreeMap;

/// What is tried, and not more: the work grows with a high power of all three.
const MOST_VARIABLES: usize = 4;
const HIGHEST_DEGREE: u32 = 6;
const LARGEST_MATRIX: usize = 20;
/// Rounds of the numerical method, and after how many the proposal is looked at.
const ROUNDS: usize = 1200;
const LOOK_EVERY: usize = 50;

type Matrix = Vec<Vec<f64>>;

/// One summand `g * m' Q m`.
struct Block {
    weight: Form,
    basis: Vec<Form>,
    /// `weight * basis[i] * basis[j]`, for `i <= j`, as numbers per monomial.
    products: Vec<Vec<(usize, Rational)>>,
}

impl Block {
    fn size(&self) -> usize {
        self.basis.len()
    }

    fn pairs(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let n = self.size();
        (0..n).flat_map(move |i| (i..n).map(move |j| (i, j)))
    }
}

/// One summand of a decomposition: `weight * basis' matrix basis`, in variables that run from -1 to 1. Of
/// the matrix there is the upper half, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Summand {
    pub weight: Written,
    pub basis: Vec<Written>,
    pub matrix: Vec<String>,
}

/// A decomposition that shows that `form` is never negative while its variables stay in `sides`.
pub fn never_negative(form: &Form, sides: &[Side]) -> Option<Vec<Summand>> {
    let old = form.variables();
    let half = form.degree().div_ceil(2);
    if old.is_empty() || old.len() > MOST_VARIABLES || form.degree() > HIGHEST_DEGREE {
        return None;
    }
    let form = centred(form, &old, sides)?;
    let n = old.len();
    // From each start some twenty steps, each with the form, its slopes and its curvatures.
    spend((3usize.pow(n as u32) + 40) * 10 * (1 + n + n * n) * form.terms().count())?;
    let zeros = zeros(&form, n)?;
    let mut weights = vec![(Form::one(), half)];
    for v in 0..n {
        let t = Form::variable(v);
        let one = Form::one();
        weights.push((one.plus(&t), half - 1));
        weights.push((one.minus(&t), half - 1));
        weights.push((one.minus(&t.power(2)?), half - 1));
    }
    let mut monomials: BTreeMap<Monomial, usize> = BTreeMap::new();
    let mut blocks = Vec::new();
    for (weight, degree) in weights {
        let basis = vanishing(&monomials_up_to(n, degree), &weight, &zeros, n)?;
        if basis.len() > LARGEST_MATRIX {
            return None;
        }
        let mut block = Block {
            weight,
            basis,
            products: Vec::new(),
        };
        for (i, j) in block.pairs().collect::<Vec<_>>() {
            let product = block
                .weight
                .times(&block.basis[i])?
                .times(&block.basis[j])?;
            let entry = product.terms().map(|(m, f)| {
                let next = monomials.len();
                (*monomials.entry(m.clone()).or_insert(next), f.clone())
            });
            block.products.push(entry.collect());
        }
        blocks.push(block);
    }
    let mut wanted = vec![Rational::zero(); monomials.len()];
    for (monomial, factor) in form.terms() {
        // A term no product has cannot be made.
        wanted[*monomials.get(monomial)?] = factor.clone();
    }
    propose(&blocks, &wanted)
}

/// The polynomial on the box from -1 to 1, with its variables numbered from 0.
fn centred(form: &Form, old: &[usize], sides: &[Side]) -> Option<Form> {
    let half = Rational::of(0.5)?;
    let mut out = form.clone();
    let shift = form.variables().last()? + 1;
    for (new, v) in old.iter().enumerate() {
        let (lo, hi) = sides.get(*v)?;
        let centre = lo.plus(hi).times(&half);
        let radius = hi.minus(lo).times(&half);
        let moved = Form::variable(shift + new)
            .scaled(&radius)
            .plus(&Form::number(&centre));
        out = out.with(*v, &moved)?;
    }
    for new in 0..old.len() {
        out = out.with(shift + new, &Form::variable(new))?;
    }
    Some(out)
}

fn monomials_up_to(variables: usize, degree: u32) -> Vec<Form> {
    let mut out = vec![Form::one()];
    let mut last = vec![(Form::one(), 0)];
    for _ in 0..degree {
        let mut next = Vec::new();
        for (form, first) in &last {
            for v in *first..variables {
                if let Some(product) = form.times(&Form::variable(v)) {
                    next.push((product, v));
                }
            }
        }
        out.extend(next.iter().map(|(f, _)| f.clone()));
        last = next;
    }
    out
}

/// A point where the polynomial is zero, or so near to it that it may be, and to which order.
struct Zero {
    at: Vec<f64>,
    order: usize,
}

/// The order of the first derivatives that are not all zero at the point.
fn order(form: &Form, at: &[f64], n: usize, scale: f64) -> usize {
    let mut forms = vec![form.clone()];
    let mut order = 0;
    while order < 6 && forms.iter().all(|f| f.approximate(at).abs() < 1e-5 * scale) {
        forms = forms
            .iter()
            .flat_map(|f| (0..n).map(|v| f.derivative(v)))
            .collect();
        order += 1;
    }
    order
}

/// Points of the box where the polynomial is zero.
///
/// Every summand of a decomposition has to vanish there, and to the same order at least, and a search
/// that does not know this has no room to move: the matrices it looks for all have an eigenvalue zero.
///
/// `None` when a point is found where it is negative.
fn zeros(form: &Form, n: usize) -> Option<Vec<Zero>> {
    let slopes: Vec<Form> = (0..n).map(|v| form.derivative(v)).collect();
    let curves: Vec<Vec<Form>> = slopes
        .iter()
        .map(|s| (0..n).map(|v| s.derivative(v)).collect())
        .collect();
    let scale: f64 = form.terms().map(|(_, f)| f.size().approximate()).sum();
    let mut out: Vec<Vec<f64>> = Vec::new();
    let mut seed = 1u64;
    // The corners and the middles of the sides first, and then points at random.
    let regular = 3usize.pow(n as u32);
    for start in 0..regular + 40 {
        let mut at: Vec<f64> = (0..n)
            .map(|v| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(97);
                if start < regular {
                    (start / 3usize.pow(v as u32) % 3) as f64 - 1.0
                } else {
                    (seed >> 11) as f64 / (1u64 << 52) as f64 - 1.0
                }
            })
            .collect();
        let mut value = form.approximate(&at);
        let mut damping = 1e-3 * scale;
        for _ in 0..80 {
            let slope: Vec<f64> = slopes.iter().map(|s| s.approximate(&at)).collect();
            // At a side of the box only the way inwards is open.
            let free: Vec<usize> = (0..n)
                .filter(|i| {
                    !(at[*i] >= 1.0 && slope[*i] < 0.0 || at[*i] <= -1.0 && slope[*i] > 0.0)
                })
                .collect();
            let mut matrix: Matrix = free
                .iter()
                .map(|i| {
                    free.iter()
                        .map(|j| curves[*i][*j].approximate(&at))
                        .collect()
                })
                .collect();
            for (i, row) in matrix.iter_mut().enumerate() {
                row[i] += damping;
            }
            let right: Vec<f64> = free.iter().map(|i| -slope[*i]).collect();
            let step = solved(matrix, right);
            let mut next = at.clone();
            if let Some(step) = step {
                for (i, s) in free.iter().zip(step) {
                    next[*i] = (next[*i] + s).clamp(-1.0, 1.0);
                }
            }
            let there = form.approximate(&next);
            if there < value {
                (at, value) = (next, there);
                damping *= 0.1;
            } else {
                damping = (damping * 10.0).max(1e-12 * scale);
            }
            if damping > 1e6 * scale {
                break;
            }
        }
        if value < -1e-9 * scale {
            return None;
        }
        if value < 1e-9 * scale
            && !out
                .iter()
                .any(|o| o.iter().zip(&at).all(|(a, b)| (a - b).abs() < 1e-4))
        {
            out.push(at);
        }
    }
    let zero = |at: Vec<f64>| Zero {
        order: order(form, &at, n, scale),
        at,
    };
    Some(out.into_iter().map(zero).collect())
}

/// The solution of a small linear system, by elimination with pivots.
fn solved(mut matrix: Matrix, mut right: Vec<f64>) -> Option<Vec<f64>> {
    let n = right.len();
    for column in 0..n {
        let best = (column..n).max_by(|a, b| {
            matrix[*a][column]
                .abs()
                .total_cmp(&matrix[*b][column].abs())
        })?;
        if matrix[best][column].abs() < 1e-300 {
            return None;
        }
        matrix.swap(column, best);
        right.swap(column, best);
        for row in column + 1..n {
            let factor = matrix[row][column] / matrix[column][column];
            for k in column..n {
                matrix[row][k] -= factor * matrix[column][k];
            }
            right[row] -= factor * right[column];
        }
    }
    for row in (0..n).rev() {
        let known: f64 = (row + 1..n).map(|k| matrix[row][k] * right[k]).sum();
        right[row] = (right[row] - known) / matrix[row][row];
    }
    Some(right)
}

/// The combinations of `basis` whose square, times the weight, vanishes at every zero to its order, with
/// the numbers taken for the simplest fractions they can be. A wrong guess costs a proof and never
/// makes a false one.
fn vanishing(basis: &[Form], weight: &Form, zeros: &[Zero], n: usize) -> Option<Vec<Form>> {
    let mut rows: Matrix = Vec::new();
    for zero in zeros {
        let own = usize::from(weight.approximate(&zero.at).abs() < 1e-6);
        let mut forms: Vec<Vec<Form>> = basis.iter().map(|b| vec![b.clone()]).collect();
        for _ in 0..zero.order.saturating_sub(own).div_ceil(2) {
            for which in 0..forms.first().map_or(0, Vec::len) {
                let row = forms.iter().map(|f| f[which].approximate(&zero.at));
                rows.push(row.collect());
            }
            for f in &mut forms {
                *f = f
                    .iter()
                    .flat_map(|f| (0..n).map(|v| f.derivative(v)))
                    .collect();
            }
        }
    }
    let mut pivots = Vec::new();
    for column in 0..basis.len() {
        let rank = pivots.len();
        let best = (rank..rows.len())
            .max_by(|a, b| rows[*a][column].abs().total_cmp(&rows[*b][column].abs()));
        let Some(best) = best.filter(|b| rows[*b][column].abs() > 1e-5) else {
            continue;
        };
        rows.swap(rank, best);
        let pivot = rows[rank][column];
        rows[rank].iter_mut().for_each(|v| *v /= pivot);
        for row in 0..rows.len() {
            if row != rank {
                let factor = rows[row][column];
                for k in 0..basis.len() {
                    rows[row][k] -= factor * rows[rank][k];
                }
            }
        }
        pivots.push(column);
    }
    let near = |v: f64| {
        let (lo, hi) = (Rational::of(v - 1e-4)?, Rational::of(v + 1e-4)?);
        Some(simplest_between(&lo, &hi))
    };
    let mut out = Vec::new();
    for free in (0..basis.len()).filter(|c| !pivots.contains(c)) {
        let mut form = basis[free].clone();
        for (rank, pivot) in pivots.iter().enumerate() {
            form = form.minus(&basis[*pivot].scaled(&near(rows[rank][free])?));
        }
        out.push(form);
    }
    Some(out)
}

/// The linear conditions the matrices have to meet, for the numerical method.
struct Conditions<'a> {
    blocks: &'a [Block],
    /// For each block, the entries of `products` in binary64.
    numbers: Vec<Vec<Vec<(usize, f64)>>>,
    wanted: Vec<f64>,
    /// `(A A')^-1`, which projects onto the conditions.
    inverse: Matrix,
}

impl<'a> Conditions<'a> {
    fn new(blocks: &'a [Block], wanted: &[Rational]) -> Option<Self> {
        let numbers: Vec<Vec<Vec<(usize, f64)>>> = blocks
            .iter()
            .map(|b| {
                let products = b.products.iter();
                products
                    .map(|p| p.iter().map(|(m, f)| (*m, f.approximate())).collect())
                    .collect()
            })
            .collect();
        let m = wanted.len();
        let mut square = vec![vec![0.0; m]; m];
        for (block, numbers) in blocks.iter().zip(&numbers) {
            for ((i, j), entry) in block.pairs().zip(numbers) {
                // An entry off the diagonal stands for two.
                let times = if i == j { 1.0 } else { 2.0 };
                for (a, x) in entry {
                    for (b, y) in entry {
                        square[*a][*b] += times * x * y;
                    }
                }
            }
        }
        // Conditions can depend on each other. A little on the diagonal keeps them apart, and what is
        // proposed is corrected exactly later.
        for (i, row) in square.iter_mut().enumerate() {
            row[i] += 1e-12;
        }
        let mut inverse = Vec::with_capacity(m);
        for column in 0..m {
            let mut unit = vec![0.0; m];
            unit[column] = 1.0;
            inverse.push(solved(square.clone(), unit)?);
        }
        Some(Self {
            blocks,
            numbers,
            wanted: wanted.iter().map(Rational::approximate).collect(),
            inverse,
        })
    }

    /// What the matrices add up to, minus what is wanted.
    fn missed(&self, matrices: &[Matrix]) -> Vec<f64> {
        let mut out: Vec<f64> = self.wanted.iter().map(|w| -w).collect();
        for ((block, numbers), q) in self.blocks.iter().zip(&self.numbers).zip(matrices) {
            for ((i, j), entry) in block.pairs().zip(numbers) {
                let times = if i == j { 1.0 } else { 2.0 };
                for (m, x) in entry {
                    out[*m] += times * x * q[i][j];
                }
            }
        }
        out
    }

    /// The nearest matrices that meet the conditions.
    fn met(&self, matrices: &[Matrix]) -> Vec<Matrix> {
        let missed = self.missed(matrices);
        let by: Vec<f64> = self
            .inverse
            .iter()
            .map(|row| row.iter().zip(&missed).map(|(a, b)| a * b).sum())
            .collect();
        let mut out = matrices.to_vec();
        for ((block, numbers), q) in self.blocks.iter().zip(&self.numbers).zip(&mut out) {
            for ((i, j), entry) in block.pairs().zip(numbers) {
                let change: f64 = entry.iter().map(|(m, x)| x * by[*m]).sum();
                q[i][j] -= change;
                q[j][i] = q[i][j];
            }
        }
        out
    }
}

/// The Douglas-Rachford method: between the matrices that meet the conditions and those whose
/// eigenvalues are at least a little above zero. From time to time what it has is tried as a proof.
fn propose(blocks: &[Block], wanted: &[Rational]) -> Option<Vec<Summand>> {
    // The numbers here are rounded and quick, but there are many. A round costs about what this many
    // products of two digits do: the cube of the size of each matrix, and the square of the conditions.
    let cubes: usize = blocks.iter().map(|b| b.size().pow(3)).sum();
    let each = cubes / 2 + wanted.len().pow(2) / 50 + 1;
    spend(each + wanted.len().pow(3) / 10)?;
    let conditions = Conditions::new(blocks, wanted)?;
    let correction = Correction::new(blocks, wanted.len())?;
    let scale = conditions
        .wanted
        .iter()
        .fold(0.0_f64, |m, w| m.max(w.abs()));
    for floor in [1e-2, 1e-4] {
        let floor = floor * scale;
        let mut x: Vec<Matrix> = blocks
            .iter()
            .map(|b| vec![vec![0.0; b.size()]; b.size()])
            .collect();
        for round in 1..=ROUNDS {
            spend(each)?;
            let above: Vec<Matrix> = x.iter().map(|q| raised(q, floor)).collect();
            if round % LOOK_EVERY == 0
                && let Some(found) = proven(blocks, wanted, &correction, &above)
            {
                return Some(found);
            }
            let mirrored: Vec<Matrix> = above
                .iter()
                .zip(&x)
                .map(|(a, x)| combine(a, 2.0, x, -1.0))
                .collect();
            let met = conditions.met(&mirrored);
            for ((x, met), above) in x.iter_mut().zip(&met).zip(&above) {
                *x = combine(&combine(x, 1.0, met, 1.0), 1.0, above, -1.0);
            }
        }
    }
    None
}

fn combine(a: &Matrix, x: f64, b: &Matrix, y: f64) -> Matrix {
    a.iter()
        .zip(b)
        .map(|(a, b)| a.iter().zip(b).map(|(a, b)| x * a + y * b).collect())
        .collect()
}

/// The nearest symmetric matrix whose eigenvalues are at least `floor`, by Jacobi's rotations.
fn raised(q: &Matrix, floor: f64) -> Matrix {
    let n = q.len();
    let mut a = q.clone();
    let mut v: Matrix = (0..n)
        .map(|i| (0..n).map(|j| f64::from(i == j)).collect())
        .collect();
    for _ in 0..30 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..i).map(move |j| (i, j)))
            .map(|(i, j)| a[i][j] * a[i][j])
            .sum();
        let all: f64 = a.iter().flatten().map(|x| x * x).sum();
        if off <= 1e-26 * all {
            break;
        }
        for p in 0..n {
            for r in p + 1..n {
                if a[p][r] == 0.0 {
                    continue;
                }
                let theta = (a[r][r] - a[p][p]) / (2.0 * a[p][r]);
                let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / t.hypot(1.0);
                let s = t * c;
                for k in 0..n {
                    let (x, y) = (a[k][p], a[k][r]);
                    a[k][p] = c * x - s * y;
                    a[k][r] = s * x + c * y;
                }
                for k in 0..n {
                    let (x, y) = (a[p][k], a[r][k]);
                    a[p][k] = c * x - s * y;
                    a[r][k] = s * x + c * y;
                }
                for row in &mut v {
                    let (x, y) = (row[p], row[r]);
                    row[p] = c * x - s * y;
                    row[r] = s * x + c * y;
                }
            }
        }
    }
    let mut out = vec![vec![0.0; n]; n];
    for k in 0..n {
        let value = a[k][k].max(floor);
        for i in 0..n {
            for j in 0..n {
                out[i][j] += value * v[i][k] * v[j][k];
            }
        }
    }
    out
}

/// The part that counts. The matrices are rounded to fractions, a correction makes the identity
/// exact, and each has to have no negative eigenvalue.
fn proven(
    blocks: &[Block],
    wanted: &[Rational],
    correction: &Correction,
    matrices: &[Matrix],
) -> Option<Vec<Summand>> {
    let grid = 2f64.powi(24);
    let mut exact: Vec<Vec<Rational>> = Vec::new();
    for (block, q) in blocks.iter().zip(matrices) {
        let rounded = block
            .pairs()
            .map(|(i, j)| Rational::of((q[i][j] * grid).round() / grid));
        exact.push(rounded.collect::<Option<_>>()?);
    }
    let mut missing = wanted.to_vec();
    let two = Rational::whole(2);
    for (block, q) in blocks.iter().zip(&exact) {
        for (((i, j), entry), value) in block.pairs().zip(&block.products).zip(q) {
            let value = if i == j {
                value.clone()
            } else {
                value.times(&two)
            };
            for (m, f) in entry {
                missing[*m] = missing[*m].minus(&f.times(&value));
            }
        }
    }
    for ((block, entry), change) in correction.of(&missing)? {
        exact[block][entry] = exact[block][entry].plus(&change);
    }
    blocks
        .iter()
        .zip(&exact)
        .all(|(block, q)| no_negative_eigenvalue(block, q))
        .then(|| {
            let summand = |(block, q): (&Block, &Vec<Rational>)| Summand {
                weight: block.weight.written(),
                basis: block.basis.iter().map(Form::written).collect(),
                matrix: q.iter().map(Rational::to_string).collect(),
            };
            blocks.iter().zip(&exact).map(summand).collect()
        })
}

/// Which entries make up for what is missing in each monomial, found once by Gaussian elimination in
/// fractions: it hangs on the blocks and not on the proposal.
struct Correction {
    columns: Vec<Column>,
}

struct Column {
    /// The entry of a matrix that is changed: which block, and which of its pairs.
    entry: (usize, usize),
    pivot: usize,
    /// What this combination of entries does to every monomial.
    effect: Vec<Rational>,
    /// The combination, in terms of the entries of the columns up to this one.
    origin: Vec<Rational>,
}

impl Correction {
    fn new(blocks: &[Block], monomials: usize) -> Option<Self> {
        let two = Rational::whole(2);
        let mut columns: Vec<Column> = Vec::new();
        let entries = blocks.iter().enumerate().flat_map(|(b, block)| {
            let pairs = block.pairs().zip(&block.products).enumerate();
            pairs.map(move |(at, (pair, entry))| ((b, at), pair, entry))
        });
        for (name, (i, j), entry) in entries {
            let mut effect = vec![Rational::zero(); monomials];
            for (m, f) in entry {
                effect[*m] = if i == j { f.clone() } else { f.times(&two) };
            }
            let mut origin = vec![Rational::zero(); columns.len()];
            for known in &columns {
                let factor = effect[known.pivot].neg();
                if !factor.is_zero() {
                    gain(&mut effect, &known.effect, &factor)?;
                    gain(&mut origin, &known.origin, &factor)?;
                }
            }
            let Some(pivot) = effect.iter().position(|c| !c.is_zero()) else {
                continue;
            };
            let inverse = Rational::one().over(&effect[pivot])?;
            origin.push(Rational::one());
            for v in effect.iter_mut().chain(&mut origin) {
                *v = v.times(&inverse);
            }
            columns.push(Column {
                entry: name,
                pivot,
                effect,
                origin,
            });
            if columns.len() == monomials {
                break;
            }
        }
        Some(Self { columns })
    }

    /// The changes that make up for what is missing.
    fn of(&self, missing: &[Rational]) -> Option<Vec<((usize, usize), Rational)>> {
        let mut rest = missing.to_vec();
        let mut change = vec![Rational::zero(); self.columns.len()];
        for column in &self.columns {
            let factor = rest[column.pivot].clone();
            if !factor.is_zero() {
                gain(&mut rest, &column.effect, &factor.neg())?;
                gain(&mut change, &column.origin, &factor)?;
            }
        }
        rest.iter().all(Rational::is_zero).then(|| {
            let names = self.columns.iter().map(|c| c.entry);
            names.zip(change).filter(|(_, c)| !c.is_zero()).collect()
        })
    }
}

/// `to += factor * from`, paid for by the numbers that are not zero.
fn gain(to: &mut [Rational], from: &[Rational], factor: &Rational) -> Option<()> {
    let mut work = 0;
    for (t, f) in to.iter_mut().zip(from) {
        if !f.is_zero() {
            work += 1 + factor.digits() * f.digits();
            *t = t.plus(&f.times(factor));
        }
    }
    spend(work + 1)
}

/// Symmetric elimination in fractions (`Q = L D L'`): no negative number may appear in `D`, and where a
/// zero does, its whole row has to be zero.
fn no_negative_eigenvalue(block: &Block, entries: &[Rational]) -> bool {
    let n = block.size();
    let mut q = vec![vec![Rational::zero(); n]; n];
    for ((i, j), value) in block.pairs().zip(entries) {
        q[i][j] = value.clone();
        q[j][i] = value.clone();
    }
    for k in 0..n {
        if q[k][k].is_negative() {
            return false;
        }
        if q[k][k].is_zero() {
            if q[k][k + 1..].iter().any(|v| !v.is_zero()) {
                return false;
            }
            continue;
        }
        let pivot = q[k].clone();
        for i in k + 1..n {
            let Some(factor) = q[i][k].over(&pivot[k]) else {
                return false;
            };
            for j in k + 1..n {
                q[i][j] = q[i][j].minus(&factor.times(&pivot[j]));
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never_negative(form: &Form, sides: &[Side]) -> bool {
        crate::exact::with_budget(100_000_000, || super::never_negative(form, sides))
            .0
            .is_some()
    }

    fn form(terms: &[(&[(usize, u32)], i64)]) -> Form {
        let mut out = Form::zero();
        for (monomial, factor) in terms {
            out.gain(monomial.to_vec(), &Rational::whole(*factor));
        }
        out
    }

    fn cube(n: usize, lo: i64, hi: i64) -> Vec<Side> {
        vec![(Rational::whole(lo), Rational::whole(hi)); n]
    }

    #[test]
    fn the_means_of_three_numbers() {
        // x^3 + y^3 + z^3 - 3xyz, which is zero along x = y = z, and negative for some negative numbers.
        let f = form(&[
            (&[(0, 3)], 1),
            (&[(1, 3)], 1),
            (&[(2, 3)], 1),
            (&[(0, 1), (1, 1), (2, 1)], -3),
        ]);
        assert!(never_negative(&f, &cube(3, 0, 2)));
        assert!(!never_negative(&f, &cube(3, -2, 1)));
    }

    #[test]
    fn a_quadratic_form_that_touches_zero_along_a_line() {
        let f = form(&[
            (&[(0, 2)], 1),
            (&[(1, 2)], 1),
            (&[(2, 2)], 1),
            (&[(0, 1), (1, 1)], -1),
            (&[(1, 1), (2, 1)], -1),
            (&[(0, 1), (2, 1)], -1),
        ]);
        assert!(never_negative(&f, &cube(3, -5, 5)));
        let less = f.minus(&form(&[(&[(0, 2)], 1)]).scaled(&Rational::ratio(1, 1000)));
        assert!(!never_negative(&less, &cube(3, -5, 5)));
    }

    #[test]
    fn a_matrix_with_a_negative_eigenvalue_is_refused() {
        let block = Block {
            weight: Form::one(),
            basis: vec![Form::one(), Form::variable(0)],
            products: Vec::new(),
        };
        // The entries (0, 0), (0, 1) and (1, 1).
        let judge = |entries: [i64; 3]| {
            let entries: Vec<Rational> = entries.iter().map(|v| Rational::whole(*v)).collect();
            no_negative_eigenvalue(&block, &entries)
        };
        assert!(judge([1, 1, 1]) && judge([2, 1, 1]) && judge([0, 0, 3]) && judge([0, 0, 0]));
        assert!(!judge([1, 2, 1]) && !judge([-1, 0, 1]) && !judge([1, 0, -1]) && !judge([0, 1, 5]));
    }

    #[test]
    fn a_proof_is_not_a_proposal() {
        // x^2 + y^2 - 1/1000000 is negative only in a tiny disc, which numbers might overlook.
        let f = form(&[(&[(0, 2)], 1_000_000), (&[(1, 2)], 1_000_000), (&[], -1)]);
        assert!(!never_negative(&f, &cube(2, -1, 1)));
    }
}
