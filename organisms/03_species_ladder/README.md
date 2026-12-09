# Organism 03 — The Species Emergence Ladder

## Falsifiable Thesis

Nature did not rewrite physics to move from reflexes to working memory and symbolic tool use; higher capabilities emerged by composing persistent temporal traces, consequence-quotiented braking, and boundary-coupled tool organs atop the **same underlying runtime substrate**.

**Organism 03** instantiates **three distinct organism blueprints** inside the **exact same `lo-kernel` physics** across three escalating cognitive & precision tiers (plus concurrent multi-`Fiber` isolation tests):

| Organism Blueprint | Active Kernel Primitives | Tier 1: Immediate Cue | Tier 2: Delayed Cue + Hazard Braking | Tier 3: `> 2^53` 64-Bit Sequence Handoff | Cross-Fiber Leakage |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **`ReflexOnly`** | Current cell read + fast reflex | **100.0%** | 33.3% *(chance)* (`0%` braking) | 0.0% | **0.0%** |
| **`MemoryAndPrediction`** | + Lagged `TemporalTrace` + `GovernanceGate` braking | **100.0%** | **100.0%** (`100%` braking) | 50.0% *(`f64` loses odd low bits above $2^{53}$)* | **0.0%** |
| **`CognitiveToolUser`** | + `ExactRegisterDevice` (`exact_alu64`) + `handoff_fiber` | **100.0%** | **100.0%** (`100%` braking) | **100.0%** *(bit-exact `i64` extrapolation)* | **0.0%** |

### Why Tier 3 Uses Base Integers $> 2^{53}$ (`18_000_000_000_000_100`)

IEEE-754 double-precision floats (`f64`) have 53 bits of significand ($2^{53} = 9,007,199,254,740,992$). Above $2^{53}$, `f64` cannot even represent odd integers (`x + 1.0 == x`). Any purely continuous floating-point network or smooth state-space model **provably collapses** on odd-stride arithmetic progressions at $1.8 \times 10^{16}$. By coupling its cognitive loop to a first-class `BoundaryDevice` (`ExactRegisterDevice`) across a mid-episode `handoff_fiber` transfer, `3_CognitiveToolUser` achieves **100.0% bit-exact extrapolation** with **0.0% cross-fiber interference**.

## Run & Verify

```bash
cargo run --release --bin lifeop -- demo species-ladder
```

Executable Rust source: [`crates/lo-cli/src/organisms.rs`](../../crates/lo-cli/src/organisms.rs) (`run_organism_03_species_ladder`).
