pub mod bench;
pub mod blueprint;
pub mod copresence_bench;
pub mod flagship;
mod live;
pub mod organisms;

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::Instant;

use bench::run_falsification_suite;
use copresence_bench::{run_a1_copresence_and_bud_suite, A1CoPresenceBenchmarkSummary};
use flagship::{run_flagship_emergence_suite, FlagshipEmergenceSummary};
use lo_lang::LoExecutionOutcome;
use organisms::{
    run_organism_01_living_tools, run_organism_02_promise_growth, run_organism_03_species_ladder,
};

fn print_banner() {
    println!("================================================================================");
    println!(
        " LifeOperator Living Target Machine & Governance Runtime (v{})",
        env!("CARGO_PKG_VERSION")
    );
    println!(" Backend : {}", lo_cuda::AccelBackend::detect().label());
    println!("================================================================================");
}

fn print_flagship_summary(f: &FlagshipEmergenceSummary) {
    let td = &f.v03_two_day_facilitated_variation;
    println!(
        "\n[Flagship v0.3.2: Two-Day Hierarchical Development, 4 Epistemic Regimes & Transactional Promise Safety]"
    );
    println!(
        "  Parsimony & Silence  : Untroubled 0-Act={} | Unshared L0 Open-Loop={} ({} physical acts, 0 cells)",
        td.untroubled_zero_probes_verified,
        td.unshared_selected_parsimony_l0,
        td.unshared_l0_probes_used
    );
    println!(
        "  Transactional Gate   : Unprotected Clobbers={} | Gated Open-Loop Faults={} | LifeOp L2 Clobbers={} & SteadyFaults={} ({:>5.1}%)",
        td.astra_open_loop_clobbers_on_shared,
        td.open_loop_live_promise_faults_with_gate,
        td.lifeop_l2_clobbers_on_shared,
        td.lifeop_l2_steady_promise_faults,
        td.day1_free_window_yield * 100.0
    );
    println!(
        "  Mid-Flight Snapshot  : In-Flight Delayed Msgs={} | Literal JSON + Ticket Continuity={}",
        td.mid_flight_snapshot_in_flight_msgs, td.mid_flight_cold_restore_bit_exact
    );
    println!(
        "  Day-2 Regimes A & B  : A Reuse ({} trials, {:>5.1}%) | B Spatial Tap ({}={}exp+{}inh <= {} vs ColdStart={} acts [ok@16={}] & 1BitFalse={:>4.1}%) -> {:>5.1}% (GuestFollower={})",
        td.regime_a_direct_reuse_probes,
        td.regime_a_direct_reuse_yield * 100.0,
        td.regime_b_tap_exaptation_probes_used,
        td.regime_b_exploratory_trials,
        td.regime_b_inherited_sensor_actuations,
        td.day2_tight_probe_budget,
        td.regime_b_cold_start_actuations_required,
        td.regime_b_cold_start_succeeded_within_budget,
        td.regime_b_one_bit_cache_false_commit_rate * 100.0,
        td.regime_b_tap_exaptation_primed_precision * 100.0,
        td.late_mounted_independent_follower_verified
    );
    println!(
        "  Day-2 Regimes C & D  : C EdgeToggle ({} acts, {:>5.1}% Cool vs SpatialRejected={}) | D SensorEdgeRefused={} vs SlotClockedPublic={:>5.1}%",
        td.regime_c_temporal_edge_toggle_actuations,
        td.regime_c_temporal_edge_toggle_cool_precision * 100.0,
        td.regime_c_spatial_only_rejected,
        td.regime_d_uncorrelated_honest_zero_shortcut,
        td.regime_d_slot_clocked_public_observer_yield * 100.0
    );
    println!(
        "  Live Drift Guardrails: In-Vocab Swap 0-Clobber Trap={} (Healed={:>5.1}%) | Out-Vocab PinInvalid={} (FollowRev2={:>5.1}%) | Tape={} | Freeze={}",
        td.in_vocab_swap_pin_invalidated_zero_clobber,
        td.in_vocab_swap_follow_healed_yield * 100.0,
        td.live_flip_pin_raised_assumption_invalidated,
        td.live_flip_follow_recalibrated_rev2_yield * 100.0,
        td.replay_tape_verified,
        td.frozen_lo_static_remount_verified
    );

    println!("\n[Core 6 Iron Rulers: Multi-Package Encounter, Active-Probe Birth & Lesion]");
    println!(
        "  Ruler 1 (Late-Mount A+B->J_AB->C->D): Pre-Growth {:>5.1}% -> C {:>5.1}% -> 2nd-Order D {:>5.1}%",
        f.pre_growth_blind_yield * 100.0,
        f.late_mounted_consumer_c_yield * 100.0,
        f.second_order_downstream_d_yield * 100.0
    );
    println!(
        "  Ruler 2 (Physical Delay d > W)      : d=6ms<=W=25ms Grew={} | d=35ms>W=20ms Evicted={}",
        f.within_window_d6_w25_grew, f.expired_window_d35_w20_blocked_by_eviction
    );
    println!(
        "  Ruler 3 (Action-as-Sensor + Tap)    : Passive 'IDLE' Gain={:.1} -> Active '{}' {:>5.1}% ({} cells: tap+sense)",
        f.passive_status_constant_idle_separation,
        f.grown_observe_port_name,
        f.active_probe_heldout_separation_acc * 100.0,
        f.junction_allocated_state_cells
    );
    println!(
        "  Ruler 4 (Owner_A Dynamic Authority) : Post-Growth Setpoint Track {:>5.1}% | Overload Safe Brake={} (DownwardLog={})",
        f.owner_a_post_growth_setpoint_tracking_acc * 100.0,
        f.high_load_safe_hesitation_zero_corrupt,
        f.downward_feedback_recorded_at_junction
    );
    println!(
        "  Ruler 5 (Inverted 0/1 Partner Swap) : Calibrated C Yield {:>5.1}% | Unanchored Refused Fake Semantics={}",
        f.inverted_partner_calibrated_consumer_c_yield * 100.0,
        f.unanchored_observer_discovered_without_fake_semantics
    );
    println!(
        "  Ruler 6 (Surgical Lesion at J_AB)   : Healthy {:>5.1}% -> Cut J_AB {:>5.1}% -> Restored {:>5.1}%",
        f.late_mounted_consumer_c_yield * 100.0,
        f.surgical_lesion_consumer_c_yield * 100.0,
        f.surgical_restore_consumer_c_yield * 100.0
    );
}

