# PE0-B Rust Foundation Implementation Plan

> **For agentic workers:** Use the applicable Superpowers execution and TDD workflow, one bounded task at a time. This plan is **proposed**, pending PE0-D review and separate PE0-B authorization. No task authorizes a commit.

**Goal:** Create a reproducible Rust skeleton with no poker logic.

**Architecture:** One library crate at repository root; logical modules arrive in later phases. An optional CLI binary is deferred until an experiment needs it. No services or database.

**Tech stack:** Rust stable, edition 2024, Cargo, rustfmt, clippy, GitHub Actions on Windows and Linux. The exact stable toolchain release is selected and pinned in `rust-toolchain.toml` at authorization time after checking installed Rust and CI availability; this plan does not guess a release.

**Spec:** [PE0-D design validation](../reviews/pe0-d-design-validation.md), [architecture](../architecture/technical-architecture.md).

## Global constraints

- Preserve existing documentation and user changes. Use one root package named `study-poker-engine` (`study_poker_engine` library).
- Pin the Rust toolchain to a concrete `major.minor.patch` with `rustfmt` and `clippy`; record `rustc -Vv` and `cargo -V` in the evidence packet. Commit `Cargo.lock` once created for reproducible CLI/research builds.
- No external crate until a specific PE2+ need, license, source and version are reviewed. `std` only for PE0-B and PE1.
- Normal development and CI use `cargo test --locked`, `cargo fmt --all -- --check`, and `cargo clippy --all-targets --locked -- -D warnings`. `cargo check --all-targets --locked` is a separate compile check. CI runs each once per change, with no GPU or paid service.
- Windows PowerShell examples use `cargo.exe` when shell resolution requires it; paths and tests must work on Windows and Linux. A local toolchain install or network download requires separate authorization.
- Evidence: source SHA, toolchain, commands/results, dependency/license inventory, failures and reviewer notes in a durable versioned record; do not rely on Temp output.

## Review focus

- Rust absent or wrong pinned version: stop and report installation requirement; do not silently use another toolchain.
- Lockfile absent or stale: `--locked` must fail until corrected intentionally.
- Windows/Linux path case differences: CI must exercise both platforms.
- Unexpected dependency or binary: reject the skeleton scope.
- Doc links or status suggesting approval: check manually against PE0-D gates.

## Task 1: Minimal package and smoke test

**Files:** create `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs`; do not add poker modules.

**Interface:** library exposes only a temporary smoke-level public constant or function sufficient for an integration test; remove it when PE1 replaces the smoke surface. Prefer a private unit test in `src/lib.rs` so no temporary public API is needed.

- [ ] Verify Git status and read the approved PE0-D decision record.
- [ ] Choose and record one installed/available stable Rust patch version, then create the exact four files. `Cargo.toml`: edition `2024`, no dependencies, package `publish = false`; `rust-toolchain.toml`: pinned channel plus rustfmt/clippy.
- [ ] Write a smoke test asserting a deterministic constant expression and run `cargo test --locked` to confirm it executes. The test checks build/test plumbing only.
- [ ] Run format, clippy and check commands from Global constraints; record exit codes and full relevant errors.
- [ ] Review `git diff` and untracked files; stop for review.

## Task 2: CI and developer instructions

**Files:** create `.github/workflows/ci.yml`; create or update root `README.md` only if needed for exact commands and scope. Keep `docs/` untouched unless a link correction is necessary.

- [ ] Add a Windows and Linux matrix using the pinned toolchain and locked dependencies; run the four commands in Global constraints. No cache/action dependency without version and provenance review.
- [ ] Document Windows PowerShell and POSIX invocation, offline scope, toolchain install prerequisite, and the evidence record location.
- [ ] Verify the workflow YAML parses and local commands still pass. CI evidence is required after the workflow runs remotely; local success does not claim CI success.
- [ ] Inspect exact diff, dependency tree and status; stop for independent review and owner acceptance.

## Acceptance

Root library builds and tests under the pinned toolchain on Windows and Linux; format/clippy/check pass; lockfile is committed after separate owner authorization; no poker logic, external dependency, service, or application integration was added. A failed CI platform remains an explicit open gate.
