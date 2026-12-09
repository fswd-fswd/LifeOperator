use std::collections::{BTreeMap, BTreeSet};

use lo_core::{CallerId, CellId, FiberId, LoError, OpId, Value};
use lo_ir::{CoordRef, CrystallizedTree, Guard, IrEnv, OpGraph};
use lo_kernel::{Maturity, OperatorBody, Space, TraceEvent};

/// A counterfactual shadow episode pairing a source observation `Value` with a target
/// promise verifier over the target boundary device's resulting receipt.
#[derive(Clone, Debug)]
pub struct ShadowEpisode {
    pub input_record: Value,
    /// Expected semantic invariant `(expected_kind, expected_iso_date, expected_title)`
    pub expected_outcome: Value,
}

/// Pluggable Tier-2 deliberative explorer / teacher (`Tutor`).
///
/// Tutors operate strictly inside forked `ShadowSpace` replicas; once `crystallize_from_shadow`
/// extracts a verified guarded `CrystallizedTree`, the Tutor can be completely detached.
pub trait Tutor: Send + Sync {
    fn name(&self) -> &str;

    fn propose_candidate_graphs(
        &mut self,
        source_cell: CellId,
        sample_inputs: &[Value],
    ) -> Result<Vec<OpGraph>, LoError>;
}

struct SingleRecordEnv {
    cell: CellId,
    val: Value,
}

impl IrEnv for SingleRecordEnv {
    fn read_coord(&self, coord: CoordRef) -> (Value, lo_core::ProvenanceCone) {
        if coord.cell == self.cell && coord.lag == 0 {
            (
                self.val.clone(),
                lo_core::ProvenanceCone::from_cell(self.cell, 1),
            )
        } else {
            (Value::Unbound, lo_core::ProvenanceCone::default())
        }
    }
}

/// Finds the minimal-cardinality subset of authorized scalar record pointers that separates
/// conflicting episodes so every equivalence bucket has at least one 100%-valid candidate graph.
///
/// Directly generalizes `choose_observations` while eliminating spurious correlates when
/// counterfactual shadow variations are included.
pub type MinimalGuardPolicy = (Vec<String>, Vec<(Vec<Value>, usize)>);

pub fn select_minimal_guard_pointers(
    candidate_pointers: &[String],
    episode_records: &[Value],
    valid_candidates_per_episode: &[BTreeSet<usize>],
) -> Option<MinimalGuardPolicy> {
    if episode_records.is_empty() {
        return None;
    }

    let n_ptr = candidate_pointers.len();
    // Try subsets in increasing cardinality `k = 0, 1, 2, ...` (Occam / MDL minimal guard set)
    for k in 0..=n_ptr.min(4) {
        let mut indices: Vec<usize> = (0..k).collect();
        loop {
            let chosen_ptrs: Vec<String> = indices
                .iter()
                .map(|&i| candidate_pointers[i].clone())
                .collect();

            let mut buckets: BTreeMap<String, (Vec<Value>, BTreeSet<usize>)> = BTreeMap::new();
            let mut consistent = true;

            for (rec, valid_ops) in episode_records
                .iter()
                .zip(valid_candidates_per_episode.iter())
            {
                if valid_ops.is_empty() {
                    consistent = false;
                    break;
                }
                let key: Vec<Value> = chosen_ptrs
                    .iter()
                    .map(|p| rec.get_pointer(p).cloned().unwrap_or(Value::Unbound))
                    .collect();
                let key_id = serde_json::to_string(&key).unwrap_or_default();

                match buckets.get_mut(&key_id) {
                    None => {
                        buckets.insert(key_id, (key, valid_ops.clone()));
                    }
                    Some((_, common)) => {
                        let inter: BTreeSet<usize> =
                            common.intersection(valid_ops).copied().collect();
                        if inter.is_empty() {
                            consistent = false;
                            break;
                        }
                        *common = inter;
                    }
                }
            }

            if consistent {
                let policy: Vec<(Vec<Value>, usize)> = buckets
                    .into_values()
                    .map(|(k_vals, set)| (k_vals, *set.iter().next().unwrap()))
                    .collect();
                return Some((chosen_ptrs, policy));
            }

            // Advance combination `indices`
            if k == 0 {
                break;
            }
            let mut pos = k;
            while pos > 0 {
                pos -= 1;
                if indices[pos] < n_ptr - (k - pos) {
                    indices[pos] += 1;
                    for j in (pos + 1)..k {
                        indices[j] = indices[j - 1] + 1;
                    }
                    break;
                } else if pos == 0 {
                    pos = usize::MAX;
                    break;
                }
            }
            if pos == usize::MAX {
                break;
            }
        }
    }

    None
}