fn print_a1_summary(a1: &A1CoPresenceBenchmarkSummary) {
    let alone_200 = a1
        .alone_horizon_curve
        .last()
        .map(|p| p.alone_mean_accuracy * 100.0)
        .unwrap_or(0.0);
    let p10 = a1.legacy_crossover_curve.last().unwrap();
    println!(
        "\n[Branch A1 + Stratum-0 BudPocket & Active-Observe Arbitration ({} Seeds)]",
        a1.num_seeds
    );
    println!(
        "  Enum Zero-Growth IR  : Verified={} | Alone@200 {:>5.1}% vs k=1 Co-Presence+Lesion {:>5.1}% | Frozen .lo Remount {:>5.1}%",
        a1.enum_zero_growth_verified,
        alone_200,
        a1.noiseless_k1_post_lesion_accuracy * 100.0,
        a1.scaffold_free_frozen_lo_remount_accuracy * 100.0
    );
    println!(
        "  Three Legacies (p=1) : Frozen Cost={:.2} | Pre-Flip Replay Cost={:.2} | Companion Cost={:.2} (p*={:.2}, Acc={:>5.1}%)",
        p10.frozen_answer_mean_cost,
        p10.raw_trace_replay_mean_cost,
        p10.inherited_question_companion_mean_cost,
        a1.theoretical_crossover_p_star,
        p10.inherited_question_accuracy_all * 100.0
    );
    println!(
        "  Coupled y=abu Bud    : Serial Pass={:>4.1}% (0 Corrupt) | Half-Bud CleanReject={:>5.1}% | Co-Present Atomic={:>5.1}% (0 Faults)",
        a1.coupled_bud_swap.serial_single_unit_pass_rate * 100.0,
        a1.coupled_bud_swap.premature_half_bud_rejected_cleanly_rate * 100.0,
        a1.coupled_bud_swap.copresent_bud_atomic_promote_rate * 100.0
    );
    println!(
        "  Observe Arbitration  : {} Concurrent Readers -> {} Physical Probe ({} Coalesced, Invalidation={})",
        a1.concurrent_observe_arbitration.concurrent_readers,
        a1.concurrent_observe_arbitration.physical_probes_emitted,
        a1.concurrent_observe_arbitration.coalesced_active_observes,
        a1.concurrent_observe_arbitration.post_mutation_cache_invalidation_verified
    );
}

