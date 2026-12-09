# LifeOperator Python SDK (`lifeoperator` `v0.2.0a1`)

Zero-dependency Python `ctypes` bindings (`lo-ffi`), live `.lo` modular `Unit` / encounter `session` execution (`execute_lo_path`), and counterfactual `PythonRuleTutor` helpers for the **LifeOperator** self-constructing runtime (`v0.2.0-alpha.1`).

## Quickstart

1. Build the Rust C-ABI shared library (`liblo_ffi.so` / `lo_ffi.dll` / `liblo_ffi.dylib`):
   ```bash
   cargo build --release -p lo-ffi
   ```
2. Install or import this package and run the end-to-end verification script (covering `> 2^53` `i128` nullspace steering, 4-actuator symbiosis, `PythonRuleTutor` detachment, and the 4-package `packages/flagship_emergence` session):
   ```bash
   pip install ./python
   python python/examples/custom_python_tutor.py
   ```

Contact: Gehua Weng (`wenggehua@westlake.edu.cn`)
