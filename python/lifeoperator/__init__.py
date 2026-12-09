"""LifeOperator Python SDK (`v0.2.0-alpha`).

Provides zero-dependency C-ABI (`ctypes`) bindings to `liblo_ffi` (`lo-ffi`),
live `.lo` `Unit` package / encounter session execution, and ergonomic Python
Tutor / falsification helpers.
"""

from .runtime import LifeOperatorFFI, PythonRuleTutor, find_shared_library

__all__ = [
    "LifeOperatorFFI",
    "PythonRuleTutor",
    "find_shared_library",
]
__version__ = "0.2.0a1"
