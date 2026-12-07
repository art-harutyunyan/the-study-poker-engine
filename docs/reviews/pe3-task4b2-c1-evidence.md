# PE3 Task 4B2 — C1 measurement result

Date: 2026-12-04. Status: **SUCCESS**. Experiment C1, Candidate C.
Hero `7c 6c`; Villain `Ad Kh`; exact oriented pair `7c 6c|Ad Kh`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved and observed source: `941a91d06f6452c919f728fb587bb8b04e895194`.

## Authorization and preflight

The owner authorized exactly one new supervised Windows release invocation.
This permission is consumed: one invocation, zero retries. Earlier A1/A2/B1
permissions remain consumed. No reverse matchup, extra repeat, range, batch,
warmup, cache, optimization, sampling or parallel calculation was performed.

Read root AGENTS.md (the only repository AGENTS.md found), ADR-0004, the PE3
plan, Task 4A performance strategy, Task 4B1 harness evidence, A1/A2/B1 reports
and both supervisor files. The exact branch/HEAD matched, with completely empty
Git porcelain status including untracked files. Relative to B1's source
`1b9b0f5f055acbe3d4d749badaf840d560c19b95`, the only change is the addition of
`docs/reviews/pe3-task4b2-b1-evidence.md`. Production, test/supervisor source,
snapshots, candidate authorization comparisons, Job Object, watchdog, IPC,
cancellation, resource limits and range budget are unchanged.

Candidate C's literal pair is `7c 6c|Ad Kh`, IDs [20,16] / [49,46]: four distinct
cards. Candidate-specific authorization and exact test selection remain required.
Only Candidate A receives the suit-symmetry 50/50 golden. C receives the generic
exact counter/conversion checks; no C expected W/L/T was invented.

Initial read/preparation environment was CodexSandboxOffline. Explicit filesystem
permission approval allowed the external evidence writes and one execution under
the actual Windows user environment. All mandatory dynamic preflight checks were
repeated there. Actual ledger user output is `Lenovo`, machine ARTHUR-PC,
Windows NT 10.0.26200.0, PowerShell 5.1.26100.9818. Native cwd:
`C:\Arthur\Repos\Poker\the-study-poker-engine`.

Active toolchain: `1.100.1-x86_64-pc-windows-msvc`; rustc
`1.100.1 (20ddd0171 2026-11-25)`, compiler commit
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5.
Cargo `1.100.1 (3acc79c0c 2026-11-05)`. Only installed user Cargo bin was
prepended to process-local PATH. No toolchain, system settings or configuration
was changed.

Command-scoped Git reads used
`git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`.
Branch, HEAD, documentation-only diff and status reads exited 0. No PE3 variables,
equity/Cargo/rustc process or active `Local\TheStudyPe3EquitySupervisor` mutex
existed. Release preparation:

```powershell
cargo test --release --locked --test equity_supervised --no-run
```

passed in 0.13 s in the sandbox and 0.03 s in the execution environment, without
executing a test. HEAD, branch, clean status and concurrency/environment checks
were repeated afterward, and immediately before creating the ledger. Live parent
then passed reviewed-SHA, clean source, compiler and embedded BUILD_INPUTS byte
snapshot checks before child launch. This is harness source identity validation,
not independent compiler/executable attestation. Actual Cargo invocation reported
0.03 s preparation, outside the supervised clock.

## Read-only environment observations

Context collection began at `2026-12-04T19:47:12.6803088Z`.

| Observation | Actual context |
| --- | --- |
| CPU model | 11th Gen Intel(R) Core(TM) i7-1165G7 @ 2.80GHz |
| Win32_Processor LoadPercentage | 31, one pre-run provider sample |
| Active power plan | Balanced, powercfg exit 0 |
| Plan GUID | 381b4222-f694-41f0-9685-ff5bb260df2e |
| Visible processes | 422, one snapshot |
| Top five by cumulative CPU seconds; numbers are PIDs | Peace (42216), Code (39964), explorer (9928), Code (21948), chrome (48316) |

