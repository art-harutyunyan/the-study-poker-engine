# The Study Poker Engine — Product Requirements Document

**Version:** 1.0\
**Status:** Approved\
**Date:** December 7, 2026\
**Product:** The Study\
**Component:** The Study Poker Engine\
**Repository:** `the-study-poker-engine`\
**Consumer application:** `PokerCoachApp`\
**Implementation language:** Rust\
**Product owner:** Arthur Harutyunyan

---

# 1. Executive Summary

The Study is a professional poker analysis, education and player-development platform focused primarily on Multi-Table Tournament (MTT) No-Limit Hold'em.

The platform enables poker players to upload completed tournament hand histories, understand the quality of their decisions, identify strategic mistakes, receive mathematically supported recommendations and improve their long-term performance.

The Study Poker Engine is the computational and analytical core of the platform.

It is an independently developed Rust application responsible for poker mathematics, equity calculations, game modeling, expected-value calculations, strategy solving and decision-quality analysis.

The engine will communicate with The Study through a structured backend integration.

The final product should allow a player to upload a tournament and receive meaningful, mathematically supported analysis of their decisions without manually reviewing every hand using external poker tools.

The engine will be implemented incrementally, beginning with mathematically verified heads-up push/fold analysis and expanding toward comprehensive multi-player tournament analysis.

The initial heads-up implementation is an engineering milestone, not the final product.

---

# 2. Product Vision

## 2.1 Vision statement

Build an intelligent poker coaching platform that helps tournament players understand not only what decisions they made, but whether those decisions were strategically correct, why alternative actions may be preferable, and how they can improve.

The Study should transform raw tournament hand histories into actionable poker knowledge.

## 2.2 Long-term product capabilities

The completed product should support:

- Automated tournament hand-history analysis.
- Hand and range equity calculations.
- Position-aware strategy evaluation.
- Stack-depth-aware recommendations.
- Preflop decision analysis.
- Postflop decision analysis.
- Multi-player tournament analysis.
- Expected-value analysis.
- Strategic mistake identification.
- Decision-quality grading.
- Recommended actions and bet sizes.
- Mixed-strategy frequencies.
- Estimated EV loss.
- Tournament-specific strategic adjustments.
- ICM and payout-aware analysis.
- Bounty tournament analysis.
- Player leak identification.
- Personalized training.
- Long-term player development tracking.

These capabilities represent the long-term product direction. They are not all requirements of the initial implementation milestone.

## 2.3 Product principles

The Study must prioritize:

1. Mathematical correctness.
2. Strategic accuracy.
3. Honest analysis limitations.
4. Practical usefulness to poker players.
5. Understandable recommendations.
6. Reproducible analytical results.
7. Incremental and independently verified implementation.
8. Maintainability and reasonable computational cost.

The product must never fabricate strategy recommendations merely to provide an analysis result.

---

# 3. Problem Statement

Poker tournament players frequently struggle to evaluate their decisions objectively.

A player can win a hand after making a strategically incorrect decision or lose a hand after making the mathematically optimal decision.

Raw hand histories provide information about what happened but do not explain whether the decisions were correct.

Existing poker solvers and analysis applications can require substantial manual configuration, technical knowledge, computational resources or expensive subscriptions.

The Study aims to simplify the post-session learning workflow by combining:

- Automated hand-history processing.
- Poker mathematics.
- Independently verified strategy models.
- Decision evaluation.
- Clear visual feedback.
- Personalized learning opportunities.

The product must evaluate decision quality independently of the actual outcome of the hand.

---

# 4. Target Users

## 4.1 Primary users

- Online MTT poker players.
- Recreational players seeking structured improvement.
- Intermediate players studying tournament strategy.
- Competitive players reviewing session performance.
- Players identifying recurring strategic weaknesses.

## 4.2 Secondary users

- Poker coaches.
- Poker students.
- Advanced players conducting independent strategy research.

## 4.3 Supported usage context

The Study is a post-session analysis and educational product.

It is intended to analyze completed poker hands.

Real-time assistance during active poker hands is outside the product scope.

---

# 5. Product Architecture

## 5.1 High-level architecture

The product consists of three primary logical components:

```
The Study Frontend
        ↕
The Study Backend
        ↕
Rust Poker Engine
```

The frontend presents the user experience.

The backend manages application data, hand histories and analysis workflows.

The Rust Poker Engine performs poker-specific calculations and analytical processing.

The engine returns structured analytical results to The Study backend.

The backend stores and delivers those results to the frontend.

The frontend renders the appropriate interface elements based on the returned analysis.

## 5.2 Frontend responsibilities

The Study frontend is responsible for:

- User interaction.
- Tournament upload interfaces.
- Tournament library.
- Hand Replayer.
- Dashboard.
- Training.
- Development.
- Playbook.
- Decision-analysis presentation.
- Strategy visualization.
- Mistake and EV-loss visualization.
- Progress tracking interfaces.

The frontend must not independently implement authoritative poker mathematics or fabricate strategic recommendations.

## 5.3 Application backend responsibilities

The Study backend is responsible for:

- Authentication and user management.
- Hand-history upload processing.
- GG Poker hand-history parsing.
- Observed hand reconstruction.
- Existing HandLedger functionality.
- Decision-context extraction.
- Analysis-job orchestration.
- Communication with the Rust Poker Engine.
- Persistence of hand histories and analysis results.
- Analysis progress and status management.
- Player statistics aggregation.
- Application-level grading workflows.
- Training and player-development workflows.

Existing hand-history parsing and observed-hand reconstruction must not be unnecessarily duplicated in Rust.

## 5.4 Rust Poker Engine responsibilities

The Rust Poker Engine is responsible for:

