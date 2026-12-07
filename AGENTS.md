# The Study Poker Engine — Project Instructions

## Product and ownership

This repository contains The Study's Rust poker analysis engine. Use the existing
working Rust toolchain and standard development environment. Ubuntu is only a
potential future production deployment target, not a current implementation or
verification requirement. Do not investigate operating systems, alternative Rust
installations or deployment infrastructure, change the development environment,
or modify CI platform configuration. Implement only separately authorized milestones.

`PokerCoachApp` is the existing The Study application. It owns GG hand-history
parsing, observed hand reconstruction, A1 decision extraction, A2 strategy
recommendation contracts, A3 applicability/source matching, future A4 grading,
and A5 Replayer integration. Do not rebuild the application inside this engine.
The application also owns authentication, persistence, analysis-job orchestration
and presentation. The logical boundary is frontend -> application backend ->
callable Rust analysis -> structured results -> application. Rust owns poker
mathematics, counterfactual game/utility models, future solving, validated strategy
lookup and supported EV analysis. Preserve approved precomputed references;
not every uploaded hand requires a solver run. Do not select an HTTP framework,
database, queue or deployment topology without separate authorization.

## Source of truth

Read the relevant requirements before editing:

- [PRD](docs/PRD/poker-engine-prd.md)
- [Architecture](docs/architecture/technical-architecture.md)
- [Mathematical specification](docs/specifications/mathematical-specification.md)
- [Roadmap](docs/plans/implementation-roadmap.md)
- [ADR index](docs/decisions/README.md)
- Phase plans, including [PE0-B](docs/plans/pe0-b-bootstrap-plan.md) and
  [PE1](docs/plans/pe1-cards-combinations-plan.md)

Proposals are not approvals. Accepted ADRs record explicitly authorized
decisions; passing tests cannot accept an ADR or authorize the next phase.
Follow applicable global instructions and required skills alongside these
repository rules, with the user's explicit instructions taking precedence.

## Development and verification

- Implement one approved milestone/task at a time and respect its phase gate.
- Preserve user changes and existing contracts. Avoid unrelated refactoring.
- Use deterministic behavior, focused tests for new functionality, and the
  applicable test-first workflow. Independently verify mathematical results;
  tests that reuse the implementation are insufficient evidence of correctness.
- Do not silently alter poker assumptions or numerical conventions. Never claim
  a HU model directly supports 8-max tournament decisions, or automatically
  promote research artifacts to production strategy sources.
- Use the root library, edition 2024 and pinned Rust 1.100.1. PE0-B/PE1 use only
  the standard library; keep `Cargo.lock` tracked and `/target/` ignored.
- Run the explicitly selected bounded mathematical regression targets in README,
  `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, and
  `cargo check --all-targets --locked` at the required verification gate.
  Report actual results, limitations, and remote CI status honestly.
- Do not commit, push, merge, or deploy without authorization.

## Current PE3 gate

PE3 remains incomplete. Actual bounded public-range verification, qualified D01
latency, D02 component measurements, D03 conditional uncached eligibility, D04
durable evidence and independent review/owner acceptance remain applicable.
Historical acceptance counts do not certify the current checkpoint.

T01 executable binding, native artifact/directory leases, Microsoft investigation
tasks and discontinued PowerShell-wrapper gates are superseded, not passed. Do
not rebuild or execute equivalent workloads. Mixed legacy harnesses retain
mathematical assertions and independent reference algorithms where extraction
would require a larger rewrite; their retired launch adapters are not authorized
execution paths. Preserve complete-only results, cancellation, deadlines and
workload budgets. Portable public-range verification preparation needs separate
authorization. Neither an early analysis interface nor PE4 is authorized.

## Cross-repository work

When integration is explicitly authorized, verify whether `../PokerCoachApp`
exists and inspect its actual source contracts rather than assuming interfaces
from summaries. Do not copy its production code or modify it without authorization.
