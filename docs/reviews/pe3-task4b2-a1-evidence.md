# PE3 Task 4B2 — A1 measurement result

Date: 2026-12-04. Status: **SUCCESS**. Experiment A1, Candidate A,
Hero `Ac Ad`, Villain `Ah As`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved and observed source: `a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863`.

## Authorization, preflight and durable accounting

The owner authorized exactly one new A1 supervised command, independent of all
earlier consumed permissions. No retry, A2, B1, C1 or aggregate plan is approved.
The fixed A authorization string is a technical comparison, not reusable owner
permission. Exactly one command invocation and one calculation child occurred.

Read applicable instructions, the historical successful Task 2C report, Task 4A
strategy, Task 4B1 evidence and both harness files. Verified the exact branch,
approved HEAD and completely clean tree, including untracked files. Rechecked
Git metadata in the actual execution context with command-scoped
`safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`: branch/HEAD/status
all exited 0, expected HEAD and empty status. No trust/configuration change.

Execution environment: ARTHUR-PC, identity `ARTHUR-PC\Lenovo`, Windows NT
10.0.26200.0, PowerShell, native cwd
`C:\Arthur\Repos\Poker\the-study-poker-engine`. Active Rust
`1.100.1-x86_64-pc-windows-msvc`, rustc `1.100.1 (20ddd0171 2026-11-25)`,
LLVM 23.1.5. Installed user Cargo bin was prepended to the command-local PATH.
Initial sandbox reads used CodexSandboxOffline; filesystem permission approval
for the required durable external location allowed the actual execution context
above. All preflight checks were repeated there before invocation.

No PE3 variables, equity/Cargo/rustc process or existing supervisor mutex were
present. Candidate A's exact pair and literal card mapping were inspected.
Reviewed limits and Job Object/nonce IPC/watchdog/output/monitor/cleanup safeguards
were unchanged. Release preparation using `cargo test --release --locked --test
equity_supervised --no-run` succeeded in 4.17 s; clean status was rechecked after
preparation. Cargo execution preparation later reported 0.05 s. Both are excluded
from monitored child timing. The live supervisor passed its embedded source
snapshot, exact reviewed SHA and compiler checks before launching the child.
This is the harness source identity check, not independent toolchain attestation.

Durable external evidence directory, outside the working checkout and temporary
OS storage:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence\A1-a9ad0a6f
```

Created the directory only after all preflight/build checks passed and verified
54,199,762,944 free bytes. Existing evidence-directory detection would abort
instead of overwriting/reusing an A1 record. The UTF-8 JSONL ledger was flushed
with write-through before command invocation:

```text
attempt-ledger.jsonl
2026-12-04T18:17:37.5326663Z: A1, source SHA above, exact pair and intended
command, limit 1, scope one A1 only, status ABOUT_TO_CONSUME, invoked=false.
2026-12-04T18:17:49.5351570Z: invoked=true, permission_consumed=true,
attempt_count=1, cargo_exit=0, output_truncated=false,
status COMMAND_TERMINATED_REQUIRES_EVIDENCE_REVIEW, authorization_removed=true.
```

The initial state is an intent/consumption boundary, not a completed run. The
terminal append records consumption regardless of outcome; no second invocation
is allowed. It deliberately retains a review-required status; this report supplies
the reviewed result classification after execution. No unattended controller or
next-attempt scheduler was created.

## Exact command and complete captured output

The one invocation used only the approved candidate supervisor:

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-ACAD-AHAS'
$env:PE3_PAIR = 'Ac Ad|Ah As'
$env:PE3_REVIEWED_SHA = 'a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_candidate -- --ignored --exact --nocapture --test-threads=1
    $experimentExit = $LASTEXITCODE
    Write-Output ('PE3_A1_CARGO_EXIT=' + $experimentExit)
    if ($experimentExit -ne 0) {
        throw 'PE3 A1 failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_REVIEWED_SHA -ErrorAction SilentlyContinue
}
```

The outer shell captured combined Cargo stdout/stderr without changing the
supervisor arguments, saved it after termination, printed the Cargo exit and
appended ledger consumption in finally. Per-file retention cap was 256 KiB;
the unchanged child/supervisor output cap remains 1 MiB. No truncation occurred.
External `supervised-output.txt` contains the complete captured Cargo output
(1,497 UTF-8 bytes, normalized line endings), SHA-256:
`E31D1F3EE98550A0AC070E628F5F2BB2D478BA2B349D3B4E31FA4C1D4ACD1F54`.
The ledger is 1,318 bytes. These retained files total 2,815 bytes; this report is
also bounded and the combined evidence remains well below 1 MiB. No board archive.

Authenticated complete record emitted by the supervisor:

```text
PE3_VERIFIED PE3_RESULT W=37210 L=37210 T=1637884 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5 PE3_MEASUREMENT candidate=A pair=Ac_Ad|Ah_As source=a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863 kernel_ns=10476974000
```

The PE3_RUN report recorded fixture full, attempts 1, reaped true,
elapsed_ms 10587, max_sample_gap_ms 38, retained_bytes 400, log_limit 1048576,
exit_code Some(0), outcome success, ready true, forced false, empty trigger,
child_pid 20284, peak_working_set 5259264, output_bytes 400,
cancellation_to_exit_ms None, active_after_exit 0, memory_limit 536870912,
termination_to_exit_ms None. READY was
`20284:000000000000000018ee1fcb2d452cc4`.
Child test-harness duration was 10.50 s, parent test 10.87 s. Cargo exit and outer
execution-tool exit were both 0; authorization cleanup and consumption recording
completed. These harness durations are distinct from the precise kernel metric.

## Mathematics and historical comparison

