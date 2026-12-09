#include <cuda_runtime.h>
#include <stdint.h>
#include <stdlib.h>

#define MAX_ACTIONS 16

// Kernel 1: Coalesced batch action-conditioned counterfactual scout utility evaluation (`[batch * scouts]`)
__global__ void eval_scouts_kernel(
    const float* __restrict__ d_activations,
    const float* __restrict__ d_residuals,
    const uint16_t* __restrict__ d_actions,
    uint32_t batch_len,
    uint32_t num_scouts,
    uint32_t num_actions,
    float* __restrict__ d_out_utility
) {
    uint32_t k = blockIdx.x * blockDim.x + threadIdx.x;
    if (k >= num_scouts) return;

    uint32_t act_cap = num_actions <= MAX_ACTIONS ? num_actions : MAX_ACTIONS;
    uint32_t count_a[MAX_ACTIONS];
    double sum_s[MAX_ACTIONS];
    double sum_s2[MAX_ACTIONS];
    double sum_d[MAX_ACTIONS];
    double sum_sd[MAX_ACTIONS];

    for (uint32_t a = 0; a < act_cap; ++a) {
        count_a[a] = 0;
        sum_s[a] = 0.0;
        sum_s2[a] = 0.0;
        sum_d[a] = 0.0;
        sum_sd[a] = 0.0;
    }

    for (uint32_t b = 0; b < batch_len; ++b) {
        uint16_t a = d_actions[b];
        if (a < act_cap) {
            double s = (double)d_activations[(size_t)b * (size_t)num_scouts + (size_t)k];
            double d = (double)d_residuals[b];
            count_a[a] += 1;
            sum_s[a] += s;
            sum_s2[a] += s * s;
            sum_d[a] += d;
            sum_sd[a] += s * d;
        }
    }

    double total_delta_sse = 0.0;
    for (uint32_t a = 0; a < act_cap; ++a) {
        uint32_t n = count_a[a];
        if (n >= 2) {
            double inv_n = 1.0 / (double)n;
            double var_s = sum_s2[a] - sum_s[a] * sum_s[a] * inv_n;
            if (var_s > 1e-9) {
                double cov_sd = sum_sd[a] - sum_s[a] * sum_d[a] * inv_n;
                total_delta_sse += (cov_sd * cov_sd) / var_s;
            }
        }
    }
    d_out_utility[k] = (float)total_delta_sse;
}

// Kernel 2: Batch commitment-nullspace projection `M_b = J_{Y,b} * P_null` across `B` trajectory states
// `d_jy` has shape `[batch * out_dim * state_dim]`, `d_pnull` has shape `[state_dim * state_dim]`.
__global__ void batch_nullspace_project_kernel(
    const double* __restrict__ d_jy,
    const double* __restrict__ d_pnull,
    uint32_t batch_len,
    uint32_t out_dim,
    uint32_t state_dim,
    double* __restrict__ d_out_proj
) {
    uint32_t total = batch_len * out_dim * state_dim;
    uint32_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= total) return;

    uint32_t c = idx % state_dim;
    uint32_t rem = idx / state_dim;
    uint32_t r = rem % out_dim;
    uint32_t b = rem / out_dim;

    const double* jy_row = d_jy + ((size_t)b * out_dim + r) * state_dim;
    double acc = 0.0;
    for (uint32_t k = 0; k < state_dim; ++k) {
        acc += jy_row[k] * d_pnull[(size_t)k * state_dim + c];
    }
    d_out_proj[idx] = acc;
}

extern "C" {

int lo_cuda_device_count() {
    int count = 0;
    if (cudaGetDeviceCount(&count) != cudaSuccess) {
        return 0;
    }
    return count;
}

int lo_cuda_eval_scouts_run(
    const float* h_activations,
    const float* h_residuals,
    const uint16_t* h_actions,
    uint32_t batch_len,
    uint32_t num_scouts,
    uint32_t num_actions,
    float* h_out_utility
) {
    if (batch_len == 0 || num_scouts == 0) return 0;

    float *d_act = nullptr, *d_res = nullptr, *d_out = nullptr;
    uint16_t *d_a = nullptr;

    size_t act_sz = (size_t)batch_len * num_scouts * sizeof(float);
    size_t res_sz = (size_t)batch_len * sizeof(float);
    size_t a_sz = (size_t)batch_len * sizeof(uint16_t);
    size_t out_sz = (size_t)num_scouts * sizeof(float);

    if (cudaMalloc((void**)&d_act, act_sz) != cudaSuccess) return -1;
    if (cudaMalloc((void**)&d_res, res_sz) != cudaSuccess) { cudaFree(d_act); return -1; }
    if (cudaMalloc((void**)&d_a, a_sz) != cudaSuccess) { cudaFree(d_act); cudaFree(d_res); return -1; }
    if (cudaMalloc((void**)&d_out, out_sz) != cudaSuccess) { cudaFree(d_act); cudaFree(d_res); cudaFree(d_a); return -1; }

    int rc = 0;
    if (cudaMemcpy(d_act, h_activations, act_sz, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(d_res, h_residuals, res_sz, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(d_a, h_actions, a_sz, cudaMemcpyHostToDevice) != cudaSuccess) {
        rc = -2;
    } else {
        uint32_t threads = 128;
        uint32_t blocks = (num_scouts + threads - 1) / threads;
        eval_scouts_kernel<<<blocks, threads>>>(d_act, d_res, d_a, batch_len, num_scouts, num_actions, d_out);
        if (cudaDeviceSynchronize() != cudaSuccess ||
            cudaMemcpy(h_out_utility, d_out, out_sz, cudaMemcpyDeviceToHost) != cudaSuccess) {
            rc = -3;
        }
    }

    cudaFree(d_act);
    cudaFree(d_res);
    cudaFree(d_a);
    cudaFree(d_out);
    return rc;
}

int lo_cuda_batch_nullspace_run(
    const double* h_jy,
    const double* h_pnull,
    uint32_t batch_len,
    uint32_t out_dim,
    uint32_t state_dim,
    double* h_out_proj
) {
    uint32_t total = batch_len * out_dim * state_dim;
    if (total == 0) return 0;

    double *d_jy = nullptr, *d_pn = nullptr, *d_out = nullptr;
    size_t jy_sz = (size_t)total * sizeof(double);
    size_t pn_sz = (size_t)state_dim * state_dim * sizeof(double);

    if (cudaMalloc((void**)&d_jy, jy_sz) != cudaSuccess) return -1;
    if (cudaMalloc((void**)&d_pn, pn_sz) != cudaSuccess) { cudaFree(d_jy); return -1; }
    if (cudaMalloc((void**)&d_out, jy_sz) != cudaSuccess) { cudaFree(d_jy); cudaFree(d_pn); return -1; }

    int rc = 0;
    if (cudaMemcpy(d_jy, h_jy, jy_sz, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(d_pn, h_pnull, pn_sz, cudaMemcpyHostToDevice) != cudaSuccess) {
        rc = -2;
    } else {
        uint32_t threads = 128;
        uint32_t blocks = (total + threads - 1) / threads;
        batch_nullspace_project_kernel<<<blocks, threads>>>(d_jy, d_pn, batch_len, out_dim, state_dim, d_out);
        if (cudaDeviceSynchronize() != cudaSuccess ||
            cudaMemcpy(h_out_proj, d_out, jy_sz, cudaMemcpyDeviceToHost) != cudaSuccess) {
            rc = -3;
        }
    }

    cudaFree(d_jy);
    cudaFree(d_pn);
    cudaFree(d_out);
    return rc;
}

} // extern "C"
