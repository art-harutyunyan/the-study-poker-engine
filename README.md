# The Study Poker Engine

The Rust analytical backend of **The Study**, a poker analysis, coaching and
player-development platform focused primarily on NLHE multi-table tournaments.

## Product boundary

```text
The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine
```

The application backend sends normalized poker decision contexts to the engine;
the engine returns structured analytical results with explicit limitations.
The application owns authentication, upload/parsing, observed-hand reconstruction,
HandLedger, context extraction, job orchestration, persistence, grading workflows
and presentation. Do not duplicate its parser or ledger in Rust.

The engine's future capabilities include counterfactual games and utilities,
strategic EV, solving, validated strategy lookup, recommended actions/frequencies,
poker-specific decision evaluation, mistake identification and estimated EV loss.
These are future capabilities, not claims about today's implementation. Equity
is distinct from strategic EV. Unsupported and insufficient-context outcomes
must be explicit; analytical results must not be fabricated. Approved precomputed
strategies remain valid alongside feasible on-demand calculations and solving.

## Current implementation and milestones

PE0–PE2 are implemented: Rust foundation, cards/combinations/blockers, and exact
five-, six- and seven-card evaluation. PE3 implements exact heads-up fixed-combo
showdown equity and blocker-conditioned weighted opponent ranges, with typed
errors, cancellation/deadlines, explicit budgets and complete-only results.
**Public range-equity execution remains bounded to at most one compatible
positive-weight opponent combination.** Larger range representations do not
establish verified larger execution capability.

**PE3 implementation and verification are complete within the approved bounded
scope.** Final acceptance is recommended pending external independent review of
the committed final acceptance changes, successful applicable CI and explicit
owner approval. Historical acceptance counts are not current certification. See the
[active PE3 checklist](docs/plans/pe3-equity-plan.md#active-product-completion-checklist).

The engineering MVP remains an independently verified HU push/fold solver.
The first product-facing MVP is reliable analysis of explicitly supported real
tournament decisions. The long-term objective is comprehensive multi-player MTT
analysis, including broader preflop and postflop capabilities. Initial HU chip-EV
research does not establish complete tournament GTO advice or production strategies.

The approved progression is PE0 foundation → PE1 cards/combinations → PE2 evaluator
→ PE3 equity → PE4 game/utilities → PE5 vanilla CFR → PE6 independent solver
verification → PE7 conditional multi-player research → PE8 validated strategies
→ PE9 The Study integration. PE4 is pending authorization; PE5–PE9 are future
phases under their applicable approval and feasibility gates. An optional early
interface after PE3 acceptance needs separate approval and must not displace
PE4–PE6 without a product decision.

## Development and mathematical verification

Use the existing working development environment and pinned **Rust 1.100.1**,
edition 2024, with Cargo, rustfmt and Clippy. Preserve `Cargo.lock` and `/target/`
ignore rules. Do not investigate operating systems, alternative Rust installations,
Microsoft infrastructure, hosting or deployment, or change the environment or CI
platform configuration. Ubuntu is only a potential future deployment target.

Run from the repository root:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
```

The ordinary suite includes the exhaustive **2,598,960-hand five-card census**
and independent differential checks. Add newly implemented mathematical test
targets to the ordinary regression workflow when introduced. Never weaken
assertions or tolerances. The selection excludes retired supervisor targets;
the ignored benchmark remains ignored. Do not use ignored-test flags or run
genuine full-equity/solver experiments without separate authorization.
The [CI workflow](.github/workflows/ci.yml) retains its existing platforms, matrix,
shell and compiler checks. Remote CI for this diff is not yet verified.

## Authoritative documents and next gate

- [Approved PRD v1.0](docs/PRD/poker-engine-prd.md): product objectives and scope.
- [Approved Technical Architecture v1.0](docs/architecture/technical-architecture.md): architecture and ownership.
- [Approved Implementation Roadmap v1.0](docs/plans/implementation-roadmap.md): sequencing and current phase status.
- [Mathematical specification](docs/specifications/mathematical-specification.md) and [accepted ADRs](docs/decisions/README.md): mathematical and implementation conventions.
- [AGENTS.md](AGENTS.md): development instructions.

The next implementation phase is **PE4: heads-up game and utilities**, only after
final PE3 acceptance and separate explicit authorization. D01's representative
20-second criterion and request-specific timing mapping, D02 targeted component
measurements and D03 uncached operation are accepted within their bounded scope.
D04 is supported under the owner-approved repository evidence policy and tracked
read-back; no independent backup or external-file recoverability is claimed.
Cooperative controls do not guarantee forced termination or memory/output caps;
documented execution exceptions remain workload-specific. Discontinued T01 and
Windows-specific supplemental gates are superseded, not passed; their retained
legacy launch paths remain disabled. Genuine calculation execution, API work,
PE4, staging, commits, pushes, merge and deployment require separate authorization.
