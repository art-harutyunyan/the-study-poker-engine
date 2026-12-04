# PE3 Task 5B1 — Reference calibration harness evidence

Date: 2026-12-05. Baseline: `2dee70fc17d1df1b401445da1bd7bb34830867d0`.
Repository/branch match the requested engine and `feature/pe3-heads-up-equity`;
initial tree completely clean. Rust 1.100.1 x86_64-pc-windows-msvc confirmed.
Baseline ordinary gate passed 138 tests, zero failed, seven ignored; no PE3
variables or active equity/reference process found. Log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task5b1-baseline.log`.

## Design and execution ledger

The owner supplied a detailed implementation specification. Work stays in the
reviewed feature checkout and the five authorized paths. This report records
the plan/design rather than adding extra repository planning files. Existing
accepted source, supervisors and historical evidence remain unchanged.

- [x] Inspect contracts, instructions, current reference/production harness and
  clean approved baseline; run existing 138-test regression.
- [x] Extract shared reference equity operations with algorithms and fixture
  identities preserved; add cancellation checkpoints without changing ranking.
- [x] RED/GREEN strict candidate/sample/source/authorization/selection and output
  protocol validation, including malformed/incomplete/duplicate synthetic data.
- [x] Prepare dedicated Windows Job Object/mutex/watchdog/IPC supervisor and
  separate guarded calibration/synthetic entries; test safety with synthetic work.
- [x] Ordinary gate, short synthetic release smoke, independent read-only review,
  evidence and final scope/status inspection.

Reference architecture: reuse the immutable PE2 reference evaluator; move Task
5A showdown/validation/unranking into reference_equity.rs. A checked showdown
variant checks cancellation/deadline before work, between player evaluations
and after the second evaluation. The largest operation without a cooperative
check is one seven-card oracle_best (21 five-card subsets); no subset logging
or clock calls are added. Hard watchdog remains independent of cooperation.

Dedicated reference parent/child and protocol never dispatch production entries.
Real identity is B, As Kh|Qc Qd, lex-spread-v1, exactly 256 approved ordinals.
Reference-specific environment, clean reviewed SHA, embedded source snapshots,
release/toolchain/Windows checks and named Job membership precede reference work.
An external source/attempt-bound one-use permit plus atomic durable consumption
is planned in addition to the reference authorization comparison. Neither a
fixed string nor an allowlisted pair alone can start the child. Task 5B1 will
never create a real permit or set a valid calibration authorization.

Synthetic process fixtures use a distinct ignored child and cannot reach the
calibration path. Both supervisor families share the single-run mutex name to
exclude overlap, with a reference-specific named Job and IPC/output prefix.
Reviewed Windows safety patterns may be copied into the new dedicated adapter;
the existing production supervisor is not edited or included as a module.

Implementation targets only: 115 s cooperative / 120 s hard, 512 MiB child
working set trigger, 1 MiB combined output, 250 ms monitor gap, one child and
256 boards; no parallelism/retry. Runtime values for synthetic fixtures are
shorter. These targets do not authorize Task 5B2 execution or a full oracle.

## Files and preservation

Created the four requested files: shared `tests/support/reference_equity.rs`,
adapter/entries/tests `tests/reference_supervised.rs`, dedicated Windows support
`tests/support/pe3_reference_supervisor.rs`, and this report. Modified only
`tests/equity_differential.rs` for shared imports/extraction and an explicit B
sample histogram regression assertion. No src, production supervisor, reference
evaluator, dependency, CI, ADR or historical report changes.

Task 5A's checked binomial coefficients, direct unranking, legal deck filtering,
sample ordinals, validation precedence and 17 golden boards are preserved. The
ordinary oracle_outcome delegates to a checkpoint-capable variant using a no-op
checkpoint, so ranking results/errors remain unchanged. The separate reference
adapter uses real stop checks at those boundaries. Immutable PE2 OracleRank,
oracle_five and oracle_best are still the sole reference ranking path; no
production evaluator is imported or called by either reference support module.
Production evaluate_best remains only in the separate differential comparison.

The required Task 5A differential suite still compares 256 boards each for A/B/C
(768 total), with their swaps and two suit maps, and preserves observed sampled
W/L/T A=6/3/247, B=114/142/0, C=113/143/0. The B counts are now asserted directly
as the previous reference-sample regression target. They are not certified full
equity counts. Ordinary new configuration tests select/unrank 256 B board
identities without evaluating a reference sample; checkpoint tests reuse only
the first existing manually reasoned golden board. These are not calibration.

## Fixed future configuration and guards

| Field | Sole prepared calibration identity |
| --- | --- |
| Candidate / pair | B / `As Kh|Qc Qd` |
| Card IDs | Hero 51,46 / Villain 40,41 (each Combo canonicalizes internally) |
| Selector | `lex-spread-v1` |
| Sample count | Exactly 256 |
| Ordinals | floor(i*(C(48,5)-1)/255), i=0..255 |
| Pinned endpoints/intermediates | 0,6714,13429; 1705588,1712303 |
| Reference sample target | W=114, L=142, T=0; sum=256 |

Both real entries are ignored and require their exact distinct test name,
`--ignored --exact` and only optional `--nocapture --test-threads=1`.
Repeated flags, broad ignored selection, extra names/options are rejected.
The parent is `pe3_reference_supervisor_calibration`; its sole real child is
`pe3_reference_calibration_child`. Neither was invoked in Task 5B1.

Reference authorization uses a distinct PE3_REF namespace. The parent requires
the specific reference comparison value, exact sample configuration including
all 256 supplied ordinals, a 40-hex reviewed SHA equal to Git HEAD, completely
clean checkout, Windows release mode, and exact compiler release/host lines for
Rust 1.100.1 MSVC. The runtime compiler check rejects 1.100.10 and nightly.
It validates embedded bytes for Cargo manifests/lock/toolchain, every production
module linked into the test binary, the reference adapter, both shared reference
modules and the new supervisor. Missing/stale snapshots stop execution.
This is source attribution and a runtime compiler probe, not independent
compiler/binary certification.

The child independently checks reference authorization, fixed mode/toolchain/
pair/selector/count/ordinals/limits, reviewed/source/attempt identities, source
snapshots, a consumed permit bound to this Job nonce and actual single-child
Job membership before READY. Git/compiler subprocess probes occur in the
parent, because the Job allows only one active child process. Parent clean
checkout evidence is not re-probed via a forbidden Git subprocess in the child.

Production PE3 environment is forbidden on the reference path. The spawning
adapter removes all inherited PE3 variables before supplying its own selected
mode; synthetic mode never gets a reference authorization or permit. Only the
calibration Mode variant can choose the real child, and it requires the validated
Context constructed by the real guarded parent. No process retry loop exists.

## One-use owner permit and future durable attempt storage

A fixed token/pair is insufficient. A future separately authorized run also
requires an external UTF-8 LF permit with an exact record, structurally:

```text
PE3_REF_PERMIT_V1
checkout=<normalized compiled checkout path>
source=<reviewed SHA>
attempt=<fresh 32-hex owner attempt identity>
pair=As_Kh|Qc_Qd
selector=lex-spread-v1
count=256
```

`PE3_REF_PERMIT` supplies its path; source, attempt, reviewed SHA, pair, selector,
count, ordinal CSV, toolchain and numeric limits are separately validated
PE3_REF configuration fields. The permit must be a regular durable file outside
checkout/temp. Its bytes are bounded to 8 KiB and must match the expected record
exactly, including checkout identity. The permit is a technical record of a
separate owner grant, not a way to manufacture permission from code/tests.

The fixed sibling store for this checkout is:
`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence`.
Task 5B2 must separately authorize and prepare this durable directory and the
external permit/capture workflow. The parent requires the store already exist,
canonicalizes it and rejects a location inside checkout/temp. Task 5B1 never
creates this store or writes a valid calibration permit.

Consumption filename is `<lowercase-source-SHA>-<lowercase-attempt>.consumed`,
independent of permit filename. Copying/renaming a permit or changing hex case
cannot create a new key. The permit's checkout binding prevents carrying it to
another compiled checkout. Immediately before the sole child spawn, write a
source/attempt/Job-nonce record with CreateNew, Windows write-through and
sync_all. An existing marker rejects reuse; a spawn or later failure leaves
permission consumed. The child requires the same consumed record before READY.
An unavailable store/write failure cannot launch calibration. Unit tests write
only a tiny `SYNTHETIC TEST ONLY` file in OS temp to test atomicity/reuse denial;
they never generate or consume a calibration permit.

This prevents operational replay within the approved checkout/attempt store;
it is not tamper-proof authorization against an owner/admin deleting durable
evidence or forging a new grant. Owner authorization and preservation of the
store remain mandatory. Actual terminal output/hashes and attempt outcome need
the separately approved Task 5B2 bounded durable evidence workflow. Nothing in
this harness starts that workflow or a subsequent run automatically.

## Process supervision and configurable ceilings

The new Windows module copies reviewed purpose-built Job ownership, RAII,
watchdog, capture, working-set and bounded Git metadata patterns into a separate
adapter. No production supervisor module is imported or changed. Reference Jobs
use `Local\\TheStudyPe3Ref-<nonce>`; both families take the existing shared
`Local\\TheStudyPe3EquitySupervisor` mutex, excluding overlapping supervised
production/reference experiments. Parent owns the Job/child; kill-on-close and
one-active-process Job limits remain mandatory. RAII kills/reaps on unwinding.

Nonce-bound READY/START/PING/CANCEL uses bounded IPC lines and heartbeat-loss
cancellation. READY requires exactly one complete PID/nonce line; only the
known exact libtest child-name prefix is allowed. Partial lines remain pending,
and suffixes, arbitrary embedded text, stale IDs/nonces or duplicate records
fail closed. The live monitor validates readiness before START and final sample
acceptance repeats that validation before removing the known handshake line
from mathematical records. Arbitrary READY records are not parser exceptions.
The independent watchdog arms just below the hard bound and can
terminate a child that ignores cancellation. Handle-based PeakWorkingSetSize
monitoring samples the actual child, output readers drain both pipes but retain
only their byte allowance, and every sample checks memory/output/monitor gap.
Post-exit acknowledgement is bounded to 250 ms, requires reaping and zero final
Job members. Completion cannot receive sample acceptance with any stop trigger,
forced exit, nonzero child code, incomplete record or cleanup failure.

| Prepared ceiling | Maximum |
| --- | ---: |
| Cooperative deadline | 115,000 ms |
| Independent hard stop | 120,000 ms |
| Child working-set stop trigger | 536,870,912 bytes |
| Combined output | 1,048,576 bytes |
| Maximum monitoring gap | 250 ms |
| Calibration children / selected boards | 1 / 256 |

Configuration may lower ceilings, never exceed them; requires positive memory/
cooperative/gap values, hard greater than cooperative and at least 1,000 ms,
and output greater than the reserved 64 KiB parent diagnostic allowance.
The minimum hard bound prevents watchdog arithmetic underflow and impractical
zero-grace configuration. Child retained output plus 64 KiB diagnostics must
fit the supplied output limit. Parent preview is capped at 2,048 characters.
These are reviewed enforcement targets, **not a Task 5B2 budget approval**.
Thresholds are sampled stop triggers, not instantaneous physical caps. Parent/
Cargo/compiler memory is outside measured child working set.

## Timing, progress and sample-only output

Future sample timer starts after validated configuration, parsed literal hole
Combos, READY/START and control creation, immediately before sample validation,
deck exclusion and direct board unranking. It includes those operations,
per-board nine-card validation, both reference evaluations, checked counters,
stop checkpoints, four bounded progress writes and final count checks.
It excludes process startup, source/permit/compiler preflight, hole Combo setup,
READY/START and final result formatting/output. It is not pure oracle_five time.
Supervised duration separately spans spawn through observed child exit.

Before each board, between player evaluations, after the second evaluation and
immediately before result publication, check cancellation/deadline. The maximum
non-cooperative operation is one immutable oracle_best: up to 128 mask tests,
21 allocated five-card evaluations and its local validation/selection. This is
a structural bound, not a measured maximum duration; no clocks/logging were
inserted inside five-card subsets. The watchdog handles unresponsiveness.

Progress must be exactly 64,128,192,256 in that order, before one complete record:

```text
PE3_REF_SAMPLE candidate=B pair=As_Kh|Qc_Qd selector=lex-spread-v1 count=256 W=<W> L=<L> T=<T> source=<SHA> attempt=<ID> kernel_ns=<ns>
```

Parser requires canonical nonnegative decimal counters/progress, checked
W+L+T=256, exact previous sample histogram, bound source/attempt/sample identity,
positive integral ns within hard/supervised duration, exactly one result and all
four progress records. Unknown, duplicated, incomplete, corrupted, differently
identified or production PE3_RESULT/PE3_VERIFIED records are rejected. Parent
emits `PE3_REF_ACCEPTED_SAMPLE`, never PE3_VERIFIED. Partial/cancelled/deadline
work emits no complete sample record. No full-matchup W/L/T is an expectation.

## RED/GREEN and synthetic process evidence

All behavioral RED runs compiled and failed at assertions against stubs or the
specific regression, not at unresolved compiler errors:

| Cycle | RED | GREEN |
| --- | --- | --- |
| Candidate/source/permit/selection/protocol/gap | 6 tests failed against stubs, exit 101 | 6 passed |
| Cooperative checkpoints | Err(Cancelled) vs expected injected deadline stop | stop at each of 3 boundaries and successful golden pass |
| Snapshot/one-use durable write | 2 failures against stubs | source mismatch/missing and CreateNew reuse checks pass |
| Process/sample report acceptance | expected complete synthetic report rejected by stub | complete accepted; all 14 bad report cases rejected |
| Tiny invalid hard bound | guard accepted 2 ms | guard rejects unsafe bound |
| Exact compiler lines | correct compiler rejected by stub | exact release/host accepted; near-version/nightly/other host denied |
| Copied permit replay | different adjacent filename markers | stable SHA/attempt key, case aliases and new-attempt separation pass |
| Noncanonical numeric protocol | +114 / 0114 / +64 accepted | all rejected |
| Exact READY framing | incomplete READY token accepted by substring logic | complete exact PID/nonce only; stale, embedded, suffixed and duplicate records rejected |

First synthetic smoke run failed one assertion after correctly forcing the
uncooperative child: the test expected hard-timeout, but the supervisor preserves
the earlier cooperative deadline trigger and separately reports forced=true.
Source inspection confirmed first-trigger retention; corrected only that test
expectation, preserving the original cause and forced-termination evidence.
The next complete ten-fixture run passed in 6.32 s, excluding 6.82 s release
build. This was a bounded safety rerun, not a calibration retry. Initial Clippy
constant-assert warning was fixed using the repository's conditional platform
check style; final -D warnings passes.

Four smoke selections were made during implementation: the initial failed
assertion run, then three complete passing suites as source/review corrections
were verified (6.32 s, 6.24 s and final 6.21 s). Each fixture launches once with
no automatic retry. These selections test synthetic safety only, not calibration
or performance repeatability. Real/calibration ignored entries were never
selected, including for missing-authorization tests: denial is exercised inside
the distinct synthetic entry and pure validators.

Final exact command, after source corrections:

```powershell
cargo test --release --locked --test reference_supervised pe3_reference_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

