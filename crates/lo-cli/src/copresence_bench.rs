//! Multi-Seed Empirical Benchmark for Branch `A1` (Co-Presence Calibration $z = \sigma x$,
//! Scaffold Lesion, Frozen `.lo` + Executable Calibration Companion, Three Legacies $pL > c$)
//! and Stratum-0 Transitional `BudPocket` Coupled Handoff ($y = a \cdot b \cdot u = u$) +
//! Concurrent Active-`observe()` Arbitration.

use std::collections::BTreeSet;

use lo_constructors::{grow_copresence_calibrated_organ, CoPresenceConstructor, SynthesisBudget};
use lo_core::{CallerId, CellId, Charter, LoError, Rights, Value};
use lo_ir::{
    BindingPolicy, ClosedLoopActionIr, CoordRef, EffectContract, IrOp, OpGraph, ReactiveObserveIr,
    RuleStmt, SemanticAnchor, SignalTrigger,
};
use lo_kernel::{ActReceipt, BudPromoteOutcome, Maturity, OperatorBody, Space, UnitOrigin};
use lo_lang::SpaceSession;
use serde::{Deserialize, Serialize};

const PKG_REF: &str =
    include_str!("../../../packages/copresence_three_act/01_reference_scaffold.lo");
const PKG_SEN: &str =
    include_str!("../../../packages/copresence_three_act/02_uncalibrated_sensor.lo");