- Card and deck representation.
- Hand combinations and blocker calculations.
- Poker hand evaluation.
- Exact and approved approximate equity calculations.
- Weighted range mathematics.
- Poker game-state modeling.
- Legal action determination.
- Counterfactual game-tree modeling.
- Betting and utility calculations.
- Expected-value calculations.
- Strategy computation.
- Validated strategy lookup.
- Supported player-decision evaluation.
- Recommended actions and frequencies.
- Strategic mistake identification.
- Estimated EV loss.
- Poker-specific decision-quality calculations.
- Analytical result generation.
- Analysis provenance and limitations.

The engine must remain independent of frontend-specific implementation details.

It must not manage application users, authentication or UI rendering.

## 5.5 Integration principle

The final communication contract must be versioned, structured and independently testable.

The concrete communication protocol, API framework and integration implementation will be selected during an explicitly authorized integration milestone.

No particular framework is mandated by this PRD.

## 5.6 Deployment boundary

The complete application may eventually be deployed on Ubuntu infrastructure.

Deployment is not a current implementation requirement.

Development must focus on application functionality using the existing working development environment.

Operating-system investigations, alternative toolchain investigations, hosting research and deployment infrastructure implementation require separate product-owner authorization.

---

# 6. Primary User Journey

## 6.1 Tournament upload

The player uploads a supported GG Poker tournament hand-history file.

The Study validates and parses the file.

The application reconstructs the observed tournament hands.

## 6.2 Decision extraction

The backend identifies analyzable player decisions.

For each decision, it prepares the normalized poker context required by the engine.

This context represents the information available when the player made the decision.

## 6.3 Analysis request

The backend submits supported decision contexts to the Rust Poker Engine.

The engine validates the input and determines whether the requested analysis is supported by its available mathematical capabilities and strategy models.

## 6.4 Analytical processing

Depending on the request and supported model, the engine may:

- Evaluate hand strength.
- Calculate equity.
- Condition opponent ranges.
- Calculate expected utilities.
- Retrieve an approved strategy.
- Perform a supported strategy calculation.
- Compare the actual action against available alternatives.
- Calculate estimated EV loss.
- Determine decision quality.

## 6.5 Analysis response

The engine returns structured results and relevant limitations.

Unsupported or insufficiently specified situations must be reported explicitly.

## 6.6 Result persistence

The Study backend associates the analytical result with the corresponding tournament, hand and player decision.

The analysis model and version must remain identifiable.

## 6.7 Player review

The frontend displays the results through the Hand Replayer and other relevant product modules.

The player can review mistakes, alternative actions, strategy frequencies and learning opportunities.

## 6.8 Long-term improvement

The application aggregates applicable analytical results across hands and tournaments.

These results support:

- Leak identification.
- Progress measurement.
- Personalized training.
- Recurring mistake analysis.
- Player-specific learning recommendations.

---

# 7. Poker Analysis Principles

## 7.1 Outcome-independent analysis

Decision quality must be evaluated independently of the actual hand result.

Winning the pot does not establish that the action was correct.

Losing the pot does not establish that the action was incorrect.

## 7.2 Information available at decision time

Analysis must use the information legitimately available to the player when the decision occurred.

The engine must not use:

- Future community cards.
- Opponent cards that were not known at the time.
- Future betting actions.
- Final showdown results.

These facts may be used for separate retrospective or observed-hand analysis, but not to incorrectly influence the player's historical decision evaluation.

## 7.3 Model applicability

A strategy may only be applied when its assumptions sufficiently match the analyzed decision.

Relevant assumptions include:

- Poker variant.
- Number of occupied seats.
- Positions.
- Stack profiles.
- Blind and ante structure.
- Betting history.
- Available actions.
- Bet-size abstraction.
- Tournament payout context.
- Rake or bounty assumptions where applicable.

A heads-up solution must not automatically be treated as an eight-player tournament solution.

## 7.4 Mixed strategies

Multiple actions can be strategically acceptable.

An action with a lower recommended frequency is not automatically a mistake.

Where available, decision quality should consider expected-value differences rather than frequency alone.

## 7.5 Equity versus strategic EV

Equity represents showdown probabilities or expected showdown pot share under a defined model.

Strategic expected value additionally depends on possible actions, opponent behavior, pot sizes, future decisions and the selected utility model.

Equity alone must not be presented as proof that a particular strategic action is optimal.

## 7.6 Unsupported analysis

When reliable analysis is unavailable, the engine must return an explicit unsupported or insufficient-context outcome.

The application must not present unavailable analysis as a mistake, correct decision or zero EV loss.

---

# 8. Functional Requirements — Mathematical Foundation

## FR-01 — Card and deck representation

The engine must provide a consistent and validated representation of:

- 52 distinct cards.
- 13 ranks.
- Four suits.
- Card identifiers.
- Card parsing and formatting.
- Deck membership.
- Duplicate-card detection.

Card conventions must follow the accepted mathematical specification and ADRs.

## FR-02 — Hand combinations

The engine must support:

- 1,326 unique unordered two-card combinations.
- 169 canonical preflop hand classes.
- Pair, suited and offsuit classifications.
- Exact-combination mapping.
- Card compatibility.
- Blocker detection.
- Deterministic ordering.

Class-level representations must not silently replace exact-combination conditioning.

## FR-03 — Poker hand evaluator

The engine must correctly evaluate supported five-, six- and seven-card poker hands.

The evaluator must support:

- All standard NLHE hand categories.
- Accurate kicker comparison.
- Ace-low straight handling.
- Best-five selection.
- Tied hands.
- Invalid input detection.

Mathematical correctness must be independently verified using:

- Exhaustive five-card category census.
- Known hand-strength fixtures.
- Independent evaluator comparisons.
- Edge-case and differential tests.

---

# 9. Functional Requirements — Equity Engine

## FR-04 — Fixed-hand equity

The engine must calculate showdown equity between compatible exact hands.

The initial implementation supports exact preflop heads-up equity.

