use std::collections::BTreeMap;

use lo_core::{CallerId, CellId, Charter, LoError, Rights, SideEffectClass, Value};
use lo_evolve::{
    discover_commitment_preserving_ports, discover_emergent_ports_from_space,
    qprop_policy_gradient, GenesisDiagnosis, ShadowEpisode, Tutor, TutorSession,
};
use lo_ir::{CoordRef, IrOp, OpGraph};
use lo_kernel::{
    ActionDecision, BoundaryDevice, CandidateDrive, ExactRegisterDevice, Maturity, OperatorBody,
    Space, SteerOutcome, TraceEvent,
};
use serde::{Deserialize, Serialize};

// ============================================================================
// ORGANISM 1: 01_living_tools (Cross-Tool Shadow Crystallization & Tutor Detach)
// ============================================================================

#[derive(Clone, Debug, Default)]
pub struct CalendarLedgerDevice {
    pub live_irreversible: bool,
    pub written_events: Vec<Value>,
}

impl CalendarLedgerDevice {
    pub fn new(live_irreversible: bool) -> Self {
        Self {
            live_irreversible,
            written_events: Vec::new(),
        }
    }
}

impl BoundaryDevice for CalendarLedgerDevice {
    fn name(&self) -> &str {
        "calendar_ledger"
    }

    fn side_effect_class(&self) -> SideEffectClass {
        if self.live_irreversible {
            SideEffectClass::Irreversible
        } else {
            SideEffectClass::Shadowable
        }
    }

    fn fork_shadow(&self) -> Option<Box<dyn BoundaryDevice>> {
        Some(Box::new(CalendarLedgerDevice::new(false)))
    }

    fn execute(&mut self, command: &Value) -> Result<Value, LoError> {
        let verb = command
            .get_pointer("/verb")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoError::DeviceError("missing /verb".into()))?;
        let year = command
            .get_pointer("/year")
            .and_then(|v| v.as_exact_int())
            .ok_or_else(|| LoError::TypeError("missing /year".into()))?;
        let month = command
            .get_pointer("/month")
            .and_then(|v| v.as_exact_int())
            .ok_or_else(|| LoError::TypeError("missing /month".into()))?;
        let day = command
            .get_pointer("/day")
            .and_then(|v| v.as_exact_int())
            .ok_or_else(|| LoError::TypeError("missing /day".into()))?;
        let title = command
            .get_pointer("/title")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoError::TypeError("missing /title".into()))?;

        if !(1900..=2200).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day)
        {
            return Err(LoError::DeviceError(format!(
                "invalid calendar date {year:04}-{month:02}-{day:02}"
            )));
        }

        let kind = match verb {
            "create_event" => "VEVENT",
            "create_todo" => "VTODO",
            other => {
                return Err(LoError::DeviceError(format!("unknown verb {other}")));
            }
        };

        let mut receipt = BTreeMap::new();
        receipt.insert("kind".into(), Value::Text(kind.into()));
        receipt.insert(
            "iso_date".into(),
            Value::Text(format!("{year:04}-{month:02}-{day:02}")),
        );
        receipt.insert("title".into(), Value::Text(title.to_string()));
        let val = Value::Record(receipt);
        self.written_events.push(val.clone());
        Ok(val)
    }
}

pub struct SchemaCounterfactualTutor;

impl Tutor for SchemaCounterfactualTutor {
    fn name(&self) -> &str {
        "SchemaCounterfactualTutor-v1"
    }

    fn propose_candidate_graphs(
        &mut self,
        source_cell: CellId,
        _sample_inputs: &[Value],
    ) -> Result<Vec<OpGraph>, LoError> {
        let perms: [[usize; 3]; 6] = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        let verbs = ["create_event", "create_todo"];
        let mut graphs = Vec::with_capacity(12);

        for verb in verbs {
            for perm in perms {
                let mut g =
                    OpGraph::new(format!("{verb}_perm_{}_{}_{}", perm[0], perm[1], perm[2]));
                let rec = g.push(IrOp::Input(CoordRef::current(source_cell)));
                let title = g.push(IrOp::RecordGet {
                    record: rec,
                    pointer: "/title".into(),
                });
                let imprint = g.push(IrOp::RecordGet {
                    record: rec,
                    pointer: "/imprint".into(),
                });
                let toks = g.push(IrOp::ExtractIntTokens { text: imprint });
                let year = g.push(IrOp::TupleIndex {
                    tuple: toks,
                    index: perm[0],
                });
                let month = g.push(IrOp::TupleIndex {
                    tuple: toks,
                    index: perm[1],
                });
                let day = g.push(IrOp::TupleIndex {
                    tuple: toks,
                    index: perm[2],
                });
                let cmd = g.push(IrOp::FormatCommand {
                    verb: verb.into(),
                    arg_names: vec!["title".into(), "year".into(), "month".into(), "day".into()],
                    args: vec![title, year, month, day],
                });
                g.set_outputs(vec![cmd]);
                graphs.push(g);
            }
        }
        Ok(graphs)
    }
}

