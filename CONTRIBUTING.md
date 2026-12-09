# Contributing to LifeOperator

Welcome — and thank you for considering contributing to **LifeOperator**.

LifeOperator explores a foundational question that does not belong to any single department:

> *How can software be organized like a living, developing target machine — capable of growing local sensory and coordination circuits across module boundaries when genuine trouble arises — while preserving the hard isolation, transactional invariants, deterministic replay, and auditability that real systems engineering demands?*

Because that question sits at the junction of **operating systems, programming languages, developmental & evolutionary biology, neuroscience, control theory, and machine learning**, we explicitly welcome **both open-source builders and researchers from every discipline** — whether you write Rust every day or have never touched a systems kernel in your life.

---

## 1. An Open Invitation Across Disciplines

You do **not** need to be a Rust compiler hacker to make a first-class contribution here:

- **Evolutionary, Developmental & Systems Biologists**: Test or critique how biological principles (Gerhart–Kirschner facilitated variation, exaptation, homeostatic setpoints, regulatory intermediate taps, somatic selection, apoptosis) translate into computational mechanisms — or point out where our biological analogy breaks down!
- **Neuroscientists, Cognitive Scientists & Control Theorists**: Propose experiments or counterexamples around active sensing ("action as a sense organ"), efference copy, delay-window bounds ($d \le W$), sensorimotor grounding, and multi-timescale plasticity.
- **Operating Systems, Distributed Systems & Security Engineers**: Audit our capability boundaries (`Charter`, `ConstructCap`, `ShadowTrialToken`), transactional `Promise` commit gates, Chandy–Lamport consistent-cut snapshots (`SpaceSnapshot`), and deterministic replay (`ReplayTape`).
- **Programming Languages, Compilers & Formal Methods Researchers**: Scrutiny of the `.lo` target-machine language, `OpGraph` / `ReactiveObserveIr` / `ClosedLoopActionIr` semantics, `pin` vs. `follow` binding laws, and mechanized invariant proofs is deeply valued.
- **Machine Learning, RL & Robotics Engineers**: Connect external LLM/VLM/policy Tutors via [`python/lifeoperator`](python/lifeoperator) into `ShadowSpace` crystallization, or design smarter non-omniscient constructors under strict physical probe budgets.

---

## 2. Ways to Build & Collaborate *Without* Opening a Core Pull Request

Opening a Git Pull Request into this repository is **only one** way to participate — and often not the most natural one for researchers in other fields or teams building independent systems:

1. **Publish Out-of-Tree `.lo` Packages & Frozen Organs in Your Own Repo**: Write standalone `.lo` `Unit`s, `session.lo` experiments, or `lifeop freeze`-exported organs in your own GitHub/lab repository. Anyone can run or `mount` them directly with `lifeop` without merging into `LifeOperator` core.
2. **Build Out-of-Tree Rust Constructor Crates**: `LocalConstructorUnit` is a public trait operating purely on `(&JunctionView, &mut ConstructCap<'_>, &mut SynthesisBudget)`. You can develop, benchmark, and publish your own developmental algorithms (including solutions to **Open Constructor Challenge #1**) as an independent Cargo crate depending on `lo-kernel` + `lo-constructors`, and cite [`CITATION.cff`](CITATION.cff) in your paper.
3. **Embed via Python SDK or C-ABI (`liblo_ffi`)**: ML, RL, LLM-agent, and robotics groups can install [`python/`](python/) (`pip install ./python`) or link `liblo_ffi` directly inside their own codebase to use `ShadowSpace` crystallization and `Tutor` detachment out of tree.
4. **Zero-Git Cross-Disciplinary Critique (GitHub Discussions, Idea Issues & Direct Email)**: Biologists, neuroscientists, control theorists, and systems researchers can post natural-language thought experiments or critiques in **GitHub Discussions**, open an [**Interdisciplinary Idea**](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md) issue, or email **`wenggehua@westlake.edu.cn`** directly. When a conceptual critique inspires a new `.lo` benchmark or invariant fix, we credit you directly in [`CHANGELOG.md`](CHANGELOG.md) and academic acknowledgments.

---

## 3. Five Structured Upstream Contribution Lanes (Open Doors, Managed Core)

To keep LifeOperator **radically open to bold ideas** without letting `main` degenerate into an uncurated feature soup, contributions are organized into five clear lanes (see [`GOVERNANCE.md`](GOVERNANCE.md) for the full 3-ring stability model):

### Lane A — Interdisciplinary Ideas, Critiques & Thought Experiments *(No Rust Required)*
Open an [**Interdisciplinary Idea & Cross-Domain Hypothesis**](.github/ISSUE_TEMPLATE/04_interdisciplinary_idea.md) issue. State the phenomenon, the concrete prediction or failure mode it implies, and how we could falsify it. High-signal conceptual proposals are distilled into tracked `.lo` experiments or RFCs — never merged blindly into the kernel.

### Lane B — Falsification Counterexamples *(Highest Scientific Priority)*
Found a coordinate scaling, adversarial partner drift, capability leak, or budget corner case that defeats a claimed invariant? Open a [**Falsification Counterexample**](.github/ISSUE_TEMPLATE/03_falsification_counterexample.md) issue with a minimal seed, `.lo` script, or Rust/Python snippet. Verified counterexamples take priority over new features.

### Lane C — `.lo` Packages, Organisms & Open Constructor Challenges
Author standalone `.lo` packages under [`packages/`](packages/) or falsifiable organisms under [`organisms/`](organisms/) without modifying kernel internals.

- **Open Constructor Challenge #1 (Regime D — Multi-Wire Clock-Source Discovery)**:
  In [`packages/facilitated_two_day/02_shared_organ.lo`](packages/facilitated_two_day/02_shared_organ.lo), `b_entropy_bit` flips on every `b_slot_in` bus pulse (period 2, coprime to the 3-slot `BUSY / COLD / PRIMED` cycle). Our built-in `DevelopmentalConstructor` (`L1c`) clocks `EdgeToggle` on `safe_window_sense` transitions and therefore **honestly refuses** (`Err(LoError::CalibrationFailed)`), even though [`crates/lo-cli/src/flagship.rs`](crates/lo-cli/src/flagship.rs) proves a 1-bit flip-flop clocked on public `b_slot_in` pulses achieves `100%` yield. Can you write a general, non-omniscient `LocalConstructorUnit` (`&JunctionView` + `&mut ConstructCap<'_>` only, `0` hardcoded cell names, `<= 36` total physical actuations) that discovers *which* public wire at a multi-wire junction clocks a hidden periodic precondition without fabricating false shortcuts on pure noise?

### Lane D — Pluggable Constructors & External Tutors (`lo-constructors`, `python/`)
New `LocalConstructorUnit` implementations and Python FFI Tutors are welcome in Ring 1, provided they:
1. Operate strictly through `&JunctionView` and `&mut ConstructCap<'_>` (`0` `&Space` backdoors, `0` private cell access);
2. Obey the kernel-enforced pre-execution physical actuation ceiling (`SynthesisBudget`);
3. Include a negative/null regime proving `0%` fake shortcut fabrication when the target is genuinely unobservable.

### Lane E — Core Kernel & Target-Machine RFCs (`lo-core`, `lo-ir`, `lo-kernel`)
Changes to Ring 0 opcodes, capability tokens, transactional `Promise` semantics, or C-ABI signatures (`lo-ffi`) **must** begin with a concise RFC under [`rfcs/`](rfcs/) using the [**Architectural RFC Proposal**](.github/ISSUE_TEMPLATE/01_rfc_proposal.md) template before a large code PR is opened.

---

## 4. Our Four Non-Negotiable Engineering & Scientific Guardrails

1. **Every Claim Requires a Matched Ablation & Falsification Test**:
   Never add a mechanism whose test still passes when replaced by a constant, random coin-flip, or unprotected open-loop baseline.
2. **Invariants Must Be Enforced by the Kernel or Type System, Not Prose**:
   If constructors must not inspect shadow snapshots, wrap the snapshot in an opaque linear token (`ShadowTrialToken`). If physical probes are budgeted, enforce the ceiling in `lo-kernel` *before* execution.
3. **Keep Ring 0 Lean & Auditable**:
   `lo-core`, `lo-ir`, `lo-kernel`, and `lo-evolve` intentionally avoid heavyweight dependency trees (`serde` + `serde_json` only) so any researcher or engineer can audit the entire kernel in an afternoon.
4. **Repository Language Policy**:
   All code, comments, `.lo` packages, commit messages, Issues, and Pull Requests inside the repository are kept in **English** so the global research and open-source community can audit every line without barriers.

---

## 5. Legal Declarations, Dual Licensing & Provenance (`DCO 1.1`)

Clear legal and provenance hygiene protects every academic and industrial user of LifeOperator:

### 5.1 Dual-License Inbound = Outbound Declaration (`MIT OR Apache-2.0`)
LifeOperator is dual-licensed under the **MIT License** ([`LICENSE-MIT`](LICENSE-MIT)) and the **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE)), at the recipient's option.

