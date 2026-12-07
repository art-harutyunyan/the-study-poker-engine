# PE3 Task 4B1 — bounded measurement harness

Date: 2026-12-04. Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Approved/observed baseline: `1f1cd088119c3be1834b4680efd31c4b24b4e76b`;
initially clean. Windows ARTHUR-PC, Rust `1.100.1-x86_64-pc-windows-msvc`,
rustc `1.100.1 (20ddd0171 2026-11-25)`.

## Scope and implementation sequence

The owner authorizes harness implementation, synthetic tests and the bounded
Windows safety smoke suite only. The supplied design/test sequence is executed
in the requested checkout, with this report as ledger and no extra files,
worktree or commit. Only `tests/equity_supervised.rs`,
`tests/support/pe3_supervisor.rs` and this new report change.

Before implementation, source inspection established that the existing A-only
entry can remain intact while sharing child-call and parent-process machinery.
Its old test names, exact selection, pair orientation and authorization comparison
are retained. New candidate entries do not reinterpret that A-only command as
permission to dispatch B/C. No production API change is required.

- [x] Verify baseline/instructions and inspect prior contracts/evidence.
- [x] Candidate/source/verification synthetic tests RED → GREEN.
- [x] Implement candidate binding and bounded kernel timing, preserve A golden.
- [x] Required ordinary gate and bounded smoke suite.
- [x] Independent read-only review, formatter correction and final checks.

## Candidate configuration and guarded entries

| Candidate | Exact oriented pair | Parsed Card IDs in requested order |
| --- | --- | --- |
| A | `Ac Ad|Ah As` | 48,49 / 50,51 |
| B | `As Kh|Qc Qd` | 51,46 / 40,41 |
| C | `7c 6c|Ad Kh` | 20,16 / 49,46 |

The allowlist uses strict exact strings: unknown, reversed, reordered-card,
whitespace-modified or multi-pair strings fail. These are metadata, not execution
permission. Candidate card mapping is independently checked against literal IDs.

Existing ignored `pe3_supervisor_full` / `pe3_exact_acad_ahas` remain A-only.
New ignored `pe3_supervisor_candidate` / `pe3_exact_candidate` require their
exact names, `--ignored --exact` and the same restricted option whitelist.
Broad or multi-test selection cannot start a full calculation.
The new parent also requires caller-supplied `PE3_REVIEWED_SHA` to equal current
Git HEAD; the child rechecks its source SHA against the parent-bound reviewed SHA.
Native cwd and normalized command-scoped safe.directory probes remain intact.

The existing `PE3_AUTHORIZATION` guard remains mandatory. A retains its legacy
comparison; B/C each use distinct candidate-specific comparison values, so the
A comparison cannot authorize B/C and B cannot authorize C. Values are only
compared as synthetic strings in tests; no full authorization variable is set.
Neither the candidate list nor a source SHA can grant authorization. Source/SHA,
release, Windows, explicit mode, numeric limits, pinned toolchain, actual Job
Object membership and nonce-bound START handshake all precede kernel execution.

Every full parent still acquires the single-run mutex, requires a clean checkout,
checks embedded executable/source snapshots, verifies Rust and launches one
owned child. Snapshot coverage now also includes `src/ranges.rs`, which was added
to the library after the original snapshot list was written. No source file is
changed. There is no batch loop, retry loop, scheduler or background service.

## Measurement protocol and result verification

The child constructs inputs and cooperative control before taking `Instant::now()`.
It invokes production `exact_equity` once, captures elapsed nanoseconds immediately
on return, and emits one short record (also on an error return):

```text
PE3_MEASUREMENT candidate=B pair=As_Kh|Qc_Qd source=<40-hex-SHA> kernel_ns=<unsigned-integer>
```

This is complete **kernel-call duration**, including validation, board traversal,
evaluation, counters and cooperative checks. It excludes input/control creation,
result formatting, READY/START and process startup/exit observation. It is not
evaluator-only timing. No per-board clock or logging is introduced. The independent
supervisor clock still spans child spawn to observed exit and includes startup.

The existing `PE3_RESULT W=... L=... T=... N=... H2=... V2=... Hero=... Villain=...`
format remains unchanged. The new full success verifier requires exactly one
result and exactly one measurement record; exact candidate/oriented pair and
source match; positive unsigned integral kernel_ns no greater than 120 s and
within the independently observed supervisor window (accounting for millisecond
flooring). Missing, negative, malformed, zero, duplicate or excessive timings fail.

