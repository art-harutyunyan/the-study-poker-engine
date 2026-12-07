# The Study Poker Engine — Product Requirements Document

**Version:** 0.2 — reconciled draft  
**Status:** Product direction aligned by owner directive; implementation and acceptance remain phase-gated
**Date:** 2026-12-07
**Repository:** `the-study-poker-engine`  
**Consumer:** The Study / `PokerCoachApp`  
**Target implementation:** Callable Rust poker analysis backend with validated strategy generation
**Document owner:** Product owner  
**Companion documents:** [`../architecture/technical-architecture.md`](../architecture/technical-architecture.md), [`../specifications/mathematical-specification.md`](../specifications/mathematical-specification.md), [`../plans/implementation-roadmap.md`](../plans/implementation-roadmap.md), [`../decisions/README.md`](../decisions/README.md), [`../reviews/2026-12-03-architecture-audit.md`](../reviews/2026-12-03-architecture-audit.md)

> **Authority boundary.** This PRD defines product objectives, required behavior, constraints, and delivery gates. The mathematical specification defines equations; approved ADRs will settle remaining implementation conventions. Nothing in this draft authorizes solver implementation, copying third-party data, or the production approval of a strategy artifact.

---

## 1. Executive summary

The Study Poker Engine is an independently testable Rust analytical backend for The Study poker coaching platform. It provides poker mathematics and structured analytical results, with future callable interfaces and independently validated strategy generation. The existing application retains its hand-history parser, HandLedger, A1 decision extraction, A2 recommendation contract, A3 applicability metadata and Replayer.

The first engineering milestone is **a mathematically verified, exactly two-player, short-stack heads-up shove/fold game and its solving pipeline**. This establishes our card/equity/accounting/CFR and independent-verification foundation. It is not automatically a production tournament reference.

A later, separately gated strategy milestone is **a reviewed strategy artifact for an explicitly defined real 8-handed short-stack decision family**, if computation, model quality, rights, and GG hand-history coverage justify it. The eventual backend may combine on-demand verified equity, approved precomputed strategies and on-demand solving where measured feasibility supports it. Unsupported scenarios must be reported explicitly; every uploaded hand need not trigger a new solve.

**Governing rule:** *correctness before coverage; research output is not advice.*

## 2. Product vision and motivation

The long-term loop is:

`Observed hand → A1 decision context → exact source applicability → reviewed strategy → A4 decision grading → A5 replayer and training`

The target logical analysis path is:

`The Study frontend → The Study backend → Rust poker analysis engine → structured analysis results → backend and frontend visualization`

The independently reviewed strategy-generation loop remains:

`Versioned game model → deterministic poker payoffs → solver → independent quality checks → research artifact → source review → frozen, approved reference`

PokerCoachApp already extracts Hero actions and has recommendation contracts, but no approved strategy content to populate them. Using third-party tools or ranges introduces cost, model assumptions and provenance risks. Our goal is to own auditable computational foundations while spending **no money on paid solvers/cloud services for the early MVP**.

Owning an implementation does **not** itself make calculated strategies correct, equilibrium-grade, legally distributable, or relevant to a GG tournament decision.

## 3. Goals, milestones, and success measures

| ID | Product goal | Measurable outcome / gate |
| --- | --- | --- |
| G1 | Exact deck and combo semantics | Exhaustively verify 52 cards, 1,326 exact unordered combos, 169 classes and 6/4/12 multiplicities |
| G2 | Verified showdown and equity machinery | Independent evaluator checks; exact fixed-pair equity or explicitly bounded estimates; reproducible error evidence |
| G3 | Correct solver game/payoffs | Declared HU two-seat game, valid private-deal law, betting/chip-conservation tests, independently calculated fixed-policy payoff cases |
| G4 | Verified HU solver | Vanilla CFR average strategy; independent legal-information best response; predeclared exploitability/quality threshold and reproducibility |
| G5 | Bounded engineering investment | Measured laptop time/RAM/disk limits, precompute stop conditions and documented go/no-go decisions |
| G6 | Useful product bridge | Explicit 8-seat target situations, GG corpus coverage and correctly typed A1/A2/A3 compatibility before product scope is committed |
| G7 | Trustworthy production artifacts | Rights/provenance, complete action+sizing frequencies, source version/hash, model limitations, independent review and explicit A3 approval |

