# PE3 Task 5A — Independent equity oracle preparation

Date: 2026-12-05. Reviewed baseline/source HEAD:
`bb7b00c2551ab3a68e89cdab14cc3e7cd0a8fa17`.
Branch: `feature/pe3-heads-up-equity`; repository origin matches
`art-harutyunyan/the-study-poker-engine`. Initial tree completely clean.
Rust 1.100.1 x86_64-pc-windows-msvc confirmed.

## Scope, design and implementation plan

The owner's Task 5A specification supplies the approved design and scope. Work
stays in the specified existing feature checkout; no additional worktree,
dependencies, source changes, execution permissions or files outside the four
authorized paths are required. The execution ledger/plan is this authorized
evidence report, rather than an additional repository design/plan file.

1. [x] Read applicable instructions and specified contracts, source and historical
   evidence; confirm baseline and run ordinary pre-modification gate.
2. [x] Extract PE2 OracleRank/oracle_five/oracle_best unchanged into reusable
   test support, retaining all PE2 golden and differential tests.
3. [x] RED/GREEN typed showdown validation and manually reasoned outcomes.
4. [x] RED/GREEN checked combinatorics, direct lexicographic unranking and bounded
   explicit sample selection; verify against a small independently enumerated
   index domain, without enumerating the real board domain.
5. [x] Verify 256 selected boards each for A/B/C (768 primary boards), plus the
   fixed golden set. Check per-board swaps and two global suit permutations.
6. [x] Run required focused/full ordinary gate, obtain independent read-only
   mathematical/source review, document findings and Task 5B proposal.

Design: share only the existing allocation-heavy PE2 ranking implementation.
Keep equity-specific errors, showdown and board-selection helpers in
`tests/equity_differential.rs`; no dependency on production evaluator internals.
Use HashSet card identities for nine-card validation. Typed Card/Combo already
exclude impossible card IDs and within-combo duplicates.

The production legal-board iterator actually uses iterative lexicographic
successors, despite the request's reference to nested loops. Reusing that would
reduce structural independence. Direct lexicographic combinatorial unranking
skips blocks counted by checked binomial coefficients and accesses any ordinal
without traversing prior boards. This is chosen over successor traversal for
independence and bounded widely spaced samples. No complete inventory is built.

Primary sample identity: `lex-spread-v1`, exactly 256 ordinals
`floor(i*(C(48,5)-1)/255)` for i=0..255, including both endpoints. Explicit
ordinal selection rejects empty, duplicate, out-of-domain or >256 requests
before producing boards. No sampled W/L/T is promoted to full equity evidence.

