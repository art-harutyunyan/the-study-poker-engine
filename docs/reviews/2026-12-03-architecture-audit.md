# The Study Poker Engine — Independent Documentation Architecture Review

**Date:** 2026-12-03  
**Review status:** COMPLETE — revisions required before implementation approval  
**Scope:** five supporting documents supplied in `the-study-poker-engine-supporting-docs-v0.1.zip`, cross-checked against the PRD v0.1 text drafted in this conversation and prior S0/S0.5/S0.6 research findings. The actual on-disk PRD in the user's VS Code workspace could not be byte-for-byte inspected; conclusions about that file are based on the complete PRD draft shared in this conversation.  
**Method:** source-by-source review, cross-document requirement traceability, mathematical invariants, algorithm architecture and phase-gate audit. This is a document review, **not** a code review, mathematical proof, benchmark execution, professional legal opinion, or poker-strategy validation.

## Executive decision

**Conditional approval of the direction; do not authorize PE1–PE6 implementation against v0.1 as though it were fully specified.** The technical strategy is coherent: separate offline Rust engine, validated HU push/fold first, independently checked output, and explicit A3 promotion. However, several details will generate major rework or false accuracy claims if left implicit.

**Authorize a narrowly scoped PE0 design-resolution pass** after fixing the blocking specifications below. PE0 may inspect and set up tooling as expressly approved; no CFR, evaluator dependency, or strategy output receives automatic approval.

## Finding register

Severity: **BLOCKER** = must resolve before the affected implementation phase; **IMPORTANT** = resolve in its stated gate; **IMPROVEMENT** = quality/operability refinement.

