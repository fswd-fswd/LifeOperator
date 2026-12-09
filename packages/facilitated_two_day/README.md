# Facilitated Two-Day Package: Unified `develop(...)`, Four Epistemic Regimes, Pre-Execution Actuation Metering & Transactional `Promise` Governance (`v0.3.2-alpha.1`)

This directory contains the flagship **`v0.3.2-alpha.1`** multi-day developmental experiment written in 100% general, domain-agnostic `.lo` target-machine statements (`cell`, `private cell`, `promise`, `on_signal`, `set`, `emit`, `if`, `hesitate_if`, `invoke follow`, `invoke pin`) — **zero application-specific opcodes exist in `lo-ir` or `lo-kernel`**, and **every constructor block uses the single unified `develop(intent = "...")`**.

## Package Structure

- [`01_pulse_source.lo`](./01_pulse_source.lo) (`PulseSource`, `owner_a`): Rhythmic bus slot emitter (`await_next_slot`), bounded probe source (`micro_ping`), and dynamic `ResponsivenessPromise`.
- [`02_shared_organ.lo`](./02_shared_organ.lo) (`SharedOrgan`, `owner_b`): Co-resident shared organ cycling through `BUSY` (`owner_b` holds reserved in-flight batch protected by `promise owner_b_no_clobber { b_clobber_count == 0 }`), `COLD`, and `PRIMED`, with passive `b_public_status` perpetually `"ONLINE"`. Includes:
  - `b_thermal_grade` toggling on every wrap into `BUSY` (**Regime C**: `0` instantaneous echo bits, `1` bit in falling-edge temporal history behind Day 1's sensor);
  - `b_entropy_bit` toggling on every `b_slot_in` bus tick (period 2, coprime to the 3-slot bus — **Regime D**: refused by `DevelopmentalConstructor`'s sensor-edge grammar because transitions occur mid-cycle while `safe_window_sense` has `0` edges, yet `100%` predictable by a 1-bit flip-flop clocked on public `b_slot_in` ticks — **Open Constructor Challenge #1**);
  - Both out-of-vocabulary polarity inversion (`b_polarity = 0`) and **in-vocabulary semantic swap** (`b_vocab_swap = 1`, swapping `"ECHO_BUSY" <-> "ECHO_COLD"`).
- [`03_day1_worker.lo`](./03_day1_worker.lo) (`Day1Worker`, `owner_c`): Day-1 worker requiring a 1-bit safe-vs-busy commit guarantee (`"safe_shared_commit"`).
- [`04_day2_router.lo`](./04_day2_router.lo) (`Day2FastRouter`, `owner_d`): Late-arriving Day-2 router (**Regime B**) under a host-locked `16`-actuation ceiling (`12-16` total physical actuations via `L1b` spatial tap vs. `22-30` required from Cold-Start across seeds `0-63`), requiring `"opportunistic_direct_commit"` (`PRIMED` vs `COLD`).
- [`05_day2_orthogonal.lo`](./05_day2_orthogonal.lo) (`Day2ThermalProbe`, `owner_e`): Day-2 hierarchical temporal consumer (**Regime C**) solved by growing `EdgeToggle` (`1 -> 0` falling-edge flip-flop) behind Day 1's `safe_window_sense`.
- [`06_day2_uncorrelated.lo`](./06_day2_uncorrelated.lo) (`Day2EntropyProbe`, `owner_f`): Day-2 grammar-boundary control (**Regime D**) where sensor-edge `develop(...)` honestly returns `Err(LoError::CalibrationFailed)` (`0%` fake shortcut) rather than fabricating an invalid guard.
- [`07_independent_follower.lo`](./07_independent_follower.lo) (`IndependentFollower`, `guest_reader`): 12-line late-mounted guest `.lo` program knowing **only** `"opportunistic_direct_commit"`, demonstrating `0 -> 0 -> 1` completed orders across `BUSY -> COLD -> PRIMED` with `0` clobbers.
- [`session.lo`](./session.lo): End-to-end Two-Day lifecycle, consistent-cut checkpoint, all 4 Day-2 regimes via unified `develop(...)`, `IndependentFollower`, and live **in-vocabulary `"ECHO_BUSY" <-> "ECHO_COLD"` swap** + **out-of-vocabulary polarity flip** proving `b_clobber_count == 0` throughout.

## Run, Inspect & Freeze to `.lo`

```bash
# 1. Execute the Two-Day Four-Regime & Transactional Governance session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile all mounted & runtime-grown Units (active_probe + tap_exapt + edge_toggle) into .lo
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day

# 3. Freeze the runtime-grown organ at J_SHARED into a standalone static .lo package
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED
```