### 3.1 Engineering MVP — PE0 through PE6

The MVP succeeds when it produces a **research-only** reproducible HU push/fold strategy and verification packet for a precisely stated two-player chip-EV game. The solver must pass the published mathematical tests and an independent best-response calculation. No production application connection is required for MVP acceptance.

### 3.2 Strategy product milestone — conditional PE7 through PE9

The strategy-reference milestone succeeds only if an approved reference actually matches **real imported tournament scenarios** and The Study correctly uses it in A3/A4/A5. A HU result may **not** be relabeled as an 8-max RFI solution; a multi-player solver, valid source data and separately approved scope are required.

PE8 retains versioned validated strategy generation. PE9 encompasses callable
analysis integration with The Study alongside approved reference consumption.
An optional early interface milestone after PE3 may expose already verified
capabilities only with separate owner authorization; it must not replace or delay
PE4–PE6 without a separate product decision. This cleanup authorizes neither API
implementation nor PE4 or later implementation.

### 3.3 Coverage decision before PE7

Audit the existing GG corpus using A1 source facts to estimate eligible scenarios by seat count, action history, ante model, stack depth, legality and available source profile. Report **counts and denominator** for extractable preflop decisions, exact matches and exclusions. Product owner sets a minimum useful coverage threshold based on measured corpus counts **before** spending on multi-player solver work. No target percentage is invented in this PRD; insufficient coverage triggers a stop/pivot decision.

## 4. User, ownership, and responsibilities

The engine's initial user is the internal developer/reviewer; the downstream consumer is PokerCoachApp. End users are tournament players studying completed hands, **not users requesting live in-hand decision assistance**.

- **Product owner:** approves game scope, time/compute budget, deliverables, strategy quality limits, product coverage and promotion.
- **Codex / implementation agent:** implements only approved tasks and supplies reproducible code/tests/evidence; cannot self-approve source quality.
- **Independent math/engineering reviewer:** independently checks combinatorics, evaluator/equity/payoff equations, CFR reach and average strategy, best response, numerical error and reproducibility.
- **Poker strategy reviewer:** verifies modeled tournament assumptions, interpretation, and supported use cases; mathematical convergence is not a substitute for poker applicability.
- **A3 source owner:** validates runtime schema/source applicability and approves immutable strategy versions in PokerCoachApp's separate workflow.

## 5. Scope and phase boundaries

### 5.1 First game: HU push/fold research model

A finite **exactly two-occupied-seat** NLHE chip-EV game:

- SB is the button and acts first preflop; BB is the other occupied seat.
- Equal, positive **pre-hand** integer-chip starting stacks `S`, with `S > BB > SB > 0` and a documented chip denomination.
- Mandatory posts: SB and BB; **no ante**, rake, bounty, ICM or other payouts.
- SB chooses **FOLD** or **SHOVE**. On a shove, BB chooses **FOLD** or **CALL**. Called hands go directly to all-in showdown, no postflop decisions.
- Deal: uniformly choose an unordered two-card SB hand, then a disjoint unordered BB hand from remaining cards. No player sees the other's private cards when acting.
- Uncontested pots, unmatched contributions and ties use explicitly approved rules; equal-stack no-ante game has no side pots.
- Action/chip units and exact policy-conditioned card probabilities are documented and tested.

This is a **research game**, not the state of two remaining players in an otherwise eight-seat hand. The model cannot be silently applied to GG 8-max BTN or SB decisions with earlier folded players/dead money.

Formal chance law and payoff cases: [`mathematical-specification.md`](../specifications/mathematical-specification.md), §§5 and 12. PE0-D must record the fixed example, interpretation and chance law in an approved ADR before code-bearing PE4/PE5 work.

### 5.2 Conditional short-stack expansion

After independent HU validation and new design approvals: antes, unequal stacks, 3-player push/fold, joint-compatible multiple opponents, main/side pots, full 8-seat sequential shove/call/fold trees and exact source-specific tournament scenarios. Scaling is not assured on the available laptop; model validity and rights must be independently examined.

### 5.3 Long-term, not committed

