# Your First 15 Minutes on LifeOperator (`.lo` Hands-On Quickstart)

This walkthrough takes you from zero to writing, growing, inspecting, and freezing your first living `.lo` program — **without modifying a single line of Rust**.

Prerequisites: Rust stable toolchain (`1.78+`, required for Cargo lockfile v4; verified on current stable). Core crates compile in seconds with zero external system libraries.

---

## Step 1 (Minutes 0–3): Run a Two-Day Living Session & Inspect What Grew

Run the flagship multi-package session in [`packages/facilitated_two_day/`](../packages/facilitated_two_day/):

```bash
cargo run --release -p lo-cli -- run packages/facilitated_two_day
```

What just happened?
1. Two independent `.lo` units — [`01_pulse_source.lo`](../packages/facilitated_two_day/01_pulse_source.lo) (`owner_a`) and [`02_shared_organ.lo`](../packages/facilitated_two_day/02_shared_organ.lo) (`owner_b`) — met at an authorized junction `J_SHARED`.
2. Before any failure (`frustration_count == 0`), `develop(intent = "safe_shared_commit")` stayed **100% silent (`0` physical actuations, `0` cells allocated)**.
3. After `Day1Worker` experienced 1 natural miss on a cold window, `develop(...)` explored inside reversible `ShadowSpace` tokens (`ShadowTrialToken`), rejected blind open-loop actuation because it tripped `owner_b`'s `promise owner_b_no_clobber`, and grew an active-probe sense organ (`safe_window_sense`) + an accessible intermediate `raw_echo_tap` cell.
4. On Day 2, subsequent `develop(...)` calls reused that Day-1 organ across **Regime A** (`0` trials), **Regime B** (`12–16` physical actuations via `TapExaptation` vs. `22–30` required from Cold-Start across seeds `0–63`), **Regime C** (1-bit falling-edge `EdgeToggle` flip-flop), and **Regime D** (honest `CalibrationFailed` refusal).

Now decompile every mounted and runtime-grown `Unit` back into readable `.lo` source:

```bash
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
```

---

## Step 2 (Minutes 3–8): Write Your Own Guest `.lo` Program

Suppose you arrive on Day 2 as an independent application developer (`guest_reader`). You know **nothing** about `PulseSource`, `SharedOrgan`, private `0/1` polarity encodings, or `micro_ping` echoes — you only know the public effect intent `"opportunistic_direct_commit"`.

Open [`packages/facilitated_two_day/07_independent_follower.lo`](../packages/facilitated_two_day/07_independent_follower.lo):

```text
unit IndependentFollower (owner = guest_reader) {
  cell reader_orders_completed : Int = 0
  cell reader_last_status : Text = "IDLE"

  act try_order (
    args = ["GUEST_ORDER"],
    effect_intent = "guest_reader_order_done",
    witness = reader_last_status,
    expected = "ORDER_COMPLETED"
  ) {
    set reader_last_status = "SKIPPED"
    invoke follow("opportunistic_direct_commit", arg)
    set reader_orders_completed = reader_orders_completed + 1
    set reader_last_status = "ORDER_COMPLETED"
  }
}
```

You can validate any standalone `.lo` unit file directly:

```bash
cargo run --release -p lo-cli -- run packages/facilitated_two_day/07_independent_follower.lo
```

When mounted in [`packages/facilitated_two_day/session.lo`](../packages/facilitated_two_day/session.lo) and called across three consecutive bus slots (`BUSY -> COLD -> PRIMED`):
- On `BUSY`: `follow(...)` safely hesitates (`reader_orders_completed == 0`, `b_clobber_count == 0`);
- On `COLD`: `follow(...)` safely hesitates (`reader_orders_completed == 0`, `0` wasted drops);
- On `PRIMED`: `follow(...)` commits and verifies (`reader_orders_completed == 1`)!

---

## Step 3 (Minutes 8–12): Author a Custom Constructor Purely in `.lo` Userland

Want to prototype a new sensory circuit at a `Junction` without recompiling Rust? Inside any `session`, a `constructor` block can allocate local junction memory (`alloc_cell`) and publish capability-checked observers (`publish_observe`) and guarded actions (`publish_act`):

