# The Study Poker Engine — Phased Implementation Roadmap

**Version:** 0.2 — review revisions  
**Status:** DRAFT — planning only; phase gates require explicit approval  
**Inputs:** existing `docs/PRD/poker-engine-prd.md`, `docs/architecture/technical-architecture.md`, `docs/specifications/mathematical-specification.md`

**Status reading:** original PE0/PE1 planning labels below are historical design
context, not a reset of implemented foundations or their accepted ADRs. Current
PE3 completion remains subject to its active checklist and final owner acceptance.
This cleanup grants no next-phase implementation authorization.

## Guiding delivery contract

**Primary engineering MVP:** independently validated heads-up push/fold solver in a precisely stated two-player NLHE chip-EV game. The approved long-term product direction is a callable Rust analysis backend: The Study frontend → The Study backend → Rust engine → structured results → backend and frontend visualization. Approved multi-player short-stack references remain a separately gated strategy milestone; a HU research result does not establish tournament applicability.

Use the existing Rust toolchain and development environment. Ubuntu is only a
potential future production deployment target, not a current implementation or
verification requirement; environment investigation or changes and CI platform
changes are outside cleanup scope. The application retains authentication, users,
upload/parsing, observed ledger, decision-context extraction, persistence, analysis
jobs and UI. The engine supplies mathematics and supported analytical results.
Combine verified on-demand equity, approved precomputed strategy lookup and
future solving where measured feasibility permits; every upload need not solve.
No HTTP framework, database, queue or deployment topology is selected here.

Codex implements only one approved, bounded task at a time. Each task: design/assumptions → focused failing test → smallest implementation → focused green verification → independent review / broader verification → acceptance → owner-authorized checkpoint. No commit, push, merge or deployment without explicit approval.

## Stage map

| Phase | Focus | Exit evidence | Dependency |
|---|---|---|---|
| **PE0-D** | Architecture and Design Validation | Completed by Codex; awaiting final product-owner approval | Product-owner review |
| **PE0-B** | Rust Repository Foundation | Not started; green Cargo library, pinned toolchain, lockfile and CI | PE0-D approval and separate PE0-B authorization |
| **PE1** | Cards, exact combos, 169-class mapping, blocker logic | Exhaustive invariants: 52 / 1326 / 169 / 6-4-12; serialization round trip | PE0-B acceptance and card-convention approval |
| **PE2** | Evaluator | 5-card exhaustive counts, 5–7-card comparison, independent evaluator differential checks | PE1 |
| **PE3** | Equity | Exact HU fixed-combo showdown, blocker-conditioned ranges, accuracy/perf evidence | PE2 |
| **PE4** | HU push/fold game + utilities | Legal trees, perfect information boundaries, fold/jam/call payoff proofs | PE1–3 |
| **PE5** | Vanilla CFR | Regret and own-reach average policy, toy-game mathematical fixtures | PE4 |
| **PE6** | Independent BR and quality verification | Approved exploitability convention/threshold, reproducibility, matching-model GTOpen checks | PE5 |
| **PE7** | Limited multi-player research | 3-seat first; side pots, joint blockers, per-seat quality measures; go/no-go for 8 seats | PE6 + separately approved design |
| **PE8** | Versioned validated strategy generation | Full matrices, source provenance, reviewer packet; separate A3 approval | PE7 if target requires 8 seats |
| **PE9** | Callable analysis and PokerCoachApp A3/A4/A5 integration | Structured verified results, reviewed advice for supported scenarios; explicit unsupported outcomes | Separate interface approval; PE8 approval for strategy references |

**Scope protection:** PE7–PE9 are conditional. Finishing PE6 does not demonstrate that an 8-max 10bb game converges cheaply or that outputs can be marketed as GTO. The 40bb RFI/postflop continuation research stays paused unless product priorities change.

## PE0-D — Architecture and Design Validation

**Status:** completed by Codex, awaiting final product-owner approval. No Rust implementation.

**Scope:** documentation audit, mathematical specification review, architecture decision proposals, PokerCoachApp contract inspection, and implementation plans. The [PE0-D report](../reviews/pe0-d-design-validation.md) records the proposed one-root-crate architecture and defined HU game/accounting and card conventions; product-owner approval remains pending.

**Gate:** final product-owner approval of PE0-D. Completion does not authorize PE0-B.

## PE0-B — Rust Repository Foundation