Deeper preflop raise/call/3-bet/4-bet ranges, reshoves, variable sizings, 20–40bb RFI, flop-to-river solving, approximate continuation models, multiplayer equilibrium research, ICM, satellite/bounty, training-data-based models and commercial solver UX. The S0–S0.6 research left 40bb continuation **unvalidated**; it does not belong to the initial MVP.

### 5.4 Explicit non-goals for the engineering MVP

No full GTO Wizard/HRC clone; no real-time poker assistant; no GG parsing in the solver repo; no running CFR during app import/replay; no end-user frontend; no ICM/bounty/payout model; no 8-max production chart; no grading/AI explanations; no commercial range copying; no cloud or paid-solver dependency; no automated approval of output.

## 6. Functional requirements — cards, evaluation and equity

### FR-01 Cards and deck

Canonical 13 ranks, four suits, 52 unique IDs, stable serializable masks, card parsing and duplicate-card rejection. Exhaustive invariants and typed input errors required. Numeric encoding and byte-level serialization are PE1 ADR decisions; do not depend on incidental enum order.

### FR-02 Exact starting hands and 169 classes

Exactly 1,326 unordered private pairs; 13 pair classes (6 each), 78 suited classes (4 each) and 78 offsuit classes (12 each). Export class order must be explicit, stable, hashed/versioned, and reversible by mapping to the relevant exact combo set. A 169-class approximation cannot replace exact blocker-aware reach in solver calculations.

### FR-03 Showdown evaluator

Correct 5-, 6- and 7-card comparison, categories, kickers, ace-low straight, ties, best-five selection and legal input lengths. Required independent validation: full five-card hand-category census; independent seven-card differential checks; known edge cases. Choose custom implementation versus a permissively licensed, pinned evaluator after a provenance/accuracy ADR—not by developer preference alone.

### FR-04 HU showdown equity

For fixed compatible holdings, compute win/loss/tie probabilities across all valid boards or return a **clearly labeled approximation with error evidence**. Fixed disjoint HU private holdings leave `C(48,5)=1,712,304` boards. The system shall reject overlapping hands and conserve total probabilities. Weighted ranges must condition on compatible exact combos rather than treat 169 classes as independent uniform buckets.

**Performance requirement:** do not compute all boards for all pair assignments on each CFR iteration. A complete ordered HU private-pair table has `1326 × 1225 = 1,624,350` entries—approximately 2.78 trillion pair-board evaluations before symmetry/caching. PE3 requires a benchmark and selected cache/sampling strategy **before** large precomputation. Seeded sampling requires uncertainty intervals and validation against exact cases.

### FR-05 Equity-to-solver error propagation

If payoffs rely on sampled equity, report impact/upper bounds or measured sensitivity of payoff error on regret, best-response gain and claimed exploitability. A solver cannot claim precision finer than uncharacterized payoff uncertainty. Pinned seeds give reproducibility, not accuracy.

## 7. Functional requirements — game, chance and payoffs

### FR-06 Game-state and betting model

Typed model for seats, position, pre-hand stack and posted chips, blinds, history, legal action, active player, contributions, pot, terminal status and private information. Invalid/unsupported configurations (including zero/negative chips, `S <= BB`, invalid blind ordering and illegal card reuse) must fail visibly. A larger general betting engine is **not** required to implement the initial binary tree.

### FR-07 Accurate chip transfers

Starting stacks are measured before blinds. Fold, uncontested shove, called all-in and tied showdown award final stacks minus pre-hand stacks. For the equal-stack no-rake initial game, terminal seat utilities sum to zero, with no side pots. Specify any chip-rounding or odd-chip behavior before use; comparisons must not silently mix chips, big blinds and pot fractions. Later unequal-stack/multiway work must independently validate side-pot eligibility and returns.

### FR-08 Private-deal/chance law

The HU game samples a uniform unordered SB combo from 1,326, then a uniform compatible BB combo from 1,225. Every ordered compatible `(SB hand, BB hand)` therefore has probability `1/(1326×1225)` prior to observed actions. Equivalent chance-ordering implementations must demonstrate probability normalization. Opponent private holdings are **never visible** in policy or best-response decisions.

### FR-09 Conditional action observations

An observed SB shove changes BB's posterior over SB private hands according to the **SB shove policy** and card compatibility. The responding BB policy and verifier may condition on BB's own private hand and public shove, not on the realized SB private holding. Require an independently enumerated normal-form calculation of fixed-policy and best-response EV, including blocker-conditioned shove posterior. No unconditional 169-class average may stand in for this information-state calculation.

