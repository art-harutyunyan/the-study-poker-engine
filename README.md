# The Study Poker Engine

Rust poker mathematics for The Study's post-session tournament analysis and coaching
platform: **The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine**.

## Project status

[PROJECT_STATUS.md](PROJECT_STATUS.md) is the authoritative current checkpoint,
capability/acceptance index, regression/CI evidence and next dependencies.
The [audit remediation register](docs/plans/audit-remediation.md) tracks findings
and proposed closure work. Dated reviews retain historical evidence.

Implemented foundations include cards/combinations/blockers, exact ranking,
bounded HU preflop equity, restricted HU game/utility, CFR research and independent
policy-value/best-response diagnostics. Production exact equity uses the accepted
direct seven-card evaluator; the subset reference remains available.

Complete genuine payoff data and an independently accepted genuine HU strategy
are outstanding. Native generator preparation has synthetic verification, not
genuine generation/scaling acceptance. Public range execution permits at most one
compatible positive-weight opponent combination.

## Product boundary

Rust owns poker mathematics, counterfactual models and future validated strategic
analysis. Equity is not strategic EV; research output is not production advice.
PokerCoachApp retains users, upload/parsing, observed reconstruction/HandLedger,
decision extraction, jobs, persistence and presentation/training workflows.

Engineering MVP means the restricted two-occupied-seat equal-stack, no-ante,
no-rake/bounty/ICM push/fold game plus accepted genuine solver quality. It remains
incomplete. Product MVP means useful validated coaching for an evidence-selected
family of real tournament decisions. A separately scoped application applicability
study can proceed in parallel; full multiplayer GTO is not automatically required.
Restricted HU does not establish support for unequal stacks, antes, full-table
folded-to-blinds contexts, multiway/postflop or monetary tournament utility.

## Development and verification

Use existing Rust **1.100.1**, edition **2024**, the root library and tracked
Cargo.lock. [AGENTS.md](AGENTS.md) specifies ordinary targets, mandatory five-card
census, formatting/Clippy/compilation commands and review/authorization rules.
Task approval includes routine debugging and proportionate rechecking; expensive
new mathematical work needs concrete separate authorization.
Do not change the environment or CI platforms. Git publication is owner-controlled.

## Developer equity calculator

Syntax: `equity-calculator [--json] P1_CARD1 P1_CARD2 P2_CARD1 P2_CARD2`,
or `--help` alone. Cards use uppercase ranks `23456789TJQKA` and lowercase
suits `cdhs`; all four must be distinct. Class labels/ranges are unsupported.

One exact-card matchup per valid release invocation uses the existing 115-second
cooperative deadline/cancellation interface. Debug permits help/validation but
rejects genuine calculation. No retries, batch, parallelism, range expansion,
interactive cancellation handler or hard process resource limits.
Further Codex calculations require concrete authorization; the historical smoke
allowance is consumed. Buildable tooling is not generator execution permission.

Output includes holdings, W/L/T counts/percentages, showdown equities, board count
and API calculation time. Equity credits half the ties; win percentage does not.
Human percentages have four decimals; JSON retains numeric precision and is a
developer format, not a production contract. Failures publish no successful result.
Calculation time excludes compilation, startup, parsing and formatting/output.
See [PE3/CLI acceptance](docs/reviews/pe3-final-acceptance.md).

## Governing documents

- [PRD](docs/PRD/poker-engine-prd.md): product requirements.
- [Architecture](docs/architecture/technical-architecture.md): ownership and design.
- [Roadmap](docs/plans/implementation-roadmap.md): sequencing and dependencies.
- [Mathematical specification](docs/specifications/mathematical-specification.md)
  and [accepted ADRs](docs/decisions/README.md): conventions and requirements.
- [Original independent audit](docs/reviews/independent-audit-2026-12-11.md):
  unchanged assessment of the older revision.

Preserve complete-only results, typed unsupported/insufficient-context outcomes,
legal-information boundaries and independent evidence. Historical failed pilots
remain failed.
