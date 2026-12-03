# The Study Poker Engine — Project Instructions

## Product and ownership

This repository is a separate offline Rust engine for poker mathematics and
independently verified strategy research. PE0-B establishes infrastructure;
poker functionality requires later phase authorization.

`PokerCoachApp` is the existing The Study application. It owns GG hand-history
parsing, observed hand reconstruction, A1 decision extraction, A2 strategy
recommendation contracts, A3 applicability/source matching, future A4 grading,
and A5 Replayer integration. Do not rebuild the application inside this engine.
The intended boundary is offline output, separate review, then approved frozen
strategy references consumed by the application.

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
- Run `cargo test --locked`, `cargo fmt --all -- --check`,
  `cargo clippy --all-targets --locked -- -D warnings`, and
  `cargo check --all-targets --locked` at the required verification gate.
  Report actual results, limitations, and remote CI status honestly.
- Do not commit, push, merge, or deploy without authorization.

## Cross-repository work

When integration is explicitly authorized, verify whether `../PokerCoachApp`
exists and inspect its actual source contracts rather than assuming interfaces
from summaries. Do not copy its production code or modify it without authorization.
