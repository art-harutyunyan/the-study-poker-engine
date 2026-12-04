# PE3 Task 2C — Git preflight correction

Date: 2026-12-04. Branch: `feature/pe3-heads-up-equity`.
Baseline HEAD: `d75cefcff2799bae32811256d327965ddb75b72b`.
Active Rust: `1.100.1-x86_64-pc-windows-msvc`.

## Scope and execution ledger

The supplied correction request authorizes only the narrow Git fix, regression
tests, bounded supervisor smoke and this report. It does not authorize a full
calculation or setting PE3_AUTHORIZATION. The supplied implementation sequence
is used in the existing requested feature checkout; no extra plan/worktree or
commit is needed. Production APIs, equity mathematics and resource limits stay
unchanged.

Initial status contained exactly the legitimate untracked failed-experiment
report `docs/reviews/pe3-task2c-first-full-equity.md`. It is preserved verbatim;
its initial SHA-256 is
`1C102B19F5C453A61D8A09071E9622E877440A14ED45DFCBEAD3FF5C084CA456`.

- [x] Path normalization and diagnostic/capture regressions RED → GREEN.
- [x] Corrected Git metadata probes and dirty-status rejection.
- [x] Required Cargo gate and bounded Windows smoke.
- [x] Independent read-only review and final scope/preservation checks.

## Verified defect

The preceding read-only investigation reproduced both native-backslash commands
returning exit 128, empty stdout and `fatal: detected dubious ownership in
repository`. The repository belongs to `ARTHUR-PC/Lenovo`; the current sandbox
token is `ARTHUR-PC/CodexSandboxOffline`. Git 2.45.2.windows.1 resolves correctly,
and the repository/current directory are correct. Only replacing backslashes
with forward slashes in the per-command safe.directory argument made both
metadata commands succeed. Inherited safe.directory entries also use ineffective
backslashes. Global-ignore permission warnings on successful status are nonfatal.

The failing commands were `git -c safe.directory=C:\Arthur\Repos\Poker\the-study-poker-engine rev-parse HEAD`
and `git -c safe.directory=C:\Arthur\Repos\Poker\the-study-poker-engine status --porcelain`.
This is an environment-specific ownership/trust-path failure, rather than a
missing Git executable or an incorrect repository directory.

## Correction and regression evidence

Only `tests/support/pe3_supervisor.rs` changes code. `git_safe_directory` derives
the command-scoped argument from the supplied repository root and replaces
backslashes with forward slashes. `full()` still supplies `CARGO_MANIFEST_DIR`;
`Command::current_dir` retains the native path. No wildcard, persistent trust,
Git environment, ownership or permission change is made.

The Git helper drains stdout and stderr concurrently, retaining at most 4 KiB
of stdout and 2 KiB of stderr. Failure diagnostics identify the operation,
working directory, safe-directory argument and exit status, capped at 4 KiB.
Spawn/wait/read failures, nonzero exit, invalid UTF-8 and truncated stdout abort;
truncated output cannot be interpreted as clean. Successful stderr warnings
remain nonfatal. The existing clean-status predicate is retained in a helper.

Six new tests cover path conversion (including spaces and drive prefixes),
bounded contextual diagnostics, bounded stream retention, live metadata reads,
nonempty status rejection, and synthetic failed/truncated command outcomes.
Before correction, four focused tests failed, including the live sandbox Git
probe; a separate synthetic failure test also failed before its result handler
was implemented. After correction, all 22 harness tests passed. The live test
also passed separately with captured HEAD and dirty-status output.

## Corrected read-only probes

Both probes ran as `ARTHUR-PC/CodexSandboxOffline`, with native working directory
`C:\Arthur\Repos\Poker\the-study-poker-engine`:

```text
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine rev-parse HEAD
exit: 0
stdout: d75cefcff2799bae32811256d327965ddb75b72b
stderr: empty

git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --porcelain
exit: 0
stdout:
 M tests/support/pe3_supervisor.rs
?? docs/reviews/pe3-task2c-first-full-equity.md
?? docs/reviews/pe3-task2c-git-preflight-correction.md
stderr:
warning: unable to access 'C:\Users\Lenovo/.config/git/ignore': Permission denied
warning: unable to access 'C:\Users\Lenovo/.config/git/ignore': Permission denied
```

The Rust helper independently returned the same HEAD and status. Status success
does not mean clean: both evidence files are expected untracked records, and
this checkout remains ineligible for full execution.

## Bounded verification

Installed/active Rust: `rustc 1.100.1 (20ddd0171 2026-11-25)`.

| Command | Result |
| --- | --- |
| `cargo test --locked --test equity_supervised` | 22 passed, 4 ignored |
| `cargo test --locked` | 93 passed, 5 ignored, no failures; doc tests: 0 |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo check --all-targets --locked` | Passed |
| `git diff --check` and whitespace checks of untracked evidence | Passed |
| Approved release smoke command below | Passed: 8 cases, 6.73 s |

```text
cargo test --release --locked --test equity_supervised pe3_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

Smoke covered success, cancellation, uncooperative child, memory, log, expired
handshake, deadline and authorization guard. All children were reaped with zero
active descendants. Expected fixture failures were accepted only by their smoke
assertions. The unchanged guard fixture rejected the unauthorized full entry
before computation; no full calculation command was selected directly and
`PE3_AUTHORIZATION` was never set. Source snapshot, authorization, matchup,
Windows Job Object, cancellation, memory/output and timeout guards remain intact.

## Review and remaining gates

Independent read-only reviewer `git_preflight_fix_review` reported no Critical,
Important or Minor findings. The reviewer inspected the source diff and verified
HEAD/status and the original report hash; tests and smoke were executed by the
implementing agent, not repeated by the reviewer. Final status contains only
the modified supervisor helper and the two untracked evidence files shown above.
HEAD is unchanged and no files are staged. Whitespace checks passed; Git's
line-ending and global-ignore warnings were nonfatal.
The original failed-run report remains unchanged with the SHA-256 above.
No commit, push, merge or deployment occurred. The failed experiment remains a
failed experiment; no exact result was produced during this correction.

Before a new attempt, the owner must review the correction and original failure
record together, include both records in the reviewed source checkpoint, obtain
a clean checkout and rebuild/verify that checkpoint. A new full calculation
requires fresh, separate authorization; the consumed authorization is not reusable.
