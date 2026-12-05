# PE3 Task 5C1 - Independent full-count oracle harness

## Implementation plan and execution ledger

**Goal:** Prepare, without executing, one separately guarded full-count Candidate B
reference path. Owner Task 5C1 is the implementation specification. Only its four
allowed files may change. No full permit, real ignored entry, commit or remote
operation is authorized.

**Architecture:** A separate integration-test adapter and Windows supervisor use
the existing PE2 reference evaluator and accepted combinatorial unranking.
The only shared change is a narrow single-ordinal board accessor; the 256-board
selection policy remains unchanged. The new supervisor uses its own full-only
configuration, permit, marker store and result namespace, while sharing the
existing cross-experiment mutex name. Windows safety code is isolated in the new
module so existing production and calibration controls remain untouched.

**Technology:** Rust 1.100.1, edition 2024, standard library and existing Windows
FFI patterns; no dependencies or CI changes.

**Baseline:** `8fb11b66e41d5bb10eaf9e617214b263f9f23edc`, branch
`feature/pe3-heads-up-equity`, clean including untracked files. Windows
`x86_64-pc-windows-msvc`, rustc `1.100.1 (20ddd0171 2026-11-25)`.
Baseline `cargo test --locked`: PASS, exit 0, 154 passed, 11 ignored, no failures.

### Planned steps

- [x] Read instructions/specification and inspect baseline; pass ordinary tests
  before source modifications.
- [x] Write failing bounded tests for single-ordinal access, exact traversal,
  conservation/half ties, incomplete work, cancellation and protocol/guards.
- [x] Implement streaming traversal with independent unranking and checked
  counters; keep actual reference evaluations in new tests at small fixtures.
- [x] Implement separate guarded ignored full parent/child and synthetic entries,
  new permit/store namespace, source snapshots and established Windows controls.
- [x] Verify focused GREEN, release preparation, dedicated synthetic-only Windows
  safety suite and complete ordinary Cargo gate.
- [x] Obtain separate read-only technical/mathematical review; fix in-scope
  findings and repeat required bounded verification.
- [x] Complete this report and inspect final Git scope/whitespace.

### Review focus

- A copied calibration permit, reversed pair or inherited production grant must
  fail before consumption/spawn.
- A missing, duplicate, malformed or misplaced progress/result record must not
  label partial work complete.
- Any cancellation/deadline, including immediately before publication, must
  suppress complete output; hard watchdog must handle non-cooperative children.
- Arbitrary conservative counts must validate independently of historical
  production targets; compare targets only after verified completion, retaining
  mismatch evidence.
- Build snapshots, PID/nonce framing and stable source/attempt markers must bind
  exactly one child to reviewed source with no retry or leftover Job members.

**Ruling:** Work in the explicitly requested native checkout and feature branch;
the user requires this exact branch/checkpoint and limits changed files. Keep
the plan/ledger inside the requested report instead of adding a separate plan
file. No Git configuration, worktree, historical report or source outside the
allowed list will be modified.

## Execution status

Implementation, bounded verification and independent review are complete and
ready for owner review. **No full reference equity calculation has been
executed.** Future full-count execution remains unapproved, including use of the
proposed 600/660-second ceilings. No genuine full permit, consumed marker or
external full attempt store was created, and no real ignored entry was selected.

## Files and guarded architecture

| File | Responsibility |
|---|---|
| `tests/reference_full_supervised.rs` | Fixed full identity/configuration, complete-only mathematical/result contract, streaming ordinal accumulation, cooperative bridge, ignored real and synthetic entries, bounded tests |
| `tests/support/pe3_reference_full_supervisor.rs` | Separate Windows ownership, source/executable/permit checks, one-time consumption, Job/mutex/watchdog/capture/monitor/reap controls and synthetic safety fixtures |
| `tests/support/reference_equity.rs` | Add only `ReferenceBoards::at_ordinal`, a single-board wrapper over unchanged `lex_indices`; old `select`/`MAX_SELECTED=256` unchanged |
| `docs/reviews/pe3-task5c1-full-oracle-harness.md` | Plan/ledger, design, verification evidence, review and remaining approval gate |

