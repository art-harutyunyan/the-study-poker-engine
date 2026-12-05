# PE3 Task 5E3 — Reversed-B execution result

**Classification: SUCCESS.** One authorized production BR calculation completed
all 1,712,304 boards. Its actual exact counts match the predicted player swap of
historical B1 and the independently completed original-B reference calculation.
No retry, second matchup, reference, calibration, range or smoke run occurred.

Client date: 2026-12-06 (Asia/Yerevan). Recorded execution timestamps below are
the actual UTC values retained in the ledger, not substituted client timestamps.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Reviewed and observed source: `8e4d04a8cf2a6dcb92828abc442460ae3806804f`.
Attempt: `eb99b68298b28766705513b83bebb91b`.
Candidate BR: Hero `Qc Qd`, Villain `As Kh`; pair `Qc Qd|As Kh`;
Card IDs `[40,41,51,46]`.

## Authorization, source review and preflight

The owner's Task 5E3 request supplied one conditional invocation allowance for
BR, with zero retries. It did not authorize any other workload. This allowance
is **consumed**. Previous authorizations were not reused. No source changes were
made to repair or bypass a gate. This task creates only this tracked report;
prior reports, production/reference/supervisor source, Cargo files and CI remain
unchanged. No commit, push, merge, deployment, PokerCoachApp or PE4 work occurred.

