"""Zero-dependency `ctypes` bridge and Python Tutor adapter for LifeOperator."""

from __future__ import annotations

import ctypes
import json
import os
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional, Sequence


def _candidate_library_names() -> List[str]:
    if sys.platform.startswith("win"):
        return ["lo_ffi.dll", "liblo_ffi.dll"]
    if sys.platform == "darwin":
        return ["liblo_ffi.dylib"]
    return ["liblo_ffi.so"]


def find_shared_library(explicit_path: Optional[os.PathLike[str] | str] = None) -> Path:
    """Locate the compiled `lo-ffi` shared library across local or cluster build dirs."""
    if explicit_path is not None:
        p = Path(explicit_path).expanduser().resolve()
        if p.is_file():
            return p
        raise FileNotFoundError(f"Explicit lo-ffi library not found: {p}")

    env_override = os.environ.get("LIFEOPERATOR_FFI_LIB")
    if env_override:
        p = Path(env_override).expanduser().resolve()
        if p.is_file():
            return p

    repo_root = Path(__file__).resolve().parents[2]
    search_roots: List[Path] = []
    cargo_target = os.environ.get("CARGO_TARGET_DIR")
    if cargo_target:
        search_roots.append(Path(cargo_target))
    search_roots.append(repo_root / "target")

    names = _candidate_library_names()
    for root in search_roots:
        for profile in ("release", "debug"):
            for name in names:
                cand = root / profile / name
                if cand.is_file():
                    return cand.resolve()

    raise FileNotFoundError(
        "Could not locate compiled `lo-ffi` shared library. "
        "Build it first with `cargo build --release -p lo-ffi` or set `LIFEOPERATOR_FFI_LIB`."
    )


class LifeOperatorFFI:
    """In-process C-ABI handle to the Rust LifeOperator kernel (`lo-ffi`)."""

    def __init__(self, library_path: Optional[os.PathLike[str] | str] = None) -> None:
        self.library_path = find_shared_library(library_path)
        self._lib = ctypes.CDLL(str(self.library_path))

        # Use `c_void_p` as return type so ctypes does not convert the pointer
        # into `bytes` and lose the raw address needed for `lo_free_string`.
        self._lib.lo_runtime_info_json.argtypes = []
        self._lib.lo_runtime_info_json.restype = ctypes.c_void_p

        self._lib.lo_nullspace_session_json.argtypes = [ctypes.c_char_p]
        self._lib.lo_nullspace_session_json.restype = ctypes.c_void_p

        self._lib.lo_platform_nullspace_json.argtypes = [ctypes.c_char_p]
        self._lib.lo_platform_nullspace_json.restype = ctypes.c_void_p

        self._lib.lo_execute_lo_path_json.argtypes = [ctypes.c_char_p]
        self._lib.lo_execute_lo_path_json.restype = ctypes.c_void_p

        self._lib.lo_inspect_lo_path_json.argtypes = [ctypes.c_char_p]
        self._lib.lo_inspect_lo_path_json.restype = ctypes.c_void_p

        self._lib.lo_free_string.argtypes = [ctypes.c_void_p]
        self._lib.lo_free_string.restype = None

    def _consume_c_json(self, ptr: Optional[int]) -> Dict[str, Any]:
        if not ptr:
            raise RuntimeError("lo-ffi returned a NULL pointer")
        try:
            raw_bytes = ctypes.cast(ptr, ctypes.c_char_p).value
            if raw_bytes is None:
                raise RuntimeError("lo-ffi returned empty C string")
            return json.loads(raw_bytes.decode("utf-8"))
        finally:
            self._lib.lo_free_string(ctypes.c_void_p(ptr))

    def runtime_info(self) -> Dict[str, Any]:
        """Return kernel version and active hardware accelerator (`CPU` or `CUDA A100`)."""
        ptr = self._lib.lo_runtime_info_json()
        return self._consume_c_json(ptr)

    def probe_integer_stride_nullspace(
        self,
        sequence: Sequence[int],
        steer_delta: float,
    ) -> Dict[str, Any]:
        """Discover the exact integer lattice commitment-nullspace of an arithmetic progression
        and steer along it while preserving equal-step & endpoint Promises.
        """
        if len(sequence) != 3:
            raise ValueError("`sequence` must contain exactly 3 integers [x0, x1, x2]")
        payload = json.dumps(
            {"sequence": [int(v) for v in sequence], "steer_delta": float(steer_delta)}
        ).encode("utf-8")
        ptr = self._lib.lo_nullspace_session_json(payload)
        return self._consume_c_json(ptr)

    def probe_optical_platform_nullspace(
        self,
        actuators: Sequence[float],
        steer_deltas: Sequence[float],
    ) -> Dict[str, Any]:
        """Discover the 2D commitment-nullspace of a 4-actuator optical platform
        (`Roll == const`, `Pitch == const`) and steer both emergent freedoms simultaneously.
        """
        if len(actuators) != 4 or len(steer_deltas) != 2:
            raise ValueError("Expected 4 actuator coordinates and 2 emergent port deltas")
        payload = json.dumps(
            {
                "actuators": [float(v) for v in actuators],
                "steer_deltas": [float(v) for v in steer_deltas],
            }
        ).encode("utf-8")
        ptr = self._lib.lo_platform_nullspace_json(payload)
        return self._consume_c_json(ptr)

    def execute_lo_path(self, path: os.PathLike[str] | str) -> Dict[str, Any]:
        """Execute a `.lo` Unit package, multi-package encounter session, or Space blueprint."""
        payload = json.dumps({"path": str(path)}).encode("utf-8")
        ptr = self._lib.lo_execute_lo_path_json(payload)
        return self._consume_c_json(ptr)

    def inspect_lo_path(self, path: os.PathLike[str] | str) -> Dict[str, Any]:
        """Decompile mounted and runtime-grown `Unit`s in a `.lo` session or `.json` snapshot into readable `.lo` code."""
        payload = json.dumps({"path": str(path)}).encode("utf-8")
        ptr = self._lib.lo_inspect_lo_path_json(payload)
        return self._consume_c_json(ptr)


