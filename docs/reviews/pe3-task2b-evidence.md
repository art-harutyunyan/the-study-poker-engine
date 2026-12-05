# PE3 Task 2B — supervision evidence and execution ledger

Date: 2026-12-04. Repository: art-harutyunyan/the-study-poker-engine.
Branch: feature/pe3-heads-up-equity.
Baseline: `2b15b07c869363ef1732503401d6f3e971043df8`, clean.
Rust: `1.100.1-x86_64-pc-windows-msvc`.

## Plan and constraints

The supplied Task 2B specification and existing PE3 plan authorize the harness
and bounded safety tests only. No full matchup may run. Keep production APIs,
mathematics, existing tests, dependencies and accepted ADRs unchanged.

- [x] Write failing guard/IPC tests; implement ignored Rust child and pipe bridge.
- [x] Write failing bounded supervision assertions; implement Windows supervisor.
- [x] Execute bounded success, cancellation, timeout, memory/log and guard tests.
- [x] Verify Cargo gates, independent source review and final scope.

Architecture: a Windows-only Rust integration-test supervisor launches its
release-built integration-test executable directly. A Windows Job Object
restricts it to one process and kills it on last-handle closure. Redirected stdin
carries a nonce-bound START/PING/CANCEL protocol; the child explicitly updates
its own AtomicBool. Bounded stdout/stderr readers count raw bytes and cap retained
output. A separate Rust watchdog thread terminates the job at the hard deadline
even if the sampling loop stalls.
No temporary signal/log files, recurring jobs, production CLI or service.

Ruling: use the requested feature checkout and this evidence file as plan/ledger;
the owner supplied the design and ordered safety checks. No new worktree, ADR
edit or commit. Incorrect scope interpretation requires owner correction.

Ruling: Windows PowerShell exists, but running the preferred `.ps1` failed with
"running scripts is disabled on this system" before the stub could execute.
This was an environment blocker, not a meaningful RED test. No execution-policy
change, bypass, signing workaround or dependency installation was attempted.
Use the explicitly permitted alternative layout, following the existing Rust
integration-test convention: `tests/equity_supervised.rs`, its narrowly scoped
`tests/support/pe3_supervisor.rs`, and this report. The draft script was removed.
Cost: supervisor support is Windows-native Rust only; no PowerShell supervisor
support is claimed. The working Windows APIs were already probed successfully.

Preflight: correct origin/branch and clean tree; all 71 baseline correctness
tests passed, one existing timing test ignored. Library group 2.26 s, evaluator
census 8.28 s, differential 2.09 s. Existing CI runs Windows/Ubuntu with Rust
1.100.1. No production equity contract change is required.

Before implementation, Windows PowerShell 5.1 probes verified Process.Start,
redirected stdin/stdout/stderr, Refresh/WorkingSet64/PeakWorkingSet64, Kill and
WaitForExit. A separate Job Object probe verified assignment, single-process
policy and kill-on-close against a lightweight sleeping process; it was reaped.
No dependency installation or security-policy change was needed.

## Exact changed files and platform boundary

Three new files only: `tests/equity_supervised.rs`,
`tests/support/pe3_supervisor.rs` and `docs/reviews/pe3-task2b-evidence.md`.
No production library, existing test, dependency, Cargo metadata, CI or ADR change.
The native supervisor module is compiled only under `cfg(windows)`. Shared guard
and pipe tests use std on both platforms. Explicit supervisor entries fail closed
on other platforms. Linux compilation/CI and Linux supervision were not executed
here; the existing Windows/Ubuntu CI configuration remains intact.

## Execution and resource protocol

Cargo prepares the release executable; no Cargo wrapper is inside the monitored
job. The supervisor launches `current_exe` with exactly one selected ignored
child test, `--ignored --exact --nocapture --test-threads=1`, redirected standard
streams and CREATE_NO_WINDOW. Job assignment occurs before any START permission.
An OS mutex excludes another supervisor in the same Windows session. The job
allows one active process, blocks descendant processes, and is kill-on-close.
Handle-based process measurement avoids PID lookup/reuse mistakes. OS job
accounting verifies one assigned process, then zero active members after reaping.

The full child and its parent supervisor are both ignored and independently
require exact test-name selection, positive authorization, expected oriented
`Ac Ad|Ah As`, release mode and Windows. A broad `--ignored` invocation cannot
satisfy exact selection even if authorization remains in the environment.
Full child configuration also requires the exact approved limits, toolchain,
valid source SHA and a fresh 32-hex-character run nonce. Before READY it queries
its actual membership in that nonce's named job and verifies the job flags and
single-process limit. Hand-edited environment variables without an active job
and handshake cannot silently run the calculation. These are development safety
guards, not a security boundary against a malicious local program impersonating
the entire supervisor.