Final suite PASS, Cargo/tool exit 0, 6.21 s; release build 8.32 s is separate.
Retained final test log is `pe3-task5b1-smoke-reviewed.log`, 16,800 bytes,
including Cargo diagnostics. Child output figures below are separate.

| Fixture | Elapsed ms | Max gap ms | Peak child bytes | Raw / retained child bytes | Exit | Trigger / outcome |
| --- | ---: | ---: | ---: | --- | ---: | --- |
| success | 74 | 21 | 5,611,520 | 228 / 228 | 0 | success |
| missing authorization | 66 | 21 | 5,722,112 | 476 / 476 | 101 | denied before READY |
| stale START nonce | 65 | 21 | 5,804,032 | 515 / 515 | 101 | invalid handshake denied |
| cooperative cancellation | 188 | 22 | 5,292,032 | 144 / 144 | 20 | cancel |
| expired start deadline | 43 | 21 | 5,799,936 | 515 / 515 | 101 | deadline, invalid START denied |
| cooperative deadline | 105 | 21 | 5,312,512 | 135 / 135 | 21 | deadline |
| uncooperative child | 1,761 | 21 | 5,128,192 | 108 / 108 | 124 | deadline, watchdog forced |
| memory trigger | 1,775 | 22 | 9,318,400 | 108 / 108 | 124 | memory, watchdog forced |
| output trigger | 1,763 | 23 | 5,128,192 | 8,301 / 256 | 124 | log, watchdog forced |
| injected monitor gap | 346 | 281 | 5,292,032 | 144 / 144 | 20 | monitor-gap |