### FR-10 Finite, versioned action tree

Initial branch set exactly `SB FOLD`, `SB SHOVE`, then `BB FOLD` or `BB CALL`. Nodes carry stable action identity and public history; terminal branches must be complete. Later branches require explicit separate design and quality review; do not silently add calls, limps or raise sizings.

## 8. Functional requirements — solver and independent validation

### FR-11 CFR baseline

Implement vanilla counterfactual regret minimization for the approved two-player extensive-form game. Store legal information sets, cumulative action regrets, reach-aware average-strategy sums, current and average policies, deterministic iteration order and diagnostics. Specify chance included exactly once, each player's own/opponent reach, player-update conventions, regret matching, read/write timing and numeric type in the PE5 ADR **before coding**. Main algorithm must not inspect unavailable private holdings when selecting policy.

### FR-12 Independent normal-form oracle

Provide direct compatible-combo summations of fixed-policy chip EV and best-response action values independently of CFR recursion. It must verify terminal payoffs and posterior conditioning. Analytic fixtures (including simplified 2×2/private-hand cases) must establish correct results independent of the solver's internal accumulation logic.

### FR-13 Best response and solution quality

Compute best responses against the solver's **average strategy**, respecting each decision maker's information. Define `NashConv` (sum of unilateral improvement gains) and any chosen normalized HU exploitability convention precisely, including bb/chip units and whether half-sum is reported. Thresholds and numerical precision requirements must be precommitted in PE6 before inspecting candidate output. An apparently small gap is not meaningful if evaluator/equity error dominates it.

### FR-14 Reproducibility and invariants

Record source commit, compiler/algorithm/evaluator versions, immutable game definition, chance law, action order, precision, iteration rule, seeds and sampling method if relevant. Repeat runs within documented numerical tolerances. Validate normalized policies, zero-sum utility conservation, probability consistency, legal actions and reach behavior at low-probability nodes.

### FR-15 External sanity comparisons

Compare equivalent HU configurations with GTOpen or another independent method only after confirming matching action/game/equity/chance/utility assumptions. A mismatch in approximated equity, action menu or continuation assumptions is not automatically a bug in either solver. Third-party ranges are **not** copied into production goldens.

## 9. Functional requirements — artifacts and application bridge

### FR-16 Research artifact

A research-only output shall include schema version, model identifier, stable action paths, full supported conditional distributions, exact 169-class order, sampling/convergence caveats, input config and content hashes, solver version/commit, quality figures and rejection/low-reach diagnostics. Unreachable/unsupported nodes cannot be silently filled with zeroes or converted to trustworthy advice. Saving the output does not mark it approved.

### FR-17 Durable evidence and provenance

Experiments shall preserve source SHA, code/license/dependency provenance, precise commands/configuration, accepted tests and quality traces, artifact hashes, human review and known limitations in durable versioned records. Temporary directory paths alone are not acceptable evidence. Large raw caches/binaries may remain outside Git but need a stable tracked manifest with reproducible acquisition/build instructions and retention policy. Keep third-party source, trained assets, and our own generated outputs legally distinct.

### FR-18 A1/A2/A3 interoperability contract

Before approving the reference schema or implementing PE8, inspect the **actual checked-in** PokerCoachApp A1 context, A2 strategy result/validator, A3 applicability metadata and source approval packet. Create a pinned `integration-contract.md` and cross-repo golden fixtures verifying:

- decision identity (hand/event/index) and preflop action history;
- tournament/table size/positions, known blinds/antes, pre-action legality, stack and precise source profile;
- distinction between two occupied HU seats and eight occupied seats with folded earlier players;
- action **and sizing** units, 169 ordering, exact node/history identity, mixed strategies and complete frequencies;
- source IDs, version, hashes, provenance, confidence and explicit model/payout limitations;
- supported vs unsupported vs insufficient-context outcomes, unknown or nonmatching source environment, and rejection of bad/incomplete data.

The engine shall **not** modify PokerCoachApp's observed-hand accounting or parse hand histories as a substitute for A1. Compatibility must be verified with shared fixture cases and pinned schema versions rather than assumed from similar names.

### FR-19 Formal production promotion

