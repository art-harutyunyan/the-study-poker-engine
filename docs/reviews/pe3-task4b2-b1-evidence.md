# PE3 Task 4B2 — B1 measurement result

Date: 2026-12-04. Status: **SUCCESS**. Experiment B1, Candidate B.
Hero `As Kh`; Villain `Qc Qd`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved/observed source: `1b9b0f5f055acbe3d4d749badaf840d560c19b95`.

## Authorization, preflight and environment

The owner granted exactly one new B1 supervised invocation. All previous
permissions are consumed. No retry, reversed matchup, A3, C1, range, batch or
additional full calculation is authorized. The B-specific environment comparison
is a technical guard; it grants no permission beyond this single invocation.

Read applicable instructions, ADR-0004, the PE3 plan, Task 4A/4B1 strategy and
harness evidence, A1/A2 reports and both supervisor files. Branch/HEAD matched;
the Git working tree was completely clean, including untracked files. The diff
from A2's `1d7f85be2a4162a77dc541baf4c06a551d92e2c1` source contains only the
added A2 evidence report. Production, harness, limits, Cargo and range policy
remain unchanged. No source or repository file was edited before execution.

Actual execution: ARTHUR-PC, `ARTHUR-PC\Lenovo`, Windows NT 10.0.26200.0,
PowerShell 5.1.26100.9818, native cwd
`C:\Arthur\Repos\Poker\the-study-poker-engine`. Active Rust 1.100.1
x86_64-pc-windows-msvc, rustc `1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5,
release profile. Installed user Cargo bin was prepended to this shell's PATH.
Initial sandbox reads used CodexSandboxOffline; after filesystem permission
approval for durable external evidence, all mandatory preflight checks were
repeated in the actual execution context above.

Normalized command-scoped Git probes (`-c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`)
exited 0 with expected branch/SHA and empty porcelain status. No equity/Cargo/
rustc process, supervisor mutex or PE3 environment variable existed. Candidate B
maps exactly to `As Kh|Qc Qd`, Card IDs [51,46] / [40,41], four distinct cards.
Its B-specific guard and generic verifier were inspected; the A-only symmetry
golden remains intact but does not apply to B.

Prepared release executable using `cargo test --release --locked --test
equity_supervised --no-run`: success, 0.12 s, no tests executed. Rechecked exact
HEAD, clean status and absent concurrent calculation afterward. Actual command
preparation reported 0.02 s; both preparation times are outside monitored child
runtime. The live supervisor passed reviewed-SHA/compiler and embedded source
snapshot checks before child launch. This is harness source attribution, not
independent toolchain attestation.

Read-only context collection began 2026-12-04T19:03:05.7847778Z:

| Observation | Actual recorded context |
| --- | --- |
| CPU registry/CIM model | 11th Gen Intel(R) Core(TM) i7-1165G7 @ 2.80GHz |
| Win32_Processor LoadPercentage | 44, one pre-run sample |
| Active power plan | Balanced; powercfg exit 0 |
| Plan GUID | 381b4222-f694-41f0-9685-ff5bb260df2e |
| Visible process count | 425, one snapshot |
| Top five by cumulative CPU seconds; PIDs shown | Peace (PID 42216), Code (PID 39964), explorer (PID 9928), Code (PID 21948), chrome (PID 48316) |

The ledger retains actual cumulative CPU seconds and working sets. Those values
are not instantaneous process load. The provider's pre-run 44% sample is not
continuous B1 CPU telemetry. Active plan does not establish battery/AC state,
power-mode slider, thermal throttling or actual clocks. No settings, workloads
or warmup calculations were changed/added. These snapshots cannot identify the
cause of a timing difference.

## Durable one-attempt accounting and output retention

Unique deterministic external directory, outside the checkout and temporary OS
storage, checked absent before creation:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence\B1-1b9b0f5f055acbe3d4d749badaf840d560c19b95
```

Verified write permission and 53,949,612,032 free bytes before invocation.
FileMode.CreateNew prevents overwrites. The ledger was durably written with
write-through and explicit Flush(true) before setting guards and invoking Cargo:

- 2026-12-04T19:03:08.6152407Z: ABOUT_TO_CONSUME, invoked=false, B1/source/
  candidate/pair/card IDs/command/environment and one-attempt allowance recorded.
- 2026-12-04T19:03:16.1420515Z: terminal record invoked=true,
  permission_consumed=true, attempt_count=1, cargo_exit=0, output_truncated=false,
  authorization/pair/reviewed-SHA removed=true.

The terminal status remains COMMAND_TERMINATED_REQUIRES_EVIDENCE_REVIEW; this
report supplies classification after checking the result, not a claim of success
before execution. Exactly one permission is consumed regardless of outcome.

| B1 external file | UTF-8 bytes | SHA-256 |
| --- | ---: | --- |
| attempt-ledger.jsonl | 3,213 | `C0BE4F7574C52209F2C7D67DF0F39C6D5F209BB0207D1E6409E7840FC21C16E6` |
| supervised-output.txt | 1,599 | `87C0FD608E92BCAF172C2F471B626F192756F9B8DB72A6648F61C483243DC352` |