The full supervisor requires a clean reviewed checkout. It embeds byte snapshots
of all five library source files, both harness files, Cargo.toml, Cargo.lock and
rust-toolchain.toml at compilation. Before attributing the clean HEAD SHA it
requires every runtime input to match its embedded snapshot; a stale binary from
different source is rejected. Identical build inputs across commits are equivalent
for this source check; this does not claim a cryptographic toolchain attestation.
Rust 1.100.1 is checked before full execution. The child is the same executable.

Experiment time starts immediately before spawning the child, including startup.
Full constants remain 115,000 ms cooperative deadline, 120,000 ms hard bound,
536,870,912 bytes peak working set and 1,048,576 bytes output per run. No limit
override, batch, automatic retry or parallel matchup exists. The watchdog requests
job termination 50 ms before the hard bound to allow acknowledgement; this is
conservative headroom within the approved maximum. Actual acknowledgement time
is reported separately. Windows scheduling cannot promise instantaneous dispatch.

The sampling target is 20 ms. Actual Duration gaps greater than 250 ms trigger
failure/cancellation, including submillisecond overruns; displayed maximum gaps
round upward. `K32GetProcessMemoryInfo` queries the spawned child's handle and
reports lifetime peak and current working set; the peak is the memory stop metric.
Missing/failed APIs abort and RAII cleanup kills/reaps the child. Two independent
bounded readers drain stdout/stderr concurrently, count combined raw bytes and
retain at most the permitted budget. Full runs reserve 64 KiB within the 1 MiB
budget for bounded parent diagnostics; diagnostic previews retain only 2,048
characters. The parent metadata is checked below 60 KiB, with room for the short
verified result line and test framing. No log/signal files are created.

Memory/output thresholds are sampled stop triggers, not physical instantaneous
caps. Pipe buffers and an in-flight chunk can exceed the output threshold before
the next sample; readers cap retained memory and never dump a whole capped log
back into the parent report. A breach sends cancellation once, then an
unresponsive child is terminated by the independent watchdog. Monitoring, IPC
and runtime errors never qualify as exact success.

## Explicit cancellation bridge and cleanup

The child owns an Arc<AtomicBool>; EquityControl borrows it without changing the
production API. A bounded stdin reader passes short protocol lines through a
bounded channel. START must match the nonce and contain positive remaining
milliseconds no larger than the configured deadline; missing/expired/stale
messages fail before evaluation. Startup waits at most one second. The parent
derives remaining time from its experiment clock, excluding elapsed startup.

A child watcher handles PING/CANCEL, explicitly sets its AtomicBool on CANCEL,
and distinguishes explicit cancellation from invalid/lost control. EOF or invalid
messages stop the calculation; a lost heartbeat is detected within 850 ms
(750 ms age plus at most a 100 ms receive interval). Explicit signal delivery is
event-driven, not assumed to modify Rust memory automatically. The production
kernel continues checking its flag/deadline every board and before publication.

Exit codes are 0 for completed child success, 20 for cooperative cancellation,
21 for child deadline, 101 for test/guard errors and 124 for forced job termination.
The parent retains the original trigger separately from forced/cooperative
outcome. Completed boards are reported on kernel cancellation/deadline when
available; forced termination has no fabricated progress or result.

Two observed races were fixed: stdin may close between try_wait and heartbeat
write (now allow one bounded sample to observe exit; terminate a still-live
process without IPC), and job accounting may lag process-handle signalling
(wait at most 250 ms for zero members; fail if not acknowledged). BrokenPipe
has a RED/GREEN regression. The watchdog and pipe readers finish before normal
return; panic cleanup also terminates/reaps the owned child and closes handles.
The child has no child processes; its reader threads die with its process.
No supervisor IPC/log paths are created, and no recurring/background service is
installed. Cargo build artifacts and the temporary regression diagnostic log are
outside experiment accounting.

## Test-first and bounded smoke evidence

Guard/protocol tests first failed at their stubs (3 failures), then bridge tests
failed (3 failures after the first 3 passed), then all six passed. The bounded
supervisor assertion suite first failed at its run stub in 0.00 s. Job membership
and result parser tests both failed at stubs, then passed. Closed-pipe regression
first reproduced BrokenPipe, then passed. Clippy's constant-assertion diagnostics
were resolved using runtime platform/build guards, with no lint suppression.

Final bounded command, executed on Windows x86_64 MSVC only:

```text
cargo test --release --locked --test equity_supervised pe3_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

Final suite: PASS, eight controlled subprocess cases, 6.78 s total excluding the
separately reported 4.25 s release build. Each case ran once; earlier manual
development reruns resolved concrete failures, not automatic retries.

| Fixture | Process ms | Peak working-set bytes | Raw output bytes | Outcome/exit |
| --- | ---: | ---: | ---: | --- |
| Tiny success | 97 | 5,599,232 | 213 | success / 0 |
| Explicit cancel | 189 | 5,218,304 | 117 | acknowledged AtomicBool cancellation / 20 |
| Ignores cancellation | 1,765 | 5,054,464 | 95 | deadline then forced / 124 |
| Memory | 1,769 | 9,236,480 | 95 | memory then forced / 124 |
| Output | 1,774 | 5,058,560 | 8,288 | log then forced / 124 |
| Expired startup | 71 | 5,750,784 | 492 | rejected without valid START / 101 |
| Child deadline | 1,019 | 5,234,688 | 119 | deadline / 21 |
| Full-entry no authorization | 82 | 5,685,248 | 461 | guard rejection before READY / 101 |

Memory fixture touched just 4 MiB and used a test-only threshold of 6,057,984
bytes (startup peak + 1 MiB). Output fixture used a 256-byte test cap and retained
exactly 256 bytes. All other smoke log caps were 16 KiB. Smoke hard bounds were
1,800 ms with termination requested at 1,750 ms; no 120-second sleeps.
Explicit cancellation-to-exit was 20 ms. Forced termination-to-observed-exit
was 15/18/23 ms for uncooperative/memory/output fixtures. Maximum sampling gap
was 41 ms across these final cases. Each case had one attempt, one correctly
identified PID, no remaining job members and a reaped child. Expected failure
cases returned failure statuses, not equity results. No smoke case set the full
authorization guard or called exact_equity on a live full pair.

## Source review and fixes

Independent read-only reviewer `equity_supervisor_review` inspected both harness
files, the user specification, existing contracts and the in-progress ledger.
Initial findings: Critical 0, Important 2, Minor 1.

- Important: broad ignored-test invocation could select the full supervisor.
  Fixed with exact-name/flag validation in both full entries. Regression
  `full_entry_requires_exact_name_selection_and_rejects_broad_ignored_runs`
  failed first, then passed.
- Important: current HEAD was not bound to the running executable. Fixed with
  embedded build-input snapshots checked against the clean source before SHA
  attribution. `stale_or_missing_build_inputs_cannot_be_attributed_to_current_head`
  failed first, then passed for matching, stale and missing inputs.
- Timing precision was initially Minor; regraded Important because at most
  250 ms is an explicit limit. Fixed with direct Duration comparison.
  `monitor_rejects_even_submillisecond_overrun_of_the_250ms_limit` first failed
  at 250 ms + 1 ns, then passed. No tolerance widening.

One fix pass resolved all three, followed by green focused tests and the bounded
smoke rerun. Author also bounded parent log re-emission and reserved diagnostic
space, with `diagnostics_cannot_reemit_an_entire_capped_child_log` RED → GREEN.
No deferred findings. No second reviewer was dispatched; fix verification uses
the failing regressions and complete green gate rather than a re-review claim.

Reviewer declined to judge executed tests/Windows API behavior, final ledger/gate
results, remote CI, unchanged poker mathematics and future owner authorization.
Ruling: author-executed Windows tests establish their recorded scope; Linux/remote
CI and actual full equity remain unverified, existing mathematics remains
unchanged, and the owner alone authorizes future execution. Cost: source review
is not independent execution evidence or final full-matchup acceptance.

## Regression and final verification

| Command | Final actual result |
| --- | --- |
| `cargo test --locked` | PASS: 84 correctness tests, 0 failed; 5 ignored; 0 doc tests |
| `cargo test --locked --test equity_supervised` | PASS: 13 ordinary tests, 4 ignored; 0.00 s rounded |
| Exact release smoke command above | PASS: 8 bounded process cases; 6.78 s test / 4.25 s build |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0; 1.01 s Cargo check report |
| `cargo check --all-targets --locked` | PASS, exit 0; 0.90 s Cargo report |
| `git diff --check` plus untracked-file whitespace checks | PASS; no whitespace diagnostics |
| Complete tracked/untracked scope review | Only the three requested-layout files; no tracked file edits |

The 84 correctness tests are the unchanged 71 plus 13 new ordinary harness tests.
Five ignored entries are four new explicit harness entries plus the existing
evaluator timing test. Ordinary CI executes no supervision or full run. Final
group runtimes: library 1.86 s, cards 0.01 s, combos 0.43 s, public equity 0.00 s,
new harness 0.00 s, evaluator 0.09 s, census 14.24 s and differential 2.44 s.
These are harness group durations, not matchup performance. No existing test was
disabled or changed. The full regression output is retained temporarily at
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task2b-cargo-gate.log` for inspection.
No Linux execution or current remote CI verification is claimed.

