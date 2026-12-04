# ADR-0003 — Exact hand evaluator

Status: Accepted
Date: 2026-12-04
Decision owner: Product owner
Authorization: Explicit owner approval in the PE2 Task 1 request.

## Context and alternatives

Showdown comparison requires exact, deterministic ranking and complete ties.
The accepted ADR-0002 Card model is the only card encoding.

- Transparent in-house Rust implementation: selected for auditability, explicit
  rules and no runtime dependency. Risks include subtle straight and kicker bugs;
  ownership does not establish correctness.
- Reviewed permissively licensed third-party evaluator: deferred; could supply
  a later independent oracle, subject to license and source review.
- Lookup-table or optimized bitwise evaluator: deferred until correctness,
  differential equivalence and measured performance justify the complexity.

## Decision

Use only `std`. For five distinct valid cards, count rank occurrences, detect
flush and straight (including the five-high wheel), select one of nine categories,
and compare category followed by canonical category-specific tiebreak values.
Suit strength never breaks ties. A royal flush is an ace-high straight flush.
Store fixed-size private rank keys; expose category inspection and total ordering,
without a raw rank constructor or serialization tied to enum discriminants.
Duplicate cards return a typed error identifying the card.

Tiebreak order: high card/flush use all five descending ranks; pair uses pair then
three descending kickers; two pair uses higher pair, lower pair, kicker; trips use
trip then two descending kickers; straight/straight flush use high card (wheel=5);
full house uses trip then pair; quads use quad then kicker. Unused key positions
are zero consistently within each category.

Future six/seven-card evaluation initially takes the maximum five-card rank
over every subset (seven cards: `C(7,5)=21`). This is not implemented in Task 1.
Replacement by an optimized evaluator requires benchmarks and differential proof.

## Validation and follow-up

Task 1: known-category, ordering, every tiebreak component, suit-independent ties,
permutation and duplicate-input fixtures, plus independent source review.
Task 3: full deterministic census of all 2,598,960 five-card hands and exact
category counts. Task 4: a separate implementation or external oracle must verify
a meaningful deterministic sample; measure local performance and retain evidence.
Focused tests and source review do not replace either later gate.

## References

- [Card conventions](ADR-0002-card-representation.md)
- [Mathematical specification](../specifications/mathematical-specification.md#3-showdown-evaluator)
- [PE2 plan](../plans/pe2-evaluator-plan.md)
