# PE3 Task 2A evidence — exact heads-up equity kernel

Date: 2026-12-04

## Scope and execution ledger

Plan: `docs/plans/pe3-equity-plan.md`, narrowed by the explicit Task 2A request.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Baseline SHA: `dc59c8148419e65effa45c767b3948cca15a72a1`; initially clean.
Toolchain: `1.100.1-x86_64-pc-windows-msvc`, rustc
`1.100.1 (20ddd0171 2026-11-25)`.

The owner approved the API/control/result/error design and the initial future
single-run envelope. Task 2A authorizes kernel implementation and cheap tests
only. A successful full-matchup equity result has **not** yet been computed.

Baseline: `cargo test --locked` PASS, 56 tests, one existing performance test
ignored. Census 14.75 s; differential tests 2.36 s. No equity workload.

Implementation checklist:

- [x] Public overlap, pre-cancellation and deadline tests RED → GREEN.
- [x] Private synthetic result/counter tests RED → GREEN.
- [x] Private streaming board traversal tests RED → GREEN.
- [x] Known-board comparison and bounded traversal/control tests RED → GREEN.
- [x] Full verification, complete diff inspection and independent review.

Ruling: use the requested existing feature checkout and only the four requested
files; keep this execution ledger in the requested evidence document. The owner
supplied the approved design and detailed test-first plan, so no new design,
worktree, plan artifact or commit is needed. Incorrect scope interpretation would
require owner review before integration.

Pre-flight interfaces: Combo supplies canonical validated pairs/masks; evaluator
orders stronger ranks greater and returns typed EvalError. No conflicts found.
The older combined Task 2 plan includes supervision/full execution; the newer
Task 2A request explicitly defers both to separately authorized Task 2B.

## Files and public contract

- Created `src/equity.rs`: production kernel, private streaming iterator and
  internal unit tests. Synthetic fixtures and bounded iterator wrappers exist
  only inside `#[cfg(test)]`; no public partial-board operation.
- Created `tests/equity.rs`: public API/error integration tests.
- Modified `src/lib.rs`: only `pub mod equity` added.
- Created this evidence file. No dependency, Cargo, evaluator, card, combo,
  existing test, accepted ADR or CI changes.

`exact_equity(hero: Combo, villain: Combo, control: &EquityControl<'_>) ->
Result<EquityResult, EquityError>` uses the existing `evaluate_best` for both
seven-card hands on each board. `EquityControl::new(&AtomicBool, Instant)`
requires explicit construction; fields are private and there is no Default.
No global cancellation state. Checks occur before board construction, again at
traversal entry, on **every board**, and after complete validation immediately
before returning success. Cancellation precedes deadline if both are set;
hole-card overlap precedes both and reports the lowest shared ID.

All six typed errors implement Display/Error: OverlappingHoleCards(Card),
BoardCountMismatch(expected/observed), CounterInvariantViolation(W/L/T/N),
EvaluatorFailure(source EvalError and five-card board), Cancelled(completed count)
and DeadlineExceeded(completed count). Only EvaluatorFailure has an Error source.
Stopped or invalid traversals cannot return a public exact result.

EquityResult has private `u64` wins/losses/ties/total_boards; read-only accessors
plus hero/villain doubled numerators and equities. No public result constructor.
Checked increments are transactional: overflow leaves counters unchanged.
Before publication, checked arithmetic enforces `W+L+T=N=1,712,304` and
`(2W+T)+(2L+T)=2N`. Conversion divides doubled numerators by doubled total as
`f64`; no integer `ties/2`. Synthetic odd-tie fixtures verify half-credit and the
unchanged complement bound `4*f64::EPSILON`. These fixtures are arithmetic
tests, not observed matchup results.

## Legal board enumeration

The private iterator retains a 48-card array, five indices and an exhaustion
flag. It excludes exactly `hero.mask() | villain.mask()`, scans valid IDs upward,
then advances the rightmost movable index and resets its suffix. No board archive
or million-entry HashSet; production memory is bounded independently of boards.