> **Contribution Licensing Declaration**: Unless you explicitly state otherwise in writing at the time of submission, any contribution intentionally submitted for inclusion in LifeOperator by you (via Pull Request, patch, or issue attachment) shall be dual-licensed under **`MIT OR Apache-2.0`**, without any additional terms or conditions (incorporating the terms of Apache-2.0 Section 5 *Submission of Contributions* and Section 3 *Grant of Patent License*). You retain full copyright ownership of your original contributions.

### 5.2 Developer Certificate of Origin (`Signed-off-by`)
We do **not** require a bureaucratic copyright-assignment CLA. Instead, like the Linux kernel, Rust ecosystem projects, and CNCF repositories, we use the standard **Developer Certificate of Origin (DCO 1.1)** (<https://developercertificate.org/>).

Sign off every commit with `git commit -s`, which appends:

```text
Signed-off-by: Your Real Name <your.email@example.org>
```

By adding `Signed-off-by`, you certify that you wrote the contribution yourself or otherwise have the legal right to submit it under `MIT OR Apache-2.0`.

### 5.3 Third-Party & AI-Assisted Contribution Hygiene
- **No Incompatible Copyleft or Proprietary Code**: Never copy GPL, LGPL, AGPL, non-commercial, or proprietary snippets into LifeOperator.
- **Accountability for AI-Assisted Drafts**: If you use coding assistants while preparing a patch or experiment, **you remain 100% responsible** under DCO 1.1 for understanding every line, verifying clean-room license compatibility, and running the full falsification suite locally before opening a PR. Unverified, bulk-generated PRs that lack a falsifiable hypothesis will be closed respectfully to keep review bandwidth focused.

### 5.4 Scholarly Attribution & Credit
Science and open source thrive on generous, accurate credit. Substantive contributions across **all** lanes — including falsification counterexamples, biological/theoretical critiques that reshape an invariant, `.lo` organisms, and code PRs — are explicitly acknowledged in [`CHANGELOG.md`](CHANGELOG.md) release notes, and major research collaborations are invited for co-authorship or formal acknowledgment in associated academic publications (see [`CITATION.cff`](CITATION.cff)).

---

## 6. Pre-Submission Verification Checklist

Before opening a code Pull Request, run the full local verification suite:

```bash
# 1. Formatting & zero-warning lint check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# 2. Full workspace unit tests (capability boundaries, zero-budget gates, freeze round-trips)
cargo test --workspace

# 3. Flagship .lo sessions, standalone guest unit, organ inspection & static .lo freeze export
cargo run --release -p lo-cli -- run packages/flagship_emergence
cargo run --release -p lo-cli -- run packages/facilitated_two_day
cargo run --release -p lo-cli -- run packages/facilitated_two_day/07_independent_follower.lo
cargo run --release -p lo-cli -- inspect packages/facilitated_two_day
cargo run --release -p lo-cli -- freeze packages/facilitated_two_day J_SHARED --out target/frozen_j_shared.lo

# 4. Quantitative falsification benchmark suite
cargo run --release -p lo-cli -- bench --seed 20261209

# 5. Zero-dependency Python C-ABI SDK test
cargo build --release -p lo-ffi
python3 python/examples/custom_python_tutor.py
```

If your changes touch [`crates/lo-cuda`](crates/lo-cuda), also verify `cargo test --workspace --features cuda` and `cargo clippy --workspace --all-targets --features cuda -- -D warnings` on an NVIDIA Ampere+ (`sm_80`) GPU.

---

## 7. Contact

For research collaboration, cross-disciplinary discussions, or questions before opening an RFC:
- **Lead Author & Maintainer**: Gehua Weng (`wenggehua@westlake.edu.cn`), Westlake University
- **Security / Capability Boundary Reports**: See [`SECURITY.md`](SECURITY.md)
