# ADR-0002 — Card Representation and Canonical Ordering

Status: Accepted
Date: 2026-12-03
Decision owner: Product owner
Authorization: Explicit approval of card and hand-class ordering conventions
in the PE1 Task 1 instruction in this session.

## Context

The engine needs stable card identity before combinations, evaluation, equity,
or strategy artifacts can be implemented. PE0-D proposed these conventions;
the product owner now approves them. Explicit numeric and text mappings make
results reproducible and testable without depending on enum layout.

## Options considered

- Explicit rank-major card IDs and strict ASCII spelling: selected for a small,
  unambiguous and independently checkable representation.
- Suit-major IDs or alternate spellings: viable alternatives but inconsistent
  with the approved baseline; accepting aliases would weaken canonical input.

## Decision

Use a standard 52-card deck. Ascending ranks are `2 3 4 5 6 7 8 9 T J Q K A`,
with indices `0..=12`. Suits are `c d h s`, with indices `0..=3`.

`card_id = 4 * rank_index + suit_index`, with valid IDs exactly `0..=51`.
The single-card mask is `1u64 << card_id`.

| Card | ID | Card | ID |
|---|---:|---|---:|
| `2c` | 0 | `Ac` | 48 |
| `2d` | 1 | `Ad` | 49 |
| `2h` | 2 | `Ah` | 50 |
| `2s` | 3 | `As` | 51 |

Canonical text is exactly two ASCII characters: an uppercase rank symbol from
`23456789TJQKA` followed by a lowercase suit from `cdhs`. Display emits that
format; parsing neither trims whitespace nor changes case. Reject `10s`, `AS`,
`as`, padded strings, non-ASCII text, and invalid rank/suit symbols.

`Card` is an immutable, copyable value with a private validated ID. `Rank` and
`Suit` are named enums. Equality and hashing use card identity; enum
discriminants and Rust hash outputs are not external serialization formats.
Invalid input returns a descriptive typed `CardError`, not a panic.

### Future exact combinations

An exact hole-card combination contains two distinct cards sorted by ascending
card ID. There are `C(52,2) = 1,326` unordered combinations. Enumeration order
is ascending `(low_id, high_id)`.

### Future canonical classes

The 169 classes comprise 13 pairs, 78 suited nonpairs and 78 offsuit nonpairs.
List the pairs first as `AA` through `22`. Then iterate descending high rank
from `A` through `3`, and descending lower ranks below it, listing suited before
offsuit for each rank pair: `AKs, AKo, AQs, AQo, ... , 32s, 32o`.

These future combination/class conventions are frozen by this approval, but
their implementation remains outside Task 1. No `DeckMask`, `Combo`, `HandClass`,
blocker calculation, evaluator, or game logic is authorized here.

## Consequences and validation

IDs and canonical text provide stable reference-artifact keys. Changing the
conventions later requires explicit review and versioned artifact migration.
Tests derive expected mappings from literal rank/suit fixtures and the approved
formula, not production conversion helpers. Exhaustively verify all 52 cards,
invalid `u8` IDs, grammar, round trips, multiplicities, masks and identity.
Independent review remains distinct from passing implementation tests.

Only ADR-0002 is accepted by this task; unrelated ADRs retain their existing
status and approval gates. Continue beyond Task 1 only after separate approval.

## References

- [Mathematical specification, card conventions](../specifications/mathematical-specification.md#2-cards-and-canonical-combos)
- [PE1 plan](../plans/pe1-cards-combinations-plan.md)
- [Accepted Rust foundation](ADR-0001-rust-foundation.md)
- [Task 1 evidence](../reviews/pe1-task1-evidence.md)