@dataclass
class PythonRuleTutor:
    """Reference Python Tutor demonstrating counterfactual minimal-guard extraction
    followed by full Tutor detachment (`calls_after_detach == 0`).
    """

    name: str
    fn: Callable[[Dict[str, Any]], Any]
    calls: int = 0
    detached: bool = False

    def consult(self, obs: Dict[str, Any]) -> Any:
        if self.detached:
            raise RuntimeError(
                f"Tutor '{self.name}' has already been detached; fast crystallized path must run alone!"
            )
        self.calls += 1
        return self.fn(obs)

    def crystallize_and_detach(
        self,
        exemplars: Sequence[Dict[str, Any]],
        candidate_keys: Sequence[str],
        counterfactual_pool: Dict[str, Sequence[Any]],
    ) -> Callable[[Dict[str, Any]], Dict[str, Any]]:
        """Probe counterfactual perturbations in a scratch copy (ShadowSpace semantics),
        reject spurious correlations, synthesize guarded rules, and detach this Tutor.
        """
        causal_keys: List[str] = []
        for key in candidate_keys:
            changed = False
            for ex in exemplars:
                base_out = self.consult(ex)
                for alt in counterfactual_pool.get(key, ()):
                    if alt == ex.get(key):
                        continue
                    shadow = dict(ex)
                    shadow[key] = alt
                    if self.consult(shadow) != base_out:
                        changed = True
                        break
                if changed:
                    break
            if changed:
                causal_keys.append(key)

        rule_table: Dict[tuple, Any] = {}
        for ex in exemplars:
            guard_sig = tuple((k, ex.get(k)) for k in causal_keys)
            rule_table[guard_sig] = self.consult(ex)

        self.detached = True

        def guarded_operator(live_obs: Dict[str, Any]) -> Dict[str, Any]:
            sig = tuple((k, live_obs.get(k)) for k in causal_keys)
            if sig in rule_table:
                return {
                    "status": "Consent",
                    "guard_keys": list(causal_keys),
                    "value": rule_table[sig],
                }
            return {
                "status": "Hesitate",
                "guard_keys": list(causal_keys),
                "reason": f"SideExit on unseen guard {sig}; live state untouched",
            }

        return guarded_operator
