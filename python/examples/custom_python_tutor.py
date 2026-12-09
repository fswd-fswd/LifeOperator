#!/usr/bin/env python3
"""End-to-end verification of the zero-dependency Python SDK against `liblo_ffi`."""

from __future__ import annotations

import sys
from pathlib import Path

# Allow running directly from `python/examples/custom_python_tutor.py` without pip install
SDK_ROOT = Path(__file__).resolve().parents[1]
if str(SDK_ROOT) not in sys.path:
    sys.path.insert(0, str(SDK_ROOT))

from lifeoperator import LifeOperatorFFI, PythonRuleTutor  # noqa: E402


def main() -> None:
    ffi = LifeOperatorFFI()
    info = ffi.runtime_info()
    print(f"[1] Connected to {info['name']} v{info['version']} ({info['accelerator']})")

    # 1. Exact 64-bit integer lattice commitment-nullspace discovery & steering
    # Canonical positive lattice step is [2, 1, 0]: +3 steps maps [10, 20, 30] -> [16, 23, 30] (stride 10 -> 7)
    res_int = ffi.probe_integer_stride_nullspace(sequence=[10, 20, 30], steer_delta=3.0)
    print(
        f"[2] Integer Lattice Nullspace Port '{res_int['discovered_port_name']}': "
        f"lattice_step={res_int['integer_lattice_step']} | "
        f"[10, 20, 30] -> {res_int['steered_sequence']} | "
        f"equal_step={res_int['equal_step_preserved']}, endpoint={res_int['endpoint_preserved']}"
    )
    assert res_int["ok"] is True
    assert res_int["steered_sequence"] == [16, 23, 30]
    assert res_int["equal_step_preserved"] is True
    assert res_int["endpoint_preserved"] is True

    # 1b. Exact 64-bit integer preservation above IEEE-754 f64 mantissa limit (N = 2^53 + 1)
    n_large = (1 << 53) + 1
    res_large_0 = ffi.probe_integer_stride_nullspace(
        sequence=[n_large, n_large, n_large], steer_delta=0.0
    )
    res_large_3 = ffi.probe_integer_stride_nullspace(
        sequence=[n_large, n_large, n_large], steer_delta=3.0
    )
    assert res_large_0["steered_sequence"] == [n_large, n_large, n_large]
    assert res_large_0["endpoint_preserved"] is True
    assert res_large_3["steered_sequence"] == [n_large + 6, n_large + 3, n_large]
    assert res_large_3["equal_step_preserved"] is True
    assert res_large_3["endpoint_preserved"] is True
    print(
        f"[2b] >2^53 ExactInt C-ABI Check (N={n_large}): 0-step={res_large_0['steered_sequence'][2] == n_large} | "
        f"+3-step={[v - n_large for v in res_large_3['steered_sequence']]} (0 f64 rounding!)"
    )

    # 2. Continuous 4-actuator optical platform 2D commitment-nullspace
    res_plat = ffi.probe_optical_platform_nullspace(
        actuators=[1.0, 1.0, 1.0, 1.0],
        steer_deltas=[0.40, -0.15],
    )
    print(
        f"[3] 4-Actuator Platform Nullspace: {res_plat['ports_born']} ports born | "
        f"roll_res={res_plat['roll_residual']:.2e}, pitch_res={res_plat['pitch_residual']:.2e} | "
        f"actuators={[round(v, 4) for v in res_plat['steered_actuators']]}"
    )
    assert res_plat["ok"] is True
    assert res_plat["ports_born"] == 2
    assert res_plat["roll_residual"] < 1e-10
    assert res_plat["pitch_residual"] < 1e-10

    # 3. Python Tutor counterfactual crystallization & physical detachment
    def slow_llm_stub(obs: dict) -> str:
        # True rule depends ONLY on `office`, even if training exemplars correlate with `ink_color`
        return {"Hangzhou": "CN-HZ-QUEUE", "Boston": "US-BOS-QUEUE"}[obs["office"]]

    tutor = PythonRuleTutor(name="mock_llm_router", fn=slow_llm_stub)
    exemplars = [
        {"office": "Hangzhou", "ink_color": "crimson", "stamp_id": 101},
        {"office": "Boston", "ink_color": "cobalt", "stamp_id": 202},
    ]
    fast_op = tutor.crystallize_and_detach(
        exemplars=exemplars,
        candidate_keys=["office", "ink_color", "stamp_id"],
        counterfactual_pool={
            "office": ["Hangzhou", "Boston"],
            "ink_color": ["crimson", "cobalt", "emerald"],
            "stamp_id": [101, 202, 999],
        },
    )
    calls_at_detach = tutor.calls

    # Unseen ink color on known office succeeds with ZERO Tutor invocations
    out_hz = fast_op({"office": "Hangzhou", "ink_color": "emerald", "stamp_id": 777})
    # Unseen office triggers safe Hesitate brake instead of hallucinating a corrupt write
    out_tyo = fast_op({"office": "Tokyo", "ink_color": "crimson", "stamp_id": 888})

    print(
        f"[4] Detached Python Tutor: guard_keys={out_hz['guard_keys']} (ink_color rejected!) | "
        f"HZ->{out_hz['status']}:{out_hz['value']} | Tokyo->{out_tyo['status']} | "
        f"extra_tutor_calls={tutor.calls - calls_at_detach}"
    )
    assert out_hz["guard_keys"] == ["office"]
    assert out_hz["status"] == "Consent" and out_hz["value"] == "CN-HZ-QUEUE"
    assert out_tyo["status"] == "Hesitate"
    assert tutor.calls == calls_at_detach

    # 4. Execute Multi-Package Encounter & Late-Mount Session via C-ABI
    pkg_dir = SDK_ROOT.parent / "packages" / "flagship_emergence"
    res_pkg = ffi.execute_lo_path(pkg_dir)
    assert res_pkg["ok"] is True
    sess_out = res_pkg["outcome"]
    assert sess_out["kind"] == "Session"
    assert sess_out["units_mounted"] == ["UnitA", "UnitB", "ConsumerC", "DownstreamD"]
    assert sess_out["assertions_passed"] == 10
    print(
        f"[5] Multi-Package Encounter Session via C-ABI: units={sess_out['units_mounted']} | "
        f"junctions={sess_out['junctions_formed']} | assertions_passed={sess_out['assertions_passed']}"
    )

    # 5. Execute v0.3 Two-Day Facilitated-Variation & Governance Session + Inspect Decompiled .lo Organs
    two_day_dir = SDK_ROOT.parent / "packages" / "facilitated_two_day"
    res_td = ffi.execute_lo_path(two_day_dir)
    assert res_td["ok"] is True, f"two-day session failed: {res_td}"
    td_out = res_td["outcome"]
    assert td_out["kind"] == "Session"
    assert td_out["assertions_passed"] >= 14

    insp = ffi.inspect_lo_path(two_day_dir)
    assert insp["ok"] is True
    assert "unit J_SHARED_grown_unit" in insp["lo_source"]
    assert "tap_exapt(" in insp["lo_source"]
    print(
        f"[6] v0.3 Two-Day Facilitated-Variation & .lo Decompilation via C-ABI: "
        f"assertions_passed={td_out['assertions_passed']} | grown_organ_decompiled=True"
    )
    print("[OK] All Python SDK & C-ABI FFI assertions passed.")


if __name__ == "__main__":
    main()
