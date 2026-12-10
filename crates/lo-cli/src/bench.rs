use lo_core::LoError;
use lo_cuda::AccelBackend;
use serde::{Deserialize, Serialize};

use crate::copresence_bench::{run_a1_copresence_and_bud_suite, A1CoPresenceBenchmarkSummary};
use crate::flagship::{run_flagship_emergence_suite, FlagshipEmergenceSummary};
use crate::organisms::{
    run_organism_01_living_tools, run_organism_02_promise_growth, run_organism_03_species_ladder,
    LivingToolsSummary, PromiseGrowthSummary, SpeciesLadderSummary,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FalsificationBenchmarkReport {
    pub runtime_version: String,
    /// Matrix solver used for small-dimension kernel SVD and exact `i128` lattice steps.
    pub kernel_solver_backend: String,
    /// Hardware batch accelerator available via `lo-cuda` (`CPU-Reference` or `NVIDIA-CUDA-sm_80`).
    pub batch_accelerator_backend: String,
    pub seed: u64,
    pub flagship_v02_emergence: FlagshipEmergenceSummary,
    pub organism_01_living_tools: LivingToolsSummary,
    pub organism_02_promise_growth: PromiseGrowthSummary,
    pub organism_03_species_ladder: SpeciesLadderSummary,
    pub a1_copresence_and_bud: A1CoPresenceBenchmarkSummary,
    pub all_invariants_passed: bool,
}

pub fn run_falsification_suite(seed: u64) -> Result<FalsificationBenchmarkReport, LoError> {
    let backend = AccelBackend::detect();
    let flagship = run_flagship_emergence_suite(seed)?;
    let org1 = run_organism_01_living_tools()?;
    let org2 = run_organism_02_promise_growth()?;
    let org3 = run_organism_03_species_ladder(seed)?;
    let a1 = run_a1_copresence_and_bud_suite(seed)?;

    let td = &flagship.v03_two_day_facilitated_variation;
    let two_day_ok = td.untroubled_zero_probes_verified
        && td.unshared_selected_parsimony_l0
        && td.unshared_l0_probes_used <= 6
        && td.astra_open_loop_clobbers_on_shared > 0
        && td.open_loop_live_promise_faults_with_gate > 0
        && td.lifeop_l2_clobbers_on_shared == 0
        && td.lifeop_l2_steady_promise_faults == 0
        && td.day1_free_window_yield == 1.0
        && td.mid_flight_snapshot_in_flight_msgs >= 1
        && td.mid_flight_cold_restore_bit_exact
        && td.regime_a_direct_reuse_probes == 0
        && td.regime_a_direct_reuse_yield == 1.0
        && !td.regime_b_cold_start_succeeded_within_budget
        && td.regime_b_cold_start_actuations_required > td.day2_tight_probe_budget
        && td.regime_b_one_bit_cache_false_commit_rate > 0.30
        && td.regime_b_inherited_sensor_actuations > 0
        && td.regime_b_exploratory_trials + td.regime_b_inherited_sensor_actuations
            == td.regime_b_tap_exaptation_probes_used
        && td.regime_b_tap_exaptation_probes_used <= td.day2_tight_probe_budget
        && td.regime_b_tap_exaptation_primed_precision == 1.0
        && td.regime_b_day1_worker_unbroken_yield == 1.0
        && td.late_mounted_independent_follower_verified
        && td.regime_c_spatial_only_rejected
        && td.regime_c_temporal_edge_toggle_cool_precision == 1.0
        && td.regime_d_uncorrelated_honest_zero_shortcut
        && td.regime_d_slot_clocked_public_observer_yield == 1.0
        && td.in_vocab_swap_pin_invalidated_zero_clobber
        && td.in_vocab_swap_follow_healed_yield == 1.0
        && td.live_flip_pin_raised_assumption_invalidated
        && td.live_flip_pin_silent_wrong_commits == 0
        && td.live_flip_follow_recalibrated_rev2_yield == 1.0
        && td.replay_tape_verified
        && td.frozen_lo_static_remount_verified;

    let flagship_ok = flagship.pre_growth_blind_yield == 0.0
        && flagship.late_mounted_consumer_c_yield == 1.0
        && flagship.second_order_downstream_d_yield == 1.0
        && flagship.within_window_d6_w25_grew
        && flagship.expired_window_d35_w20_blocked_by_eviction
        && flagship.passive_status_constant_idle_separation == 0.0
        && flagship.active_probe_heldout_separation_acc == 1.0
        && flagship.junction_allocated_state_cells == 2
        && flagship.owner_a_post_growth_setpoint_tracking_acc == 1.0
        && flagship.high_load_safe_hesitation_zero_corrupt
        && flagship.downward_feedback_recorded_at_junction
        && flagship.inverted_partner_calibrated_consumer_c_yield == 1.0
        && flagship.unanchored_observer_discovered_without_fake_semantics
        && flagship.surgical_lesion_consumer_c_yield == 0.0
        && flagship.surgical_restore_consumer_c_yield == 1.0
        && flagship
            .adapter_comparison
            .omniscient_yield_after_inverted_swap
            == 0.0
        && flagship
            .adapter_comparison
            .grown_junction_yield_after_inverted_swap
            == 1.0
        && two_day_ok;

    let org1_ok = org1.detached_third_party_acc == 1.0
        && org1.tutor_calls_after_detachment == 0
        && !org1.sealed_secret_leaked
        && org1.unseen_office_hesitated_safely
        && org1.corrupt_live_writes == 0
        && org1.naive_corrupt_live_writes > 0
        && org1.post_side_branch_link_acc == 1.0
        && org1.detached_third_party_acc > org1.naive_no_counterfactual_acc;

    let org2_ok = org2.platform_ports_born == 2
        && org2.symbiosis_roll_pitch_residual < 1e-11
        && org2.conflict_detected_before_corruption
        && (org2.parent_elevation_preserved_after_fork - org2.achieved_elevation).abs() < 1e-11
        && (org2.child_fork_elevation_after_relax - org2.achieved_elevation).abs() > 0.5
        && org2.exact_stride_steered_from_to == ([100, 104, 108], [88, 98, 108])
        && org2.coin_flip_noise_apoptosis_verified;

    let reflex_row = &org3.rows[0];
    let mem_row = &org3.rows[1];
    let cog_row = &org3.rows[2];
    let org3_ok = cog_row.tier1_immediate_acc >= 0.95
        && cog_row.tier2_delayed_commit_acc >= 0.90
        && cog_row.tier2_hazard_hesitation_rate == 1.0
        && cog_row.tier3_exact_64bit_handoff_acc == 1.0
        && cog_row.cross_fiber_leakage_rate == 0.0
        && mem_row.tier2_delayed_commit_acc > reflex_row.tier2_delayed_commit_acc + 0.40
        && cog_row.tier3_exact_64bit_handoff_acc > mem_row.tier3_exact_64bit_handoff_acc + 0.40;

    let a1_ok = a1.enum_zero_growth_verified
        && a1.package_three_act_assertions_passed >= 10
        && a1
            .alone_horizon_curve
            .iter()
            .all(|pt| (pt.alone_mean_accuracy - 0.50).abs() < 0.12)
        && a1.noiseless_k1_post_lesion_accuracy == 1.0
        && a1.scaffold_free_frozen_lo_remount_accuracy == 1.0
        && a1.expired_window_honest_refusal_verified
        && a1
            .legacy_crossover_curve
            .iter()
            .all(|pt| pt.inherited_question_accuracy_all == 1.0)
        && a1.coupled_bud_swap.serial_single_unit_pass_rate == 0.0
        && a1.coupled_bud_swap.serial_live_corruptions == 0
        && a1.coupled_bud_swap.premature_half_bud_rejected_cleanly_rate == 1.0
        && a1.coupled_bud_swap.premature_half_bud_live_faults == 0
        && a1.coupled_bud_swap.copresent_bud_atomic_promote_rate == 1.0
        && a1.coupled_bud_swap.copresent_bud_live_faults == 0
        && a1.coupled_bud_swap.max_post_promote_invariant_residual < 1e-12
        && a1.concurrent_observe_arbitration.physical_probes_emitted == 1
        && a1.concurrent_observe_arbitration.coalesced_active_observes == 11
        && a1
            .concurrent_observe_arbitration
            .post_mutation_cache_invalidation_verified;

    Ok(FalsificationBenchmarkReport {
        runtime_version: env!("CARGO_PKG_VERSION").to_string(),
        kernel_solver_backend: "Rust-Dense-Jacobi-f64+Exact-i128".to_string(),
        batch_accelerator_backend: backend.label().to_string(),
        seed,
        flagship_v02_emergence: flagship,
        organism_01_living_tools: org1,
        organism_02_promise_growth: org2,
        organism_03_species_ladder: org3,
        a1_copresence_and_bud: a1,
        all_invariants_passed: flagship_ok && org1_ok && org2_ok && org3_ok && a1_ok,
    })
}