fn export_traces(trace_dir: &Path, seed: u64) -> std::io::Result<()> {
    fs::create_dir_all(trace_dir)?;
    let report = run_falsification_suite(seed).expect("falsification suite execution failed");
    fs::write(
        trace_dir.join("full_suite_report.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )?;
    fs::write(
        trace_dir.join("00_flagship_emergence.json"),
        serde_json::to_string_pretty(&report.flagship_v02_emergence).unwrap(),
    )?;
    fs::write(
        trace_dir.join("01_living_tools.json"),
        serde_json::to_string_pretty(&report.organism_01_living_tools).unwrap(),
    )?;
    fs::write(
        trace_dir.join("02_promise_growth.json"),
        serde_json::to_string_pretty(&report.organism_02_promise_growth).unwrap(),
    )?;
    fs::write(
        trace_dir.join("03_species_ladder.json"),
        serde_json::to_string_pretty(&report.organism_03_species_ladder).unwrap(),
    )?;
    fs::write(
        trace_dir.join("04_a1_copresence_and_bud.json"),
        serde_json::to_string_pretty(&report.a1_copresence_and_bud).unwrap(),
    )?;
    Ok(())
}

fn run_http_visualizer_server(port: u16, root_dir: &Path) -> std::io::Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)?;
    println!("LifeOperator Visual Inspector listening at http://{addr}");
    println!("Press Ctrl+C to stop.");

    for stream in listener.incoming() {
        let Ok(mut stream) = stream else {
            continue;
        };
        let mut buf = [0u8; 4096];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]);
        let path = req
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .unwrap_or("/");

        let (content_type, file_rel) = match path {
            "/" | "/index.html" => ("text/html; charset=utf-8", "viz/index.html"),
            "/traces/full_suite_report.json" => {
                ("application/json", "viz/traces/full_suite_report.json")
            }
            _ => ("text/plain; charset=utf-8", ""),
        };

        if !file_rel.is_empty() {
            if let Ok(bytes) = fs::read(root_dir.join(file_rel)) {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    bytes.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&bytes);
                continue;
            }
        }
        let not_found = b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\n\r\nNot Found";
        let _ = stream.write_all(not_found);
    }
    Ok(())
}

