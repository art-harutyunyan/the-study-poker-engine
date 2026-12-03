# PE1 Task 3 evidence: exact combinations and blockers

Date: 2026-12-04

## Preflight and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe1-cards-combinations`.
- Base/current HEAD: `4069f7e47245103976e2eaf4dc3a75cd312f7b47`, the committed
  Task 2 baseline. Working tree was clean before this task.
- Read the supplied Task 3 request, applicable instructions, ADR-0002,
  mathematical specification, PE1 plan, Task 1/2 evidence, and existing code/tests.
- Selected toolchain: `1.100.1-x86_64-pc-windows-msvc`, confirmed by
  `rustup show active-toolchain` and `rustc -Vv`; compiler commit
  `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.
- Baseline `cargo test --locked`: exit 0, 21 tests passed.
- Created `src/combos.rs`, `tests/combos.rs`, and this report.
- Modified `src/lib.rs` only to export `pub mod combos`.
- Existing Card/DeckMask source and tests remain unchanged from the committed
  reviewed baseline. No Cargo, dependencies, toolchain, CI, or ADR changes.

## Representation and API

`Combo` contains a private `[Card; 2]`, sorted by ID with distinct entries.
It derives Debug, Copy, Clone, PartialEq, Eq, and Hash. Construction normalizes
argument order, so equality and hashing depend only on the unordered pair.

- `Combo::new(Card, Card) -> Result<Combo, ComboError>`.
- `Combo::cards(self) -> [Card; 2]` returns a copy in ascending order.
- `Combo::mask(self) -> u64` ORs the two card masks.
- `Combo::compatible(self, Combo) -> bool` checks that the masks are disjoint.
- `all_combos() -> impl Iterator<Item = Combo>` lazily enumerates ascending
  lexicographic `(low_id, high_id)` pairs, `(0,1)` through `(50,51)`.

`ComboError::DuplicateCard(Card)` identifies the repeated card and implements
Display and `std::error::Error`. All 52 duplicate inputs return this typed error.
There are no unchecked public fields or constructors. No unsafe code or heap
allocation is used in construction, queries, or enumeration. Tests allocate
inventory/reference collections only for verification.

Enumeration uses bounded integer ranges and the existing checked Card
constructor, with invariant assertions for internal bounded IDs. It privately
constructs only already sorted, distinct pairs. `low <= 50`, so `low + 1` cannot
overflow; both card IDs are below 52. Ordinary invalid constructor input returns
an error, without panicking.

## Test-first execution

1. Added all eight integration tests before implementing the behavior.
2. `cargo test --locked --test combos`: exit 101, unresolved `combos` import.
3. Added API stubs; repeated command: exit 101, all eight tests failed at the
   unimplemented constructor or empty-inventory assertions.
4. Replaced the stubs with the implementation; same focused command: exit 0,
   eight tests passed (0.69 seconds reported test execution).
5. Ran `cargo fmt --all`, exit 0, before the full gate. No tests were weakened.

## Exhaustive results and independent expectations

- Named `As/Kd` fixture yields IDs `[45,51]` in either argument order.
- All 52 duplicate-card inputs, including ID/text construction paths, rejected
  with exact typed identity and descriptive error text.
- All 1,326 distinct pairs constructed in both orders: canonical cards, equal
  masks, equality/hash consistency, Copy semantics, HashSet deduplication.
- Production inventory matches a separately built numeric-loop expected set:
  exactly 1,326 results and unique pairs, no missing/invalid/equal-card pairs,
  strict lexicographic order, repeatable sequence. Golden first/second/last:
  `(0,1)`, `(0,2)`, `(50,51)`.
- Every emitted mask equals `(1_u64 << low_id) | (1_u64 << high_id)`, contains
  exactly two bits, and has no bits above 51.
- Every card appears in exactly 51 combos; aggregate occurrences: 2,652.
- Explicit disjoint, shared-first-card, shared-second-card, identical/reversed
  fixtures verified symmetrically in both constructor argument orders.
- All `1326 * 1326 = 1,758,276` ordered comparisons checked against direct ID
  inequalities `a != c && a != d && b != c && b != d`, separately from masks.
- Every Hero: exactly `C(50,2) = 50 * 49 / 2 = 1,225` compatible opponents and
  `1326 - 1225 = 101` incompatible opponents, including itself.
- Aggregate ordered compatible assignments: `1326 * 1225 = 1,624,350`.

These mathematical counts are exact. Enumeration's independent expected set
prevents a shared inventory omission from hiding in compatibility counts.
Representation privacy and construction invariants are also checked by source
review; runtime tests alone do not prove public-constructor privacy.

## Verification

| Command | Result |
| --- | --- |
| `cargo test --locked --test combos` | PASS, 8 tests, exit 0 |
| `cargo test --locked` | PASS, 1 smoke + 20 cards + 8 combos = 29 tests; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-file whitespace inspection | PASS; tracked check exit 0; no whitespace diagnostics in any new file |
| `git status --short` | One modified module export and three untracked Task 3 files; all unstaged |

Cargo commands used the existing user toolchain through a process PATH prefix
and approved owner-profile access. No software was installed.

## Independent review and limitations

Separate reviewer `combo_review` inspected source, tests, contracts, branch,
HEAD, and the unchanged Card baseline. Technical acceptance: PASS. Critical:
none; Important: none; Minor: none. No behaviors were declined for review.
The reviewer independently confirmed the sorted/distinct private representation,
typed errors, bounded lazy enumeration, allocation constraints, and arithmetic
for all inventory and blocker counts. The reviewer did not rerun Cargo or
witness the earlier RED/GREEN runs. Implementation test execution is distinct
from that source review. Local checks are Windows-only; no Task 3
GitHub Actions or Linux CI result is claimed. Earlier Task 1/2 CI success is
user-supplied historical context, not verification of this patch.

No specification deviations or implementation blockers identified. The approved
plan and bounded request were executed in the existing requested feature
checkout; this report is the task record. No extra planning files, changes to
existing documentation, or Git publication operations were needed.

## Remaining Task 4 gate

Separate authorization is required for HandClass parsing/mapping/display,
canonical 169-class enumeration, inverse combo membership, malformed-label
rejection, and all-class multiplicity checks (13 pairs, 78 suited, 78 offsuit;
6/4/12 combos per class). Task 4 has not started.

No strategy classes, range weights, posterior probabilities, evaluation, equity,
betting, solver, export, or PokerCoachApp integration was implemented. No commit,
push, PR creation/merge, or deployment was performed.

## Final disposition

- Task 3 acceptance: PASS.
- Task 4 technical readiness: YES, subject to separate authorization.
- Remaining blockers for Task 3 review: none.
- Final changes inspected: ` M src/lib.rs`, `?? src/combos.rs`,
  `?? tests/combos.rs`, `?? docs/reviews/pe1-task3-evidence.md`.
- Tracked diff and complete new files were inspected. Git emitted line-ending
  conversion notices and sandbox warnings for the user's global ignore file;
  neither indicated a patch whitespace defect.
