# The Study Poker Engine

Rust poker mathematics and analysis for The Study coaching platform. Use the
existing working Rust toolchain and standard development environment. Ubuntu is
only a potential future production deployment target, not a current implementation
or verification requirement. This cleanup changes no development environment or
CI platform configuration.

## Product boundary

The intended logical flow is:

```text
The Study frontend -> application backend -> callable Rust analysis
                   -> structured results -> backend and visualization
```

The application owns authentication, GG hand-history upload/parsing, observed
hand reconstruction, normalized decision contexts, job orchestration, persistence
and UI/Replayer presentation. Do not duplicate its parser or ledger here.

The engine owns poker mathematics, evaluation, equity, counterfactual game and
utility models, future solving, validated strategy lookup, and supported EV and
decision-quality analysis with explicit limitations. Approved precomputed
strategies remain useful alongside on-demand calculations and, where measured
feasibility supports it, solving. An upload need not trigger a new solver run.
No API implementation, HTTP framework, database, queue or deployment topology
has been authorized by this cleanup.

## Current capabilities and phase gates

The root library implements cards, exact combinations, blockers, hand evaluation,
exact fixed-combo heads-up showdown equity with complete-only results and
cancellation/deadlines, and blocker-conditioned weighted opponent ranges. Public
range execution currently permits at most one positive compatible opponent combo
per request; broader range validation is separate from that execution budget.
Independent reference evaluators and equity algorithms remain in the test suite.

**PE3 is incomplete.** Actual bounded public-range verification, qualified
performance/resource measurements, durable reproducible evidence, independent
review and owner acceptance remain required. The historical 50/5/1/5 assessment
does not certify this checkpoint. See the
[current acceptance checklist](docs/reviews/pe3-acceptance-preparation.md).

Equity is not strategic EV. Heads-up chip-EV research does not establish complete
multiplayer tournament GTO advice, and research results are not automatically
approved production strategies.

The [roadmap](docs/plans/implementation-roadmap.md) retains PE0 foundation, PE1
cards/combinations, PE2 evaluation, PE3 equity, PE4 game/utilities, PE5 CFR, PE6
independent solver verification, PE7 conditional multiplayer research, PE8
versioned validated strategies and PE9 application integration. An optional early
analysis interface after PE3 needs separate approval and cannot delay PE4–PE6
without a product decision. PE4 and later implementation remain unauthorized.

## Development and bounded verification

Use the existing pinned **Rust 1.100.1**, edition 2024, with Cargo, rustfmt and
Clippy. Keep `Cargo.lock` tracked and `/target/` ignored. Use the existing installed
toolchain; do not install/update dependencies, inspect alternative installations,
investigate operating systems or deployment infrastructure, or reconfigure the
development environment as part of cleanup.

From the repository root, use these explicitly selected ordinary mathematical
regressions and static checks:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
```

These targets exclude mixed legacy supervisors and the exhaustive census target;
the ignored evaluator benchmark is not run. Do not add `--ignored` or run full
equity experiments without separate authorization. The
[CI workflow](.github/workflows/ci.yml) retains its existing Windows/Ubuntu matrix
and PowerShell shell, with exact compiler/Cargo version validation. Only its test
selection is narrowed to these bounded regressions. Remote CI remains unverified
until the changed workflow actually runs on GitHub.

The discontinued PowerShell/T01 files are removed. Six mixed legacy harness files
retain mathematical/reference and result-validation code because a larger
extraction is outside cleanup scope. Their launch entrypoints are retired; their
historical Windows controls are not current acceptance requirements. The smallest
next preparation task is a separately approved portable bounded public-range
verification adapter that preserves complete-only results and explicit budgets.

Start with the [PRD](docs/PRD/poker-engine-prd.md),
[architecture](docs/architecture/technical-architecture.md),
[mathematical specification](docs/specifications/mathematical-specification.md),
[accepted ADRs](docs/decisions/README.md) and [project instructions](AGENTS.md).
Contribute one authorized task at a time with independent mathematical review.
Commits, pushes, merges, deployment and later phases need authorization.