The real ignored entries are `pe3_reference_full_supervisor` and
`pe3_reference_full_child`. Synthetic-only entries are
`pe3_reference_full_supervisor_smoke` and `pe3_reference_full_synthetic_child`.
Each requires strict exact ignored selection; broad ignored selection cannot
start real work. Ordinary tests never select these entries.

The new runtime namespace is **`PE3_REF_FULL_*`**, with separate authorization
identity `EXECUTE-ONE-PE3-FULL-REFERENCE-B`. This string alone cannot execute:
the parent also requires exact B orientation and count, `lex-full-v1`, Windows
release, exact compiler, reviewed clean Git SHA, current source snapshots,
explicit bounded numeric configuration and a genuine external one-use permit.
Inherited production/calibration PE3 variables are forbidden. The child receives
only sanitized full-reference configuration and must attest its own snapshots,
permit, consumed marker/nonce, Job membership and current START handshake before
entering the reference path.

Full-only permit version: `PE3_REF_FULL_PERMIT_V1`. It binds the exact compiled
checkout, source SHA, attempt, pair, `lex-full-v1` and count 1712304, with exact
UTF-8 LF bytes and final newline. This schema is documented without preparing a
genuine permit. Calibration `PE3_REF_PERMIT_V1` and its consumed marker cannot
grant full work. Required external full store:
`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence`, derived from the
compiled checkout parent, canonicalized and required outside checkout/temp.
It was absent at preflight; this task does not create it.

The consumption key is stable lowercase `<source>-<attempt>.consumed`, independent
of permit filename; contents include the full-only version, source, attempt and
nonce. CreateNew + WriteThrough + durable flush occurs before the sole spawn.
Copies/renames cannot provide another retry key. Missing/unusable external
storage fails closed. No genuine attempt is consumed in implementation tests.

The Windows implementation follows the established reviewed design in its own
new module. It does not import or change the approved production/calibration
supervisors. Shared mutex name: `Local\TheStudyPe3EquitySupervisor`.
Full Job namespace: `Local\TheStudyPe3RefFull-<nonce>`. One-child Job ownership,
kill-on-close, exact READY framing, nonce-bound START/PING/CANCEL, independent
watchdog, handle-based peak working set, bounded draining stdout/stderr capture,
monitor-gap detection, RAII cleanup, exit/reaping and zero final Job members
remain mandatory. There is no retry loop.

## Complete result protocol

Progress records are `PE3_REF_FULL_PROGRESS processed=<n>` at 65,536-board
intervals and the final domain count: 26 interval records plus 1712304, exactly
27 monotonic records. Only one child `PE3_REF_FULL_RESULT` may follow them.
It carries candidate, oriented pair, selector, count, W/L/T, H2/V2, explicit
exact numerator/denominator equities, rational-derived floating-point equities,
source, attempt, positive kernel nanoseconds and `complete=true`.

Parsing checks canonical numeric text and exact reconstructed fields, complete
progress, arithmetic conservation, identities and timing against the actual
supervisor window and configured cooperative deadline. Missing, duplicate,
reordered, corrupt or foreign success records fail. Neither `PE3_REF_SAMPLE`
nor `PE3_VERIFIED` labels this full reference result. The parent first validates
the child/process/resource result, then retains the actual full result and
`PE3_REF_FULL_HISTORICAL` target record before comparison. Only a match emits
`PE3_REF_FULL_COMPARISON matched=true`; a mismatch fails without changing targets.

## Mathematical contract and independence

The future execution identity is exactly Candidate B, Hero `As Kh`, Villain
`Qc Qd`, with only these four distinct cards excluded from the standard deck.
The remaining ascending-ID deck has 48 cards. Independently checked binomial
arithmetic gives `C(48,5) = 48*47*46*45*44/120 = 1,712,304`.

