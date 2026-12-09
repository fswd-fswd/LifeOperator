# Organism 01 — Living Tools (`ShadowSpace` Crystallization & Tutor Detachment)

## Falsifiable Thesis

Current AI tool stacks suffer from a binary trap:
- **Frozen code** executes in nanoseconds (`~3` ops) but shatters on distribution shift or new workflows.
- **LLM Agent loops** adapt to novel cases (`~10^5` ops/request) but never truly internalize experience into fast operational tissue — paying the full inference tax on the 10,000th identical request and risking irreversible live side effects when guessing.

**Organism 01** demonstrates the **Kawai–Ölveczky / Tracing-JIT developmental lifecycle** inside LifeOperator:
1. **Counterfactual Guard Extraction in `ShadowSpace`**: During early onboarding, historical exemplars carry a **100% spurious confounding attribute** (`/appearance/ink_color` correlates 1:1 with date format in historical samples). Without counterfactual probing, naive distillation latches onto `/appearance/ink_color` and drops to **`62.5%`** on third-party documents. By probing isolated counterfactual perturbations inside `ShadowSpace`, LifeOperator rejects `/appearance/ink_color` and extracts the minimal causal guard (`/issued_by/office` + `/stationery/edition`).
2. **Physical Tutor Detachment (`TutorSession::detach`)**: Once crystallized into a guarded `CrystallizedTree`, `session.detach(&mut space)` consumes the `Tutor` handle by value. Third-party callers invoke the living tool with **zero** post-detach Tutor calls (`100.0%` accuracy across unseen ink colors, `0` measured corrupt writes vs `13` on the naive baseline, `11.0` steady-state ops/request, model-estimated break-even at $n^* = 2.3$ requests including OOD recovery).
3. **Capability-Sealed Boundary Protection**: Even an exploratory probe inside the Tutor session cannot read `Sealed` cells (`signing_private_key`), verified at `sealed_secret_leaked = false`.
4. **Safe `Hesitate` Braking & Live Side-Branch Linking**: When an out-of-distribution office (`"Tokyo"`) arrives after detachment, the `CrystallizedTree` takes a `SideExit` and triggers `GovernanceVerdict::Hesitate` (**0** corrupt live writes). Re-attaching a brief Tutor session for `"Tokyo"` links a new side branch without invalidating existing fast paths (`100.0%` post-link accuracy).

## Run & Verify

```bash
cargo run --release --bin lifeop -- demo living-tools
```

Executable Rust source: [`crates/lo-cli/src/organisms.rs`](../../crates/lo-cli/src/organisms.rs) (`run_organism_01_living_tools`).