All ten: attempts=1, reaped=true and active_after_exit=0. Cooperative explicit
cancel acknowledgement was 20 ms; forced acknowledgements 5/22/7 ms for
uncooperative/memory/log. Memory fixture lowered its own test threshold after
READY to 6,135,808 bytes; its allocation exceeded that synthetic trigger.
Output fixture uses 256 retained bytes and drains/counts all 8,301 bytes. Gap
fixture deliberately injects a 260 ms pause, observes 281 ms and cancels; this
is successful violation detection, not a claim that its gap stayed below 250 ms.
The maximum non-injected gap was 23 ms. The expired fixture denies START before
work; actual cooperative-deadline exit is separately covered by deadline.
Post-run scan: zero reference/equity processes and zero PE3 variables.

Logs in `C:\Users\Lenovo\AppData\Local\Temp` use prefix `pe3-task5b1-`:
`guards-red.log`, `guards-green.log`, `checkpoint-red.log`, `ownership-red.log`,
`report-red.log`, `ceiling-floor-red.log`, `compiler-red.log`, `replay-red.log`,
`numeric-red.log`, `ready-red.log`, `ready-green.log`, `review-fixes-final.log`;
`smoke.log` preserves the first
failed assertion and `smoke-rerun.log` preserves the first complete successful
suite. No earlier accepted evidence was overwritten. These test logs are not
real reference calibration records or measured oracle throughput.

