# Architecture Decision Records (ADR) — Index

**Current chronological update — 2026-12-10:** P2.2 is owner-accepted at
`b9c47e1daf8df4c93b17381ee4d83ac3338a91c6` after external review and CI #75
(`48546095113`), baseline298/0/3. P2.3 design and implementation are explicitly
approved; see [the focused record](../reviews/pe6-4-p2-3-source-integrity.md).
This supersedes older pending/unauthorized statuses below within P2.3 only.
Integrity is not genuine-generation provenance; P2.4/later work remains gated.

**Status:** ADR-0001, ADR-0002 and ADR-0003 Accepted; ADR-0004 Accepted only for exact equity semantics and exact-first architecture. Its original API/resource proposals retain their historical approval boundary; subsequent PE3/CLI acceptance is recorded separately. ADR-0005 is Accepted by explicit PE4.2 owner approval, 2026-12-08. ADR-0006 is ACCEPTED by explicit owner approval, 2026-12-09, following independent review and CI #64. PE5.2 is owner-accepted after external review and CI #65; PE5.3 is owner-accepted after external review and CI #66. PE5.4 is owner-accepted after external review and CI #67; PE5.5 and final scoped PE5 accepted after external review and CI #68; PE6.1 and PE6.2 are owner-accepted after external review and CI #70/#71. PE6.3 is owner-accepted after external review (0/0/0), CI #72 (48521847068) and ordinary baseline280/0/3. ADR-0007 criteria are owner-approved. P1 is owner-accepted after external review0/0/0 and CI #73 (48527017720). ADR-0008 architecture is accepted within scope; P2.1 is owner-accepted after external review0/0/0 and CI #74 (48534593676), baseline290/0/3. Only P2.2 exact outcome representation is newly authorized, with focused design approval recorded. P2.3 and genuine execution remain unauthorized. Other remaining entries are a proposed decision inventory. This index is not a substitute for individual approved ADRs.

The team should record each consequential architectural, numerical or licensing decision using one short Markdown ADR. Approval belongs to the product owner after review, not to Codex or a passing test suite.

## ADR format

Create files named `ADR-0001-short-title.md` etc. using:

```markdown
# ADR-0001 — Decision title

Status: Proposed | Accepted | Superseded
Date: YYYY-MM-DD
Decision owners: ...

## Context
What is the decision and why does it matter?

## Options considered
Option A / B / C and their tradeoffs.

## Decision
What exactly is selected? Define scope and exceptions.

## Consequences
What we gain, lose, and must validate.

## Validation / follow-up
What evidence could cause us to revise it?

## References
PRD / mathematical spec / tests / review evidence.
```

## Decisions to write before affected code

| ADR | Decision | Status / approval stage |
|---|---|---|
| [ADR-0001](ADR-0001-rust-foundation.md) | One root library crate, edition 2024, Rust 1.100.1 and locked dependencies | Accepted — explicit PE0-B Task 1 authorization, 2026-12-03 |
| [ADR-0002](ADR-0002-card-representation.md) | Card IDs, strict text, masks and future combination/169-class order | Accepted — explicit PE1 Task 1 authorization, 2026-12-03; only card implementation authorized now |
| [ADR-0003](ADR-0003-hand-evaluator.md) | Exact standard-library-only hand evaluator | Accepted — explicit PE2 Task 1 owner authorization, 2026-12-04 |
| [ADR-0004](ADR-0004-equity-semantics.md) | Exact heads-up showdown equity and exact-first streaming architecture | Accepted within scope — PE3 Task 1; Task 2 blocked on API/control and initial resource-envelope approval; caching/sampling and later choices unapproved |
| [ADR-0005](ADR-0005-heads-up-push-fold-game.md) | Restricted HU push/fold game, integer-chip settlement, chance/information and fixed-policy utility semantics | ACCEPTED — PE4 contract accepted 2026-12-08; scoped PE4 finally owner-accepted and merged in PR #7, recorded 2026-12-09; no PE5 implementation authorization |
| [ADR-0006](ADR-0006-vanilla-cfr-mathematical-contract.md) | Vanilla CFR reach/values, signed regrets, simultaneous snapshots, own-reach averaging and Kuhn verification contract | ACCEPTED — explicit owner approval 2026-12-09 after independent review (0/0/0) and CI #64; PE5.2 accepted after review/CI #65; PE5.3 accepted after review/CI #66; PE5.4 accepted after review/CI #67; PE5.5 and final scoped PE5 accepted after review/CI #68; PE6.1/PE6.2 owner-accepted after external review and CI #70/#71; PE6.3 owner-accepted after review/CI #72; scoped ADR-0007 criteria approved; P1 owner-accepted after review/CI #73; P2.1 owner-accepted after review/CI #74; only P2.2 newly authorized, design approved |
| [ADR-0007](ADR-0007-solver-quality-acceptance.md) | Independent quality metrics, numerical uncertainty and restricted HU acceptance criteria | ACCEPTED within scope — explicit owner approval 2026-12-10; criteria/checkpoints do not authorize execution |
| [ADR-0008](ADR-0008-genuine-payoff-source.md) | Genuine canonical exact preflop payoff source | ACCEPTED within scope — explicit P2.1 owner request 2026-12-10; P2.1 owner-accepted after review/CI #74; only P2.2 exact outcomes authorized, design approved; P2.3/genuine execution gated |
| Future ADR (unassigned) | Multi-player verification and supported-model claims | PE7; previous unused inventory placeholder0008, not an accepted ADR |
| ADR-0009 | Research artifact schema and separate A3 promotion process | PE8 |

## Existing direction (NOT automatically approved ADRs)

- Separate solver repository, offline execution, frozen JSON consumption and no live CFR in PokerCoachApp are product-level decisions discussed to date.
- Initial HU push/fold is the **engineering MVP**, not the full 8-max application reference.
- GTOpen is an external research comparator. Its fitted deep-stack continuation models are **not** approved as a production source.
- No paid service or cloud compute is required for PE0–PE1.
- Commercial/reference data rights and attribution remain separate from open-source software licenses.

Record any change to these boundaries explicitly instead of quietly editing them away.


## Additional v0.2 ADR gates

Before the relevant implementation stage, also explicitly decide and record:

- `HU initial game/chance law`: exactly two occupied seats, pre-hand stack interpretation, private deal ordering and conditional-posteriors (PE0-D / PE4).
- `Payoff/equity resource and uncertainty budget`: exact vs sampled, caches, deterministic builds, acceptance error and stop limits (PE0-D / PE3).
- `Independent normal-form oracle`: direct expected chip-EV and best response as a separate validation pathway from CFR traversal (PE0-D / PE4–PE6).
- `Research evidence retention`: durable configurations, logs/evidence, artifact hashes and legal/provenance separation (PE0-D).
- `Product applicability / A3 source contract`: precise eight-handed scenario reach and typed noncoverage, full node/size/matrix/provenance/limitation mappings (PE0-D discovery; PE7–PE9 approvals).

PE0-D was **design and read-only source inspection**, with documentation corrections allowed; PE0-B was a **separately approved** bootstrap, and no accepted ADR is inferred merely from placement in this index. The original game/card proposals, decision timing and deferred choices are summarized in [`../reviews/pe0-d-design-validation.md`](../reviews/pe0-d-design-validation.md). ADR-0002 now records explicit card/convention approval; the initial HU game remains governed by its separate ADR-0005 gate.
