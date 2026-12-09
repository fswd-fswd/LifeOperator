# RFC 0001: Unified Transparent Operator IR (`lo-ir`)

- **Status**: Implemented (`v0.1.0-alpha`)
- **Crates**: `lo-ir`

## Context & Problem

If human-written rules are compiled into opaque native closures (`Box<dyn Fn>`), while adaptive learners live in separate deep-learning computation graphs (`torch.fx` / ONNX) and fast rules live in regex/decision tables, the runtime kernel is **blind**:
1. It cannot compute exact Jacobians across mixed human + learned commitments (`Promise`s).
2. It cannot verify whether an exploratory perturbation preserves upstream invariants before executing it.
3. Attempting black-box schema learning over arbitrary opaque functions triggers Drescher/BLOB combinatorial explosion.

## Decision

All differentiable promises, observable maps, and crystallized fast paths inside LifeOperator lower into two transparent data structures in `crates/lo-ir`:
1. **`OpGraph`**: Explicit DAG over `CoordRef(CellId, lag)` inputs with exact forward-mode dual-number differentiation (`OpGraph::eval_jacobian`), supporting `Affine`, `Mul`, `Tanh`, `Relu`, and smooth `Gate` nodes without external autodiff dependencies.
2. **`CrystallizedTree`**: Explicit guarded fast-path branches over RFC-6901 JSON pointers (`GuardOp::{Equals, NotEquals, NumericRange}`) terminating in either `TreeEval::FastHit` or `TreeEval::SideExit` (supporting online incremental extension via `link_side_branch`).

## Open Extensions (`M1–M2`)
- Reverse-mode adjoint pass on `OpGraph` when output arity $m \ll$ coordinate dimension $n$ ($n > 1024$).
- Direct e-graph algebraic simplification pass (inspired by `egglog`) over `OpGraph` + `CrystallizedTree` before emission.