const PKG_EFF: &str = include_str!("../../../packages/copresence_three_act/03_aligned_effector.lo");
const PKG_SESS: &str = include_str!("../../../packages/copresence_three_act/session.lo");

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

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn next_sign(&mut self) -> i64 {
        if (self.next_u64() & 1) == 0 {
            1
        } else {
            -1
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AloneHorizonPoint {
    pub horizon_steps: usize,
    pub alone_mean_accuracy: f64,
    pub alone_std_err: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NoisyCoPresencePoint {
    pub shared_events_k: usize,
    pub reference_noise_rate: f64,
    pub post_lesion_mean_accuracy: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LegacyCrossoverPoint {
    pub flip_probability_p: f64,
    pub frozen_answer_mean_cost: f64,
    pub frozen_answer_accuracy_on_flipped: f64,
    pub raw_trace_replay_mean_cost: f64,
    pub raw_trace_replay_accuracy_on_flipped: f64,
    pub inherited_question_companion_mean_cost: f64,
    pub inherited_question_accuracy_all: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CoupledBudSwapSummary {
    pub num_seeds: usize,
    pub serial_single_unit_pass_rate: f64,
    pub serial_single_unit_blocked_by_promise_rate: f64,
    pub serial_live_corruptions: usize,
    pub premature_half_bud_rejected_cleanly_rate: f64,
    pub premature_half_bud_live_faults: u64,
    pub copresent_bud_atomic_promote_rate: f64,
    pub copresent_bud_live_faults: u64,
    pub max_post_promote_invariant_residual: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConcurrentObserveArbitrationSummary {
    pub concurrent_readers: usize,
    pub direct_readers: usize,
    pub exapted_tap_readers: usize,
    pub physical_probes_emitted: u64,
    pub coalesced_active_observes: u64,
    pub post_mutation_cache_invalidation_verified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct A1CoPresenceBenchmarkSummary {
    pub seed: u64,
    pub num_seeds: usize,
    /// Zero new variants added to `ReactiveObserveIr` or `ClosedLoopActionIr` (`GraphEval` + `RuleProgram`).
    pub enum_zero_growth_verified: bool,
    pub package_three_act_assertions_passed: usize,
    pub alone_horizon_curve: Vec<AloneHorizonPoint>,
    pub noiseless_k1_post_lesion_accuracy: f64,
    pub scaffold_free_frozen_lo_remount_accuracy: f64,
    pub expired_window_honest_refusal_verified: bool,
    pub noisy_copresence_curve: Vec<NoisyCoPresencePoint>,
    pub wrong_sign_loss_l: f64,
    pub calibration_probe_cost_c: f64,
    pub raw_trace_replay_overhead: f64,
    pub theoretical_crossover_p_star: f64,
    pub legacy_crossover_curve: Vec<LegacyCrossoverPoint>,
    pub coupled_bud_swap: CoupledBudSwapSummary,
    pub concurrent_observe_arbitration: ConcurrentObserveArbitrationSummary,
    pub frozen_calibrated_organ_lo: String,
}

/// Runs the full 64-seed empirical suite for Branch `A1`, Transitional `BudPocket`, and
/// Concurrent Active-`observe()` Arbitration.
pub fn run_a1_copresence_and_bud_suite(seed: u64) -> Result<A1CoPresenceBenchmarkSummary, LoError> {
    let num_seeds = 64usize;

    // -------------------------------------------------------------------------
    // 0. Execute the literal `.lo` package `packages/copresence_three_act` and
    //    verify scaffold-free `.lo` freeze + static remount (`0` constructors!)
    // -------------------------------------------------------------------------
    let mut pkg_sess = SpaceSession::new("a1_pkg_verify");
    pkg_sess
        .mount_unit_str(PKG_REF, None)
        .map_err(LoError::CalibrationFailed)?;
    pkg_sess
        .mount_unit_str(PKG_SEN, None)
        .map_err(LoError::CalibrationFailed)?;
    pkg_sess
        .mount_unit_str(PKG_EFF, None)
        .map_err(LoError::CalibrationFailed)?;
    let hermetic_sess_src: String = PKG_SESS
        .lines()
        .filter(|l| !l.trim_start().starts_with("mount "))
        .collect::<Vec<_>>()
        .join("\n");
    let pkg_rep = pkg_sess
        .execute_session_str(&hermetic_sess_src, None)
        .map_err(LoError::CalibrationFailed)?;

    let j_cal = pkg_sess.junctions["J_CAL"];
    let grown_uid = pkg_sess.space.junctions[&j_cal].grown_unit.unwrap();

    // Verify Enum Zero-Growth Criterion directly on the synthesized unit's IR!
    let enum_zero_growth_verified = {
        let u = &pkg_sess.space.units[&grown_uid];
        let obs_pure = u.observe_ports.iter().all(|oid| {
            matches!(
                pkg_sess.space.observe_ports[oid].body,
                ReactiveObserveIr::GraphEval { .. }
            )
        });
        let act_pure = u.act_ports.iter().all(|aid| {
            matches!(
                pkg_sess.space.act_ports[aid].body,
                ClosedLoopActionIr::RuleProgram { .. }
            )
        });
        obs_pure && act_pure
    };

    let frozen_calibrated_organ_lo = pkg_sess
        .space
        .export_unit_as_lo(grown_uid, Some(pkg_sess.fiber))?;

    // Verify expired retention window (`d = 35ms > W = 15ms`) honestly refuses fake calibration
    let expired_window_honest_refusal_verified = {
        let mut exp_sess = SpaceSession::new("a1_expired_window");
        exp_sess
            .mount_unit_str(PKG_REF, None)
            .map_err(LoError::CalibrationFailed)?;
        exp_sess
            .mount_unit_str(PKG_SEN, None)
            .map_err(LoError::CalibrationFailed)?;
        exp_sess
            .mount_unit_str(PKG_EFF, None)
            .map_err(LoError::CalibrationFailed)?;
        let exp_script = r#"
        session expired_check {
          form_junction J_EXP (
            members = [ReferenceScaffold, UncalibratedSensor, AlignedEffector],
            visible = [ref_x, raw_z, aligned_witness],
            passive_status = [],
            stimulus = [raw_z],
            outcomes = [aligned_witness],
            callable_acts = [apply_drive],
            trace_window_ms = 15.0,
            transport_delay_ms = 2.0
          )
          invoke_act emit_reference by root arg = 1
          advance_ms 35.0
          invoke_act set_world_x by root arg = 1
          invoke_act sense_world_event by root arg = 1
          constructor MustRefuseExpired for J_EXP (require_trouble = false, expect_fail = true, max_probes = 4, max_state_cells = 4) {
            copresence_calibrate(
              raw_cell = raw_z,
              reference_cell = ref_x,
              downstream_intent = "apply_signed_drive",
              intent = "commit_aligned",
              witness = aligned_witness
            )
          }
        }
        "#;
        exp_sess.execute_session_str(exp_script, None).is_ok()
    };

    // -------------------------------------------------------------------------
    // 1. Panel A — Non-Identifiability Alone (`T = 10..200`) vs. Co-Presence +
    //    Reference Scaffold Lesion + Static `.lo` Remount Across 64 Seeds
    // -------------------------------------------------------------------------
    let horizons = [10usize, 25, 50, 100, 200];
    let mut alone_horizon_curve = Vec::with_capacity(horizons.len());
    for &h in &horizons {
        let mut per_seed_acc = Vec::with_capacity(num_seeds);
        for s_idx in 0..num_seeds {
            let mut rng = SplitMix64::new(seed.wrapping_add((s_idx as u64) * 131 + (h as u64)));
            let true_sigma = rng.next_sign();
            // Unsupervised learner observes `z_{1:h}` alone and estimates polarity from empirical
            // sign mean (tie-broken by last sample), then is evaluated on 40 held-out events:
            let mut z_sum = 0i64;
            let mut last_z = 1i64;
            for _ in 0..h {
                let x = rng.next_sign();
                let z = true_sigma * x;
                z_sum += z;
                last_z = z;
            }
            let sigma_guess = if z_sum > 0 {
                1
            } else if z_sum < 0 {
                -1
            } else {
                last_z
            };
            let mut hits = 0usize;
            let eval_n = 40usize;
            for _ in 0..eval_n {
                let x = rng.next_sign();
                let z = true_sigma * x;
                let pred_x = sigma_guess * z;
                if pred_x == x {
                    hits += 1;
                }
            }
            per_seed_acc.push((hits as f64) / (eval_n as f64));
        }
        let mean = per_seed_acc.iter().sum::<f64>() / (num_seeds as f64);
        let var = per_seed_acc
            .iter()
            .map(|a| (a - mean) * (a - mean))
            .sum::<f64>()
            / ((num_seeds.saturating_sub(1).max(1)) as f64);
        let std_err = (var / (num_seeds as f64)).sqrt();
        alone_horizon_curve.push(AloneHorizonPoint {
            horizon_steps: h,
            alone_mean_accuracy: mean,
            alone_std_err: std_err,
        });
    }

    // Measure real `Space` execution across 64 seeds for noiseless `k = 1` co-presence + lesion
    // AND scaffold-free frozen `.lo` static remount!
    let mut k1_lesion_hits = 0usize;
    let mut k1_lesion_total = 0usize;
    let mut static_remount_hits = 0usize;
    let mut static_remount_total = 0usize;

    for s_idx in 0..num_seeds {
        let mut rng = SplitMix64::new(seed.wrapping_add(10_000 + s_idx as u64));
        let true_sigma = rng.next_sign();
        let x_cal = rng.next_sign();

        let (mut space, fiber, jid, j_caller, caller_c, unit_r, raw_z, ref_x, d_world_x) =
            build_a1_kernel_env(true_sigma)?;

        // 1 shared event at t = 2.0ms
        space.inject(CallerId(1), fiber, d_world_x, Value::ExactInt(x_cal), 2.0)?;
        space.inject(
            CallerId(1),
            fiber,
            raw_z,
            Value::ExactInt(true_sigma * x_cal),
            2.0,
        )?;
        space.inject(CallerId(1), fiber, ref_x, Value::ExactInt(x_cal), 2.0)?;

        let ctor = CoPresenceConstructor::new(
            "raw_z",
            "ref_x",
            "apply_signed_drive",
            "commit_aligned",
            "aligned_witness",
        );
        let mut budget = SynthesisBudget::new(4, 4);
        let _ =
            grow_copresence_calibrated_organ(&mut space, j_caller, fiber, jid, &ctor, &mut budget)?;

        // Surgically lesion ReferenceScaffold and advance past trace window W = 25ms
        space.set_unit_active(unit_r, false)?;
        space.advance_until(fiber, 60.0)?;

        for step in 0..10 {
            let x = rng.next_sign();
            let t = 65.0 + (step as f64) * 3.0;
            space.inject(CallerId(1), fiber, d_world_x, Value::ExactInt(x), t)?;
            space.inject(
                CallerId(1),
                fiber,
                raw_z,
                Value::ExactInt(true_sigma * x),
                t,
            )?;
            let rec = space.invoke_by_effect_intent(
                caller_c,
                fiber,
                "commit_aligned",
                Value::ExactInt(0),
            )?;
            if rec.is_verified() {
                k1_lesion_hits += 1;
            }
            k1_lesion_total += 1;
        }

        // Export frozen `.lo` and remount into a brand-new `SpaceSession` WITHOUT `ReferenceScaffold`!
        let grown_u = space.junctions[&jid].grown_unit.unwrap();
        let frozen_lo = space.export_unit_as_lo(grown_u, Some(fiber))?;
        let mut static_host = SpaceSession::new("static_host_seed");
        static_host
            .mount_unit_str(PKG_SEN, None)
            .map_err(LoError::CalibrationFailed)?;
        static_host
            .mount_unit_str(PKG_EFF, None)
            .map_err(LoError::CalibrationFailed)?;
        static_host
            .mount_unit_str(&frozen_lo, None)
            .map_err(LoError::CalibrationFailed)?;

        let uid_sen = static_host.units["UncalibratedSensor"];
        let owner_sen = static_host.space.units[&uid_sen].owner;
        let cid_sig = static_host.space.units[&uid_sen]
            .owned_cells
            .iter()
            .copied()
            .find(|c| static_host.space.cells[c].name == "true_sigma")
            .unwrap();
        static_host.space.owner_write_unit_cell(
            owner_sen,
            static_host.fiber,
            uid_sen,
            cid_sig,
            Value::ExactInt(true_sigma),
        )?;

        let set_wx = static_host.act_ports["set_world_x"];
        let sense_ev = static_host.act_ports["sense_world_event"];
        for _ in 0..6 {
            let x = rng.next_sign();
            let _ = static_host.space.invoke_act_port(
                static_host.root_caller,
                static_host.fiber,
                set_wx,
                Value::ExactInt(x),
            )?;
            let _ = static_host.space.invoke_act_port(
                static_host.root_caller,
                static_host.fiber,
                sense_ev,
                Value::ExactInt(x),
            )?;
            let rec = static_host.space.invoke_by_effect_intent(
                static_host.root_caller,
                static_host.fiber,
                "commit_aligned",
                Value::ExactInt(0),
            )?;
            if rec.is_verified() {
                static_remount_hits += 1;
            }
            static_remount_total += 1;
        }
    }

    let noiseless_k1_post_lesion_accuracy = (k1_lesion_hits as f64) / (k1_lesion_total as f64);
    let scaffold_free_frozen_lo_remount_accuracy =
        (static_remount_hits as f64) / (static_remount_total as f64);

    // Noisy co-presence majority vote curve (`k = 1, 3, 5, 9` at 15% reference bit-flip noise)
    let noise_rate = 0.15_f64;
    let mut noisy_copresence_curve = Vec::new();
    for &k_events in &[1usize, 3, 5, 9] {
        let mut ok_seeds = 0usize;
        for s_idx in 0..num_seeds {
            let mut rng =
                SplitMix64::new(seed.wrapping_add(20_000 + (k_events as u64) * 97 + s_idx as u64));
            let true_sigma = rng.next_sign();
            let (mut space, fiber, jid, j_caller, caller_c, unit_r, raw_z, ref_x, d_world_x) =
                build_a1_kernel_env(true_sigma)?;

            for ev in 0..k_events {
                let t = 1.0 + (ev as f64) * 2.0;
                let x = rng.next_sign();
                let noisy_ref = if rng.next_f64() < noise_rate { -x } else { x };
                space.inject(
                    CallerId(1),
                    fiber,
                    raw_z,
                    Value::ExactInt(true_sigma * x),
                    t,
                )?;
                space.inject(CallerId(1), fiber, ref_x, Value::ExactInt(noisy_ref), t)?;
            }
            let ctor = CoPresenceConstructor::new(
                "raw_z",
                "ref_x",
                "apply_signed_drive",
                "commit_aligned",
                "aligned_witness",
            )
            .with_min_shared_events(k_events)
            .with_max_coincidence_skew_ms(0.5);
            let mut budget = SynthesisBudget::new(4, 4);
            if grow_copresence_calibrated_organ(
                &mut space,
                j_caller,
                fiber,
                jid,
                &ctor,
                &mut budget,
            )
            .is_ok()
            {
                space.set_unit_active(unit_r, false)?;
                space.advance_until(fiber, 60.0)?;
                space.inject(CallerId(1), fiber, d_world_x, Value::ExactInt(1), 65.0)?;
                space.inject(CallerId(1), fiber, raw_z, Value::ExactInt(true_sigma), 65.0)?;
                let rec = space.invoke_by_effect_intent(
                    caller_c,
                    fiber,
                    "commit_aligned",
                    Value::ExactInt(0),
                )?;
                if rec.is_verified() {
                    ok_seeds += 1;
                }
            }
        }
        noisy_copresence_curve.push(NoisyCoPresencePoint {
            shared_events_k: k_events,
            reference_noise_rate: noise_rate,
            post_lesion_mean_accuracy: (ok_seeds as f64) / (num_seeds as f64),
        });
    }

    // -------------------------------------------------------------------------
    // 2. Panel B — Act 3a: The Three Legacies Crossover (`pL > c`) Across 64 Seeds
    //    Wrong-sign catastrophe cost L = 10.0, companion probe cost c = 2.0,
    //    raw pre-flip trace replay overhead = 1.2 -> theoretical p* = c / L = 0.20!
    // -------------------------------------------------------------------------
    let wrong_sign_loss_l = 10.0_f64;
    let calibration_probe_cost_c = 2.0_f64;
    let raw_trace_replay_overhead = 1.2_f64;
    let theoretical_crossover_p_star = calibration_probe_cost_c / wrong_sign_loss_l;

    let mut legacy_crossover_curve = Vec::new();
    for p_step in 0..=10 {
        let p_flip = (p_step as f64) * 0.10;
        let mut frozen_cost_acc = 0.0;
        let mut replay_cost_acc = 0.0;
        let mut companion_cost_acc = 0.0;

        let mut flipped_count = 0usize;
        let mut frozen_flipped_hits = 0usize;
        let mut replay_flipped_hits = 0usize;
        let mut companion_all_hits = 0usize;

        for s_idx in 0..num_seeds {
            let mut rng =
                SplitMix64::new(seed.wrapping_add(30_000 + (p_step as u64) * 199 + s_idx as u64));
            let initial_sigma = rng.next_sign();
            let did_flip = if p_step == 0 {
                false
            } else if p_step == 10 {
                true
            } else {
                rng.next_f64() < p_flip
            };
            let host_sigma = if did_flip {
                -initial_sigma
            } else {
                initial_sigma
            };
            if did_flip {
                flipped_count += 1;
            }

            // Record yesterday's pre-flip raw trace `(z_old, x_old)` (16 historical samples)
            let mut pre_flip_trace: Vec<(i64, i64)> = Vec::with_capacity(16);
            for _ in 0..16 {
                let x_old = rng.next_sign();
                pre_flip_trace.push((initial_sigma * x_old, x_old));
            }

            // Build real `Space` calibrated under `initial_sigma`, lesion scaffold, then apply
            // transplant host polarity `host_sigma`!
            let (mut space, fiber, jid, j_caller, caller_c, unit_r, raw_z, ref_x, d_world_x) =
                build_a1_kernel_env(initial_sigma)?;
            space.inject(
                CallerId(1),
                fiber,
                raw_z,
                Value::ExactInt(initial_sigma),
                1.0,
            )?;
            space.inject(CallerId(1), fiber, ref_x, Value::ExactInt(1), 1.0)?;
            let ctor = CoPresenceConstructor::new(
                "raw_z",
                "ref_x",
                "apply_signed_drive",
                "commit_aligned",
                "aligned_witness",
            );
            let mut budget = SynthesisBudget::new(4, 4);
            let rep = grow_copresence_calibrated_organ(
                &mut space,
                j_caller,
                fiber,
                jid,
                &ctor,
                &mut budget,
            )?;
            let aligned_act = rep.published_act_ports[0];
            let inv_act = rep.published_act_ports[1];
            let recal_act = rep.published_act_ports[2];
            space.set_unit_active(unit_r, false)?;
            space.advance_until(fiber, 50.0)?;

            let x_test = rng.next_sign();
            space.inject(CallerId(1), fiber, d_world_x, Value::ExactInt(x_test), 55.0)?;
            space.inject(
                CallerId(1),
                fiber,
                raw_z,
                Value::ExactInt(host_sigma * x_test),
                55.0,
            )?;

            // Legacy 1: Bare Frozen Answer (`Pin@rev1` without running companion)
            let frozen_rec = space.invoke_with_binding(
                caller_c,
                fiber,
                &BindingPolicy::Pin {
                    target_port: aligned_act,
                    pinned_revision: 1,
                    verify_witness: true,
                },
                Value::ExactInt(0),
            )?;
            if frozen_rec.is_verified() {
                if did_flip {
                    frozen_flipped_hits += 1;
                }
            } else {
                frozen_cost_acc += wrong_sign_loss_l;
            }

            // Legacy 2: Raw Pre-Flip Trace Replay (re-fits sigma from yesterday's pre-flip trace)
            let replay_vote: i64 = pre_flip_trace.iter().map(|(z, x)| z * x).sum();
            let replay_sigma = if replay_vote >= 0 { 1 } else { -1 };
            let replay_pred = replay_sigma * (host_sigma * x_test);
            replay_cost_acc += raw_trace_replay_overhead;
            if replay_pred == x_test {
                if did_flip {
                    replay_flipped_hits += 1;
                }
            } else {
                replay_cost_acc += wrong_sign_loss_l;
            }

            // Legacy 3: Inherited Question (`.lo` Organ + Executable Calibration Companion)
            // Brakes via `invalidate_calibration`, executes 1 calibration probe at cost `c`,
            // then commits `act_aligned` cleanly!
            let _ = space.invoke_act_port(caller_c, fiber, inv_act, Value::ExactInt(0))?;
            let braked = space.invoke_by_effect_intent(
                caller_c,
                fiber,
                "commit_aligned",
                Value::ExactInt(0),
            )?;
            if !matches!(braked, ActReceipt::Hesitated { .. }) {
                return Err(LoError::CalibrationFailed(
                    "companion failed to engage Hesitated brake after invalidate_calibration"
                        .into(),
                ));
            }
            let _ = space.invoke_act_port(caller_c, fiber, recal_act, Value::ExactInt(x_test))?;
            companion_cost_acc += calibration_probe_cost_c;
            let comp_rec = space.invoke_by_effect_intent(
                caller_c,
                fiber,
                "commit_aligned",
                Value::ExactInt(0),
            )?;
            if comp_rec.is_verified() {
                companion_all_hits += 1;
            } else {
                companion_cost_acc += wrong_sign_loss_l;
            }
        }

        let denom = num_seeds as f64;
        let flip_denom = (flipped_count.max(1)) as f64;
        legacy_crossover_curve.push(LegacyCrossoverPoint {
            flip_probability_p: (p_flip * 100.0).round() / 100.0,
            frozen_answer_mean_cost: frozen_cost_acc / denom,
            frozen_answer_accuracy_on_flipped: if flipped_count == 0 {
                1.0
            } else {
                (frozen_flipped_hits as f64) / flip_denom
            },
            raw_trace_replay_mean_cost: replay_cost_acc / denom,
            raw_trace_replay_accuracy_on_flipped: if flipped_count == 0 {
                1.0
            } else {
                (replay_flipped_hits as f64) / flip_denom
            },
            inherited_question_companion_mean_cost: companion_cost_acc / denom,
            inherited_question_accuracy_all: (companion_all_hits as f64) / denom,
        });
    }

    // -------------------------------------------------------------------------
    // 3. Panel C — Coupled Serial Swap (`y = a * b * u = u`, `(1, 1) -> (2, 0.5)`)
    //    via Transitional `BudPocket` Across 64 Seeds + 12-Reader Concurrent `observe()`
    // -------------------------------------------------------------------------
    let mut serial_passes = 0usize;
    let mut serial_blocked = 0usize;
    let mut serial_corruptions = 0usize;
    let mut half_bud_rejected = 0usize;
    let mut half_bud_live_faults = 0u64;
    let mut full_bud_promoted = 0usize;
    let mut full_bud_live_faults = 0u64;
    let mut max_residual = 0.0_f64;

    for s_idx in 0..num_seeds {
        let mut rng = SplitMix64::new(seed.wrapping_add(40_000 + s_idx as u64));
        let u_signal = 1.5 + rng.next_f64() * 6.0; // strictly non-zero live traffic signal

        let root = CallerId(1);
        let mut space = Space::new("bud_bench_space", Charter::root(root));
        let cell_a = space.register_cell("a", false, 8)?;
        let cell_b = space.register_cell("b", false, 8)?;
        let cell_u = space.register_cell("u", false, 8)?;
        let cell_y = space.register_cell("y", false, 8)?;

        let g_abu = {
            let mut g = OpGraph::new("abu");
            let na = g.push(IrOp::Input(CoordRef::current(cell_a)));
            let nb = g.push(IrOp::Input(CoordRef::current(cell_b)));
            let nu = g.push(IrOp::Input(CoordRef::current(cell_u)));
            let ab = g.push(IrOp::Mul(na, nb));
            let abu = g.push(IrOp::Mul(ab, nu));
            g.set_outputs(vec![abu]);
            g
        };
        let op_y = space.register_operator(
            root,
            "op_y",
            Maturity::Rigid,
            OperatorBody::Graph(g_abu),
            vec![cell_y],
            vec![],
        )?;
        let g_res = {
            let mut g = OpGraph::new("y_minus_u");
            let ny = g.push(IrOp::Input(CoordRef::current(cell_y)));
            let nu = g.push(IrOp::Input(CoordRef::current(cell_u)));
            let d = g.push(IrOp::Sub(ny, nu));
            g.set_outputs(vec![d]);
            g
        };
        space.commit_promise(root, "y_eq_u", g_res, vec![0.0], 1e-9)?;

        let ua = space.mount_unit(
            root,
            "UnitA",
            UnitOrigin::MountedPackage { source_path: None },
            vec![cell_a, cell_y],
            BTreeSet::new(),
        )?;
        let ub = space.mount_unit(
            root,
            "UnitB",
            UnitOrigin::MountedPackage { source_path: None },
            vec![cell_b, cell_y],
            BTreeSet::new(),
        )?;
        let set_a = space.register_unit_act_port(
            ua,
            "set_a",
            false,
            vec![],
            None,
            ClosedLoopActionIr::RuleProgram {
                stmts: vec![RuleStmt::SetCell {
                    target: cell_a,
                    expr: OpGraph::arg_val(),
                }],
            },
            0.0,
        )?;
        let set_b = space.register_unit_act_port(
            ub,
            "set_b",
            false,
            vec![],
            None,
            ClosedLoopActionIr::RuleProgram {
                stmts: vec![RuleStmt::SetCell {
                    target: cell_b,
                    expr: OpGraph::arg_val(),
                }],
            },
            0.0,
        )?;

        let fiber = space.open_fiber(root, Charter::root(root));
        space.inject(root, fiber, cell_a, Value::Float(1.0), 0.0)?;
        space.inject(root, fiber, cell_b, Value::Float(1.0), 0.0)?;
        space.inject(root, fiber, cell_u, Value::Float(u_signal), 0.0)?;
        space.fire_operator(fiber, op_y, 0.0)?;

        // Serial single-unit updates in both orders
        for (aid, v) in [(set_a, 2.0_f64), (set_b, 0.5_f64)] {
            let rec = space.invoke_act_port(root, fiber, aid, Value::Float(v))?;
            if rec.is_promise_fault() {
                serial_blocked += 1;
            } else {
                serial_passes += 1;
            }
            if space.check_pinned_promises_ok(fiber).is_err() {
                serial_corruptions += 1;
            }
        }

        // Transitional BudPocket handoff
        let faults_before = space.meter.live_promise_faults;
        let bud = space.open_bud_pocket(root, fiber, "abu_swap", vec![ua, ub])?;
        space.stage_bud_cell(root, bud, cell_a, Value::Float(2.0))?;
        let half_out = space.verify_and_promote_bud(root, bud)?;
        if matches!(half_out, BudPromoteOutcome::RejectedKeepMaturing { .. }) {
            half_bud_rejected += 1;
        }
        half_bud_live_faults += space.meter.live_promise_faults - faults_before;

        let faults_before_full = space.meter.live_promise_faults;
        space.stage_bud_cell(root, bud, cell_b, Value::Float(0.5))?;
        let full_out = space.verify_and_promote_bud(root, bud)?;
        if matches!(full_out, BudPromoteOutcome::Promoted { .. }) {
            full_bud_promoted += 1;
        }
        full_bud_live_faults += space.meter.live_promise_faults - faults_before_full;

        let y_after = space
            .read_cell(root, fiber, cell_y)?
            .to_numeric_scalar()
            .unwrap_or(0.0);
        max_residual = max_residual.max((y_after - u_signal).abs());
    }

    let coupled_bud_swap = CoupledBudSwapSummary {
        num_seeds,
        serial_single_unit_pass_rate: (serial_passes as f64) / ((num_seeds * 2) as f64),
        serial_single_unit_blocked_by_promise_rate: (serial_blocked as f64)
            / ((num_seeds * 2) as f64),
        serial_live_corruptions: serial_corruptions,
        premature_half_bud_rejected_cleanly_rate: (half_bud_rejected as f64) / (num_seeds as f64),
        premature_half_bud_live_faults: half_bud_live_faults,
        copresent_bud_atomic_promote_rate: (full_bud_promoted as f64) / (num_seeds as f64),
        copresent_bud_live_faults: full_bud_live_faults,
        max_post_promote_invariant_residual: max_residual,
    };

    // Concurrent Active-`observe()` Arbitration (8 direct + 4 exapted tap readers = 12 readers)
    let concurrent_observe_arbitration = run_concurrent_observe_arbitration_check()?;

    Ok(A1CoPresenceBenchmarkSummary {
        seed,
        num_seeds,
        enum_zero_growth_verified,
        package_three_act_assertions_passed: pkg_rep.assertions_passed,
        alone_horizon_curve,
        noiseless_k1_post_lesion_accuracy,
        scaffold_free_frozen_lo_remount_accuracy,
        expired_window_honest_refusal_verified,
        noisy_copresence_curve,
        wrong_sign_loss_l,
        calibration_probe_cost_c,
        raw_trace_replay_overhead,
        theoretical_crossover_p_star,
        legacy_crossover_curve,
        coupled_bud_swap,
        concurrent_observe_arbitration,
        frozen_calibrated_organ_lo,
    })
}

#[allow(clippy::type_complexity)]
fn build_a1_kernel_env(
    initial_sigma: i64,
) -> Result<
    (
        Space,
        lo_core::FiberId,
        lo_core::JunctionId,
        CallerId,
        CallerId,
        lo_core::UnitId,
        CellId,
        CellId,
        CellId,
    ),
    LoError,
> {
    let root = CallerId(1);
    let owner_s = CallerId(11);
    let owner_r = CallerId(12);
    let owner_d = CallerId(13);
    let j_caller = CallerId(30);
    let caller_c = CallerId(40);

    let mut space = Space::new("a1_bench_env", Charter::root(root));
    for c in [owner_s, owner_r, owner_d, j_caller, caller_c] {
        space.grant_caller_charter(root, c, Rights::ALL, &[])?;
    }

    let true_sigma_cell = space.register_cell("true_sigma_priv", false, 8)?;
    let raw_z = space.register_cell("raw_z", false, 16)?;
    let ref_x = space.register_cell("ref_x", false, 16)?;
    let d_world_x = space.register_cell("d_world_x_priv", false, 8)?;
    let aligned_witness = space.register_cell("aligned_witness", false, 8)?;
    let wrong_sign_faults = space.register_cell("wrong_sign_faults", false, 8)?;

    space.commit_promise(
        owner_d,
        "no_inverted_actuation",
        OpGraph::read_cell(wrong_sign_faults),
        vec![0.0],
        1e-9,
    )?;

    let priv_s: BTreeSet<CellId> = [true_sigma_cell].into_iter().collect();
    let unit_s = space.mount_unit(
        owner_s,
        "UncalibratedSensor",
        UnitOrigin::MountedPackage { source_path: None },
        vec![true_sigma_cell, raw_z],
        priv_s,
    )?;
    let unit_r = space.mount_unit(
        owner_r,
        "ReferenceScaffold",
        UnitOrigin::MountedPackage { source_path: None },
        vec![ref_x],
        BTreeSet::new(),
    )?;
    let priv_d: BTreeSet<CellId> = [d_world_x].into_iter().collect();
    let unit_d = space.mount_unit(
        owner_d,
        "AlignedEffector",
        UnitOrigin::MountedPackage { source_path: None },
        vec![d_world_x, aligned_witness, wrong_sign_faults],
        priv_d,
    )?;

    let g_match = {
        let mut g = OpGraph::new("arg_eq_world_x");
        let a = g.push(IrOp::Arg);
        let wx = g.push(IrOp::Input(CoordRef::current(d_world_x)));
        let eq = g.push(IrOp::Eq {
            a,
            b: wx,
            tol: 1e-9,
        });
        g.set_outputs(vec![eq]);
        g
    };
    let g_inc = {
        let mut g = OpGraph::new("inc_fault");
        let c = g.push(IrOp::Input(CoordRef::current(wrong_sign_faults)));
        let one = g.push(IrOp::Const(Value::ExactInt(1)));
        let s = g.push(IrOp::Add(c, one));
        g.set_outputs(vec![s]);
        g
    };
    let apply_drive = space.register_unit_act_port(
        unit_d,
        "apply_drive",
        false,
        vec![Value::ExactInt(-1), Value::ExactInt(1)],
        Some(EffectContract {
            public_intent: "apply_signed_drive".into(),
            witness_cell: aligned_witness,
            witness_pointer: None,
            expected_witness: Value::ExactInt(1),
        }),
        ClosedLoopActionIr::RuleProgram {
            stmts: vec![RuleStmt::If {
                cond: g_match,
                then_branch: vec![RuleStmt::SetCell {
                    target: aligned_witness,
                    expr: OpGraph::const_val(Value::ExactInt(1)),
                }],
                else_branch: vec![
                    RuleStmt::SetCell {
                        target: wrong_sign_faults,
                        expr: g_inc,
                    },
                    RuleStmt::SetCell {
                        target: aligned_witness,
                        expr: OpGraph::const_val(Value::ExactInt(-1)),
                    },
                ],
            }],
        },
        0.0,
    )?;

    let jid = space.register_junction(
        "J_CAL",
        j_caller,
        vec![unit_s, unit_r, unit_d],
        vec![raw_z, ref_x, aligned_witness],
        vec![],
        vec![raw_z],
        vec![aligned_witness],
        vec![],
        vec![],
        vec![apply_drive],
        25.0,
        1.0,
    )?;

    let fiber = space.open_fiber(root, Charter::root(root));
    space.inject(
        root,
        fiber,
        true_sigma_cell,
        Value::ExactInt(initial_sigma),
        0.0,
    )?;
    space.inject(root, fiber, wrong_sign_faults, Value::ExactInt(0), 0.0)?;

    Ok((
        space, fiber, jid, j_caller, caller_c, unit_r, raw_z, ref_x, d_world_x,
    ))
}

fn run_concurrent_observe_arbitration_check() -> Result<ConcurrentObserveArbitrationSummary, LoError>
{
    let root = CallerId(1);
    let mut space = Space::new("arb_bench", Charter::root(root));
    let probe_cell = space.register_cell("probe_bus", false, 8)?;
    let echo_cell = space.register_cell("echo_bus", false, 8)?;
    let mode_cell = space.register_cell("mode", false, 8)?;
    let tap_cell = space.register_cell("tap", false, 8)?;
    let s_base = space.register_cell("s_base", false, 8)?;
    let mut ex_cells = Vec::new();
    for i in 0..4 {
        ex_cells.push(space.register_cell(format!("s_ex_{i}"), false, 8)?);
    }

    let partner = space.mount_unit(
        root,
        "Partner",
        UnitOrigin::MountedPackage { source_path: None },
        vec![probe_cell, echo_cell, mode_cell],
        BTreeSet::new(),
    )?;
    space.register_unit_signal_trigger(
        partner,
        SignalTrigger {
            name: "on_probe".into(),
            watch_cell: probe_cell,
            ignore_values: vec![Value::Unbound],
            program: vec![RuleStmt::If {
                cond: OpGraph::cell_eq_val(mode_cell, Value::ExactInt(1)),
                then_branch: vec![RuleStmt::SetCell {
                    target: echo_cell,
                    expr: OpGraph::const_val(Value::Text("ECHO_PRIMED".into())),
                }],
                else_branch: vec![RuleStmt::SetCell {
                    target: echo_cell,
                    expr: OpGraph::const_val(Value::Text("ECHO_COLD".into())),
                }],
            }],
        },
    )?;
    let ping = space.register_unit_act_port(
        partner,
        "ping",
        true,
        vec![],
        None,
        ClosedLoopActionIr::RuleProgram {
            stmts: vec![RuleStmt::SetCell {
                target: probe_cell,
                expr: OpGraph::const_val(Value::Text("PING".into())),
            }],
        },
        0.0,
    )?;

    let mut owned = vec![tap_cell, s_base];
    owned.extend_from_slice(&ex_cells);
    let organ = space.mount_unit(
        root,
        "Organ",
        UnitOrigin::MountedPackage { source_path: None },
        owned,
        BTreeSet::new(),
    )?;
    let obs_base = space.register_unit_observe_port(
        organ,
        "base_obs",
        SemanticAnchor::DistinguishableUnanchored {
            separation_gain: 1.0,
        },
        ReactiveObserveIr::ActiveProbeEcho {
            probe_act: ping,
            probe_payload: Value::Text("PING".into()),
            echo_cell,
            raw_echo_tap_cell: tap_cell,
            positive_echoes: vec![
                Value::Text("ECHO_COLD".into()),
                Value::Text("ECHO_PRIMED".into()),
            ],
            allocated_sense_cell: s_base,
        },
    )?;

    let mut ex_ports = Vec::new();
    for (i, &ec) in ex_cells.iter().enumerate() {
        let tok = if i % 2 == 0 {
            "ECHO_PRIMED"
        } else {
            "ECHO_COLD"
        };
        ex_ports.push(space.register_unit_observe_port(
            organ,
            format!("ex_obs_{i}"),
            SemanticAnchor::DistinguishableUnanchored {
                separation_gain: 1.0,
            },
            ReactiveObserveIr::TapExaptation {
                upstream_obs: obs_base,
                raw_echo_tap_cell: tap_cell,
                positive_echoes: vec![Value::Text(tok.into())],
                allocated_sense_cell: ec,
            },
        )?);
    }

    let fiber = space.open_fiber(root, Charter::root(root));
    space.inject(root, fiber, mode_cell, Value::ExactInt(1), 0.0)?;

    let mut reqs = Vec::new();
    for k in 0..8 {
        reqs.push((CallerId(100 + k), obs_base));
    }
    for (k, &ep) in ex_ports.iter().enumerate() {
        reqs.push((CallerId(200 + k as u32), ep));
    }

    let phys_0 = space.meter.physical_actuations;
    let wave_outs = space.eval_concurrent_observe_ports(fiber, &reqs)?;
    let phys_wave = space.meter.physical_actuations - phys_0;
    let coalesced = space.meter.coalesced_active_observes;

    // Mutate partner state and confirm immediate cache invalidation
    space.inject(root, fiber, mode_cell, Value::ExactInt(0), 1.0)?;
    let post_outs = space.eval_concurrent_observe_ports(
        fiber,
        &[(CallerId(200), ex_ports[0]), (CallerId(201), ex_ports[1])],
    )?;
    let invalidated_ok = wave_outs[8] == Value::ExactInt(1)
        && post_outs[0] == Value::ExactInt(0)
        && post_outs[1] == Value::ExactInt(1);

    Ok(ConcurrentObserveArbitrationSummary {
        concurrent_readers: 12,
        direct_readers: 8,
        exapted_tap_readers: 4,
        physical_probes_emitted: phys_wave,
        coalesced_active_observes: coalesced,
        post_mutation_cache_invalidation_verified: invalidated_ok,
    })
}