A complete exact calculation must account for every legal board in its declared calculation domain.

Results must distinguish:

- Wins.
- Losses.
- Ties.
- Total evaluated outcomes.
- Expected pot share.

Incomplete calculations must never be published as complete exact results.

## FR-05 — Hand-versus-range equity

The engine must calculate a fixed player's equity against a weighted opponent range.

The implementation must support:

- Exact opponent combinations.
- Validated weights.
- Blocker-conditioned filtering.
- Correct normalization.
- Deterministic aggregation.
- Typed errors for unsupported or invalid inputs.

The initial execution scope may use explicit workload ceilings.

Larger supported range sizes must be introduced only after mathematical and performance validation.

## FR-06 — Range-versus-range equity

Future implementations must support equity calculations between two weighted ranges.

The joint distribution must account for card compatibility and correct probability conditioning.

Independent range normalization must not produce invalid overlapping private hands.

This capability is outside the initial PE3 scope.

## FR-07 — Board-specific equity

Future implementations must support equity calculations for:

- Preflop.
- Flop.
- Turn.
- River.

Known community cards and applicable dead cards must be correctly excluded from future card enumeration.

## FR-08 — Multi-player equity

Future implementations must support equity calculations involving more than two players.

Multi-player calculations must correctly account for:

- Joint card removal.
- Compatible private hands.
- Tied outcomes.
- Pot-share distribution.
- Relevant side-pot eligibility when incorporated into utility calculations.

Heads-up equity must not be silently reused as multi-player equity.

## FR-09 — Exact and approximate methods

Exact calculations must remain distinguishable from approximations.

If approximate methods are introduced, the engine must document:

- Calculation method.
- Assumptions.
- Sampling or abstraction approach.
- Accuracy limitations.
- Numerical uncertainty.
- Reproducibility parameters where applicable.

Approximation methods require independent validation against exact results.

---

# 10. Functional Requirements — Poker Game Model

## FR-10 — Game configuration

The engine must represent supported poker game configurations.

Relevant configuration may include:

- Poker variant.
- Number of occupied seats.
- Positions.
- Starting stacks.
- Blind structure.
- Ante structure.
- Betting rules.
- Available action sizes.
- Utility model.
- Tournament-specific parameters.

Unsupported configurations must be rejected explicitly.

## FR-11 — Game state

The engine must represent the relevant information required for counterfactual poker analysis.

Game state may include:

- Player positions.
- Remaining stacks.
- Player contributions.
- Current pot.
- Public board.
- Hero private cards.
- Betting history.
- Active player.
- Legal actions.
- Terminal state.

The counterfactual game model is distinct from the application's observed-hand reconstruction.

## FR-12 — Legal actions

The engine must determine legal actions for the supported game model.

The initial model supports only:

- Small blind fold.
- Small blind shove.
- Big blind fold.
- Big blind call.

Future models may introduce:

- Check.
- Call.
- Bet.
- Raise.
- Re-raise.
- All-in.
- Variable bet sizes.

Legal action availability must be determined by the selected model and game state.

## FR-13 — Betting and chip accounting

The engine must accurately model chip contributions, terminal pots, stack changes and returned unmatched contributions where applicable.

The initial heads-up model must preserve zero-sum chip utility.

Future multi-player implementations must correctly model main pots, side pots and eligibility.

## FR-14 — Information boundaries

The engine may internally enumerate private-card assignments for mathematical calculations.

However, strategy decisions must respect the information legitimately available to the acting player.

No strategy may gain access to hidden opponent holdings merely because those holdings exist within an internal game traversal.

## FR-15 — Conditional opponent distributions

Opponent ranges must be conditioned appropriately on:

- Known cards.
- Previous actions.
- Applicable strategies or opponent models.
- The selected game model.

Observed actions may change the probability distribution of opponent holdings.

---

# 11. Functional Requirements — Strategy Solver

## FR-16 — Initial solver

The initial solver must implement vanilla Counterfactual Regret Minimization for the approved heads-up push/fold game.

The implementation must follow approved mathematical definitions for:

- Information sets.
- Chance probabilities.
- Reach probabilities.
- Counterfactual values.
- Regret updates.
- Regret matching.
- Average strategy accumulation.
- Iteration ordering.
- Numerical representation.

These conventions must be reviewed before implementation.

## FR-17 — Solver output

A supported strategy result must be capable of representing:

- Information-set identity.
- Available actions.
- Action frequencies.
- Supported action values.
- Average strategy.
- Relevant quality metrics.
- Model configuration.
- Algorithm version.
- Numerical limitations.

## FR-18 — Independent solver verification

The solver must be independently evaluated using appropriate methods, including:

- Analytically understood toy games.
- Hand-computed payoff fixtures.
- Independent normal-form calculations.
- Best-response calculations.
- Reproducibility checks.
- Appropriate exploitability or deviation metrics.

A successful solver run does not automatically establish strategy quality.

Quality thresholds must be defined before the corresponding acceptance experiment.

## FR-19 — Strategy applicability

An independently validated strategy may be applicable only to a precisely defined poker game.

The engine must not represent convergence within a simplified game as proof of optimal strategy in unrestricted tournament poker.

## FR-20 — Future solver improvements

Future solver development may introduce:

- CFR variants.
- Sampling methods.
- Parallel processing.
- Suit symmetry.
- Action abstraction.
- Selective caching.
- Precomputed equity tables.
- Approximate continuation models.
- Other validated optimization techniques.

Such improvements require measured justification and independent correctness verification.

---

# 12. Functional Requirements — Strategy Sources

## FR-21 — Validated precomputed strategies

The engine must support the future use of versioned, validated precomputed strategies.

Precomputed strategies may be used to reduce repeated computation.

The product must not require a full solver run for every uploaded hand.

## FR-22 — Strategy generation

The engine must be capable of generating research strategy results for supported game configurations.

