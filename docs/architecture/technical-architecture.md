# The Study Poker Engine — Technical Architecture

**Version:** 1.0\
**Status:** Approved\
**Date:** December 7, 2026\
**Repository:** `the-study-poker-engine`\
**Consumer:** The Study / `PokerCoachApp`\
**Product owner:** Arthur Harutyunyan\
**Governing document:** The Study Poker Engine PRD v1.0

---

## 1. Architectural Objective

The Study Poker Engine is the computational and analytical core of The Study poker coaching platform.

The engine is responsible for poker mathematics, equity calculations, counterfactual game modeling, expected-value calculations, strategy solving and player decision analysis.

It must eventually provide structured analytical results to The Study through a backend communication interface.

The architecture must support incremental development, beginning with a restricted heads-up push/fold game and progressively expanding toward real multi-player MTT analysis.

The initial implementation must remain deliberately bounded without unnecessarily restricting the long-term capabilities of the engine.

## 2. System Architecture

### 2.1 Logical architecture

```
The Study Frontend
        ↕
The Study Backend
        ↕
Rust Poker Engine
```

The Study frontend communicates with the application backend.

The backend prepares normalized poker decision contexts and submits analysis requests to the Rust Poker Engine.

The engine validates the requests, performs supported calculations and returns structured analytical results.

The application backend stores those results and delivers them to the frontend.

### 2.2 Application boundaries

| Component | Responsibilities |
|---|---|
| Frontend | User experience, uploads, Replayer, strategy visualization, training and development interfaces |
| Application backend | Authentication, parsing, reconstruction, decision extraction, job orchestration, persistence and communication |
| Rust Poker Engine | Poker mathematics, equity, game models, EV, strategy computation and decision analysis |
| Application storage | Users, tournaments, hands, analytical results and learning history |
| Strategy storage | Versioned, validated and applicable strategy references |

These are logical responsibilities, not a requirement to introduce separate infrastructure services.

The concrete integration protocol, database technology and deployment topology remain future implementation decisions.

## 3. Engine Architecture

The engine should remain a modular Rust library with a future callable analysis interface.

### 3.1 Logical layers

```
              Analysis Interface
                      |
              Decision Analysis
                 /          \
         Strategy Solver   Strategy Lookup
                 \          /
              Game and Utility Model
                      |
               Equity and Ranges
                      |
                Hand Evaluator
                      |
              Cards and Combos
```

Independent mathematical verification supports each applicable layer.

### 3.2 Architectural principles

- Mathematical functionality must be independently testable.
- Lower-level modules must not depend on higher-level analysis modules.
- Poker mathematics must not depend on transport protocols or frontend presentation.
- Game-specific assumptions must remain explicit.
- Validated results must remain distinguishable from research outputs.
- Unsupported scenarios must produce explicit outcomes.
- New modules should be introduced only when required by an approved development phase.
- Avoid speculative abstractions and unnecessary framework dependencies.

## 4. Repository Structure

Preserve the accepted single-root Rust library architecture.

Retain the existing pinned compiler, edition, Cargo configuration and dependency conventions.

The following represents the conceptual target module structure. Future modules are introduced incrementally and their exact file names are determined during their authorized implementation tasks.

```
the-study-poker-engine/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── src/
│   ├── lib.rs
│   ├── cards.rs
│   ├── combos.rs
│   ├── evaluator.rs
│   ├── equity.rs
│   ├── ranges.rs
│   ├── game/
│   ├── utility/
│   ├── solver/
│   ├── strategy/
│   └── analysis/
├── tests/
├── docs/
├── README.md
└── AGENTS.md
```

The conceptual structure does not authorize creating empty modules, moving existing files or refactoring working code prematurely.

Additional crates require a demonstrated technical need and separate approval.

## 5. Cards and Combinations

### 5.1 Responsibilities

The card and combination modules provide the foundational mathematical representations used throughout the engine.

They are responsible for:

- Stable card identifiers.
- Rank and suit representation.
- Card parsing and formatting.
- Deck masks.
- Duplicate-card detection.
- Exact two-card combinations.
- Canonical 169-class representation.
- Card compatibility and blockers.

### 5.2 Mathematical invariants

Preserve the accepted conventions established in the mathematical specification and ADRs:

- 52 distinct cards.
- 1,326 exact unordered two-card combinations.
- 169 canonical starting-hand classes.
- Six combinations per pocket-pair class.
- Four combinations per suited class.
- Twelve combinations per offsuit class.

