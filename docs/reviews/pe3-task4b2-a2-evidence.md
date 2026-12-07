# PE3 Task 4B2 — A2 reproducibility result

Date: 2026-12-04. Status: **SUCCESS**. A2, Candidate A,
Hero `Ac Ad`, Villain `Ah As`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved/observed HEAD: `1d7f85be2a4162a77dc541baf4c06a551d92e2c1`.

## Authorization and preflight

The owner granted exactly one new A2 invocation. Prior A1 and Task 2C permissions
are consumed; no B1, C1, range, batch, extra repeat or retry is authorized.
The fixed A environment string is only a technical guard, not reusable permission.

Read repository instructions, historical Task 2C/A1 evidence, Task 4A strategy,
Task 4B1 harness evidence and both supervisor files. Git branch/HEAD matched and
the working tree was completely clean. Diff from the A1 calculation source
`a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863` to this HEAD contains exactly one
added file: `docs/reviews/pe3-task4b2-a1-evidence.md`. Production and harness code,
card identities, golden, release configuration, range budget and guards are
unchanged. No source or repository file was created/edited before execution.

Actual execution was on ARTHUR-PC as `ARTHUR-PC\Lenovo`, Windows NT
10.0.26200.0, PowerShell 5.1.26100.9818. Native cwd:
`C:\Arthur\Repos\Poker\the-study-poker-engine`. Rust 1.100.1 MSVC,
`rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5; Cargo release profile.
Only the installed user Cargo bin was prepended to the command-local PATH.
Initial sandbox reads ran as CodexSandboxOffline; after filesystem permission
approval for durable external storage, all mandatory preflight checks were
repeated in the actual execution context above.

Command-scoped normalized Git metadata probes exited 0 with expected branch/SHA,
the exact documentation-only diff and empty porcelain status. No existing equity,
Cargo/rustc process, supervisor mutex or PE3 environment variable was found.
Release preparation (`cargo test --release --locked --test equity_supervised
--no-run`) succeeded in 0.12 s and clean status/no concurrent process were checked
again. Actual command preparation later reported 0.05 s, excluded from child
timing. The live parent passed clean/source-SHA/compiler and embedded snapshot
checks before child launch. This is harness validation, not independent toolchain
attestation. Candidate A remains the exact oriented allowlist entry and A golden.

## Observed environment context

Read-only context collection started at 2026-12-04T18:47:19.1127989Z, immediately
before the ledger/experiment; no settings were changed or warmup calculation run.

| Observation | Actual recorded value |
| --- | --- |
| CPU registry model, confirmed by Win32_Processor | 11th Gen Intel(R) Core(TM) i7-1165G7 @ 2.80GHz |
| Win32_Processor LoadPercentage | 24, one pre-run provider sample |
| `powercfg /getactivescheme` | Exit 0, Balanced |
| Active plan GUID | 381b4222-f694-41f0-9685-ff5bb260df2e |
| Visible process count | 425, one pre-run snapshot |
| Top five by accumulated process CPU seconds; PIDs shown | Peace (PID 42216), Code (PID 39964), explorer (PID 9928), Code (PID 21948), chrome (PID 48316) |

The external ledger retains the raw power-plan output, cumulative CPU seconds and
working sets for those five processes. Cumulative CPU seconds since process start
are not instantaneous load or proof those programs interfered during A2. The WMI
sample is context, not continuously measured experiment CPU utilization. Active
power plan is not the Windows power-mode slider, battery/AC state, thermal state
or sustained clock frequency; those were not independently observed. Historical
Task 2C and A1 did not collect comparable contemporaneous load/power data. No
environmental cause of timing differences can be assigned from these snapshots.

## Durable attempt record and preserved external output

Used a new external directory, separate from A1 and outside temporary OS storage:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence\A2-1d7f85be
```

Destination nonexistence, 53,960,544,256 free bytes and write permission were
verified before invocation. Existing destinations would stop without overwrite.
After preflight, wrote the bounded JSONL ledger using FileMode.CreateNew,
write-through and explicit Flush(true). No invocation occurred before that flush.

- 2026-12-04T18:47:22.0171060Z: ABOUT_TO_CONSUME, invoked=false, exact SHA,
  candidate/pair/command, one-attempt allowance, scope and environment recorded.
- 2026-12-04T18:47:28.1841314Z: terminal append invoked=true,
  permission_consumed=true, attempt_count=1, cargo_exit=0,
  output_truncated=false, authorization/pair/reviewed-SHA variables removed=true.

The terminal status is COMMAND_TERMINATED_REQUIRES_EVIDENCE_REVIEW; it does not
prejudge success. This report records the post-execution classification. A2 is
consumed regardless of outcome and cannot be retried. No scheduler was created.

| External file | UTF-8 bytes | SHA-256 |
| --- | ---: | --- |
| attempt-ledger.jsonl | 2,752 | `292BA4A9598384C0ABD85BF51B1ABBDDFCF51F6055958204DB82BEC9D75DE293` |
| supervised-output.txt | 1,492 | `FD9BDBAC4C5D686405844D5DE0E68E63B758A7EA1C978188271B216F2312D6FA` |