Research results require appropriate verification before production use.

## FR-23 — Strategy approval

Production strategy sources must have:

- Explicit model identity.
- Versioned configuration.
- Applicable action tree.
- Numerical quality evidence.
- Relevant input assumptions.
- Provenance and licensing information.
- Known limitations.
- Explicit approval.

Research artifacts must not automatically become approved production strategies.

## FR-24 — Strategy matching

The analysis workflow must establish whether an available strategy is applicable to the supplied decision context.

A nonmatching strategy must not be silently substituted for a supported strategy.

Any approved approximation or abstraction must expose its applicability limitations.

---

# 13. Functional Requirements — Decision Analysis

## FR-25 — Actual action evaluation

For supported scenarios, the engine must evaluate the player's actual action against the relevant strategy or decision model.

## FR-26 — Alternative actions

The engine must identify applicable alternative actions and bet sizes.

Where supported, the result should provide action-specific expected values.

## FR-27 — Recommended strategy

The engine must return recommended actions and applicable strategy frequencies.

The result must support mixed strategies rather than requiring a single preferred action in every situation.

## FR-28 — Expected-value loss

Where action values are available and sufficiently reliable, the engine must estimate the expected-value difference between the player's actual action and an appropriate reference action or strategy.

The EV-loss convention must be defined and versioned.

Results must specify relevant units, such as:

- Chips.
- Big blinds.
- Tournament monetary utility, where supported.

Different utility units must not be silently combined.

## FR-29 — Decision-quality grading

The engine must eventually support the following decision-quality classifications used by The Study:

- Best.
- Good.
- Inaccuracy.
- Mistake.
- Major Mistake.

The precise grading thresholds and their relationship to EV differences, model uncertainty, strategy frequencies and supported decision context require a separately approved specification.

Grading thresholds must not be invented during frontend implementation.

The Rust engine owns the poker-specific evaluation.

The Study application owns the grading workflow, persistence and presentation.

## FR-30 — Explanation support

The engine must eventually provide structured analytical facts supporting explanations of player decisions.

These may include:

- Relevant equity.
- Pot odds.
- Stack depth.
- Position.
- Range interaction.
- Blockers.
- Action EV.
- Strategy frequencies.
- Model limitations.

The application may transform these facts into user-friendly explanations.

Any generated explanation must remain consistent with the underlying analytical evidence.

## FR-31 — Unsupported grading

If the engine lacks the information or model required for reliable decision grading, it must return an explicit unavailable, unsupported or insufficient-context status.

It must not fabricate a quality classification or EV loss.

---

# 14. Functional Requirements — Tournament Analysis

The following capabilities represent future expansion beyond the initial engineering MVP.

## FR-32 — Multi-player preflop analysis

Support progressively larger multi-player poker games.

The planned initial expansion starts with three-player models before expanding toward larger tables.

The long-term target includes real six-handed and eight-handed MTT decisions.

## FR-33 — Stack-depth analysis

Support a progressively wider range of stack profiles and effective stack depths.

Future strategy models must distinguish relevant stack distributions rather than relying exclusively on a single effective-stack value when that would lose important strategic information.

## FR-34 — Ante-aware analysis

Support applicable tournament ante structures, including their impact on pot size, game incentives and strategy.

## FR-35 — Extended preflop actions

Support additional preflop decision families, including:

- Raise first in.
- Limping where supported.
- Calling an open.
- Facing three-bets.
- Three-betting.
- Four-betting.
- Reshoving.
- Squeeze situations.
- Applicable multiway decisions.

## FR-36 — Postflop analysis

Future models should support progressively more complete flop, turn and river analysis.

Postflop implementation requires independently reviewed action trees, bet-sizing abstractions, range models and computational feasibility.

## FR-37 — ICM and tournament utility

Future implementations should support tournament payout-aware evaluation.

ICM and other tournament utility models must be distinct from chip-EV analysis.

The engine must not present chip-EV recommendations as payout-aware conclusions without an applicable model.

## FR-38 — Bounty and special tournament formats

Future implementations may support:

- Knockout tournaments.
- Progressive knockout tournaments.
- Satellite tournaments.
- Other explicitly modeled tournament formats.

These formats require their own utility assumptions and verification.

---

# 15. Analysis Request and Response Contract

## 15.1 Conceptual analysis request

A future analysis request should be capable of representing the information required for a particular poker decision.

Depending on the analysis type, this may include:

- Hand identifier.
- Decision identifier.
- Poker variant.
- Number of occupied seats.
- Player positions.
- Starting and remaining stacks.
- Blinds and antes.
- Pot size.
- Player contributions.
- Hero cards.
- Known community cards.
- Prior betting actions.
- Available legal actions.
- Actual player action.
- Opponent ranges or applicable model references.
- Tournament context where required.

The exact required fields will depend on the supported analysis capability.

An equity request does not necessarily require the same context as a complete strategic decision request.

## 15.2 Conceptual analysis response

The future structured response must be capable of representing:

- Analysis status.
- Decision identity.
- Supported analytical capability.
- Model identifier.
- Engine and model version.
- Applicable hand equity.
- Actual player action.
- Alternative actions and sizes.
- Action-specific expected values.
- Recommended strategy frequencies.
- Estimated EV loss.
- Decision-quality classification.
- Supporting analytical facts.
- Provenance.
- Numerical limitations.
- Applicability limitations.
- Unsupported or missing-context reasons.

Unavailable fields must be distinguishable from valid zero values.

## 15.3 Contract requirements

The eventual contract must be:

- Versioned.
- Explicitly documented.
- Deterministic where applicable.
- Validated on both sides of the integration.
- Independently testable.
- Capable of representing partial capability support without fabricating results.

The integration must respect existing PokerCoachApp decision-extraction and recommendation contracts.

The concrete API schema is outside the scope of this PRD.

---

# 16. The Study Product Modules

