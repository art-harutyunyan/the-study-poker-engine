# PE3 Task 5F2 — Public real-range execution result

Date: 2026-12-06 (client date, Asia/Yerevan).

## Owner-directed scope update - 2026-12-07

The owner discontinued T01 and Windows-specific security investigation,
executable-byte binding, artifact/directory leases and wrapper supplemental gates.
Those requirements are **superseded, not passed**. They are no longer prerequisites
to PE3 development or acceptance. Historical failures and not-started executions
remain in their original classifications; discontinued workloads are not authorized
for execution, restoration, regeneration or replacement by this cleanup.

Use the existing working Rust toolchain and development environment. Ubuntu is
only a potential future production deployment target, not a current implementation
or verification requirement. No OS/toolchain/deployment investigation, environment
changes or CI platform changes are in cleanup scope. The engine
is intended to support a future callable analysis backend alongside validated
precomputed references. This cleanup implements no interface or poker capability.
Actual bounded public-range verification remains pending. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## Historical classification and authorization accounting

**NOT STARTED.** Independent wrapper review found material issues before any
execution authorization variables were prepared or allowance consumed. The owner
requires stopping on a material pre-execution finding. No wrapper correction or
calculation followed. The one permitted Cargo calculation invocation was never
initiated; calculation parent invocations **0**, calculation children **0**,
completed real matchups **0**, retries **0**. The allowance was unconsumed at that historical stop. It is not a current
execution authorization; the discontinued wrapper task will not be resumed.

Repository: `art-harutyunyan/the-study-poker-engine`.
Checkout: `C:\Arthur\Repos\Poker\the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Reviewed and unchanged HEAD: `4a9b18647b5b88ad08bb00f2d6d48e55dd69a443`.
Generated CSPRNG 32-hex preparation identity:
`443506e7d8e7f89fcd5adb29c1a43b7b`. This is not an executed attempt.

Authorized input, not executed:
`As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1`.
Hero `As Kh`; exact source rows `Qc Qd` weight 3.0, `As Ac` weight 10.0,
`2c 3d` weight 0.0. Reviewed conditioning leaves `Qc Qd` at probability 1.
There is no actual conditioned execution result.

## Independent pre-execution review

Separate read-only reviewer `pe3_range_execution_preflight` inspected applicable
instructions, [ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[PE3 plan](../plans/pe3-equity-plan.md),
[acceptance audit](pe3-final-acceptance.md),
[5F1 harness evidence](pe3-task5f1-public-range-harness.md),
[READY hardening](pe3-task5e1-ready-hardening.md),
[reversed-B evidence](pe3-task5e3-reversed-b-result.md),
[full oracle evidence](pe3-task5c2-full-oracle-result.md), and the range/equity
library and supervised parent/child sources.

Source gate: **PASS, Critical 0 / Important 0 / Minor 0**. Reviewer independently
verified exact HEAD, feature branch, origin, and clean tracked/untracked state.
Source confirms the dedicated child calls public
`study_poker_engine::ranges::range_equity` once, validates the three rows and
one-opponent conditioning, retains the maximum of one exact matchup, separates
range authorization from fixed candidates, and preserves source/compiler checks,
strict READY identity, nonce-bound START, Job ownership, deadlines, monitoring,
cancellation and reaping. Historical comparison follows complete actual-result
validation. Source review is not execution evidence.

The ignored preparation script `target/pe3-task5f2-once.ps1` was adapted from the
prior external execution wrapper and parsed successfully without executing it.
Independent static wrapper gate: **FAIL, Critical 0 / Important 2 / Minor 1**:

1. **Important I1:** `Test-Path` followed by `Directory.CreateDirectory` is not
   exclusive directory creation. A directory created between those operations
   is accepted, contrary to the owner's create-new requirement.
2. **Important I2:** the capture helper starts Cargo without unconditional
   process-tree cleanup in `finally`. A post-launch exception can leave Cargo
   running. Foreground capture threads can also remain blocked after a join
   timeout and keep the wrapper alive beyond its bound. The outer `finally`
   records remaining processes but does not terminate/reap them.
3. **Minor M1:** markers are created before the terminal consumed flag is set;
   an intermediate failure could record false despite a consumption marker.

These are findings in the unexecuted orchestration draft, not demonstrated
failures in the Rust supervisor. The reviewer performed no builds, tests,
calculations, environment changes, file writes or Git mutations. All findings
remain unresolved; the required zero-Important gate did not pass. No source or
wrapper repair was made after the failed gate.

## Runtime checks and executable preparation

Native Windows shell checks established the expected checkout, branch, exact
HEAD and origin `https://github.com/art-harutyunyan/the-study-poker-engine.git`.
Initial porcelain status including all untracked files was empty. Git used
command-local `safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`.
Warnings about inaccessible user global-ignore configuration were nonfatal;
no persistent configuration or permissions changed.