An A3 reference is created only after the source packet passes source rights, poker assumptions, independent numerical/model review, matrix completeness/fidelity, exact A1 applicability and approved transformation checks. Production approval is an **explicit external decision**; no solver green build, confidence flag, checksum or export script can set it automatically. Strategy-based product analysis may use only the approved source version. When no source matches, the application must not invent a range or grade. Callable equity results carry their own verified capability scope and limitations; equity is not strategic EV or a strategy recommendation.

## 10. Quality model and claims

Every published calculation and reference must label which of the following claims it supports:

1. **Exact rule/accounting result** — deterministic rules and integer chip transfers for stated configuration.
2. **Exact equity result** — exhaustively enumerated within an explicitly specified deck/runout model.
3. **Estimated equity result** — numerical estimate with method, seeds/precision and uncertainty.
4. **Solver result for an abstract game** — finite declared tree with verified optimization/convergence metric.
5. **Poker applicability** — evidence the abstract model matches the target tournament decision.
6. **Production-approved strategy reference** — explicit source, model, rights, reviewer and A3 compatibility approval.

Do not treat (4) as automatically implying (5) or (6). The initial heads-up CFR result may be described as an approximation to equilibrium of its explicitly defined **two-player zero-sum game** if validated; it is not “exact GTO for 8-max MTT.” In multiplayer, standard two-player CFR-to-Nash guarantees do not transfer; report per-seat/deviation evidence and avoid unproven equilibrium claims. Chip-EV baseline excludes payout/bounty/ICM effects and requires limitations where relevant.

## 11. Performance, resource and cost constraints

- **Zero paid research dependency for initial MVP:** no cloud GPU, subscription or licensed range purchase without explicit owner approval.
- **Development environment:** use the existing working Rust toolchain and standard development environment. Ubuntu is only a potential future production deployment target, not a current implementation or verification requirement. Do not investigate OS/toolchain/deployment alternatives or change the environment or CI platform configuration. Historical S0.x Windows laptop measurements (i7-1165G7, 16 GB RAM, no CUDA) retain their host context; new measurement requires its own approved scope and budget.
- **Budget is a PE0-D approval artifact:** owner-approved per-spike maximum wall clock, RAM, disk, aggregate time and acceptable performance degradation. This PRD deliberately does not fabricate numeric caps. Tasks must stop/report at the cap and must not turn into unbounded multi-day processes.
- **PE3-B mandatory before complete equity-cache build:** benchmark exact fixed-pair throughput, caching/suit symmetries, cache size, memory, numerical error and feasible stopping/abstraction strategies.
- **Cost/value gate before PE7:** if verified HU results are too expensive to expand or the target GG corpus has too little matchable coverage, explicitly stop, narrow product scenario or consider a separately rights-cleared source rather than pretending HU results can cover 8-max.

Recorded performance may justify implementation change **only through a reviewed ADR or experiment plan**, not silent degradation of accuracy.

## 12. Security, licensing and maintainability

Preserve pinned Rust 1.100.1, edition 2024, tracked Cargo.lock and the root library. Third-party code use must document source commit, license and notices; bundled model weights, training data and numeric outputs need separate provenance review. Avoid AGPL source reuse absent product/legal approval. Use portable Rust and ordinary tooling in the existing development environment. Do not impose platform-specific executable-verification infrastructure. Run reproducible CI for tests, formatting, lint and docs consistency; keep code comprehensible without reliance on one AI agent.

## 13. Repo ownership and integration architecture

**`the-study-poker-engine` owns:** card/combo math, evaluator, equity/ranges, counterfactual game state and utilities, chance model, solving and validated strategy lookup, independent BR/normal-form oracle, performance measurements, EV and supported decision-quality calculations, and structured results with explicit limitations.

**`PokerCoachApp` owns:** authentication/users, GG HH upload/parser, observed HandLedger, normalized A1 decisions/context, A2 strategy recommendation/capability validator, A3 source applicability/approval, analysis-job orchestration, persistence, A4 grading workflow and A5 replayer/UI.

A1 HandLedger reconstructs observed hands; the engine models counterfactual games. Preserve that distinction and cross-repo behavioral fixtures without duplicating the parser or ledger. Future callable analysis returns structured, versioned results with supported/unsupported/insufficient-context outcomes, provenance and limitations. Frozen, separately approved strategy references remain a valid analysis source. This logical architecture selects no HTTP framework, database, queue implementation or deployment topology.