Baseline gate: `cargo test --locked` PASS (129 passed, 0 failed, 7 ignored);
fmt, Clippy with -D warnings and all-target Cargo check PASS, exit 0;
Git whitespace/status clean. Baseline test log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task5a-baseline.log`.
No pre-existing PE3 variables were present. Full/smoke/timing entries stayed
ignored. Ordinary census/differential tests are existing regression workloads.

## Files and reference provenance

Created `tests/support/reference_evaluator.rs`, `tests/equity_differential.rs`
and this report. Modified only `tests/evaluator_differential.rs` to import the
extracted oracle and remove its local definitions/BTreeMap import. The PE2
goldens, corpus seeds/sizes, comparisons, invalid-input tests and ignored
performance entry are retained. No production, supervisor, dependency, CI,
architecture, historical evidence or application file was changed.

Reference origin: PE2 independent concepts in the reviewed baseline's
`tests/evaluator_differential.rs`. The same category 0..8 and variable-length
kicker vector compare lexicographically; BTreeMap rank frequencies explicitly
select quads/trips/pairs/singletons. Straight detection matches rank bitsets,
including wheel 0x100f; a suit set detects flushes. Best-five search uses
input-index bitmasks and verifies 1/6/21 distinct subsets, choosing their maximum.
Production instead uses fixed arrays, group sorting, adjacent ranks and nested
five-card subset loops. The reference imports only Card and standard collections;
it calls no production rank/evaluation helper. Production evaluate_best is
called separately only by the differential comparison function.

Shared assumptions: approved Card rank/suit identities, standard category and
kicker rules. This authored PE2 reference is structurally separate; it is not
a third-party externally certified evaluator. Its five/best functions retain
their documented distinct-card/length preconditions and assertions. The new
fallible showdown boundary validates all nine cards before calling them.

## Showdown contract, validation and golden boards

`oracle_outcome(hero: Combo, villain: Combo, board: [Card;5])` returns typed
`Result<Ordering, OracleError>`: Greater means Hero wins, Less loses, Equal ties.
Validation precedence is cross-player hole duplication, duplicate board cards,
board/hole overlap, then exactly nine distinct identities. HashSet identities
are used rather than production mask validation. Every valid hand is evaluated
with oracle_best, and reference ranks are compared directly. Invalid states
return errors, never ties. The board parser also rejects incorrect lengths and
invalid Card spellings, preserving CardError in a typed variant. Invalid Card
IDs and within-Combo duplicates cannot be constructed through PE1 safe APIs;
their rejection is explicitly tested. No unsafe construction path is added.

The following fixed set of 17 boards is additional to the primary selection.
Expected results were specified manually before implementation; all were
observed as expected. Each also checks the reversed ordering on player swap
and unchanged ordering under both suit maps below.

| Case | Hero | Villain | Board | Expected and reason |
| --- | --- | --- | --- | --- |
| High card | As Qd | Ks Jd | 2c 4h 7s 9c Tc | Hero: ace high over king high |
| Pair rank | Ac Ad | Kc Kd | 2c 5h 8s 9c Jh | Hero: aces over kings |
| Pair kicker | As Qd | Ah Jd | Ac 9h 7s 4c 2d | Hero: pair aces, Q kicker over J |
| Two pair | As Kd | Qc Qd | Ah Kh 8c 5s 2h | Hero: aces/kings over one pair |
| Trips | 7c 7d | As Kd | 7h Js 9c 4d 2s | Hero: three sevens over high card |
| Straight | 9c 8d | Ac Ah | 7s 6h 5c Kd 2s | Hero: nine-high straight over pair |
| Wheel | As 2d | Kc Kd | 3c 4h 5s 9d Jh | Hero: five-high straight over pair |
| Flush | Ah 9h | As Ad | Kh 7h 2h Qc 3s | Hero: five hearts over pair |
| Full house | Qc Qd | As Kd | Qh 7c 7d 2s 9h | Hero: queens full of sevens |
| Quads | 8c 8d | As Ah | 8h 8s Kc 4d 2h | Hero: four eights over two pair |
| Straight flush | 9h 8h | As Ad | 7h 6h 5h Kc 2d | Hero: nine-high heart straight flush |
| Board plays | 2c 3d | 4c 5d | Ts Js Qs Ks As | Tie: royal flush on board |
| Distinct holes tie | As Kd | Ah Kc | Qc Jd Ts 2h 3s | Tie: both make Broadway |
| Flush kicker | Ah 3c | Kh 4c | Qh 9h 7h 2h 5s | Hero: A-high over K-high flush |
| Full house trips rank | Ac Ad | Kc Kd | Ah Kh 2c 2d 3s | Hero: aces full over kings full |
| Quad kicker | As 2d | Kh 3d | 9c 9d 9h 9s 4c | Hero: shared quads, A over K |
| Two pair kicker | Qc 3c | Jc 4c | Ac Ad Kc Kd 2s | Hero: shared AA/KK, Q over J |

Suit maps in approved c/d/h/s index order are `[1,2,3,0]` (four-cycle) and
`[3,1,2,0]` (clubs/spades exchange). Each is checked on all 52 Card IDs for
bijectivity, exact suit mapping and preserved rank. They apply globally to
both hands and board, including the flush/straight-flush fixtures.

## Independent board selection and exact bounded workload

Available deck is built independently from all 52 Card IDs after excluding a
HashSet of four validated hole cards; exactly 48 ascending identities remain.
`choose` uses checked u128 multiplication/division and checked conversion to u64
at each binomial recurrence step. A separate checked product verifies
`48*47*46*45*44/(1*2*3*4*5)=1,712,304`. C(64,32) tests a fitting coefficient
whose multiply-before-divide intermediate exceeds u64; C(100,50) errors on
overflow, and invalid combination shapes are rejected.

For each prefix, direct lexicographic unranking counts a candidate's suffix
block with C(remaining,width), subtracts whole blocks and selects only the target
tuple. At most the small deck's candidate prefixes are inspected per ordinal;
no earlier board traversal or complete board inventory exists. A separate
7-bit mask inventory checks all 35 index triples on a tiny seven-item domain,
not the 48-card board domain. Real-deck tests pin first/last boards and ordinal
43-to-44 suffix carry, exclusions, deterministic order and explicit identities.

Primary selector limit: 256 ordinals per request, rejected before selection if
empty, over budget, repeated or outside 0..1,712,304. A complete full-equity
entry/iterator is not exposed. Primary fixtures are exactly A/B/C; checked total
768 is asserted below the authorized 1,024 ceiling. Each actual board has five
strictly ascending IDs, no repeated sample identity and nine distinct combined
cards. Extra generator-only tests select small explicit boundary lists, without
evaluating showdowns. The full board count is verified algebraically only.

`lex-spread-v1` uses the formula in the design section: first ordinals
0, 6714, 13429; last 1,705,588 and 1,712,303. Ordinal plus exact oriented pair
fully identifies each selected board. This is deterministic coverage, not a
uniform random sample, Monte Carlo equity, confidence interval or unbiased
equity estimate. No sample was chosen or discarded based on an outcome.

| Candidate | Exact pair | Selected | Reference sampled W/L/T | Production agreement |
| --- | --- | ---: | --- | --- |
| A | Ac Ad / Ah As | 256 | 6 / 3 / 247 | 256 exact outcomes, zero mismatches |
| B | As Kh / Qc Qd | 256 | 114 / 142 / 0 | 256 exact outcomes, zero mismatches |
| C | 7c 6c / Ad Kh | 256 | 113 / 143 / 0 | 256 exact outcomes, zero mismatches |

The primary test compares both production seven-card ranks separately against
the independent reference showdown outcome, with exact candidate/pair/ordinal/
board/reference/production failure diagnostics. For each selected board it also
checks reference swap and both global suit permutations. Per successful primary
test execution: 768 base comparisons and 3,072 reference outcomes including
metamorphic checks, plus 68 reference outcomes for 17 golden boards and their
three transformations. Those additional evaluations are per-board checks, not
full swap/repeat equity runs. Focused and full ordinary Cargo commands rerun
these same bounded tests; their durations are not a full-oracle benchmark.

## RED/GREEN and PE2 preservation evidence

1. After moving existing reference implementations, focused PE2 tests passed:
   five passed, one performance entry ignored. The baseline already tested the
   extracted implementation; this step was a behavior-preserving refactor.
2. New showdown functions initially returned typed NotPrepared stubs. Ran
   `cargo test --locked --test equity_differential -- --nocapture`: exit 101,
   one suit-map test passed and three new tests failed on the missing showdown/
   parser behavior. Implemented validation and reference comparison: four
   passed, zero failed. No compile failure was used as behavioral RED evidence.
3. Added selector/combinatorics/primary tests before their implementations, using
   NotPrepared stubs. Same focused command: exit 101, four existing tests
   passed and five selection tests failed. Implemented checked combinatorics,
   unranking/deck filtering, limits and explicit sample identities: nine passed,
   zero failed; all 768 primary comparisons agreed. Stubs were removed.

Logs in `C:\Users\Lenovo\AppData\Local\Temp`:
`pe3-task5a-showdown-red.log`, `pe3-task5a-showdown-green.log`,
`pe3-task5a-selection-red.log`, `pe3-task5a-selection-green.log`.
Intermediate unused-function/import warnings disappeared once implementation
and comparison tests were complete. Final lint must pass with -D warnings.

## Historical full-count targets — not oracle expectations

| Candidate | W | L | T | N |
| --- | ---: | ---: | ---: | ---: |
| A | 37,210 | 37,210 | 1,637,884 | 1,712,304 |
| B | 730,541 | 975,909 | 5,854 | 1,712,304 |
| C | 720,259 | 985,515 | 6,530 | 1,712,304 |

Sources: historical Task 2C second attempt and A1/A2/B1/C1 evidence reports.
These are previously observed production outputs, preserved unchanged. They
are comparison targets for future complete reference work, not trusted oracle
expectations embedded in these tests. Sampled agreement cannot establish any
complete W/L/T equality. A's suit-symmetry identity does not derive its tie count;
its deterministic selected sample need not have W=L because it is not closed
under that bijection. No full-count result has been independently validated here.

## Task 5B proposal — unapproved, not implemented or executed

One full reference candidate would require 1,712,304 reference outcomes,
3,424,608 oracle_best evaluations and 71,916,768 oracle_five subset evaluations.
The reference additionally allocates maps, vectors and sets, checks subset
identities and scans masks. Production's measured roughly 5–11 second kernel
times cannot establish its cost. Current debug test duration includes bounded
symmetry/production assertions and scheduling noise; it is not a controlled
release performance measurement. Full runtime and peak process memory remain
unmeasured. No full reference resource envelope is approved by this report.

Proposed sequence for owner approval:

1. Separately authorize a small, supervised release reference calibration
   (at most 256 boards, explicit pair/ordinals and invocation count) if needed
   to choose credible limits. Do not automatically escalate from a small run
   to a full run or extrapolate a guaranteed bound from one timing.
2. Review a dedicated reference child and distinct exact supervisor entry with
   fixed allowlist and a fresh one-candidate, one-attempt authorization. B is a
   useful proposed first asymmetric target; the owner chooses the exact pair.
   Exact oriented IDs, reviewed clean SHA, toolchain/build mode and embedded
   reference source snapshots/hashes must be checked before child work.
3. Review deadline/cancellation checks per board and during expensive subset
   work, monotonic timing, a hard independent watchdog, Job Object membership,
   single-process mutex, nonce-bound READY/START/heartbeat/cancel, bounded
   progress counters and complete cleanup/reaping. No partial count is success.
4. As a conservative starting proposal, retain existing 512 MiB child working
   set trigger, 1 MiB combined output/evidence budget and 250 ms maximum monitor
   gap. These are proposed constraints for a new reference path, not newly
   approved measured limits. Cooperative/hard runtime values require calibration
   and explicit approval; the existing production 115/120 s windows remain
   unchanged and are not repurposed or enlarged here.
5. Emit infrequent bounded monotonic progress counts, final exact W/L/T/N,
   doubled numerators and rational-derived floats under a reference-specific
   record. Preflush durable attempt intent outside checkout/temp, retain bounded
   output and hashes, then append consumed terminal outcome on every exit.
   Fail/abort on ambiguous output, identity/limit/math/IPC failure or incomplete
   cleanup; never retry automatically or accept a partial prefix.
6. Require the full reference count, legal-domain coverage/uniqueness and integer
   conservation checks before comparing all W/L/T with the preserved production
   target. A disagreement stops work; no expected count or tolerance is changed.

Existing Windows Job Object/RAII, watchdog, bounded capture and cleanup primitives
are plausible reusable mechanisms, but the current adapter hardcodes the
production child, production snapshot inputs and production PE3 result schema.
It does not currently snapshot the new independent reference files and cannot
simply label their output PE3_VERIFIED. A separately approved extension must
bind the new child/reference inputs and distinct record/authorization explicitly,
preserve all existing production guard/limit behavior and test it independently.
Any shared primitive extraction must avoid broadening the production entry or
making missing source/authorization fall back to computation. No supervisor
change or reference full entry is implemented in Task 5A.

If calibration suggests the full reference is impractical under agreed limits,
consider a separately approved external exact oracle. Review its model (52-card
Hold'em, four excluded holes, no additional dead cards, five unordered board
cards, best-five ranking, half ties), exact-count versus rounded-percent output,
encoding/orientation, version/source provenance, license and reproducibility.
Rounded calculator percentages alone cannot certify all exact W/L/T counts.
No external service was called and no alternative oracle was selected here.

## Final verification and review

| Required command | Observed result |
| --- | --- |
| `cargo test --locked --test evaluator_differential` (with --nocapture) | PASS: 5 passed, 0 failed, 1 ignored |
| `cargo test --locked --test equity_differential` (with --nocapture) | PASS: 9 passed, 0 failed, 0 ignored |
| `cargo test --locked` | PASS: 138 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 |
| `git status --short` | Exactly the four authorized paths below |

Focused tests used --nocapture to retain the corpus and sample observations;
no ignored selection was used. Final ordinary test log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task5a-final-gate.log`.
Focused PE2 duration was 3.13 s, new differential 1.77 s; full-gate new
differential 1.76 s, census 10.67 s and PE2 differential 1.84 s. These are debug
test durations, not reference-kernel benchmarks or full-oracle runtime bounds.
PowerShell formats native Cargo progress stderr as NativeCommandError records
in redirected logs; actual recorded Cargo exits were 0. RED exits were 101.

