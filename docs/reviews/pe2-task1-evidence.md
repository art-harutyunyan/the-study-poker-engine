# PE2 Task 1 evidence: exact five-card evaluator

Date: 2026-12-04

## Repository and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe2-hand-evaluator`.
- Base/current HEAD: `91b803c059ae9d565e29cf3f706997ceb5e1f669`.
- Working tree initially clean. Applicable instructions, PRD, architecture,
  mathematical §§3/10, roadmap, ADR index/ADR-0002 and existing PE1 contracts
  informed this task. Existing Card/DeckMask/Combo/HandClass source and tests
  were preserved; Cargo, dependencies, toolchain and CI were not changed.
- Selected toolchain confirmed by `rustup show active-toolchain` and `rustc -V`:
  `1.100.1-x86_64-pc-windows-msvc`, rustc `1.100.1 (20ddd0171 2026-11-25)`.
- Baseline `cargo test --locked`: exit 0, 35 tests passed.

Created: `docs/decisions/ADR-0003-hand-evaluator.md`,
`docs/plans/pe2-evaluator-plan.md`, `src/evaluator.rs`, `tests/evaluator.rs`,
and this evidence file.
Modified: `docs/decisions/README.md` (Accepted ADR-0003 link/status) and
`src/lib.rs` (public evaluator module export only).

## Decision, architecture and contracts

ADR-0003 is Accepted under explicit owner authorization in the Task 1 request,
not because tests passed. It selects a transparent exact `std` implementation;
third-party evaluators and optimized lookup/bitwise evaluators remain deferred.
Auditability does not guarantee correctness. The four-task PE2 plan records
the later best-five, exhaustive-census and independent-oracle gates.

`evaluate_five([Card;5]) -> Result<HandRank,EvalError>` accepts exactly five
cards by type and rejects duplicates with `EvalError::DuplicateCard(Card)`.
The error implements Display and standard Error and names the repeated card.
No variable-length API or six/seven-card evaluation was added.

`HandRank` has private category and `[u8;5]` tiebreak state and derives Copy,
Clone, equality and total ordering. Greater ranks are stronger; `category()`
inspects the category. No raw constructor, numeric key or serialization API is
exposed. `HandCategory` has exactly nine variants, weakest to strongest:
HighCard, OnePair, TwoPair, ThreeOfAKind, Straight, Flush, FullHouse,
FourOfAKind, StraightFlush. Royal flush is the last category with ace-high key.

Evaluation validates uniqueness, counts ranks 2..14, sorts descending ranks,
detects flush and consecutive ranks (special-case wheel high=5), and sorts
rank groups by multiplicity then rank. Category-specific keys use every required
kicker; unused positions are zero. Category is compared before the key.
No suit enters the comparison key. Fixed-size arrays and stack sorting require
no heap allocation; there is no unsafe code or external evaluator dependency.

## Test-first execution and focused fixtures

1. Wrote eight integration tests before behavioral implementation.
2. `cargo test --locked --test evaluator`: exit 101, missing evaluator module.
3. Added API stub; same command: exit 101, eight tests failed at the stub.
4. Implemented evaluation; same command: exit 0, eight tests passed.
5. Ran `cargo fmt --all`, exit 0, before the complete gate.

Independent literal fixtures verify:

- All nine requested category examples; ace-high royal straight flush stays
  StraightFlush. The fixture parser asserts exactly five distinct valid cards.
- All 36 stronger/weaker category pairs, plus low straight flush versus quads,
  low flush versus broadway and wheel versus high trips.
- All ten straight high cards and ten straight flush high cards, with every
  higher/lower comparison (45 comparisons per family), including wheel/broadway.
- Five near-straight cases: ace wraparound, missing rank, repeated rank, and
  a same-suit near-wheel that remains a flush.
- Twenty-four comparison pairs exercise every non-straight category key
  component, including all five high-card/flush ranks, all pair/trips kickers,
  two-pair ranks/kicker, full-house trip/pair, quad rank/kicker. Straight keys
  are covered separately by their complete high-card fixtures.
- Nine category examples under three global cyclic suit relabelings: equivalent
  rank patterns compare exactly equal, including flush/straight/pair/high card.
- All 120 input permutations for each of nine categories: 1,080 evaluations.
- All ten duplicated-position pairs across 52 cyclic five-card inputs: 520
  duplicate cases, adjacent/nonadjacent, including text-vs-ID identity, with
  exact typed errors and card-identifying diagnostics.

These are implementation-authored tests with literal expected categories and
comparisons. They are not a second evaluator or exhaustive category census.

## Verification

| Command | Result |
| --- | --- |
| `cargo test --locked --test evaluator` | PASS: 8 tests, exit 0 |
| `cargo test --locked` | PASS: 1 smoke + 20 cards + 14 combos/classes + 8 evaluator = 43 tests, 0 doc tests, exit 0 |
| `cargo fmt --all -- --check` | PASS: exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| `git diff --check` / new-file whitespace checks | PASS: tracked check exit 0; no new-file whitespace diagnostics |
| `git status --short` | Two modified files and five new task files; all unstaged |

Commands used the existing installed user toolchain with process PATH and
approved profile access. No installations or external services were needed.

## Independent review and limitations

Separate reviewer `evaluator_review` inspected the complete source, tests, ADR,
plan and scoped changes. Critical: none; Important: none; Minor: none. No requested
behaviors were declined. Technical verdict: PASS. It confirmed category/key
ordering and padding, input bounds, duplicates, wheel/wraparound, suit independence,
fixture counts and scope. The reviewer did not rerun Cargo or independently
witness the RED/GREEN runs; source review is separate from author-executed tests.
Windows local verification only; no new remote Windows/Linux CI result is claimed.
The full 2,598,960-hand census has not run; its category totals remain unverified
here. A meaningful differential sample against a separately implemented evaluator
or reviewed external oracle remains required in Task 4. Source review cannot
replace those later validation obligations.

No specification deviation identified. The explicit request approved both the
architecture and four-task outline; the plan was recorded and Task 1 executed
in the requested feature checkout. No unrelated documentation was rewritten.
No six/seven-card functionality, census, oracle, benchmarks, equity, solver,
PokerCoachApp changes, commit, push, merge or deployment was performed.

## Remaining gate

Task 1 acceptance: PASS. Task 2 technical readiness: YES. Separate authorization is
required for five-to-seven-card validation and maximum over five-card subsets,
including 21 subsets for seven cards, independent fixtures and duplicate checks.
Task 3 census and Task 4 differential/performance gates remain unimplemented.

Final tracked diff and all new files inspected; only the seven listed task files
changed. HEAD remains the base; all changes are unstaged. Git emitted only
line-ending notices and sandbox warnings reading the user's global ignore file,
without patch whitespace errors. Remaining blockers for Task 1 review: none.
