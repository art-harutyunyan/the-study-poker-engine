# PE1 Task 4 evidence: canonical starting-hand classes

Date: 2026-12-04

## Context and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe1-cards-combinations`.
- Base/current HEAD: `439bc7c34b5d024441bcd8c459d661214187d0ae`, committed Task 3.
- Initial working tree clean; existing Card, DeckMask, Combo and enumeration
  intact. Applicable instructions, accepted ADR-0002, mathematical specification,
  PE1 plan, Task 1/2/3 evidence, source and tests supplied the task contracts.
- Active toolchain confirmed: `1.100.1-x86_64-pc-windows-msvc`; compiler
  `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- Baseline `cargo test --locked`: exit 0, all 29 existing tests passed.
- Modified `src/combos.rs` and `tests/combos.rs`; created this evidence file.
- Existing Card/DeckMask source/tests, Combo behavior and ordering, module exports,
  Cargo configuration/lockfile, toolchain, CI and ADRs remain unchanged.

## Public API and representation

`HandClass` is an immutable value with private high/low rank indices and a private
Pair/Suited/Offsuit kind. It derives Debug, Copy, Clone, PartialEq, Eq and Hash.
There is no unchecked public constructor, field, or raw serialized identity.
All construction paths enforce ranks 0..12, equal ranks only for pairs, and
strictly descending ranks for nonpairs. Enum discriminants are not serialized.

- `HandClass::parse(&str) -> Result<HandClass, ClassError>`.
- `HandClass::of(Combo) -> HandClass`.
- `Display for HandClass` emits canonical text.
- `all_classes() -> impl Iterator<Item = HandClass>`.
- `combos_for_class(HandClass) -> impl Iterator<Item = Combo>`.

Parsing accepts exactly two ASCII uppercase rank symbols for a pair, or two
distinct descending uppercase ranks plus lowercase `s`/`o`. It does not trim,
change case or reorder. `ClassError` distinguishes InvalidFormat,
InvalidRank(char), InvalidOrder and InvalidSuffix(char), with descriptive Display
and standard Error implementations. Pair suffixes and suffixless nonpairs are
format errors. ASCII and length checks precede indexing.

Mapping uses the approved Card ID formula for rank indices and suit equality.
All valid Combos map to one valid class. Class enumeration is lazy: pairs AA..22,
then descending high/low ranks with suited before offsuit. Inverse enumeration
lazily filters the approved `all_combos()` order; there is no cache or new index.
Construction and iteration need no heap allocation; test reference collections
and display-to-String assertions allocate only for verification.

## Test-first evidence

1. Added six new integration tests before behavioral implementation.
2. `cargo test --locked --test combos`: exit 101, missing new class APIs.
3. Added API-only stubs; same command: exit 101, eight original Combo tests
   passed and six new class tests failed. The temporary unused-kind warning
   disappeared with implementation; no warning suppression was added.
4. Implemented behavior without weakening tests; same focused command: exit 0,
   14 tests passed (0.44 seconds reported test execution).
5. `cargo fmt --all`: exit 0, followed by the complete verification gate below.

## Exact inventory and independent verification

- Nine canonical examples parse/display unchanged: AA, 22, AKs, AKo, 32s, 32o,
  TT, QJs, QJo. All 169 classes round-trip, have unique identities and labels,
  consistent hashes, Copy semantics and HashSet deduplication.
- Twenty malformed fixtures verify exact typed errors, including all fourteen
  required cases, non-ASCII, NUL and malformed lengths. Messages identify bad
  rank/suffix inputs and explain descending-order requirements.
- All 507 rank-label candidates (13 x 13 x pair/suited/offsuit spelling) checked
  against independent grammar predicates; exactly 169 accepted.
- Full emitted sequence compared against independent literal descending ranks
  `AKQJT98765432`: 13 pairs, 78 suited, 78 offsuit. Golden positions:
  first AA, last pair 22, first nonpairs AKs/AKo, last class 32o.
- Independent rank-pair arithmetic: `C(13,2) = 13 * 12 / 2 = 78`;
  `13 + 78 + 78 = 169`.
- Every class has exactly 6/4/12 unique members as appropriate. Pair suits give
  `C(4,2)=6`, suited suits give 4, and distinct offsuit suits give `4*3=12`.
- Independent numeric loops over every `0 <= low_id < high_id < 52` build the
  expected membership for each label. The reference uses literal rank symbols,
  ID division/modulo, and suit comparison, without HandClass helpers.
- Every inverse list matches its entire independent expected list, contains
  valid distinct cards, is strictly lexicographic, and repeats deterministically.
- Category inverse totals: 78 pair combos, 312 suited, 936 offsuit;
  `13*6 + 78*4 + 78*12 = 1326`.
- A global ownership map rejects every repeated assignment across inverse
  lists. Its 1,326 keys match the complete approved exact-combination inventory.
  Every Combo's mapped label matches the reference calculation, exists in the
  class inventory, and equals its sole inverse owner. Thus no Combo is missing
  or appears in another class. Reversed constructor inputs map identically.
- Explicit As/Ah, As/Ks, As/Kd, 3c/2c, 3c/2d fixtures verify AA/AKs/AKo/32s/32o
  in both constructor orders.
- All previous tests remain green, including the exhaustive blocker comparison
  and 1,624,350 compatible ordered assignment invariant.

## Verification

| Command | Result |
| --- | --- |
| `cargo test --locked --test combos` | PASS: 14 tests, exit 0 |
| `cargo test --locked` | PASS: 1 smoke + 20 cards + 14 combos/classes = 35 tests; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS: exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| `git diff --check` and new-file whitespace inspection | PASS: tracked check exit 0; no whitespace diagnostics in the new evidence file |
| `git status --short` | Two modified source/test files and one new evidence file, all unstaged |

Cargo commands used the existing installed user profile through process PATH
and approved profile access. No software or dependencies were installed.

## Independent review and limitations

Separate reviewer `handclass_review` inspected representation, parsing safety,
class ordering and complete inverse-partition evidence. Critical: none;
Important: none; Minor: none. No behaviors were declined within review scope.
Technical source-review verdict: PASS. The reviewer confirmed unchanged prior
Combo implementation/tests apart from imports, and correct branch/base. It did
not rerun Cargo or independently witness RED/GREEN or toolchain commands.
Author-executed tests are distinct from that source review. Local verification is
Windows-only; no Task 4 remote CI or Linux result is claimed. Prior task CI
success is user-reported historical context.

No specification deviation or implementation blocker identified. The bounded
approved plan was executed in the requested feature checkout; this report is
the task record. No extra planning files or unrelated documentation edits.

## Remaining gate

Task 4 acceptance: PASS. PE1 final independent verification readiness: YES.
The separately authorized final gate should assess the complete PE1 source,
independent finite inventories/multiplicities/partition, blocker invariants,
and corresponding Windows/Linux CI evidence before phase acceptance.

No PE2, evaluation, equity, ranges, weighting, posterior, game, betting, solver,
strategy artifact or PokerCoachApp work was added. No commit, push, merge,
deployment or PR mutation was performed.

Final tracked diff and complete new evidence file inspected. Git status:
` M src/combos.rs`, ` M tests/combos.rs`,
`?? docs/reviews/pe1-task4-evidence.md`. HEAD is unchanged from the base. Git
reported line-ending conversion notices and inability to read the user's global
ignore file under the sandbox; there were no patch whitespace errors.
Remaining blockers for Task 4 review: none.
