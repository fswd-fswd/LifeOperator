# RFC 0005: Hardware Acceleration (`lo-cuda`) & Long-Term Bare-Metal Boundary

- **Status**: `lo-cuda` Implemented (`v0.1.0-alpha`), Bare-Metal `no_std` Planned (`M4`)
- **Crates**: `lo-cuda`, `lo-ffi`

## Context & Problem

Users often ask whether a new "operating kernel for self-evolving programs" must replace Linux/Windows device drivers from day one, or how it maps onto modern GPU clusters.

## Decision

1. **Runtime Layer Positioning Today (`M0–M3`)**:
   - LifeOperator treats host OS kernels (`Linux / Windows`) and GPU drivers (`CUDA`) strictly as **hardware multiplexers & DMA/driver layers** — just as BEAM, JVM, and WASM do.
   - `crates/lo-cuda` compiles optional native `sm_80` (Ampere/A100+) CUDA kernels (`cuda/lo_accel.cu`) for batch scout evaluation and batch commitment-nullspace projection $J_Y \mathbf{P}_{\text{null}}$, while falling back seamlessly to pure safe Rust on CPU-only machines.
2. **`no_std` Unikernel Path (`M4`)**:
   - Core crates (`lo-core`, `lo-ir`, `lo-kernel`) avoid POSIX-specific syscalls in their data structures so they can be gated behind `#![no_std]` + `alloc` in `M4` for embedded robotics and bare-metal RISC-V / x86_64 unikernels.
