# The Study Poker Engine — Implementation Roadmap

**Version:** 1.0\
**Status:** Approved\
**Date:** December 7, 2026\
**Product owner:** Arthur Harutyunyan\
**Governing requirements:** Approved PRD v1.0\
**Companion architecture:** Technical Architecture v1.0

---

## 1. Roadmap Objective

Develop The Study Poker Engine incrementally into the analytical backend of The Study poker coaching platform.

The engine will progress from verified foundational poker mathematics toward reliable analysis of real tournament decisions.

The roadmap deliberately begins with a restricted heads-up push/fold solver before expanding toward multi-player, deeper-stack and postflop capabilities.

Preserve existing PE0–PE9 phase identifiers and valid implemented functionality.

Do not restart completed phases.

## 2. Delivery Milestones

### Milestone A — Mathematical Foundation

Phases PE0–PE3.

Deliver:

- Rust project foundation.
- Card and combination representation.
- Blocker calculations.
- Hand evaluator.
- Exact heads-up equity.
- Weighted opponent-range foundation.
- Independent mathematical verification.

### Milestone B — Engineering MVP

Phases PE4–PE6.

Deliver:

- Restricted heads-up push/fold game.
- Correct terminal chip utility.
- Expected-value calculations.
- Vanilla CFR solver.
- Independently verified strategies.
- Defined solver-quality evidence.

The engineering MVP is not a complete tournament solver. Its genuine solver-quality acceptance remains outstanding; preserve ADR-0007 criteria without treating CI as acceptance.

### Milestone C — First Product-Facing MVP

Phases PE7–PE9, subject to measured feasibility and separately approved coverage. Parallel applicability discovery may start earlier. A complete multiplayer GTO solver is not automatically a prerequisite for a useful validated decision family.

Deliver:

- Analysis of explicitly supported real tournament situations.
- Validated strategies.
- Decision-quality evaluation.
- Structured Rust analysis results.
- Backend integration.
- Hand Replayer analysis presentation.

### Milestone D — Advanced Product Capabilities

Future separately approved phases.

Progressively introduce:

- Broader preflop analysis.
- Deeper-stack decisions.
- Multi-player decision families.
- Postflop analysis.
- Tournament utility models.
- ICM and bounty considerations.
- Advanced mistake detection.
- Personalized learning capabilities.

## 3. Current Project Status and remaining dependencies

[PROJECT_STATUS](../../PROJECT_STATUS.md) is the authoritative current checkpoint,
acceptance/capability index and CI evidence. This roadmap defines sequencing;
dated PE3-R1–R5 checklists below are historical phase requirements, not a direction
to repeat completed work. Preserve accepted PE0–PE5 and PE6 component milestones.

The following post-audit sequence is planning, not implementation or execution
permission. Each technical task needs its own concrete approval. See the
[audit remediation register](audit-remediation.md) for closure criteria.

| Order | Remaining work | Dependency / gate |
| --- | --- | --- |
| 1 | P2.6 native generator preparation | Bounded P2.6-B implementation/synthetic review complete; owner review pending |
| 2 | PE-AUD-01 documentation/governance alignment | This task; independent documentation review and owner disposition |
| 3 | AUD-01 probability interoperability | Focused downstream representation design; no genuine source required |
| 4 | AUD-04 Kuhn BR verification enhancement | Reuse existing final average; independent finite response oracle and predeclared bound |
| 5 | AUD-05 targeted independent evaluator checks | Fill actual independent direct-path gaps before complete generation; do not repeat B1/B2 |
| 6 | Bounded native generator verification/scaling | P2.6 acceptance, evaluator evidence, actual failure/recovery accounting; separately approved genuine/scaling envelope |
| 7 | Complete genuine canonical source | Measured feasibility, conservative consumption/recovery, complete coverage, independent selected counts and provenance |
| 8 | Efficient immutable payoff consumer | Actual source identity, validated configuration/scaling, economical lookup and measured traversal; separate permanent math/runtime/experiment limits (AUD-03) |
| 9 | Complete general-path verification | AUD-01 and shared immutable model; nonconstant baseline, both legal BRs and independent terminal checks |
| 10 | Genuine solver experiments / Engineering MVP acceptance | Complete source/consumer, full verification, numerical uncertainty and accepted ADR-0007 quality criteria/configurations; separately authorized trajectories and owner acceptance |

