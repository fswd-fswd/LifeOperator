use serde::{Deserialize, Serialize};

/// Compact row-major dense matrix supporting SVD, Moore-Penrose pseudoinverse,
/// and Uncontrolled-Manifold (UCM) commitment-nullspace projection with zero external dependencies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DenseMat {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct SvdDecomposition {
    /// Singular values sorted in descending order (`len == cols`).
    pub singular_values: Vec<f64>,
    /// Full `cols x cols` orthogonal right-singular matrix `V` (stored column-accessible via `v_col`).
    pub v: DenseMat,
    /// Active left-singular vectors `(u_k, sigma_k, col_idx)` for `sigma_k > tol`.
    pub active_modes: Vec<(Vec<f64>, f64, usize)>,
    /// Orthonormal basis vectors spanning `ker(A)` (`A * v = 0`).
    pub nullspace_basis: Vec<Vec<f64>>,
}

impl DenseMat {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m.set(i, i, 1.0);
        }
        m
    }

    pub fn from_rows(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(data.len(), rows * cols, "DenseMat dimension mismatch");
        Self { rows, cols, data }
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    #[inline]
    pub fn set(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * self.cols + c] = val;
    }

    pub fn col(&self, c: usize) -> Vec<f64> {
        (0..self.rows).map(|r| self.get(r, c)).collect()
    }

    pub fn transpose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                out.set(c, r, self.get(r, c));
            }
        }
        out
    }

    pub fn matmul(&self, rhs: &Self) -> Self {
        assert_eq!(self.cols, rhs.rows, "matmul inner dimension mismatch");
        let mut out = Self::zeros(self.rows, rhs.cols);
        for r in 0..self.rows {
            for k in 0..self.cols {
                let a = self.get(r, k);
                if a.abs() > 0.0 {
                    for c in 0..rhs.cols {
                        let idx = r * rhs.cols + c;
                        out.data[idx] += a * rhs.get(k, c);
                    }
                }
            }
        }
        out
    }

    pub fn matvec(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, x.len(), "matvec dimension mismatch");
        let mut y = vec![0.0; self.rows];
        for (r, yr) in y.iter_mut().enumerate() {
            let mut acc = 0.0;
            for (c, xc) in x.iter().enumerate() {
                acc += self.get(r, c) * *xc;
            }
            *yr = acc;
        }
        y
    }

    pub fn frobenius_norm(&self) -> f64 {
        self.data.iter().map(|v| v * v).sum::<f64>().sqrt()
    }

    /// Computes complete right-space SVD via Two-Sided Symmetric Jacobi diagonalization
    /// of the `cols x cols` Gram matrix `G = A^T A`.
    ///
    /// Works identically for under-determined (`rows < cols`), square, and over-determined
    /// (`rows > cols`) Jacobians, producing an exact `cols x cols` orthogonal basis `V`.
    pub fn svd(&self, tol: f64) -> SvdDecomposition {
        let n = self.cols;
        if n == 0 {
            return SvdDecomposition {
                singular_values: Vec::new(),
                v: DenseMat::zeros(0, 0),
                active_modes: Vec::new(),
                nullspace_basis: Vec::new(),
            };
        }

        let mut g = self.transpose().matmul(self);
        let mut v = DenseMat::identity(n);

        // Classical cyclic Jacobi sweeps on symmetric PSD matrix G = A^T A
        for _sweep in 0..64 {
            let mut off_diag_sq = 0.0;
            for p in 0..n {
                for q in (p + 1)..n {
                    let gpq = g.get(p, q);
                    off_diag_sq += gpq * gpq;
                }
            }
            if off_diag_sq.sqrt() <= 1e-14 {
                break;
            }

            for p in 0..n {
                for q in (p + 1)..n {
                    let gpq = g.get(p, q);
                    if gpq.abs() <= 1e-15 {
                        continue;
                    }
                    let gpp = g.get(p, p);
                    let gqq = g.get(q, q);
                    let tau = (gqq - gpp) / (2.0 * gpq);
                    let t = if tau >= 0.0 {
                        1.0 / (tau + (1.0 + tau * tau).sqrt())
                    } else {
                        -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                    };
                    let c = 1.0 / (1.0 + t * t).sqrt();
                    let s = t * c;

                    // Similarity transform G <- J^T G J
                    for k in 0..n {
                        if k != p && k != q {
                            let gkp = g.get(k, p);
                            let gkq = g.get(k, q);
                            let new_kp = c * gkp - s * gkq;
                            let new_kq = s * gkp + c * gkq;
                            g.set(k, p, new_kp);
                            g.set(p, k, new_kp);
                            g.set(k, q, new_kq);
                            g.set(q, k, new_kq);
                        }
                    }
                    g.set(p, p, c * c * gpp - 2.0 * s * c * gpq + s * s * gqq);
                    g.set(q, q, s * s * gpp + 2.0 * s * c * gpq + c * c * gqq);
                    g.set(p, q, 0.0);
                    g.set(q, p, 0.0);

                    // Accumulate eigenvectors V <- V J
                    for r in 0..n {
                        let vrp = v.get(r, p);
                        let vrq = v.get(r, q);
                        v.set(r, p, c * vrp - s * vrq);
                        v.set(r, q, s * vrp + c * vrq);
                    }
                }
            }
        }

        // Evaluate true singular values directly via `sigma_i = ||A * v_i||_2` rather than
        // `sqrt(g_ii)` so nullspace modes retain full IEEE-754 `~1e-15` precision instead of `sqrt(eps) ~ 1e-7`.
        let mut modes_raw: Vec<(Vec<f64>, Vec<f64>, f64)> = (0..n)
            .map(|i| {
                let mut vec_v = v.col(i);
                // Canonical sign: make the FIRST entry attaining maximum magnitude positive
                let mut best_abs = -1.0_f64;
                let mut best_val = 0.0_f64;
                for &val in &vec_v {
                    if val.abs() > best_abs + 1e-12 {
                        best_abs = val.abs();
                        best_val = val;
                    }
                }
                if best_val < 0.0 {
                    for x in &mut vec_v {
                        *x = -*x;
                    }
                }
                let av = if self.rows > 0 {
                    self.matvec(&vec_v)
                } else {
                    Vec::new()
                };
                let sigma = av.iter().map(|x| x * x).sum::<f64>().sqrt();
                (vec_v, av, sigma)
            })
            .collect();
        modes_raw.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

        let mut v_sorted = DenseMat::zeros(n, n);
        let mut singular_values = Vec::with_capacity(n);
        let mut active_modes = Vec::new();
        let mut nullspace_basis = Vec::new();

        for (new_c, (vec_v, mut av, sigma)) in modes_raw.into_iter().enumerate() {
            singular_values.push(sigma);
            for (r, &vv) in vec_v.iter().enumerate().take(n) {
                v_sorted.set(r, new_c, vv);
            }

            if sigma > tol && self.rows > 0 {
                for ux in &mut av {
                    *ux /= sigma;
                }
                active_modes.push((av, sigma, new_c));
            } else {
                nullspace_basis.push(vec_v);
            }
        }

        SvdDecomposition {
            singular_values,
            v: v_sorted,
            active_modes,
            nullspace_basis,
        }
    }

    /// Moore-Penrose pseudoinverse `A^+` (`cols x rows`) with singular-value cutoff `tol`.
    pub fn pseudoinverse(&self, tol: f64) -> DenseMat {
        let svd = self.svd(tol);
        let mut pinv = DenseMat::zeros(self.cols, self.rows);
        for (u, sigma, v_col_idx) in &svd.active_modes {
            let v_vec = svd.v.col(*v_col_idx);
            let inv_s = 1.0 / *sigma;
            for (r, &vv) in v_vec.iter().enumerate().take(self.cols) {
                for (c, &uc) in u.iter().enumerate().take(self.rows) {
                    let cur = pinv.get(r, c);
                    pinv.set(r, c, cur + vv * inv_s * uc);
                }
            }
        }
        pinv
    }

    /// Orthogonal Commitment-Nullspace Projector `P_null = I - J^+ J` (`cols x cols`).
    pub fn nullspace_projector(&self, tol: f64) -> DenseMat {
        let svd = self.svd(tol);
        let mut proj = DenseMat::zeros(self.cols, self.cols);
        for v_null in &svd.nullspace_basis {
            for r in 0..self.cols {
                for c in 0..self.cols {
                    proj.set(r, c, proj.get(r, c) + v_null[r] * v_null[c]);
                }
            }
        }
        proj
    }
}