Ledger retains their cumulative CPU seconds and working-set bytes. Accumulated
CPU seconds are not instantaneous process utilization. The 31% provider sample
does not measure continuous experiment CPU load. Power plan does not establish
power-mode slider, battery/AC state, thermal behavior or actual clock frequency.
These snapshots cannot identify a performance cause. No workload, power setting,
process priority or system configuration was changed and no warmup was added.

## Durable attempt accounting and preserved evidence

New durable directory outside the checkout and OS temporary storage:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence\C1-941a91d06f6452c919f728fb587bb8b04e895194
```

Its nonexistence was checked before creation. Available storage was
53,944,041,472 bytes. Successful FileMode.CreateNew ledger creation verified
write access; WriteThrough and explicit Flush(true) made the pre-invocation
record durable before setting guards or invoking Cargo. No earlier evidence
was overwritten.

- `2026-12-04T19:47:14.9445193Z`: ABOUT_TO_CONSUME, invoked=false; C1/C/source,
  oriented pair/IDs, exact command, attempt allowance 1, retry allowance 0,
  scope, environment and six historical evidence hashes recorded and flushed.
- `2026-12-04T19:47:21.7910411Z`: terminal append invoked=true,
  permission_consumed=true, attempt_count=1, retry_count=0, cargo_exit=0,
  output_truncated=false, all three authorization/pair/SHA variables removed=true,
  output bytes and hash recorded and flushed.

The ledger terminal label is COMMAND_TERMINATED_REQUIRES_EVIDENCE_REVIEW;
this report provides the later evidence classification. It is not rewritten
to imply success was known before reviewing the result.

| External file | Bytes | SHA-256 |
| --- | ---: | --- |
| attempt-ledger.jsonl | 3,647 | `950F3F1EEFE7156ACE199ACE9601FD6C473E40AE419197C9E691D8F0C491DF56` |
| supervised-output.txt | 1,599 | `5926D8573C6E68E52D40A4CDA709CBFED995B4399472306096905DD80DFB9832` |

External evidence totals 5,246 bytes. Each durable write is capped at 256 KiB;
combined Cargo output retention uses a 131,072-character bounded StringBuilder
and a truncation flag, then the durable byte cap. Actual output is small ASCII
with normalized newlines, complete combined Cargo/supervisor stdout+stderr,
followed by outer exit and cleanup markers. No truncation or loss occurred.
The final durable-consumption marker is in the tool transcript/ledger, not an
extra saved-output line. Child/supervisor output limit remains 1 MiB. This report
plus external evidence is also checked below 1 MiB; no board archive exists.

Six prior A1/A2/B1 files were read and their expected hashes checked before
execution and checked again afterward. All remain identical. The C1 intent
ledger records their paths, lengths and hashes; historical repository reports
also remain unchanged.

## Sole invocation and actual output

Core command:

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-PE3-CANDIDATE-C'
$env:PE3_PAIR = '7c 6c|Ad Kh'
$env:PE3_REVIEWED_SHA = '941a91d06f6452c919f728fb587bb8b04e895194'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_candidate -- --ignored --exact --nocapture --test-threads=1
    $experimentExit = $LASTEXITCODE
    Write-Output ('PE3_C1_CARGO_EXIT=' + $experimentExit)
    if ($experimentExit -ne 0) {
        throw 'PE3 C1 failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_REVIEWED_SHA -ErrorAction SilentlyContinue
}
```

The actual outer PowerShell wrapper is
`C:\Users\Lenovo\AppData\Local\Temp\pe3-c1-once.ps1`. It ran preflight,
prepared release, created/flushed the ledger, invoked this exact Cargo command
once with `2>&1` into bounded capture, immediately saved LASTEXITCODE, and in
finally removed all three variables, durably saved output and appended terminal
consumption. It then checked historical hashes and post-run processes/environment
and rejected a nonzero exit or truncation without retry. The code block describes
the core invocation; actual capture/ledger operations surround it as stated.
The wrapper is temporary execution machinery; durable evidence is the two
external files above. No child entry was directly selected, and no legacy or
broad ignored test selection occurred. Outer tool and Cargo exit were both 0.

Supervisor emitted:

```text
PE3_VERIFIED PE3_RESULT W=720259 L=985515 T=6530 N=1712304 H2=1447048 V2=1977560 Hero=0.4225441276782627 Villain=0.5774558723217372 PE3_MEASUREMENT candidate=C pair=7c_6c|Ad_Kh source=941a91d06f6452c919f728fb587bb8b04e895194 kernel_ns=6194730300
```