External files total 4,812 bytes. Captured output is complete combined Cargo/
supervisor stdout/stderr with normalized line endings, followed by the outer
`PE3_B1_CARGO_EXIT=0` and authorization-cleanup marker. The final durable-consumption
confirmation is in the tool transcript and terminal ledger, not an extra line in
the saved output. No truncation occurred. Per-write cap is 256 KiB; reviewed
child/supervisor combined output cap stays 1 MiB. This report plus the external
files also remains below 1 MiB, with no board archive or extra run.

A1/A2 external files were only read. Their four before/after hashes match the
copies recorded in B1's ledger. Prior repository reports are unchanged.

## Sole invocation and complete observed result

Core authorized command and cleanup:

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-PE3-CANDIDATE-B'
$env:PE3_PAIR = 'As Kh|Qc Qd'
$env:PE3_REVIEWED_SHA = '1b9b0f5f055acbe3d4d749badaf840d560c19b95'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_candidate -- --ignored --exact --nocapture --test-threads=1
    $experimentExit = $LASTEXITCODE
    Write-Output ('PE3_B1_CARGO_EXIT=' + $experimentExit)
    if ($experimentExit -ne 0) {
        throw 'PE3 B1 failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_REVIEWED_SHA -ErrorAction SilentlyContinue
}
```

The outer shell retained this same command's bounded output, immediately saved
its exit status, and in finally cleared variables, flushed output and appended
consumption. It never selected the child directly, the legacy full entry, another
candidate or broad ignored tests. Cargo and outer execution-tool exit were 0.

Supervisor emitted:

```text
PE3_VERIFIED PE3_RESULT W=730541 L=975909 T=5854 N=1712304 H2=1466936 V2=1957672 Hero=0.42835150767620706 Villain=0.571648492323793 PE3_MEASUREMENT candidate=B pair=As_Kh|Qc_Qd source=1b9b0f5f055acbe3d4d749badaf840d560c19b95 kernel_ns=6807972400
```

The captured child output contained exactly one complete PE3_RESULT and one
PE3_MEASUREMENT. Parent preview/verified summaries repeat them for reporting;
they are not duplicate child results. The full combined capture is retained in
the external output file above. READY:
`16768:000000000000000018ee2246e1d92384`.

## Observed mathematics — internal consistency, not an oracle

| Quantity | Observed B1 |
| --- | ---: |
| Hero wins W | 730,541 |
| Hero losses L | 975,909 |
| Ties T | 5,854 |
| Complete legal boards N | 1,712,304 |
| H2 / V2 | 1,466,936 / 1,957,672 |
| Doubled denominator | 3,424,608 |
| Hero equity | 0.42835150767620706 |
| Villain equity | 0.571648492323793 |

Independent arithmetic on the actual counts:

```text
730,541 + 975,909 + 5,854 = 1,712,304 = C(48,5)
2*730,541 + 5,854 = 1,466,936 = H2
2*975,909 + 5,854 = 1,957,672 = V2
1,466,936 + 1,957,672 = 3,424,608 = 2*N
Hero = 1,466,936 / 3,424,608
Villain = 1,957,672 / 3,424,608
```

Round-tripped finite [0,1] floats match those divisions, sum to 1 in the observed
f64 computation and meet the unchanged `4*f64::EPSILON` exact conversion bound.
Candidate/pair/source, generic counts, timing, child status and cleanup passed the
reviewed verifier. No A-specific W=L/0.5 golden was applied to B. No expected B
counts were invented or adjusted: these are the first observed B1 counts to be
preserved for later separately authorized independent oracle verification.
Conservation and source review do not independently prove poker-equity accuracy.

## Timing and resource observations

| Observation | Actual B1 |
| --- | ---: |
| Kernel-call duration | 6,807,972,400 ns = 6,807.9724 ms = 6.8079724 s |
| Supervised elapsed | 6,869 ms = 6.869 s |
| Peak child working set | 5,828,608 bytes = 5.55859375 MiB |
| Raw / retained child output | 427 / 427 bytes |
| Maximum sampling gap, rounded upward | 22 ms |
| Child PID / READY | 16768 / true |
| Child exit / supervisor outcome | 0 / success |
| Reaped / active Job Object members | true / 0 |
| Forced termination / stop trigger | false / none |
| Cancellation/termination acknowledgement | Not applicable: neither occurred |
| Attempts / retries | 1 / 0 |

PE3_RUN recorded fixture full, attempts 1, the observations above, memory_limit
536870912, log_limit 1048576, cancellation_to_exit_ms None and
termination_to_exit_ms None. Child test-harness duration was 6.82 s; parent test
7.03 s. Those rounded durations differ from the two explicit clocks.

Derived rates use N=1,712,304 and 2N=3,424,608 source-implied seven-card calls:

| Derived B1 throughput | Per second |
| --- | ---: |
| Boards / kernel seconds | 251,514.533 |
| Seven-card calls / kernel seconds | 503,029.066 |
| Boards / supervised seconds | 249,279.953 |
| Seven-card calls / supervised seconds | 498,559.907 |

These are divisions, not instrumented call counts or pure evaluator throughput.
Kernel time includes validation, traversal, evaluations, counters and cooperative
checks. Supervised time includes process startup, handshake and observed exit.
The 61.0276 ms difference is a combined residual, not isolated protocol overhead.

No control or budget changed: cooperative 115 s, hard 120 s, peak working-set
trigger 536,870,912 bytes, output 1,048,576 bytes including the 64 KiB parent
reserve, maximum gap 250 ms, one process/matchup, no retry or parallelism.
Recorded values are within those limits. No resource/monitor/IPC violation,
force or cancellation occurred; child was reaped and job accounting reached zero.
These are sampled stop triggers, not instantaneous physical caps; child memory
includes its runtime/threads, not only kernel state or whole-machine memory.

## Descriptive comparison only

| Run / pair | Kernel seconds | Supervised ms | Peak child bytes / maximum gap ms |
| --- | ---: | ---: | --- |
| Historical Task 2C / A | Not separately measured | 3,568 | 5,718,016 / 22 |
| A1 / A | 10.476974 | 10,587 | 5,259,264 / 38 |
| A2 / A | 5.3753623 | 5,431 | 5,791,744 / 23 |
| B1 / B | 6.8079724 | 6,869 | 5,828,608 / 22 |

| B1 minus earlier observation | Difference | B1/earlier ratio; percent change |
| --- | ---: | ---: |
| Kernel vs A1 | -3,669,001,600 ns | 0.649803; -35.019669% |
| Kernel vs A2 | +1,432,610,100 ns | 1.266514; +26.651415% |
| Supervised vs historical | +3,301 ms | 1.925168; +92.516816% |
| Supervised vs A1 | -3,718 ms | 0.648815; -35.118542% |
| Supervised vs A2 | +1,438 ms | 1.264776; +26.477628% |

All complete pairs have the same theoretical board/call counts, but B uses
different cards and may exercise different evaluation branches. Machine load,
power/thermal state, scheduling and cache state are uncontrolled. A2's pre-run
WMI load was 24 versus B1's 44; neither is continuous runtime utilization, and
A1/historical context is incomplete. Do not infer that hand classes, kernel or
machine caused these differences. This is one B observation with no repeat,
general throughput estimate, statistical significance or worst-case guarantee.

## Post-run gate and independent review

This report was created only after the command terminated. Post-run scan found
zero equity processes and zero PE3 variables. A1/A2 external hashes match their
pre-run values.

| Check | Actual result |
| --- | --- |
| `cargo test --locked` | PASS: 129 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-report whitespace | PASS |
| Attempt/output/hash/preserved A1/A2/integer checks | PASS |
| Captured outer exit and cleanup markers | Present |

Ordinary tests selected no ignored full, supervisor, smoke or performance entry.
The unchanged evaluator census/differential groups passed in 9.34/2.14 s; these
are regression durations, not B1 metrics. Gate diagnostics are separately retained
at `C:\Users\Lenovo\AppData\Local\Temp\pe3-task4b2-b1-cargo-gate.log`, outside
experiment output accounting. No additional complete matchup or smoke run occurred.

Separate read-only reviewer `b1_measurement_review` reported Critical 0,
Important 0, Minor 0. The reviewer inspected the actual ledger and output files,
verified both byte lengths and SHA-256 values, source/branch/documentation-only
diff and candidate-specific verifier references, and independently recomputed
board count, integer shares, equities, throughput, comparison arithmetic and
resource comparisons. The retained record supports SUCCESS and one consumed
recorded attempt. No finding remains open or deferred.

The reviewer ran no tests/calculations and changed no file or authorization.
It did not witness preflight/runtime or independently prove ledger chronology,
exact wrapper behavior or absence of an unrecorded external invocation. Those
are author execution observations plus the retained records/harness checks;
ordinary gate outcomes above are author-executed evidence. Consistency review is
not a full independent poker-equity oracle and supplies no new execution grant.

Final HEAD remains `1b9b0f5f055acbe3d4d749badaf840d560c19b95`, branch unchanged.
Only this new report changes in the repository:

```text
?? docs/reviews/pe3-task4b2-b1-evidence.md
```

No file is staged and no tracked file was modified. External additions are exactly
the separate B1 ledger and output above; earlier evidence is preserved. Git
global-ignore access and LF/CRLF warnings were nonfatal. The current tree is
deliberately unclean for further execution until separately reviewed.
Recommendation: accept this B1 measurement's executed, internally consistent
result within its authorized scope, retaining independent oracle verification
as an outstanding correctness gate.

## Disposition and remaining gates

B1 completed with internally consistent exact counts and recorded resource
compliance. Its one authorization is consumed. No further full calculation,
reverse B, A3, C1, range request, cache, optimization, batch or parallel work is
authorized by this success. Independent B-count verification needs a separately
approved reference/oracle method and resource envelope; its outcome is not
supplied by this run or source review. Further experiments and final PE3 gates
remain owner decisions. No source/limit/policy/prior-evidence/PokerCoachApp change,
commit, push, merge or deployment occurred.
