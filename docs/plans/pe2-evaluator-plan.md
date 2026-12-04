# PE2 Evaluator Implementation Plan

> **For agentic workers:** Use the applicable Superpowers execution and TDD
> workflows, one separately approved task at a time. No task authorizes a commit.

**Goal:** Exact, independently verified five-to-seven-card showdown comparison.
**Architecture:** One root library, approved Card model, private category/key rank,
fixed-size rank counts; later best-five subsets. No external runtime evaluator.
**Tech stack:** Rust 1.100.1, edition 2024, standard library only.
**Spec:** [Math §§3,10](../specifications/mathematical-specification.md),
[ADR-0003](../decisions/ADR-0003-hand-evaluator.md).

## Global constraints and review focus

Preserve Card/DeckMask/Combo/HandClass and accepted conventions. Reject duplicates;
never use suits as tiebreaks. Wheel is five-high. Keys include every kicker with
consistent padding. No unsafe, dependencies, equity, solver or application work.
Review ace wraparound, late kickers, multiple rank groups, suit-independent ties,
and input-order invariance. Phase acceptance requires independent oracle evidence.

## Task 1: Exact five-card evaluator (authorized)

Files: create ADR-0003, this plan, `src/evaluator.rs`, `tests/evaluator.rs`,
`docs/reviews/pe2-task1-evidence.md`; modify ADR index and `src/lib.rs`.
API: `evaluate_five([Card;5])->Result<HandRank,EvalError>`; private ordered
HandRank with `category()->HandCategory`; nine ordered categories; duplicate error.

- [x] Write fixtures for all nine categories, all category comparisons, wheel/
  broadway/near-straights, every tiebreak position, ties, permutations, duplicates.
- [x] Run `cargo test --locked --test evaluator`; observe RED.
- [x] Implement rank counts, flush/straight detection and category-specific keys.
- [x] Run focused GREEN, full required Cargo gate, independent review; record
  evidence and stop. Expected: all new and existing tests pass without warnings.

## Task 2: Six/seven-card evaluation (separate authorization)

Files: extend evaluator, evaluator tests, and task-specific evidence.
Consume Task 1's checked five-card API. Settle a minimal five-to-seven-card input
API at authorization; reject unsupported lengths and duplicates before subsets.

- [ ] Add failing independent seven-card fixtures, six-card cases, duplicate/
  invalid-length cases, best-five and tie comparisons.
- [ ] Implement maximum over all five-card subsets; assert 21 subsets for seven.
- [ ] Focused RED/GREEN, full gate and independent review; stop.

## Task 3: Exhaustive five-card census (separate authorization)

Files: dedicated deterministic census test and durable task evidence.
Consume `evaluate_five`; enumerate distinct increasing-ID five-card subsets.

- [ ] Test enumeration uniqueness/completeness; enumerate exactly 2,598,960 hands.
- [ ] Assert category counts: straight flush 40, quads 624, full house 3,744,
  flush excluding straight flush 5,108, straight excluding straight flush 10,200,
  trips 54,912, two pair 123,552, pair 1,098,240, high card 1,302,540.
- [ ] Retain complete deterministic outcomes, full gate and review; stop.

## Task 4: Independent validation and performance (separate authorization)

Files: separately reviewed reference/oracle checks and final PE2 evidence.

- [ ] Establish independent evaluator/reference oracle and meaningful deterministic
  sample, including edge categories, ties, invalid inputs and regressions.
- [ ] Differential-check rankings and comparisons; retain sample definition and
  outcomes. Measure local performance with exact machine/build/sample context.
- [ ] Full gate, independent source/differential review and final acceptance
  package. Do not treat category census alone as proof of tiebreak correctness.

## Verification gate for each authorized task

`cargo test --locked`, `cargo fmt --all -- --check`,
`cargo clippy --all-targets --locked -- -D warnings`,
`cargo check --all-targets --locked`, `git diff --check`, `git status --short`.
Inspect tracked/untracked changes; report actual CI, limitations and remaining
gates. Tasks 2–4 and later phases do not start automatically.
