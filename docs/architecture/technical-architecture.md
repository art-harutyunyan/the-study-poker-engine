# The Study Poker Engine — Technical Architecture

**Version:** 0.2 — review revisions  
**Status:** DRAFT — design proposal, not approved for implementation  
**Companion:** `docs/PRD/poker-engine-prd.md` (existing PRD in the user's repository)  
**Scope:** Initial heads-up NLHE push/fold research engine; future extensions are explicitly conditional.

## 1. Architectural objective

Build an **offline, reproducible, independently testable mathematical research tool**. The initial deliverable is a heads-up (HU) small-stack push/fold solver, **not** a general NLHE solver and **not** a production strategy dataset. The engine creates research artifacts; PokerCoachApp consumes **only separately approved, frozen references** through its existing A2/A3 contracts.

```text
the-study-poker-engine (Rust; offline)
  Card model / combinations / blocker rules
      -> Evaluator -> Equity & conditional showdown values
      -> HU push/fold game/payoffs
      -> CFR training -> Independent best-response verification
      -> Research export + validation evidence
                           |
                   explicit review/approval
                           v
PokerCoachApp (TypeScript)
  approved JSON reference -> A3 matching -> A4 grading -> A5 Replayer
```

**Non-goal:** moving PokerCoachApp's GG hand-history parser, replay logic or `HandLedger` into this repository. The ledger is an observed-hand reconstruction component; the engine models counterfactual games. Reuse *behavioral test vectors and explicit rules*, not a presumed shared runtime dependency.

## 2. Proposed PE0-B repository layout

**PE0-D proposal for PE0-B:** start with one root `study-poker-engine` library crate, no external dependencies and no CLI until a reproducible experiment needs it. The conceptual target below will be created incrementally during separately authorized PE0-B work. The exact PE0-B and PE1 file ownership is in the focused plans under `docs/plans/`.

```text
the-study-poker-engine/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── src/
│   └── lib.rs
├── .github/
│   └── workflows/
│       └── ci.yml
└── docs/
```

Cards and combinations, evaluator, equity, game/accounting, solver, independent verification, and reference export begin as modules within the root crate when their implementation phases require them. Multiple crates may be introduced later only when measured build, dependency or reuse needs justify the change.

## 3. Ownership and interface boundaries

| Boundary | Owns | Must not own |
|---|---|---|
| Cards & combos | Stable card IDs, 52-card mask, 1,326 combos, 169 labels, compatibility | Betting policy |
| Evaluator | 5/6/7-card hand strength, ties | Estimated strategic frequencies |
| Equity | Chance enumeration, valid deals, win/tie/loss expectation | CFR regret updates |
| Game model | Seats, public state, contributions, legal HU fold/jam/call, terminal utility | Player knowledge of opponent cards |
| Solver | Regret matching, counterfactual traversal, average policy | Rule interpretation or silent payoff fixes |
| Verifier | Independent BR, exploitability, invariants and differential fixtures | Reusing the solver's strategy-value recursion as its only check |
| Export | Research schema, hashes, full distributions, diagnostics | Automatic production approval |
| PokerCoachApp | HH parsing, A1 context, A2/A3 match, A4/A5 UI and grading | Live CFR solve on hand import |

## 4. Model boundary and scope

**First supported game:** two seats (SB/BTN acts first, BB acts second if facing a shove), no rake, no ante, known equal integer-chip pre-hand starting stacks `S>b_b>b_s>0`, with blinds `b_s` and `b_b` in one-chip denominations; SB can fold or shove and BB can fold or call. The common 0.5bb/1bb structure is an example, not an additional constraint. No non-all-in continuation or side pots in the initial equal-stack model. The exact return, pot and tie rules are in mathematical §5.

An explicit game configuration identifies rules, stacks/blinds, actions, utility convention, evaluator/equity version, solver and numeric settings. Unsupported configurations must fail closed with typed errors, not be coerced into the closest supported tree.

The exact chip-denomination examples (e.g. SB 50, BB 100, initial stack 1,000 chips) are **test examples, not a universal default**. Antes, unequal stacks, multiway and strategic payout effects require new designs and verification.

## 5. Information boundaries

The full game may enumerate both private hands for expected payoff computation. **An information set for SB or BB must condition only on that player's private cards and the publicly observable betting history.** BB must not use SB's exact holding when selecting call/fold; SB must not use BB's holding when choosing shove/fold.

Use exact two-card combos internally. The `169` classes are an export/index convenience, not a substitute for correct blocker-conditioned opponent distributions. If an abstraction groups suit-equivalent combos, it requires a proof/test that game symmetries and information state preserve strategic equivalence.

## 6. Numerical and consistency boundaries

- Contributions, stacks, blinds and uncontested awards use integer chips.
- Showdown expected utilities may be fractional; use specified floating-point precision (or exact rational values in small regression fixtures) with a documented tolerance.
- Terminal utilities are final stack **minus pre-hand stack**, never gross pot won treated as net profit.
- With two players, no rake and no external payouts, each terminal's utilities must sum to zero.
- Chance events must exclude overlapping hole cards and boards; conditional probabilities must normalize against compatible deals.
- Run results must identify source revision, rules/config hash, evaluator/equity method, algorithm/version, seed if used and output hash.

For a detailed equation and invariants proposal see `docs/specifications/mathematical-specification.md`.

## 7. Solver design

Start with deterministic full-traversal **vanilla CFR** for the precisely defined HU zero-sum extensive-form game, and separately compute best-response gain against the **average** strategy. CFR+, DCFR, sampling, parallelism and caching are future optimizations and must not mask game-model defects.

Convergence of an abstract game does **not** imply that the game represents all real tournament poker. Only the HU finite perfect-recall two-player zero-sum guarantee is relevant to the first milestone. Multiway games require new quality and interpretation standards.

## 8. Independent verification architecture

Use multiple independent lines of evidence rather than one implementation's tests:

1. Combinatorial invariants (52 / 1,326 / 169 / 6-4-12).
2. Evaluator category checks and independent evaluator comparison.
3. Exact board/runout and hand-calculated terminal-payoff cases.
4. Alternative/oracle equity calculation on a controlled fixture subset.
5. Toy games with mathematically known values or policies (e.g. Kuhn poker).
6. Independently coded HU best-response verifier.
7. Reproducible solver reruns and documented numerical tolerances.
8. External GTOpen comparison **only when its tree, ante, payoff and action abstractions match**; mismatched output is diagnostic, not a correctness golden.

For every solver phase, define acceptance thresholds *before running the candidate*; green unit tests alone never constitute production range approval.

## 9. Artifacts, compatibility and promotion

Two deliberately distinct formats:

**Research artifact**: configuration, per-information-set exact-combo policy (or documented representation), convergence evidence, tests, hashes, limitations. Always marked `research-only`.

**Production A3 reference**: reviewed versioned manifest, exact node IDs, complete 169-class action-plus-sizing frequencies, provenance and explicit source matching; governed by the PokerCoachApp A3 reference approval gate. Never silently convert a research export into `approved`.

A future adapter must verify exact unit and label mappings (e.g. chip additions vs raise-to-chips, SB/BTN vs position names), history/node identity, ante structure, stack profile, frequency normalization, incomplete/low-reach conditions and scope exclusions.

## 10. Defined proposals and remaining decisions

The initial HU game/accounting convention in mathematical §§1 and 5 is **defined and reviewed, pending product-owner approval**. Card representation in mathematical §2 is **defined and proposed, pending product-owner approval**: ID `4 * rank_index + suit_index`, ranks `2..A`, suits `c,d,h,s`, ascending card-ID pairs, and the specified canonical 169-class order. These conventions require approval, not another design investigation; neither is an Accepted ADR.

The remaining decisions are:

1. Root-crate proposal approval; later module details and CLI shape when needed.
2. Self-written versus permissively licensed hand evaluator; legal/provenance check.
3. Which exact equity precomputation/cache architecture fits available laptop compute.
4. Versioning of future artifact serialization beyond the defined card convention.
5. Regret/strategy numeric representation and deterministic reduction order.
6. Best-response implementation independence and numerical thresholds.
7. First game stack range and resource budget; always support explicit config.
8. Research artifact schema and eventual A3 transformation.

Record each material approval as an ADR in `docs/decisions/`, linked from its index. Do not infer approvals from a passing experiment.

## 11. Implementation guardrails

- No cloud spend, paid solver, or unreviewed copied range data during MVP.
- No installation of third-party execution dependencies until audited and approved.
- No user-facing GTO claim based only on CFR iterations.
- No commit/push/merge/deploy by Codex without explicit approval.
- Small staged changes: focused RED -> implementation -> focused GREEN -> independent/broad verification -> review gate.


## 12. v0.2 review requirements: feasible HU validation before scaling

The first game is an **actual two-occupied-seat HU game**, not an 8-seat table that has folded to SB or BTN. Fix the interpretation of stacks as **pre-hand** stacks and explicitly deduct each posted blind. Initial exact game: `S>b_b>b_s>0`, SB/BTN acts first, and every SB shove is a shove of the full pre-hand stack `S` (including chips already posted). BB's `CALL` matches the total to `S`; no ante/rake/side-pot. A different seat-count, ante or action model must get a different game ID.

At the initial private deal, ordered pairs `(h_SB,h_BB)` must be disjoint. Their unconditional probability is `1/(1326*1225)` for a uniform deck; alternative chance ordering must give equivalent probabilities. **All** strategy and best-response action choices must respect each player's information state, not just use legal info-set key names.

Use two independent computational paths:

1. CFR/traversal implementation under a fully approved PE5 convention.
2. Direct-form HU push/fold payoff/BR calculator that sums compatible combo weights and showdown utilities without calling CFR's recursion.

Before building a complete private-pair equity table or large cache, perform a **time-limited benchmark** on the intended development machine. Full ordered compatible private pairs number `1326*1225=1,624,350`, each with up to `C(48,5)=1,712,304` legal boards. Re-evaluating exact boards per CFR iteration is prohibited as an unexamined default. Propose explicit RAM/storage/time budgets, cache/suit-symmetry plan and any sampled-value error budget.

## 13. Cross-repository source approval and evidence

Before reference generation, inspect the **actual** A1 context, A2 recommendation result/validator and A3 source approval specs from PokerCoachApp. Freeze a versioned compatibility contract covering decision identity, stage/table/stack/ante/action history, position, legal actions, action-vs-size units, exact 169 ordering, source IDs, limitations, confidence, full frequency distributions and unsupported/insufficient states.

Keep solver **research evidence** durably: pinned source revision, config, test/benchmark logs or defensible summaries, hash manifest, errors, memory/runtime, reviewer findings and export. A temporary-folder archive alone is not sufficient. Never treat convergence of a mathematical abstraction as proof the strategy matches an 8-max tournament decision.
