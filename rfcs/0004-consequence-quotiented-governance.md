# RFC 0004: Scale- & Clone-Invariant Consequence-Quotiented Governance

- **Status**: Implemented (`v0.1.0-alpha`)
- **Crates**: `lo-core`, `lo-kernel`

## Context & Problem

Multi-pathway biological and AI ensembles require an internal braking gate (analogous to the subthalamic nucleus `Hesitate` pause under conflict). However, standard variance or majority-vote gates fail under:
- **Clone / Synonym Injection**: Spawning 5 copies of one pathway artificially suppresses apparent variance.
- **Coordinate Rescaling**: Changing units from meters to millimeters scales raw L2 disagreement by $10^3$.

## Decision

1. **Equivalence Clustering Before Conflict Measurement**: `GovernanceGate::evaluate` clusters proposals within relative distance $\epsilon_{\text{cluster}}$ so duplicate clones collapse into a single cluster centroid $\mu_c$ (`duplicate_clone_ratio_drift == 0.0`).
2. **Dimensionless Consequence Ratio**: Conflict is measured as max inter-cluster L2 diameter divided by max cluster norm ($\rho \in [0, 2]$), achieving exact scale invariance across arbitrary positive unit multipliers (`unit_scale_1000x_ratio_drift < 1e-12`).
3. **Non-Averaging Lattice Join**: At the symbolic/discrete cell layer, `Value::join` never averages incompatible values; it constructs `Value::Conflict`, forcing explicit governance resolution.