Orders 4 and 5 are independent and may move earlier under their own task scopes.
Order 9's complete nonconstant synthetic verification can follow order 3 before
full genuine generation; final genuine-source identity verification follows order 8.
Consumer design can begin before source completion; genuine feasibility claims cannot.
No increase of runtime constants or execution allowance follows from this table.

A separate parallel application-repository workstream studies actual imported
MTT decisions and normalized decision-time contexts, to select a useful validated
Product MVP family. It need not await PE6 completion. This engine task modifies
no application repository and claims no coverage percentage. Modeling, integration
and production promotion remain separately approved after applicability evidence.

## 4. PE0 — Foundation

### Objective

Establish the Rust repository and development foundations.

### Implemented capabilities

- Root Rust library.
- Pinned compiler and edition.
- Cargo configuration.
- Development conventions.
- Accepted foundation ADR.
- Existing CI and test infrastructure.

### Direction

Preserve the implemented foundation.

Do not repeat PE0 design or environment investigations.

## 5. PE1 — Cards and Combinations

### Objective

Establish correct mathematical card representations.

### Implemented capabilities

- Stable card identifiers.
- Card parsing and formatting.
- Deck masks.
- Exact combinations.
- Canonical 169 classes.
- Compatibility and blocker logic.

### Acceptance foundation

- Exactly 52 cards.
- Exactly 1,326 unordered combinations.
- Exactly 169 classes.
- Correct 6/4/12 combination counts.
- Reversible and deterministic representations.
- Independent compatibility and blocker verification.

### Direction

Preserve the existing implementation and accepted card conventions.

Modify only when a verified defect or approved future capability requires it.

## 6. PE2 — Hand Evaluator

### Objective

Establish reliable hand-strength evaluation.

### Implemented capabilities

- Five-card evaluation.
- Six-card evaluation.
- Seven-card evaluation.
- Best-five selection.
- Category and kicker comparison.
- Ties and invalid input handling.
- Independent reference evaluation.

### Acceptance foundation

- Exhaustive 2,598,960-hand five-card category census.
- Known mathematical category counts.
- Hand-computed fixtures.
- Independent differential verification.
- Edge-case coverage.

### Direction

Preserve the evaluator and its complete mathematical regression coverage.

Do not remove the exhaustive census from normal verification.

## 7. PE3 — Equity Engine

### Objective

Deliver independently verified exact heads-up fixed-combination equity and blocker-conditioned fixed-Hero weighted opponent-range equity.

### Current scope

The initial equity engine supports exact preflop heads-up showdown calculations.

Public weighted-range execution remains bounded to at most one compatible positive-weight opponent combination.

Larger execution scopes require separate validation.

### Existing work

Preserve:

- Exact board enumeration.
- Win/loss/tie counters.
- Half-credit tie handling.
- Equity conservation.
- Weighted range validation.
- Blocker-conditioned normalization.
- Typed errors.
- Cancellation and deadline controls.
- Explicit workload budgets.
- Complete-only result publication.
- Independent mathematical oracle implementations.

Historical successful fixed-pair calculations, actual asymmetric swap evidence and independent full-reference comparison remain relevant within their documented limitations.

### PE3-R1 — Final cleanup and documentation alignment

Complete the independently identified cleanup corrections:

- Restore exhaustive evaluator census coverage.
- Align active product documentation with approved PRD v1.0.
- Establish consistent product ownership and development priorities.
- Correct obsolete active roadmap status labels.
- Resolve contradictory verification instructions.
- Preserve accepted mathematical decisions.
- Preserve historical results and their classifications.

Acceptance:

- Production poker mathematics unchanged.
- Approved product documents aligned.
- Applicable mathematical regressions pass.
- No important cleanup findings remain.

### PE3-R2 — Bounded public-range verification preparation

Prepare a minimal, proportionate verification approach for the existing public range-equity API.

Use preserved mathematical fixtures and explicit workload budgets.