## Ordinary regression and independent review

Final ordinary gate log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task5b1-final-reviewed-gate.log`.

| Command | Actual outcome |
| --- | --- |
| `cargo test --locked --test evaluator_differential` | PASS: 5 passed, 1 ignored |
| `cargo test --locked --test equity_differential` (with --nocapture) | PASS: 9 passed, zero mismatches on 768 boards |
| `cargo test --locked --test reference_supervised` | PASS: 16 passed, 4 ignored |
| `cargo test --locked` | PASS: 154 passed, 0 failed, 11 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS |

All original 138 tests remain passing; 16 new ordinary tests pass. Eleven ignored entries comprise the
prior seven plus four reference entries. Only the exact synthetic supervisor
entry was manually selected for the separate smoke command; it dispatches only
the synthetic child, whose body has no evaluator/sample call. Ordinary existing
Task 5A evaluations remain permitted and are not a calibration. No ignored real
reference/production entry was selected.

Focused/full Task 5A histograms remain A=6/3/247, B=114/142/0, C=113/143/0.
The PE2 golden/corpus tests pass after extraction. Current debug census 9.51 s
and PE2 differential 1.96 s are regression durations, not calibration metrics.
PowerShell redirected native Cargo progress stderr may appear as
NativeCommandError records; actual final Cargo exit codes were 0.
Linux was reviewed for conditional compilation but not executed locally;
remote CI outcome for this uncommitted task is not claimed.

Separate read-only reviewer `reference_harness_review` reported **Critical 0,
Important 3, Minor 0**. It verified mathematical extraction, golden/ordinal
preservation, fixed identity, independence, cancellation, synthetic separation,
resource mechanisms and cleanup source; it found these issues:

1. Windows-only ordinal_text lacked a cfg guard and would warn under Linux
   Clippy -D warnings. Fixed with cfg(windows); current Windows gate passes,
   Linux conditional source was reviewed, but Linux execution is not claimed.
2. Adjacent permit-file consumption markers allowed replay through a copied
   filename. Fixed by the stable source/attempt key plus checkout-bound permit;
   copied-name regression RED then GREEN and CreateNew atomicity checks pass.
3. READY substring matching and a parser exemption admitted malformed readiness.
   Fixed with complete exact PID/nonce framing and known libtest prefix only,
   runtime/final validation and no arbitrary READY parser exception. Regression
   RED then GREEN, all 16 reference tests, final full gate and exact synthetic
   smoke pass afterward.

The reviewer confirmed the first two corrections in current source and identified
the third before its final review report. The author fixed and verified the
remaining finding by regression/full gate/smoke; no second independent review of
that last fix is claimed. No finding remains open or deferred under the author's
final verification. The reviewer ran no tests, processes, calculations or permits
and changed no file/variable/Git state. This is source/mathematical review, not
actual calibration evidence, independent compiler attestation or full-count
oracle verification. All executed verification above is author evidence.

Author also compared the moved board-algorithm block and all 17 golden fixtures
with baseline text, permitting only extraction visibility/format changes:
identical. Current Git changes are restricted to the five allowed paths;
immutable reference_evaluator, src, production supervisor and historical reports
are unchanged. Fixed real attempt store does not exist and was not created.

## Final state and remaining authorization

Task 5B2 requires a new reviewed clean checkpoint, explicit owner execution
permission for one B/256 calibration, accepted numeric ceilings, exact source/
sample/attempt configuration, authorized pre-created durable attempt store and
permit, and bounded external output/terminal ledger/hash capture. This task
creates no real grant/store or scheduler and cannot imply permission to run.
A successful future calibration would still not authorize 1,712,304 reference
boards or validate complete W/L/T counts.

Reference-sample runtime/peak memory/throughput remain unmeasured. Synthetic
memory/output/gap violations deliberately test stops, not real sample behavior.
The complete-count independent oracle and final PE3 acceptance remain open.
No Task 5B2, range budget change, caching, Monte Carlo, batching, parallel equity,
PE4, CFR, solver, PokerCoachApp work, commit, push, merge or deployment occurred.

Final HEAD remains `2dee70fc17d1df1b401445da1bd7bb34830867d0`, branch unchanged.
Nothing is staged. Working tree:

```text
 M tests/equity_differential.rs
?? docs/reviews/pe3-task5b1-harness-evidence.md
?? tests/reference_supervised.rs
?? tests/support/pe3_reference_supervisor.rs
?? tests/support/reference_equity.rs
```

Git whitespace/new-file checks pass; known global-ignore access and LF/CRLF
warnings are nonfatal. No Git configuration was changed. Recommendation:
Task 5B1 ready for owner review, retaining all future execution/acceptance gates.

**No reference calibration and no complete reference or production exact-equity calculation was executed.**

**No reference calibration and no complete reference or production exact-equity calculation was executed.**
