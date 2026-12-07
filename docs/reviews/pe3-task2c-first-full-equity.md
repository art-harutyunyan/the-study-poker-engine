# PE3 Task 2C — first supervised exact-equity attempt

Date: 2026-12-04.
Execution status: **FAILED before the dedicated calculation child started**.
No complete or partial equity result was produced. No retry was attempted.

## Authorization and source preflight

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe3-heads-up-equity`.
- Approved and observed HEAD: `d75cefcff2799bae32811256d327965ddb75b72b`.
- Initial working tree completely clean, including untracked files; correct origin.
- Windows machine: `ARTHUR-PC`, user `Lenovo`, AMD64;
  `Microsoft Windows NT 10.0.26200.0`, Windows PowerShell `5.1.26100.9818`.
- Active pinned toolchain: `1.100.1-x86_64-pc-windows-msvc`;
  rustc `1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5.
- Read applicable instructions, ADR-0004, PE3 plan, Task 2A/2B evidence and the
  existing production equity, integration-test child and supervisor contracts.
- Verified no `equity_supervised*` process and no existing supervisor run mutex.
- Rechecked exact HEAD, feature branch, clean tree and no active calculation
  immediately before execution. No source/evidence file was created or edited
  until the authorized command had terminated.

The owner authorized exactly one release-mode supervised Ac Ad versus Ah As
calculation on this Windows machine. The approved constants were inspected and
unchanged: cooperative 115,000 ms, hard maximum 120,000 ms, peak working-set
536,870,912 bytes, combined output 1,048,576 bytes, maximum monitoring gap
250 ms, one matchup, no concurrency and no automatic retry. Existing guards,
source checks, IPC, Job Object and golden verification were not modified.

## Exact command and attempt count

Cargo/Rust were made visible using the installed user Cargo bin directory.
Authorization was scoped to the supplied command and removed in `finally`:

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-ACAD-AHAS'
$env:PE3_PAIR = 'Ac Ad|Ah As'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_full -- --ignored --exact --nocapture --test-threads=1
    if ($LASTEXITCODE -ne 0) {
        throw 'Supervised exact-equity experiment failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
}
```

- Authorized-command invocations: **1**.
- Supervisor test invocations: **1**.
- Dedicated calculation child starts: **0 indicated by the supplied output and
  reviewed control flow**; no child-start record exists. This inference is subject
  to the incomplete runtime executable-to-source validation described below.
- Full legal-matchup calculations / completed matchups: **0 / 0 indicated**;
  no complete or partial result was emitted.
- No child test was invoked directly, no broad ignored selection was used, and
  no retry, reversed orientation or additional matchup followed.

## Observed execution output

The release build/preparation succeeded; Cargo reported 0.02 s and no compilation
line, consistent with reuse of the existing release artifact. Cargo launched the
supervisor test executable, not the separately supervised calculation child:

```text
Finished `release` profile [optimized] target(s) in 0.02s
Running tests\equity_supervised.rs (target\release\build\study-poker-engine/20506d358f85103e\out\equity_supervised-20506d358f85103e.exe)

