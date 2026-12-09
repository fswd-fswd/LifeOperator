use serde::{Deserialize, Serialize};

#[cfg(has_cuda)]
extern "C" {
    fn lo_cuda_device_count() -> i32;
    fn lo_cuda_eval_scouts_run(
        h_activations: *const f32,
        h_residuals: *const f32,
        h_actions: *const u16,
        batch_len: u32,
        num_scouts: u32,
        num_actions: u32,
        h_out_utility: *mut f32,
    ) -> i32;
    fn lo_cuda_batch_nullspace_run(
        h_jy: *const f64,
        h_pnull: *const f64,
        batch_len: u32,
        out_dim: u32,
        state_dim: u32,
        h_out_proj: *mut f64,
    ) -> i32;
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccelBackend {
    CpuReference,
    CudaSm80,
}

impl AccelBackend {
    pub fn detect() -> Self {
        #[cfg(has_cuda)]
        {
            let cnt = unsafe { lo_cuda_device_count() };
            if cnt > 0 {
                return AccelBackend::CudaSm80;
            }
        }
        AccelBackend::CpuReference
    }

    pub fn label(&self) -> &'static str {
        match self {
            AccelBackend::CpuReference => "CPU-Reference",
            AccelBackend::CudaSm80 => "NVIDIA-CUDA-sm_80",
        }
    }
}

/// CPU reference implementation of action-conditioned scout SSE reduction (`[batch_len * num_scouts]`).
pub fn eval_scouts_cpu(
    activations: &[f32],
    residuals: &[f32],
    actions: &[u16],
    batch_len: usize,
    num_scouts: usize,
    num_actions: usize,
) -> Vec<f32> {
    assert_eq!(activations.len(), batch_len * num_scouts);
    assert_eq!(residuals.len(), batch_len);
    assert_eq!(actions.len(), batch_len);

    let act_cap = num_actions.min(16);
    let mut out = vec![0.0f32; num_scouts];

    for (k, out_k) in out.iter_mut().enumerate() {
        let mut count_a = [0u32; 16];
        let mut sum_s = [0.0f64; 16];
        let mut sum_s2 = [0.0f64; 16];
        let mut sum_d = [0.0f64; 16];
        let mut sum_sd = [0.0f64; 16];

        for b in 0..batch_len {
            let a = actions[b] as usize;
            if a < act_cap {
                let s = activations[b * num_scouts + k] as f64;
                let d = residuals[b] as f64;
                count_a[a] += 1;
                sum_s[a] += s;
                sum_s2[a] += s * s;
                sum_d[a] += d;
                sum_sd[a] += s * d;
            }
        }

        let mut total = 0.0f64;
        for a in 0..act_cap {
            let n = count_a[a];
            if n >= 2 {
                let inv_n = 1.0 / (n as f64);
                let var_s = sum_s2[a] - sum_s[a] * sum_s[a] * inv_n;
                if var_s > 1e-9 {
                    let cov_sd = sum_sd[a] - sum_s[a] * sum_d[a] * inv_n;
                    total += (cov_sd * cov_sd) / var_s;
                }
            }
        }
        *out_k = total as f32;
    }
    out
}

pub fn eval_scouts(
    backend: AccelBackend,
    activations: &[f32],
    residuals: &[f32],
    actions: &[u16],
    batch_len: usize,
    num_scouts: usize,
    num_actions: usize,
) -> Vec<f32> {
    #[cfg(has_cuda)]
    if backend == AccelBackend::CudaSm80 {
        let mut out = vec![0.0f32; num_scouts];
        let rc = unsafe {
            lo_cuda_eval_scouts_run(
                activations.as_ptr(),
                residuals.as_ptr(),
                actions.as_ptr(),
                batch_len as u32,
                num_scouts as u32,
                num_actions as u32,
                out.as_mut_ptr(),
            )
        };
        if rc == 0 {
            return out;
        }
    }
    let _ = backend;
    eval_scouts_cpu(
        activations,
        residuals,
        actions,
        batch_len,
        num_scouts,
        num_actions,
    )
}

pub fn batch_nullspace_project_cpu(
    jy_batch: &[f64],
    p_null: &[f64],
    batch_len: usize,
    out_dim: usize,
    state_dim: usize,
) -> Vec<f64> {
    assert_eq!(jy_batch.len(), batch_len * out_dim * state_dim);
    assert_eq!(p_null.len(), state_dim * state_dim);
    let mut out = vec![0.0; jy_batch.len()];
    for b in 0..batch_len {
        for r in 0..out_dim {
            let row_offset = (b * out_dim + r) * state_dim;
            for c in 0..state_dim {
                let mut acc = 0.0;
                for k in 0..state_dim {
                    acc += jy_batch[row_offset + k] * p_null[k * state_dim + c];
                }
                out[row_offset + c] = acc;
            }
        }
    }
    out
}

pub fn batch_nullspace_project(
    backend: AccelBackend,
    jy_batch: &[f64],
    p_null: &[f64],
    batch_len: usize,
    out_dim: usize,
    state_dim: usize,
) -> Vec<f64> {
    #[cfg(has_cuda)]
    if backend == AccelBackend::CudaSm80 {
        let mut out = vec![0.0f64; jy_batch.len()];
        let rc = unsafe {
            lo_cuda_batch_nullspace_run(
                jy_batch.as_ptr(),
                p_null.as_ptr(),
                batch_len as u32,
                out_dim as u32,
                state_dim as u32,
                out.as_mut_ptr(),
            )
        };
        if rc == 0 {
            return out;
        }
    }
    let _ = backend;
    batch_nullspace_project_cpu(jy_batch, p_null, batch_len, out_dim, state_dim)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_and_detected_accelerator_numerical_parity() {
        let batch_len = 64usize;
        let num_scouts = 32usize;
        let num_actions = 3usize;

        let mut act = vec![0.0f32; batch_len * num_scouts];
        let mut res = vec![0.0f32; batch_len];
        let mut actions = vec![0u16; batch_len];

        for b in 0..batch_len {
            actions[b] = (b % num_actions) as u16;
            res[b] = if b % 2 == 0 { 0.75 } else { -0.55 };
            for k in 0..num_scouts {
                act[b * num_scouts + k] = (((b * 7 + k * 13) % 29) as f32 - 14.0) * 0.1;
            }
        }

        let cpu_out = eval_scouts_cpu(&act, &res, &actions, batch_len, num_scouts, num_actions);
        let detected = AccelBackend::detect();
        let auto_out = eval_scouts(
            detected,
            &act,
            &res,
            &actions,
            batch_len,
            num_scouts,
            num_actions,
        );
        for (a, b) in cpu_out.iter().zip(auto_out.iter()) {
            assert!(
                (a - b).abs() < 1e-4,
                "scout parity mismatch: cpu={a}, accel={b} ({detected:?})"
            );
        }

        // Also verify batch nullspace projection parity
        let state_dim = 4usize;
        let out_dim = 2usize;
        let p_null: Vec<f64> = vec![
            0.5, -0.5, 0.0, 0.0, -0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        let jy: Vec<f64> = (0..(16 * out_dim * state_dim))
            .map(|i| (i as f64) * 0.125 - 2.0)
            .collect();
        let cpu_proj = batch_nullspace_project_cpu(&jy, &p_null, 16, out_dim, state_dim);
        let acc_proj = batch_nullspace_project(detected, &jy, &p_null, 16, out_dim, state_dim);
        for (a, b) in cpu_proj.iter().zip(acc_proj.iter()) {
            assert!(
                (a - b).abs() < 1e-10,
                "nullspace projection parity mismatch: {a} vs {b}"
            );
        }
    }
}