Exact combinations are the mathematical representation used for blocker-aware calculations.

Class-level representations must not silently replace exact-combination probabilities.

### 5.3 Development status

Implemented.

No replacement or redesign is required unless an independently verified defect or approved future requirement justifies a change.

## 6. Hand Evaluator

### 6.1 Responsibilities

The evaluator determines the relative strength of valid poker hands.

It supports:

- Five-card evaluation.
- Six-card evaluation.
- Seven-card evaluation.
- Standard NLHE hand categories.
- Kicker comparison.
- Ties.
- Best-five selection.
- Invalid-card and duplicate-card detection.

### 6.2 Verification

Preserve:

- Exhaustive five-card category census.
- Known hand-strength fixtures.
- Independent reference evaluator.
- Differential comparison tests.
- Edge-case coverage.

The exhaustive census covers all 2,598,960 five-card combinations.

It is a core mathematical regression test and must remain part of normal verification.

### 6.3 Development status

Implemented.

Future optimization must preserve the accepted ranking semantics and independent correctness evidence.

## 7. Equity and Range Engine

### 7.1 Responsibilities

The equity module determines showdown probabilities and expected pot share under explicitly defined mathematical assumptions.

The initial scope includes:

- Exact heads-up preflop fixed-combination equity.
- Valid board enumeration.
- Win, loss and tie counting.
- Equity conservation.
- Cancellation and deadline handling.
- Complete-only result publication.

Two compatible exact preflop holdings leave 48 available cards and 1,712,304 legal five-card boards.

### 7.2 Weighted range equity

The range module provides:

- Weighted exact opponent combinations.
- Source-weight validation.
- Blocker-conditioned filtering.
- Probability normalization.
- Deterministic aggregation.
- Explicit execution budgets.

The current PE3 public calculation scope permits at most one compatible positive-weight opponent combination.

The mathematical range representation may support larger inventories, but this must not be confused with a verified larger execution scope.

### 7.3 Future equity capabilities

Future authorized phases may introduce:

- Larger hand-versus-range workloads.
- Range-versus-range equity.
- Flop, turn and river equity.
- Known dead-card conditioning.
- Multi-player equity.
- Validated approximations.

Each capability requires appropriate mathematical and performance verification.

### 7.4 Exact and approximate calculations

Exact equity must be explicitly distinguished from sampled or otherwise approximate equity.

Approximate methods must provide appropriate uncertainty evidence and must be validated against tractable exact cases.

### 7.5 Result contract

A successful equity result must identify its mathematical domain and calculation method.

Incomplete, cancelled or failed calculations must never be represented as complete exact results.

### 7.6 Development status

Implemented within the bounded PE3 scope.

Scoped PE3 is owner-accepted. See [PROJECT_STATUS](../../PROJECT_STATUS.md) for current acceptance and implementation evidence; this architecture does not maintain a competing chronological status.

## 8. Game Model

### 8.1 Architectural role

The game model represents the counterfactual poker situations required to calculate strategic expected values and solve strategies.

It is distinct from the application's observed-hand reconstruction.

The existing PokerCoachApp HandLedger reconstructs what happened.

The engine game model represents what could happen under the supported game rules and available actions.

### 8.2 Initial supported game

The first game model is exactly two-player NLHE push/fold:

- Two occupied seats.
- Small blind/button and big blind.
- Equal positive pre-hand stacks.
- Integer-chip accounting.
- Starting stack S greater than BB, with BB greater than SB.
- No ante.
- No rake.
- No bounty.
- No payout adjustment or ICM.
- Uniform compatible private-card deals.
- No postflop betting.

The initial action tree is:

```
SB
├── Fold → Terminal
└── Shove
    └── BB
        ├── Fold → Terminal
        └── Call → All-in showdown
```

The exact game contract and accounting conventions are governed by the mathematical specification and the separately approved PE4 ADR.

### 8.3 Game-state representation

The game model should represent the information required by its supported rules:

- Seats and positions.
- Starting and remaining stacks.
- Posted blinds.
- Contributions.
- Public action history.
- Acting player.
- Legal actions.
- Terminal state.
- Relevant information-set identity.

Do not implement a complete general-purpose NLHE betting engine during PE4.

### 8.4 Future extensibility

Future game models may add:

- Additional players.
- Unequal stacks.
- Antes.
- Additional betting actions.
- Main and side pots.
- Multiple betting streets.
- Variable bet sizes.
- Tournament-specific utilities.

