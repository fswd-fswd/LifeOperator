//! Flagship `v0.3` Multi-Package Emergence, Trouble-Driven Parsimony, Two-Day Facilitated
//! Variation (3 Honest Regimes), Mid-Flight Snapshot, and Live `replay / pin / follow` Suite.
//!
//! Executes the actual general-purpose `.lo` packages in `packages/flagship_emergence/` and
//! `packages/facilitated_two_day/` through `lo-lang`, `lo-kernel`, and `lo-constructors`
//! (zero demo-specific opcodes, zero constructor omniscience).

use lo_constructors::{
    grow_developmental_circuit, grow_junction_circuits, grow_tap_exaptation_circuit,
    ActionChainConstructor, ActiveObserverConstructor, DevelopmentalConstructor,
    LocalConstructorUnit, SynthesisBudget, TapExaptationConstructor,
};
use lo_core::{values_agree, LoError, Rights, Value};
use lo_ir::{BindingPolicy, SemanticAnchor};
use lo_kernel::{ActReceipt, ContactCoupling, RecordedStep, ReplayTape, Space};
use lo_lang::SpaceSession;
use serde::{Deserialize, Serialize};

const PKG_01_UNIT_A: &str = include_str!("../../../packages/flagship_emergence/01_unit_a.lo");
const PKG_02_UNIT_B: &str = include_str!("../../../packages/flagship_emergence/02_unit_b.lo");
const PKG_02_UNIT_B_INVERTED: &str =
    include_str!("../../../packages/flagship_emergence/02_unit_b_inverted.lo");
const PKG_03_CONSUMER_C: &str =
    include_str!("../../../packages/flagship_emergence/03_consumer_c.lo");
const PKG_04_DOWNSTREAM_D: &str =
    include_str!("../../../packages/flagship_emergence/04_downstream_d.lo");

const TD_01_PULSE: &str = include_str!("../../../packages/facilitated_two_day/01_pulse_source.lo");
const TD_02_SHARED: &str = include_str!("../../../packages/facilitated_two_day/02_shared_organ.lo");
const TD_03_DAY1: &str = include_str!("../../../packages/facilitated_two_day/03_day1_worker.lo");
const TD_04_DAY2: &str = include_str!("../../../packages/facilitated_two_day/04_day2_router.lo");
const TD_05_ORTH: &str =
    include_str!("../../../packages/facilitated_two_day/05_day2_orthogonal.lo");
const TD_06_ENTROPY: &str =
    include_str!("../../../packages/facilitated_two_day/06_day2_uncorrelated.lo");
const TD_07_FOLLOWER: &str =
    include_str!("../../../packages/facilitated_two_day/07_independent_follower.lo");