Retain independent expected results and complete-result checks.

Define the precise verification workload, resource limits and applicable measurement boundary.

Do not reintroduce discontinued process-supervision infrastructure or previously blocked execution paths.

Acceptance:

- Exact verification inputs and expected results established.
- Applicable calculation limits and success criteria defined.
- Independent review completed.
- Separate execution authorization obtained before genuine expensive verification.

### PE3-R3 — Public-range verification

Under a separately approved bounded execution scope, establish an actual complete public range-equity result.

Verify:

- Correct input conditioning.
- Correct compatible positive-weight count.
- Correct public API delegation.
- Complete numerical results.
- Expected equity against independent evidence.
- Relevant conservation and normalization properties.
- Appropriate error handling.
- Relevant resource observations.

The initial representative fixture remains bounded to one compatible positive opponent.

A successful one-opponent integration result does not establish larger real range-execution capability.

### PE3-R4 — Performance and resource acceptance

Complete applicable approved performance requirements.

Preserve D01–D04:

- D01: Representative bounded-request latency criterion of 20 seconds, using an explicitly approved mapping of the historical measurement boundary.
- D02: Targeted validation, board-enumeration and seven-card evaluator measurements.
- D03: Conditional uncached eligibility.
- D04: Proportionate durable evidence custody and recoverability.

Do not silently convert historical fixed-pair timings into current public-range results.

Use existing evidence where applicable.

Do not introduce caching solely to complete the phase if uncached operation satisfies the accepted scope.

### PE3-R5 — Final acceptance

Review the completed phase against:

- Exact equity semantics.
- Independent mathematical correctness.
- Range validation and conditioning.
- Actual bounded public-range integration.
- Complete-result guarantees.
- Applicable performance requirements.
- Reproducibility and durable evidence.
- Current regression verification.
- Independent review.

The product owner must explicitly accept PE3 before PE4 implementation begins.

Historical acceptance counts remain historical.

Discontinued Windows-specific requirements are superseded, not passed.

## 8. PE4 — Heads-Up Game and Utilities

### Objective

Implement the first counterfactual poker game and establish correct strategic utility calculations.

### Dependency

Accepted PE3 and separately approved PE4 game-model ADR.

### PE4.1 — Game contract

Approve the exact initial game:

- Two occupied seats.
- Equal pre-hand starting stacks.
- Integer chips.
- SB and BB.
- No ante, rake, bounty or ICM.
- SB fold or shove.
- BB fold or call following a shove.
- Compatible private-card chance law.
- All-in showdown following a call.

Define exact utility, action and accounting conventions.

### PE4.2 — Game configuration and state

Implement the smallest required typed game configuration and state representation.

Validate:

- Stack configuration.
- Blind values.
- Seats.
- Positions.
- Legal state transitions.

Reject unsupported configurations.

### PE4.3 — Betting and terminal accounting

Implement:

- Blind posting.
- Fold outcomes.
- Shove accounting.
- Call accounting.
- Uncontested pot awards.
- Showdown pot handling.
- Relevant returned contributions.

Verify chip conservation and hand-computed terminal outcomes.

### PE4.4 — Showdown utility

Integrate approved equity calculations into expected showdown utility.

Establish:

- Correct net utility.
- Tie handling.
- Probability-weighted outcomes.
- Zero-sum conservation.

### PE4.5 — Chance and information boundaries

Implement and verify:

- Uniform compatible private-hand deals.
- Correct probability normalization.
- Legitimate player information.
- Conditional opponent distributions.

The acting player's decisions must not depend on hidden opponent cards.

### PE4.6 — Independent fixed-policy verification

Provide direct-form expected-value calculations independent of future CFR traversal.

Verify terminal payoffs, fixed-policy values and blocker-conditioned posterior calculations.

### Exit criteria

- Approved game contract.
- Correct legal action tree.
- Independently verified chip accounting.
- Correct expected utilities.
- Correct chance distribution.
- No hidden-information leakage.
- Mathematical regressions pass.
- Independent review and owner acceptance.

No CFR implementation is included in PE4.

## 9. PE5 — Vanilla CFR

### Objective

Implement mathematically correct strategy solving for the approved HU game.