The engine's results should eventually support the following application modules.

## 16.1 Dashboard

Provide aggregated player-performance insights, including:

- Analyzed hands.
- Decision-quality distributions.
- Estimated EV loss where comparable.
- Recurring mistakes.
- Improvement trends.
- Relevant coverage and limitations.

## 16.2 Hand Replayer

Present observed actions alongside supported analytical results.

The Replayer should allow players to understand:

- Their actual action.
- Available strategic alternatives.
- Recommended action frequencies.
- Applicable equity and EV.
- Decision quality.
- Reasons supporting the analysis.

## 16.3 Tournaments

Associate analysis results with imported tournaments and hands.

Provide filtering and navigation based on supported decision classifications and analysis status.

## 16.4 Training

Use validated strategic scenarios and relevant player mistakes to create learning exercises.

Training feedback must not contradict the underlying approved analysis models.

## 16.5 Development

Identify recurring analytical weaknesses and track player improvement.

Aggregated comparisons must account for relevant model versions, decision coverage and analytical limitations.

## 16.6 Playbook

Support the organization of reviewed strategies, player notes and learning references.

The application must distinguish approved analytical content from user-created notes or unverified research.

---

# 17. Engineering MVP

## 17.1 Objective

The first engineering MVP is a mathematically verified heads-up NLHE push/fold solver.

This deliberately restricted model establishes the mathematical and computational foundation required for future poker analysis.

It is not a complete MTT solver.

## 17.2 Initial game definition

The initial game consists of:

- Exactly two occupied seats.
- Small blind/button.
- Big blind.
- Equal positive pre-hand starting stacks.
- Defined small and big blinds.
- No ante.
- No rake.
- No bounty.
- No ICM or payout adjustment.
- Uniform compatible private-card deals.
- No postflop betting.

The small blind may:

- Fold.
- Shove.

Following a shove, the big blind may:

- Fold.
- Call.

Called hands proceed to all-in showdown.

The accepted mathematical specification and future game-model ADR define the exact accounting and utility conventions.

## 17.3 Engineering MVP deliverables

The engineering MVP must establish:

1. Validated card and combination representations.
2. Independently verified poker hand evaluation.
3. Verified exact and blocker-conditioned equity.
4. Accurate game-state and legal-action representation.
5. Correct terminal chip accounting.
6. Expected-value calculations.
7. Counterfactual strategy computation.
8. Strategy frequencies.
9. Independent best-response verification.
10. Appropriate solver quality measurements.
11. Reproducible research results.

## 17.4 Engineering MVP limitations

Completion of this MVP does not establish:

- Eight-handed tournament strategy.
- General preflop analysis.
- Postflop solving.
- ICM analysis.
- Comprehensive mistake detection.
- Production-ready analysis of arbitrary uploaded tournaments.

These capabilities require subsequent implementation and verification.

---

# 18. First Product-Facing MVP

## 18.1 Objective

The first product-facing MVP must provide useful, reliable analysis of explicitly supported real tournament decisions imported into The Study.

The engineering MVP alone is insufficient to satisfy this product milestone.

## 18.2 Required product capabilities

The first product-facing MVP should support:

- Analysis of actual imported decision contexts.
- Explicitly supported tournament scenarios.
- Validated strategy applicability.
- Recommended actions and applicable frequencies.
- Decision-quality evaluation where supported.
- Estimated EV loss where supported.
- Structured engine responses.
- Backend integration.
- Hand Replayer visualization.
- Explicit unsupported-scenario handling.

## 18.3 Product coverage gate

Before committing to a specific multi-player solver expansion, evaluate actual imported GG tournament decision families.

Identify:

- Relevant stack depths.
- Table sizes.
- Positions.
- Ante structures.
- Action histories.
- Available model applicability.
- Number and proportion of potentially supported decisions.

The product owner must approve a useful initial coverage target based on evidence.

The initial product-facing MVP should prioritize reliable analysis of a meaningful decision family rather than superficial coverage of every tournament hand.

## 18.4 Product MVP acceptance

The MVP is successful when:

- The Study can submit supported decision contexts to the engine.
- The engine produces independently verified analytical results.
- The backend correctly stores and associates those results.
- The frontend correctly presents the analysis.
- Unsupported decisions are explicitly identified.
- The analysis provides meaningful learning value to players.

---

# 19. Implementation Roadmap

The existing PE0–PE9 phase identifiers remain the primary mathematical development roadmap.

## PE0 — Architecture and Rust Foundation

**Purpose:** Establish the project foundation.

Includes:

- Rust library structure.
- Development conventions.
- Mathematical specifications.
- Accepted architectural decisions.
- Standard verification tooling.
- CI.

**Current status:** Foundation implemented.

## PE1 — Cards and Combinations

**Purpose:** Establish correct poker card and combination representation.

Includes:

- Card identifiers.
- Deck representation.
- Exact combinations.
- Canonical 169 classes.
- Blocker logic.
- Input validation.

**Current status:** Implemented.

## PE2 — Hand Evaluator

**Purpose:** Establish independently verified poker hand evaluation.

Includes:

- Five-card evaluation.
- Six-card evaluation.
- Seven-card evaluation.
- Hand comparison.
- Exhaustive category census.
- Independent differential verification.

**Current status:** Implemented.

## PE3 — Equity Engine

**Purpose:** Establish exact heads-up showdown and blocker-conditioned weighted range equity.

Includes:

- Valid board enumeration.
- Exact outcome counting.
- Equity conservation.
- Weighted opponent ranges.
- Cancellation and deadline controls.
- Workload budgets.
- Independent mathematical verification.
- Representative performance measurements.

**Current status:** Implemented within the existing bounded scope; final acceptance incomplete.

The remaining implementation and verification work must follow the revised PE3 completion checklist.

No discontinued platform-specific infrastructure is required.

