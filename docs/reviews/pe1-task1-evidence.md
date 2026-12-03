# PE1 Task 1 — Card Representation Evidence

Date: 2026-12-03
Status: Local verification and independent source review complete; owner review pending.

## Repository and authorization

- Repository: `art-harutyunyan/the-study-poker-engine`
- Root: `C:/Arthur/Repos/Poker/the-study-poker-engine`
- Branch: `feature/pe1-cards-combinations`
- Base HEAD: `5d79452ca8f8b068d814adb33590cbedd9fea9b1`, the PE0-B PR #2 merge.
- Initial working tree was clean. Root `AGENTS.md` and supplied global
  instructions apply. The existing PRD, architecture, mathematical card
  convention, PE1 plan, ADR index and ADR-0001 form the baseline; unchanged
  documentation context from this task chain was reused.
- The owner explicitly approved ADR-0002's card and future combination/class
  conventions and authorized card implementation only. The requested feature
  branch checkout was retained. No new branch/worktree was created.

## Files and decision

Created:

- [`src/cards.rs`](../../src/cards.rs)
- [`tests/cards.rs`](../../tests/cards.rs)
- [`docs/decisions/ADR-0002-card-representation.md`](../decisions/ADR-0002-card-representation.md)
- `docs/reviews/pe1-task1-evidence.md` (this record)

Modified:

- [`src/lib.rs`](../../src/lib.rs): exports `pub mod cards`; existing smoke test preserved.
- [`docs/decisions/README.md`](../decisions/README.md): links Accepted ADR-0002;
  removes the obsolete approval-pending description for those conventions.

ADR-0002 is **Accepted** under the explicit PE1 Task 1 authorization, not because
tests passed. It fixes rank-major IDs, strict ASCII spelling, masks, and future
ascending exact-combo and 169-class ordering. Future combination/class code and
unrelated ADR approvals remain outside this task.

## Card representation and API

`Card` stores one private validated `u8` and derives `Copy`, `Clone`, `Debug`,
`Eq`, `PartialEq` and `Hash`. No public constructor bypasses validation. Ranks
are explicit named variants `Two` through `Ace`; suits are `Clubs`, `Diamonds`,
`Hearts`, `Spades`. Numeric identity and formatting use explicit mapping tables,
not enum discriminants.

The accepted formula is `4 * rank_index + suit_index`: ranks `2..A` map to
`0..=12`, suits `c,d,h,s` to `0..=3`; IDs are exactly `0..=51`. Masks are
`1_u64 << id`. ID and mask operations allocate nothing.

| API | Contract |
|---|---|
| `Card::try_from_id(u8) -> Result<Card, CardError>` | Reject every ID from 52 through 255 |
| `Card::parse(&str) -> Result<Card, CardError>` | Exactly two ASCII characters, uppercase rank/lowercase suit; no trimming or case conversion |
| `Card::id(self) -> u8` | Stable validated ID |
| `Card::rank(self) -> Rank` | Named rank for that ID |
| `Card::suit(self) -> Suit` | Named suit for that ID |
| `Card::mask(self) -> u64` | Unique single bit at the ID |
| `Display for Card` | Canonical rank/suit spelling |

`CardError` distinguishes `InvalidId(u8)`, `InvalidFormat`, `InvalidRank(char)`
and `InvalidSuit(char)`, implements `Display` and `std::error::Error`, and carries
descriptive diagnostics. Parsing validates length/ASCII before indexing and
checks rank before suit. Invalid input is returned as an error, not panicked.
There is no `unsafe`, external dependency, evaluator or game implementation.

## Test-first execution

The ten integration tests were written before behavioral implementation:

1. `cargo test --locked --test cards` exited **101** with E0432, because the
   `cards` module did not yet exist.
2. An API-only skeleton resolved compilation. The same focused command exited
   **101**, with **10 failed, 0 passed**, at the intentionally unimplemented
   constructor/parser bodies. This established runtime RED, beyond the initial
   missing-module compilation failure.