| ID | Severity | Affected stage | Finding and exact corrective decision |
|---|---|---|---|
| F01 | **BLOCKER** | PE0 / PE4 | **Define the initial game precisely.** `SB/BTN` heads-up with exactly two occupied seats is *not* automatically equivalent to `SB vs BB` at an 8-player table after six folds, nor to 8-player BTN RFI. Define exact seats, deal/chance model, effective/action stacks, positions, posts, and the meaning of `stack=S` (pre-hand vs after-post). Add a versioned example with exact numeric outputs. |
| F02 | **BLOCKER** | PE0 / PE5 | **CFR chance normalization / update order remains underspecified.** The math draft intentionally omits full π and counterfactual conventions; that is appropriate as draft but not code-ready. Write an unambiguous, executable HU tree specification with normal-form reference equations, simultaneous vs alternating updates, chance included exactly once, own-reach average-strategy weights, action order, and deterministic numeric types. Include analytic 2×2 / two-private-hand examples independent of CFR traversal. |
| F03 | **BLOCKER** | PE0 / PE3 | **The exact-equity workload can overwhelm the MVP.** A fixed disjoint pair requires 1,712,304 boards. Across all ordered compatible HU combo pairs there are `1326 × 1225 = 1,624,350` pairs — about 2.78 trillion board-pair evaluations before suit reductions/caching. A solver cannot evaluate every board for every pair per iteration. Design/benchmark payoff-table construction and symmetry or caching first; introduce a hard runtime/RAM/storage ceiling and fallback to a declared, error-bounded method. Do not claim production-exact equity if sampled. |
| F04 | **BLOCKER** | PE0 / PE4–6 | **Protect imperfect information in the *whole* solver, not only information-set keys.** A full joint deal may be enumerated for payoff, but action policies/BR may not condition on hidden holdings. Specify `P(BB hand | SB shove, BB hand, strategy, legal deal)` and verify it with an independently enumerated normal-form oracle; avoid using unconditional 169-class means at responding nodes. |
| F05 | **BLOCKER** | PE0 / PE7–9 | **Explicit product-coverage bridge missing.** The HU engineering MVP cannot be applied to GG 8-max hands by relabeling positions. Define the first production-target scenarios, exact 8-player ante/posts, fold history, effective stacks, permitted action family, and node reach. Specify how earlier players' folding decisions and subsequent multiway calls are modeled. Add measured corpus coverage requirements before committing to PE7/PE8. |
| F06 | **BLOCKER** | PE0 / PE8–9 | **A3 schema and provenance gate lack an executable compatibility contract.** Current drafts describe it but do not list canonical source identity fields, action+size units, 169 ordering, node IDs, confidence/limitations, exact source-matching vs model correctness, and validation rules. Read actual PokerCoachApp A1/A2/A3 contracts before freezing an adapter. Treat source `research-only` and A3 `approved` as separate explicit workflows; test rejection paths. |
| F07 | **IMPORTANT** | PE0 | **PE0 approval order is circular.** Architecture says toolchain setup after architecture approval; roadmap says PE0 resolves architecture. Split PE0 into read-only inspection/ADR proposals, owner approval of minimal design, then toolchain/CI bootstrap. A generic PE0 authorization does not preapprove every ADR. |
| F08 | **IMPORTANT** | PE2 | **Evaluator independence needs an actual strategy.** Specify independent 5-card exhaustive census, 7-card cross-implementation comparisons, dependency/license provenance and evaluator version pin. One evaluator implementing both production and tests is not independent evidence. |
| F09 | **IMPORTANT** | PE3 / PE5 | **Specify numerical uncertainty propagation.** Sampled equity influences terminal EV, regret, and BR; a small reported exploitability may be smaller than equity sampling error. Define uncertainty budget and independent held-out-seed comparison before solver accuracy claims. Prefer exact cached HU terminal equity if measured feasible, but avoid absolute requirement without budget. |
| F10 | **IMPORTANT** | PE4 | **Betting-rule edge cases must be identified even if initially unsupported.** Enforce `S > BB`, SB < BB, blinds deducted from starting stacks, fold and uncalled all-in accounting, integer denomination, zero rake, tie/odd-chip convention. Document no initial ante, equal stacks, no side pots and typed errors for unsupported configs. |
| F11 | **IMPORTANT** | PE5–6 | **Independent BR acceptance is too vague.** Define NashConv vs half-sum exploitability names and units; calculate gains against *average strategy*; use full legal-info BR, not hindsight conditional on hidden hands. Fix numeric tolerances and convergence progression before looking at candidate results; quantify runtime. |
| F12 | **IMPORTANT** | PE6–7 | **External benchmarking and multiway limits.** GTOpen's internal models/equity caches may be approximate even for nominally matched games; identical labels/actions are insufficient. Require verified chance, equity, state, chip/payoff and sampling model equivalence before classifying a disagreement as a bug. HU exploitability is not a valid direct multiplayer Nash certificate. |
| F13 | **IMPORTANT** | PE0 / project | **No fixed research evidence retention policy.** S0.x experiments lived in temporary archives. Keep manifests, exact commands, source SHAs, configs, test summaries and hashes in durable storage; optionally retain compressed reproducible raw records with size/licensing rules, never untracked Temp as sole evidence. |
| F14 | **IMPORTANT** | PE0 / workflow | **No formal cross-repo contract verification ownership.** Add a pinned `integration-contract.md`, golden cases, explicit version compatibility and CI verification for A3 artifact exports, independent of the app's HH parser. |
| F15 | **IMPROVEMENT** | PRD / roadmap | **Stop/go thresholds currently too qualitative.** Set a developer-laptop CPU/RAM/disk/time budget; define exact milestone pass/fail/evidence packet and a kill criterion if HU solver R&D delays product validation. Tie PE7 and reference delivery to observed GG corpus coverage, not just a theoretical 8-max scenario. |
| F16 | **IMPROVEMENT** | docs | **Promote documentation consistency to CI.** Validate relative links, capitalization (`docs/PRD/`), no ambiguous approved/draft status, ADR links, traceability IDs, JSON examples, markdown and terminology. Avoid adding Cargo dependencies or multiple crates before ADR acceptance. |

## Mathematical design checks

### Correct as written

- `C(52,2)=1326`; pair/suited/offsuit class multiplicities 6/4/12 and 169 total.
- `C(48,5)=1,712,304` legal boards for **fixed disjoint** HU private combos.
- Five-card category census listed in the mathematical spec is the standard 2,598,960 count and categories sum correctly.
- HU equal-starting-stack fold terminal `(-SB,+SB)`; shove-and-BB-fold `(+BB,-BB)`; called shove `((2e−1)S,−(2e−1)S)` are correct **with the stated pre-hand stack and no-rake assumptions**.
- Conditional blocker weighting is correct in its simple range-conditioning form.
- The draft correctly excludes opponents' hidden holdings from information sets and separates research proof from production source approval.

