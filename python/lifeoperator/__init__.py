"""LifeOperator Python SDK (`v0.1.0-alpha`).

Provides zero-dependency C-ABI (`ctypes`) bindings to `liblo_ffi` (`lo-ffi`)
and ergonomic Python Tutor / falsification helpers so AI researchers can plug
Python/LLM teachers into the Rust LifeOperator kernel without a build step.
"""

from .runtime import LifeOperatorFFI, PythonRuleTutor, find_shared_library

__all__ = [
    "LifeOperatorFFI",
    "PythonRuleTutor",
    "find_shared_library",
]
__version__ = "0.1.0a1"
