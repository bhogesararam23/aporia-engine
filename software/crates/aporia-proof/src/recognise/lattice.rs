//! The basis reduction of Lenstra, Lenstra and Lovász, in whole numbers only: algorithm 2.6.7 of Cohen's
//! *A Course in Computational Algebraic Number Theory*. Nothing is rounded, so there is no precision to choose.

use super::integer::Int;

struct Reduction {
    b: Vec<Vec<Int>>,
    /// `d[0] = 1`, and `d[i]` is the Gram determinant of the first `i` vectors.
    d: Vec<Int>,
    /// `lambda[k][j] = d[j] mu[k][j]`, for `j < k`, counting from 1.
    lambda: Vec<Vec<Int>>,
}

fn dot(a: &[Int], b: &[Int]) -> Int {
    a.iter()
        .zip(b)
        .fold(Int::of(0), |sum, (x, y)| sum.add(&x.mul(y)))
}

impl Reduction {
    /// Make `b[k]` smaller by a multiple of `b[l]`.
    fn size_reduce(&mut self, k: usize, l: usize) {
        let twice = self.lambda[k][l].add(&self.lambda[k][l]);
        if twice.size() <= self.d[l].size() {
            return;
        }
        let q = self.lambda[k][l].nearest(&self.d[l]);
        let other = self.b[l - 1].clone();
        for (x, y) in self.b[k - 1].iter_mut().zip(&other) {
            *x = x.sub(&q.mul(y));
        }
        self.lambda[k][l] = self.lambda[k][l].sub(&q.mul(&self.d[l]));
        for i in 1..l {
            self.lambda[k][i] = self.lambda[k][i].sub(&q.mul(&self.lambda[l][i]));
        }
    }

    fn swap(&mut self, k: usize, highest: usize) {
        self.b.swap(k - 1, k - 2);
        for j in 1..k - 1 {
            let mine = self.lambda[k][j].clone();
            self.lambda[k][j] = std::mem::replace(&mut self.lambda[k - 1][j], mine);
        }
        let l = self.lambda[k][k - 1].clone();
        let new = self.d[k - 2]
            .mul(&self.d[k])
            .add(&l.mul(&l))
            .exactly(&self.d[k - 1]);
        for i in k + 1..=highest {
            let t = self.lambda[i][k].clone();
            self.lambda[i][k] = self.d[k]
                .mul(&self.lambda[i][k - 1])
                .sub(&l.mul(&t))
                .exactly(&self.d[k - 1]);
            self.lambda[i][k - 1] = new
                .mul(&t)
                .add(&l.mul(&self.lambda[i][k]))
                .exactly(&self.d[k]);
        }
        self.d[k - 1] = new;
    }
}

/// A basis of the same lattice whose vectors are short. The vectors given must be linearly independent.
pub(super) fn reduced(basis: Vec<Vec<Int>>) -> Vec<Vec<Int>> {
    let n = basis.len();
    if n < 2 {
        return basis;
    }
    let mut r = Reduction {
        b: basis,
        d: vec![Int::of(1); n + 1],
        lambda: vec![vec![Int::of(0); n + 1]; n + 1],
    };
    r.d[1] = dot(&r.b[0], &r.b[0]);
    let (mut k, mut highest) = (2, 1);
    while k <= n {
        if k > highest {
            highest = k;
            for j in 1..=k {
                let mut u = dot(&r.b[k - 1], &r.b[j - 1]);
                for i in 1..j {
                    u = r.d[i]
                        .mul(&u)
                        .sub(&r.lambda[k][i].mul(&r.lambda[j][i]))
                        .exactly(&r.d[i - 1]);
                }
                if j < k {
                    r.lambda[k][j] = u;
                } else {
                    r.d[k] = u;
                }
            }
        }
        r.size_reduce(k, k - 1);
        // Lovász's condition, with 3/4.
        let l = &r.lambda[k][k - 1];
        let left = Int::of(4).mul(&r.d[k]).mul(&r.d[k - 2]);
        let right = Int::of(3)
            .mul(&r.d[k - 1])
            .mul(&r.d[k - 1])
            .sub(&Int::of(4).mul(l).mul(l));
        if left.sub(&right).is_negative() {
            r.swap(k, highest);
            k = (k - 1).max(2);
        } else {
            for l in (1..k - 1).rev() {
                r.size_reduce(k, l);
            }
            k += 1;
        }
    }
    r.b
}