Preserve the existing root library under accepted ADR-0001. Introduce additional
crates only for demonstrated needs and separately reviewed scope.

## 14. Phases and approval gates

| Phase | Authorized goal | Exit requirement | Approval dependency |
| --- | --- | --- | --- |
| **PE0-D** | Read-only design, real cross-repo A1/A2/A3 audit, propose ADRs and resource budget | Approved scoped first game, chance law, independent oracle plan, compatibility risks, future PE1 task | Initial documentation review |
| **PE0-B** | Minimal Rust workspace, CI/test/format/lint, toolchain and evidence policy | Reproducible green skeleton, no poker math | **Separate owner approval** of PE0-D findings |
| **PE1** | Cards/combo/classes/blockers | Exhaustive 52/1326/169 and mapping checks | PE0-B |
| **PE2** | Evaluator | Independent 5-card census and 5–7-card differential evidence | PE1 + evaluator ADR |
| **PE3** | Exact HU fixed-combo and blocker-conditioned weighted range equity | Independent oracle, actual bounded public range verification, complete-only results and resource evidence | PE2 + equity ADR; mandatory **PE3-B** profiling before full cache |
| **PE4** | HU game and terminal utility | Analytic accounting, private-information and normal-form fixed-policy verification | PE1–3 + game/chance ADR |
| **PE5** | Vanilla CFR | Independently validated toy game, exact update/averaging tests | PE4 + CFR ADR |
| **PE6** | Independent BR/exploitability + HU MVP sign-off | Predeclared threshold, error budget, repeatability and reviewer packet | PE5 + verification ADR |
| **PE7** | Conditional multi-player research | Explicit 3-seat first; joint blocker/side-pot/deviation/performance evidence | Separate scope/coverage go/no-go |
| **PE8** | Conditional versioned validated strategy generation | Complete, reviewed source data with separate A3 approval | Exact target model and contract review |
| **PE9** | Conditional callable analysis and A3→A4→A5 integration | Verified structured results, approved matching recommendations, unsupported tests and measured coverage | Separate interface approval; PE8 approval for strategy references |

The more detailed subtask sequencing and stop conditions are in [`implementation-roadmap.md`](../plans/implementation-roadmap.md). PE7–PE9 are **not guaranteed delivery commitments**. Successful PE6 does not authorize PE7. Detailed CFR mathematics may be finalized at the PE5 design gate, but the required choices and independent verification approach must be recognized now.

## 15. Development and verification workflow

Each task follows: review design and mathematical assumptions → approve changes → focused RED test → minimal implementation → focused GREEN → user-run broader suite/benchmarks → independent review of critical logic → evidence packet → explicit owner acceptance. Preserve Codex usage by avoiding redundant full runs. An AI-generated test using the same formulas as AI-generated code is not independent validation.

Codex must not commit, push, merge, deploy, add paid services or broaden the task without product-owner approval. Any new source or algorithm assumption that changes outcomes is versioned and re-reviewed. If the current task cannot meet its accuracy or compute threshold, stop and report the limitation, rather than producing an unreliable fallback recommendation.

## 16. Risk register and controls

| Risk | Mandatory prevention/response |
| --- | --- |
| CFR policy leaks hidden SB cards to BB | Independent BB posterior and legal-information BR oracle; conditional combo tests |
| Chance/reach probabilities double-counted | Explicit joint private-deal law, analytic direct EV oracle, fixed normal-form fixtures |
| Exact equity precompute infeasible | PE3-B profile/budget stop, evaluated caching/symmetry or uncertainty-bounded sample plan |
| Evaluator error contaminates every payoff | Exhaustive 5-card census and independent 7-card differential testing |
| Low nominal exploitability is smaller than payoff noise | Quantify equity and BR numerical error and require meaningful separation |
| Product incorrectly applies HU model to 8-max | Exact source applicability, action-path reach and rejection tests, real corpus assessment |
| Multiway optimization mistaken for guaranteed Nash | Per-seat deviation evidence and careful model-scoped language |
| Postflop leaf models distort 40bb decisions | Keep deep-stack path research-only pending independent accuracy evidence |
| Attribution/data rights uncertain | Source/model/data/output provenance packet and explicit commercial-use review |
| Research evidence disappears in Temp | Durable manifests/configs/commands/hashes and retention policy |
| Feature scope delays product feedback | HU stopping gate and explicit coverage/value decision before PE7 |
| Contract/schema drift between repos | Pinned integration contract and cross-repo golden fixtures |