**Status:** not started; separate authorization required. Detailed tasks: [`pe0-b-bootstrap-plan.md`](pe0-b-bootstrap-plan.md).

**Scope:** one root Cargo library, pinned Rust toolchain, lockfile, smoke tests, formatting/linting, and GitHub Actions CI. No poker mathematical logic.

**Gate:** workspace builds, tests, lints and formats in CI; no poker strategy or solver code. CI should use pinned Rust toolchain and locked dependencies when applicable. Document actual commands/results.

## PE1 — Cards and Combinations

**Status:** not started. Depends on PE0-B acceptance and approved card representation. Detailed tasks: [`pe1-cards-combinations-plan.md`](pe1-cards-combinations-plan.md).

- PE1.1 stable card IDs/ranks/suits and parsing/formatting.
- PE1.2 52-card deck mask and duplicate-card rejection.
- PE1.3 1,326 exact unordered two-card combos and compatible pair tests.
- PE1.4 169 canonical labels and 6/4/12 mapping + complete exhaustive checks.

**Gate:** all enumerations exact; no invalid overlaps; reversible labels; independent property tests; no solver work.

## PE2 — Hand ranking

- PE2.1 choose self-implementation versus legally reviewed evaluator dependency and document reasons.
- PE2.2 implement or wrap 5-card ranking with typed error handling.
- PE2.3 extend to 6/7-card best-of-five.
- PE2.4 exhaustive 5-card category census, hand-category/kicker edge fixtures, independent comparator checks.

**Gate:** evaluator verified by independent implementation for a meaningful sample, and exact 5-card category counts.

## PE3 — HU equity

- PE3.1 precise API and unit semantics; fixed exact-combo showdown first.
- PE3.2 valid-board enumeration and win/tie/loss counting.
- PE3.3 conditional opponent-range weighting with card removal.
- PE3.4 performance profiling and caching design (only after measurement).
- PE3.5 independent equity oracle and symmetry/conservation tests.

**Gate:** exact output on approved tractable cases; performance measured on local hardware; no Monte Carlo described as exact. If full pairwise precomputation is too expensive, design a bounded alternative with quantified limitations.