Complete work means visiting ordinals **0 through 1,712,303**, in order, once
each. A single-board accessor uses the existing checked combinatorial unranking
algorithm; production board traversal and production hand ranking are not
part of this reference path. Only the 48-card deck, one board, evaluator-local
temporary state and scalar counters are needed; there is no board inventory.
For each increasing prefix, unranking partitions its remaining ordinal range
into disjoint suffix blocks of size `C(n-candidate-1, remaining_positions)`.
Subtracting skipped blocks chooses exactly one next card and leaves the rank
within that block. Repeating for five positions gives a bijection between the
integer domain and legal increasing five-card combinations. A sequential loop
over the exact ordinal domain therefore omits and duplicates no board; this is
a coverage argument, not a claim to have executed the full domain here.
The immutable PE2 reference retains its bitmask subset enumeration and rank
comparison. One seven-card reference evaluation (21 five-card subsets) remains
the largest non-cooperative operation. Controls are checked before each board,
between player evaluations, after both and immediately before publication.

Successful complete counts must satisfy, with checked integer arithmetic:

```text
N = W + L + T = 1,712,304
H2 = 2W + T
V2 = 2L + T
D2 = 2N = 3,424,608
H2 + V2 = D2
Hero equity = H2/D2; Villain equity = V2/D2
```

Exact counts and doubled numerators are primary evidence; floating-point values
are derived at the output boundary without truncating half ties. The future
full workload implies 3,424,608 `oracle_best` and 71,916,768 `oracle_five` calls.
These are arithmetic workload counts, not executed work in this task.

Historical B1 production counts are **comparison targets only**:
`W=730541, L=975909, T=5854`. Their derived H2/V2 are 1,466,936 / 1,957,672.
Reference accumulation must not use these integers as expected outcomes.
Comparison is permitted only after independently completed, validated counts;
a mismatch must retain both actual and historical records and fail verification.

## Prospective resource envelope - not execution approval

| Control | Implementation ceiling proposed for a future single attempt |
|---|---:|
| Cooperative deadline | 600,000 ms |
| Independent hard timeout | 660,000 ms |
| Child working-set stop trigger | 536,870,912 bytes (512 MiB) |
| Combined child output and parent diagnostic reserve | 1,048,576 bytes |
| Parent diagnostic reserve within that ceiling | 65,536 bytes |
| Maximum monitoring gap | 250 ms |
| Children / candidates / retries | 1 / 1 / 0 |

Every runtime limit must be explicitly supplied and validated; missing, zero,
malformed or excessive values fail closed. These proposed ceilings do not change
the existing production/calibration 115/120-second controls or authorize their
use for real full-reference work. Memory/gap measurements are sampled stop
triggers rather than instantaneous physical caps.

Task 5B2 measured 23,940,900 ns for 256 selected boards, 5.625 MiB child peak and
21 ms maximum gap. Purely multiplying sample time by `1712304/256` gives
**160.13319856875 seconds**. This is an illustrative linear extrapolation:
complete sequential traversal, allocator behavior and system load remain
unmeasured. No full runtime or resource-compliance guarantee follows. Any future
execution needs explicit owner acceptance of its numeric limits, source, pair,
one-use attempt and supervision plan; exceeding them must abort without retry.

## Test-first evidence

All focused RED/GREEN runs used:

```powershell
cargo test --locked --test reference_full_supervised
```

Cargo was resolved through `C:\Users\Lenovo\.cargo\bin`. Failing stubs preceded
the new traversal/accessor/identity/result implementations. The recorded runtime
failures were assertions against missing behavior, not compiler errors.

| Cycle | Observed RED | GREEN / retained evidence |
|---|---|---|
| Initial traversal/accessor | 2 runtime failures; tool shell exit 1, Cargo exit not separately captured | Terminal transcript only; superseded by persisted expanded RED |
| Expanded traversal/identity/protocol | 7 passed, 4 failed, 4 ignored; explicit failures from unimplemented identity, arithmetic and ordinal access | `target/pe3-full-red-2.log`; focused GREEN then 17 passed, 4 ignored |
| Canonical numeric runtime configuration | 19 passed, 1 failed, 4 ignored: `+600000` was incorrectly accepted; captured Cargo exit 101 | `target/pe3-full-red-3.log`; corrected canonical parsing |
| Configured cooperative timing | 19 passed, 1 failed, 4 ignored: protocol accepted a kernel above the actual configured deadline; captured Cargo exit 101 | `target/pe3-full-red-4.log`; configured deadline checked separately from implementation ceiling |
| Final focused suite | All implemented bounded behaviors | PASS, exit 0, 20 passed, 4 ignored: `target/pe3-full-green-3.log` |