## PE4 — Heads-Up Game and Utilities

**Purpose:** Establish the first complete counterfactual poker game model.

Includes:

- Approved heads-up game definition.
- Legal action tree.
- Blind and stack accounting.
- Fold, shove and call outcomes.
- Terminal utilities.
- Showdown payoff calculations.
- Information-state restrictions.
- Independent payoff verification.

**Dependency:** Accepted PE3.

## PE5 — Vanilla CFR

**Purpose:** Implement strategy computation for the approved heads-up game.

Includes:

- Reviewed CFR mathematical conventions.
- Information-set representation.
- Regret matching.
- Counterfactual regret accumulation.
- Reach-aware average strategy.
- Toy-game verification.
- Supported heads-up strategy computation.

**Dependency:** Accepted PE4.

## PE6 — Independent Solver Verification

**Purpose:** Establish the quality of the first engineering solver.

Includes:

- Independent fixed-policy value calculations.
- Best-response verification.
- Defined exploitability conventions.
- Predeclared acceptance thresholds.
- Numerical error assessment.
- Reproducibility.
- Matching-model external comparisons where appropriate.

**Dependency:** Accepted PE5.

Successful PE6 acceptance establishes the initial engineering MVP.

## PE7 — Multi-Player Tournament Research

**Purpose:** Expand the verified game foundation toward applicable tournament scenarios.

Start with a separately approved three-player game model.

Evaluate:

- Joint private-card conditioning.
- Multi-player betting.
- Multiple callers.
- Main and side pots.
- Stack profiles.
- Tournament antes.
- Information states.
- Multi-player strategy quality.
- Computational feasibility.

Expansion toward six- and eight-player games requires separate measured feasibility and product-coverage decisions.

**Dependency:** Accepted PE6 and separate approval.

## PE8 — Versioned Strategy Generation

**Purpose:** Generate validated strategy sources for explicitly supported tournament models.

Includes:

- Strategy generation.
- Versioned model configuration.
- Strategy completeness.
- Numerical quality.
- Applicable action and sizing distributions.
- Provenance.
- Limitations.
- Production source approval.

**Dependency:** Appropriate verified game and solver capabilities.

## PE9 — The Study Integration

**Purpose:** Connect the Rust Poker Engine's verified capabilities with The Study application.

Includes:

- Approved analysis contract.
- Structured requests and responses.
- Backend communication.
- Supported scenario matching.
- Decision evaluation.
- Analysis persistence.
- Hand Replayer integration.
- Unsupported-scenario handling.
- End-to-end product verification.

**Dependency:** Appropriate verified engine capabilities and explicit integration approval.

## 19.1 Optional early integration milestone

After PE3 acceptance, the product owner may authorize a small early integration milestone exposing already verified engine capabilities.

This can validate the application-to-engine communication boundary before the complete solver is implemented.

Such a milestone must not:

- Claim unavailable solver capabilities.
- Introduce unsupported decision grading.
- Replace the mathematical roadmap.
- Delay PE4–PE6 without a separate product decision.

This PRD does not authorize the implementation of that milestone automatically.

## 19.2 Future expansion beyond the initial roadmap

Subsequent phases will progressively introduce:

- Broader range-equity capabilities.
- Board-specific equity.
- Extended preflop trees.
- Deeper-stack analysis.
- Additional bet sizes.
- Postflop solving.
- ICM.
- Bounty formats.
- More comprehensive tournament coverage.
- Advanced player-development intelligence.

These phases will be defined incrementally once the preceding mathematical and product capabilities are established.

---

# 20. Mathematical Correctness Requirements

## NFR-01 — Independent verification

Critical poker calculations must be independently verified.

Tests that merely reproduce the production implementation's formulas are insufficient as the only correctness evidence.

Use appropriate independent evidence, including:

- Combinatorial identities.
- Exhaustive category counts.
- Analytically derived expected results.
- Independent evaluator implementations.
- Independent equity calculations.
- Normal-form payoff calculations.
- Best-response verification.
- Validated mathematical toy games.

## NFR-02 — Numerical consistency

The engine must define and preserve:

- Numerical units.
- Precision.
- Error tolerances.
- Probability normalization.
- Tie treatment.
- Conservation identities.
- Applicable error propagation.

Numerical tolerances must not be widened simply to obtain passing tests.

## NFR-03 — Complete results

Incomplete, cancelled, interrupted or failed calculations must not be represented as complete successful results.

## NFR-04 — Model boundaries

All analytical results must identify the supported model and relevant limitations.

The engine must distinguish exact mathematics from approximated strategic models.

---

# 21. Performance and Resource Requirements

## NFR-05 — Practical computation

The engine must be designed to support practical tournament-analysis workflows.

Performance requirements should be based on actual measurements and intended product workloads.

Do not assume a complete solver calculation can be performed for every uploaded decision.

## NFR-06 — Bounded computation

Computationally expensive operations must support reasonable execution controls.

Applicable controls may include:

- Workload limits.
- Cancellation.
- Deadlines.
- Bounded memory requirements.
- Explicit execution budgets.

Use proportionate implementation approaches.

Do not introduce unnecessary platform-specific execution frameworks.

## NFR-07 — Performance measurement

Performance measurements must distinguish:

- Build time.
- Input validation.
- Equity calculation.
- Board enumeration.
- Hand evaluation.
- Strategy computation.
- End-to-end analytical processing.

Measurements must accurately describe the workload and relevant conditions.

## NFR-08 — Existing PE3 performance decisions

Retain the approved PE3 operational decisions:

- D01: 20-second representative bounded-request criterion, with an explicitly reviewed measurement boundary appropriate to the retained verification approach.
- D02: Targeted component-cost profiling.
- D03: Conditional eligibility of the uncached implementation.
- D04: Proportionate durable evidence custody and retention.

These are PE3 acceptance considerations, not universal production latency guarantees.