### Dependency

Accepted PE4 and separately approved CFR mathematical conventions.

### PE5.1 — CFR conventions

Approve:

- Information-set identity.
- Chance reach.
- Player reach.
- Counterfactual value calculation.
- Regret update conventions.
- Regret matching.
- Average-strategy weighting.
- Update order.
- Numerical representation.

Do not leave algorithm-critical conventions implicit.

### PE5.2 — Regret and policy mathematics

Implement focused regret-matching and strategy-accumulation functionality.

Verify hand-computed update cases.

### PE5.3 — Toy-game solver

Implement and verify CFR using a mathematically understood toy game such as Kuhn poker.

Validate:

- Information-set traversal.
- Chance probabilities.
- Regret accumulation.
- Average strategy.
- Expected values.
- Applicable known equilibrium behavior.

### PE5.4 — HU game integration

Integrate the verified CFR components with the accepted PE4 game model.

Evaluate the computational feasibility of repeated equity and payoff operations before running large workloads.

Any required cache, symmetry or approximation design must be separately justified and approved.

### PE5.5 — Strategy results

Produce:

- Current strategy.
- Average strategy.
- Action frequencies.
- Available expected values.
- Iteration diagnostics.
- Relevant model and numerical metadata.

Results remain research-only pending independent quality verification.

### Exit criteria

- Approved CFR conventions implemented.
- Analytic and toy-game tests pass.
- HU game integration functions correctly within the approved scope.
- Strategies remain normalized and legal.
- No hidden-information leakage.
- Numerical limitations understood.
- Independent review and owner acceptance.

Passing PE5 does not establish production strategy quality.

## 10. PE6 — Independent Solver Verification

### Objective

Independently establish the quality of the initial HU solver.

### Dependency

Accepted PE5.

### PE6.1 — Independent policy-value calculation

Verify average-strategy values using a calculation path independent of CFR traversal.

### PE6.2 — Best-response verification

Implement legal-information best responses.

Verify each player's best response without access to unavailable private information.

### PE6.3 — Solver-quality criteria

Approve before candidate acceptance experiments:

- NashConv or applicable exploitability convention.
- Utility units.
- Numerical tolerance.
- Error budget.
- Required quality threshold.
- Representative game configurations.
- Computational budget.

### PE6.4 — Bounded solver experiments

Evaluate representative approved game configurations.

Record:

- Game and solver version.
- Average strategy.
- Best-response values.
- Solver-quality measurements.
- Numerical limitations.
- Relevant performance.

### PE6.5 — Independent comparisons

Compare with matching-model external or independent mathematical evidence where applicable.

Do not compare incompatible game trees as if their strategic results were interchangeable.

### PE6.6 — Engineering MVP acceptance

Establish:

- Verified mathematical foundations.
- Verified game and utility model.
- Verified CFR implementation.
- Independent quality evidence.
- Reproducible strategies.
- Explicit model limitations.

### Exit criteria

Independent solver-quality evidence meets the predeclared requirements.

Product owner approves the restricted HU engineering MVP.

No claim of general 8-max MTT support follows.

## 11. PE7 — Conditional Multi-Player Tournament Research

### Objective

Expand the verified game foundation toward real supported MTT decision families.

### Dependency

New multiplayer model implementation requires accepted PE6 and explicit product-coverage and feasibility approval. Read-only applicability discovery and normalized-context design are a separate parallel workstream and need not wait for PE6 acceptance.

### PE7.1 — Product coverage selection

Inspect actual imported GG tournament decisions.

Determine which short-stack situations offer meaningful initial product value.

Assess:

- Decision-family frequency.
- Seat counts.
- Stack profiles.
- Positions.
- Antes.
- Action history.
- Applicable tournament context.

Set a product-coverage target based on observed data.

Do not invent a required coverage percentage in advance.

### PE7.2 — Initial three-player model

Approve a precisely defined three-player game.

Address:

- Joint compatible private-card distributions.
- Additional action histories.
- Multiple callers.
- Chip accounting.
- Side-pot rules where applicable.
- Information-set boundaries.
- Player-specific utilities.

### PE7.3 — Multi-player mathematical validation