The complete combined output is retained in supervised-output.txt. The child
stream contains exactly one PE3_RESULT and one PE3_MEASUREMENT; parent preview
and PE3_VERIFIED repeat those records for reporting, not additional child runs.
One successful PE3_VERIFIED line appears.

Actual PE3_RUN report: fixture full, attempts 1, reaped true, elapsed_ms 6259,
max_sample_gap_ms 26, retained_bytes 427, log_limit 1048576,
exit_code Some(0), outcome success, ready true, forced false, trigger empty,
child_pid 48184, peak_working_set 5799936, output_bytes 427,
cancellation_to_exit_ms None, active_after_exit 0, memory_limit 536870912,
termination_to_exit_ms None.
READY: `48184:000000000000000018ee24af050eb4d0`.
Child test harness duration 6.21 s; parent test 6.42 s. Those rounded durations
are separate from the kernel/supervised clocks. Captured outer markers are
`PE3_C1_CARGO_EXIT=0` and `PE3_C1_AUTHORIZATION_CLEANED`.

## Mathematical verification and classification

| Quantity | Observed |
| --- | ---: |
| W / L / T | 720,259 / 985,515 / 6,530 |
| N | 1,712,304 |
| H2 / V2 | 1,447,048 / 1,977,560 |
| Hero equity | 0.4225441276782627 |
| Villain equity | 0.5774558723217372 |

Independent arithmetic over the observed record:

```text
W+L+T = 720259+985515+6530 = 1712304 = C(48,5)
H2 = 2*720259+6530 = 1447048
V2 = 2*985515+6530 = 1977560
H2+V2 = 3424608 = 2*N
Hero = 1447048/3424608 = 0.4225441276782627
Villain = 1977560/3424608 = 0.5774558723217372
```

Both conversions are finite and in [0,1], match the exact numerator/denominator
conversion, and their floating sum is 1 under the unchanged absolute
`4*f64::EPSILON` tolerance. Exact integer conservation is primary evidence.
Source, candidate and orientation match; child exit and cleanup passed.
**This is internally consistent engine output, not independently oracle-verified
poker equity.** Candidate A's 50/50 golden was not applied. No independent
full-matchup C counts are claimed from arithmetic or source review.

## Timing, throughput, resources and historical comparisons

| Measurement | Historical Task 2C (A) | A1 | A2 | B1 | C1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Kernel-call ns | Not instrumented | 10,476,974,000 | 5,375,362,300 | 6,807,972,400 | 6,194,730,300 |
| Kernel seconds | Not instrumented | 10.476974 | 5.3753623 | 6.8079724 | 6.1947303 |
| Supervised ms | 3,568 | 10,587 | 5,431 | 6,869 | 6,259 |
| Peak child working-set bytes | 5,718,016 | 5,259,264 | 5,791,744 | 5,828,608 | 5,799,936 |
| Raw / retained child bytes | 316 / 316 | 400 / 400 | 398 / 398 | 427 / 427 | 427 / 427 |
| Maximum monitor gap ms | 22 | 38 | 23 | 22 | 26 |

C1 supervised duration is 6.259 s; peak working set is 5.53125 MiB.
Rates derive from N and source-implied two seven-card calls per board,
3,424,608 total calls; these are not instrumented evaluator call counters.

| Derived C1 rate | Per second |
| --- | ---: |
| Boards / kernel second | 276,413.002 |
| Seven-card calls / kernel second | 552,826.004 |
| Boards / supervised second | 273,574.692 |
| Seven-card calls / supervised second | 547,149.385 |

Kernel-call duration includes validation, board traversal, both evaluations,
counters and cooperative checks; it is not evaluator-only timing. Supervised
time includes startup, handshake and observed exit. The 64.2697 ms residual
is not an isolated measurement of protocol overhead.