Author verified extracted reference bodies against baseline source, allowing
only visibility changes and line-ending normalization. All original PE2 source
from category_number onward is unchanged after newline normalization. Retained
PE2 corpus observations exactly match acceptance evidence: 20,000 unique
five-card hands and ordering pairs, category histogram
`[10109,8400,945,407,75,32,24,6,2]`, less/equal/greater `[9980,6,10014]`;
2,000 each six/seven inputs and 4,000 ordering pairs, `[2026,3,1971]`.
The reference support file has no production evaluator import/call or HandRank
dependency. No fixture count, seed, expected key or historical W/L/T was changed.

Independent read-only reviewer `oracle_preparation_review` reported
**Critical 0, Important 0, Minor 0**. It inspected baseline/current source,
contracts, evidence and final test log, independently reasoned through all 17
goldens, and confirmed ranking/kickers, nine-card error boundary, reference
independence, unranking, exact arithmetic, exclusions, sample caps/identities,
swaps, both suit maps including flush cases, preserved PE2 behavior and the
absence of full traversal/authorization leakage. No finding is open or deferred.

The reviewer read log outcomes supporting focused PE2 5 passed/1 ignored,
new differential 9 passed, full ordinary 138 passed/7 ignored and the sampled
histograms. It did not run tests or calculations, change a file, set execution
variables or alter Git state. This is source/mathematical/recorded-evidence
review, not runtime witnessing, toolchain attestation, full-count poker oracle
verification or final PE3 acceptance. Other gate exits are author execution
evidence. The final documentation updates record the completed gate/review.

## Git state and remaining gate

HEAD remains `bb7b00c2551ab3a68e89cdab14cc3e7cd0a8fa17` on the approved branch.
Final inspected working tree, with nothing staged:

```text
 M tests/evaluator_differential.rs
?? docs/reviews/pe3-task5a-oracle-preparation.md
?? tests/equity_differential.rs
?? tests/support/reference_evaluator.rs
```

Git global-ignore permission and LF/CRLF warnings are nonfatal; no Git
configuration, security control or prior evidence was changed. No PE3
authorization variable was set by this task, and no full/smoke/performance entry
was selected. No full equity process was launched. No range execution, Task 5B,
PE4, CFR, solver, PokerCoachApp change, commit, push, merge or deploy occurred.

**No full reference equity calculation and no additional production exact-equity calculation were executed.**

The complete-count oracle comparison and final PE3 acceptance remain open.
Task 5A establishes bounded board-outcome agreement and preparation for owner
review only; it does not independently validate the historical full counts.

**No full reference equity calculation and no additional production exact-equity calculation were executed.**