## NFR-09 — Optimization

Caching, precomputation, symmetry reduction, sampling and other optimization techniques should be introduced when justified by product needs and measured performance.

Optimization must preserve documented correctness requirements.

The engine must not perform impractically large exhaustive computations by default.

---

# 22. Reliability and Maintainability Requirements

## NFR-10 — Deterministic behavior

Calculations should be deterministic where the selected method permits it.

Stochastic methods must record relevant reproducibility parameters.

## NFR-11 — Typed errors

Unsupported, invalid and failed analytical requests must produce meaningful structured errors or status results.

## NFR-12 — Versioning

Analytical models, algorithms, strategy sources and integration contracts must be versioned appropriately.

Stored results must remain attributable to their relevant analytical version.

## NFR-13 — Maintainability

Prefer clear, understandable implementation over speculative abstractions.

The mathematical foundations should be reusable across future game models.

However, the initial implementation must remain focused on the approved game scope.

## NFR-14 — Test coverage

Maintain automated tests for implemented poker capabilities.

Preserve existing mathematical regression tests, including the exhaustive evaluator census.

New mathematical functionality must introduce corresponding verification coverage.

Retired infrastructure and separately controlled expensive experiments may be excluded from ordinary regression execution with explicit justification.

## NFR-15 — Evidence retention

Maintain sufficient durable evidence to reproduce and review important mathematical and performance results.

Evidence should identify, where applicable:

- Source revision.
- Model configuration.
- Inputs.
- Commands.
- Test results.
- Numerical results.
- Relevant measurements.
- Known limitations.
- Review findings.

Evidence retention must remain proportionate to the project's requirements.

---

# 23. Development and Scope Governance

## 23.1 Product-first development

Every implementation task must contribute directly to at least one of the following:

- Poker functionality.
- Mathematical correctness.
- Strategy quality.
- Relevant performance.
- Application integration.
- Maintainability of the actual product.

Unrelated technical investigations must not become independent development tracks.

## 23.2 Incremental implementation

Implement one approved, bounded task at a time.

Use the established development workflow:

1. Review the relevant requirements.
2. Define the implementation scope.
3. Establish expected behavior.
4. Write focused tests.
5. Implement the smallest appropriate change.
6. Verify the implementation.
7. Conduct independent review.
8. Obtain product-owner acceptance.
9. Proceed to the next authorized task.

## 23.3 Scope changes

Material deviations from the approved development roadmap require:

- An explanation of the product need.
- Expected benefits.
- Relevant risks.
- Impact on the existing roadmap.
- Explicit product-owner approval.

A technically interesting problem does not automatically justify changing development priorities.

## 23.4 Environment restrictions

Use the existing working development environment.

Do not investigate or modify:

- Operating-system distributions.
- Alternative Rust installations.
- WSL configuration.
- Microsoft-specific infrastructure.
- Hosting infrastructure.
- Deployment topology.

Such work requires a separate, explicit product requirement and authorization.

## 23.5 Discontinued infrastructure

The previously developed T01 executable-byte binding, native artifact leases, directory namespace protection and related platform-specific verification infrastructure are discontinued.

These are not active product-development requirements.

Their removal must not weaken mathematical correctness, reasonable computation limits or independent verification.

Historical unsuccessful experiments must remain accurately classified in the existing project history.

## 23.6 Dependencies

New dependencies require a clear implementation need and appropriate review.

Do not introduce frameworks or libraries solely for speculative future functionality.

## 23.7 Documentation

Maintain concise, accurate product documentation.

Do not create additional documents merely to repeat previously established findings.

Prefer updating the relevant authoritative document.

## 23.8 Phase authorization

Completion of one implementation task does not automatically authorize the next task or phase.

Merging, deployment and later-phase implementation require explicit authorization.

---

# 24. Product Acceptance Framework

## 24.1 Mathematical capability acceptance

A mathematical capability may be accepted when:

- Its scope is explicit.
- Required calculations are implemented.
- Applicable automated tests pass.
- Independent correctness evidence is available.
- Numerical limitations are documented.
- Relevant performance limitations are understood.
- Important findings are resolved.
- The product owner accepts the capability.

## 24.2 Solver-model acceptance

A solver model may be accepted when:

- Game assumptions are explicit.
- Information boundaries are correct.
- Utility calculations are independently verified.
- Strategy calculations follow the approved algorithm.
- Quality measurements meet predeclared requirements.
- Reproducibility is established.
- Model limitations are explicit.

## 24.3 Production strategy acceptance

A production strategy requires:

- Model acceptance.
- Relevant strategy quality evidence.
- Appropriate provenance and licensing.
- Exact or explicitly approved applicability.
- Versioned source identity.
- Integration compatibility.
- Explicit approval.

## 24.4 Product integration acceptance

A supported integration must demonstrate:

- Valid requests.
- Correct analytical responses.
- Correct association with player decisions.
- Accurate storage and visualization.
- Version compatibility.
- Meaningful unsupported-scenario handling.
- No fabrication of unavailable analytical results.

## 24.5 End-user product acceptance

The product-facing analysis must provide meaningful learning value.

Players should be able to understand:

- What they did.
- Which alternatives were available.
- Whether their decision was strategically acceptable.
- The relative value of alternatives where supported.
- Why the analysis applies.
- What the limitations are.

---

# 25. Product Success Metrics

The following metrics should guide future product and engineering decisions.

Exact numerical targets will be established when sufficient evidence and applicable product milestones exist.

## 25.1 Mathematical quality

- Independent verification pass rate.
- Numerical discrepancy measurements.
- Probability and utility conservation.
- Reproducibility.
- Applicable solver quality measurements.

## 25.2 Product coverage

- Number of imported decisions.
- Number of analyzable decisions.
- Number of successfully analyzed decisions.
- Supported decision-family coverage.
- Unsupported-scenario distribution.