Output is complete combined Cargo stdout/stderr with normalized line endings;
neither capture nor retention was truncated. Each write had a 256 KiB cap, and
the unchanged child/supervisor combined output budget remains 1 MiB. External
files total 4,244 bytes; this report is also bounded, with combined retained
evidence below 1 MiB. No board archive or extra experiment log exists.

A1 files were only read. Their before/after SHA-256 values match:

```text
A1 attempt-ledger.jsonl:
A24216EC49044C5064655542145CDF2401D0A25EB6D53FCA561F7928A0CA4AD2
A1 supervised-output.txt:
E31D1F3EE98550A0AC070E628F5F2BB2D478BA2B349D3B4E31FA4C1D4ACD1F54
```

## Exactly one execution command and observed output

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-ACAD-AHAS'
$env:PE3_PAIR = 'Ac Ad|Ah As'
$env:PE3_REVIEWED_SHA = '1d7f85be2a4162a77dc541baf4c06a551d92e2c1'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_candidate -- --ignored --exact --nocapture --test-threads=1
    $experimentExit = $LASTEXITCODE
    Write-Output ('PE3_A2_CARGO_EXIT=' + $experimentExit)
    if ($experimentExit -ne 0) {
        throw 'PE3 A2 failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_REVIEWED_SHA -ErrorAction SilentlyContinue
}
```

The code block gives the core authorized invocation and cleanup; the actual
outer capture wrapper is described here. It captured this same command's combined output and immediately
saved its numeric exit, retained it externally after termination, printed the
exit, and appended consumption in finally. No child or legacy entry was directly
selected and no broad ignored-test selection was used.
The outer `PE3_A2_CARGO_EXIT=0` marker and cleanup confirmation were returned in
the execution-tool transcript after saving Cargo output; they are not inside
`supervised-output.txt`. That file contains Cargo/test output only. Numeric exit
0 is also retained in the terminal ledger; the file alone does not attest the
precise PowerShell capture wrapper or the outer marker.

Supervisor emitted:

```text
PE3_VERIFIED PE3_RESULT W=37210 L=37210 T=1637884 N=1712304 H2=1712304 V2=1712304 Hero=0.5 Villain=0.5 PE3_MEASUREMENT candidate=A pair=Ac_Ad|Ah_As source=1d7f85be2a4162a77dc541baf4c06a551d92e2c1 kernel_ns=5375362300
```

The complete captured output is the external file above. PE3_RUN report fields:
fixture full, attempts 1, reaped true, elapsed_ms 5431, max_sample_gap_ms 23,
retained_bytes 398, log_limit 1048576, exit_code Some(0), outcome success,
ready true, forced false, empty trigger, child_pid 49928, peak_working_set 5791744,
output_bytes 398, cancellation_to_exit_ms None, active_after_exit 0,
memory_limit 536870912, termination_to_exit_ms None.
READY was `49928:000000000000000018ee216a815a1658`.
Child test-harness duration was 5.38 s; parent test 5.67 s. Cargo exit and outer
execution tool exit were 0. Those rounded harness durations differ from the
kernel and supervised clocks below.

## Exact results and reproducibility

| Quantity | Actual A2 | A1 / historical agreement |
| --- | ---: | --- |
| W | 37,210 | Exact |
| L | 37,210 | Exact |
| T | 1,637,884 | Exact |
| N | 1,712,304 | Exact |
| H2 / V2 | 1,712,304 / 1,712,304 | Exact |
| Hero / Villain equity | 0.5 / 0.5 | Exact |

Independent integer verification of the observed record:

```text
W+L+T = 37,210+37,210+1,637,884 = 1,712,304 = C(48,5)
H2 = V2 = 2*37,210+1,637,884 = 1,712,304
H2+V2 = 3,424,608 = 2*N
W=L; both equities = 1,712,304/3,424,608 = 0.5
```

Generic exact checks and the unchanged A-specific suit-symmetry golden passed;
no expected count or tolerance was changed. Complete exact counts repeated across
A1/A2 with identical calculation/harness source. Historical Task 2C agrees too.
This demonstrates observed count repeatability, not an independent full-count
poker oracle or general proof over other pairs.

## Timings, throughput, resources and comparison

| Measurement | Historical Task 2C | A1 | A2 |
| --- | ---: | ---: | ---: |
| Kernel-call ns | Not instrumented | 10,476,974,000 | 5,375,362,300 |
| Kernel-call seconds | Not instrumented | 10.476974 | 5.3753623 |
| Supervised ms / seconds | 3,568 / 3.568 | 10,587 / 10.587 | 5,431 / 5.431 |
| Peak child working-set bytes | 5,718,016 | 5,259,264 | 5,791,744 |
| Raw / retained child bytes | 316 / 316 | 400 / 400 | 398 / 398 |
| Maximum sampling gap ms | 22 | 38 | 23 |

A2 peak is 5.5234375 MiB. Derived rates from N=1,712,304 and source-implied
two seven-card calls per board (3,424,608 calls), not instrumented call counters:

| Derived A2 rate | Per second |
| --- | ---: |
| Boards / kernel seconds | 318,546.715 |
| Seven-card calls / kernel seconds | 637,093.429 |
| Boards / supervised seconds | 315,283.373 |
| Seven-card calls / supervised seconds | 630,566.746 |

Kernel-call time includes validation, traversal, both evaluations, counters and
cooperative checks; it is not evaluator-only time. The supervised clock includes
startup, handshake and observed exit. The 55.6377 ms difference is a combined
residual, not isolated protocol overhead. No component profiling was performed.

| A2 comparison (later minus earlier; ratio later/earlier) | Difference | Ratio / percent change |
| --- | ---: | ---: |
| Kernel vs A1 | -5,101,611,700 ns (-5.1016117 s) | 0.513064 / -48.693561% |
| Supervised vs A1 | -5,156 ms | 0.512988 / -48.701237% |
| Supervised vs historical | +1,863 ms | 1.522141 / +52.214126% |
| Peak child memory vs A1 | +532,480 bytes | 1.101246 / +10.124611% |
| Monitor gap vs A1 | -15 ms | 23/38 = 0.605263 |

These are observed differences, not evidence of an implementation improvement
or regression: A1/A2 calculation/harness inputs are identical, and two timings do
not establish a distribution, warm/cold-cache effect, statistical significance,
worst case or environmental cause. A1 has no comparable load/power observation;
the A2 snapshots cannot explain its difference from A1 or the historical run.
No extra measurement, warmup or retry was used to investigate timing variability.

All requested resource thresholds remained unchanged and were met by recorded
observations: cooperative 115 s, hard 120 s, peak child 536,870,912 bytes, combined
output 1,048,576 bytes, maximum monitor gap 250 ms. READY true, child exit 0,
supervisor success, no forced termination/trigger/cancellation, reaped true and
zero active Job Object members. Each report/ledger says one attempt. Post-run
process scan found zero equity processes and no PE3 environment variables.
Thresholds are monitored stop triggers, not instantaneous physical caps; memory
is whole child working set, not heap/kernel-only or whole-machine memory.

## Post-run gate, review and final state

This report was created only after execution terminated. No source or prior
report was edited.

| Check | Actual result |
| --- | --- |
| `cargo test --locked` | PASS: 129 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-report whitespace | PASS |
| Ledger/output hashes, A1 preservation and integer conservation | PASS |
| Post-run process/environment inspection | Zero equity test processes, zero PE3 variables |

Ordinary tests did not select any ignored full/smoke/timing entry. The unchanged
evaluator census/differential groups passed in 7.97/1.63 s; these are regression
durations, not A2 metrics. Gate diagnostics are separately retained at
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task4b2-a2-cargo-gate.log`, outside
the experiment output accounting. No extra smoke, timing or equity run occurred.