Before execution-environment preparation, separate read-only reviewer
`pe3_br_execution_preflight` inspected applicable `AGENTS.md`, the
[PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[acceptance audit](pe3-final-acceptance.md),
[5E1 evidence](pe3-task5e1-ready-hardening.md),
[5E2 preparation](pe3-task5e2-reversed-b-preparation.md),
[candidate harness](../../tests/equity_supervised.rs),
[production supervisor](../../tests/support/pe3_supervisor.rs),
[equity kernel](../../src/equity.rs),
[B1 production evidence](pe3-task4b2-b1-evidence.md) and
[5C2 full reference](pe3-task5c2-full-oracle-result.md).

Source-review findings: **Critical 0, Important 0, Minor 0; PASSES**. The reviewer
confirmed the exact committed HEAD/branch and empty tracked/untracked status;
BR orientation/IDs and distinct authorization; unchanged production implementation
since B1; exact parent/child selection; clean-source and embedded executable-input
checks; strict READY and post-exit validation; nonce-bound IPC, Job membership,
single-child ownership, watchdog, cancellation, reaping/zero-members, resource
limits and no retry. The supervisor's unchanged Git blob is
`e96193e8f9b3b2837072684ced44c736ecd0665e`.
This reviewer performed no preparation, tests, authorization changes or calculation.

Initial checks used the sandbox; mandatory runtime gates were repeated in the
actual approved execution context `ARTHUR-PC\Lenovo`. Filesystem sandbox approval
was required to write evidence to the authorized external sibling store. It
did not change repository permissions, Git configuration or execution limits.
Command-local Git safe-directory handling was retained; initial sandbox
global-ignore access warnings were nonfatal.

| Preflight gate | Actual observation |
|---|---|
| Native compiled checkout | `C:\Arthur\Repos\Poker\the-study-poker-engine`; this exact manifest-directory literal was found in the compiled executable |
| Git | Expected origin, branch and exact HEAD; completely clean including untracked files immediately before invocation |
| Toolchain | `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo 1.100.1, host `x86_64-pc-windows-msvc`, LLVM 23.1.5 |
| Compiler commit | `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf` |
| Existing execution state | No PE3 variables, competing equity/reference processes or concurrent Cargo/rustc builds |
| Shared mutex | `Local\TheStudyPe3EquitySupervisor` available on zero-wait probe and released; the reviewed supervisor acquires it for the whole execution and rejects competitors |
| External storage | Existing sibling store on C:, 54,824,935,424 bytes available at initial preparation; actual-context space rechecked before evidence creation |
| Release preparation | `cargo test --release --locked --test equity_supervised --no-run`, exit 0; optimized compilation 6.86 s; no tests run |

The PATH was refreshed using the user Cargo bin directory. Exact executable:
`target\release\build\study-poker-engine\20506d358f85103e\out\equity_supervised-20506d358f85103e.exe`.
Its SHA-256 before and after execution:
`7d8842a5e54cc989978c34b7199478d1bacf71e789d032cdd7ef15f314b85776`.
The ledger records SHA-256 snapshots of all 11 compiled build inputs. These were
rechecked immediately before invocation; the supervisor additionally validates
its embedded byte snapshots against the actual compiled checkout before launch.
These controls provide reviewed source attribution, not an independent compiler
trust proof. The mutex probe alone does not reserve the mutex across processes;
the actual supervisor's acquisition is the fail-closed execution gate.

## Durable one-attempt accounting and execution

One fresh 16-byte identity was generated using .NET
`RandomNumberGenerator.Create()` and encoded as 32 lowercase hex characters.
The evidence root was derived from the verified compiled checkout's parent:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence
```

New unique directory:

```text
BR-8e4d04a8cf2a6dcb92828abc442460ae3806804f-eb99b68298b28766705513b83bebb91b
```

The bounded wrapper was inspected read-only by the preflight reviewer before
launch, with **Critical 0, Important 0, Minor 0**. It uses one Cargo process
start, no retry path, two bounded stream readers, combined byte accounting,
numeric Cargo exit preservation and disk `Flush(true)`. No execution output is
constructed from the prediction. The intent ledger includes scope, exact command,
source/binary/input identities, numeric controls, review and environment gates,
prediction labelled as such, and an inventory of 16 existing production/reference
evidence files with lengths/hashes.

All new files use create-new semantics. Intent and consumption records were
durably flushed before invoking Cargo. Both a source-and-attempt-bound marker
and a stable Task5E3/source marker prevent accidental reuse of this wrapper's
accounting. **These are external procedural consumption records. The production
executable does not implement the reference harness's internal one-use permit.**
No claim of such an internally enforced permit is made.

Ledger chronology:

| Phase | Actual UTC timestamp | Meaning |
|---|---|---|
| INTENT | `2026-12-05T22:50:27.6109709Z` | Durable reviewed scope, inputs, limits, comparison and historical inventory |
| ABOUT_TO_INVOKE | `2026-12-05T22:50:27.9990150Z` | Both create-new consumption records flushed; allowance consumed conservatively before one launch |
| TERMINAL | `2026-12-05T22:50:34.6929275Z` | Invoked=true, numeric Cargo exit 0, no wrapper breach, environment cleared, no remaining processes |

Only these parent authorization variables were set, inside try/finally:

```powershell
$env:PE3_PAIR = 'Qc Qd|As Kh'
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-PE3-CANDIDATE-B-REVERSE'
$env:PE3_REVIEWED_SHA = '8e4d04a8cf2a6dcb92828abc442460ae3806804f'
```

Exactly one invocation:

```text
cargo test --release --locked --test equity_supervised pe3_supervisor_candidate -- --ignored --exact --nocapture --test-threads=1
```

The parent alone selected `pe3_exact_candidate`; the child was never invoked
directly. The wrapper clears all three execution variables in finally and
durably appends its terminal record. Terminal accounting reports one invocation,
zero retries, no remaining processes. Its native-process classification says
`PROCESS COMPLETED; independent actual-result validation pending`; it is preserved
unchanged. The SUCCESS classification in this report follows subsequent actual
result validation and historical comparison, rather than rewriting the terminal
record or treating exit 0 alone as mathematical verification.

Wrapper capture is capped at 983,040 combined bytes, leaving 64 KiB for metadata
within a 1 MiB evidence allowance. Actual total new external storage is only
22,394 bytes. Its separate 130,000 ms outer Cargo failure guard includes Cargo
overhead; it does not enlarge the child's unchanged 120,000 ms hard watchdog.
Neither wrapper fallback termination nor output truncation occurred.

## Exact captured output

The following is the complete 1,552-byte combined stdout/stderr capture, rather
than a reconstructed result. Escaped newlines inside `output_preview` are the
reviewed supervisor's debug representation of the actual captured child stream.

```text
    Finished `release` profile [optimized] target(s) in 0.02s
     Running tests\equity_supervised.rs (target\release\build\study-poker-engine/20506d358f85103e\out\equity_supervised-20506d358f85103e.exe)

running 1 test
test pe3_supervisor_candidate ... PE3_RUN source=8e4d04a8cf2a6dcb92828abc442460ae3806804f pair=Qc Qd|As Kh build=release toolchain=1.100.1 Report { fixture: "full", attempts: 1, reaped: true, elapsed_ms: 6217, max_sample_gap_ms: 69, retained_bytes: 428, log_limit: 1048576, exit_code: Some(0), outcome: "success", ready: true, output_preview: "\nrunning 1 test\ntest pe3_exact_candidate ... PE3_READY=10860:000000000000000018ee7d4313655b28\nPE3_MEASUREMENT candidate=BR pair=Qc_Qd|As_Kh source=8e4d04a8cf2a6dcb92828abc442460ae3806804f kernel_ns=6139407600\nPE3_RESULT W=975909 L=730541 T=5854 N=1712304 H2=1957672 V2=1466936 Hero=0.571648492323793 Villain=0.42835150767620706\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 6.16s\n\n", forced: false, trigger: "", child_pid: 10860, peak_working_set: 5816320, output_bytes: 428, cancellation_to_exit_ms: None, active_after_exit: 0, memory_limit: 536870912, termination_to_exit_ms: None }
PE3_VERIFIED PE3_RESULT W=975909 L=730541 T=5854 N=1712304 H2=1957672 V2=1466936 Hero=0.571648492323793 Villain=0.42835150767620706 PE3_MEASUREMENT candidate=BR pair=Qc_Qd|As_Kh source=8e4d04a8cf2a6dcb92828abc442460ae3806804f kernel_ns=6139407600
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 48 filtered out; finished in 6.42s

```

## Actual mathematics, then historical comparison

First, the reviewed supervisor validated completed production counters, conversion,
candidate/source/timing metadata, readiness, limits and cleanup and emitted
`PE3_VERIFIED`. After execution, a separate read-only validation parsed the actual
verified record and checked full count, W/L/T conservation, doubled numerators,
bounds and floating conversions. Only after those passed were the integers
compared with the historical B swap prediction.

| Quantity | Actual production BR |
|---|---:|
| W | 975,909 |
| L | 730,541 |
| T | 5,854 |
| N | 1,712,304 |
| H2 | 1,957,672 |
| V2 | 1,466,936 |
| H2+V2=2N | 3,424,608 |
| Exact Hero equity | 1,957,672 / 3,424,608 |
| Exact Villain equity | 1,466,936 / 3,424,608 |
| Hero f64 | 0.571648492323793 |
| Villain f64 | 0.42835150767620706 |

All four checked identities hold exactly:

```text
975909 + 730541 + 5854 = 1712304
2*975909 + 5854 = 1957672
2*730541 + 5854 = 1466936
1957672 + 1466936 = 3424608
```

Both f64 values match their rational-derived conversions, are finite in [0,1],
and sum to one within unchanged absolute `4*f64::EPSILON`. Exact integers remain
the primary evidence, not displayed decimal rounding.

Historical B1 (`1b9b0f5f055acbe3d4d749badaf840d560c19b95`) and authored independent
full original-B reference (`759cb6850b6fa20ac5fe195feca5b3236f7417f5`) both gave
W=730,541, L=975,909, T=5,854, N=1,712,304, H2=1,466,936, V2=1,957,672.
Actual BR exchanges W/L and H2/V2 with unchanged T/N, exactly as predicted.
The four excluded cards and board domain are unchanged. **This is now an actual
completed reversed asymmetric production matchup**, distinct from the prior
per-board swap tests, repeatability runs or mathematical derivation.

No new independent BR oracle was executed. Original B's authored full-reference
result plus the mathematical swap law is the independent historical comparison;
it is not an external third-party poker oracle. This one completed reverse does
not validate all 1,624,350 ordered compatible pairs or imply any range execution.

## Protocol, resources and cleanup

| Observation | Actual value |
|---|---|
| Numeric Cargo / child exit | 0 / 0 |
| Selected parent / child | `pe3_supervisor_candidate` / `pe3_exact_candidate` |
| READY | Exactly one complete selected-entry record in child capture |
| Child PID / nonce | `10860` / `000000000000000018ee7d4313655b28` |
| Attempts / retries | 1 / 0 |
| Kernel time | **6,139,407,600 ns = 6.1394076 s** |
| Kernel throughput | About 278,903.78 boards/s |
| Supervised elapsed | **6,217 ms**, about 275,422.87 boards/s |
| Rounded child / outer test duration | 6.16 s / 6.42 s; neither substitutes for kernel timing |
| Peak child working set | **5,816,320 bytes = 5.546875 MiB** |
| Maximum monitoring gap | **69 ms** |
| Raw / retained child output | **428 / 428 bytes** |
| Raw / retained outer combined output | **1,552 / 1,552 bytes** |
| Stop trigger / forced termination | Empty / false |
| Reaped / final active Job members | true / 0 |
| Wrapper timeout/overflow/read error | false / false / null |
| Finally environment state / remaining processes | Execution variables cleared / none |

The exact child READY PID/nonce/selected libtest prefix was independently parsed
from the retained preview, which contains the complete small child stream.
It is followed by one measurement and one result. The supervisor enforced the
strict live START gate and final readiness validation. START itself is not
separately logged: acceptance of the child handshake and completed execution
are supported by the reviewed nonce-bound bridge and actual successful child
protocol, not an invented START transcript.

All measured values meet 115,000 ms cooperative and 120,000 ms hard deadlines,
536,870,912-byte memory stop trigger, 1,048,576-byte combined output budget with
64 KiB parent reserve, 250 ms monitoring-gap threshold and one active calculation
child. No cancellation, deadline, memory, output or monitoring breach was reported.
Final active Job count was zero and independent process inspection found none
remaining. Memory/gap caps remain sampled stop triggers, not instantaneous physical
ceilings. The library's own controls remain cooperative; the reviewed Windows
supervisor provides the separate hard watchdog and process/resource supervision.

Compilation/preparation is outside child timing and disk accounting. The report's
supervised elapsed measures launch to observed exit, not subsequent output joins;
reader completion/reaping/zero-members are separately verified. Cargo target
artifacts are not claimed to fit the evidence cap.

Descriptive B1 comparison only: original B1 kernel was 6.8079724 s, supervised
6,869 ms, peak 5,828,608 bytes and max gap 22 ms. BR kernel was 0.6685648 s
(about 9.82%) shorter, supervised duration 652 ms shorter, peak 12,288 bytes
lower and max gap 47 ms larger. Workload orientation, source/harness revisions,
background load, scheduling and power/thermal state are not controlled. These
single observations do not establish a speed improvement, causal explanation,
stable benchmark or application latency SLO. No repeat benchmark was run.

## External artifact manifest

The first three files are inside the unique attempt directory above. Both
consumed markers are directly under the external evidence root. None is in the
Git checkout or OS temporary storage. Every hash below was recomputed from the
retained file bytes. The intent's 16 historical evidence lengths/hashes were also
recomputed after execution and all remain unchanged.

| File | Bytes | SHA-256 |
|---|---:|---|
| `attempt-ledger.jsonl` | 7,736 | `c5c8b466b48c2a15307f14567ec335371eccfb0e0f47eacc3cbbbb58851b842f` |
| `execution-wrapper.ps1` | 12,830 | `bf57167898bba300e336e27e6d95dd2807d2115b990266c83c9cc7c2cdfbaf18` |
| `supervised-output.txt` | 1,552 | `654f57766ccf99d1755a021deb707f4fbc45d6bd3a0a48bc1049a4df499a7b8b` |
| `Task5E3-BR-8e4d04a8cf2a6dcb92828abc442460ae3806804f.consumed` | 138 | `5cfdedb00f75f0810db93f2412f4af8b6579d5cec6ddafd7ad3bf5fcb453d044` |
| `8e4d04a8cf2a6dcb92828abc442460ae3806804f-eb99b68298b28766705513b83bebb91b.consumed` | 138 | `5cfdedb00f75f0810db93f2412f4af8b6579d5cec6ddafd7ad3bf5fcb453d044` |

Total new external files: **5**, total **22,394 bytes**. Source/input and binary
hashes are retained in the ledger, together with the wrapper's actual execution
user, source/attempt binding, consumed allowance and native numeric exit. A local
hash manifest establishes byte identity, not independent timestamp authenticity,
off-machine backup or poker correctness by itself.

## Post-execution checks and independent evidence review

| Check | Actual result |
|---|---|
| `cargo test --locked` | PASS: 186 passed, 16 ignored, 0 failed; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check`, new-report whitespace, relative links, final status | PASS: report separately checked as an untracked file; only the requested report is untracked, with no staged/modified tracked files |

No ignored entry was selected after the one BR command. Local ordinary gate log:
`target/pe3-task5e3-ordinary.log`; release preparation log:
`target/pe3-task5e3-build.log`. These ignored build logs are separate from durable
execution evidence. No new remote CI run was triggered or claimed for this
uncommitted documentation artifact.

Separate evidence reviewer `pe3_br_result_evidence_review` independently checked
raw output, numeric Cargo exit, actual protocol/counts, source snapshots/binary,
both consumed records, historical inventory, exact swap and resource/cleanup
evidence. Final findings: **Critical 0, Important 0, Minor 0; PASSES**. The
reviewer also inspected this report, ordinary/build logs, all five artifact
lengths/hashes, all 11 source snapshots and 16 unchanged historical files, source/
binary identity, remaining-process state, actual raw transcript, timing deltas,
procedural-accounting limitation and remaining acceptance gaps. All relative
links resolve and no finding remains outstanding. The reviewer performed no
tests, equity calculations, edits, environment changes or Git mutations and did
not reuse the allowance.

## Final state and remaining acceptance gates

Only repository artifact created:
`docs/reviews/pe3-task5e3-reversed-b-result.md`. Final verified status:

```text
?? docs/reviews/pe3-task5e3-reversed-b-result.md
```

No source modifications or staged changes. HEAD remains the reviewed source.
This successful run supplies the previously missing actual full asymmetric swap
evidence. It does not amend the earlier acceptance audit or decide acceptance
on the owner's behalf. Successful public real-range integration, remaining
performance/component/latency/cache dispositions and long-term evidence recovery
remain as recorded in that audit. No new cache or execution budget is adopted.
The owner retains final PE3 and PR decisions; no automatic PE4 work follows.
**One BR invocation, one child attempt, zero retries; allowance consumed.**
