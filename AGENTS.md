# LifeOperator Maintainer & Agent Operating Contract

This repository uses a **strict Pull Request workflow** for all changes — including work by the lead maintainer and coding agents.

## 1. Hard Branch Rule (Zero Direct Pushes to `main`)

- **Never commit or push directly to `main`.** `main` is protected both locally (`.githooks/pre-push`, enabled via `git config core.hooksPath .githooks`) and remotely on GitHub (`enforce_admins: true`, PR-only merges, required 3-OS CI status checks).
- Every change — Rust code, `.lo` packages, benchmarks, figures, or documentation — **must** be developed on a dedicated branch:
  - `feat/<short-topic>` for new capabilities or branches (`A1`, `B1`, etc.)
  - `fix/<short-topic>` for bug fixes or invariant/counterexample patches
  - `rfc/<NNNN-short-topic>` for Stratum-0 proposals in `rfcs/`
  - `docs/<short-topic>` or `chore/<short-topic>` for documentation, CI, or tooling updates
- Every commit **must** carry a DCO 1.1 sign-off (`git commit -s` as `Gehua Weng <wenggehua@westlake.edu.cn>` or the contributor's own identity).

## 2. Pre-PR Verification Checklist

Before pushing a branch and opening a Pull Request against `main`:

1. **Pure-English & Hygiene Audit**:
   - Zero Chinese/CJK characters anywhere in source, `.lo` files, SVGs, commit messages, PR descriptions, Issues, or GitHub Discussions.
   - Keep terminology strictly within physics/systems/developmental biology (`Unit`, `Junction`, `BudPocket`, `Cell`); avoid anatomical-skeleton metaphors or interactive HTML range inputs (`type="range"`).
   - All relative Markdown links resolve cleanly; author affiliation uses `Center for Interdisciplinary Studies (CIS), Westlake University`.
2. **Design & Scientific Guardrails**:
   - **Enum Zero-Growth Criterion**: Do not add domain-specific organ variants to `ReactiveObserveIr` or `ClosedLoopActionIr`; express new organs in `GraphEval` + `RuleProgram` / `.lo` userland.
   - **No Unverified Claims**: State unverified conjectures explicitly as hypotheses; all chart/table numbers must come directly from actual benchmark JSON outputs.
3. **Cluster Rust & `.lo` Suite (`westlake-a100`)**:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `cargo run --release -p lo-cli -- run packages/copresence_three_act`
   - `cargo run --release -p lo-cli -- freeze packages/copresence_three_act J_CAL`
   - `cargo run --release -p lo-cli -- bench --seed 20261209`
4. **Visuals**: Any modified SVG or HTML visualization must be rendered to PNG in a headless browser and visually inspected before pushing.

## 3. Opening & Merging the PR

- Push the feature branch to `origin`, open a Pull Request targeting `main` using `.github/PULL_REQUEST_TEMPLATE.md`, and merge only after GitHub Actions CI passes across `ubuntu-latest`, `windows-latest`, and `macos-latest`.
- After merging a PR, sync local Windows and `westlake-a100` `main` clones via `git fetch origin main && git reset --hard origin/main` (never `git push` from `westlake-a100`).