No `PE3*` environment variables or competing Cargo/rustc/equity/reference
processes were present. The user Cargo binary directory was prepended to this
shell's PATH. Actual compiler identity:

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
binary: rustc
commit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
commit-date: 2026-11-25
host: x86_64-pc-windows-msvc
release: 1.100.1
LLVM version: 23.1.5
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

Only build command executed:
`cargo test --release --locked --test equity_supervised --no-run`.
Native exit **0**; no tests ran. Complete returned build output:

```text
   Compiling study-poker-engine v0.1.0 (C:\Arthur\Repos\Poker\the-study-poker-engine)
    Finished `release` profile [optimized] target(s) in 8.44s
  Executable tests\equity_supervised.rs (target\release\build\study-poker-engine/20506d358f85103e\out\equity_supervised-20506d358f85103e.exe)
```

Executable:
`C:\Arthur\Repos\Poker\the-study-poker-engine\target\release\build\study-poker-engine\20506d358f85103e\out\equity_supervised-20506d358f85103e.exe`.
SHA-256: `17f44b4272cf179e23509a2bb6a6d225ab4b8a9292b8885bafb6ea1a6a953771`.
Unexecuted wrapper draft SHA-256:
`6be2ca72942ca3860f2be5344c48c2d28d6ab2ca6637efe561ccb4c287a108c6`.
These ignored build/preparation artifacts are not calculation evidence.

Build-input SHA-256 identities recorded after the no-run build:

| Input | SHA-256 |
|---|---|
| Cargo.toml | `e3a73b151001ca1c4893b0a54ad2644fa7ce52d873a8736b146669942e780fcd` |
| Cargo.lock | `3e657dfca15f446475b1a7ad254fd0a2d707a14309148568c13ff3688633521c` |
| rust-toolchain.toml | `db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d` |
| src/lib.rs | `19c33c9d75985e7f4e8d0dc033b9aac4f1f0d40ef3f4d78cfcff0f19f761f7b1` |
| src/cards.rs | `31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4` |
| src/combos.rs | `187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91` |
| src/evaluator.rs | `d5dfe5d5e861ce04c169712f0210c9d1a65f39a0f1c7214f57eec39d9e742c74` |
| src/equity.rs | `4c5bcb0b65ef8e5514fdaef22257e44a55f7084b875a3c1d95dd85f65a8d4503` |
| src/ranges.rs | `c11eeb5366e8dc8db31bbfbbebec6379fa2836fa1a6ec76e639779da5a74df11` |
| tests/equity_supervised.rs | `b295182ab52236e78b3cbcf02999f30a7a9606dd1d8ee55ac93e03eaf13a0cd8` |
| tests/support/pe3_supervisor.rs | `f6b4b9a85e31bd8bc8b6552489880d5cb9b0acc948814514b83c1a174d683a94` |

Actual runtime mutex/storage/free-space and compiled-manifest-directory checks,
historical inventory, durable ledger creation and final immediate invocation
rechecks were not reached. They must not be inferred from the draft script.

## External evidence and complete calculation output