PE3 remains unaccepted. The active product completion checklist is in
[`pe3-equity-plan.md`](pe3-equity-plan.md#active-product-completion-checklist).
T01 and Windows-specific supplemental verification are discontinued and
superseded by owner direction, **not passed**. Historical acceptance counts do
not certify the cleaned implementation.

### Optional analysis interface after PE3 — separate approval required

An early interface may expose already verified evaluator/equity capabilities
before the complete solver exists. It requires explicit owner authorization,
defined structured contracts and limitations, and independent review. It must
not replace or delay PE4–PE6 without a separate product decision. This cleanup
authorizes neither that interface/API implementation nor PE4 or later work.

## PE4 — HU game and utility

- PE4.1 approve exact `SB FOLD/SHOVE → BB FOLD/CALL` information state and legal tree.
- PE4.2 integer chip accounts for blind posts, folds, shove/call and terminal pots.
- PE4.3 expected showdown payoff; proper range/chance conditioning.
- PE4.4 prove/test information restriction (no opponent hole-card leakage), utility conservation and zero-sum.

**Gate:** hand-computed regression outcomes and independent accounting verification; equal stacks/no ante only.

## PE5 — Vanilla CFR

- PE5.1 approve exact counterfactual reach, chance probability and own-reach averaging equations/conventions.
- PE5.2 toy game first (e.g. Kuhn) with externally known equilibrium behavior.
- PE5.3 small HU push/fold CFR with deterministic iteration order.
- PE5.4 average-policy export and iteration diagnostics.

**Gate:** toy game results and full HU tree outputs validate mathematical invariants; no unsupported claims of convergence.

## PE6 — Independent solver verification

- PE6.1 independent best-response verifier using only legal information sets.
- PE6.2 specify exploitability unit and threshold **before candidate run**.
- PE6.3 repeated runs, version/config hashes, numeric variance and performance metrics.
- PE6.4 compare a perfectly matched HU shove/fold GTOpen case where practical; investigate discrepancies, don't cherry-pick.
- PE6.5 publish evidence packet; approve/reject HU engineering MVP.

**Gate:** math reviewer signs off, quality threshold met, repeatability demonstrated, clear source provenance. This does not approve a production 8-max reference.

## PE7 — Conditional multi-player research

**Start with a new design gate.** Explicitly address joint card removal, additional chance combinations, side pots, multiple callers, information-state encoding, multiplayer CFR limitations, performance and per-seat deviation analysis. Start at 3 seats; only expand to 4–8 after measured feasibility. No two-player exploitability guarantee carries over automatically.

## PE8 — Conditional versioned validated strategy generation

Freeze exact source game: position order, seat count, blinds, ante type/amount, stack profile, actions, sizes, algorithm/model, output transformation, complete class distributions, low-reach warnings, license/data provenance, test results and hashes. Send to PokerCoachApp A3 review; do not set production `approved` autonomously.

## PE9 — Conditional callable analysis and application integration

Implement a distinct reviewed reference provider under existing A2 contracts; match scenarios exactly against A1 context; return unsupported/insufficient for uncovered input; grade supported spots via A4, then expose in A5. Explicitly test payout-context limitations and incomplete baseline warnings.

Integrate callable engine analysis through The Study backend with structured,
versioned results, provenance, resource limits and explicit capability scope.
Verify actual application contracts before implementation. Equity is distinct
from strategic EV and decision grading. Retain approved references alongside
on-demand verified calculations; add solving only for measured feasible models.
Application authentication, persistence, parsing, job orchestration and UI stay
in the application. Interface and production strategy approvals remain separate.

## Verification workflow to conserve Codex resources

For routine slices:
1. Codex writes/runs focused RED test.
2. Codex implements minimal change; runs focused GREEN and scoped checks.
3. Codex stops, returns commands for broad unit/format/lint/build checks.
4. Product owner runs/reviews broad checks and supplies results.
5. Codex fixes failures only; independent reviewer checks math-critical phases.
6. Explicit approval to checkpoint/commit.

**No estimate is a commitment.** The S0 research's multiweek timelines are indicative and depend on correctness, performance and available reviewer expertise. Never skip validation to hit a calendar date.

## Historical initial implementation authorization

After final product-owner approval of PE0-D, **PE0-B — Rust Repository Foundation** requires separate authorization. Its scope is the Cargo library and tooling above; PE1 poker code, PE5 CFR, and A3 datasets require their own phase gates.


## v0.2 preflight context and continuing stop/go checks

**PE0-D — Architecture and Design Validation:** completed by Codex, awaiting final product-owner approval; scope and evidence are recorded above and in the PE0-D report. No Rust implementation.

**PE0-B — Rust Repository Foundation:** not started; after PE0-D approval and separate authorization, create the root Cargo library, pinned toolchain, lockfile, smoke tests and CI/test/format/lint checks. No poker mathematical logic.

**PE3-B — performance spike before full cache:** measure representative exact HU pair-evaluation throughput, memory and artifact size; estimate total precomputation cost and choose selective caching, suitable symmetry/abstraction with proof, or accuracy-bounded sampling. Define an explicit stop condition on developer laptop. No unbounded pairwise board enumeration.

**PE4/5 independent reference:** besides the CFR implementation, implement the binary game's direct expected-value formula as a separate verification path and derive BB conditional posterior correctly. Pass fixed-policy and best-response fixtures before treating any equilibrium output as trusted.

**Product-coverage gate before PE7:** select real 8-max short-stack user decision families and audit their frequency in the existing GG corpus against source facts (ante, stack, seats, preflop action). Document that HU solutions do not map to these by relabeling. Explicitly decide whether multiway solve is economically feasible and helpful for The Study; otherwise retain unsupported A3 status and investigate a separate rights-cleared source.

**PE8 contract gate:** obtain the precise runtime A1/A2/A3 schemas and approval packet from PokerCoachApp; verify full 169 matrices, action/sizing units, stack/profile and ante mapping, node-history identity, limitations, model uncertainty and manifests with rejection tests. Research-only output may never silently turn into approved production data.

**Evidence-retention gate at every phase:** store source/config/hash identifiers, bounded run details, results, failures and independent review in a durable versioned location. Large artifacts may remain outside Git if their hashes and recoverable retention method are recorded. Temporary OS storage is not permanent evidence.

**Stop/go:** If correctness, model applicability, or local compute feasibility fails, stop the affected scope rather than widening tolerances or silently simplifying the game. Re-evaluate the first production reference route as a product decision, not as an automatic continuation of solver R&D.