Separate read-only reviewer `a2_reproducibility_review` found no Critical issue
and confirmed recorded SUCCESS, expected counts, conservation/symmetry, resource
observations, one consumed attempt, source-only-document change, hashes and
independently recomputed throughput/comparisons. Two documentation clarifications
(author severity: Minor) are resolved: process numbers are explicitly PIDs, and
the retained Cargo-output boundary excludes the outer exit/cleanup markers as
described above. No implementation or mathematical correction was needed; no
Critical/Important finding remains open. Actual cumulative CPU values remain in
the ledger and are not instantaneous load.

The reviewer inspected records and source without running tests or calculations.
This does not independently witness the invocation/preflight, attest exact wrapper
behavior or ledger chronology, prove poker counts with a separate evaluator, or
identify a timing cause. Author tool-transcript/process/preflight observations,
actual Cargo gate results and reviewer consistency checks are distinct evidence.
No finding is deferred.

Final HEAD remains the approved baseline and branch unchanged. Only this file is
untracked, with nothing staged or modified among tracked files:

```text
?? docs/reviews/pe3-task4b2-a2-evidence.md
```

External additions are exactly the separate A2 ledger and captured output; A1
external files and all historical reports remain unchanged. Git's global-ignore
access and line-ending warnings were nonfatal. Recommendation: accept this one
A2 count-reproducibility/timing observation after owner review. No additional
experiment is implied by that recommendation.

## Remaining gates

A2's one permission is consumed and cannot be reused. B1/C1, range execution,
any extra A repetition and aggregate execution remain unapproved. New experiments
require separately authorized identities, source checkpoints, resource envelopes
and attempt records. Timing variability remains unexplained; collecting more
evidence is a new approval decision, not an automatic continuation. Full
independent-pair oracle and final PE3 acceptance remain separate gates. No cache,
sampling, batch, parallelism, range budget increase, Task 5, PE4, PokerCoachApp,
commit, push, merge or deployment work occurred.
