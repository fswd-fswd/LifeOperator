# LifeOperator Python SDK (`lifeoperator`)

Zero-dependency Python `ctypes` bindings (`lo-ffi`) and counterfactual `PythonRuleTutor` helpers for the **LifeOperator** experimental runtime (`v0.1.0-alpha.1`).

## Quickstart

1. Build the Rust C-ABI shared library (`liblo_ffi.so` / `lo_ffi.dll` / `liblo_ffi.dylib`):
   ```bash
   cargo build --release -p lo-ffi
   ```
2. Install or import this package:
   ```bash
   pip install ./python
   python python/examples/custom_python_tutor.py
   ```

Contact: Gehua Weng (`wenggehua@westlake.edu.cn`)
