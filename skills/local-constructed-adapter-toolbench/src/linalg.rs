//! Small dense linear algebra for the closed-form builders.
//!
//! Everything is row-major, single-threaded, and accumulated in a fixed
//! order: the rebuild gate compares artefacts byte-for-byte, so no
//! parallelism and no hash-order iteration may leak into the maths.
//! Solves run in f64 (the census's null-space construction is specified
//! in FP64); stored artefacts are f32.

use crate::Error;

/// A row-major dense matrix of f32 hidden states: `rows` vectors of
/// length `dim`. The one shape every builder consumes.
pub struct Matrix {
    pub rows: usize,
    pub dim: usize,
    pub data: Vec<f32>,
}

impl Matrix {
    pub fn new(rows: usize, dim: usize, data: Vec<f32>) -> Result<Matrix, Error> {
        if data.len() != rows.checked_mul(dim).ok_or(Error::Overflow)? {
            return Err(Error::Shape(format!(
                "matrix data {} != rows {rows} x dim {dim}",
                data.len()
            )));
        }
        Ok(Matrix { rows, dim, data })
    }

    pub fn row(&self, index: usize) -> &[f32] {
        &self.data[index * self.dim..(index + 1) * self.dim]
    }
}

/// Cholesky factorisation of a symmetric positive-definite f64 matrix
/// (row-major, `n` x `n`). Returns the lower factor. A non-positive
/// pivot means the system is ill-posed for this solver — the builders
/// surface that as a named error, never a silent NaN.
pub fn cholesky(matrix: &[f64], n: usize) -> Result<Vec<f64>, Error> {
    if matrix.len() != n.checked_mul(n).ok_or(Error::Overflow)? {
        return Err(Error::Shape("cholesky input is not square".to_string()));
    }
    let mut lower = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = matrix[i * n + j];
            for k in 0..j {
                sum -= lower[i * n + k] * lower[j * n + k];
            }
            if i == j {
                if sum <= 0.0 || !sum.is_finite() {
                    return Err(Error::IllPosed(format!(
                        "cholesky pivot {i} is {sum}; system is singular or ill-posed"
                    )));
                }
                lower[i * n + i] = sum.sqrt();
            } else {
                lower[i * n + j] = sum / lower[j * n + j];
            }
        }
    }
    Ok(lower)
}

/// Solve `A x = B` given the Cholesky factor of `A`. `b` is row-major
/// `n` x `rhs`; returns `n` x `rhs`.
pub fn cholesky_solve(lower: &[f64], n: usize, b: &[f64], rhs: usize) -> Result<Vec<f64>, Error> {
    if b.len() != n.checked_mul(rhs).ok_or(Error::Overflow)? {
        return Err(Error::Shape("solve rhs shape mismatch".to_string()));
    }
    let mut x = b.to_vec();
    // Forward substitution L y = b.
    for col in 0..rhs {
        for i in 0..n {
            let mut sum = x[i * rhs + col];
            for k in 0..i {
                sum -= lower[i * n + k] * x[k * rhs + col];
            }
            x[i * rhs + col] = sum / lower[i * n + i];
        }
    }
    // Back substitution L^T x = y.
    for col in 0..rhs {
        for i in (0..n).rev() {
            let mut sum = x[i * rhs + col];
            for k in i + 1..n {
                sum -= lower[k * n + i] * x[k * rhs + col];
            }
            x[i * rhs + col] = sum / lower[i * n + i];
        }
    }
    Ok(x)
}

/// Gram matrix `H H^T` (rows x rows) of a hidden-state matrix, in f64.
pub fn gram_rows(h: &Matrix) -> Vec<f64> {
    let mut gram = vec![0.0f64; h.rows * h.rows];
    for i in 0..h.rows {
        for j in i..h.rows {
            let mut sum = 0.0f64;
            for k in 0..h.dim {
                sum += h.data[i * h.dim + k] as f64 * h.data[j * h.dim + k] as f64;
            }
            gram[i * h.rows + j] = sum;
            gram[j * h.rows + i] = sum;
        }
    }
    gram
}

/// Gram matrix `H^T H` (dim x dim) of a hidden-state matrix, in f64.
pub fn gram_cols(h: &Matrix) -> Vec<f64> {
    let mut gram = vec![0.0f64; h.dim * h.dim];
    for r in 0..h.rows {
        for i in 0..h.dim {
            let hi = h.data[r * h.dim + i] as f64;
            if hi == 0.0 {
                continue;
            }
            for j in i..h.dim {
                gram[i * h.dim + j] += hi * h.data[r * h.dim + j] as f64;
            }
        }
    }
    for i in 0..h.dim {
        for j in i + 1..h.dim {
            gram[j * h.dim + i] = gram[i * h.dim + j];
        }
    }
    gram
}

/// Ridge-solve in dual form: returns `W` (classes x dim, f32) with
/// `W = Y (H H^T + lambda I)^{-1} H`... precisely, solves for the dual
/// coefficients `A = (H H^T + lambda I)^{-1} Y^T` and returns `A^T H`.
/// `targets` is row-major rows x classes with entries in {0, 1} or
/// centred variants supplied by the caller. lambda must be > 0; a
/// singular system is a named `IllPosed` error.
pub fn ridge_dual(
    h: &Matrix,
    targets: &[f64],
    classes: usize,
    lambda: f64,
) -> Result<Vec<f32>, Error> {
    if lambda <= 0.0 || !lambda.is_finite() {
        return Err(Error::BadParam(format!(
            "ridge lambda must be positive and finite, got {lambda}"
        )));
    }
    if targets.len() != h.rows.checked_mul(classes).ok_or(Error::Overflow)? {
        return Err(Error::Shape("ridge targets shape mismatch".to_string()));
    }
    let n = h.rows;
    let mut gram = gram_rows(h);
    for i in 0..n {
        gram[i * n + i] += lambda;
    }
    let factor = cholesky(&gram, n)?;
    // targets is n x classes; solve for dual coefficients n x classes.
    let dual = cholesky_solve(&factor, n, targets, classes)?;
    // W = dual^T H  (classes x dim).
    let mut w = vec![0.0f64; classes * h.dim];
    for c in 0..classes {
        for r in 0..n {
            let coef = dual[r * classes + c];
            if coef == 0.0 {
                continue;
            }
            for k in 0..h.dim {
                w[c * h.dim + k] += coef * h.data[r * h.dim + k] as f64;
            }
        }
    }
    Ok(w.iter().map(|v| *v as f32).collect())
}

