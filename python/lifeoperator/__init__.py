"""LifeOperator Python SDK (`v0.3.2-alpha.1`).

Provides zero-dependency C-ABI (`ctypes`) bindings to `liblo_ffi` (`lo-ffi`),
live `.lo` `Unit` package / Two-Day encounter session execution, readable `.lo`
decompilation of runtime-grown organs, and ergonomic Python Tutor helpers.
"""

from .runtime import LifeOperatorFFI, PythonRuleTutor, find_shared_library

__all__ = [
    "LifeOperatorFFI",
    "PythonRuleTutor",
    "find_shared_library",
]
__version__ = "0.3.2a1"