Independent test derivation: `48*47*46*45*44/(5*4*3*2)=1,712,304`.
Each full board-only test checks legal membership against four literal excluded
IDs, strictly ascending IDs within boards, strictly increasing lexicographic
tuples, first/last board, exact count and stable exhaustion. Legality plus strict
monotonicity and the full independently derived inventory establishes uniqueness
and completeness without retaining previous boards beyond one tuple.

| Excluded hole-card IDs | First board | Last board | Observed boards |
| --- | --- | --- | ---: |
| Hero [48,49], Villain [50,51] (Ac Ad / Ah As) | [0,1,2,3,4] | [43,44,45,46,47] | 1,712,304 |
| Hero [0,7], Villain [22,51] (2c 3s / 7h As) | [1,2,3,4,5] | [46,47,48,49,50] | 1,712,304 |

These are iterator censuses only: neither evaluates seven-card hands or computes
equity. The first focused two-census run took 2.62 s together; the final complete
library-test group (including both censuses) took 1.98 s. This is reasonable for
ordinary CI; no performance claim beyond this local debug test observation.

## Test-first RED/GREEN record

Each test group was written before its corresponding behavior. Minimal typed
stubs allowed runtime failures rather than relying on compiler errors as RED.

| Cycle | Observed RED | Observed GREEN |
| --- | --- | --- |
| Public boundary | `cargo test --locked --test equity`: 0 passed, 3 failed at input-check stub | Same command: 3 passed, 0 failed |
| Counters/results | `cargo test --locked --lib equity`: 0 passed, 3 failed at validation/record stubs | Same command: 3 passed, 0 failed |
| Board inventory | `cargo test --locked --lib inventory`: 0 passed, 2 failed at deck stub | Same command: 2 passed, 0 failed; 2.62 s |
| Known boards/bounded controls | `cargo test --locked --lib equity::tests -- --skip inventory`: 3 passed, 6 failed at comparison/traversal/publication stubs | Same command: 9 passed, 0 failed; 0.00 s rounded |
| Error diagnostics/source | `cargo test --locked --test equity typed_errors`: 0 passed, 1 failed at Display stub | Full focused integration rerun: 4 passed, 0 failed |

Intermediate dead-code warnings came from the deliberately unwired stubs. No
stubs or suppressed warnings remain in the final source; Clippy passed with
warnings denied.

## Independent known-board expectations and controls

| Hero | Villain | Board | Independently specified expected outcome |
| --- | --- | --- | --- |
| Ac Ad | Kh Ks | 2c 3d 7h 9s Jc | Hero wins: pair of aces beats pair of kings |
| Ah Kh | Qc Qd | 2h 5h 9h Js 3c | Hero wins: heart flush beats one pair |
| As Qd | Ah Jd | Ac 7s 6h 4c 2d | Hero wins: equal ace pairs, queen kicker beats jack |
| 2c 3d | 4c 5d | Th Jh Qh Kh Ah | Tie: both play the board's royal flush |

Each fixture also swaps players and asserts the reversed ordering, supplying
explicit Villain-win coverage. Invalid boards containing Hero's hole card,
Villain's hole card, or a repeated board card preserve the failing board and
underlying DuplicateCard error. Kernel propagation is tested with one bad board.

Public overlap tests cover one shared card, both shared cards, reversed arguments
and the lowest shared ID, with cancellation and expiry simultaneously active.
Valid inputs with preset cancellation or an expired deadline return typed errors
with zero completed boards. No ordinary public test launches a live full pair.

The private bounded cancellation test wraps the production iterator in `take(3)`;
an inspect closure sets the borrowed flag before the third board. The production
loop returns Cancelled with exactly two completed boards and no result. Even a
broken cancellation check cannot turn this fixture into an unbounded workload.
A separate `take(2)` run returns BoardCountMismatch, never partial equity.
Synthetic full counters exercise final publication cancellation/expiry checks
without evaluating a full matchup. Other synthetic tests cover all wins, losses,
ties, odd ties, bad sums/totals, every outcome increment and arithmetic overflow.

## Verification

All commands used pinned Rust 1.100.1 on Windows x86_64 MSVC in debug/test mode.