/// Mean of the rows of `h` selected by `mask` (same length as rows).
pub fn mean_of(h: &Matrix, mask: &[bool]) -> Result<Vec<f32>, Error> {
    if mask.len() != h.rows {
        return Err(Error::Shape("mean mask length mismatch".to_string()));
    }
    let count = mask.iter().filter(|m| **m).count();
    if count == 0 {
        return Err(Error::BadParam("mean of an empty selection".to_string()));
    }
    let mut mean = vec![0.0f64; h.dim];
    for (r, take) in mask.iter().enumerate() {
        if *take {
            for k in 0..h.dim {
                mean[k] += h.data[r * h.dim + k] as f64;
            }
        }
    }
    Ok(mean.iter().map(|v| (v / count as f64) as f32).collect())
}

pub fn dot(a: &[f32], b: &[f32]) -> f64 {
    assert_eq!(a.len(), b.len(), "dot of mismatched vectors");
    let mut sum = 0.0f64;
    for i in 0..a.len() {
        sum += a[i] as f64 * b[i] as f64;
    }
    sum
}

pub fn norm(a: &[f32]) -> f64 {
    dot(a, a).sqrt()
}

pub fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let denom = norm(a) * norm(b);
    if denom == 0.0 {
        return 0.0;
    }
    dot(a, b) / denom
}

/// Softmax over a logit slice, in f64, max-subtracted.
pub fn softmax(logits: &[f32]) -> Vec<f64> {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max) as f64;
    let mut out: Vec<f64> = logits.iter().map(|v| (*v as f64 - max).exp()).collect();
    let sum: f64 = out.iter().sum();
    for v in out.iter_mut() {
        *v /= sum;
    }
    out
}

/// KL divergence KL(p || q) in nats, with q floored to keep the value
/// finite on zero-probability tokens.
pub fn kl_divergence(p: &[f64], q: &[f64]) -> f64 {
    assert_eq!(p.len(), q.len(), "kl of mismatched distributions");
    let mut sum = 0.0f64;
    for i in 0..p.len() {
        if p[i] > 0.0 {
            sum += p[i] * (p[i] / q[i].max(1e-12)).ln();
        }
    }
    sum
}

/// Deterministic PRNG (xorshift64*) for label permutation nulls. A
/// fixed seed makes the null control itself reproducible — the same
/// permutation on every rebuild.
pub struct XorShift(pub u64);

impl XorShift {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Fisher-Yates shuffle of `0..n` driven by this generator.
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut perm: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            perm.swap(i, j);
        }
        perm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_matrix() -> Matrix {
        // rows: [1,0], [0,1], [1,1]
        Matrix::new(3, 2, vec![1.0, 0.0, 0.0, 1.0, 1.0, 1.0]).expect("matrix")
    }

    #[test]
    fn cholesky_solves_a_known_system() {
        // A = [[4,2],[2,3]], b = [1,1] -> x = [0.125, 0.25]
        let factor = cholesky(&[4.0, 2.0, 2.0, 3.0], 2).expect("factor");
        let x = cholesky_solve(&factor, 2, &[1.0, 1.0], 1).expect("solve");
        assert!((x[0] - 0.125).abs() < 1e-12);
        assert!((x[1] - 0.25).abs() < 1e-12);
    }

    #[test]
    fn singular_system_is_a_named_error() {
        // Duplicate rows -> H H^T singular at lambda = 0 path: force via
        // cholesky on a rank-1 matrix.
        let result = cholesky(&[1.0, 1.0, 1.0, 1.0], 2);
        assert!(matches!(result, Err(Error::IllPosed(_))));
    }

    #[test]
    fn ridge_dual_recovers_a_separator() {
        // Two rows near e0 (class 0), two near e1 (class 1).
        let h = Matrix::new(4, 2, vec![1.0, 0.0, 1.0, 0.1, 0.0, 1.0, 0.1, 1.0]).expect("matrix");
        let targets = vec![1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0];
        let w = ridge_dual(&h, &targets, 2, 0.1).expect("ridge");
        // w is dim x classes: detector c is column c. Row [1,0] must
        // score higher under detector 0 than detector 1, and [0,1]
        // the reverse.
        assert!(w[0] > w[2], "detector 0 must own the e0 direction");
        assert!(w[3] > w[1], "detector 1 must own the e1 direction");
    }

    #[test]
    fn ridge_rejects_zero_lambda() {
        let h = small_matrix();
        assert!(ridge_dual(&h, &[1.0, 0.0], 1, 0.0).is_err());
    }

    #[test]
    fn permutation_is_deterministic() {
        let mut a = XorShift(0x853c_49e6_748f_ea9b);
        let mut b = XorShift(0x853c_49e6_748f_ea9b);
        assert_eq!(a.permutation(50), b.permutation(50));
    }
}