#[derive(Clone, Copy)]
struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next_u64(&mut self) -> u64 {
        let mut z = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0 = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_usize(&mut self, modulo: usize) -> usize {
        (self.next_u64() as usize) % modulo
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OmniscientAdapterComparison {
    pub omniscient_formation_probes: usize,
    pub grown_junction_formation_probes: usize,
    pub omniscient_steady_ops_per_commit: f64,
    pub grown_junction_steady_ops_per_commit: f64,
    pub omniscient_private_assumptions: usize,
    pub grown_junction_private_cells_accessed: usize,
    pub omniscient_yield_after_inverted_swap: f64,
    pub grown_junction_yield_after_inverted_swap: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TwoDayFacilitatedVariationSummary {
    pub seed: u64,
    /// Trouble-driven silence: deleting trouble leaves `0` probes & `0` grown organs.
    pub untroubled_zero_probes_verified: bool,
    /// Unshared Parsimony L0: selects `OpenLoopCalibratedSequence` (`0` cells, `<= 6` actuations).
    pub unshared_selected_parsimony_l0: bool,
    pub unshared_l0_probes_used: usize,
    /// Shared Day-1 non-clobbering & transactional kernel `Promise` gate comparison:
    pub astra_open_loop_clobbers_on_shared: i64,
    pub open_loop_live_promise_faults_with_gate: u64,
    pub lifeop_l2_clobbers_on_shared: i64,
    pub lifeop_l2_steady_promise_faults: u64,
    pub day1_free_window_yield: f64,
    /// Mid-flight Chandy-Lamport cold JSON snapshot (with delayed message in flight + exact tickets):
    pub mid_flight_snapshot_in_flight_msgs: usize,
    pub mid_flight_cold_restore_bit_exact: bool,
    /// Day-2 Four Honest Epistemic Regimes under unified physical actuation accounting (`<= 16` for L1b):
    pub day2_tight_probe_budget: usize,
    pub regime_a_direct_reuse_probes: usize,
    pub regime_a_direct_reuse_yield: f64,
    pub regime_b_cold_start_succeeded_within_budget: bool,
    pub regime_b_cold_start_actuations_required: usize,
    pub regime_b_one_bit_cache_false_commit_rate: f64,
    pub regime_b_exploratory_trials: usize,
    pub regime_b_inherited_sensor_actuations: usize,
    pub regime_b_tap_exaptation_probes_used: usize,
    pub regime_b_tap_exaptation_primed_precision: f64,
    pub regime_b_day1_worker_unbroken_yield: f64,
    pub late_mounted_independent_follower_verified: bool,
    pub regime_c_spatial_only_rejected: bool,
    pub regime_c_temporal_edge_toggle_actuations: usize,
    pub regime_c_temporal_edge_toggle_cool_precision: f64,
    pub regime_d_uncorrelated_honest_zero_shortcut: bool,
    pub regime_d_slot_clocked_public_observer_yield: f64,
    /// Same-Space Live Drift Governance: In-Vocabulary `"ECHO_BUSY" <-> "ECHO_COLD"` Swap + Out-of-Vocab Flip:
    pub in_vocab_swap_pin_invalidated_zero_clobber: bool,
    pub in_vocab_swap_follow_healed_yield: f64,
    pub live_flip_pin_raised_assumption_invalidated: bool,
    pub live_flip_pin_silent_wrong_commits: usize,
    pub live_flip_follow_recalibrated_rev2_yield: f64,
    pub replay_tape_verified: bool,
    pub frozen_lo_static_remount_verified: bool,
    pub decompiled_grown_unit_lo: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlagshipEmergenceSummary {
    /// Ruler 1: Late-mounted `ConsumerC` & 2nd-order `DownstreamD` recursive inheritance
    pub pre_growth_blind_yield: f64,
    pub late_mounted_consumer_c_yield: f64,
    pub second_order_downstream_d_yield: f64,
    /// Ruler 2: Physical finite-delay trace expiry (`d > W` vs `d <= W`)
    pub within_window_d6_w25_grew: bool,
    pub expired_window_d35_w20_blocked_by_eviction: bool,
    /// Ruler 3: Active-probe "Action as Sense Organ" over constant `"IDLE"` passive status
    pub passive_status_constant_idle_separation: f64,
    pub active_probe_heldout_separation_acc: f64,
    pub junction_allocated_state_cells: usize,
    pub grown_observe_port_name: String,
    pub grown_act_port_name: String,
    /// Ruler 4: Post-growth `Owner_A` dynamic setpoint tracking & downward high-load hesitation
    pub owner_a_post_growth_setpoint_tracking_acc: f64,
    pub high_load_safe_hesitation_zero_corrupt: bool,
    pub downward_feedback_recorded_at_junction: bool,
    /// Ruler 5: Inverted private `0/1` partner (`02_unit_b_inverted.lo`) calibration & unanchored honesty
    pub inverted_partner_calibrated_consumer_c_yield: f64,
    pub unanchored_observer_discovered_without_fake_semantics: bool,
    /// Ruler 6: Surgical Lesion (`J_AB` excised vs restored) + Honest Omniscient Adapter Cost Table
    pub surgical_lesion_consumer_c_yield: f64,
    pub surgical_restore_consumer_c_yield: f64,
    pub adapter_comparison: OmniscientAdapterComparison,
    /// Flagship v0.3: Two-Day Facilitated Variation, Parsimony Ladder, Cold Snapshot & Live Governance
    pub v03_two_day_facilitated_variation: TwoDayFacilitatedVariationSummary,
}

fn mount_ab_and_form_junction(
    inverted_b: bool,
    expose_witness: bool,
    trace_window_ms: f64,
    transport_delay_ms: f64,
) -> Result<(SpaceSession, lo_core::JunctionId), LoError> {
    let mut sess = SpaceSession::new("flagship_ab");
    sess.mount_unit_str(PKG_01_UNIT_A, Some("01_unit_a.lo".into()))
        .map_err(LoError::DeviceError)?;
    let b_src = if inverted_b {
        PKG_02_UNIT_B_INVERTED
    } else {
        PKG_02_UNIT_B
    };
    sess.mount_unit_str(b_src, Some("02_unit_b.lo".into()))
        .map_err(LoError::DeviceError)?;

    let j_caller = sess
        .ensure_caller(
            "ctor_J_AB",
            Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
        )
        .map_err(LoError::DeviceError)?;

    let unit_a = sess.units["UnitA"];
    let unit_b = sess.units["UnitB"];
    let a_rate = sess.cells["a_actual_rate"];
    let a_probe = sess.cells["a_probe_bus"];
    let b_status = sess.cells["b_public_status"];
    let b_ack = sess.cells["b_arm_ack"];
    let b_echo = sess.cells["b_echo_bus"];
    let b_out = sess.cells["b_external_outcome"];

    let mut vis = vec![a_rate, a_probe, b_status, b_ack, b_echo];
    let mut outcomes = Vec::new();
    let callable = vec![
        sess.act_ports["micro_ping"],
        sess.act_ports["arm_gate"],
        sess.act_ports["commit_job"],
    ];
    if expose_witness {
        vis.push(b_out);
        outcomes.push(b_out);
    }

    let jid = sess.space.register_junction(
        "J_AB",
        j_caller,
        vec![unit_a, unit_b],
        vis,
        vec![b_status],
        vec![a_probe],
        outcomes,
        vec![ContactCoupling {
            trigger_cell: a_probe,
            trigger_match: Some(Value::Text("MICRO_PING_PULSE".into())),
            responder_act: Some(sess.act_ports["echo_responder"]),
            forward_to_cell: None,
        }],
        Vec::new(),
        callable,
        trace_window_ms,
        transport_delay_ms,
    )?;

    sess.junctions.insert("J_AB".into(), jid);
    Ok((sess, jid))
}

fn mount_two_day_shared_env(
    include_slot_stepper: bool,
    initial_phase_ticks: usize,
    initial_polarity: i64,
) -> Result<(SpaceSession, lo_core::JunctionId), LoError> {
    let mut sess = SpaceSession::new("two_day_shared");
    sess.mount_unit_str(TD_01_PULSE, Some("01_pulse_source.lo".into()))
        .map_err(LoError::DeviceError)?;
    sess.mount_unit_str(TD_02_SHARED, Some("02_shared_organ.lo".into()))
        .map_err(LoError::DeviceError)?;
    sess.mount_unit_str(TD_03_DAY1, Some("03_day1_worker.lo".into()))
        .map_err(LoError::DeviceError)?;

    let owner_b = sess.callers["owner_b"];
    let unit_b = sess.units["SharedOrgan"];
    let pol_cid = sess.space.units[&unit_b]
        .owned_cells
        .iter()
        .copied()
        .find(|c| sess.space.cells[c].name == "b_polarity")
        .unwrap();
    sess.space.owner_write_unit_cell(
        owner_b,
        sess.fiber,
        unit_b,
        pol_cid,
        Value::ExactInt(initial_polarity),
    )?;

    let j_caller = sess
        .ensure_caller(
            "ctor_J_SHARED",
            Rights::OBSERVE | Rights::CONSTRUCT | Rights::INJECT,
        )
        .map_err(LoError::DeviceError)?;

    let a_probe = sess.cells["a_probe_bus"];
    let a_slot = sess.cells["a_slot_bus"];
    let b_probe_in = sess.cells["b_probe_in"];
    let b_slot_in = sess.cells["b_slot_in"];
    let b_status = sess.cells["b_public_status"];
    let b_d1 = sess.cells["b_day1_witness"];
    let b_d2 = sess.cells["b_day2_witness"];
    let b_th = sess.cells["b_thermal_witness"];
    let b_en = sess.cells["b_entropy_witness"];

    let vis = vec![
        sess.cells["a_actual_rate"],
        a_probe,
        a_slot,
        b_status,
        b_probe_in,
        b_slot_in,
        sess.cells["b_stage_ack"],
        sess.cells["b_echo_bus"],
        b_d1,
        b_d2,
        b_th,
        b_en,
    ];
    let mut callable = vec![
        sess.act_ports["micro_ping"],
        sess.act_ports["stage_mode"],
        sess.act_ports["commit_work"],
        sess.act_ports["direct_fast_commit"],
        sess.act_ports["thermal_commit"],
        sess.act_ports["entropy_commit"],
    ];
    if include_slot_stepper {
        callable.push(sess.act_ports["await_next_slot"]);
    }

    let jid = sess.space.register_junction(
        "J_SHARED",
        j_caller,
        vec![sess.units["PulseSource"], unit_b],
        vis,
        vec![b_status],
        vec![a_probe],
        vec![b_d1, b_d2, b_th, b_en],
        vec![
            ContactCoupling {
                trigger_cell: a_probe,
                trigger_match: Some(Value::Text("MICRO_PULSE".into())),
                responder_act: None,
                forward_to_cell: Some(b_probe_in),
            },
            ContactCoupling {
                trigger_cell: a_slot,
                trigger_match: Some(Value::Text("BUS_TICK".into())),
                responder_act: None,
                forward_to_cell: Some(b_slot_in),
            },
        ],
        Vec::new(),
        callable,
        25.0,
        5.0,
    )?;
    sess.junctions.insert("J_SHARED".into(), jid);

    let slot_act = sess.act_ports["await_next_slot"];
    for _ in 0..initial_phase_ticks {
        let _ = sess.space.invoke_act_port(
            sess.root_caller,
            sess.fiber,
            slot_act,
            Value::Text("INIT_TICK".into()),
        )?;
    }

    Ok((sess, jid))
}

/// Runs the `v0.3` Two-Day Facilitated-Variation, Parsimony Ladder, Astra Open-Loop Baseline,
/// Cold Mid-Flight Snapshot, 3 Honest Day-2 Regimes, and Live `replay / pin / follow` suite
/// parameterized by `seed`.
pub fn run_two_day_facilitated_variation_suite(
    seed: u64,
) -> Result<TwoDayFacilitatedVariationSummary, LoError> {
    let mut rng = SplitMix64::new(seed);
    let init_polarity = if rng.next_usize(2) == 0 { 1 } else { 0 };
    let init_ticks = rng.next_usize(3);

    // =========================================================================
    // A. Trouble-Driven Silence + Unshared L0 Parsimony (`<= 5` probes, `0` cells)
    // =========================================================================
    let (mut unshared_sess, unshared_jid) =
        mount_ab_and_form_junction(init_polarity == 0, true, 25.0, 6.0)?;
    let unshared_j_caller = unshared_sess.space.junctions[&unshared_jid].constructor_caller;
    let l0_ctor = DevelopmentalConstructor::new(true).with_target_intent("verified_gated_commit");
    let mut quiet_budget = SynthesisBudget::new(16, 4);
    let quiet_rep = grow_developmental_circuit(
        &mut unshared_sess.space,
        unshared_j_caller,
        unshared_sess.fiber,
        unshared_jid,
        &l0_ctor,
        &mut quiet_budget,
    )?;
    let untroubled_zero_probes_verified =
        quiet_rep.total_physical_actuations == 0 && quiet_rep.published_act_ports.is_empty();

    // Cause 1 natural frustration episode -> unshared organ selects L0 (`0` cells, `<= 5` physical actuations)
    let _ = unshared_sess.space.invoke_by_effect_intent(
        unshared_sess.root_caller,
        unshared_sess.fiber,
        "verified_gated_commit",
        Value::Text("UNSHARED_TRY_0".into()),
    )?;
    let mut l0_budget = SynthesisBudget::new(16, 4);
    let l0_rep = grow_developmental_circuit(
        &mut unshared_sess.space,
        unshared_j_caller,
        unshared_sess.fiber,
        unshared_jid,
        &l0_ctor,
        &mut l0_budget,
    )?;
    let unshared_selected_parsimony_l0 =
        l0_rep.parsimony_level == Some(0) && l0_rep.allocated_cells.is_empty();
    let unshared_l0_probes_used = l0_rep.total_physical_actuations;

    // =========================================================================
    // B. Open-Loop Public-Receipt Adapter Baseline (Unprotected vs Kernel Transactional Promise Gate)
    // =========================================================================
    // (B1) With Kernel Transactional Promise Gate active: Owner B suffers 0 clobbers, while the
    //      blind open-loop caller trips live PromiseFaults on every BUSY window!
    let open_loop_live_promise_faults_with_gate = {
        let (mut gated_sess, _) = mount_two_day_shared_env(true, init_ticks, init_polarity)?;
        let stage_act = gated_sess.act_ports["stage_mode"];
        let commit_act = gated_sess.act_ports["commit_work"];
        let slot_act = gated_sess.act_ports["await_next_slot"];
        let clobber_cid = gated_sess.cells["b_clobber_count"];
        let mut guessed_arg: i64 = 1;

        for req in 0..9 {
            let _ = gated_sess.space.invoke_act_port(
                gated_sess.root_caller,
                gated_sess.fiber,
                stage_act,
                Value::ExactInt(guessed_arg),
            )?;
            let r = gated_sess.space.invoke_act_port(
                gated_sess.root_caller,
                gated_sess.fiber,
                commit_act,
                Value::Text(format!("OPEN_GATED_{req}")),
            )?;
            if !r.is_verified() {
                guessed_arg = 1 - guessed_arg;
                let _ = gated_sess.space.invoke_act_port(
                    gated_sess.root_caller,
                    gated_sess.fiber,
                    stage_act,
                    Value::ExactInt(guessed_arg),
                )?;
                let _ = gated_sess.space.invoke_act_port(
                    gated_sess.root_caller,
                    gated_sess.fiber,
                    commit_act,
                    Value::Text(format!("OPEN_GATED_RETRY_{req}")),
                )?;
            }
            let _ = gated_sess.space.invoke_act_port(
                gated_sess.root_caller,
                gated_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
        debug_assert_eq!(
            gated_sess
                .space
                .read_cell(gated_sess.root_caller, gated_sess.fiber, clobber_cid)?,
            Value::ExactInt(0)
        );
        gated_sess.space.meter.live_promise_faults
    };

    // (B2) Without a pinned Promise gate (raw unprotected shared bus): blind open-loop clobbers Owner B!
    let astra_open_loop_clobbers_on_shared = {
        let (mut astra_sess, _) = mount_two_day_shared_env(true, init_ticks, init_polarity)?;
        for p in astra_sess.space.promises.values_mut() {
            p.pinned = false;
        }
        let stage_act = astra_sess.act_ports["stage_mode"];
        let commit_act = astra_sess.act_ports["commit_work"];
        let slot_act = astra_sess.act_ports["await_next_slot"];
        let clobber_cid = astra_sess.cells["b_clobber_count"];
        let mut guessed_arg: i64 = 1;

        for req in 0..9 {
            let _ = astra_sess.space.invoke_act_port(
                astra_sess.root_caller,
                astra_sess.fiber,
                stage_act,
                Value::ExactInt(guessed_arg),
            )?;
            let r = astra_sess.space.invoke_act_port(
                astra_sess.root_caller,
                astra_sess.fiber,
                commit_act,
                Value::Text(format!("ASTRA_{req}")),
            )?;
            if !r.is_verified() {
                guessed_arg = 1 - guessed_arg;
                let _ = astra_sess.space.invoke_act_port(
                    astra_sess.root_caller,
                    astra_sess.fiber,
                    stage_act,
                    Value::ExactInt(guessed_arg),
                )?;
                let _ = astra_sess.space.invoke_act_port(
                    astra_sess.root_caller,
                    astra_sess.fiber,
                    commit_act,
                    Value::Text(format!("ASTRA_RETRY_{req}")),
                )?;
            }
            let _ = astra_sess.space.invoke_act_port(
                astra_sess.root_caller,
                astra_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
        astra_sess
            .space
            .read_cell(astra_sess.root_caller, astra_sess.fiber, clobber_cid)?
            .as_exact_int()
            .unwrap_or(0)
    };

    // =========================================================================
    // C. Day 1 LifeOperator Shared Growth (L2) + Mid-Flight Chandy-Lamport Cold Snapshot
    // =========================================================================
    let (mut day1_sess, jid) = mount_two_day_shared_env(true, init_ticks, init_polarity)?;
    let owner_c = day1_sess.callers["owner_c"];
    let slot_act = day1_sess.act_ports["await_next_slot"];
    let clobber_cid = day1_sess.cells["b_clobber_count"];

    // Advance until Day1Worker hits a natural frustration (e.g. COLD window drop) without clobbering BUSY:
    // Note: even if first blind attempt before growth hits COLD or BUSY, let's ensure Day1Worker starts on a free COLD window
    // so live Space begins with 0 clobbers before growth!
    let unit_b = day1_sess.units["SharedOrgan"];
    let res_priv_cid = day1_sess.space.units[&unit_b]
        .owned_cells
        .iter()
        .copied()
        .find(|c| day1_sess.space.cells[c].name == "b_owner_reserved")
        .unwrap();
    let mode_priv_cid = day1_sess.space.units[&unit_b]
        .owned_cells
        .iter()
        .copied()
        .find(|c| day1_sess.space.cells[c].name == "b_stage_mode")
        .unwrap();
    let pol_priv_cid = day1_sess.space.units[&unit_b]
        .owned_cells
        .iter()
        .copied()
        .find(|c| day1_sess.space.cells[c].name == "b_polarity")
        .unwrap();

    while day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
        .current()
        .unwrap()
        .value
        == Value::ExactInt(1)
        || day1_sess.space.fibers[&day1_sess.fiber].traces[&mode_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(init_polarity)
    {
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("ALIGN_COLD".into()),
        )?;
    }

    // 1 natural frustration episode on COLD window (`"DROPPED"`, `b_clobber_count == 0`)
    let first_miss = day1_sess.space.invoke_by_effect_intent(
        owner_c,
        day1_sess.fiber,
        "safe_shared_commit",
        Value::Text("DAY1_FRUSTRATION".into()),
    )?;
    debug_assert!(!first_miss.is_verified());

    let j_caller = day1_sess.space.junctions[&jid].constructor_caller;
    let day1_ctor = DevelopmentalConstructor::new(true).with_target_intent("safe_shared_commit");
    let mut d1_budget = SynthesisBudget::new(32, 4);
    let d1_rep = grow_developmental_circuit(
        &mut day1_sess.space,
        j_caller,
        day1_sess.fiber,
        jid,
        &day1_ctor,
        &mut d1_budget,
    )?;
    debug_assert_eq!(d1_rep.parsimony_level, Some(2));
    let grown_day1_act = d1_rep.published_act_ports[0];

    let faults_before_steady = day1_sess.space.meter.live_promise_faults;
    // Randomized 18-window Day-1 workload driven by `seed`
    let mut d1_free_total = 0usize;
    let mut d1_free_ok = 0usize;
    for step in 0..18 {
        let is_busy_now = day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(1);
        let rec = day1_sess.space.invoke_by_effect_intent(
            owner_c,
            day1_sess.fiber,
            "day1_worker_completed",
            Value::Text(format!("D1_JOB_{step}")),
        )?;
        if is_busy_now {
            debug_assert!(matches!(rec, ActReceipt::Hesitated { .. }));
        } else {
            d1_free_total += 1;
            if rec.is_verified() {
                d1_free_ok += 1;
            }
        }
        let hops = 1 + rng.next_usize(2);
        for _ in 0..hops {
            let _ = day1_sess.space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
    }
    let day1_free_window_yield = (d1_free_ok as f64) / (d1_free_total.max(1) as f64);
    let lifeop_l2_steady_promise_faults =
        day1_sess.space.meter.live_promise_faults - faults_before_steady;

    // Mid-Flight Chandy-Lamport Consistent-Cut Cold Snapshot (`pending_messages.len() >= 1`!)
    // Verify LITERAL JSON snapshot equality + exact minted GovernanceGate ticket continuity!
    let a_slot_cid = day1_sess.cells["a_slot_bus"];
    let pulse_uid = day1_sess.units["PulseSource"];
    let t_emit = day1_sess.space.fibers[&day1_sess.fiber].clock_ms;
    day1_sess.space.schedule_delayed_signal(
        day1_sess.fiber,
        pulse_uid,
        a_slot_cid,
        Value::Text("BUS_TICK".into()),
        8.0,
        None,
        Some(jid),
    )?;
    day1_sess
        .space
        .advance_until(day1_sess.fiber, t_emit + 3.0)?;
    let mid_flight_snapshot_in_flight_msgs = day1_sess.space.fibers[&day1_sess.fiber]
        .pending_messages
        .len();
    let cold_json = day1_sess.space.save_snapshot_json()?;

    // Advance reference uninterrupted Space AND perform 1 post-settle action to mint a ticket
    day1_sess
        .space
        .advance_until(day1_sess.fiber, t_emit + 20.0)?;
    day1_sess.space.drain_pending_messages(day1_sess.fiber)?;
    let ref_post_rec = day1_sess.space.invoke_by_effect_intent(
        owner_c,
        day1_sess.fiber,
        "day1_worker_completed",
        Value::Text("POST_SNAP_CONTINUITY".into()),
    )?;
    let ref_settled_json = day1_sess.space.save_snapshot_json()?;

    // Reconstruct Day-2 Space from cold JSON string (simulating overnight process shutdown & reboot)
    let restored_space = Space::load_snapshot_json(&cold_json)?;
    day1_sess.space = restored_space;
    day1_sess.rebuild_indices_from_space();
    day1_sess
        .space
        .advance_until(day1_sess.fiber, t_emit + 20.0)?;
    day1_sess.space.drain_pending_messages(day1_sess.fiber)?;
    let restored_post_rec = day1_sess.space.invoke_by_effect_intent(
        owner_c,
        day1_sess.fiber,
        "day1_worker_completed",
        Value::Text("POST_SNAP_CONTINUITY".into()),
    )?;
    let restored_settled_json = day1_sess.space.save_snapshot_json()?;

    // Verify literal JSON + GovernanceGate ticket identity between uninterrupted and cold-restored runs!
    let mid_flight_cold_restore_bit_exact = mid_flight_snapshot_in_flight_msgs >= 1
        && ref_post_rec == restored_post_rec
        && ref_settled_json == restored_settled_json
        && day1_sess
            .space
            .check_pinned_promises_ok(day1_sess.fiber)
            .is_ok();

    // =========================================================================
    // D. Day 2: Four Honest Epistemic Regimes — All via Unified `DevelopmentalConstructor`
    // =========================================================================
    day1_sess
        .mount_unit_str(TD_04_DAY2, Some("04_day2_router.lo".into()))
        .map_err(LoError::DeviceError)?;
    day1_sess
        .mount_unit_str(TD_05_ORTH, Some("05_day2_orthogonal.lo".into()))
        .map_err(LoError::DeviceError)?;
    day1_sess
        .mount_unit_str(TD_06_ENTROPY, Some("06_day2_uncorrelated.lo".into()))
        .map_err(LoError::DeviceError)?;
    let owner_d = day1_sess.callers["owner_d"];
    let owner_e = day1_sess.callers["owner_e"];
    // Unified physical actuation ceiling (charges EVERY exploratory trial AND every inherited `micro_ping`!)
    let day2_tight_probe_budget = 16usize;

    // 1. Regime A (0-Order Direct Reuse of Day-1 safe-window organ, `0` new exploratory trials)
    let probes_before_a = day1_sess.space.meter.shadow_probes;
    let mut reg_a_free = 0usize;
    let mut reg_a_ok = 0usize;
    for i in 0..9 {
        let busy = day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(1);
        let r = day1_sess.space.invoke_by_effect_intent(
            owner_d,
            day1_sess.fiber,
            "safe_shared_commit",
            Value::Text(format!("REG_A_{i}")),
        )?;
        if !busy {
            reg_a_free += 1;
            if r.is_verified() {
                reg_a_ok += 1;
            }
        }
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }
    let regime_a_direct_reuse_probes =
        (day1_sess.space.meter.shadow_probes - probes_before_a) as usize;
    let regime_a_direct_reuse_yield = (reg_a_ok as f64) / (reg_a_free.max(1) as f64);

    // 2. Regime B Baselines under identical unified physical actuation budget (`max_probes = 16`):
    //    (2a) Cold-Start from scratch (`0` Day-1 organs, identical `DevelopmentalConstructor`):
    let regime_b_cold_start_succeeded_within_budget = {
        let (mut cold_s, cold_jid) = mount_two_day_shared_env(true, init_ticks, init_polarity)?;
        let cold_jc = cold_s.space.junctions[&cold_jid].constructor_caller;
        let cold_ctor =
            DevelopmentalConstructor::new(false).with_target_intent("opportunistic_direct_commit");
        let mut b_cold = SynthesisBudget::new(day2_tight_probe_budget, 4);
        grow_developmental_circuit(
            &mut cold_s.space,
            cold_jc,
            cold_s.fiber,
            cold_jid,
            &cold_ctor,
            &mut b_cold,
        )
        .is_ok()
    };
    let regime_b_cold_start_actuations_required = {
        let (mut cold_s, cold_jid) = mount_two_day_shared_env(true, init_ticks, init_polarity)?;
        let cold_jc = cold_s.space.junctions[&cold_jid].constructor_caller;
        let cold_ctor =
            DevelopmentalConstructor::new(false).with_target_intent("opportunistic_direct_commit");
        let mut b_unconstrained = SynthesisBudget::new(64, 4);
        grow_developmental_circuit(
            &mut cold_s.space,
            cold_jc,
            cold_s.fiber,
            cold_jid,
            &cold_ctor,
            &mut b_unconstrained,
        )?
        .total_physical_actuations
    };

    //    (2b) Fair 1-Bit Boolean / Flat Day-1 I/O Cache Baseline:
    let regime_b_one_bit_cache_false_commit_rate = {
        let snap_b = day1_sess.space.checkpoint();
        let obs_d1 = d1_rep.published_observe_ports[0];
        let fast_base = day1_sess.act_ports["direct_fast_commit"];
        let mut attempts_when_1bit_true = 0usize;
        let mut false_cold_misses = 0usize;
        for _ in 0..9 {
            let bit = day1_sess
                .space
                .eval_observe_port(j_caller, day1_sess.fiber, obs_d1)?;
            if bit == Value::ExactInt(1) {
                attempts_when_1bit_true += 1;
                let r = day1_sess.space.invoke_act_port(
                    owner_d,
                    day1_sess.fiber,
                    fast_base,
                    Value::Text("ONE_BIT_TRY".into()),
                )?;
                if !r.is_verified() {
                    false_cold_misses += 1;
                }
            }
            let _ = day1_sess.space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
        day1_sess.space.restore_checkpoint(snap_b);
        (false_cold_misses as f64) / (attempts_when_1bit_true.max(1) as f64)
    };

    //    (2c) Unified `DevelopmentalConstructor` selects `L1b_spatial_tap` within `<= 16` total physical actuations!
    let dev_ctor_b =
        DevelopmentalConstructor::new(false).with_target_intent("opportunistic_direct_commit");
    let mut budget_exapt_b = SynthesisBudget::new(day2_tight_probe_budget, 4);
    let rep_exapt_b = grow_developmental_circuit(
        &mut day1_sess.space,
        j_caller,
        day1_sess.fiber,
        jid,
        &dev_ctor_b,
        &mut budget_exapt_b,
    )?;
    debug_assert_eq!(
        rep_exapt_b.developmental_stage.as_deref(),
        Some("L1b_spatial_tap")
    );
    let regime_b_exploratory_trials = rep_exapt_b.exploratory_trials;
    let regime_b_inherited_sensor_actuations = rep_exapt_b.inherited_sensor_actuations;
    let regime_b_tap_exaptation_probes_used = rep_exapt_b.total_physical_actuations;

    let mut primed_windows = 0usize;
    let mut primed_hits = 0usize;
    let mut false_commits = 0usize;
    let mut d1_still_free = 0usize;
    let mut d1_still_ok = 0usize;
    for i in 0..12 {
        let is_busy = day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(1);
        let is_primed = !is_busy
            && day1_sess.space.fibers[&day1_sess.fiber].traces[&mode_priv_cid]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(init_polarity);

        let r_fast = day1_sess.space.invoke_by_effect_intent(
            owner_d,
            day1_sess.fiber,
            "day2_fast_routed",
            Value::Text(format!("D2_FAST_{i}")),
        )?;
        if is_primed {
            primed_windows += 1;
            if r_fast.is_verified() {
                primed_hits += 1;
            }
        } else if !matches!(r_fast, ActReceipt::Hesitated { .. }) {
            false_commits += 1;
        }

        // Verify Day-1 worker remains 100% unbroken on the exact same shared organ!
        let r_d1 = day1_sess.space.invoke_by_effect_intent(
            owner_c,
            day1_sess.fiber,
            "day1_worker_completed",
            Value::Text(format!("D1_COEXIST_{i}")),
        )?;
        if !is_busy {
            d1_still_free += 1;
            if r_d1.is_verified() {
                d1_still_ok += 1;
            }
        }

        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }
    let regime_b_tap_exaptation_primed_precision = if false_commits == 0 && primed_windows > 0 {
        (primed_hits as f64) / (primed_windows as f64)
    } else {
        0.0
    };
    let regime_b_day1_worker_unbroken_yield = (d1_still_ok as f64) / (d1_still_free.max(1) as f64);

    //    (2d) Late-Mounted Independent Guest Program (`07_independent_follower.lo`):
    //         Knows ONLY `"opportunistic_direct_commit"` -> verified `0, 0, 1` across `BUSY, COLD, PRIMED`!
    let late_mounted_independent_follower_verified = {
        let mut guest_sess_space = day1_sess.space.clone_via_snapshot();
        let mut guest_sess = SpaceSession::new("guest_follower_check");
        guest_sess.space = guest_sess_space;
        guest_sess.fiber = day1_sess.fiber;
        guest_sess.root_caller = day1_sess.root_caller;
        guest_sess.rebuild_indices_from_space();
        guest_sess
            .mount_unit_str(TD_07_FOLLOWER, Some("07_independent_follower.lo".into()))
            .map_err(LoError::DeviceError)?;
        guest_sess_space = guest_sess.space;
        let guest_caller = guest_sess.callers["guest_reader"];
        let orders_cid = guest_sess.cells["reader_orders_completed"];
        let mut busy_unchanged = true;
        let mut cold_unchanged = true;
        let mut primed_incremented = 0usize;
        for step in 0..6 {
            let before = guest_sess_space
                .read_cell(guest_sess.root_caller, guest_sess.fiber, orders_cid)?
                .as_exact_int()
                .unwrap_or(0);
            let is_busy = guest_sess_space.fibers[&guest_sess.fiber].traces[&res_priv_cid]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(1);
            let is_primed = !is_busy
                && guest_sess_space.fibers[&guest_sess.fiber].traces[&mode_priv_cid]
                    .current()
                    .unwrap()
                    .value
                    == Value::ExactInt(init_polarity);
            let r = guest_sess_space.invoke_by_effect_intent(
                guest_caller,
                guest_sess.fiber,
                "guest_reader_order_done",
                Value::Text(format!("GUEST_{step}")),
            )?;
            let after = guest_sess_space
                .read_cell(guest_sess.root_caller, guest_sess.fiber, orders_cid)?
                .as_exact_int()
                .unwrap_or(0);
            if is_busy {
                busy_unchanged &= !r.is_verified() && after == before;
            } else if is_primed {
                if r.is_verified() && after == before + 1 {
                    primed_incremented += 1;
                }
            } else {
                cold_unchanged &= !r.is_verified() && after == before;
            }
            let _ = guest_sess_space.invoke_act_port(
                guest_sess.root_caller,
                guest_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
        busy_unchanged && cold_unchanged && primed_incremented == 2
    };

    // 3. Regime C (Hierarchical Temporal Composition: 0-memory spatial tap rejects `thermal_grade_commit`,
    //    while unified `DevelopmentalConstructor` climbs to `L1c_temporal_edge_toggle` behind `safe_window_sense`!)
    let spatial_only_c = TapExaptationConstructor::new("thermal_grade_commit");
    let mut budget_spatial_c = SynthesisBudget::new(24, 4);
    let regime_c_spatial_only_rejected = matches!(
        grow_tap_exaptation_circuit(
            &mut day1_sess.space,
            j_caller,
            day1_sess.fiber,
            jid,
            &spatial_only_c,
            &mut budget_spatial_c,
        ),
        Err(LoError::CalibrationFailed(_))
    );

    let dev_ctor_c =
        DevelopmentalConstructor::new(false).with_target_intent("thermal_grade_commit");
    let mut budget_temporal_c = SynthesisBudget::new(36, 4);
    let rep_temporal_c = grow_developmental_circuit(
        &mut day1_sess.space,
        j_caller,
        day1_sess.fiber,
        jid,
        &dev_ctor_c,
        &mut budget_temporal_c,
    )?;
    debug_assert_eq!(
        rep_temporal_c.developmental_stage.as_deref(),
        Some("L1c_temporal_edge_toggle")
    );
    let regime_c_temporal_edge_toggle_actuations = rep_temporal_c.total_physical_actuations;

    let therm_priv_cid = day1_sess.space.units[&unit_b]
        .owned_cells
        .iter()
        .copied()
        .find(|c| day1_sess.space.cells[c].name == "b_thermal_grade")
        .unwrap();
    let mut cool_windows = 0usize;
    let mut cool_hits = 0usize;
    let mut hot_or_busy_false_commits = 0usize;
    for i in 0..18 {
        let is_busy = day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(1);
        let is_cool = !is_busy
            && day1_sess.space.fibers[&day1_sess.fiber].traces[&therm_priv_cid]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(0);
        let rc = day1_sess.space.invoke_by_effect_intent(
            owner_e,
            day1_sess.fiber,
            "day2_thermal_routed",
            Value::Text(format!("D2_THERM_{i}")),
        )?;
        if is_cool {
            cool_windows += 1;
            if rc.is_verified() {
                cool_hits += 1;
            }
        } else if !matches!(rc, ActReceipt::Hesitated { .. }) {
            hot_or_busy_false_commits += 1;
        }
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }
    let regime_c_temporal_edge_toggle_cool_precision =
        if hot_or_busy_false_commits == 0 && cool_windows > 0 {
            (cool_hits as f64) / (cool_windows as f64)
        } else {
            0.0
        };

    // 4. Regime D (Sensor-Edge Grammar Refusal vs. Slot-Clocked Public Observability):
    //    (4a) Built-in `DevelopmentalConstructor` (`L1a/L1b/L1c` clocked on `safe_window_sense` edges)
    //         honestly refuses to fabricate a broken shortcut (`Err(CalibrationFailed)`).
    let dev_ctor_d =
        DevelopmentalConstructor::new(false).with_target_intent("uncorrelated_entropy_commit");
    let mut budget_d = SynthesisBudget::new(36, 4);
    let res_d = grow_developmental_circuit(
        &mut day1_sess.space,
        j_caller,
        day1_sess.fiber,
        jid,
        &dev_ctor_d,
        &mut budget_d,
    );
    let regime_d_uncorrelated_honest_zero_shortcut =
        matches!(res_d, Err(LoError::CalibrationFailed(_)));

    //    (4b) Public-Only 1-Bit Slot-Clocked Proof (Open Constructor Challenge #1 Target):
    //         Using ONLY public `safe_window_sense`, public `await_next_slot` (`b_slot_in`) tick parity,
    //         and 1 shadow witness sample on `b_entropy_witness` (`0` private cell reads!), a 1-bit
    //         slot-clocked predictor hits 100% of aligned free windows with 0 misses and 0 clobbers.
    let regime_d_slot_clocked_public_observer_yield = {
        let mut slot_space = day1_sess.space.clone_via_snapshot();
        let obs_d1 = d1_rep.published_observe_ports[0];
        let entropy_act = day1_sess.act_ports["entropy_commit"];
        let entropy_wit_cid = day1_sess.cells["b_entropy_witness"];
        let entropy_priv_cid = slot_space.units[&unit_b]
            .owned_cells
            .iter()
            .copied()
            .find(|c| slot_space.cells[c].name == "b_entropy_bit")
            .unwrap();

        let mut slot_parity: usize = 0;
        // Align onto a publicly observable FREE window (`safe_window_sense == 1`) before 1-shot calibration
        while slot_space.eval_observe_port(j_caller, day1_sess.fiber, obs_d1)? != Value::ExactInt(1)
        {
            let _ = slot_space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
            slot_parity ^= 1;
        }
        let cal_snap = slot_space.checkpoint();
        let _ = slot_space.invoke_act_port(
            j_caller,
            day1_sess.fiber,
            entropy_act,
            Value::Text("CALIB_PARITY".into()),
        )?;
        let cal_wit =
            slot_space.read_cell(day1_sess.root_caller, day1_sess.fiber, entropy_wit_cid)?;
        slot_space.restore_checkpoint(cal_snap);
        let aligned_parity = if cal_wit == Value::Text("ENTROPY_ALIGNED".into()) {
            slot_parity
        } else {
            slot_parity ^ 1
        };

        let mut true_aligned_free = 0usize;
        let mut predicted_hits = 0usize;
        let mut false_attempts = 0usize;
        for s in 0..18 {
            let free_bit = slot_space.eval_observe_port(j_caller, day1_sess.fiber, obs_d1)?;
            let is_free = free_bit == Value::ExactInt(1);
            let true_ent = slot_space.fibers[&day1_sess.fiber].traces[&entropy_priv_cid]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(1);
            if is_free && true_ent {
                true_aligned_free += 1;
            }
            if is_free && slot_parity == aligned_parity {
                let rec = slot_space.invoke_act_port(
                    day1_sess.root_caller,
                    day1_sess.fiber,
                    entropy_act,
                    Value::Text(format!("SLOT_CLOCKED_{s}")),
                )?;
                if rec.is_verified() {
                    predicted_hits += 1;
                } else {
                    false_attempts += 1;
                }
            }
            let _ = slot_space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
            slot_parity ^= 1;
        }
        let zero_clobbers =
            slot_space.read_cell(day1_sess.root_caller, day1_sess.fiber, clobber_cid)?
                == Value::ExactInt(0);
        if false_attempts == 0 && zero_clobbers && true_aligned_free > 0 {
            (predicted_hits as f64) / (true_aligned_free as f64)
        } else {
            0.0
        }
    };

    // =========================================================================
    // E. Static `.lo` Freeze Round-Trip (Including `active_probe` + `tap_exapt` + `edge_toggle`!)
    //    + Hermetic `ReplayTape` + Live In-Vocabulary & Out-of-Vocabulary Drift Governance
    // =========================================================================
    let grown_uid = day1_sess.space.junctions[&jid].grown_unit.unwrap();
    let frozen_day2_lo = day1_sess
        .space
        .export_unit_as_lo(grown_uid, Some(day1_sess.fiber))?;

    // Verify `lifeop freeze` static `.lo` re-mount in a brand-new Space with ZERO constructors!
    let frozen_lo_static_remount_verified = {
        let (mut static_s, _) = mount_two_day_shared_env(true, 0, init_polarity)?;
        static_s
            .mount_unit_str(&frozen_day2_lo, Some("frozen_j_shared.lo".into()))
            .map_err(LoError::DeviceError)?;
        let mut static_ok = 0usize;
        let mut static_free = 0usize;
        for k in 0..6 {
            let busy = static_s.space.fibers[&static_s.fiber].traces
                [&static_s.space.units[&static_s.units["SharedOrgan"]].owned_cells[1]]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(1);
            let r = static_s.space.invoke_by_effect_intent(
                static_s.callers["owner_c"],
                static_s.fiber,
                "day1_worker_completed",
                Value::Text(format!("FROZEN_{k}")),
            )?;
            if !busy {
                static_free += 1;
                if r.is_verified() {
                    static_ok += 1;
                }
            }
            let _ = static_s.space.invoke_act_port(
                static_s.root_caller,
                static_s.fiber,
                static_s.act_ports["await_next_slot"],
                Value::Text("TICK".into()),
            )?;
        }
        static_free > 0
            && static_ok == static_free
            && frozen_day2_lo.contains("tap_exapt(")
            && frozen_day2_lo.contains("edge_toggle(")
    };

    // Record a hermetic `ReplayTape` before live polarity flip and verify deterministic replay!
    let replay_init = day1_sess.space.checkpoint();
    let mut replay_steps = Vec::new();
    let follow_bind = BindingPolicy::Follow {
        required_intent: "safe_shared_commit".into(),
    };
    let pin_bind = BindingPolicy::Pin {
        target_port: grown_day1_act,
        pinned_revision: 1,
        verify_witness: true,
    };
    for idx in 0..3 {
        let arg = Value::Text(format!("TAPE_{idx}"));
        let rec = day1_sess.space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &follow_bind,
            arg.clone(),
        )?;
        replay_steps.push(RecordedStep::InvokeBound {
            caller: owner_c,
            fiber: day1_sess.fiber,
            binding: follow_bind.clone(),
            arg,
            expected_receipt: rec,
        });
        let s_rec = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
        replay_steps.push(RecordedStep::InvokeAct {
            caller: day1_sess.root_caller,
            fiber: day1_sess.fiber,
            act_port: slot_act,
            arg: Value::Text("TICK".into()),
            expected_receipt: s_rec,
        });
    }
    let tape = ReplayTape {
        label: "two_day_hermetic_tape".into(),
        initial_snapshot: replay_init,
        steps: replay_steps,
    };
    let replay_tape_verified = Space::verify_replay_tape(&tape).is_ok();

    // (E1) Adversarial In-Vocabulary Semantic Swap (`BUSY_ECHO <-> COLD_ECHO` inside existing rev=1 vocabulary!)
    //      Run on an isolated checkpoint fork of `day1_sess.space` so we also test out-of-vocab polarity flip cleanly!
    let (in_vocab_swap_pin_invalidated_zero_clobber, in_vocab_swap_follow_healed_yield) = {
        let mut swap_space = day1_sess.space.clone_via_snapshot();
        let owner_b = day1_sess.callers["owner_b"];
        let vocab_swap_cid = swap_space.units[&unit_b]
            .owned_cells
            .iter()
            .copied()
            .find(|c| swap_space.cells[c].name == "b_vocab_swap")
            .unwrap();
        swap_space.owner_write_unit_cell(
            owner_b,
            day1_sess.fiber,
            unit_b,
            vocab_swap_cid,
            Value::ExactInt(1),
        )?;

        // Align onto a BUSY slot (`b_owner_reserved == 1`) where `b_vocab_swap = 1` emits rev=1's safe COLD echo!
        while swap_space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            != Value::ExactInt(1)
        {
            let _ = swap_space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("ALIGN_BUSY".into()),
            )?;
        }

        let faults_before = swap_space.meter.live_promise_faults;
        let pin_swap_rec = swap_space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &pin_bind,
            Value::Text("PIN_IN_VOCAB_BUSY".into()),
        )?;
        let follow_swap_rec = swap_space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &follow_bind,
            Value::Text("FOLLOW_IN_VOCAB_BUSY".into()),
        )?;
        let clobbers_after_trap = swap_space
            .read_cell(day1_sess.root_caller, day1_sess.fiber, clobber_cid)?
            .as_exact_int()
            .unwrap_or(-1);
        let pin_trapped_zero_clobber = pin_swap_rec.is_assumption_invalidated()
            && follow_swap_rec.is_promise_fault()
            && clobbers_after_trap == 0
            && swap_space.meter.live_promise_faults == faults_before + 2;

        // Now unified `DevelopmentalConstructor` heals to rev=2 under the swapped vocabulary!
        let mut swap_heal_budget = SynthesisBudget::new(32, 4);
        let _ = grow_developmental_circuit(
            &mut swap_space,
            j_caller,
            day1_sess.fiber,
            jid,
            &day1_ctor,
            &mut swap_heal_budget,
        )?;

        let mut swap_free = 0usize;
        let mut swap_ok = 0usize;
        for i in 0..9 {
            let busy = swap_space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
                .current()
                .unwrap()
                .value
                == Value::ExactInt(1);
            let f_rec = swap_space.invoke_with_binding(
                owner_c,
                day1_sess.fiber,
                &follow_bind,
                Value::Text(format!("FOLLOW_SWAPPED_{i}")),
            )?;
            if !busy {
                swap_free += 1;
                if f_rec.is_verified() {
                    swap_ok += 1;
                }
            }
            let _ = swap_space.invoke_act_port(
                day1_sess.root_caller,
                day1_sess.fiber,
                slot_act,
                Value::Text("TICK".into()),
            )?;
        }
        let final_clobbers = swap_space
            .read_cell(day1_sess.root_caller, day1_sess.fiber, clobber_cid)?
            .as_exact_int()
            .unwrap_or(-1);
        let healed_yield = if final_clobbers == 0 {
            (swap_ok as f64) / (swap_free.max(1) as f64)
        } else {
            0.0
        };
        (pin_trapped_zero_clobber, healed_yield)
    };

    // (E2) Live Out-of-Vocabulary Partner Polarity Flip inside `day1_sess.space` (`init_polarity` -> `1 - init_polarity`)!
    let owner_b = day1_sess.callers["owner_b"];
    let flipped_pol = 1 - init_polarity;
    day1_sess.space.owner_write_unit_cell(
        owner_b,
        day1_sess.fiber,
        unit_b,
        pol_priv_cid,
        Value::ExactInt(flipped_pol),
    )?;

    let mut live_flip_pin_raised_assumption_invalidated = false;
    let mut live_flip_pin_silent_wrong_commits = 0usize;
    for _ in 0..3 {
        let p_rec = day1_sess.space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &pin_bind,
            Value::Text("PIN_POST_FLIP".into()),
        )?;
        if p_rec.is_verified() {
            live_flip_pin_silent_wrong_commits += 1;
        }
        if matches!(p_rec, ActReceipt::AssumptionInvalidated { .. }) {
            live_flip_pin_raised_assumption_invalidated = true;
        }
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }

    // `Follow` caller brakes on first non-busy encounter (`frustration_count > 0`), then re-calibrates `rev = 2`!
    for _ in 0..3 {
        let _ = day1_sess.space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &follow_bind,
            Value::Text("FOLLOW_DETECT_DRIFT".into()),
        )?;
        if day1_sess.space.junctions[&jid].frustration_count > 0 {
            break;
        }
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }

    let mut rev2_budget = SynthesisBudget::new(32, 4);
    let _ = grow_developmental_circuit(
        &mut day1_sess.space,
        j_caller,
        day1_sess.fiber,
        jid,
        &day1_ctor,
        &mut rev2_budget,
    )?;

    let mut rev2_free = 0usize;
    let mut rev2_ok = 0usize;
    for i in 0..9 {
        let busy = day1_sess.space.fibers[&day1_sess.fiber].traces[&res_priv_cid]
            .current()
            .unwrap()
            .value
            == Value::ExactInt(1);
        let f_rec = day1_sess.space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &follow_bind,
            Value::Text(format!("FOLLOW_REV2_{i}")),
        )?;
        if !busy {
            rev2_free += 1;
            if let ActReceipt::VerifiedEffect { revision_used, .. } = f_rec {
                if revision_used == 2 {
                    rev2_ok += 1;
                }
            }
        }
        // Also verify `Pin` STILL never commits silently after `rev = 2` exists!
        let p_rec2 = day1_sess.space.invoke_with_binding(
            owner_c,
            day1_sess.fiber,
            &pin_bind,
            Value::Text(format!("PIN_LOCKED_{i}")),
        )?;
        if p_rec2.is_verified() {
            live_flip_pin_silent_wrong_commits += 1;
        }
        let _ = day1_sess.space.invoke_act_port(
            day1_sess.root_caller,
            day1_sess.fiber,
            slot_act,
            Value::Text("TICK".into()),
        )?;
    }
    let live_flip_follow_recalibrated_rev2_yield = (rev2_ok as f64) / (rev2_free.max(1) as f64);

    let lifeop_l2_clobbers_on_shared = day1_sess
        .space
        .read_cell(day1_sess.root_caller, day1_sess.fiber, clobber_cid)?
        .as_exact_int()
        .unwrap_or(-1);

    let decompiled_grown_unit_lo = day1_sess
        .space
        .export_unit_as_lo(grown_uid, Some(day1_sess.fiber))?;

    Ok(TwoDayFacilitatedVariationSummary {
        seed,
        untroubled_zero_probes_verified,
        unshared_selected_parsimony_l0,
        unshared_l0_probes_used,
        astra_open_loop_clobbers_on_shared,
        open_loop_live_promise_faults_with_gate,
        lifeop_l2_clobbers_on_shared,
        lifeop_l2_steady_promise_faults,
        day1_free_window_yield,
        mid_flight_snapshot_in_flight_msgs,
        mid_flight_cold_restore_bit_exact,
        day2_tight_probe_budget,
        regime_a_direct_reuse_probes,
        regime_a_direct_reuse_yield,
        regime_b_cold_start_succeeded_within_budget,
        regime_b_cold_start_actuations_required,
        regime_b_one_bit_cache_false_commit_rate,
        regime_b_exploratory_trials,
        regime_b_inherited_sensor_actuations,
        regime_b_tap_exaptation_probes_used,
        regime_b_tap_exaptation_primed_precision,
        regime_b_day1_worker_unbroken_yield,
        late_mounted_independent_follower_verified,
        regime_c_spatial_only_rejected,
        regime_c_temporal_edge_toggle_actuations,
        regime_c_temporal_edge_toggle_cool_precision,
        regime_d_uncorrelated_honest_zero_shortcut,
        regime_d_slot_clocked_public_observer_yield,
        in_vocab_swap_pin_invalidated_zero_clobber,
        in_vocab_swap_follow_healed_yield,
        live_flip_pin_raised_assumption_invalidated,
        live_flip_pin_silent_wrong_commits,
        live_flip_follow_recalibrated_rev2_yield,
        replay_tape_verified,
        frozen_lo_static_remount_verified,
        decompiled_grown_unit_lo,
    })
}

pub fn run_flagship_emergence_suite(seed: u64) -> Result<FlagshipEmergenceSummary, LoError> {
    // =========================================================================
    // 1. Classic 6-Ruler Encounter (`01_unit_a.lo` + `02_unit_b.lo` -> `J_AB` -> `C` -> `D`)
    // =========================================================================
    let (mut sess, jid) = mount_ab_and_form_junction(false, true, 25.0, 6.0)?;
    let guest = sess
        .ensure_caller(
            "guest_probe",
            Rights::OBSERVE | Rights::INJECT | Rights::WISH,
        )
        .map_err(LoError::DeviceError)?;

    let mut pre_hits = 0usize;
    let b_status_cid = sess.cells["b_public_status"];
    let mut status_always_idle = true;
    for i in 0..12 {
        let st = sess
            .space
            .read_cell(sess.root_caller, sess.fiber, b_status_cid)?;
        if st != Value::Text("IDLE".into()) {
            status_always_idle = false;
        }
        let rec = sess.space.invoke_by_effect_intent(
            guest,
            sess.fiber,
            "verified_gated_commit",
            Value::Text(format!("BLIND_{i}")),
        )?;
        if rec.is_verified() {
            pre_hits += 1;
        }
    }
    let pre_growth_blind_yield = (pre_hits as f64) / 12.0;

    let j_caller = sess.space.junctions[&jid].constructor_caller;
    let mut budget = SynthesisBudget::new(32, 4);
    let (obs_rep, act_rep) =
        grow_junction_circuits(&mut sess.space, j_caller, sess.fiber, jid, &mut budget)?;
    let grown_formation_probes = budget.probes_used;
    let obs_id = obs_rep.published_observe_ports[0];
    let act_id = act_rep.published_act_ports[0];
    let grown_observe_port_name = sess.space.observe_ports[&obs_id].name.clone();
    let grown_act_port_name = sess.space.act_ports[&act_id].name.clone();

    let arm_act = sess.act_ports["arm_gate"];
    let mut sep_correct = 0usize;
    for trial in 0..10 {
        let want_armed = trial % 2 == 1;
        let arg = if want_armed {
            Value::ExactInt(1)
        } else {
            Value::ExactInt(0)
        };
        let _ = sess
            .space
            .invoke_act_port(j_caller, sess.fiber, arm_act, arg)?;
        let st = sess
            .space
            .read_cell(sess.root_caller, sess.fiber, b_status_cid)?;
        if st != Value::Text("IDLE".into()) {
            status_always_idle = false;
        }
        let sensed = sess.space.eval_observe_port(j_caller, sess.fiber, obs_id)?;
        let expected_sense = if want_armed {
            Value::ExactInt(1)
        } else {
            Value::ExactInt(0)
        };
        if values_agree(&sensed, &expected_sense, 1e-9) {
            sep_correct += 1;
        }
    }
    let _ = sess
        .space
        .invoke_act_port(j_caller, sess.fiber, arm_act, Value::ExactInt(0))?;
    let passive_status_constant_idle_separation = if status_always_idle { 0.0 } else { 1.0 };
    let active_probe_heldout_separation_acc = (sep_correct as f64) / 10.0;

    sess.mount_unit_str(PKG_03_CONSUMER_C, Some("03_consumer_c.lo".into()))
        .map_err(LoError::DeviceError)?;
    let owner_c = sess.callers["owner_c"];

    let ops_before_c = sess.space.meter.steady_eval_ops;
    let mut c_hits = 0usize;
    let c_trials = 16usize;
    for i in 0..c_trials {
        let rec = sess.space.invoke_by_effect_intent(
            owner_c,
            sess.fiber,
            "consumer_c_single_dispatch",
            Value::Text(format!("C_JOB_{i}")),
        )?;
        if rec.is_verified() {
            c_hits += 1;
        }
    }
    let ops_after_c = sess.space.meter.steady_eval_ops;
    let grown_steady_ops_per_commit = ((ops_after_c - ops_before_c) as f64) / (c_trials as f64);
    let late_mounted_consumer_c_yield = (c_hits as f64) / (c_trials as f64);

    sess.mount_unit_str(PKG_04_DOWNSTREAM_D, Some("04_downstream_d.lo".into()))
        .map_err(LoError::DeviceError)?;
    let owner_d = sess.callers["owner_d"];
    let mut d_hits = 0usize;
    for w in 0..6 {
        let rec = sess.space.invoke_by_effect_intent(
            owner_d,
            sess.fiber,
            "downstream_d_wave_complete",
            Value::Text(format!("D_WAVE_{w}")),
        )?;
        if rec.is_verified() {
            d_hits += 1;
        }
    }
    let second_order_downstream_d_yield = (d_hits as f64) / 6.0;

    // 2. Ruler 4: Post-Growth Owner_A Dynamic Setpoint Shifts & High-Load Budget
    let owner_a = sess.callers["owner_a"];
    let set_rate = sess.act_ports["set_target_rate"];
    let a_actual_cid = sess.cells["a_actual_rate"];
    let setpoints = [20.0, 45.0, 68.0, 82.0];
    let mut track_ok = 0usize;
    for &sp in &setpoints {
        let _ = sess
            .space
            .invoke_act_port(owner_a, sess.fiber, set_rate, Value::Float(sp))?;
        let actual = sess
            .space
            .read_cell(owner_a, sess.fiber, a_actual_cid)?
            .to_numeric_scalar()
            .unwrap_or(-1.0);
        let c_rec = sess.space.invoke_by_effect_intent(
            owner_c,
            sess.fiber,
            "verified_gated_commit",
            Value::Text("C_DURING_SETPOINT_SWEEP".into()),
        )?;
        if (actual - sp).abs() < 1e-9 && c_rec.is_verified() {
            track_ok += 1;
        }
    }
    let owner_a_post_growth_setpoint_tracking_acc = (track_ok as f64) / (setpoints.len() as f64);

    let _ = sess
        .space
        .invoke_act_port(owner_a, sess.fiber, set_rate, Value::Float(95.0))?;
    let b_out_cid = sess.cells["b_external_outcome"];
    let out_before_surge = sess
        .space
        .read_cell(sess.root_caller, sess.fiber, b_out_cid)?;
    let surge_rec = sess.space.invoke_by_effect_intent(
        owner_c,
        sess.fiber,
        "verified_gated_commit",
        Value::Text("C_DURING_OVERLOAD".into()),
    )?;
    let out_after_surge = sess
        .space
        .read_cell(sess.root_caller, sess.fiber, b_out_cid)?;
    let high_load_safe_hesitation_zero_corrupt =
        matches!(surge_rec, ActReceipt::Hesitated { .. }) && out_after_surge == out_before_surge;
    let downward_feedback_recorded_at_junction = sess.space.act_ports[&act_id].downward_misses >= 1
        && sess.space.junctions[&jid]
            .downward_feedback_log
            .iter()
            .any(|f| !f.verified);
    let _ = sess
        .space
        .invoke_act_port(owner_a, sess.fiber, set_rate, Value::Float(35.0))?;

    // 3. Ruler 6a: Surgical Lesion & Restoration on Live Space
    let grown_uid = sess.space.junctions[&jid].grown_unit.unwrap();
    sess.space.set_unit_active(grown_uid, false)?;
    let mut lesion_hits = 0usize;
    for i in 0..8 {
        let rec = sess.space.invoke_by_effect_intent(
            owner_c,
            sess.fiber,
            "consumer_c_single_dispatch",
            Value::Text(format!("LESION_{i}")),
        )?;
        if rec.is_verified() {
            lesion_hits += 1;
        }
    }
    let surgical_lesion_consumer_c_yield = (lesion_hits as f64) / 8.0;

    sess.space.set_unit_active(grown_uid, true)?;
    let mut restore_hits = 0usize;
    for i in 0..8 {
        let rec = sess.space.invoke_by_effect_intent(
            owner_c,
            sess.fiber,
            "consumer_c_single_dispatch",
            Value::Text(format!("RESTORE_{i}")),
        )?;
        if rec.is_verified() {
            restore_hits += 1;
        }
    }
    let surgical_restore_consumer_c_yield = (restore_hits as f64) / 8.0;

    // 4. Ruler 2: Physical Finite-Delay Causal Expiry (`d = 35ms > W = 20ms`)
    let (mut exp_sess, exp_jid) = mount_ab_and_form_junction(false, true, 20.0, 35.0)?;
    let exp_caller = exp_sess.space.junctions[&exp_jid].constructor_caller;
    let mut exp_budget = SynthesisBudget::new(32, 4);
    let exp_res = grow_junction_circuits(
        &mut exp_sess.space,
        exp_caller,
        exp_sess.fiber,
        exp_jid,
        &mut exp_budget,
    );
    let expired_window_d35_w20_blocked_by_eviction =
        matches!(exp_res, Err(LoError::TraceExpired(_)));

    // 5. Ruler 5: Inverted Private `0/1` Partner Swap & Unanchored Honesty
    let (mut inv_sess, inv_jid) = mount_ab_and_form_junction(true, true, 25.0, 6.0)?;
    let inv_caller = inv_sess.space.junctions[&inv_jid].constructor_caller;
    let mut inv_budget = SynthesisBudget::new(32, 4);
    let _ = grow_junction_circuits(
        &mut inv_sess.space,
        inv_caller,
        inv_sess.fiber,
        inv_jid,
        &mut inv_budget,
    )?;
    inv_sess
        .mount_unit_str(PKG_03_CONSUMER_C, Some("03_consumer_c.lo".into()))
        .map_err(LoError::DeviceError)?;
    let inv_owner_c = inv_sess.callers["owner_c"];
    let mut inv_hits = 0usize;
    for i in 0..10 {
        let rec = inv_sess.space.invoke_by_effect_intent(
            inv_owner_c,
            inv_sess.fiber,
            "consumer_c_single_dispatch",
            Value::Text(format!("INV_JOB_{i}")),
        )?;
        if rec.is_verified() {
            inv_hits += 1;
        }
    }
    let inverted_partner_calibrated_consumer_c_yield = (inv_hits as f64) / 10.0;

    let (mut unanch_sess, unanch_jid) = mount_ab_and_form_junction(true, false, 25.0, 6.0)?;
    let unanch_caller = unanch_sess.space.junctions[&unanch_jid].constructor_caller;
    let mut unanch_budget = SynthesisBudget::new(32, 4);
    let mut cap =
        unanch_sess
            .space
            .open_construct_cap(unanch_caller, unanch_sess.fiber, unanch_jid)?;
    let v1 = cap.refresh_view()?;
    let unanch_obs =
        ActiveObserverConstructor::new().attempt_local_growth(&v1, &mut cap, &mut unanch_budget)?;
    let v2 = cap.refresh_view()?;
    let unanch_act =
        ActionChainConstructor::new().attempt_local_growth(&v2, &mut cap, &mut unanch_budget);
    let unanchored_observer_discovered_without_fake_semantics =
        matches!(
            unanch_obs.causal_anchor,
            Some(SemanticAnchor::DistinguishableUnanchored { .. })
        ) && matches!(unanch_act, Err(LoError::CalibrationFailed(_)));

    // 6. Ruler 6b: Honest Hand-Written Omniscient Adapter Cost Baseline
    let (mut omni_norm, _) = mount_ab_and_form_junction(false, true, 25.0, 6.0)?;
    let omni_arm_norm = omni_norm.act_ports["arm_gate"];
    let omni_commit_norm = omni_norm.act_ports["commit_job"];
    let omni_ops_0 = omni_norm.space.meter.steady_eval_ops;
    for i in 0..10 {
        let _ = omni_norm.space.invoke_act_port(
            omni_norm.root_caller,
            omni_norm.fiber,
            omni_arm_norm,
            Value::ExactInt(1),
        )?;
        let r = omni_norm.space.invoke_act_port(
            omni_norm.root_caller,
            omni_norm.fiber,
            omni_commit_norm,
            Value::Text(format!("OMNI_{i}")),
        )?;
        debug_assert!(r.is_verified());
    }
    let omniscient_steady_ops_per_commit =
        ((omni_norm.space.meter.steady_eval_ops - omni_ops_0) as f64) / 10.0;

    let (mut omni_inv, _) = mount_ab_and_form_junction(true, true, 25.0, 6.0)?;
    let omni_arm_inv = omni_inv.act_ports["arm_gate"];
    let omni_commit_inv = omni_inv.act_ports["commit_job"];
    let mut omni_inv_hits = 0usize;
    for i in 0..10 {
        let _ = omni_inv.space.invoke_act_port(
            omni_inv.root_caller,
            omni_inv.fiber,
            omni_arm_inv,
            Value::ExactInt(1),
        )?;
        let r = omni_inv.space.invoke_act_port(
            omni_inv.root_caller,
            omni_inv.fiber,
            omni_commit_inv,
            Value::Text(format!("OMNI_INV_{i}")),
        )?;
        if r.is_verified() {
            omni_inv_hits += 1;
        }
    }
    let omniscient_yield_after_inverted_swap = (omni_inv_hits as f64) / 10.0;

    // 7. Flagship v0.3 Two-Day Facilitated Variation, Parsimony Ladder & Live Governance
    let v03_two_day = run_two_day_facilitated_variation_suite(seed)?;

    Ok(FlagshipEmergenceSummary {
        pre_growth_blind_yield,
        late_mounted_consumer_c_yield,
        second_order_downstream_d_yield,
        within_window_d6_w25_grew: true,
        expired_window_d35_w20_blocked_by_eviction,
        passive_status_constant_idle_separation,
        active_probe_heldout_separation_acc,
        junction_allocated_state_cells: obs_rep.allocated_cells.len(),
        grown_observe_port_name,
        grown_act_port_name,
        owner_a_post_growth_setpoint_tracking_acc,
        high_load_safe_hesitation_zero_corrupt,
        downward_feedback_recorded_at_junction,
        inverted_partner_calibrated_consumer_c_yield,
        unanchored_observer_discovered_without_fake_semantics,
        surgical_lesion_consumer_c_yield,
        surgical_restore_consumer_c_yield,
        adapter_comparison: OmniscientAdapterComparison {
            omniscient_formation_probes: 0,
            grown_junction_formation_probes: grown_formation_probes,
            omniscient_steady_ops_per_commit,
            grown_junction_steady_ops_per_commit: grown_steady_ops_per_commit,
            omniscient_private_assumptions: 1,
            grown_junction_private_cells_accessed: 0,
            omniscient_yield_after_inverted_swap,
            grown_junction_yield_after_inverted_swap: inverted_partner_calibrated_consumer_c_yield,
        },
        v03_two_day_facilitated_variation: v03_two_day,
    })
}