/// Explores candidate operator graphs inside an isolated `ShadowSpace` against a shadow
/// boundary device, eliminates spurious correlations, compiles a minimal-guard
/// `CrystallizedTree`, and registers it as a standalone `Maturity::Crystallized` operator!
#[allow(clippy::too_many_arguments)]
pub fn crystallize_in_shadow(
    live_space: &mut Space,
    caller: CallerId,
    fiber: FiberId,
    tutor: &mut dyn Tutor,
    source_cell: CellId,
    output_cell: CellId,
    target_device_name: &str,
    episodes: &[ShadowEpisode],
    ignored_data_pointers: &[&str],
    op_name: &str,
) -> Result<OpId, LoError> {
    let shadow = live_space.fork_shadow(caller, fiber)?;
    live_space.meter.tutor_calls += 1;

    let sample_inputs: Vec<Value> = episodes.iter().map(|e| e.input_record.clone()).collect();
    let candidates = tutor.propose_candidate_graphs(source_cell, &sample_inputs)?;
    if candidates.is_empty() {
        return Err(LoError::NotFound(
            "tutor proposed zero candidate graphs".into(),
        ));
    }

    // Collect authorized context pointers from shadow-attenuated records
    let mut ptr_set = BTreeSet::new();
    for ep in episodes {
        let attenuated = shadow
            .fibers
            .get(&fiber)
            .unwrap()
            .charter
            .facet
            .attenuate_value(&ep.input_record);
        for (p, _) in attenuated.flatten_scalar_paths() {
            if !ignored_data_pointers.contains(&p.as_str()) {
                ptr_set.insert(p);
            }
        }
    }
    let candidate_pointers: Vec<String> = ptr_set.into_iter().collect();

    // Test every `(episode, candidate_graph)` inside ShadowSpace against the shadow device replica
    let mut valid_per_ep: Vec<BTreeSet<usize>> = Vec::with_capacity(episodes.len());
    let mut shadow_probes = 0u64;

    for ep in episodes {
        let attenuated = shadow
            .fibers
            .get(&fiber)
            .unwrap()
            .charter
            .facet
            .attenuate_value(&ep.input_record);
        let env = SingleRecordEnv {
            cell: source_cell,
            val: attenuated,
        };
        let mut valid = BTreeSet::new();

        for (c_idx, graph) in candidates.iter().enumerate() {
            shadow_probes += 1;
            let (outs, _, _) = graph.eval(&env, None)?;
            let Some(cmd) = outs.first() else {
                continue;
            };
            // Fork a fresh shadow replica per probe so failed probes never pollute subsequent probes
            let Some(mut probe_dev) = shadow
                .devices
                .get(target_device_name)
                .and_then(|d| d.fork_shadow())
            else {
                return Err(LoError::DeviceError(format!(
                    "device {target_device_name} does not support ShadowSpace probing"
                )));
            };
            if let Ok(receipt) = probe_dev.execute(cmd) {
                if lo_core::values_agree(&receipt, &ep.expected_outcome, 1e-9) {
                    valid.insert(c_idx);
                }
            }
        }
        valid_per_ep.push(valid);
    }

    live_space.meter.shadow_probes += shadow_probes;
    live_space.meter.construction_ops += (candidates.len() as u64) * 8;

    let attenuated_records: Vec<Value> = episodes
        .iter()
        .map(|e| {
            shadow
                .fibers
                .get(&fiber)
                .unwrap()
                .charter
                .facet
                .attenuate_value(&e.input_record)
        })
        .collect();

    let (guard_ptrs, policy) =
        select_minimal_guard_pointers(&candidate_pointers, &attenuated_records, &valid_per_ep)
            .ok_or_else(|| {
                LoError::SingularConstraint(
                    "no authorized observation subset disambiguates all shadow episodes".into(),
                )
            })?;

    // Compile `(guard_ptrs, policy)` into a LuaJIT-style `CrystallizedTree` with linked side-fragments
    let mut fragments: Vec<CrystallizedTree> = Vec::new();
    for (idx, (guard_vals, chosen_cand)) in policy.into_iter().enumerate() {
        let guards: Vec<Guard> = guard_ptrs
            .iter()
            .zip(guard_vals)
            .map(|(ptr, expected)| Guard::RecordFieldEquals {
                coord: CoordRef::current(source_cell),
                pointer: ptr.clone(),
                expected,
            })
            .collect();
        let mut body = candidates[chosen_cand].clone();
        body.name = format!("{op_name}_frag_{idx}");
        fragments.push(CrystallizedTree::new(
            format!("{op_name}_frag_{idx}"),
            guards,
            body,
        ));
    }

    let mut iter = fragments.into_iter();
    let mut root = iter.next().unwrap();
    for branch in iter {
        root.link_side_branch(branch);
    }

    live_space.register_operator(
        caller,
        op_name,
        Maturity::Crystallized,
        OperatorBody::Guarded(root),
        vec![output_cell],
        Vec::new(),
    )
}

/// Appends a newly discovered side-branch onto an existing `Maturity::Crystallized` operator
/// when a novel context hits `SideExit` and is resolved—preserving 100% of existing fragments.
pub fn link_side_branch_to_crystallized(
    space: &mut Space,
    op_id: OpId,
    new_branch: CrystallizedTree,
) -> Result<(), LoError> {
    let entry = space
        .operators
        .get_mut(&op_id)
        .ok_or_else(|| LoError::NotFound(format!("{op_id}")))?;
    match &mut entry.body {
        OperatorBody::Guarded(tree) => {
            tree.link_side_branch(new_branch);
            space.meter.construction_ops += 12;
            let count = tree.fragment_count();
            let name = entry.name.clone();
            space.event_log.push(TraceEvent::OperatorCrystallized {
                op: op_id,
                name,
                fragments: count,
            });
            Ok(())
        }
        _ => Err(LoError::TypeError(
            "cannot link side-branch to non-guarded operator".into(),
        )),
    }
}

/// Explicitly records detachment of a heavy `Tutor` from `space`, proving subsequent
/// steady-state execution relies purely on crystallized native operators.
pub fn detach_tutor(space: &mut Space, tutor_name: &str) {
    space.event_log.push(TraceEvent::TutorDetached {
        tutor_name: tutor_name.to_string(),
    });
}
