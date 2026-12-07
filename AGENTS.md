# The Study Poker Engine — Project Instructions

## Product source of truth

- [Approved PRD v1.0](docs/PRD/poker-engine-prd.md) establishes product objectives and scope.
- [Approved Technical Architecture v1.0](docs/architecture/technical-architecture.md) establishes architectural direction.
- [Approved Implementation Roadmap v1.0](docs/plans/implementation-roadmap.md) establishes development sequencing.
- The [mathematical specification](docs/specifications/mathematical-specification.md) and [accepted ADRs](docs/decisions/README.md) establish approved mathematical and implementation conventions.
- Read the applicable task/phase plan. Historical planning is not fresh authorization.
  Report material contradictions with accepted mathematics for owner review;
  do not silently change either approved document or mathematical convention.

Follow applicable global instructions and required skills. Explicit user
instructions take precedence; proposals and passing tests are not approvals.

## Product and ownership

The Study is an NLHE MTT analysis, coaching and player-development platform.
Its logical architecture is **The Study Frontend ↔ The Study Backend ↔ Rust Poker
Engine**. The backend sends normalized decision contexts; Rust returns structured
analytical results and explicit supported/unsupported/insufficient-context outcomes.

Rust owns poker mathematics, evaluation/equity/ranges, counterfactual game and
utility models, future solving/validated lookup, strategic EV, recommended actions
and frequencies, poker-specific decision evaluation, mistake identification and
estimated EV loss. Do not claim future capabilities are implemented or fabricate
unsupported analytical results. Equity is distinct from strategic EV.

`PokerCoachApp` retains authentication/users, upload/parsing, observed-hand
reconstruction and HandLedger, decision-context extraction, analysis-job
orchestration, persistence, grading workflows, presentation and training/development
workflows. Do not duplicate its parser or ledger or modify that repository without
authorization. Verify actual application contracts when integration is authorized.

The engineering MVP is the independently verified HU push/fold solver. The first
product MVP is reliable analysis of explicitly supported real tournament decisions;
long-term multi-player MTT preflop/postflop analysis is future scope. HU chip-EV
research is not complete tournament GTO. Research results require separate
production strategy approval. Preserve validated precomputed strategies alongside
feasible on-demand capabilities; every upload need not trigger a solve.

## Development discipline

- Implement one approved task at a time; preserve valid poker functionality and contracts.
- Follow established TDD and independent mathematical verification. Checks that
  reuse the implementation alone do not establish correctness.
- Keep changes proportionate; avoid unrelated refactoring, speculative abstractions,
  unapproved frameworks/dependencies and unapproved mathematical changes.
- Every implementation task must contribute directly to poker functionality,
  mathematical correctness, strategy quality, relevant performance, application
  integration or product maintainability. Do not initiate unrelated investigations
  or infrastructure-development tracks.
- Preserve the root library, pinned Rust 1.100.1, edition 2024, tracked `Cargo.lock`
  and `/target/` ignore rule. Use the existing working development environment.
- Do not investigate operating systems, Ubuntu, WSL, alternative Rust installations,
  Microsoft-specific infrastructure, hosting or deployment. Ubuntu is only a
  potential future deployment target. Do not change the development environment
  or CI platforms, matrix, shell, compiler/toolchain configuration or permissions.
- Do not start subsequent phases or treat tests as automatic phase acceptance.
- Do not stage, commit, push, merge or deploy without authorization.

## Ordinary mathematical verification

Inspect selected targets before execution; preserve independent expectations,
assertions, tolerances, complete-result requirements and workload budgets.
Include newly implemented mathematical test targets in the ordinary workflow
when introduced. Run the same applicable selection in CI and local verification:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

The exhaustive evaluator census is mandatory ordinary mathematical coverage.
Do not use ignored-test flags, retired supervisors, removed scripts, previously
blocked workloads, ignored benchmarks or genuine full-equity/solver experiments
without their separate authorization. Report actual checks and remote CI status;
if the existing environment blocks a check, report it without investigating
alternatives or installing software.

## Current phase and acceptance gate

PE0–PE2 are implemented. PE3 implementation and verification are complete within
approved scope; its final acceptance recommendation awaits external independent
review of committed acceptance changes, applicable successful CI and explicit
owner approval. Public range-equity execution permits at most one compatible positive-
weight opponent combination. PE4 is pending authorization; PE5–PE9 remain future
phases under their approval and feasibility gates. Preserve this sequencing.

The next implementation phase is **PE4: heads-up game and utilities**, after final
PE3 acceptance and separate owner authorization. Passing checks or an acceptance
recommendation does not authorize it. API/integration and genuine calculation or
measurement repetitions still require separate authorization.

PE3-R3 established one genuine conditioned public-range result. D01 representative
performance and its distinct historical/direct clocks, D02 targeted component
costs and D03 uncached acceptance are owner-approved within PE3 scope. D04 uses
the existing repository as primary evidence storage, project-lifetime retention
and tracked read-back; external artifacts are supplemental where committed
transcripts suffice. No independent backup or external-file recoverability is
claimed. Cooperative controls and narrow execution exceptions are not universal
hard-time/memory/output guarantees. See the [final assessment](docs/reviews/pe3-final-acceptance.md)
and [operational decisions](docs/reviews/pe3-operational-acceptance-decisions.md).
Historical counts remain historical; final owner acceptance is still outstanding.

T01, native artifact/namespace infrastructure, Microsoft investigations and retired
wrapper-specific gates are superseded, not passed. Keep the 12 removed files
absent and legacy launch paths disabled. Do not restore them, extract more legacy
harness code or introduce replacement process-supervision frameworks in alignment.