```text
constructor CustomCoolGuard for J_USER (require_trouble = false, max_probes = 8, max_state_cells = 4) {
  alloc_cell prev_free : Bool = true
  alloc_cell tog_bit : Int = 0
  alloc_cell cool_sense_out : Int = 0

  publish_observe user_cool_sense edge_toggle(
    upstream = window_free,
    pass = true,
    from = true,
    to = false,
    phase = 0,
    prev = prev_free,
    toggle = tog_bit,
    out = cool_sense_out
  )

  publish_act user_cool_commit (
    effect_intent = "cool_only_commit",
    witness = out_wit,
    expected = "COOL_OK"
  ) {
    guarded_sequence(obs = user_cool_sense, pass = 1, busy = [], commit = cool_commit)
  }
}
```

Every `publish_observe` and `publish_act` call passes through the exact same `lo-kernel` locality verifier and pre-execution actuation ceiling as built-in Rust constructors (`0` private cell access allowed).

---

## Step 4 (Minutes 12–15): Freeze a Grown Organ into Static, Git-Reviewable `.lo`

In production or safety-critical deployments, you never have to deploy "mystery runtime state". Freeze the grown organ at `J_SHARED` into a standalone `.lo` unit file:

```bash
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo
```

Open `target/frozen_j_shared.lo` in your editor: every allocated cell, `active_probe`, `tap_exapt`, `edge_toggle`, and `guarded_sequence` is plain, deterministic `.lo` code that you can diff in Git and audit line by line.

Because a junction-grown `Unit` wires together its neighbor packages' public ports (`micro_ping`, `b_echo_bus`, `direct_fast_commit`), you mount `target/frozen_j_shared.lo` alongside its neighbor units in a static `session` with **zero `constructor` blocks** (for example, saving the snippet below as `target/verify_frozen.lo` and running `cargo run --release -p lo-cli -- run target/verify_frozen.lo`):

```text
session run_frozen_without_constructors {
  mount "../packages/facilitated_two_day/01_pulse_source.lo"
  mount "../packages/facilitated_two_day/02_shared_organ.lo"
  mount "../packages/facilitated_two_day/07_independent_follower.lo"
  mount "frozen_j_shared.lo"

  form_junction J_STATIC (
    members = [PulseSource, SharedOrgan],
    visible = [a_actual_rate, a_probe_bus, a_slot_bus, b_public_status, b_probe_in, b_slot_in, b_stage_ack, b_echo_bus, b_day1_witness, b_day2_witness, b_thermal_witness, b_entropy_witness],
    passive_status = [b_public_status],
    stimulus = [a_probe_bus],
    outcomes = [b_day1_witness, b_day2_witness, b_thermal_witness, b_entropy_witness],
    wire = (a_probe_bus == "MICRO_PULSE" -> b_probe_in),
    wire = (a_slot_bus == "BUS_TICK" -> b_slot_in),
    callable_acts = [micro_ping, await_next_slot, stage_mode, commit_work, direct_fast_commit, thermal_commit, entropy_commit],
    trace_window_ms = 25.0,
    transport_delay_ms = 5.0
  )

  // Zero constructors run! IndependentFollower immediately uses the frozen organ:
  invoke_follow "guest_reader_order_done" by guest_reader arg = "STATIC_COLD" expect_verified = false
  assert_cell_eq(reader_orders_completed, 0)
  // Crucial proof: the grown organ pre-checked ECHO_COLD and avoided touching direct_fast_commit!
  assert_cell_eq(b_day2_witness, "NONE")

  invoke_act await_next_slot by root arg = "TICK"
  invoke_follow "guest_reader_order_done" by guest_reader arg = "STATIC_PRIMED" expect_verified = true
  assert_cell_eq(reader_orders_completed, 1)
  assert_cell_eq(b_clobber_count, 0)
}
```

**See the grown organ's causal role in one line (A/B Ablation Test)**:
- **With `mount "frozen_j_shared.lo"` present**: All **6 assertions pass** — on the `COLD` slot, the frozen `TapExaptation` organ probes `SharedOrgan`, sees `"ECHO_COLD"`, and **brakes before touching `direct_fast_commit`**, keeping `b_day2_witness == "NONE"`.
- **Comment out `mount "frozen_j_shared.lo"` and re-run**: `IndependentFollower` falls back to calling `SharedOrgan::direct_fast_commit` blindly on the `COLD` slot, mutating `b_day2_witness` to `"COLD_MISS"` and **immediately failing `assert_cell_eq(b_day2_witness, "NONE")`**.

---

## Next Steps

- Ready to try **Open Constructor Challenge #1** (discovering public `b_slot_in` as an auxiliary clock wire on Regime D within `<= 36` physical actuations)? See [`CONTRIBUTING.md`](../CONTRIBUTING.md).
- Want to connect an external Python or LLM Tutor into `ShadowSpace` crystallization? Run `python3 python/examples/custom_python_tutor.py`.