The initial model should preserve reusable mathematical components without prematurely implementing these extensions.

## 9. Utility and Expected-Value Model

### 9.1 Responsibilities

The utility model determines the value of terminal outcomes and supports strategic expected-value calculations.

It must distinguish:

- Gross pot awards.
- Returned unmatched contributions.
- Net chip profit or loss.
- Expected showdown utility.
- Strategic action value.

### 9.2 Initial utility convention

The initial model uses chip EV.

Terminal utility is measured as final stack minus pre-hand starting stack.

For the initial two-player game with no rake or external payouts, terminal utilities must sum to zero.

Tie handling and any applicable integer-chip conventions must follow approved mathematical requirements.

### 9.3 Conditional action values

The value of a decision must account for:

- The acting player's legitimate information.
- Compatible opponent holdings.
- Relevant opponent action probabilities.
- The applicable game tree.
- Terminal utility expectations.

The solver must not use the opponent's actual hidden holding to choose a strategy.

### 9.4 Independent verification

Implement an independent direct-form expected-value calculation for the initial binary HU game.

It must not depend on the CFR traversal as its only calculation method.

Use hand-computed payoff cases and fixed-policy fixtures to validate the game and utility implementations.

### 9.5 Future utilities

Future phases may introduce:

- Multi-player chip EV.
- ICM.
- Tournament monetary utility.
- Bounty-adjusted utility.
- Satellite-specific utility.

These are separate models with distinct assumptions and units.

## 10. Strategy Solver

### 10.1 Initial algorithm

The initial solver uses vanilla Counterfactual Regret Minimization.

The implementation must follow the approved mathematical specification and PE5 ADR.

The solver architecture should account for:

- Information sets.
- Chance reach.
- Player reach.
- Counterfactual values.
- Cumulative regrets.
- Regret matching.
- Current strategy.
- Own-reach-weighted average strategy.
- Deterministic update conventions.
- Numerical precision and iteration diagnostics.

### 10.2 Information boundaries

For the initial heads-up game:

- SB strategy depends only on SB private cards and public information.
- BB strategy depends only on BB private cards and public action history.
- BB's posterior over SB holdings depends on compatible combinations and the SB shove policy.

Enumerating both private hands internally does not authorize using hidden opponent cards in policy selection.

### 10.3 Solver verification sequence

The implementation must first establish correctness using:

1. Hand-computed regret and strategy fixtures.
2. Analytically understood toy games such as Kuhn poker.
3. Independent fixed-policy calculations.
4. The restricted HU poker model.
5. Independent best-response verification.

The solver must not be treated as trustworthy solely because it completes a number of iterations.

### 10.4 Future solver improvements

Potential future improvements include:

- CFR variants.
- Selective caching.
- Suit symmetry.
- Sampling.
- Parallel computation.
- Validated action abstractions.
- Other measured optimization approaches.

These must not be introduced without a demonstrated need and separate approval.

## 11. Independent Solver Verification

### 11.1 Responsibilities

The verification component assesses strategy quality independently of the solver's internal value calculation.

It must support:

- Independent fixed-policy values.
- Independent best responses.
- Information-set legality.
- Probability normalization.
- Utility conservation.
- Reproducibility.
- Numerical error assessment.
- Appropriate exploitability measurements.

### 11.2 Quality conventions

The precise exploitability convention and acceptance threshold must be defined before candidate acceptance experiments.

Distinguish:

- Individual unilateral improvement.
- NashConv.
- Any normalized two-player exploitability measure.
- Chip and big-blind units.

The reported quality threshold must be meaningful relative to uncertainty in the underlying equity and payoff calculations.

### 11.3 Multi-player limitation

The convergence and exploitability properties of two-player zero-sum games must not be automatically transferred to multi-player games.

Future multi-player solving requires separately reviewed quality criteria and interpretation.

## 12. Strategy Generation and Lookup

### 12.1 Strategy generation

The engine should be capable of generating versioned strategies for explicitly supported game configurations.

Generated results must identify:

- Game and model identity.
- Supported action tree.
- Strategy frequencies.
- Available action values.
- Algorithm and version.
- Numerical quality.
- Configuration and provenance.
- Applicable limitations.

### 12.2 Research and production distinction

Maintain two distinct states:

**Research result:** generated for evaluation and verification.

**Approved strategy source:** independently reviewed and explicitly accepted for a particular production use case.

Research outputs must not automatically become approved production strategies.