3. The stubs were replaced with the implementation without weakening tests.
   The focused command exited **0**, with **10 passed, 0 failed**.
4. `cargo fmt --all` exited **0** before the required final checks below.

No stub, `unimplemented!`, or temporary public API remains.

## Coverage and verification

The tests use literal rank/suit fixtures and the approved ID formula independently
of production helpers. They cover:

- All eight supplied `2c..2s` and `Ac..As` ID examples and both construction paths.
- All 52 valid IDs and all **204** invalid `u8` IDs, including 52 and 255.
- Exactly 52 unique cards, 13 ranks occurring four times each, and four suits
  occurring 13 times each.
- All 52 canonical format/parse round trips and direct expected text/rank/suit
  assertions, so a matching parser/formatter bug cannot pass by round trips alone.
- All 12 required invalid spellings, plus Unicode and NUL examples: 17 fixtures.
- Exhaustive **16,384** two-character ASCII inputs; exactly the 52 approved
  spellings are accepted and have the expected IDs.
- All 52 masks: one set bit, correct position, uniqueness and union
  `(1_u64 << 52) - 1`.
- Copyability, equal identity, equal hashes and HashSet deduplication across
  ID-versus-text construction for every card; standard descriptive errors.

All final commands used the project override
`1.100.1-x86_64-pc-windows-msvc`, compiler commit
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, and Cargo
`1.100.1 (3acc79c0c 2026-11-05)`.

| Command | Exit code | Observed result |
|---|---:|---|
| Baseline `cargo test --locked`, before changes | 0 | Existing smoke test passed |
| `cargo test --locked --test cards`, final focused run | 0 | 10 card tests passed |
| `cargo test --locked`, final full run | 0 | 10 card tests + 1 preserved smoke test passed; 0 failed; 0 doctests |
| `cargo fmt --all -- --check` | 0 | No formatting differences |
| `cargo clippy --all-targets --locked -- -D warnings` | 0 | No warnings |
| `cargo check --all-targets --locked` | 0 | All targets checked successfully |

Baseline Cargo metadata showed one root library and no external dependencies;
Cargo configuration, lockfile and pinned toolchain remain unchanged. Rustup
commands used approved owner-profile access outside the sandbox and a temporary
process PATH prefix for the existing user Cargo binaries. No tools were installed.

## Review, limitations and next gate

A separate reviewer inspected the implementation, tests, ADR and scoped diff,
including constructor privacy, ASCII/indexing safety, ID/rank/suit/mask mapping,
identity and literal-oracle coverage. Critical findings: none. Important: none.
Minor: none. The reviewer did not rerun Cargo or independently verify the
reported test history, remote CI or Linux behavior. This source review is
distinct from the author's executed test evidence, and neither is a claim of
independently validated solver mathematics.

Final `git diff --check` exited 0. All 12 local Markdown links in the changed
documentation resolve; the four new files also passed a separate whitespace
check. Source inspection found no remaining stubs or unsafe code. Git reports
two modified files and four new untracked files, all unstaged. A diff against
the base confirms Cargo/toolchain, CI, existing specifications/plans and
ADR-0001 are unchanged. `src/lib.rs` differs only by the public module export,
so its original smoke test remains intact. The literal oracle and full finite
card/ASCII inventories check the declared contract; broader poker mathematics
has not been implemented or validated.

No deck collection or `DeckMask`, combinations/classes, blocker logic,
evaluation, equity, betting, solver or export API was added. Noncanonical and
non-ASCII card spellings are intentionally unsupported and return typed errors.
No valid specified card case remains failing. No specification deviation is
known. Local verification is Windows-only; this task has not run remote CI or
Linux checks and does not claim their success.

Task 1 local acceptance: **PASS**, pending owner review. Readiness for
PE1 Task 2: **YES for separate authorization after Task 1 acceptance**. The next
task is the planned deck mask and duplicate-card checks; it has not begun.
No commit, push, merge, deployment or PokerCoachApp change was performed.
