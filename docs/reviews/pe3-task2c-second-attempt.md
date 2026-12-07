# PE3 Task 2C — second authorized execution attempt

Date: 2026-12-04. Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved and observed source: `f11781d0fb81a085ab4253e572725aee903b6116`.
Attempt: **2 overall; SUCCESS**. This new authorization was invoked exactly once
and is consumed. No retry, other matchup or reversed run occurred.

## Preflight and execution

Read repository instructions, ADR-0004, Task 2A/2B evidence, both prior Task 2C
reports and the child/supervisor source. Branch and exact approved HEAD matched;
the working tree was completely clean, including untracked files. Both prior
reports were committed. The first failure report remains unchanged, SHA-256
`1C102B19F5C453A61D8A09071E9622E877440A14ED45DFCBEAD3FF5C084CA456`.

Windows machine `ARTHUR-PC`, execution identity `CodexSandboxOffline`, Windows
NT 10.0.26200.0, native repository directory
`C:\Arthur\Repos\Poker\the-study-poker-engine`. Active toolchain:
`1.100.1-x86_64-pc-windows-msvc`; rustc
`1.100.1 (20ddd0171 2026-11-25)`, Cargo 1.100.1. Git 2.45.2.windows.1 resolved
to `C:\Program Files\Git\mingw64\bin\git.exe`.

Both corrected command-scoped probes exited 0:

```text
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine rev-parse HEAD
stdout: f11781d0fb81a085ab4253e572725aee903b6116
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --porcelain --untracked-files=all
stdout: empty
```

Status emitted the known nonfatal global-ignore permission warnings. The
supervisor uses the normalized exact repository trust value and native cwd;
no Git configuration, ownership, permission or safeguard was changed. No
equity/Cargo/rustc process or existing supervisor mutex was found. Release
preparation (`cargo test --release --locked --test equity_supervised --no-run`)
succeeded in 0.09 s without running tests. No source, evidence or other file was
manually created/edited before execution. Cargo preparation was performed under
the explicit rebuild requirement, outside the supervised window; whether Cargo
updated ignored target metadata was not measured. Build inputs were
unchanged; the supervisor's embedded-source snapshot check completed before
child launch. Existing equivalent release artifacts were reused by Cargo;
this is source-snapshot validation, not independent toolchain attestation.

The owner authorized only Hero `Ac Ad` versus Villain `Ah As`. After rechecking
HEAD, clean status and absence of concurrent processes, invoked exactly once:

```powershell
$env:PE3_AUTHORIZATION = 'EXECUTE-ONE-ACAD-AHAS'
$env:PE3_PAIR = 'Ac Ad|Ah As'
try {
    cargo test --release --locked --test equity_supervised pe3_supervisor_full -- --ignored --exact --nocapture --test-threads=1
    $experimentExit = $LASTEXITCODE
    Write-Output ('PE3_ATTEMPT2_CARGO_EXIT=' + $experimentExit)
    if ($experimentExit -ne 0) {
        throw 'Supervised equity experiment failed. No retry is authorized.'
    }
}
finally {
    Remove-Item Env:\PE3_AUTHORIZATION -ErrorAction SilentlyContinue
    Remove-Item Env:\PE3_PAIR -ErrorAction SilentlyContinue
    Write-Output 'PE3_ATTEMPT2_AUTHORIZATION_CLEANED'
}
```

Only the installed user Cargo bin directory was prepended to this shell's PATH.
The child was selected by the reviewed supervisor, never invoked directly.

## Observed result and resource report

The calculation child started, completed and exited successfully. Authentic
result emitted by the supervisor:

```text
PE3_VERIFIED PE3_RESULT W=37210 L=37210 T=1637884 N=1712304 H2=1712304 V2=1712304 Hero=0.50000000000000000 Villain=0.50000000000000000
```