| C1 minus earlier observation | Difference | C1 / earlier; percent change |
| --- | ---: | ---: |
| Kernel vs A1 | -4,282,243,700 ns | 0.591270943; -40.872906% |
| Kernel vs A2 | +819,368,000 ns | 1.152430284; +15.243028% |
| Kernel vs B1 | -613,242,100 ns | 0.909922946; -9.007705% |
| Supervised vs historical | +2,691 ms | 1.754204036; +75.420404% |
| Supervised vs A1 | -4,328 ms | 0.591196751; -40.880325% |
| Supervised vs A2 | +828 ms | 1.152458111; +15.245811% |
| Supervised vs B1 | -610 ms | 0.911195225; -8.880478% |

These are descriptive differences between observations with different hands
and uncontrolled system load. Different evaluation paths are possible, but
these data do not establish hand structure, scheduling, thermal/power state or
any other cause. No implementation improvement/regression, statistical
significance, general throughput distribution or worst-case guarantee follows.
No extra repeat or warmup was run to investigate variability.

Unchanged observed stop limits: cooperative 115 s, hard 120 s, child working set
536,870,912 bytes, combined output 1,048,576 bytes, monitoring gap 250 ms.
All observed metrics were within those thresholds. READY true, exit 0,
supervisor success, no trigger/forced termination/cancellation, reaped true,
zero final active Job Object members. Post-run scan found zero equity processes
and zero PE3 environment variables. Thresholds are sampled stop triggers rather
than instantaneous physical caps. Working set is whole child memory, not heap,
kernel-only memory, parent/Cargo memory or whole-machine memory.

## Post-execution verification and independent review

This report was created after the command terminated.

| Check | Actual result |
| --- | --- |
| `cargo test --locked` | PASS: 129 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-file whitespace inspection | PASS; no whitespace errors |
| Ledger count, consumed attempt, output hash/size and outer markers | PASS |
| Six historical hashes and sizes, integer conservation | PASS |
| Post-run process/environment scan | Zero equity processes and zero PE3 variables |

Ordinary tests selected no ignored full, smoke or timing entry. Census and
differential groups completed in 7.91 s and 1.97 s; those are regression
durations, not C1 measurements. Full ordinary test output is separately retained
at `C:\Users\Lenovo\AppData\Local\Temp\pe3-task4b2-c1-cargo-gate.log`, outside
experiment output accounting. PowerShell represented Cargo's standard progress
stderr as NativeCommandError records in that log; actual Cargo exit was 0 and
all test groups passed. No extra calculation or smoke run occurred.

Separate read-only reviewer `c1_measurement_review` returned PASS, Critical 0,
Important 0, Minor 0. It inspected actual external ledger/output, the execution
wrapper, source traversal/guards, prior reports and historical files. It
independently checked hashes/sizes, one recorded consumed invocation without
retry logic, decoded child preview (427 bytes, one result and one measurement),
one verified parent line, source/pair/IDs, C(48,5), integer conservation,
conversions, all throughput/comparison arithmetic, memory/gap limits and recorded
exit/cleanup. The ordinary test log supports 129 passed and seven ignored;
other gate exits are author-executed evidence. No finding remains open/deferred.

The reviewer changed no file and ran no test or calculation. Retrospective
source/evidence consistency review does not independently witness runtime,
preflight, orphan scans, exact chronology or absence of unrecorded external
invocations, attest the compiler, or establish independent poker counts. Those
execution observations remain author evidence plus recorded harness checks.
It does not supply independent full-count oracle verification or a new grant.

## Final state and remaining gates

Final HEAD remains `941a91d06f6452c919f728fb587bb8b04e895194` on the approved
branch. The only repository change is this new untracked report:

```text
?? docs/reviews/pe3-task4b2-c1-evidence.md
```

No files are staged or modified among tracked files. External additions are the
separate C1 ledger/output above. Git global-ignore permission warnings and the
new report's LF/CRLF warning were nonfatal; no Git configuration was altered.
Recommendation: accept this single executed, internally consistent measurement
for owner review, retaining the independent oracle gate.

C1's one permission is consumed. No additional complete matchup, swap, repeat,
range workload or next phase is authorized. Independent full-count oracle
verification, separately approved swap/reference work, final PE3 correctness
acceptance and performance decisions remain separate owner gates. No caching
decision is established by these observations. No source/supervisor/resource
budget/prior report/PokerCoachApp change, commit, push, merge or deploy occurred.
