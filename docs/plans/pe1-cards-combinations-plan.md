# PE1 Cards and Combinations Implementation Plan

> **For agentic workers:** Use the applicable Superpowers execution and TDD workflow, one bounded task at a time. This plan is **proposed** until PE0-D/PE0-B and the card convention are approved. No task authorizes a commit.

**Goal:** Implement exact, stable 52-card, 1,326-combo and 169-class semantics with blocker-safe validation.

**Architecture:** One root Rust library, with focused `cards` and `combos` modules. All types are value types and use `std` only. No evaluator, equity, solver, serialization dependency, or application adapter.

**Tech stack:** Pinned PE0-B Rust toolchain, edition 2024, Cargo.

**Spec:** [mathematical specification](../specifications/mathematical-specification.md) §§2, 10; [PE0-D design validation](../reviews/pe0-d-design-validation.md).

## Global constraints

- Freeze the proposed card ID/class order in math §2 through owner review before Task 1. Changing it later requires a versioned migration.
- `Card` ID is `u8` in `0..52`, rank index `id/4` (`2..A`), suit index `id%4` (`c,d,h,s`). Bit mask is `1u64 << id`. Display is uppercase rank plus lowercase suit.
- Exact `Combo` stores two sorted distinct `Card`s. Class labels are pairs `AA..22`, then descending high/low rank nonpairs with `s` followed by `o`.
- Invalid card ID, malformed string, duplicate combo card, repeated deck card and unknown class are typed errors, never panic or silent coercion.
- Each task: focused failing tests, observed failure, smallest implementation, focused passing tests, diff review, stop. Broad exhaustive verification at the PE1 gate.

## Review focus

- Card `51` and ID `52` boundary; test valid last card and invalid next ID in Task 1.
- Case/length ambiguity (`As`, `AS`, `10s`, empty); Task 1 test makes accepted grammar explicit.
- Duplicate cards in deck/combo; Tasks 2–3 reject them.
- Pair class cannot carry `s/o`; Task 4 rejects such labels.
- Shared-card blocker across differently ordered inputs; Task 3 tests both orders.

## Task 1: Card representation

**Files:** create `src/cards.rs`; modify `src/lib.rs`; create `tests/cards.rs`.

**Interface:** `Card::try_from_id(u8)->Result<Card,CardError>`, `Card::parse(&str)->Result<Card,CardError>`, `Card::id()->u8`, `Card::rank()->Rank`, `Card::suit()->Suit`, `Card::mask()->u64`, `Display for Card`. `Rank`/`Suit` are explicit enums; no public serialization tied to enum discriminants.

- [ ] Write tests for `2c=0`, `2d=1`, `As=51`, `52` invalid, valid round trips for all 52, and malformed strings (`""`, `"10s"`, `"AS"`, `"2x"`).
- [ ] Run `cargo test --locked --test cards` and observe failure.
- [ ] Implement the minimum type and error behavior; run the focused test to green; review diff.

## Task 2: Deck mask and unique cards

**Files:** modify `src/cards.rs`; extend `tests/cards.rs`.

**Interface:** `DeckMask::from_cards(&[Card])->Result<DeckMask,CardError>`, `contains(Card)->bool`, `len()->u32`, `iter()->impl Iterator<Item=Card>` in ascending ID order. An empty mask is valid; duplicate insertion fails.

- [ ] Test empty, singleton, full 52-card mask equals `(1u64<<52)-1`, ascending iteration and duplicate rejection.
- [ ] Run focused test to observe failure; implement; rerun focused test; review diff.

## Task 3: Exact unordered combos and blockers

**Files:** create `src/combos.rs`; modify `src/lib.rs`; create `tests/combos.rs`.

**Interface:** `Combo::new(Card,Card)->Result<Combo,ComboError>`, `cards()->[Card;2]` sorted, `mask()->u64`, `compatible(Combo)->bool`, `all_combos()->impl Iterator<Item=Combo>` in ascending `(low_id,high_id)` order. Duplicate card is an error.

- [ ] Test order normalization, duplicate rejection, same-card incompatibility, disjoint compatibility, exactly 1,326 unique combos, and exactly 1,225 opponents compatible with each fixed combo.
- [ ] Run focused test to observe failure; implement; rerun focused test; review diff.

## Task 4: Hand-class mapping

**Files:** modify `src/combos.rs`; extend `tests/combos.rs`.

**Interface:** `HandClass::parse(&str)->Result<HandClass,ClassError>`, `HandClass::of(Combo)->HandClass`, `Display for HandClass`, `all_classes()->impl Iterator<Item=HandClass>` in the frozen 169 order, `combos_for_class(HandClass)->impl Iterator<Item=Combo>`.

- [ ] Test `AA`, `22`, `AKs`, `AKo`, `32s`, `32o`, invalid `AAs`, `KAs`, `AK`, `ZZ`, duplicate labels; assert 13/78/78 inventory and 6/4/12 multiplicity for **every** class.
- [ ] Run focused test to observe failure; implement; rerun focused test; review diff.

## PE1 independent verification gate

Derive the counts separately from `C(52,2)=1326`, `C(50,2)=1225`, and `13*C(4,2)+C(13,2)*4+C(13,2)*12=1326`; verify against exhaustive emitted sets, not counts returned by the same iterator. For each exact combo verify exactly one class and inverse membership; for each card verify 51 other-card combos. Check golden first/last IDs and class order against the approved convention. Run `cargo test --locked`, `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo check --all-targets --locked` once at the gate. Record outputs and independent reviewer findings. No Rust work beyond PE1 follows automatically.