### Needed before coding

1. A **full exact private-deal chance law**: SB combo uniformly from 1326; BB combo uniformly from the 1225 compatible remaining combos; probability of each ordered disjoint pair is `1/(1326×1225)`. If enumerating different ordering or conditioning on own hand, record its mathematically equivalent normalization.
2. Closed-form alternative to recursive CFR for this small binary-action game: compute action values directly by summing over **compatible** exact combo pairs and their chance weights. Use it as a truly separate solver/payoff oracle.
3. Explicit **BB posterior** upon seeing an SB shove: `P(h_SB | h_BB, shove) ∝ 1[disjoint] × P(h_SB | h_BB) × σ_SB(shove|h_SB)`. BB's response and BR must not peek at actual SB hole cards.
4. Spell out **CFR reach factors**, the distinction between player reach, opponent+chance counterfactual reach, and average-strategy reach. The high-level draft warns about this but leaves code-level choices open.
5. A test proving strategy aggregation from 1,326 exact combos into 169 classes does not silently turn unreachable or very-low-reach response nodes into apparently reliable recommendations; use documented conditional/reach weighting.
6. A reproducible, bounded method for equity lookup and accuracy checks; no Monte Carlo estimate should be quietly treated as a fixed exact payoff oracle.

## Source-by-source findings and fixes

### 1. `docs/PRD/poker-engine-prd.md` — product scope

**Strengths:** crisp product/engine separation; trust model; HU vs 8-max distinction; explicit non-goals; product-owner approval gate. The draft PRD is the correct *conceptual* starting point.

**Changes required:** add explicit first product-use-case definition and corpus-coverage success metric; distinguish **deterministic exact rules**, **exact equity**, **sampled equity**, and **approximate solving** as separate quality states; pin resource caps; state initial HU solver is a *research proof*, not a committed shortcut to 8-player advice; identify source-product compatibility as a deliverable with real A1/A2/A3 contract audit. Review the on-disk copy for formatting and exact content, since only the conversational PRD draft was available here.

### 2. `docs/architecture/technical-architecture.md` — component boundaries

**Strengths:** offline-first, no duplicate HH parser, separate verifier and export, tests rather than agent trust, minimal crates.

**Changes required:** separate game/payoff oracle from CFR; add research evidence retention, versioned interface contract and compute budgets; clarify PE0's approval ordering; formalize hidden-information constraints; explicitly stop if a prospective product case is inapplicable.

### 3. `docs/specifications/mathematical-specification.md` — mathematics

**Strengths:** correct enumeration, evaluator taxonomy, exact terminal net-chip payoffs, blocker conditioning, own-reach average strategy and separate BR.

**Changes required:** fully instantiate the CFR and chance equations before PE5; define pre-hand stacks and private deal normalization now; add independent direct-payoff formulas and BB conditional posteriors; specify numeric precision and sampled-equity uncertainty budget; distinguish probability estimates from strategy-quality evidence. As a draft the formulas are sound directionally, but **not implementation-complete**.

### 4. `docs/plans/implementation-roadmap.md` — delivery/exit gates

**Strengths:** small phases, risk gates, independent review, intentional stop after HU and multiway reapproval.

**Changes required:** split PE0; introduce **PE3 performance/profiling gate before payoff matrix precomputation**; require a normal-form baseline at PE4/PE5; add a product-coverage assessment before PE7, a research-data retention task, and exact A3 contract audit before PE8. Add stop/go consequences, not just tests to run.

### 5. `docs/decisions/README.md` — ADR inventory

**Strengths:** approval ownership, useful per-phase ADR list, explicit separation of past decisions from formally accepted records.

**Changes required:** add ADR for `initial HU model and chance law`, `equity-budget/accuracy`, `separate independent oracle`, `research evidence retention`, `exact app artifact compatibility`, and `product-coverage go/no-go`. Move decision timing earlier than the code it influences. ADR numbering can be changed now, before any have been accepted.