| Quantity | Actual |
| --- | ---: |
| Hero wins W | 37,210 |
| Hero losses L | 37,210 |
| Ties T | 1,637,884 |
| Completed boards N | 1,712,304 |
| H2 / V2 / denominator | 1,712,304 / 1,712,304 / 3,424,608 |
| Hero / Villain equity | 0.5 / 0.5 |

Independently checking the observed integers:

```text
37,210 + 37,210 + 1,637,884 = 1,712,304 = C(48,5)
2*37,210 + 1,637,884 = 1,712,304 (both H2 and V2)
1,712,304 + 1,712,304 = 3,424,608 = 2*N
W=L; Hero=Villain=1,712,304/3,424,608=0.5
```

Exact W/L/T/N match the historical authenticated Task 2C result. The A-specific
suit-symmetry golden and all generic integer/conversion checks passed. No expected
tie count was altered or inferred from symmetry. This is observed repeat agreement
across reviewed source checkpoints, not a separate full-count oracle or an A2 run.

## Measured timing/resources and derived throughput

| Measurement | Actual |
| --- | ---: |
| Kernel-call duration | 10,476,974,000 ns |
| Same duration in ms / seconds | 10,476.974 ms / 10.476974 s |
| Independent supervised elapsed | 10,587 ms / 10.587 s |
| Peak child working set | 5,259,264 bytes = 5.015625 MiB |
| Raw combined child output / retained bytes | 400 / 400 |
| Maximum monitor sampling gap (rounded upward) | 38 ms |
| Child exit / supervisor outcome | 0 / success |
| READY / reaped / final active job members | true / true / 0 |
| Forced termination / stop trigger | false / none |
| Attempt count / retries | 1 / 0 |

Derived using N=1,712,304 and source-implied seven-card calls 2N=3,424,608:

| Derived rate | Per second |
| --- | ---: |
| Board visits / kernel seconds | 163,434.977 |
| Seven-card calls / kernel seconds | 326,869.953 |
| Board visits / supervised seconds | 161,736.469 |
| Seven-card calls / supervised seconds | 323,472.939 |

These are arithmetic rates from one complete measurement, not instrumented call
counters. Kernel time includes validation, board generation, both evaluations,
counters and cooperative checks. It is not evaluator-only time. Supervised time
includes startup, protocol and observed exit. Their 110.026 ms difference is a
combined residual, not a component-level protocol measurement.

Supervised time is 7,019 ms above historical 3,568 ms, about 2.967 times that
observation (+196.721%). Counts agree, but this does not establish a performance
regression or its cause: machine load, scheduling, power/thermal state, timing
noise, execution context and harness instrumentation differ or are uncontrolled.
No CPU profiling or contemporaneous load/power measurement was collected.
One pair/run establishes neither general throughput nor a worst-case guarantee.
No retry was performed to obtain a more favorable timing.

All measured stop metrics are below unchanged limits: cooperative 115 s, hard
120 s, peak working set 536,870,912 bytes, combined output 1,048,576 bytes and
maximum gap 250 ms. No monitor/resource/IPC error, cancellation or termination
occurred. Memory is process working set, not algorithm-only/heap-only/whole-machine
memory. Sampling thresholds are stop triggers rather than instantaneous physical
caps. Parent/Cargo memory and component costs were not measured.

## Post-execution verification and independent review

This new report was created only after the supervisor terminated. Earlier reports
and all source remain unchanged.

| Check | Actual result |
| --- | --- |
| `cargo test --locked` | PASS: 129 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` plus new-report whitespace check | PASS |
| Ledger, output/hash and independent integer check | PASS, one consumed attempt |
| Post-run process/environment inspection | Zero equity test processes and zero PE3 variables |

Ordinary tests did not select any ignored supervisor, child or timing entry.
The unchanged census/differential regression groups passed in 8.43/1.70 s; these
are not A1 measurements. Ordinary gate diagnostics remain separately at
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task4b2-a1-cargo-gate.log`, outside
the experiment output accounting. No extra smoke or performance test ran.

Separate read-only reviewer `a1_measurement_evidence_review` reported Critical 0,
Important 0, Minor 0. The reviewer inspected the retained supervisor output and
ledger, source guard constants, historical result and this report; independently
recomputed integer conservation, all four rates, memory conversion and historical
comparison; verified output hash and external file sizes. SUCCESS and the stated
resource comparisons are supported by those records. No finding remains open.

The reviewer did not witness runtime or independently authenticate ledger
chronology, actual preflight/environment, process scan or full poker counts;
those remain author observations plus harness checks. The reviewer ran no tests
or equity commands. Ordinary gate results above are author-executed evidence.
Neither source review nor historical agreement supplies a full independent oracle.

Final source SHA and branch remain unchanged. The only repository change is:

```text
?? docs/reviews/pe3-task4b2-a1-evidence.md
```

No files are staged; no tracked source or earlier report was modified. External
new files are exactly the ledger and bounded output described above. Git's
global-ignore permission and line-ending warnings are nonfatal; no configuration
or security control was changed. Recommendation: accept this single A1 measurement
after owner review, within the one-attempt scope.

## Disposition and remaining gates

A1 supplies one complete, supervised, source-attributed, measured exact-pair
result with matching historical counts. No incomplete or ambiguous result is
present in the retained output. The authorization is consumed and cannot be
reused. No A2, B1, C1, range-equity calculation or four-attempt plan is authorized
by this success. Any further experiment needs owner approval, a reviewed clean
checkpoint, its own durable attempt record and fresh single-attempt permission.
Independent full-pair oracle validation and later final PE3 gates remain separate.
No source/supervisor/limit change, cache, range-budget expansion, batching,
parallelism, Task 5, PE4, PokerCoachApp work, commit, push, merge or deploy occurred.
