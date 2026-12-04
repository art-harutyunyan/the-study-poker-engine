# PE2 Task 2 evidence: exact best-five evaluation

Date: 2026-12-04

## Context and files

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe2-hand-evaluator`.
- Base/current HEAD: `cabf45e2d2e6936315d48d0d0261e119f070f95a`, committed Task 1.
- Initial working tree clean. Applicable instructions, accepted ADR-0002/0003,
  mathematical §§3/10, PE2 plan, Task 1 evidence and existing source/tests supplied
  the contracts. Existing five-card and PE1 implementations were preserved.
- Active toolchain confirmed: `1.100.1-x86_64-pc-windows-msvc`,
  `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Baseline `cargo test --locked`: exit 0, all 43 existing tests passed.
- Modified `src/evaluator.rs`, extended `tests/evaluator.rs`, created this file.
- No Cargo, dependencies, CI, toolchain, ADR, plan, Card, Combo or HandClass changes.

## API, validation and algorithm

`evaluate_best(&[Card]) -> Result<HandRank, EvalError>` accepts exactly 5, 6 or 7
cards. New `EvalError::InvalidCardCount(usize)` reports the supplied count and
accepted lengths. Existing `DuplicateCard(Card)` and its display are preserved.
Both variants support standard Error and descriptive Display. Adding a public
enum variant is the authorized extension; exhaustive downstream matches must
handle the new variant.

Length is checked first. A full-input bit mask then rejects the first repeated
card before any subset evaluation, including otherwise discarded cards. Five
strictly increasing nested indices visit every five-card subset once. Each
subset calls the unchanged `evaluate_five`, and an Option retains the maximum
checked rank. The final internal expect cannot fail for a validated length:
the tuple `(0,1,2,3,4)` always exists. All arithmetic and indices are bounded by
the validated count; there is no ordinary invalid-input panic.

No fabricated HandRank, suit tiebreak, heap allocation, unsafe code, cache,
alternative ranking algorithm or external dependency was introduced.

Subset counts: `C(5,5)=1`, `C(6,5)=6`, `C(7,5)=21`. Increasing index tuples
establish production uniqueness/completeness by source inspection. A separate
test-only traversal selects five set bits from input-index bitmasks, verifies
all cards belong to the input, distinctness and unique subset identities, checks
counts, and compares the maximum rank with production results.

## Test-first evidence

1. Added seven new tests before behavioral implementation.
2. `cargo test --locked --test evaluator`: exit 101, missing best-five API/count
   error variant.
3. Added API stub and error variant; same command: exit 101, eight existing
   evaluator tests passed and seven new tests failed at the stub.
4. Implemented behavior without weakening tests; same command: exit 0, 15 passed.
5. Ran `cargo fmt --all`, exit 0, then the complete required gate.

## Verified fixtures and invariants

- Five-card compatibility: all nine categories give exactly the original rank;
  representative duplicate inputs give the same errors as `evaluate_five`.
- Six literal six-card fixtures check full house, flush, wheel, two pair,
  Broadway and trips against named five-card expected ranks and categories.
  The trips fixture correctly keeps 8/7 kickers instead of 8/2.
- Sixteen literal seven-card fixtures include all eight requested examples plus
  three pairs, six/seven-card flushes, six/seven-card straight flushes, overlapping
  straights, best quad kicker and multiple equal maxima. Every expected result
  is a complete five-card rank comparison, not category alone.
- Difficult results include aces full of kings from two trips; aces/kings with
  queen kicker from three pairs; strongest five flush ranks; highest overlapping
  straight/straight flush; five-high wheel despite unrelated K/Q; quad aces with K.
- All 22 six/seven-card fixtures are checked against the independent bitmask
  traversal: six or 21 distinct subsets, respectively. A Broadway fixture with
  two aces has exactly two subsets tied for the maximum.
- Reversal, all nonzero rotations and deterministic reversed/cyclic index
  permutations preserve each fixture's rank. Swapping the two unused cards in
  the royal-flush fixture also preserves its rank.
- Three seven-card tie pairs differ in suits or unused cards. Four comparison
  pairs exercise later pair kickers, two-pair kicker and trips' second kicker.
- Invalid lengths: all counts 0..52 except 5/6/7, including 0/1/4/8 and >8;
  exact count variant and descriptive text. An eight-copy input confirms count
  error precedence over duplicate error.
- Every duplicate-position pair for lengths 5/6/7 (10+15+21=46 cases), including
  ID/text construction paths, returns exact duplicate identity and diagnostic.
  A separate royal-flush input with repeated discarded 2c is rejected.
- Existing 43 tests, five-card function and all PE1 contracts remain unchanged
  and pass.

## Verification

| Command | Result |
| --- | --- |
| `cargo test --locked --test evaluator` | PASS: 15 tests, exit 0 |
| `cargo test --locked` | PASS: 1 smoke + 20 cards + 14 combos/classes + 15 evaluator = 50 tests; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS: exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| `git diff --check` and new-file whitespace inspection | PASS: tracked check exit 0; no whitespace diagnostics in new evidence |
| `git status --short` | Two modified files and one untracked evidence file, all unstaged |

Commands used existing user Cargo/Rustup profile access and process PATH; no
software was installed.

## Independent review and limitations

Separate reviewer `best_evaluator_review` inspected subset completeness, bounds,
validation order, private Card invariants, unchanged five-card ranking and tests.
Critical: none; Important: none; Minor: none. No behaviors were declined.
Technical verdict: PASS. It independently confirmed exactly 1/6/21 production
subsets, no ordinary invalid-input panic, allocation-free evaluation and bounded
scope. It confirmed branch, HEAD, changed files and tracked whitespace check.
The reviewer did not rerun Cargo or witness earlier RED/GREEN runs.
Author-executed tests are distinct from that source review. The bitmask reference
shares `evaluate_five`: it checks subset selection, not independent ranking
mathematics. Expected best hands are independently specified, but their rank
objects are evaluated by the approved five-card evaluator.

Local checks are Windows-only. No Task 2 remote Windows/Linux CI is claimed;
earlier Task 1 CI success is user-supplied historical context. No exhaustive
five-card census, exhaustive seven-card search, independent differential oracle
or performance profiling ran. Those later gates remain unverified.

## Disposition and remaining gate

Task 2 acceptance: PASS. Task 3 technical readiness: YES, for separate authorization.
No specification
deviations or implementation blockers identified. The approved bounded plan was
executed in the requested feature checkout, with this evidence as the task record.
Task 3 requires separate authorization for the 2,598,960-hand census and exact
category totals; Task 4 independent differential checks and profiling remain
unimplemented. No equity, game, solver or PokerCoachApp work was added. No commit,
push, merge or deployment was performed.

Final tracked diff and complete new evidence file inspected. Git status:
` M src/evaluator.rs`, ` M tests/evaluator.rs`,
`?? docs/reviews/pe2-task2-evidence.md`. HEAD remains the base. Git reported
line-ending notices and sandbox warnings accessing the user's global ignore
file; there were no patch whitespace errors. Remaining Task 2 review blockers:
none.