### Documentation index `docs/README.md`

**Strengths:** correctly labels files as drafts and sets review sequence.

**Changes required:** link design review and contract matrix; distinguish design acceptance from implementation authorization; establish evidence package/checklist.

## Cross-document traceability: mandatory gate evidence

| Requirement | Spec/ADR | First test or evidence | Owner gate |
|---|---|---|---|
| 52 / 1326 / 169 / masks | Mathematical §§2, 10; card encoding ADR | Exhaustive combinatorial tests + independent property test | PE1 |
| Five-to-seven-card evaluation | Mathematical §3; evaluator ADR | Exhaustive 5-card census, independent 7-card comparison | PE2 |
| Exact or error-bounded showdown equity | Mathematical §4; equity ADR | Deterministic hand-pair oracle, conditioned ranges and performance benchmark | PE3 |
| No-rake chip conservation / payoffs | Mathematical §5; game ADR | Closed-form fold/shove/call fixtures, independent normal-form calculator | PE4 |
| Hidden-card safe information sets | Mathematical §§1,6–7 | BB posterior checks, no-peeking best response, private-deal normalization | PE4–6 |
| Correct CFR / average strategy | Mathematical §7; CFR ADR | Independent toy games and analytic binary-game equilibrium / regret verification | PE5 |
| Independent best response / quality metric | Mathematical §8; BR ADR | Certified definitions, repeated best-response gain/threshold checks | PE6 |
| Multiway joint card removal and caveats | Future mathematical extension + ADR | Three-way exhaustive toy cases, side pots, deviation measures | PE7 |
| Source-generated reference quality | Existing PokerCoachApp A3 approval spec | Matrix-completeness, provenance, freeze and reviewed exact version | PE8 |
| Live product applicability and grading | Actual A1/A2/A3 contract + integration matrix | Supported/unsupported and source-match fixtures, measured HH corpus coverage | PE9 |

## Specific amendments needed before first code-bearing authorization

**A. PE0 should be split into two authorization gates:**
- `PE0-D` (design/read-only): inspect both repositories and actual A1/A2/A3 contracts, resolve first game/chance law, research existing evaluator choices and decide minimal Rust layout; produce proposed ADRs and realistic resource budget. No new dependencies, solver algorithms or production data.
- `PE0-B` (bootstrap): *only after approved ADRs*, create workspace, pinned toolchain, CI and minimal test harness. No poker math implementation.

**B. Introduce a bounded feasibility spike before full HU equity matrix construction:** on the actual laptop, time representative fixed-pair exact showdown, bounded cache creation, and a micro-regret update; estimate total run budget from observed data. Revisit algorithm/data representation before committing to large precomputed tables.

**C. Require a normal-form independent oracle:** the first HU binary fold/shove/call model admits direct opponent-combo summations for strategy payoffs and best responses. This must be separate from CFR recursion, letting PE4–PE6 verify hidden-card-safe behavior without needing a full second solver.

**D. Explicitly approve the first potential product reference's scenario before starting PE7:** exact 8-seat action path (including earlier folds), ante and stack model, all-in options and ability of multiple downstream players to call. If this cannot be solved within the declared budget, take the `no unsupported advice` product route instead of silently mapping HU to 8-max.

**E. Promote approved references only by a deliberate external review:** archive full source game/tree, input and output hashes, exact/approximate equity mechanism and errors, strategy quality, limitation strings, artifacts and full matrix comparison. Never auto-set approval based on test status.

## Final recommendation

**Direction: ACCEPT. Document set v0.1: REVISE. Solver implementation: NOT YET APPROVED.**

1. Fix F01–F06 specifications (design gates; not necessarily fully implement all future multiway logic today).
2. Address F07 and F13 in the PE0 process and documentation index.
3. Adopt the performance gate and independent normal-form oracle as mandatory.
4. Review the exact on-disk PRD copy against the conversational version before first commit.
5. Approve `PE0-D` only. Review its ADRs and contracts before the first Rust scaffold.

This prevents avoidable back-and-forth but does **not** eliminate genuinely experimental unknowns, especially multiway computation and future 40bb postflop valuation.