No calculation command was executed; there is no captured calculation output,
numeric Cargo calculation exit, child exit, READY, START or `PE3_RANGE_VERIFIED`.
No intent ledger, consumption marker or external attempt directory was written.
Executor and reviewer independently checked these planned paths absent:

```text
C:\Arthur\Repos\Poker\pe3-experiment-evidence\PublicRange-4a9b18647b5b88ad08bb00f2d6d48e55dd69a443-443506e7d8e7f89fcd5adb29c1a43b7b
C:\Arthur\Repos\Poker\pe3-experiment-evidence\Task5F2-PublicRange-4a9b18647b5b88ad08bb00f2d6d48e55dd69a443.consumed
C:\Arthur\Repos\Poker\pe3-experiment-evidence\4a9b18647b5b88ad08bb00f2d6d48e55dd69a443-443506e7d8e7f89fcd5adb29c1a43b7b.consumed
```

External artifact lengths/hashes: **none created**. Historical evidence received
no write operations. Its full hash inventory was not recomputed because execution
preparation stopped at review; no new independent historical-integrity attestation
is claimed. Production has no internal one-use permit; the proposed external
markers/ledger provide procedural accounting only, and were never created.

## Actual result, comparison, resource measurements and cleanup

Actual Hero/Villain equities: **unavailable**. Actual compatible/completed result
counts: **unavailable**; executor launched zero matchups. No public W/L/T counters
or new census exists. Historical predictions only are Hero `1466936/3424608`
(`0.42835150767620706`) and Villain `1957672/3424608` (`0.571648492323793`).
No actual result exists to validate or compare; agreement/mismatch is **not tested**.

Kernel nanoseconds, supervised milliseconds, peak child working set, maximum
monitoring gap, child/outer calculation output lengths and calculation exit
statuses are **not measured**, rather than zero-valued successful measurements.
No child existed to cancel, reap or inspect for Job membership. No execution
failure/stop trigger was observed because execution did not begin.

The approved 115,000 ms cooperative / 120,000 ms hard deadlines, 536,870,912-byte
memory trigger, 1,048,576-byte combined output budget with 65,536-byte reserve,
250 ms monitoring gap and one-matchup budget were not changed. The draft's
130,000 ms Cargo outer guard did not run and would not enlarge the child watchdog.
After stopping, `PE3*` environment enumeration and competing-process enumeration
were empty. No authorization variable required clearing, and no orphan process
was created by this task.

## Verification, evidence review and Git scope

The no-run release build passed. Post-run ordinary Cargo checks were **not run**:
there was no run, and the material-finding rule requires stopping. No current
ordinary regression pass is claimed. No ignored test or other calculation was
selected. `git diff --check` passed (exit 0).

Separate read-only evidence reviewer `pe3_range_not_started_evidence_review`
returned **PASS for this NOT STARTED report, Critical 0 / Important 0 / Minor 0
report defects**. The reviewer independently checked Git identity/status,
executable/draft/all eleven input hashes, absent external paths, empty execution
environment/process state, and corroborated the static wrapper findings. The
reviewer ran no script, build, test or calculation, made no edits and changed no
environment or Git state. Historical evidence was not independently rehashed;
current absence checks corroborate the stopped state but do not reconstruct its
history. The unresolved pre-execution Important 2 / Minor 1 findings remain
blockers; evidence review does not override that failed gate or authorize execution.

Only new reviewable file is this report; tracked source, supervisors, Cargo/CI,
previous reports and original acceptance audit are unchanged. Verified final
status:

```text
?? docs/reviews/pe3-task5f2-public-range-result.md
```

## Current disposition

The historical correction plan for the external wrapper is superseded by the
owner directive, not completed or passed. The recorded Important 2 / Minor 1
findings remain historical failed-gate evidence; no wrapper repair or successful
calculation is inferred from removal of that gate. Do not invoke or reuse the
unexecuted draft. Actual bounded public-range verification, performance evidence,
durable custody, independent review and final owner acceptance remain pending.
See [acceptance preparation](pe3-acceptance-preparation.md) for the current checklist.
PE3 remains incomplete; PR #5 merge and PE4 remain unauthorized.
