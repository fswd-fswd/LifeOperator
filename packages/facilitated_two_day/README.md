# Facilitated Two-Day Package: Parsimony Ladder, Non-Clobbering Active Sensing, Mid-Flight Snapshot, Tap Exaptation & Live `pin / follow` Governance

This directory contains the flagship **`v0.3.0-alpha`** multi-day experiment written in 100% general, domain-agnostic `.lo` target-machine statements (`cell`, `private cell`, `promise`, `on_signal`, `set`, `emit`, `if`, `hesitate_if`, `invoke follow`, `invoke pin`) — **zero application-specific opcodes exist in `lo-ir` or `lo-kernel`**.

## Package Structure

- [`01_pulse_source.lo`](./01_pulse_source.lo) (`PulseSource`, `owner_a`): Rhythmic bus slot emitter (`await_next_slot`), bounded probe source (`micro_ping`), and dynamic `ResponsivenessPromise`.
- [`02_shared_organ.lo`](./02_shared_organ.lo) (`SharedOrgan`, `owner_b`): Co-resident shared organ cycling through `BUSY` (`owner_b` holds reserved in-flight batch protected by `promise owner_b_no_clobber { b_clobber_count == 0 }`), `COLD`, and `PRIMED`, with passive `b_public_status` perpetually reading `"ONLINE"`, plus an orthogonal private `b_thermal_grade` never echoed on `b_echo_bus`.
- [`03_day1_worker.lo`](./03_day1_worker.lo) (`Day1Worker`, `owner_c`): Day-1 worker requiring only a coarse 1-bit safe-vs-busy commit guarantee (`"safe_shared_commit"`).
- [`04_day2_router.lo`](./04_day2_router.lo) (`Day2FastRouter`, `owner_d`): Unknown Day-2 program arriving after overnight cold snapshot restore under a tight probe budget (`max_probes = 10`), requiring zero-restage `"opportunistic_direct_commit"` (`PRIMED` vs `COLD`).
- [`05_day2_orthogonal.lo`](./05_day2_orthogonal.lo) (`Day2ThermalProbe`, `owner_e`): Day-2 honest negative control asking for `"thermal_grade_commit"` (orthogonal to `raw_echo_tap` $\to$ honest `CalibrationFailed`, `0%` fake shortcut).
- [`session.lo`](./session.lo): End-to-end Two-Day lifecycle, cold consistent-cut checkpoint, 3 Day-2 regimes, and live in-place partner polarity flip (`owner_set SharedOrgan.b_polarity = 0 by owner_b`) testing `pin` (`AssumptionInvalidated`) vs. `follow` (`Hesitate` $\to$ `rev = 2` `100%` recovery).

## Run, Inspect & Freeze to `.lo`

```bash
# 1. Execute the Two-Day Facilitated-Variation & Governance session
cargo run --release -p lo-cli -- run packages/facilitated_two_day

# 2. Decompile all mounted & runtime-grown Units into human-readable .lo source code
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day

# 3. Freeze the runtime-grown organ at J_SHARED into a standalone static .lo package
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED
```