## Future procedure — DOCUMENTED ONLY, NOT EXECUTED

After owner review, a reviewed clean source checkpoint and separate authorization
of exactly one supervised Ac Ad versus Ah As release matchup:

```powershell
# Run from the reviewed repository with pinned Cargo/Rust on PATH.
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-ACAD-AHAS'
$env:PE3_PAIR = 'Ac Ad|Ah As'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_full -- --ignored --exact --nocapture --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw 'Supervised execution failed; no retry authorized.' }
} finally {
    Remove-Item Env:\PE3_AUTHORIZATION, Env:\PE3_PAIR -ErrorAction SilentlyContinue
}
```

Cargo's compilation report is outside the child experiment clock; record build
cost separately. Preserve the bounded PE3_RUN/PE3_VERIFIED report (or PE3_ABORT
and nonzero exit). It records source SHA, pair, release/toolchain, child PID,
elapsed time, peak process working set, output size, limits, trigger, exit,
forced/cooperative outcome and cleanup. On complete success the verified record
contains W/L/T/N, H2/V2 and both equities. Before emitting PE3_VERIFIED the parent
requires exactly one result line, N=1,712,304, checked conservation/numerators,
finite [0,1] equities matching their integer ratios and the unchanged
`4*f64::EPSILON` complement bound. Synthetic parser tests are not matchup evidence.

No complete exact-equity matchup has been executed in Task 2B. No 0.5 symmetry
result, full W/L/T, performance, 115/120-second-duration behavior, full-load memory
usage or external oracle agreement is claimed. Bounded scaled tests demonstrate
the control paths; actual full-workload observations remain future evidence.
Technical readiness: **YES for owner review**, with the controls demonstrated
by bounded Windows tests and all source-review findings fixed by RED/GREEN
regressions and the green full gate. **Full execution authorization: NO**.
Owner review, a reviewed clean source checkpoint and separate one-run execution
authorization remain mandatory. No technical Task 2B finding remains open;
no claim that an independent reviewer executed the fixes or the safety suite.

Final working tree: exactly three new files, all unstaged, on
`feature/pe3-heads-up-equity`; HEAD remains
`2b15b07c869363ef1732503401d6f3e971043df8`. No commit, push, merge, deploy,
PokerCoachApp change or subsequent task occurred. Keep the checkout for review.

## OS references

- [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)
- [Job limit flags](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information)
- [AssignProcessToJobObject](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-assignprocesstojobobject)

These references informed API selection; the preflight and smoke executions are
the evidence that the mechanisms worked in this specific Windows environment.

## 2026-12-04 correction — matchup-specific suit-symmetry golden

Additional review identified an Important acceptance gap: the full supervisor
checked complete counter conservation and complementary equities, but did not
require the independently derived symmetry of its sole permitted matchup,
Hero Ac Ad versus Villain Ah As. Conservation alone admits asymmetric results.
This dated note supplements the historical evidence above without rewriting it.

Preflight: clean `feature/pe3-heads-up-equity`, baseline/current HEAD
`c5ed7523e83c5bc47a5387370a2f72caaa21d231`; active rustc
`1.100.1 (20ddd0171 2026-11-25)`. Read applicable instructions, ADR-0004,
this report, both harness files and the supplied correction specification.
Only `tests/support/pe3_supervisor.rs` and this report changed, both unstaged.
The existing feature checkout and supplied correction sequence were used; no
additional plan artifact, worktree, dependency or production change was needed.

### Mathematical contract and publication

The suit permutation c↔h and d↔s exchanges the exact hole hands and maps the
remaining deck onto itself. It bijects legal boards, exchanges wins/losses and
preserves ties. Thus W=L and each doubled-integer ratio equals exactly 1/2.
No expected tie count follows from this argument or is asserted here.

The existing parser/conservation arithmetic now returns a private ValidatedResult
containing the already checked W/L and equity values. Generic validation retains
its original counter, formatting, uniqueness, conversion and `4*f64::EPSILON`
checks. A separate `validate_acad_ahas` additionally requires `wins == losses`,
`hero_equity == 0.5` and `villain_equity == 0.5`, with exact comparisons.

