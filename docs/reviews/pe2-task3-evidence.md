# PE2 Task 3 evidence: exhaustive five-card census

Date: 2026-12-04

## Repository and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe2-hand-evaluator`.
- Base/current HEAD: `3dd181818267d19fa34cd44694bbb657a74b895b`, committed Task 2.
- Initial working tree clean. Applicable instructions, ADR-0002/0003,
  mathematical §§3/10, PE2 plan, Task 1/2 evidence, existing cards/evaluator,
  integration tests and module exports supplied the verification contracts.
- Toolchain confirmed: `1.100.1-x86_64-pc-windows-msvc`; compiler commit
  `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5.
- Baseline: `cargo test --locked` passed all 50 existing tests.
- Created only `tests/evaluator_census.rs` and this evidence file.
- No existing implementation, test, API, Cargo/lockfile, CI, toolchain, ADR or
  plan changes. `evaluate_five` and `evaluate_best` remain unchanged.

## Enumeration and failure behavior

One ordinary, non-ignored integration test streams all increasing ID tuples
`0 <= a < b < c < d < e < 52` using five bounded nested loops and the public
Card constructor, five-card evaluator and category accessor. Each tuple's IDs
are checked for validity and strict increase. The previous tuple must be
lexicographically smaller. First: `[0,1,2,3,4]`; last: `[47,48,49,50,51]`.

Strictly increasing valid tuples plus monotonic enumeration establish uniqueness.
The exact total `52*51*50*49*48/(5*4*3*2) = 2,598,960` equals the complete
unordered sample space, so none is omitted. The exhaustive nine-variant match
increments exactly one bucket and one total per successful evaluation; category
sum must equal the total. No separate royal category exists.

Evaluation errors fail immediately with the offending tuple and error. All
observed category counters and additional totals print before final assertions;
each category assertion identifies its name, observed count and fixed expected
count. Bounds/order/endpoint and total assertions are also unconditional.

This verification task added the test against the unchanged approved evaluator,
as explicitly requested. It passed on first execution; no artificial RED or core
evaluator change was introduced. No mismatches or evaluator failures occurred.

## Expected and observed distribution

Both complete runs passed the same fixed expectations:

| Exclusive category | Expected | Observed |
| --- | ---: | ---: |
| Straight flush (including royal) | 40 | 40 |
| Four of a kind | 624 | 624 |
| Full house | 3,744 | 3,744 |
| Flush excluding straight flush | 5,108 | 5,108 |
| Straight excluding straight flush | 10,200 | 10,200 |
| Three of a kind | 54,912 | 54,912 |
| Two pair | 123,552 | 123,552 |
| One pair | 1,098,240 | 1,098,240 |
| High card | 1,302,540 | 1,302,540 |
| **Total** | **2,598,960** | **2,598,960** |

Independent combinatorial derivations (`C(n,k)` means unordered selection):

- Straight flush: 10 straight rank sets x 4 suits = 40 (wheel through Broadway).
- Quads: 13 quad ranks x 12 kicker ranks x 4 kicker suits = 624.
- Full house: `13*C(4,3)*12*C(4,2) = 3,744`.
- Exclusive flush: `4*(C(13,5)-10) = 5,108`.
- Exclusive straight: `10*(4^5-4) = 10,200`.
- Trips: `13*C(4,3)*C(12,2)*4^2 = 54,912`.
- Two pair: `C(13,2)*C(4,2)^2*11*4 = 123,552`.
- One pair: `13*C(4,2)*C(12,3)*4^3 = 1,098,240`.
- High card: `(C(13,5)-10)*(4^5-4) = 1,302,540`.

## Independent direct-input checks

Within the same pass, rank indices `id/4` and suit indices `id%4` independently
identify flushes, consecutive-rank straights and wheel `[0,1,2,3,12]`. Since IDs
increase, ranks are nondecreasing; repeated ranks cannot satisfy consecutive-rank
conditions. Royal ranks are exactly `[8,9,10,11,12]` with equal suits.

- Royals: exactly 4, all classified StraightFlush.
- Inclusive flushes: `4*C(13,5) = 5,148`, matching Flush + StraightFlush buckets.
- Inclusive straights: `10*4^5 = 10,240`, matching Straight + StraightFlush buckets.
- Exclusive straight flushes: exactly 40, asserted separately in the census.

These expected identities do not use the evaluator to derive expectations.
They do not modify the mutually exclusive distribution.

## Execution, runtime and memory

Environment: local Windows x86_64, pinned stable Rust 1.100.1 MSVC target.
Both runs used Cargo's default unoptimized debug test profile, with debug
assertions enabled. No release run was needed.

1. Focused command `cargo test --locked --test evaluator_census -- --nocapture`:
   exit 0, one test passed, all printed counts matched; test's internal wall clock
   **9.761088 seconds**, excluding compilation (1.66 seconds reported separately).
   Timing includes traversal, evaluation, invariant checks and summary output,
   rather than isolating evaluator throughput.
2. Required ordinary `cargo test --locked` automatically discovered and ran the
   census again: one census test passed in **8.12 seconds** reported by the harness.
   Its unconditional assertions checked all identical totals again. Existing
   50 tests also passed, for **51 total tests**, zero failures and zero doctests.

The two required commands account for both passes; no optional repeated census,
release census, six/seven-card exhaustive search or Task 4 benchmark was run.
Memory design is O(1): fixed 52-card deck, nine counters, a previous tuple,
additional scalar counters and small temporary arrays. No millions-entry set,
per-hand output archive, database, heap collection or parallel worker is used
by this test. Peak process memory was not profiled.

## Required checks

| Command | Result |
| --- | --- |
| Focused census command above | PASS: 1 test, exit 0 |
| `cargo test --locked` | PASS: all 51 tests, exit 0 |
| `cargo fmt --all -- --check` | PASS: exit 0 (after `cargo fmt --all`, exit 0) |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| `git diff --check` and new-file whitespace inspection | PASS: tracked check exit 0; no whitespace diagnostics in either new file |
| `git status --short` | Only the two new task files; both untracked and unstaged |

Existing user toolchain accessed with process PATH and approved profile access.
No installation or external service was required.

## Independent review and remaining gate

Separate reviewer `census_review` independently checked `C(52,5)`, every category
derivation, exclusion of overlapping stronger categories, wheel/royal definitions,
loop completeness/uniqueness, failure behavior and constant-memory design.
Critical: none; Important: none; Minor: none. No behaviors were declined.
Technical source/mathematical verdict: PASS. The reviewer also confirmed unchanged
tracked evaluator, correct HEAD and only the two new files. It did not rerun
the census or independently witness execution/runtime. Author execution evidence
is distinct from that review. The complete category distribution is now verified
against fixed expectations locally, but this does not independently verify every
tiebreak rank or comparison. Task 4 still requires a separate evaluator/reference
oracle, meaningful deterministic differential sample, edge/regression comparisons,
measured local performance and final PE2 acceptance package.

No new remote Windows/Linux CI result is claimed. Earlier Tasks 1/2 CI success is
user-supplied historical context. Task 3 acceptance: PASS. Task 4 technical
readiness: YES, subject to separate authorization. No Task 4, equity, solver, game, betting, cache, dependencies,
PokerCoachApp work, commit, push, merge or deployment was performed.

Final inspection: no tracked changes; untracked/unstaged
`tests/evaluator_census.rs` and `docs/reviews/pe2-task3-evidence.md` only. Both
complete files were inspected and whitespace-checked. HEAD remains the base.
Git emitted line-ending notices and sandbox global-ignore access warnings,
without patch whitespace errors. Remaining Task 3 review blockers: none.