All candidates retain N=1,712,304, checked W+L+T=N, H2=2W+T, V2=2L+T,
H2+V2=2N, finite [0,1] values, exact numerator-to-f64 conversion and the unchanged
`4*f64::EPSILON` complement bound. A additionally calls the existing symmetry
validator requiring W=L and both equities exactly 0.5. B/C use only generic exact
validation; no expected W/L/T counts are invented for them.

Before PE3_VERIFIED, the parent also checks successful child exit/outcome, READY,
reaping, zero active job members, one attempt, no forced termination or stop
trigger, and the existing timing/memory/output/monitor limits. Thus a partial,
inconsistent, wrong-identity, failed or resource-aborted record cannot acquire
the verified label. Existing legacy synthetic parser/golden tests remain intact.
The verified line includes both original result and candidate/timing record.
Equity values use round-trippable decimal text rather than fixed fractional
precision; field labels, parsed f64 values, exact comparisons and the A golden
remain unchanged. A emits 0.5 rather than padded decimal zeros, which the existing
parser already accepts.

## Resource policy and bounded test evidence

Per-full-run constants remain unchanged: cooperative 115 s, hard 120 s,
536,870,912-byte peak child working-set trigger, 1,048,576-byte combined output
budget with 64 KiB parent reserve, target 20 ms / maximum 250 ms monitor gap.
Single-process Job Object, kill-on-close, independent hard watchdog, bounded
readers, nonce-bound IPC, cancellation bridge, reaping and cleanup stay intact.
Library range-equity maximum remains one; no range/evaluator/kernel file changes.

RED observations:

- Candidate parsing/guard stubs: 0 passed, 2 failed, runtime assertions.
- Candidate measurement stubs: 1 passed, 2 failed; the reject-all stub's passing
  negative case alone was not treated as validation evidence.
- Reviewed-checkout stub: 0 passed, 1 failed on a valid matching clean identity.

GREEN focused run: 28 passed, 6 ignored before the additional mapping/selection
test. Coverage includes exact/invalid/reversed candidates, no authorization,
candidate-bound permissions, mismatched/malformed reviewed SHA, nonempty status,
wrong orientation/source/result identity, missing/duplicate output, corrupt
counts/numerators, A asymmetric rejection, B/C generic synthetic complete success,
bad kernel timings and process/resource failures. The additional mapping test
checks both new ignored entries' exact-selection constraints through shared
parsing; legacy entries keep their original tests and checks.

All full-count fixtures are synthetic (including arbitrary complete all-win B/C
records), not measured poker results. The approved smoke suite is extended by
two lightweight unauthorized-child fixtures for B and C. Both must fail at the
authorization comparison before READY/connection/board evaluation; the original
A denial fixture remains. Smoke commands never enable full authorization.
Other fixtures exercise bounded success, cancellation bridge, uncooperative
hard termination, memory/output stop triggers, expired handshake and deadline.

Executed only the approved smoke task command:

```text
cargo test --release --locked --test equity_supervised pe3_supervisor_smoke -- --ignored --exact --nocapture --test-threads=1
```

PASS: ten fixtures, 6.80 s total; release compilation was 8.24 s, separately
excluded. Recorded process elapsed ms: success 76, cancel 188, uncooperative
1,768, memory 1,774, log 1,767, expired 45, deadline 1,026, A guard 47,
B guard 51, C guard 44. Maximum sampling gap 91 ms. Cancellation acknowledgement
20 ms; forced acknowledgements 14/18/6 ms. All children were reaped; every final
job member count was zero. Memory fixture observed 9,265,152 bytes above its
6,074,368-byte test-only threshold; log fixture counted 8,288 raw bytes while
retaining its 256-byte cap. Full-run resource constants are unchanged.
Each fixture recorded exactly one attempt. These are small controlled safety
fixtures, not matchup benchmarks or complete equity calculations.

## Later aggregate experiment proposal — not implemented or approved

The A1/A2/B1/C1 sequence remains only a proposed ledger, not a scheduler:

1. Obtain approval of this harness and a new clean reviewed source SHA, then
   separate explicit approval for each named attempt and its exact entry command.
   Candidate, Hero/Villain orientation, run identity A1/A2/B1/C1, source/toolchain,
   output location and per-attempt allocation belong in that authorization.
2. Use owner-managed durable evidence outside the clean repository checkout;
   preflight retention location, permissions and free space. Version/hashes must
   permit recovery, not just temporary OS storage. Do not weaken clean status to
   write an evidence file inside the checkout before execution.
3. Mark the individual attempt consumed durably before invocation, even if build,
   preflight or launch fails. Record status NOT STARTED/FAILED/ABORTED/SUCCESS
   honestly, retaining the consumed-command fact and whether a child began.