### 12.3 Strategy lookup

The future engine should support retrieving approved strategies applicable to an analysis request.

Applicability requires matching or an explicitly validated mapping of:

- Seat count.
- Positions.
- Stack profile.
- Blinds and antes.
- Action history.
- Action sizes.
- Game and utility assumptions.

Unsupported inputs must not be silently matched to an unrelated strategy.

### 12.4 Performance architecture

Use validated precomputed strategies when appropriate.

The system may eventually combine:

- On-demand equity calculations.
- Approved strategy lookup.
- Supported on-demand solving.

Do not require a complete solver execution for every imported hand.

No storage format, database or cache implementation is selected at this stage.

## 13. Decision Analysis

### 13.1 Responsibilities

The decision-analysis layer combines supported mathematical and strategic results to evaluate a player's actual action.

It should eventually provide:

- Relevant equity.
- Legal alternatives.
- Action-specific EV.
- Recommended strategies.
- Action frequencies.
- Estimated EV loss.
- Decision-quality classification.
- Supporting analytical facts.
- Model and numerical limitations.

### 13.2 Decision-time information

Strategic evaluation must use only information available when the player acted.

Future cards, subsequent actions and final showdown results must not influence the grading of the earlier decision.

Separate retrospective analysis may use observed outcomes when explicitly identified as such.

### 13.3 EV loss

The decision-analysis layer must use an approved, versioned EV-loss convention.

The reference value, actual action value, utility unit and uncertainty treatment must be explicit.

A low-frequency action must not automatically be classified as a mistake.

### 13.4 Grading

The future grading contract supports:

- Best.
- Good.
- Inaccuracy.
- Mistake.
- Major Mistake.

Grading thresholds require a separately approved specification.

The Rust engine provides the authoritative poker-specific evaluation.

The Study application manages the grading workflow, persistence and presentation.

### 13.5 Unsupported analysis

If a scenario cannot be reliably evaluated, return an explicit unsupported or insufficient-context result.

Unavailable analysis must never be represented as a valid zero EV loss or successful decision grade.

## 14. Analysis Interface

### 14.1 Interface boundary

The mathematical engine must remain usable independently of its future transport interface.

A callable analysis layer will translate structured requests into supported engine operations and return structured results.

Transport-specific logic must not be embedded in card, evaluator, equity or solver modules.

### 14.2 Conceptual request

Depending on the requested capability, an analysis request may identify:

- Decision identity.
- Poker game and model.
- Positions and seat count.
- Stack profile.
- Blind and ante structure.
- Cards and known board.
- Contributions and pot.
- Public action history.
- Actual player action.
- Relevant ranges or strategy references.
- Tournament context.

Exact field definitions remain deferred until the approved integration design.

### 14.3 Conceptual response

The response must support:

- Status.
- Decision identity.
- Capability and model identity.
- Engine and model version.
- Available mathematical results.
- Available strategic results.
- Decision-quality evaluation.
- Provenance.
- Limitations.
- Unsupported or insufficient-context reasons.

A successful equity-only response must not imply that strategic analysis was performed.

### 14.4 Error handling

Distinguish appropriate categories of:

- Invalid input.
- Unsupported model.
- Insufficient information.
- Resource-budget rejection.
- Cancellation.
- Deadline exceeded.
- Calculation failure.

Do not fabricate default analytical results after failures.

### 14.5 Contract governance

Before integration, inspect the actual PokerCoachApp A1, A2 and A3 contracts.

Establish a versioned compatibility contract with cross-repository fixtures and rejection tests.

Preserve existing A4 and A5 ownership boundaries.

API framework selection and transport implementation require separate integration authorization; see [PROJECT_STATUS](../../PROJECT_STATUS.md) for the active task.

## 15. Performance Architecture

### 15.1 Principle

Mathematical correctness precedes optimization, but computational feasibility must be assessed before expanding expensive workloads.

### 15.2 Equity computation

A complete ordered compatible HU private-hand inventory contains:

- 1,326 possible first-player combinations.
- 1,225 compatible second-player combinations.
- 1,624,350 ordered compatible pairs.

Enumerating every legal board independently for every pair implies approximately 2.78 trillion pair-board evaluations.

Recomputing this complete domain during every CFR iteration is not a feasible unexamined default.

Before large solver workloads, evaluate proportionate and independently validated equity-reuse approaches.

### 15.3 Measurement

Measure relevant components separately where practical:

- Input validation.
- Range conditioning.
- Board enumeration.
- Hand evaluation.
- Equity aggregation.
- Utility calculation.
- Solver computation.
- Complete analysis-request processing.

Do not use isolated kernel measurements as proof of end-to-end product performance.

### 15.4 Existing PE3 decisions

Preserve D01–D04:

- D01: 20-second criterion for the defined bounded representative requests, with a separately approved measurement-boundary mapping.
- D02: Targeted validation, enumeration and evaluator measurements.
- D03: Conditional uncached eligibility.
- D04: Proportionate durable evidence retention and recoverability.

These do not establish a universal production performance guarantee.

## 16. Testing Architecture

### 16.1 Test categories

| Test category | Purpose |
|---|---|
| Unit tests | Individual mathematical functions and typed errors |
| Exhaustive tests | Complete tractable mathematical domains |
| Differential tests | Independent implementation comparisons |
| Property and invariant tests | Conservation, compatibility and probability correctness |
| Analytic fixtures | Hand-computed results and known mathematical expectations |
| Solver-quality tests | Independent best response and convergence-related quality |
| Integration tests | Structured engine and application contract behavior |
| Performance tests | Measured computational cost and bounded workloads |

### 16.2 Normal regression coverage

Preserve all applicable mathematical regression targets, including the exhaustive evaluator census.

New mathematical test targets must be included in the normal verification workflow.

Retired infrastructure tests and separately controlled expensive experiments must not dictate ordinary regression execution.

### 16.3 Independent verification

Production calculations and independent reference calculations must remain logically separate.

Tests must not merely duplicate production assumptions without independent expectations.

### 16.4 Evidence

Important verification evidence must identify the source revision, input, model, relevant configuration, observed result and limitations.

Maintain sufficient evidence for independent review without unnecessary artifact-management frameworks.

## 17. Development Environment

Use the existing working Rust toolchain and standard development environment.

Preserve the current compiler pin and accepted Cargo configuration.

Prefer portable, maintainable Rust.

Ubuntu is a potential future production deployment target only.

Do not initiate:

- Operating-system investigations.
- WSL investigations.
- Alternative toolchain investigations.
- Microsoft-specific verification development.
- Deployment infrastructure implementation.
- Hosting investigations.

These require separate explicit product-owner authorization.

The current architecture is driven by poker functionality, not by a particular operating system.

## 18. Development and Architectural Governance

Each implementation task must have:

- A clear product or mathematical objective.
- Defined scope.
- Required tests.
- Acceptance criteria.
- Independent review.
- Relevant limitations.

Use the smallest implementation that satisfies the approved requirement.

Do not introduce new abstractions solely to anticipate unspecified future phases.

Preserve accepted ADRs and mathematical specifications unless explicitly superseded.

Discontinued platform-specific executable-binding and namespace-protection infrastructure must not be reintroduced as an active product requirement.

Maintain reasonable calculation controls without creating unrelated infrastructure-development tracks.

## 19. Architectural Evolution

| Phase | Architectural capability introduced |
|---|---|
| PE0 | Root Rust foundation |
| PE1 | Cards, combinations and blockers |
| PE2 | Independent hand evaluation |
| PE3 | Exact equity and weighted range foundation |
| PE4 | Restricted heads-up game and utility model |
| PE5 | Vanilla CFR solver |
| PE6 | Independent strategy verification |
| PE7 | Conditional multi-player models |
| PE8 | Validated strategy generation and lookup foundation |
| PE9 | Callable analysis and application integration |
| Future | Expanded decision families, postflop and tournament utilities |

An optional early interface milestone may expose verified equity capabilities following PE3 acceptance, subject to separate authorization.

This must not prematurely introduce unsupported strategy analysis.

## 20. Architectural Definition of Success

The architecture succeeds when independently verified poker capabilities can be expanded incrementally and consumed reliably by The Study.

The engine must remain:

- Mathematically correct.
- Independently verifiable.
- Model-aware.
- Extensible through measured product needs.
- Maintainable.
- Efficient enough for supported workloads.
- Independent of presentation logic.

The final logical product boundary is:

**The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine**

## 21. Approval

This architecture implements the product direction established by approved PRD v1.0.

It preserves existing accepted mathematical conventions and does not authorize changes to implemented poker algorithms.

Approval establishes the architectural direction only.

Individual implementation phases, concrete integration technologies, dependencies and deployment remain separately authorized.

**Product-owner approval:** Approved by Arthur Harutyunyan — December 7, 2026.