The expanded RED command displayed a log tail afterward, masking its shell exit
to zero; its Cargo numeric status was not separately retained. Its log explicitly
records four failing runtime tests. No inferred numeric exit is presented as
observed evidence. An intermediate missing-module compilation failure was not
counted as a RED result.

Focused coverage includes fixed/reversed/wrong/overlapping identity; legal deck
exclusion and first/last/out-of-range ordinals; independently enumerated complete
21-board tiny-domain unranking; seven-outcome synthetic traversal; odd ties,
overflow and incomplete conservation; cancellation and deadline checkpoints,
including after all tiny-domain outcomes but before publication; canonical
configuration/results and corrupted integer/equity/source/attempt fields;
missing/duplicate/reordered/late progress; strict selection; bound permits and
stable atomic replay rejection; source snapshot mismatch; exact READY PID/nonce,
partial/stale/duplicate framing; and START/control/pipe-loss behavior.

No new ordinary test traverses the complete reference domain. Full-cardinality
and protocol tests use arithmetic and synthetic records, not 1,712,304 oracle
outcomes. Real reference checkpoint tests reuse one Task 5A golden board with
four bounded calls, including interrupted calls; no new test approaches the
256-outcome ceiling. The immutable PE2 evaluator and accepted unranking bodies
remain unchanged.

## Dedicated Windows release synthetic safety verification

Release preparation used `cargo test --release --locked --test
reference_full_supervised --no-run`; no real entry was executed.
The only explicitly selected ignored entry was:

```powershell
cargo test --release --locked --test reference_full_supervised pe3_reference_full_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

Two bounded synthetic sweeps were performed: initial PASS in 6.27 s, then final
PASS in **6.25 s** after tightening the assertion to reject actual full-result
and existing production/calibration success protocols from synthetic output.
These are test-suite repetitions, not retries of any real calculation. Each
sweep used ten sequential synthetic children, one child attempt per fixture,
without reference evaluation, genuine authorization, permit or store creation.

Final log: `target/pe3-full-synthetic-smoke-final.log`. Earlier log:
`target/pe3-full-synthetic-smoke.log`. Final observed metrics:

| Fixture | Elapsed ms | Peak working set bytes | Maximum gap ms | Exit / expected behavior |
|---|---:|---:|---:|---|
| success | 72 | 5,591,040 | 21 | 0, valid handshake and synthetic success |
| guard | 65 | 5,730,304 | 21 | 101, rejected before READY/work |
| badnonce | 65 | 5,799,936 | 21 | 101, invalid START rejected |
| cancel | 170 | 5,287,936 | 21 | 20, cooperative cancel; acknowledgement 20 ms |
| expired | 45 | 5,804,032 | 21 | 101, deadline stop before valid START/work |
| deadline | 126 | 5,300,224 | 21 | 21, cooperative deadline |
| uncooperative | 1,783 | 5,120,000 | 22 | 124, independent watchdog forced exit; termination acknowledgement 27 ms |
| memory | 1,763 | 9,314,304 | 24 | 124, above synthetic 6,123,520-byte stop trigger; termination acknowledgement 11 ms |
| log | 1,769 | 5,128,192 | 25 | 124, 8,311 raw bytes exceed synthetic 256-byte ceiling; retained only 256; termination acknowledgement 8 ms |
| gap | 369 | 5,283,840 | 281 | 20, deliberate monitor-gap breach and cancellation; acknowledgement 20 ms |

Every final fixture reports **attempts=1, reaped=true, active_after_exit=0**.
All expected stop conditions were asserted by the suite. Deliberately reduced
synthetic controls exercise breaches; they do not widen real controls or predict
real full-workload timing/memory. The gap fixture deliberately exceeds 250 ms;
all other final gaps were at most 25 ms. The watchdog handles a child that ignores
cooperative cancellation, preserving the first deadline stop reason.

## Regression preservation and final verification

The implementer ran the complete ordinary gate, then the coordinating agent
independently reran the final ordinary gate against reviewed source:

| Command | Final result |
|---|---|
| `cargo test --locked` | PASS, exit 0: 174 passed, 15 ignored, 0 failed; doc tests 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 with command-local checkout safe-directory handling |
| `git status --short` | Exactly the four allowed paths shown below |

Final coordinating-agent test log: `target/pe3-task5c1-final-test.log`.
Implementer gate log: `target/pe3-full-ordinary-gate.log`.
Logs and Cargo build artifacts are ignored local evidence, not tracked delivery
files. Windows verification is local; no new remote CI or Linux execution is
claimed. Windows-only supervision remains conditionally compiled and received
source review.

The unchanged Task 5A suite passes its 17 golden boards, 768 A/B/C differential
board outcomes, B sample histogram 114/142/0, swap invariance and both suit maps.
PE2 corpus/census tests and existing production/calibration guards also pass.
Protected baseline byte hashes were rechecked for both calibration files,
immutable `reference_evaluator.rs`, `equity_differential.rs` and `src/equity.rs`:
**5/5 unchanged**. Git reports only a seven-line addition to the existing shared
support file; its existing sample code and all historical reports are unchanged.

Final checks found zero PE3 environment variables, no active Cargo/rustc or
equity/reference supervised process, and the proposed external full-attempt
store still absent. No previous authorization/permit was reused. Git warnings
about restricted global-ignore access and prospective LF/CRLF conversion are
nonfatal; no Git configuration or security policy was changed.

## Independent technical and mathematical review

Separate read-only reviewer: `/root/full_oracle_harness_review`.
Findings: **Critical=0, Important=0, Minor=1 resolved; no unresolved findings**.
The Minor finding corrected this report's description of production traversal;
the report now accurately says "production board traversal". No code change was
required by the review.

The reviewer checked independent unranking and PE2 ranking, complete-domain
ordinal ownership, integer/tie conservation, cancellation and publication,
canonical completion/progress parsing before historical comparison, one-use
permit/source/executable binding, exact selection, real/synthetic separation,
shared mutex/Job/watchdog/capture/memory/gap/reaping controls and preservation of
calibration limits. They read focused/ordinary/final synthetic execution logs.
They ran no tests, calculations, synthetic processes, authorization or marker
operations and changed no files. This is source, mathematical and recorded
evidence review, not complete-count oracle certification or execution approval.

The final coordinating-agent source hashes match the review:

| File | SHA-256 |
|---|---|
| `tests/reference_full_supervised.rs` | `2ba525f932022f705081c0444fa7d36a9d318d19ac4480417391cda4f0da44b5` |
| `tests/support/pe3_reference_full_supervisor.rs` | `9aa443485426dc64b5ebc056c4b7ac17aebd03ae732d19bfdbc33ecad3419b9e` |
| `tests/support/reference_equity.rs` | `0f7b49fc72cc7f044ec81cdadc13829a695f18458c0b6fd9506fce82a8c309f7` |

## Final Git status and remaining owner gate

HEAD remains `8fb11b66e41d5bb10eaf9e617214b263f9f23edc` on
`feature/pe3-heads-up-equity`. Nothing is staged:

```text
 M tests/support/reference_equity.rs
?? docs/reviews/pe3-task5c1-full-oracle-harness.md
?? tests/reference_full_supervised.rs
?? tests/support/pe3_reference_full_supervisor.rs
```

Recommendation: owner review of this implementation, then a separately reviewed
clean source checkpoint and **new explicit authorization for exactly one B
full-reference attempt**, if desired. That authorization must accept numeric
limits, the supervision/evidence plan and full-workload uncertainty, and bind a
fresh secure attempt to source and checkout in a newly prepared external permit
and durable intent/terminal ledger. The real harness cannot run from this dirty
review checkout. Any breach or ambiguous outcome must fail closed without retry;
another experiment needs another authorization.

**No full reference equity calculation, production full matchup, new B/256
calibration or range workload was executed.** No full counts are certified by
this task. No caching, Monte Carlo, parallel evaluation, batching, dependency,
CI, production, PokerCoachApp or subsequent-phase change was made. No commit,
push, merge or deployment was performed.