4. The Task 4A proposal of four attempts, 480 s allocated hard child windows,
   460 s cooperative windows, 4 MiB total experiment output/evidence and serial
   execution remains **unapproved**. Per-process triggers above do not constitute
   aggregate approval. Reserve a full run allocation before each separately
   authorized invocation, include ledger/manifest bytes and reconcile actual usage.
5. After each terminated/reaped attempt, review its result, trigger, exact counts,
   kernel/supervisor times, output/memory/gap and cleanup. A2 must have its own
   repeat authorization, not reuse A1 or the historical AA permission.
6. Any failed/ambiguous/lost-output/preflight/resource/math/cleanup outcome marks
   the sequence stopped and prohibits automatic next invocation. No script in
   this change continues to another pair. Owner disposition and fresh approval
   are required; unused slots are not retries. A controller, if needed, requires
   a separately reviewed implementation/approval rather than this proposal.

## Verification, review and final disposition

| Check | Actual result |
| --- | --- |
| Focused `cargo test --locked --test equity_supervised` | PASS: 28 passed initially; final gate 30 passed, 6 ignored |
| `cargo test --locked` | PASS: final 129 passed, 0 failed, 7 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| Approved bounded release smoke above | PASS, all ten fixtures |
| `git diff --check` and new-report whitespace check | PASS |

All 121 existing correctness tests remain and pass. Eight new ordinary tests
account for the increase to 129; two new guarded full entries remain ignored.
Full ordinary gate log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task4b1-cargo-gate.log`.
Initial gate was 128 passed before the review correction; the final whole gate
above includes its additional regression. Final evaluator census/differential
durations 7.34/1.69 s are ordinary regression durations, not equity timings.
No new complete exact-equity calculation, historical AA repeat or benchmark has
occurred. No authorization environment is set, and no full entry is selected by
a task execution command. The only subprocess full-entry selections permitted
inside the bounded smoke suite are guard-denial fixtures without authorization.

Independent reviewer `measurement_harness_review` reported no Critical findings
and one Important finding: fixed 17-fractional-digit equity formatting could
reject valid small equities under the exact parser. No Minor findings were
reported. The supplied independent conserved fixture W=0, L=1,712,303, T=1,
N=1,712,304, H2=1, V2=3,424,607 reproduced the problem: Hero was serialized as
0.00000029200422355 rather than a round-trippable representation of 1/3,424,608.

Added `small_nonzero_equities_roundtrip_through_the_actual_child_formatter` before
the fix: RED, 0 passed/1 failed. Replaced the harness formatter with f64 Display
(`to_string`) without relaxing any verifier comparison or tolerance: GREEN,
1 passed. This regression checks candidate B/C acceptance and A's 0.5 formatting.
The fix does not change production mathematics or fabricate a poker result.
Final full regression and smoke rerun passed. The repeat smoke took 6.79 s,
with a separately excluded 5.04 s release build. Fixture elapsed ms were
73/187/1765/1776/1778/46/1005/50/50/45 in the same order as above. Maximum gap
26 ms, cancellation acknowledgement 20 ms, forced acknowledgements 13/16/20 ms.
All children reaped and all final job counts zero. The memory fixture observed
9,297,920 bytes against its 6,111,232-byte test-only threshold; log still counted
8,288 bytes and retained 256. These bounded verification reruns are not repeats
of any full matchup. The reviewer inspected candidate
orientation/authentication, A preservation, source snapshots, timing, limits,
cleanup and synthetic independence, but ran no tests or full calculations;
author-run RED/GREEN and smoke evidence is separate. No second review is claimed
for the formatter fix; its regression and complete gate verify the correction.

Final source diff covers only the two authorized test files. Final HEAD remains
the baseline above; status is:

```text
 M tests/equity_supervised.rs
 M tests/support/pe3_supervisor.rs
?? docs/reviews/pe3-task4b1-harness-evidence.md
```

Nothing is staged. Historical evidence and all production files are unchanged.
Whitespace checks passed; Git's LF/CRLF and global-ignore access warnings are
nonfatal. Post-smoke process scan found no equity test process and the shell had
no PE3_AUTHORIZATION set. No review finding remains open or deferred. Task 4B1
recommendation: PASS / ready for owner review, with no implementation blocker.
The reviewer did not attest runtime tests, real matchup metrics, new pair counts
or remote CI; those are not claimed from source review or synthetic fixtures.

Remaining gates: owner acceptance, new reviewed clean
checkpoint, fresh explicit single-attempt execution authorization and external
supervision. No Task 4B2, Task 5, PE4, cache, sampling, parallelism, API budget
expansion, PokerCoachApp work, commit, push, merge or deployment is performed.