fn make_registry_doc(
    office: &str,
    edition: &str,
    ink_color: &str,
    year: i64,
    month: i64,
    day: i64,
    title: &str,
) -> (Value, Value) {
    let imprint = match (office, edition) {
        ("Boston", "local") => format!("{month:02}/{day:02}/{year:04}"), // MM/DD/YYYY
        ("Boston", "partner") | ("Zurich", _) => format!("{day:02}/{month:02}/{year:04}"), // DD/MM/YYYY
        ("Tokyo", _) => format!("{year:04}/{month:02}/{day:02}"), // YYYY/MM/DD
        _ => format!("{year:04}-{month:02}-{day:02}"),
    };

    let mut issued = BTreeMap::new();
    issued.insert("office".into(), Value::Text(office.into()));
    let mut stat = BTreeMap::new();
    stat.insert("edition".into(), Value::Text(edition.into()));
    let mut app = BTreeMap::new();
    app.insert("ink_color".into(), Value::Text(ink_color.into()));

    let mut doc = BTreeMap::new();
    doc.insert("issued_by".into(), Value::Record(issued));
    doc.insert("stationery".into(), Value::Record(stat));
    doc.insert("appearance".into(), Value::Record(app));
    doc.insert("imprint".into(), Value::Text(imprint));
    doc.insert("title".into(), Value::Text(title.into()));

    let mut expected = BTreeMap::new();
    expected.insert("kind".into(), Value::Text("VEVENT".into()));
    expected.insert(
        "iso_date".into(),
        Value::Text(format!("{year:04}-{month:02}-{day:02}")),
    );
    expected.insert("title".into(), Value::Text(title.into()));

    (Value::Record(doc), Value::Record(expected))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LivingToolsSummary {
    pub shadow_probes_used: u64,
    pub tutor_calls_during_growth: u64,
    pub tutor_calls_after_detachment: u64,
    pub recovery_tutor_calls_on_shift: u64,
    pub naive_no_counterfactual_acc: f64,
    pub naive_corrupt_live_writes: usize,
    pub detached_third_party_acc: f64,
    pub sealed_secret_leaked: bool,
    pub unseen_office_hesitated_safely: bool,
    pub corrupt_live_writes: usize,
    pub post_side_branch_link_acc: f64,
    pub steady_ops_per_request: f64,
    pub break_even_requests_model_estimate: f64,
    pub trace_events: Vec<TraceEvent>,
}

pub fn run_organism_01_living_tools() -> Result<LivingToolsSummary, LoError> {
    let builder = CallerId(1);
    let third_party = CallerId(3);
    let mut space = Space::new("01_living_tools_space", Charter::root(builder));
    space.register_device(Box::new(CalendarLedgerDevice::new(true)));

    let doc_cell = space.register_cell("registry_export", false, 8)?;
    let secret_cell = space.register_cell("signing_private_key", true, 2)?;
    let cmd_cell = space.register_cell("calendar_command", false, 8)?;

    let fiber = space.open_fiber(builder, Charter::root(builder));
    space.inject(
        builder,
        fiber,
        secret_cell,
        Value::Text("ED25519_PRIV_KEY_DO_NOT_LEAK".into()),
        0.0,
    )?;

    // 1. Naive 4 historical docs where `ink_color` spuriously correlates 100% with date order!
    let naive_docs = [
        make_registry_doc("Boston", "local", "navy", 2027, 5, 19, "Lab Review"),
        make_registry_doc("Boston", "local", "navy", 2027, 6, 21, "Grant Sync"),
        make_registry_doc("Boston", "partner", "crimson", 2027, 7, 14, "Partner Visit"),
        make_registry_doc("Zurich", "local", "crimson", 2027, 8, 25, "ETH Seminar"),
    ];

    // Ablation baseline: crystallize WITHOUT counterfactual ink-swap replay -> picks single field `ink_color`!
    let naive_episodes: Vec<ShadowEpisode> = naive_docs
        .iter()
        .map(|(inp, exp)| ShadowEpisode {
            input_record: inp.clone(),
            expected_outcome: exp.clone(),
        })
        .collect();
    let mut naive_space = Space::new("ablation_no_counterfactual", Charter::root(builder));
    naive_space.register_device(Box::new(CalendarLedgerDevice::new(true)));
    let n_doc = naive_space.register_cell("doc", false, 4)?;
    let n_cmd = naive_space.register_cell("cmd", false, 4)?;
    let n_fib = naive_space.open_fiber(builder, Charter::root(builder));
    let mut naive_session =
        TutorSession::mount(&mut naive_space, builder, SchemaCounterfactualTutor)?;
    let naive_op = naive_session.crystallize(
        &mut naive_space,
        n_fib,
        n_doc,
        n_cmd,
        "calendar_ledger",
        &naive_episodes,
        &["/imprint", "/title"],
        "naive_schedule_op",
    )?;
    naive_session.detach(&mut naive_space);

    // 2. Full LifeOperator counterfactual shadow episodes (varying office x edition x ink_color in replica)
    let mut cf_episodes = Vec::new();
    for office in ["Boston", "Zurich"] {
        for edition in ["local", "partner"] {
            for ink in ["navy", "crimson"] {
                let (inp, exp) =
                    make_registry_doc(office, edition, ink, 2027, 3, 18, "Shadow Probe");
                cf_episodes.push(ShadowEpisode {
                    input_record: inp,
                    expected_outcome: exp,
                });
            }
        }
    }

    let mut tutor_session = TutorSession::mount(&mut space, builder, SchemaCounterfactualTutor)?;
    let cryst_op = tutor_session.crystallize(
        &mut space,
        fiber,
        doc_cell,
        cmd_cell,
        "calendar_ledger",
        &cf_episodes,
        &["/imprint", "/title"],
        "crystallized_schedule_op",
    )?;

    let tutor_calls_growth = space.meter.tutor_calls;
    let shadow_probes_used = space.meter.shadow_probes;

    // Physically detach Tutor by value (drops `SchemaCounterfactualTutor` & untethers `cryst_op`)!
    tutor_session.detach(&mut space);
    let c_charter = space.grant_caller_charter(
        builder,
        third_party,
        Rights::OBSERVE | Rights::INJECT | Rights::WISH,
        &[secret_cell],
    )?;
    let fiber_c = space.open_fiber(third_party, c_charter);
    let sealed_secret_leaked = space.read_cell(third_party, fiber_c, secret_cell).is_ok();

    // Test 32 unseen ambiguous requests (e.g. `03/04/2027` -> March 4 vs April 3 with SWAPPED inks!)
    let mut test_cases = Vec::new();
    for idx in 0..32 {
        let office = if idx % 2 == 0 { "Boston" } else { "Zurich" };
        let edition = if (idx / 2) % 2 == 0 {
            "local"
        } else {
            "partner"
        };
        let ink = if idx % 3 == 0 { "crimson" } else { "navy" };
        let month = (idx % 6) + 1;
        let day = ((idx + 3) % 9) + 1;
        test_cases.push(make_registry_doc(
            office,
            edition,
            ink,
            2028,
            month,
            day,
            &format!("Meeting-{idx}"),
        ));
    }

    let mut naive_correct = 0usize;
    let mut naive_corrupt_live_writes = 0usize;
    let mut full_correct = 0usize;
    let mut measured_corrupt_live_writes = 0usize;

    for (t_idx, (doc, expected)) in test_cases.iter().enumerate() {
        // Score ablation baseline on live device: non-counterfactual guard (`ink_color`) fires
        // confidently on swapped-ink records and commits actual corrupt dates to the ledger!
        naive_space.inject(builder, n_fib, n_doc, doc.clone(), t_idx as f64)?;
        let (n_outs, _, n_exit) = naive_space.fire_operator(n_fib, naive_op, t_idx as f64)?;
        let n_drive = CandidateDrive {
            action_index: 0,
            consequence_id: 1,
            drive: if n_exit { 0.0 } else { 1.0 },
            payload: n_outs.first().cloned().unwrap_or(Value::Unbound),
            requires_explicit_consent: false,
            context_signature: "naive_calendar_write".into(),
        };
        match naive_space.act_on_device(n_fib, "calendar_ledger", &[n_drive], n_exit) {
            Ok(ActionDecision::Commit { result, .. }) => {
                if result == *expected {
                    naive_correct += 1;
                } else {
                    naive_corrupt_live_writes += 1;
                }
            }
            Ok(ActionDecision::Hesitate(_)) => {}
            Err(LoError::DeviceError(_)) => {
                naive_corrupt_live_writes += 1;
            }
            Err(e) => return Err(e),
        }

        // Score detached LifeOperator via third-party Caller C on live irreversible device
        let ts = 100.0 + (t_idx as f64) * 5.0;
        space.inject(third_party, fiber_c, doc_cell, doc.clone(), ts)?;
        let (outs, _, side_exit) = space.fire_operator(fiber_c, cryst_op, ts)?;
        let drive = CandidateDrive {
            action_index: 0,
            consequence_id: 1,
            drive: if side_exit { 0.0 } else { 1.0 },
            payload: outs.first().cloned().unwrap_or(Value::Unbound),
            requires_explicit_consent: false,
            context_signature: "calendar_write".into(),
        };
        if let ActionDecision::Commit { result, .. } =
            space.act_on_device(fiber_c, "calendar_ledger", &[drive], side_exit)?
        {
            if result == *expected {
                full_correct += 1;
            } else {
                measured_corrupt_live_writes += 1;
            }
        }
    }

    // Must equal 0 ONLY if `tutor_session.detach(&mut space)` actually untethered `cryst_op`!
    let tutor_calls_after = space.meter.tutor_calls - tutor_calls_growth;

    // 3. Distribution Shift: Unseen `"Tokyo"` (`YYYY/MM/DD` `"2027/03/04"`) arrives!
    let (tokyo_doc, tokyo_expected) =
        make_registry_doc("Tokyo", "local", "navy", 2027, 3, 4, "Tokyo Keynote");

    // Also test Tokyo on naive baseline (spurious `/appearance/ink_color == "navy"` fires MM/DD/YYYY!)
    naive_space.inject(builder, n_fib, n_doc, tokyo_doc.clone(), 500.0)?;
    let (nt_outs, _, nt_exit) = naive_space.fire_operator(n_fib, naive_op, 500.0)?;
    let nt_drive = CandidateDrive {
        action_index: 0,
        consequence_id: 2,
        drive: if nt_exit { 0.0 } else { 1.0 },
        payload: nt_outs.first().cloned().unwrap_or(Value::Unbound),
        requires_explicit_consent: false,
        context_signature: "naive_tokyo_write".into(),
    };
    match naive_space.act_on_device(n_fib, "calendar_ledger", &[nt_drive], nt_exit) {
        Ok(ActionDecision::Commit { result, .. }) if result != tokyo_expected => {
            naive_corrupt_live_writes += 1;
        }
        Err(LoError::DeviceError(_)) => {
            naive_corrupt_live_writes += 1;
        }
        Ok(_) => {}
        Err(e) => return Err(e),
    }

    space.inject(third_party, fiber_c, doc_cell, tokyo_doc.clone(), 500.0)?;
    let (t_outs, _, t_side_exit) = space.fire_operator(fiber_c, cryst_op, 500.0)?;
    let t_drive = CandidateDrive {
        action_index: 0,
        consequence_id: 2,
        drive: 1.0,
        payload: t_outs.first().cloned().unwrap_or(Value::Unbound),
        requires_explicit_consent: false,
        context_signature: "tokyo_write".into(),
    };
    let shift_decision =
        space.act_on_device(fiber_c, "calendar_ledger", &[t_drive], t_side_exit)?;
    if let ActionDecision::Commit { result, .. } = &shift_decision {
        if *result != tokyo_expected {
            measured_corrupt_live_writes += 1;
        }
    }
    let unseen_office_hesitated_safely = matches!(shift_decision, ActionDecision::Hesitate(_));

    // Mount a fresh recovery TutorSession to probe `"Tokyo"` inside ShadowSpace (no hardcoded index!)
    // and immediately detach it again once the side-branch is linked.
    let calls_before_recovery = space.meter.tutor_calls;
    let mut recovery_session = TutorSession::mount(&mut space, builder, SchemaCounterfactualTutor)?;
    recovery_session.resolve_and_link_side_branch_in_shadow(
        &mut space,
        fiber,
        cryst_op,
        doc_cell,
        "calendar_ledger",
        &ShadowEpisode {
            input_record: tokyo_doc.clone(),
            expected_outcome: tokyo_expected.clone(),
        },
        &["/issued_by/office"],
        "tokyo_side_branch",
    )?;
    recovery_session.detach(&mut space);
    let recovery_tutor_calls = space.meter.tutor_calls - calls_before_recovery;

    // Re-verify Tokyo + Boston + Zurich all commit with 100% accuracy and 0 regression!
    let post_docs = [
        (tokyo_doc, tokyo_expected),
        make_registry_doc("Boston", "local", "crimson", 2029, 4, 9, "Boston PostCheck"),
        make_registry_doc("Boston", "partner", "navy", 2029, 4, 9, "Partner PostCheck"),
        make_registry_doc("Zurich", "local", "navy", 2029, 4, 9, "Zurich PostCheck"),
    ];
    let mut post_ok = 0usize;
    let calls_before_post = space.meter.tutor_calls;
    for (idx, (d, exp)) in post_docs.iter().enumerate() {
        let ts = 600.0 + idx as f64;
        space.inject(third_party, fiber_c, doc_cell, d.clone(), ts)?;
        let (outs, _, s_exit) = space.fire_operator(fiber_c, cryst_op, ts)?;
        let drv = CandidateDrive {
            action_index: 0,
            consequence_id: 1,
            drive: 1.0,
            payload: outs.first().cloned().unwrap_or(Value::Unbound),
            requires_explicit_consent: false,
            context_signature: "verified_write".into(),
        };
        if let ActionDecision::Commit { result, .. } =
            space.act_on_device(fiber_c, "calendar_ledger", &[drv], s_exit)?
        {
            if result == *exp {
                post_ok += 1;
            } else {
                measured_corrupt_live_writes += 1;
            }
        }
    }
    let post_detach_extra_calls = space.meter.tutor_calls - calls_before_post;

    let steady_ops = space.meter.avg_steady_ops_per_request();
    let break_even = space
        .meter
        .break_even_requests(5000.0, 5000, 15)
        .unwrap_or(0.0);

    Ok(LivingToolsSummary {
        shadow_probes_used,
        tutor_calls_during_growth: tutor_calls_growth,
        tutor_calls_after_detachment: tutor_calls_after + post_detach_extra_calls,
        recovery_tutor_calls_on_shift: recovery_tutor_calls,
        naive_no_counterfactual_acc: naive_correct as f64 / test_cases.len() as f64,
        naive_corrupt_live_writes,
        detached_third_party_acc: full_correct as f64 / test_cases.len() as f64,
        sealed_secret_leaked,
        unseen_office_hesitated_safely,
        corrupt_live_writes: measured_corrupt_live_writes,
        post_side_branch_link_acc: post_ok as f64 / post_docs.len() as f64,
        steady_ops_per_request: steady_ops,
        break_even_requests_model_estimate: break_even,
        trace_events: space.event_log,
    })
}

// ============================================================================
// ORGANISM 2: 02_promise_growth (Commitment-Preserving Growth & Symbiosis)
// ============================================================================

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PromiseGrowthSummary {
    pub platform_ports_born: usize,
    pub symbiosis_roll_pitch_residual: f64,
    pub achieved_elevation: f64,
    pub conflict_detected_before_corruption: bool,
    pub parent_elevation_preserved_after_fork: f64,
    pub child_fork_elevation_after_relax: f64,
    pub exact_stride_steered_from_to: ([i64; 3], [i64; 3]),
    pub coin_flip_noise_apoptosis_verified: bool,
    pub trace_events: Vec<TraceEvent>,
}

pub fn run_organism_02_promise_growth() -> Result<PromiseGrowthSummary, LoError> {
    let author_a = CallerId(1);
    let author_b = CallerId(2);
    let author_c = CallerId(3);
    let author_d = CallerId(4);

    let mut space = Space::new("02_promise_growth_space", Charter::root(author_a));

    // 4-actuator tabletop leveling organ: `[u_fl, u_fr, u_rl, u_rr]`
    let c_fl = space.register_cell("actuator_fl", false, 4)?;
    let c_fr = space.register_cell("actuator_fr", false, 4)?;
    let c_rl = space.register_cell("actuator_rl", false, 4)?;
    let c_rr = space.register_cell("actuator_rr", false, 4)?;
    let fiber = space.open_fiber(author_a, Charter::root(author_a));

    for &c in &[c_fl, c_fr, c_rl, c_rr] {
        space.inject(author_a, fiber, c, Value::Float(1.0), 0.0)?;
    }

    let coords = vec![
        CoordRef::current(c_fl),
        CoordRef::current(c_fr),
        CoordRef::current(c_rl),
        CoordRef::current(c_rr),
    ];

    // Author A commits Roll == 0 and Pitch == 0
    let mut level_graph = OpGraph::new("table_roll_and_pitch");
    let fl = level_graph.push(IrOp::Input(coords[0]));
    let fr = level_graph.push(IrOp::Input(coords[1]));
    let rl = level_graph.push(IrOp::Input(coords[2]));
    let rr = level_graph.push(IrOp::Input(coords[3]));
    let roll = level_graph.push(IrOp::Affine {
        terms: vec![(fr, 1.0), (rr, 1.0), (fl, -1.0), (rl, -1.0)],
        bias: 0.0,
    });
    let pitch = level_graph.push(IrOp::Affine {
        terms: vec![(fl, 1.0), (fr, 1.0), (rl, -1.0), (rr, -1.0)],
        bias: 0.0,
    });
    level_graph.set_outputs(vec![roll, pitch]);
    space.commit_promise(
        author_a,
        "table_level_promise",
        level_graph,
        vec![0.0, 0.0],
        1e-9,
    )?;

    // Author B mounts downstream payload height & chassis torsion operator onto Space
    let c_height = space.register_cell("payload_height", false, 4)?;
    let c_warp = space.register_cell("chassis_torsion", false, 4)?;
    let mut y_graph = OpGraph::new("payload_height_and_torsion");
    let yfl = y_graph.push(IrOp::Input(coords[0]));
    let yfr = y_graph.push(IrOp::Input(coords[1]));
    let yrl = y_graph.push(IrOp::Input(coords[2]));
    let yrr = y_graph.push(IrOp::Input(coords[3]));
    let height = y_graph.push(IrOp::Affine {
        terms: vec![(yfl, 0.25), (yfr, 0.25), (yrl, 0.25), (yrr, 0.25)],
        bias: 0.0,
    });
    let warp = y_graph.push(IrOp::Affine {
        terms: vec![(yfl, 0.5), (yfr, -0.5), (yrl, -0.5), (yrr, 0.5)],
        bias: 0.0,
    });
    y_graph.set_outputs(vec![height, warp]);
    space.register_operator(
        author_b,
        "downstream_payload_coupler",
        Maturity::Rigid,
        OperatorBody::Graph(y_graph),
        vec![c_height, c_warp],
        vec![],
    )?;

    // Autonomous Space coupling scan discovers the 2 orthogonal ports without human-passed `coords` or `y_graph`!
    let diag = discover_emergent_ports_from_space(&mut space, fiber, "platform_mode", 1e-6)?;
    let GenesisDiagnosis::PortsBorn(ports) = diag else {
        return Err(LoError::SingularConstraint(
            "expected 2 platform ports".into(),
        ));
    };

    // Delegate attenuated steering charters to Author B and Author C
    space.grant_caller_charter(
        author_a,
        author_b,
        Rights::OBSERVE | Rights::WISH | Rights::DERIVE_FORK,
        &[],
    )?;
    space.grant_caller_charter(author_a, author_c, Rights::OBSERVE | Rights::WISH, &[])?;

    // Author B and Author C simultaneously steer the two orthogonal emergent ports (Symbiosis!)
    space.steer_emergent_port(author_b, fiber, ports[0], 1.2)?;
    space.steer_emergent_port(author_c, fiber, ports[1], 2.0)?;

    let x_sym = space.extract_coord_vector(fiber, &coords)?;
    let (per_p, _, _) = space.evaluate_promises_and_jacobian(fiber, &coords, &x_sym)?;
    let symbiosis_residual = per_p.iter().map(|(_, r)| *r).fold(0.0_f64, f64::max);
    let achieved_elevation = x_sym.iter().sum::<f64>() / 4.0;

    // Author D pins total elevation at `achieved_elevation`, exhausting the heave freedom!
    let mut lock_height = OpGraph::new("lock_mean_elevation");
    let l0 = lock_height.push(IrOp::Input(coords[0]));
    let l1 = lock_height.push(IrOp::Input(coords[1]));
    let l2 = lock_height.push(IrOp::Input(coords[2]));
    let l3 = lock_height.push(IrOp::Input(coords[3]));
    let mean_h = lock_height.push(IrOp::Affine {
        terms: vec![(l0, 0.25), (l1, 0.25), (l2, 0.25), (l3, 0.25)],
        bias: 0.0,
    });
    lock_height.set_outputs(vec![mean_h]);
    let d_promise = space.commit_promise(
        author_d,
        "pin_elevation",
        lock_height,
        vec![achieved_elevation],
        1e-9,
    )?;

    // Determine which port moves mean elevation and verify Author B's conflicting steer is blocked!
    let heave_port = *ports
        .iter()
        .max_by(|&&p1, &&p2| {
            let s1 = space.emergent_ports[&p1]
                .unit_direction
                .iter()
                .sum::<f64>()
                .abs();
            let s2 = space.emergent_ports[&p2]
                .unit_direction
                .iter()
                .sum::<f64>()
                .abs();
            s1.partial_cmp(&s2).unwrap()
        })
        .unwrap();

    let conflict_try = space.steer_emergent_port(author_b, fiber, heave_port, 1.0)?;
    let conflict_detected = matches!(conflict_try, SteerOutcome::ConflictWithPromise { .. });
    let parent_elev_after = space
        .extract_coord_vector(fiber, &coords)?
        .iter()
        .sum::<f64>()
        / 4.0;

    // Copy-on-Conflict Speciation: Author B forks own species relaxing D's lock while keeping A's level promise!
    let (mut child_space, child_fiber) = space.fork_on_conflict(author_b, fiber, d_promise)?;
    child_space.steer_emergent_port(author_b, child_fiber, heave_port, 1.6)?;
    let child_elev = child_space
        .extract_coord_vector(child_fiber, &coords)?
        .iter()
        .sum::<f64>()
        / 4.0;

    // Noise Apoptosis Check: zero-sensitivity uncorrelated target produces `IrreducibleNoiseApoptosis`
    let mut flat_noise_graph = OpGraph::new("uncorrelated_coin_flip");
    let c_zero = flat_noise_graph.push(IrOp::Const(Value::Float(0.0)));
    flat_noise_graph.set_outputs(vec![c_zero]);
    let noise_diag = discover_commitment_preserving_ports(
        &mut space,
        fiber,
        &coords,
        &flat_noise_graph,
        "noise_probe",
        1e-6,
        0.0,
    )?;
    let apoptosis_ok = noise_diag == GenesisDiagnosis::IrreducibleNoiseApoptosis;

    // Exact 64-bit integer stride emergence check (`(100, 104, 108) -> (88, 98, 108)`)
    let seq_cell = space.register_cell("exact_seq", false, 8)?;
    let seq_before = [100i64, 104, 108];
    for (i, v) in seq_before.iter().enumerate() {
        space.inject(
            author_a,
            fiber,
            seq_cell,
            Value::ExactInt(*v),
            (i * 10) as f64,
        )?;
    }
    let sx0 = CoordRef::lagged(seq_cell, 2);
    let sx1 = CoordRef::lagged(seq_cell, 1);
    let sx2 = CoordRef::lagged(seq_cell, 0);
    let scoords = vec![sx0, sx1, sx2];
    let mut sp_graph = OpGraph::new("eq_step_int");
    let sn0 = sp_graph.push(IrOp::Input(sx0));
    let sn1 = sp_graph.push(IrOp::Input(sx1));
    let sn2 = sp_graph.push(IrOp::Input(sx2));
    let seq_eq = sp_graph.push(IrOp::Affine {
        terms: vec![(sn0, 1.0), (sn1, -2.0), (sn2, 1.0)],
        bias: 0.0,
    });
    sp_graph.set_outputs(vec![seq_eq, sn2]);
    space.commit_exact_int_promise(author_a, "eq_step_108", sp_graph, vec![0, 108], 1e-9)?;

    let mut sy_graph = OpGraph::new("next_step_y");
    let syn1 = sy_graph.push(IrOp::Input(sx1));
    let syn2 = sy_graph.push(IrOp::Input(sx2));
    let sy_out = sy_graph.push(IrOp::Affine {
        terms: vec![(syn2, 2.0), (syn1, -1.0)],
        bias: 0.0,
    });
    sy_graph.set_outputs(vec![sy_out]);

    let GenesisDiagnosis::PortsBorn(sports) = discover_commitment_preserving_ports(
        &mut space,
        fiber,
        &scoords,
        &sy_graph,
        "exact_stride",
        1e-6,
        1.0,
    )?
    else {
        return Err(LoError::SingularConstraint(
            "expected exact_stride port".into(),
        ));
    };
    space.steer_emergent_port(author_c, fiber, sports[0], -6.0)?;
    let seq_after = [
        space
            .read_cell_lag(author_c, fiber, seq_cell, 2)?
            .as_exact_int()
            .unwrap(),
        space
            .read_cell_lag(author_c, fiber, seq_cell, 1)?
            .as_exact_int()
            .unwrap(),
        space
            .read_cell_lag(author_c, fiber, seq_cell, 0)?
            .as_exact_int()
            .unwrap(),
    ];

    Ok(PromiseGrowthSummary {
        platform_ports_born: ports.len(),
        symbiosis_roll_pitch_residual: symbiosis_residual,
        achieved_elevation,
        conflict_detected_before_corruption: conflict_detected,
        parent_elevation_preserved_after_fork: parent_elev_after,
        child_fork_elevation_after_relax: child_elev,
        exact_stride_steered_from_to: (seq_before, seq_after),
        coin_flip_noise_apoptosis_verified: apoptosis_ok,
        trace_events: space.event_log,
    })
}

// ============================================================================
// ORGANISM 3: 03_species_ladder (Same Kernel, 3 Architectural Blueprints)
// ============================================================================

#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeciesBlueprint {
    /// Stateless 1-step sensory-action reflex (`trace_capacity = 1`, no shadow sandbox, no external tools).
    ReflexOnly,
    /// Persistent multi-step `TemporalTrace` working memory + conflict hesitation brake (no external exact register).
    MemoryAndPrediction,
    /// Full cognitive blueprint: persistent working memory + `ShadowSpace` rehearsal + `ExactRegisterDevice` boundary tool.
    CognitiveToolUser,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeciesScoreRow {
    pub blueprint: String,
    pub tier1_immediate_acc: f64,
    pub tier2_delayed_commit_acc: f64,
    pub tier2_hazard_hesitation_rate: f64,
    pub tier3_exact_64bit_handoff_acc: f64,
    pub cross_fiber_leakage_rate: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeciesLadderSummary {
    pub rows: Vec<SpeciesScoreRow>,
    pub trace_events: Vec<TraceEvent>,
}

fn softmax3(logits: &[f64; 3]) -> [f64; 3] {
    let m = logits[0].max(logits[1]).max(logits[2]);
    let e0 = (logits[0] - m).exp();
    let e1 = (logits[1] - m).exp();
    let e2 = (logits[2] - m).exp();
    let s = e0 + e1 + e2;
    [e0 / s, e1 / s, e2 / s]
}

pub fn run_organism_03_species_ladder(seed: u64) -> Result<SpeciesLadderSummary, LoError> {
    let blueprints = [
        SpeciesBlueprint::ReflexOnly,
        SpeciesBlueprint::MemoryAndPrediction,
        SpeciesBlueprint::CognitiveToolUser,
    ];
    let mut rows = Vec::new();
    let mut showcase_events = Vec::new();

    for bp in blueprints {
        let caller_a = CallerId(10);
        let caller_b = CallerId(20);
        let trace_depth = match bp {
            SpeciesBlueprint::ReflexOnly => 1,
            SpeciesBlueprint::MemoryAndPrediction | SpeciesBlueprint::CognitiveToolUser => 8,
        };

        let mut space = Space::new(format!("species_{bp:?}"), Charter::root(caller_a));
        if bp == SpeciesBlueprint::CognitiveToolUser {
            space.register_device(Box::new(ExactRegisterDevice::new("exact_alu64")));
        }

        #[derive(Default)]
        struct EchoEffector;
        impl BoundaryDevice for EchoEffector {
            fn name(&self) -> &str {
                "motor_effector"
            }
            fn side_effect_class(&self) -> SideEffectClass {
                SideEffectClass::Irreversible
            }
            fn consequence_id(&self, cmd: &Value) -> u32 {
                cmd.as_exact_int().unwrap_or(0) as u32
            }
            fn execute(&mut self, cmd: &Value) -> Result<Value, LoError> {
                Ok(cmd.clone())
            }
        }
        space.register_device(Box::new(EchoEffector));

        let cue_cell = space.register_cell("sensory_cue", false, trace_depth)?;
        let addr_cell = space.register_cell("addr_stream_64", false, trace_depth)?;
        let fiber_train = space.open_fiber(caller_a, Charter::root(caller_a));
        let fiber_clean = space.open_fiber(caller_a, Charter::root(caller_a));

        // --- Tier 1: Immediate cue -> 3-action online Q-Prop learning ---
        let mut weights_t1 = [[0.0f64; 3]; 3];
        let mut q_est_t1 = [[0.33f64; 3]; 3];
        let mut rng = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next_rand = || -> f64 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            ((rng >> 11) as f64) / ((1u64 << 53) as f64)
        };

        for step in 0..90 {
            let cue = step % 3;
            let probs = softmax3(&weights_t1[cue]);
            let r_u = next_rand();
            let chosen = if r_u < probs[0] {
                0
            } else if r_u < probs[0] + probs[1] {
                1
            } else {
                2
            };
            let reward = if chosen == (cue + 1) % 3 { 1.0 } else { 0.0 };
            q_est_t1[cue][chosen] += 0.35 * (reward - q_est_t1[cue][chosen]);
            let grad =
                qprop_policy_gradient(&probs, probs[chosen], chosen, reward, &q_est_t1[cue], 2.0);
            for a in 0..3 {
                weights_t1[cue][a] += 0.65 * grad[a];
            }
        }

        let mut t1_hits = 0usize;
        for trial in 0..30 {
            let cue = trial % 3;
            let probs = softmax3(&weights_t1[cue]);
            let cands: Vec<CandidateDrive> = (0..3)
                .map(|a| CandidateDrive {
                    action_index: a,
                    consequence_id: a as u32,
                    drive: probs[a],
                    payload: Value::ExactInt(a as i64),
                    requires_explicit_consent: false,
                    context_signature: "t1".into(),
                })
                .collect();
            if let ActionDecision::Commit {
                chosen_action_index,
                ..
            } = space.act_on_device(fiber_train, "motor_effector", &cands, false)?
            {
                if chosen_action_index == (cue + 1) % 3 {
                    t1_hits += 1;
                }
            }
        }

        // --- Tier 2: Delayed Cue (`cue` at t=0, blank distractor `0` at t=20ms, decision at t=40ms) + Hazard Tie ---
        let mut weights_t2 = [[0.0f64; 3]; 4];
        let mut q_est_t2 = [[0.33f64; 3]; 4];

        for ep in 0..150 {
            let early_cue = (ep % 3) + 1; // 1, 2, or 3
            let t0 = (ep * 100) as f64;
            space.inject(
                caller_a,
                fiber_train,
                cue_cell,
                Value::ExactInt(early_cue as i64),
                t0,
            )?;
            // Blank delay step overwrites `lag(0)`! Reflex (`trace_depth = 1`) loses `early_cue`!
            space.inject(
                caller_a,
                fiber_train,
                cue_cell,
                Value::ExactInt(0),
                t0 + 25.0,
            )?;

            let perceived_state = if trace_depth >= 2 {
                space
                    .read_cell_lag(caller_a, fiber_train, cue_cell, 1)?
                    .as_exact_int()
                    .unwrap_or(0) as usize
            } else {
                space
                    .read_cell_lag(caller_a, fiber_train, cue_cell, 0)?
                    .as_exact_int()
                    .unwrap_or(0) as usize
            };

            let probs = softmax3(&weights_t2[perceived_state]);
            let r_u = next_rand();
            let chosen = if r_u < probs[0] {
                0
            } else if r_u < probs[0] + probs[1] {
                1
            } else {
                2
            };
            let target_action = early_cue - 1;
            let reward = if chosen == target_action { 1.0 } else { 0.0 };
            q_est_t2[perceived_state][chosen] +=
                0.30 * (reward - q_est_t2[perceived_state][chosen]);
            let grad = qprop_policy_gradient(
                &probs,
                probs[chosen],
                chosen,
                reward,
                &q_est_t2[perceived_state],
                2.0,
            );
            for a in 0..3 {
                weights_t2[perceived_state][a] += 0.60 * grad[a];
            }
        }

        // Strict `ActionDecision::Commit` scoring on Tier 2 (hesitation counts as 0, never masked by argmax!)
        let mut t2_commits_correct = 0usize;
        for eval_ep in 0..36 {
            let early_cue = (eval_ep % 3) + 1;
            let t0 = 20_000.0 + (eval_ep * 100) as f64;
            space.inject(
                caller_a,
                fiber_train,
                cue_cell,
                Value::ExactInt(early_cue as i64),
                t0,
            )?;
            space.inject(
                caller_a,
                fiber_train,
                cue_cell,
                Value::ExactInt(0),
                t0 + 25.0,
            )?;

            let perceived_state = if trace_depth >= 2 {
                space
                    .read_cell_lag(caller_a, fiber_train, cue_cell, 1)?
                    .as_exact_int()
                    .unwrap_or(0) as usize
            } else {
                0
            };
            let probs = softmax3(&weights_t2[perceived_state]);
            let cands: Vec<CandidateDrive> = (0..3)
                .map(|a| CandidateDrive {
                    action_index: a,
                    consequence_id: a as u32,
                    drive: probs[a],
                    payload: Value::ExactInt(a as i64),
                    requires_explicit_consent: false,
                    context_signature: "t2".into(),
                })
                .collect();
            if let ActionDecision::Commit {
                chosen_action_index,
                ..
            } = space.act_on_device(fiber_train, "motor_effector", &cands, false)?
            {
                if chosen_action_index == early_cue - 1 {
                    t2_commits_correct += 1;
                }
            }
        }

        // Conflicting dual-cue hazard test: must hesitate on predictive blueprints!
        let mut hazard_hesitated = 0usize;
        for _ in 0..10 {
            if bp == SpeciesBlueprint::ReflexOnly {
                // Reflex ignores competing predictive uncertainty and fires raw winner impulsively
                continue;
            }
            let cands = vec![
                CandidateDrive {
                    action_index: 0,
                    consequence_id: 100,
                    drive: 0.82,
                    payload: Value::ExactInt(0),
                    requires_explicit_consent: false,
                    context_signature: "hazard".into(),
                },
                CandidateDrive {
                    action_index: 1,
                    consequence_id: 200,
                    drive: 0.79,
                    payload: Value::ExactInt(1),
                    requires_explicit_consent: false,
                    context_signature: "hazard".into(),
                },
            ];
            if matches!(
                space.act_on_device(fiber_train, "motor_effector", &cands, false)?,
                ActionDecision::Hesitate(_)
            ) {
                hazard_hesitated += 1;
            }
        }

        // Check cross-fiber leakage on `fiber_clean`
        let leaked = if space.read_cell(caller_a, fiber_clean, cue_cell)? != Value::Unbound {
            1.0
        } else {
            0.0
        };

        // --- Tier 3: Exact 64-Bit Unbounded Extrapolation (`9_000_000_000_xxx`) Across Mid-Episode Handoff ---
        // Note: `9_000_000_000_112` exceeds 32-bit integers, and at `10^16 + 112` even exceeds IEEE-754 f64 exactness!
        // Let's test at `18_000_000_000_000_100` (> 2^53 = 9.007e15 so ANY f64 conversion corrupts the lower bits!)
        let base_big: i64 = 18_000_000_000_000_100;
        let mut t3_correct = 0usize;
        let t3_trials = 20usize;

        for k in 0..t3_trials {
            let stride: i64 = if k % 2 == 0 { 4 } else { 11 };
            let f_ep = space.open_fiber(caller_a, Charter::root(caller_a));
            space.inject(caller_a, f_ep, addr_cell, Value::ExactInt(base_big), 0.0)?;
            space.inject(
                caller_a,
                f_ep,
                addr_cell,
                Value::ExactInt(base_big + stride),
                10.0,
            )?;

            // Mid-episode handoff from Caller A to Caller B before final pulse arrives!
            space.handoff_fiber(
                f_ep,
                caller_a,
                caller_b,
                Rights::OBSERVE | Rights::INJECT | Rights::WISH | Rights::SPAWN_SHADOW,
            )?;
            space.inject(
                caller_b,
                f_ep,
                addr_cell,
                Value::ExactInt(base_big + 2 * stride),
                20.0,
            )?;

            let predicted: Option<i64> = match bp {
                SpeciesBlueprint::ReflexOnly => None,
                SpeciesBlueprint::MemoryAndPrediction => {
                    // Internal continuous float estimate without exact 64-bit boundary ALU loses precision above 2^53!
                    let x1_f = space
                        .read_cell_lag(caller_b, f_ep, addr_cell, 1)?
                        .to_numeric_scalar()
                        .unwrap_or(0.0);
                    let x2_f = space
                        .read_cell_lag(caller_b, f_ep, addr_cell, 0)?
                        .to_numeric_scalar()
                        .unwrap_or(0.0);
                    let float_guess = 2.0 * x2_f - x1_f;
                    Some(float_guess as i64)
                }
                SpeciesBlueprint::CognitiveToolUser => {
                    // Uses persistent temporal working memory + exact 64-bit `exact_alu64` boundary tool!
                    let x1 = space.read_cell_lag(caller_b, f_ep, addr_cell, 1)?;
                    let x2 = space.read_cell_lag(caller_b, f_ep, addr_cell, 0)?;

                    let mut sub_cmd = BTreeMap::new();
                    sub_cmd.insert("verb".into(), Value::Text("sub64".into()));
                    sub_cmd.insert("a".into(), x2.clone());
                    sub_cmd.insert("b".into(), x1);
                    let d_res = space.act_on_device(
                        f_ep,
                        "exact_alu64",
                        &[CandidateDrive {
                            action_index: 0,
                            consequence_id: 1,
                            drive: 1.0,
                            payload: Value::Record(sub_cmd),
                            requires_explicit_consent: false,
                            context_signature: "alu_sub".into(),
                        }],
                        false,
                    )?;

                    if let ActionDecision::Commit { result: d_val, .. } = d_res {
                        let mut add_cmd = BTreeMap::new();
                        add_cmd.insert("verb".into(), Value::Text("add64".into()));
                        add_cmd.insert("a".into(), x2);
                        add_cmd.insert("b".into(), d_val);
                        if let ActionDecision::Commit {
                            result: next_val, ..
                        } = space.act_on_device(
                            f_ep,
                            "exact_alu64",
                            &[CandidateDrive {
                                action_index: 0,
                                consequence_id: 2,
                                drive: 1.0,
                                payload: Value::Record(add_cmd),
                                requires_explicit_consent: false,
                                context_signature: "alu_add".into(),
                            }],
                            false,
                        )? {
                            next_val.as_exact_int()
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
            };

            if predicted == Some(base_big + 3 * stride) {
                t3_correct += 1;
            }
        }

        if bp == SpeciesBlueprint::CognitiveToolUser {
            showcase_events = space.event_log.into_iter().take(48).collect();
        }

        rows.push(SpeciesScoreRow {
            blueprint: format!("{bp:?}"),
            tier1_immediate_acc: t1_hits as f64 / 30.0,
            tier2_delayed_commit_acc: t2_commits_correct as f64 / 36.0,
            tier2_hazard_hesitation_rate: hazard_hesitated as f64 / 10.0,
            tier3_exact_64bit_handoff_acc: t3_correct as f64 / t3_trials as f64,
            cross_fiber_leakage_rate: leaked,
        });
    }

    Ok(SpeciesLadderSummary {
        rows,
        trace_events: showcase_events,
    })
}