running 1 test
test pe3_supervisor_full ...
thread 'pe3_supervisor_full' (36000) panicked at tests\support\pe3_supervisor.rs:778:9:
git metadata unavailable
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
FAILED

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.04s
error: test failed, to rerun pass `--test equity_supervised`
Supervised exact-equity experiment failed. No retry is authorized.
```

The execution tool returned exit code **1**, including the explicit PowerShell
failure throw. Cargo returned nonzero; its exact numeric code was not separately
captured before the throw and is not inferred. The panic's `(36000)` identifies
the test thread in the diagnostic, not an observed calculation-child PID.

In `full()`, `git rev-parse HEAD` and `git status --porcelain` use a shared
success assertion at line 778 in the supervisor's own Command context. That
assertion failed, but the output does not identify which of the two calls
failed. The nested command's stderr and exit code are not included in the
reviewed diagnostic. Its exact subcommand and failure reason are therefore
**unknown**; it is not attributed to permissions, path spelling,
sandboxing, source mismatch or a compiler defect without evidence. The external
PowerShell preflight Git commands had succeeded, which does not establish that
the supervisor's nested Git command succeeded.

In the reviewed source, this failure occurs during the internal Git metadata/
clean-tree stage, before the build-snapshot check and `run("full", ...)`.
That control flow indicates no dedicated child, calculation IPC or board
evaluation began. Internal executable-to-source validation did not complete,
however, so this stage attribution is based on Cargo's selected target, the
reported source location and the reviewed control flow; it is not an independent
runtime attestation of the executable's source identity. The failure exposes a
blocker in the experiment path. Source and execution controls were preserved
for separately authorized investigation.

## Results and measurements

| Required evidence | Actual observation |
| --- | --- |
| Oriented inputs | Authorized Hero Ac Ad; Villain Ah As; calculation not started |
| W / L / T / N | Unavailable: no equity result; never substitute zero counts for a result |
| H2 / V2 | Unavailable |
| Hero / Villain equity | Unavailable |
| Integer conservation and complete board count | Not verified by this attempt |
| W=L and exact 0.5/0.5 golden | Not verified by this attempt |
| Supervised elapsed time | Unavailable; parent test failed in 0.04 s, which is not matchup runtime |
| Peak measured child working set | Unavailable; no calculation child |
| Child output/log bytes | Unavailable; no supervisor resource report |
| Maximum monitoring gap | Unavailable; monitoring loop not entered |
| Calculation-child exit / termination | Not applicable; never started |
| Parent outcome | Failed at `git metadata unavailable`; outer tool exit 1 |
| `PE3_RUN` / `PE3_ABORT` | Neither emitted; failure preceded report generation |
| `PE3_VERIFIED` | **Not emitted** |
| Resource violations | No resource-monitor report exists; full-run resource compliance is unverified |
| Cleanup | Parent command terminated and authorization cleanup ran in `finally`; post-run process check recorded below |

No tie count was predicted or observed. The independently derived suit symmetry
remains an expectation for a future authorized run, not an executed result.
All available output was returned by the execution tool; no lost-output retry
or assumption that the command had not started was made.

## Post-attempt verification and independent review

After writing this failure report, the required ordinary verification ran on
the unchanged implementation:

| Command | Actual result |
| --- | --- |
| `cargo test --locked` | PASS: 87 tests, 0 failed, 5 ignored, 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` plus new-report whitespace check | PASS, no whitespace diagnostics |
| `git status --short --untracked-files=all` | Only this new untracked report; no staged or tracked modifications |

The ordinary test run did not select ignored full entries. The unchanged census
passed in 5.25 s and differential tests in 1.62 s. These are evaluator regression
durations, not equity runtime. Gate diagnostics are in the temporary file
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task2c-cargo-gate.log`, outside experiment
accounting. Post-run process inspection found no `equity_supervised*` process;
the shell had neither PE3_AUTHORIZATION nor PE3_PAIR set. No orphan is indicated.

Separate read-only reviewer `first_equity_attempt_review` compared the supplied
authentic execution transcript with the approved source and this report.
Critical findings: none. Important reporting clarifications: the shared Git
assertion does not identify its failing subcommand, and the internal source
snapshot check was never reached. Both attribution limitations are now explicit
above. The minor completion note about pending gate/review fields is resolved
by these actual results. No report finding remains open; the underlying execution
blocker is deliberately uncorrected without separate authorization.

The reviewer confirmed FAILED is the appropriate outcome, no exact counts or
resource measurements can be claimed, no PE3_VERIFIED appeared and the one-shot
authorization cannot be retried automatically. The reviewer did not independently
witness/rerun execution or verify preflight firsthand, and declined to judge
actual counts, conservation/symmetry, workload resource compliance, precise
nested Git cause and independently verified executable identity. Those remain
unverified rather than being treated as passing checks. Source review and the
ordinary green gate cannot convert this failed experiment into equity success.

## Disposition and remaining obligations

Task 2C experiment: **FAILED before calculation**, not an exact-equity success.
PE3 Task 2 is **not complete**: there is still no authentic full-matchup count
result or full-workload resource observation. Task 3 is not authorized or ready
to start from this failed run. No implementation change, limit increase or
guard bypass was attempted.

Required next action is separate owner authorization to diagnose/correct the
supervisor metadata failure, followed by applicable regression/source review
and fresh explicit authorization for any new complete-matchup attempt. This
one-run authorization is consumed; no retry is carried forward automatically.

Even a later successful symmetric golden would not complete independent equity
engine verification: the PE3 plan still requires separately authorized range
conditioning, measured performance/cache decisions and independent full-pair
W/L/T comparison against a distinct reference calculation or approved external
exact oracle with provenance. Any swap/repeat or reference workload needs its
own authorization/budget. This failure supplies none of that evidence.

Only this new report is created in Task 2C. No production, test, ADR, plan,
dependency or execution-control file is changed. No commit, push, merge,
deployment, PokerCoachApp work or later phase is authorized or performed.