Independently verify:

- Card removal.
- Chance normalization.
- Contribution accounting.
- Terminal payouts.
- Information restrictions.
- Applicable expected utilities.

### PE7.4 — Multi-player strategy solving

Select and approve appropriate solver methods and quality criteria for the defined game.

Do not assume two-player convergence or exploitability guarantees automatically apply.

### PE7.5 — Feasibility and expansion decision

Measure relevant computation requirements and strategic quality.

Decide whether to:

- Expand to additional seats.
- Narrow supported game models.
- Introduce justified mathematical optimization.
- Use another independently validated and rights-cleared reference approach.

Expansion to real six-handed and eight-handed scenarios requires explicit approval.

### Exit criteria

A precisely defined target tournament decision family has independently verified analytical capabilities, acceptable quality and demonstrated product applicability.

Multi-player expansion is conditional on actual feasibility.

## 12. PE8 — Versioned Strategy Generation

### Objective

Create validated, reusable strategy sources for supported poker models.

### Dependency

Appropriate independently verified game and solver capabilities.

### PE8.1 — Integration contract inspection

Inspect actual PokerCoachApp A1/A2/A3 contracts before selecting the concrete reference schema.

### PE8.2 — Strategy representation

Define:

- Model identity.
- Scenario identity.
- Information-set or node identity.
- Exact combination or approved class representation.
- Available action and sizing definitions.
- Frequencies.
- Action values where supported.
- Quality metadata.
- Provenance and limitations.

### PE8.3 — Strategy generation

Generate bounded, reviewable strategy results for explicitly approved configurations.

### PE8.4 — Strategy validation

Verify:

- Completeness.
- Probability normalization.
- Legal action distributions.
- Model applicability.
- Numerical quality.
- Reproducibility.
- Data provenance and rights.

### PE8.5 — Approval and versioning

Separate research results from approved production strategies.

Establish appropriate versioning and approval records.

### PE8.6 — Strategy lookup foundation

Establish the ability to identify applicable validated strategies without requiring a new solver run for every request.

The concrete storage implementation remains a separately approved design decision.

### Exit criteria

Validated strategy results exist for the explicitly approved product use cases, with sufficient evidence and compatibility information for subsequent integration.

Production promotion remains an explicit approval decision.

## 13. PE9 — The Study Integration

### Objective

Connect verified Rust analytical capabilities to actual application workflows.

### Dependency

Appropriate verified engine capabilities and explicit integration authorization.

### PE9.1 — Analysis contract

Inspect the existing application contracts and define the structured request/response interface.

Establish:

- Decision identity.
- Required context.
- Supported analytical capabilities.
- Model identity.
- Error and unsupported outcomes.
- Versioning.
- Provenance and limitations.

Select the concrete communication implementation only when required.

### PE9.2 — Engine analysis interface

Expose approved engine capabilities through a callable analytical boundary.

Keep transport concerns separate from core mathematics.

### PE9.3 — Application backend integration

Integrate normalized decision extraction with engine analysis requests.

Associate results with the correct tournament, hand and decision.

Preserve the existing application parser and observed-hand accounting.

### PE9.4 — Decision-quality evaluation

Define and approve:

- Actual-action evaluation.
- Alternative action values.
- EV-loss conventions.
- Mixed-strategy interpretation.
- Grading thresholds.
- Numerical uncertainty treatment.

Implement supported poker-specific evaluation in Rust.

### PE9.5 — Hand Replayer integration

Present supported analytical results through the existing Replayer.

Display:

- Actual action.
- Recommended alternatives.
- Applicable equity.
- Action frequencies.
- EV loss.
- Decision grade.
- Relevant limitations.

Do not generate frontend-only strategy recommendations.

### PE9.6 — End-to-end product verification

Verify:

- Correct hand-history processing.
- Correct decision-time context.
- Correct model applicability.
- Correct analytical results.
- Correct persistence and association.
- Correct UI presentation.
- Honest unsupported outcomes.
- No future-information leakage.

### PE9.7 — Product-facing MVP acceptance

Review actual imported tournament coverage and learning usefulness.

Obtain explicit product-owner acceptance.

