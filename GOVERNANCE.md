# Project Governance & Architecture Stewardship

LifeOperator is an open-source research and systems project with two equally important goals that often pull in opposite directions if left unmanaged:

1. **Radical Interdisciplinary Openness**: Welcoming ideas, critiques, counterexamples, and experiments from operating systems, programming languages, evolutionary & developmental biology, neuroscience, control theory, and machine learning.
2. **Uncompromising Kernel Discipline**: Keeping the target-machine substrate (`lo-core`, `lo-ir`, `lo-kernel`) small, capability-safe, deterministic, and falsifiable — never allowing `main` to turn into an uncurated collection of ad-hoc heuristics or domain-specific opcodes.

This document defines how LifeOperator balances both.

---

## 1. The Three-Ring Architecture & Contribution Model

Every directory in this repository belongs to one of three stability rings with distinct review bars:

| Ring | Crates / Directories | Purpose | Merge & Review Bar |
| :--- | :--- | :--- | :--- |
| **Ring 0: Target-Machine Core** | `crates/lo-core`, `crates/lo-ir`, `crates/lo-kernel` | Capability tokens (`Charter`, `ConstructCap`, `ShadowTrialToken`), temporal traces, transactional `Promise` commit gates, `SpaceSnapshot`, `ReplayTape`, and `.lo` execution IR | **Strictest**: Requires a written RFC in [`rfcs/`](rfcs/), zero heavyweight dependencies, compile-time or kernel-enforced invariants, zero application-specific opcodes, and matched falsification tests. |
| **Ring 1: Constructors, Algebra & Bridges** | `crates/lo-constructors`, `crates/lo-evolve`, `crates/lo-lang`, `crates/lo-ffi`, `crates/lo-cuda`, `python/` | Non-omniscient developmental constructors (`LocalConstructorUnit`), commitment-nullspace SVD/`i128` solvers, `.lo` parser/decompiler, C-ABI & Python Tutor SDK, CUDA kernels | **High**: Must respect Ring 0 capability boundaries (`&JunctionView` + `&mut ConstructCap<'_>`, zero `&Space` backdoors), obey pre-execution `SynthesisBudget` ceilings, and pass negative-control tests (`0%` fake shortcut fabrication). |
| **Ring 2: Living Packages & Organisms** | `packages/`, `organisms/`, `docs/` | Modular `.lo` unit ecosystems, multi-day developmental sessions, falsifiable benchmarks, tutorials, and cross-disciplinary challenge suites | **Welcoming & Fast**: Encourages creative domain experiments, biological/control analogies, and adversarial stress tests without touching Ring 0 kernel Rust. |

---

## 2. How Decisions Are Made (Falsification Over Feature Polls)

LifeOperator is **not** governed by feature-request popularity polls. Architectural decisions follow three rules:

1. **Counterexamples Trump Opinions**: A 20-line reproducible test demonstrating a broken invariant, a silent corruption path, or a capability leak automatically overrides theoretical arguments and blocks releases until resolved or explicitly bounded in [`docs/non_claims.md`](docs/non_claims.md).
2. **Parsimony First**: If a proposed capability can be expressed in **Ring 2** (pure `.lo` units and userland `constructor` blocks) or **Ring 1** (a pluggable `LocalConstructorUnit` or external Python Tutor), it **must not** be added as a special-case opcode in **Ring 0**.
3. **Explicit Non-Claims**: Every new mechanism must state not only when it succeeds, but also the exact physical or information-theoretic boundary where it honestly refuses (`Err(LoError::CalibrationFailed)` or `ActReceipt::Hesitated`), verified by an automated negative control.

---

## 3. Roles & Stewardship

- **Lead Architect & BDFL (Alpha Phase)**: Gehua Weng (`wenggehua@westlake.edu.cn`, Westlake University) stewards Ring 0 architectural coherence, RFC approvals, and release cuts during the `0.x-alpha` phase.
- **Strict PR-Only `main` Policy**: All changes — including maintainer and coding-agent commits — land on `main` exclusively through Pull Requests passing the 3-OS CI suite (`ubuntu-latest`, `windows-latest`, `macos-latest`), never via direct pushes to `main` (enforced by GitHub branch protection with `enforce_admins: true` and `.githooks/pre-push`; see [`AGENTS.md`](AGENTS.md)).
- **Domain & Ring Maintainers**: Contributors who author sustained, high-craft contributions in Ring 1 (e.g., new non-omniscient constructors, formal verification, GPU kernels, language bindings) or Ring 2 (interdisciplinary `.lo` benchmark suites) may be invited as Ring Maintainers with review authority over their subsystem.
- **Research & Community Contributors**: Everyone who opens a reproducible falsification issue, contributes a `.lo` package/PR, or shapes an RFC through rigorous cross-disciplinary critique. All substantive contributions are credited in [`CHANGELOG.md`](CHANGELOG.md).

---

## 4. RFC Lifecycle for Ring 0 Changes

1. **Pre-RFC Discussion**: Open an [Architectural RFC Proposal](.github/ISSUE_TEMPLATE/01_rfc_proposal.md) or [Interdisciplinary Idea](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md) issue to align on the core tension before investing days of coding.
2. **Draft RFC PR**: Submit `rfcs/NNNN-short-title.md` specifying:
   - Core tension & why Ring 1 / Ring 2 cannot express it;
   - Exact mathematical & capability invariants;
   - Matched ablation / negative-control falsification test;
   - Dependency, performance, and `SpaceSnapshot` / `lo-ffi` compatibility impact.
3. **Review & Adversarial Audit**: Every Ring 0 RFC undergoes adversarial review specifically trying to break its invariants with trivial baselines or capability escapes.
4. **Implementation & Verification**: Merged only when CPU + CUDA (`sm_80`) tests, zero-warning `clippy`, `.lo` freeze round-trips, and multi-seed falsification reports pass cleanly.