fn main() {
    // Keep lo-ffi linked in workspace builds
    let _ = lo_ffi::lo_runtime_info_json;

    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("bench");

    match cmd {
        "live" => {
            if let Err(err) = live::run(&args[2..]) {
                eprintln!("live session failed: {err}");
                std::process::exit(1);
            }
        }
        "demo" => {
            let target = args.get(2).map(|s| s.as_str()).unwrap_or("all");
            let mut trace_dir: Option<PathBuf> = None;
            let mut seed = 20261209u64;
            let mut i = 3;
            while i < args.len() {
                if args[i] == "--trace-dir" {
                    if let Some(p) = args.get(i + 1) {
                        trace_dir = Some(PathBuf::from(p));
                        i += 1;
                    }
                } else if args[i] == "--seed" {
                    if let Some(v) = args.get(i + 1) {
                        seed = v.parse().unwrap_or(seed);
                        i += 1;
                    }
                }
                i += 1;
            }

            print_banner();
            if target == "all" || target == "flagship" || target == "two-day" {
                let f =
                    run_flagship_emergence_suite(seed).expect("flagship_emergence_suite failed");
                print_flagship_summary(&f);
            }

            if target == "all" || target == "living-tools" {
                let s1 = run_organism_01_living_tools().expect("01_living_tools failed");
                println!(
                    "\n[Organism 01: Living Tools — Shadow Crystallization & Tutor Detachment]"
                );
                println!(
                    "  Naive No-Counterfactual Acc : {:>6.1}% (Naive corrupt live writes = {})",
                    s1.naive_no_counterfactual_acc * 100.0,
                    s1.naive_corrupt_live_writes
                );
                println!(
                    "  Detached 3rd-Party Acc      : {:>6.1}% (Tutor calls after detach = {})",
                    s1.detached_third_party_acc * 100.0,
                    s1.tutor_calls_after_detachment
                );
                println!(
                    "  Sealed Key Leaked           : {} | Unseen 'Tokyo' Hesitated Safely: {} (Measured corrupt writes = {})",
                    s1.sealed_secret_leaked, s1.unseen_office_hesitated_safely, s1.corrupt_live_writes
                );
                println!(
                    "  Post Side-Branch Link Acc   : {:>6.1}% | Steady Cost: {:.1} ops/req (Model Est. n* = {:.1} reqs)",
                    s1.post_side_branch_link_acc * 100.0,
                    s1.steady_ops_per_request,
                    s1.break_even_requests_model_estimate
                );
            }

            if target == "all" || target == "promise-growth" {
                let s2 = run_organism_02_promise_growth().expect("02_promise_growth failed");
                println!(
                    "\n[Organism 02: Promise-Preserving Growth, Symbiosis & Copy-on-Conflict]"
                );
                println!(
                    "  4-Actuator Emergent Ports   : {} born | Multi-Caller Symbiosis Roll/Pitch Residual: {:.2e}",
                    s2.platform_ports_born, s2.symbiosis_roll_pitch_residual
                );
                println!(
                    "  Conflict Caught Pre-Damage  : {} | Parent Elev: {:.3}m vs Child Fork Elev: {:.3}m",
                    s2.conflict_detected_before_corruption,
                    s2.parent_elevation_preserved_after_fork,
                    s2.child_fork_elevation_after_relax
                );
                println!(
                    "  Exact 64-Bit Stride Steer   : {:?} -> {:?} | Coin-Flip Noise Apoptosis: {}",
                    s2.exact_stride_steered_from_to.0,
                    s2.exact_stride_steered_from_to.1,
                    s2.coin_flip_noise_apoptosis_verified
                );
            }

            if target == "all" || target == "species-ladder" {
                let s3 = run_organism_03_species_ladder(seed).expect("03_species_ladder failed");
                println!("\n[Organism 03: Species Emergence Ladder on Identical Kernel Physics]");
                println!(
                    "  {:<26} | {:>10} | {:>13} | {:>12} | {:>15} | {:>7}",
                    "Blueprint",
                    "Tier1(Imm)",
                    "Tier2(Delay)",
                    "HazardBrake",
                    "Tier3(>2^53 i64)",
                    "Leakage"
                );
                println!("  {}", "-".repeat(95));
                for r in &s3.rows {
                    println!(
                        "  {:<26} | {:>9.1}% | {:>12.1}% | {:>11.1}% | {:>14.1}% | {:>6.1}%",
                        r.blueprint,
                        r.tier1_immediate_acc * 100.0,
                        r.tier2_delayed_commit_acc * 100.0,
                        r.tier2_hazard_hesitation_rate * 100.0,
                        r.tier3_exact_64bit_handoff_acc * 100.0,
                        r.cross_fiber_leakage_rate * 100.0
                    );
                }
            }

            if target == "all" || target == "copresence" || target == "a1" {
                let a1 = run_a1_copresence_and_bud_suite(seed).expect("a1_copresence failed");
                print_a1_summary(&a1);
            }

            if let Some(dir) = trace_dir {
                export_traces(&dir, seed).expect("failed to export traces");
                println!("\nExported visualization traces to {}", dir.display());
            }
        }
        "bench" => {
            let mut seed = 20261209u64;
            let mut out_path: Option<PathBuf> = None;
            let mut trace_dir: Option<PathBuf> = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--seed" => {
                        if let Some(v) = args.get(i + 1) {
                            seed = v.parse().unwrap_or(seed);
                            i += 1;
                        }
                    }
                    "--out" => {
                        if let Some(p) = args.get(i + 1) {
                            out_path = Some(PathBuf::from(p));
                            i += 1;
                        }
                    }
                    "--trace-dir" => {
                        if let Some(p) = args.get(i + 1) {
                            trace_dir = Some(PathBuf::from(p));
                            i += 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }

            print_banner();
            let t0 = Instant::now();
            let report = run_falsification_suite(seed).expect("falsification suite failed");
            let elapsed = t0.elapsed();

            print_flagship_summary(&report.flagship_v02_emergence);
            print_a1_summary(&report.a1_copresence_and_bud);
            println!("\nSeed                 : {seed}");
            println!("Elapsed              : {elapsed:.2?}");
            println!("All Invariants Passed: {}", report.all_invariants_passed);

            if let Some(out) = out_path {
                if let Some(parent) = out.parent() {
                    fs::create_dir_all(parent).expect("failed to create report directory");
                }
                fs::write(&out, serde_json::to_string_pretty(&report).unwrap())
                    .expect("failed to write benchmark JSON");
                println!("Saved benchmark JSON : {}", out.display());
            }
            if let Some(tdir) = trace_dir {
                export_traces(&tdir, seed).expect("failed to write trace directory");
                println!("Saved visual traces  : {}", tdir.display());
            }

            if !report.all_invariants_passed {
                std::process::exit(1);
            }
        }
        "run" | "session" => {
            let Some(path_str) = args.get(2) else {
                eprintln!("Usage: lifeop {cmd} <path/to/package_dir_or_file.lo>");
                std::process::exit(2);
            };
            print_banner();
            let path = PathBuf::from(path_str);
            match blueprint::execute_lo_path(&path) {
                Ok(outcome) => {
                    match &outcome {
                        LoExecutionOutcome::Session(rep) => {
                            println!(
                                "[Session Executed] session=`{}` | units={:?} | junctions={:?} | actions={} | snapshots={} | assertions_passed={}",
                                rep.session_name,
                                rep.units_mounted,
                                rep.junctions_formed,
                                rep.actions_invoked,
                                rep.snapshots_taken,
                                rep.assertions_passed
                            );
                        }
                        LoExecutionOutcome::UnitPackage(rep) => {
                            println!(
                                "[Unit Package Mounted] unit=`{}` (owner=`{}`) | public_cells={:?} | private_cells={:?} | act_ports={:?}",
                                rep.unit_name,
                                rep.owner_name,
                                rep.public_cells,
                                rep.private_cells,
                                rep.act_ports
                            );
                        }
                        LoExecutionOutcome::Blueprint(rep) => {
                            println!(
                                "[Blueprint Executed] space=`{}` | cells={} | promises={} | operators={} | ports={:?} | steers={} | assertions_passed={}",
                                rep.space_name,
                                rep.cells_registered,
                                rep.promises_committed,
                                rep.operators_mounted,
                                rep.emergent_ports_born,
                                rep.steer_actions_applied,
                                rep.assertions_passed
                            );
                        }
                    }
                    println!("{}", serde_json::to_string_pretty(&outcome).unwrap());
                }
                Err(err) => {
                    eprintln!(".lo execution error in `{}`: {err}", path.display());
                    std::process::exit(1);
                }
            }
        }
        "inspect" => {
            let Some(path_str) = args.get(2) else {
                eprintln!(
                    "Usage: lifeop inspect <path/to/package_dir_or_session.lo_or_snapshot.json>"
                );
                std::process::exit(2);
            };
            match blueprint::inspect_lo_target(Path::new(path_str)) {
                Ok(lo_src) => {
                    println!("{lo_src}");
                }
                Err(err) => {
                    eprintln!("inspect error on `{path_str}`: {err}");
                    std::process::exit(1);
                }
            }
        }
        "freeze" => {
            let (Some(path_str), Some(unit_or_junction)) = (args.get(2), args.get(3)) else {
                eprintln!(
                    "Usage: lifeop freeze <path/to/session_or_snapshot> <unit_or_junction_name> [--out <frozen.lo>]"
                );
                std::process::exit(2);
            };
            let mut out_file: Option<PathBuf> = None;
            let mut i = 4;
            while i < args.len() {
                if args[i] == "--out" {
                    if let Some(p) = args.get(i + 1) {
                        out_file = Some(PathBuf::from(p));
                        i += 1;
                    }
                }
                i += 1;
            }
            match blueprint::freeze_lo_unit(Path::new(path_str), unit_or_junction) {
                Ok(frozen_lo) => {
                    if let Some(out) = out_file {
                        if let Some(parent) = out.parent() {
                            if !parent.as_os_str().is_empty() {
                                fs::create_dir_all(parent)
                                    .expect("failed to create output directory");
                            }
                        }
                        fs::write(&out, &frozen_lo).expect("failed to write frozen .lo file");
                        println!("Frozen .lo package saved to {}", out.display());
                    } else {
                        println!("{frozen_lo}");
                    }
                }
                Err(err) => {
                    eprintln!("freeze error on `{path_str}` ({unit_or_junction}): {err}");
                    std::process::exit(1);
                }
            }
        }
        "serve" => {
            let port: u16 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8765);
            let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let trace_dir = cwd.join("viz").join("traces");
            if !trace_dir.join("full_suite_report.json").exists() {
                export_traces(&trace_dir, 20261209).expect("failed to generate initial traces");
            }
            run_http_visualizer_server(port, &cwd).expect("HTTP visualizer server error");
        }
        other => {
            eprintln!(
                "Unknown command `{other}`. Available: `run`, `session`, `live`, `inspect`, `freeze`, `demo`, `bench`, `serve`."
            );
            std::process::exit(2);
        }
    }
}