## 25.3 Performance

- Representative analysis request duration.
- Tournament processing duration.
- Resource consumption.
- Strategy reuse effectiveness where applicable.
- Calculation failure and cancellation rates.

## 25.4 Analysis quality

- Agreement with independently validated strategy models.
- Correct decision-context matching.
- Accurate EV and strategy representation.
- Consistency of decision grading.
- Transparent handling of uncertainty.

## 25.5 Player learning value

- Ability to identify meaningful strategic mistakes.
- Ability to review alternative actions.
- Recognition of recurring weaknesses.
- Availability of relevant training opportunities.
- Measurable progress across comparable analyzed decisions.

The product must not optimize coverage or engagement at the expense of analytical correctness.

---

# 26. Risks and Mitigations

| Risk | Mitigation |
|---|---|
| Incorrect evaluator contaminates later calculations | Independent evaluation and exhaustive category verification |
| Incorrect blocker conditioning | Exact-combination validation and independent probability fixtures |
| Equity mistaken for strategy quality | Separate equity, EV and strategy contracts |
| Hidden information leaks into decisions | Explicit information-state restrictions and independent tests |
| Incorrect CFR implementation | Reviewed mathematical conventions and toy-game verification |
| Unsupported strategy applied to an MTT decision | Strict model applicability and explicit unsupported results |
| Excessive computation | Bounded workloads, measured optimization and strategy reuse |
| Multi-player strategy quality overclaimed | Separately reviewed multi-player quality criteria |
| Incorrect grading thresholds | Explicit EV-based grading specification and uncertainty handling |
| Application-engine contract drift | Versioned contracts and cross-repository fixtures |
| Historical results bias decision evaluation | Outcome-independent grading |
| Development scope expands unnecessarily | Product-owner approval and strict milestone governance |
| Initial engineering MVP provides limited tournament coverage | Separate evidence-based product-coverage milestone |
| Premature optimization delays functionality | Implement correctness first and optimize measured bottlenecks |

---

# 27. Explicit Non-Goals

The following are outside the current approved implementation scope:

- Immediate implementation of a complete eight-handed solver.
- Immediate unrestricted preflop and postflop solving.
- Immediate ICM implementation.
- Full production deployment infrastructure.
- Operating-system investigation.
- Microsoft security infrastructure development.
- Unnecessary platform-specific executable verification.
- Premature service or microservice architecture.
- Unapproved third-party strategy copying.
- Real-time in-game poker assistance.
- Reimplementation of the existing The Study frontend or hand-history parser.
- Fabricated poker recommendations.
- Automatic promotion of research results into production strategies.

Future product functionality must be introduced through approved development milestones.

---

# 28. Current Development Priority

The immediate priority is to complete and accept PE3.

The project already contains the mathematical foundations required for the initial equity implementation.

The next tasks must focus on:

1. Preserving the existing poker mathematics.
2. Maintaining independent verification coverage.
3. Completing applicable bounded public range-equity verification.
4. Completing required representative performance measurements.
5. Resolving remaining product-relevant acceptance requirements.
6. Obtaining independent review and owner acceptance.

After PE3 acceptance, the next mathematical development phase is PE4: Heads-Up Game and Utilities.

No additional platform-specific investigation or unrelated infrastructure development is required to pursue this roadmap.

---

# 29. Source-of-Truth Hierarchy

Once approved, this PRD defines the product vision, functional requirements, development priorities and scope boundaries.

Supporting documents must remain aligned with it.

The document responsibilities are:

- **PRD:** Product objectives, capabilities and acceptance requirements.
- **Technical Architecture:** Technical realization of the approved product.
- **Mathematical Specification:** Equations, mathematical conventions and invariants.
- **Accepted ADRs:** Explicitly approved architectural and mathematical decisions.
- **Implementation Roadmap:** Incremental development sequencing.
- **Phase Plans:** Specific implementation and verification tasks.
- **AGENTS.md:** Development-agent scope and workflow instructions.
- **README.md:** Repository purpose, current capabilities and development guidance.

Accepted mathematical decisions remain valid unless explicitly superseded through an approved decision.

This PRD does not silently change existing mathematical formulas, card conventions or numerical contracts.

---

# 30. Definition of Final Product Success

The Study Poker Engine succeeds when it provides reliable and useful poker intelligence to The Study through a structured backend integration.

The complete product should enable a tournament player to:

1. Upload completed hand histories.
2. Receive analysis of supported poker decisions.
3. Understand hand equity and relevant strategic values.
4. Compare actual actions with available alternatives.
5. Identify meaningful strategic mistakes.
6. Understand estimated EV losses where supported.
7. Review recommended actions and mixed strategies.
8. Learn from mathematically supported explanations.
9. Identify recurring weaknesses.
10. Improve through personalized study and training.

The engine must progressively expand its supported analytical coverage while preserving mathematical correctness, appropriate performance and honest model limitations.

The final product is not merely an equity calculator, an offline strategy generator or a standalone solver.

It is an integrated poker analysis and coaching platform powered by independently verified poker mathematics and strategy intelligence.

The long-term architectural direction remains:

**The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine**

---

# 31. Approval and Change Control

This PRD is approved by the product owner.

Following approval:

- It supersedes PRD v0.2 as the authoritative product direction.
- Supporting product documents must be aligned with it.
- Existing valid mathematical specifications and ADRs must be preserved.
- Existing valid poker implementations must be preserved.
- Discontinued infrastructure must not be reintroduced without explicit approval.
- Development must continue incrementally from the current accepted checkpoint.

Approval of this PRD does not automatically authorize:

- A new implementation phase.
- API implementation.
- Dependency installation.
- Deployment.
- Repository merging.
- Changes to previously accepted mathematical conventions.

**Product-owner approval:** Approved by Arthur Harutyunyan — December 7, 2026.