The full success path calls `verification_line`, requiring successful process
completion, zero active children, generic validation and this golden before
constructing any PE3_VERIFIED line. The parent selects PE3_ABORT on rejection,
then returns failure via the existing test failure path; it cannot print the
verification label for an invalid result. Its PE3_RUN label also depends on the
combined validation. No resource limit, Job Object, IPC, source-identity guard,
authorization guard, ignored entry or production equity API was altered.

### Synthetic records and RED/GREEN

Three tests were added before the validator change:

- `acad_ahas_golden_accepts_symmetric_synthetic_counts_with_nonzero_ties`:
  W=600,000, L=600,000, T=512,304, N=1,712,304; H2=V2=1,712,304 and
  Hero=Villain=0.5 passes generic and golden validation and may receive the label.
  These are arbitrary synthetic counts, not a measured or predicted tie count.
- `acad_ahas_golden_rejects_asymmetry_that_general_conservation_accepts`:
  W=1,712,304, L=T=0, H2=3,424,608, V2=0, equities 1/0; and
  W=T=856,152, L=0, H2=2,568,456, V2=856,152, equities 0.75/0.25.
  Both records pass the generic validator and fail the matchup-specific golden.
- `rejected_golden_or_corrupt_records_cannot_receive_the_verified_label`:
  the asymmetric complete record, corrupt total, malformed integer, wrong
  complementary equities and duplicate lines all fail publication. Process
  failure or incomplete cleanup also refuses the label. Existing parser tests
  remain unchanged and passing.

Observed RED: `cargo test --locked --test equity_supervised golden` ran three
tests: one passed and two failed because asymmetric records were accepted by
golden validation and publication. A separate rejected-publication rerun also
failed (0 passed, 1 failed). Observed GREEN after implementation:
`cargo test --locked --test equity_supervised` passed all 16 ordinary tests,
with four explicit ignored entries (0.01 s focused run, 0.00 s in full gate).
All records were synthetic; no complete equity calculation was invoked.

### Required verification and bounded Windows smoke

| Check | Actual result |
| --- | --- |
| `cargo test --locked --test equity_supervised` | PASS: 16 passed, 4 ignored |
| `cargo test --locked` | PASS: 87 correctness tests; 0 failed; 5 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, no whitespace errors |
| Final scope/status | Exactly the two modified files named above; all unstaged |

The full regression includes the unchanged exhaustive evaluator census (9.70 s)
and differential suite (4.21 s). All 84 prior correctness tests remain passing;
three synthetic regressions account for the increase to 87. No existing tests
were removed, weakened or disabled. Full gate diagnostics are retained at
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task2b-golden-cargo.log`.

Executed exactly the approved bounded release smoke command:

```text
cargo test --release --locked --test equity_supervised pe3_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

PASS: all eight previously approved fixtures, 6.81 s suite time; the separate
release build took 5.95 s and was excluded from child experiment time. Process
times were success 100 ms, cancel 170 ms, uncooperative 1,760 ms, memory 1,760 ms,
log 1,764 ms, expired 44 ms, deadline 1,063 ms and no-authorization guard 131 ms.
Cancellation acknowledgement was 20 ms; forced acknowledgements were 9/9/14 ms.
Maximum sampling gap was 58 ms. All children were reaped with zero active job
members; output fixture retained only its 256-byte test cap. Memory fixture used
a 6,074,368-byte test threshold and observed a 9,252,864-byte peak. The inherited
smoke guard fixture checks full-entry denial without authorization; no full
entry was directly selected by a task command and no live full equity ran.
No full-workload authorization was enabled. No retry or extra matchup followed.

### Independent review and disposition

Fresh read-only reviewer `golden_fix_review` inspected the narrow source diff,
user correction requirements, publication path, mathematical symmetry and tests.
Findings: **Critical 0, Important 0, Minor 0**. The reviewer confirmed asymmetric
counts cannot reach PE3_VERIFIED, generic tolerance and safety contracts remain
unchanged, and no particular tie count is implied. Recommendation: acceptable
for review after verification and this evidence append, now completed.

The reviewer did not execute tests, attest RED/GREEN/smoke, verify remote CI or
inspect final status after this append. Author-executed commands and the final
diff/status inspection supply that evidence separately. Linux/remote CI and
actual full-matchup results remain unverified; no full-run acceptance is inferred.

Task 2B is **ready for final owner approval**, with no open correction finding.
Full execution still requires a reviewed clean source checkpoint and separate
one-run authorization. HEAD remains the baseline SHA above. No full matchup,
Task 3 work, production source change, commit, push, merge or deployment occurred.