| Command | Actual result |
| --- | --- |
| `cargo test --locked --test equity` | PASS: 4 tests, 0 failed, 0.00 s rounded |
| `cargo test --locked` | PASS: 71 tests, 0 failed; 1 existing local evaluator performance test ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0; 1.39 s Cargo build/check report |
| `cargo check --all-targets --locked` | PASS, exit 0; 1.63 s Cargo report |
| `git diff --check` | PASS, exit 0; new files also passed `git diff --no-index --check -- NUL <file>` without whitespace diagnostics |
| `git status --short` | Only one modified lib export and three new requested files, all unstaged |

The 71 tests comprise 12 library tests (11 new plus existing smoke), 20 cards,
14 combos, 4 new public equity tests, 15 evaluator, 1 evaluator census, and
5 differential tests. All 56 existing correctness tests remain unchanged.
Final regression group times: cards 0.02 s, combos 0.54 s, evaluator 0.09 s,
five-card census 8.51 s, differential 3.47 s. Times are harness group durations,
not per-test benchmarks or exact-equity timings; startup/compilation is separate.
No performance test, release matchup or new benchmark was executed.
User reports Task 1 Windows/Linux CI passed; current remote CI was not verified
and these uncommitted Task 2A changes have only local Windows verification.

## Independent source review

Fresh-context reviewer `equity_kernel_review` read all four changed files,
the user Task 2A specification, ADR-0004 §3 and existing Card/Combo/evaluator
contracts. Findings: **Critical 0, Important 0, Minor 0**. No fixes or deferred
minor findings. The reviewer independently checked card exclusion, lexicographic
iterator bounds, Hero orientation, checked integer conservation, private result
construction, overlap/control precedence, per-board polling, final publication
check and bounded test execution. Recommendation: accept Task 2A after recording
this review and completing the evidence checklist, now done. The reviewer ran no
tests or full matchup; source review is distinct from the executed test evidence.

Declined-to-judge list: actual full-matchup counts, runtime, memory/log usage,
external oracle agreement and remote CI, because such evidence is unavailable
and full computation is explicitly forbidden in Task 2A.

Final ruling: defer those full-run/resource/oracle/remote-CI judgments to their
authorized gates and report them as unverified. This respects Task 2A scope;
the cost is that end-to-end numerical results and resource compliance remain
unproven, so Task 2A acceptance must not authorize full execution or final PE3
acceptance. No behavior defect was set aside by the reviewer.

## Limitations and Task 2B gate

A successful full-matchup equity result has **not** yet been computed. No observed
full-pair W/L/T, symmetric 0.5 result, swap/repeat, end-to-end runtime, memory or log
measurement exists. Iterator completeness, synthetic arithmetic and known-board
outcomes are separate evidence and do not constitute a full equity oracle.

Task 2B is **NOT ready to execute**. It requires a separately authorized,
independently reviewed and tested supervisor that actually monitors the evaluator
process, bridges cancellation to the borrowed flag, enforces the 120 s hard stop,
uses the 512 MiB peak working-set stop trigger and caps logs at 1 MiB. Test stop
paths on a bounded controlled workload before a full matchup; document monitoring
latency, accounting, termination fallback and abort metadata. Cooperative deadline
checks alone do not enforce memory/disk caps or hard termination.

The only initial future workload approved is one release-mode matchup per run,
Ac Ad versus Ah As, with a 115 s cooperative deadline and the above limits.
No automatic retry, batch, swap/repeat run or budget increase is approved.
The Task 2A prompt explicitly requires separate Task 2B execution authorization.
No supervisor, weighted range, cache, Monte Carlo, parallelism, CLI or service was
implemented. No commit, push, merge, deploy or PokerCoachApp change occurred.

## Disposition

Task 2A acceptance recommendation: **PASS / ready for owner review**.
No outstanding Task 2A blocker or source-review finding. Task 2B execution:
**NO**, subject to the supervisor and authorization gate above.
Complete tracked and untracked contents were inspected. Final scope is one
modified `src/lib.rs` and three new requested files, all unstaged; HEAD remains
`dc59c8148419e65effa45c767b3948cca15a72a1`. The working checkout is preserved for
review. No next phase was started.