The product-facing MVP must provide reliable analysis of the supported scenarios, not pretend to analyze every tournament decision.

## 14. Optional Early Analysis Integration

After PE3 acceptance, the owner may authorize a small integration milestone exposing already verified equity functionality.

Its objective would be validating the communication boundary between The Study backend and the Rust engine.

Possible deliverables:

- Minimal structured equity request.
- Structured equity response.
- Supported error handling.
- One controlled application-to-engine integration fixture.

This milestone does not authorize:

- New solver functionality.
- Strategic decision grading.
- Full application integration.
- Deployment.
- Changes to PE4–PE6 sequencing without explicit approval.

It remains optional and requires a separate product decision.

## 15. Future Product Expansion

Following the initial product-facing MVP, define further phases according to measured product value and mathematical dependencies.

### Expanded equity

- Larger weighted ranges.
- Range-versus-range equity.
- Board-specific equity.
- Multi-player equity.
- Validated efficient computation.

### Expanded preflop analysis

- Raise first in.
- Calling opens.
- Three-bets.
- Four-bets.
- Reshoves.
- Squeezes.
- Additional stack profiles.
- Variable bet sizing.

### Postflop analysis

- Flop game models.
- Turn and river extensions.
- Range interaction.
- Relevant betting abstractions.
- Multi-street expected values.

### Tournament intelligence

- Ante-aware strategy.
- Unequal stacks.
- Main and side pots.
- ICM.
- Payout-sensitive utility.
- Bounty and special tournament formats.

### Player development intelligence

- Recurring mistake identification.
- Comparable EV-loss aggregation.
- Personalized training.
- Progress tracking.
- Validated learning recommendations.

Detailed phase identifiers and acceptance criteria will be established when these capabilities become active priorities.

## 16. Development Workflow

For each authorized task:

1. Identify the required poker or product capability.
2. Read the applicable approved specification.
3. Define a small implementation scope.
4. Establish independently derived expected behavior.
5. Add focused tests.
6. Implement the smallest appropriate change.
7. Run focused verification.
8. Run applicable mathematical regressions and static checks.
9. Conduct independent review.
10. Resolve substantive findings.
11. Obtain owner acceptance.

Tasks should produce usable capabilities or directly necessary verification evidence.

Do not introduce unnecessary documentation or infrastructure tasks.

## 17. Testing and Review Rules

Preserve existing mathematical regression coverage.

Include new mathematical test targets in the ordinary verification workflow.

Expensive calculations and solver experiments require appropriate explicit budgets.

Independent review must assess actual code, test definitions, mathematical assumptions and available execution evidence.

Distinguish:

- Implemented.
- Tested.
- Independently verified.
- Model accepted.
- Production approved.

No automated test result alone authorizes the next phase.

## 18. Scope Protection

Do not deviate from the approved product roadmap without explicit owner approval.

Specifically, do not introduce:

- Microsoft investigation tasks.
- Platform-specific executable verification.
- Operating-system investigations.
- WSL or alternative toolchain investigations.
- Hosting or deployment work.
- Speculative microservices.
- Unnecessary frameworks.
- Premature large-scale optimization.

Use the existing working development environment.

Ubuntu deployment remains a future separately authorized activity.

Any technical concern that materially affects the product must be explained in terms of its actual product impact and the smallest proportionate response.

## 19. Current Next Action

Follow [PROJECT_STATUS](../../PROJECT_STATUS.md) for the active task and checkpoint.
After this alignment and separate P2.6-B owner review, the recommended next
technical task is AUD-01 probability interoperability. Do not start it automatically.
Kuhn BR verification, independent evaluator checks and application applicability
study can be separately scheduled without waiting for complete generation.
Keep T01 discontinued and do not restart completed foundation phases.

## 20. Roadmap Approval

This roadmap preserves the incremental mathematical development approach established by the original PE0–PE9 plan.

It aligns that approach with the approved final product vision:

**The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine**

Approval establishes the development sequence.

It does not automatically authorize any pending implementation phase, calculation experiment, integration task, dependency installation, merge or deployment.

**Product-owner approval:** Approved by Arthur Harutyunyan — December 7, 2026.