## 17. Acceptance evidence and status vocabulary

Every phase must record: approved spec/ADR, versioned source and config, test run/summary, independent checks, numerical tolerances, resource measurements, unresolved limitations, reviewer decisions and user acceptance. Distinguish:

- `draft / proposed`
- `implemented`
- `tested`
- `independently validated for specified game`
- `research artifact accepted`
- `source approved for a specific A3 use case`

These are distinct states; no automation can promote one into another solely because a command succeeded.

## 18. Open decisions — do not silently assume

**Before PE0-B:** minimal Rust workspace/modules, HU game/stack and chance configuration, independent normal-form test design, evidence-retention rules, read-only app contract inventory and agreed per-experiment CPU/RAM/disk/time budget.

**Before PE1–PE3:** card IDs/169 order, evaluator licensing/source, independent evaluator oracle, equity representation/cache/symmetry, sampled numerical error budget and PE3-B benchmark.

**Before PE4–PE6:** chip odd-pot/tie conventions, information-set identity, CFR counterfactual/own-reach/update mechanics, numeric type, independent best-response implementation, NashConv/exploitability unit and predeclared tolerance.

**Before PE7:** real GG coverage assessment, exact target eight-seat scenario, actions from earlier folds through downstream calls, card-removal/side-pot rules, multicore compute feasibility and honest multiway quality criteria.

**Before PE8–PE9:** actual A1/A2/A3 runtime contract, schema version and rejection fixtures, reference transform, provenance/rights, 169-class frequency fidelity, low-reach policies, approved limitations and human source promotion.

Open decisions are tracked as proposals in [`../decisions/README.md`](../decisions/README.md); location in a draft does not mean approval.

## 19. Historical PE0-D work candidate (design/read-only)

This section records the original design-stage scope. It is not the current
work queue: accepted ADR-0001–0004 and subsequent task evidence govern the
implemented foundations, while the 2026-12-07 directive governs this cleanup.
It authorizes no repeat investigation or next implementation phase.

Following owner approval of this reconciled documentation **as a baseline for research planning**, the first Codex task is strictly **PE0-D**. It should:

1. Read all docs and the real engine repository, with a read-only inspection of PokerCoachApp A1/A2/A3 if accessible via a supplied local path.
2. Propose exact HU game definition, chance law, payoff and independent oracle fixtures, not implement them.
3. Audit evaluator candidate/licensing and current app interoperability; identify gaps without inventing interface fields.
4. Propose the minimal Rust module layout and a measurable developer-laptop resource envelope.
5. Draft necessary ADRs, acceptance/stop conditions and the small PE0-B/PE1 execution plan.
6. Report issues for owner approval and stop at `PE0-D — READY FOR REVIEW`.

**Not authorized in PE0-D:** Rust dependencies, workspace bootstrap, CFR, evaluator/equity implementation, charts, A3 provider, commits/pushes or deployments. PE0-B is separately approved only after design decisions are reviewed.

## 20. Long-term definition of success

The Study Poker Engine succeeds when it can reliably generate **legally usable, auditable, reproducible, version-specific** strategy sources and when The Study can match them correctly to real observed hands, explain their limitations, and avoid fabricating advice in unsupported situations.

The long-term asset is the combination of **correct mathematical models + independently assessed strategy quality + explicit scenario applicability + controlled reference provenance**—not the mere existence of a solver binary.

## 21. Approval record

- **v0.1:** original full PRD draft created in conversation and copied into `docs/PRD/poker-engine-prd.md` by the product owner.
- **v0.2:** reconciled replacement drafted against the v0.2 architecture, mathematics, roadmap and the 2026-12-03 review; implements documented review findings without implying that PE0-D ADRs are already accepted.
- **Historical v0.2 status:** **DRAFT — review pending**. The current product direction is aligned by the 2026-12-07 owner directive; acceptance of documentation does not authorize another implementation phase or approve strategy references.