| Observation | Actual value |
| --- | --- |
| W / L / T / N | 37,210 / 37,210 / 1,637,884 / 1,712,304 |
| H2 / V2 / denominator | 1,712,304 / 1,712,304 / 3,424,608 |
| Hero / Villain equity | 0.5 / 0.5 |
| Child PID / ready | 35124 / true |
| Supervised elapsed (includes startup and observed exit) | 3,568 ms |
| Child test harness duration | 3.52 s; not separately instrumented kernel-only time |
| Peak measured child working set | 5,718,016 bytes |
| Maximum sampling gap (rounded up) | 22 ms |
| Raw child output / retained output | 316 / 316 bytes |
| Child exit / supervisor outcome | 0 / success |
| Forced termination / trigger | false / empty |
| Reaped / active job members after exit | true / 0 |
| Cancellation / termination acknowledgement | Not applicable: neither occurred |
| Cargo exit / outer tool exit | 0 / 0 |
| Parent test duration / release preparation in execution command | 3.70 s / 0.03 s |

The report recorded fixture `full`, attempts 1, memory limit 536,870,912 bytes
and output limit 1,048,576 bytes. Approved cooperative/hard deadlines remained
115,000/120,000 ms, maximum monitor gap 250 ms, no parallelism and no retries.
All reported measurements are below their stop triggers. The full output budget
also reserves 64 KiB for bounded parent diagnostics. No violation, cancellation,
forced termination or monitoring error occurred. These are monitored stop
thresholds, not claims of instantaneous physical resource caps.

Independent integer checks of the observed record:

```text
37,210 + 37,210 + 1,637,884 = 1,712,304
2*37,210 + 1,637,884 = 1,712,304 (both numerators)
1,712,304 + 1,712,304 = 3,424,608 = 2*N
W = L; Hero = Villain = 1,712,304 / 3,424,608 = 0.5
```

The suit permutation c↔h and d↔s independently predicts W=L and 0.5/0.5;
the tie count above was observed, not predicted. The supervisor validated full
board count, integer conservation, float conversion/complement and the golden
before printing `PE3_VERIFIED`. This is not an independent full W/L/T oracle.

## Post-execution verification and review

The required ordinary gate completed after recording the result:

| Check | Result |
| --- | --- |
| `cargo test --locked` | PASS: 93 passed, 0 failed, 5 ignored, 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-report whitespace check | PASS |
| `git status --short --untracked-files=all` | Only this new untracked report |

Ordinary tests left all four ignored supervisor/child entries unselected; no
second equity run occurred. Census 11.87 s and differential group 1.65 s are
regression durations, not matchup measurements. Full gate output is retained
outside experiment accounting at
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task2c-second-attempt-cargo-gate.log`.
Post-run process inspection found zero `equity_supervised*` processes. Neither
PE3_AUTHORIZATION nor PE3_PAIR remained set. Combined with the reaped child and
zero active job members, no orphaned calculation process is indicated. The
original failure report hash and source HEAD were rechecked unchanged.

Separate read-only reviewer `second_equity_attempt_review` reported Critical 0,
Important 0, Minor 1. The minor request to clarify unmeasured ignored Cargo
artifact writes during pre-execution build preparation is addressed above; no
finding remains open. The reviewer inspected source and this report, independently
checked arithmetic and resource comparisons against the supplied authentic
transcript, and confirmed SUCCESS is supported. The reviewer did not witness or
repeat execution, run tests, or independently scan machine processes. Actual
execution, regression and process-scan observations are the implementing agent's
evidence. Source review is distinct from a full independent numerical oracle.
No source changes are authorized or made.
This report was created only after the supervised command terminated and
authorization cleanup completed. No files are staged or tracked modifications
present; the new report deliberately makes the current tree unclean for any
future full run until an owner-reviewed checkpoint is prepared.

## Disposition

The second Task 2C attempt supplies the first complete supervised exact matchup
result and a passing observed resource envelope. Recommend accepting this
single-run milestone after review. Recommend owner acceptance of PE3 Task 2
within the authorized one-matchup scope and the prior Task 2A/2B evidence;
no actual player-swap or deterministic repeat is established or authorized by
this request. Those checks remain later verification work under an approved
envelope, not permission for another run now. Independent full-pair reference/oracle validation
and later PE3 range/performance decisions remain separate gates. No Task 3,
cache, sampling, PokerCoachApp change, commit, push, merge or deployment occurred.
Any further full calculation requires new authorization and a clean reviewed
checkpoint; this consumed one-attempt authorization cannot be reused.
