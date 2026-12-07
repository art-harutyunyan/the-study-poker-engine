# PE3 acceptance preparation

Original review: 2026-12-07, source `8030782a51364bfdf2fa4dc639ea794a23f7051e`.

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
The cleanup-era pending public-range verification now has the narrowly scoped
PE3-R3 result below. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## PE3-R3 genuine public-range result - 2026-12-07

**COMPLETED.** One selected genuine public API test passed under the
[explicit owner-approved policy exception and D01 mapping](pe3-operational-acceptance-decisions.md#pe3-r3-scoped-owner-approval---2026-12-07),
recorded before execution. Source: `5b84251819c7a3f35ff49174fe6fdce45d9ad108`,
branch `feature/pe3-heads-up-equity`. Preflight was clean; the only modification
before invocation was the approved operational decision record. Production and
test source matched the committed baseline throughout.

Test: `genuine_public_range_equity_matches_independent_candidate_b` in
`tests/range_equity.rs`. Hero As Kh; source range Qc Qd:3.0, As Ac:10.0,
2c 3d:0.0. Assertions confirmed unchanged source weights, blocker removal of
As Ac, zero-weight exclusion and sole conditioned entry Qc Qd with probability
1.0. The genuine API was called once, with maximum one exact matchup.

Independent expectation: [Task 5C2 full oracle](pe3-task5c2-full-oracle-result.md),
source `759cb6850b6fa20ac5fe195feca5b3236f7417f5`, attempt
`c83e3eca68ca52432911624b1bd92d4f`, Candidate B oriented As Kh versus Qc Qd.
Its historical W=730541, L=975909, T=5854, N=1712304 give H2=1466936,
V2=1957672 and denominator 3424608. With conditioned probability one, those
independent ratios are the expected aggregate. No reference calculation was rerun.
The public range result exposes aggregate equity and matchup counts, **not a new
W/L/T census**.

Exact Cargo command (invoked through the existing per-user Cargo executable in
PowerShell, `& "$env:USERPROFILE\.cargo\bin\cargo.exe"`):

```text
cargo test --release --locked --test range_equity genuine_public_range_equity_matches_independent_candidate_b -- --ignored --exact --nocapture --test-threads=1
```

Recorded orchestration start: `2026-12-07 15:02:31 UTC` (19:02:31 Asia/Yerevan).
Existing compiler: rustc 1.100.1 (20ddd0171, 2026-11-25), host
`x86_64-pc-windows-msvc`, LLVM 23.1.5; Cargo 1.100.1 (3acc79c0c, 2026-11-05).
Release target had already compiled successfully during the NOT STARTED preflight;
this invocation reused the prepared target.

Captured execution output:

```text
    Finished `release` profile [optimized] target(s) in 0.08s
     Running tests\range_equity.rs (target\release\build\study-poker-engine/e6776911fa605b7f\out\range_equity-e6776911fa605b7f.exe)

running 1 test
test genuine_public_range_equity_matches_independent_candidate_b ... PE3_PUBLIC_RANGE_COMPLETE hero=As_Kh opponent=Qc_Qd compatible=1 completed=1 hero_equity=0.42835150767620706 villain_equity=0.57164849232379300 proposed_request_seconds=4.669882800 d01_mapping=UNAPPROVED
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 4.70s
```

| Check | Observed result |
|---|---|
| Execution exit status | 0 |
| Compatible positive opponents / completed exact matchups | 1 / 1 |
| Hero aggregate | 0.42835150767620706 |
| Independent Hero expectation | 1466936/3424608, f64 0.42835150767620706 |
| Opponent aggregate | 0.57164849232379300 |
| Independent opponent expectation | 1957672/3424608, f64 0.57164849232379300 |
| Absolute Hero / opponent differences from independent f64 expectations | 0.0 / 0.0 |
| Absolute conservation difference from 1.0 | 0.0 |
| Existing absolute numerical tolerance | 1e-12, unchanged |
| Direct request duration / approved D01 maximum | 4.669882800 s / 20 s |
| Attempts / retries under this authorization | 1 / 0; authorization consumed |

All prepared assertions passed: range construction/conditioning, normalized mass,
one complete matchup, finite bounded shares, independent expectations, conservation
and return before the 115-second cooperative deadline. No other genuine test,
benchmark, retired path, repeated timing or oracle execution occurred. The earlier
PE3-R3 preflight remains **NOT STARTED**, attempts 0/retries 0; it was not a failed
calculation and is not retroactively reclassified.

**D01: met for this single representative public request.** The unchanged literal
`d01_mapping=UNAPPROVED` and `proposed_request_seconds` labels predate the explicit
owner approval recorded before invocation. The approved direct clock includes
input construction/validation through API return; it excludes process startup/exit,
assertions, output and cleanup. It is not equivalent to historical supervised time.
The 4.70-second harness duration and 5.3926559-second execution-tool wall time are
different clocks, not substitute D01 measurements. One observation proves no
percentile, universal latency guarantee or other representative request's D01 result.

Actual controls were standard release Rust testing, exact test selection, one test
thread, one request/one-matchup ceiling, existing cancellation interface and
115-second cooperative deadline, complete-only assertions and no retry. No
external hard termination, memory or output cap was enforced or claimed. Process
memory, resource peaks and process-output byte volume were not measured; these
unavailable observations are not inferred from success. The owner's narrow
exception supersedes those prerequisites only for this fixture.

This establishes genuine integration for this conditioned one-opponent fixture,
not genuine multi-opponent range aggregation or unrestricted execution. D02
component profiling, D03 final conditional uncached disposition, D04 custody,
retention/recoverability and final PE3 acceptance remain open. The evidence is
retained locally in these existing tracked documents; no commit, archive, backup
or recovery verification is claimed. PE3-R4, merge and PE4 remain unauthorized.

### Post-execution ordinary verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine diff --check
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --short
```

The ordinary suite passed, exit 0: **108 passed, 0 failed, 2 ignored**. Both the
genuine public-range test and existing evaluator benchmark remained ignored;
the census passed. Formatting, Clippy, all-target compilation and whitespace
checks passed, exit 0. Source/tests, public contracts, Cargo/toolchain files,
CI, mathematical specification, accepted ADRs and approved product documents
have no diff. Only the operational decision record, this evidence record and
the active PE3 plan's status/decision cross-references changed. No paths are staged.
Remote CI for this documentation diff has not been independently verified.

Independent read-only review `/root/pe3_r3_actual_result_review` found
**Critical 0 / Important 0 / Minor 0**. It checked the actual three-document diff,
retained output, independent expectations, scope and controls; it ran no calculation
or test. Execution chronology and command outcomes were reviewed from the retained
evidence, not independently reproduced. External ChatGPT/GitHub review and owner
acceptance remain required; this recommendation does not accept PE3.

## Preserved historical acceptance evidence

The [original audit](pe3-final-acceptance.md), [5E1 READY hardening](pe3-task5e1-ready-hardening.md),
[5E3 reverse result](pe3-task5e3-reversed-b-result.md),
[5F1 public-range preparation](pe3-task5f1-public-range-harness.md) and
[5F2 NOT STARTED result](pe3-task5f2-public-range-result.md) retain the evidence.
The following counts are **historical evidence, not certification of the cleaned
implementation**. Operational decisions have since been approved as recorded in
[the owner decision update](pe3-owner-decisions-and-security-update.md).

### Count reconciliation

| View | Satisfied | Partial | Outstanding | Not applicable | Meaning |
|---|---:|---:|---:|---:|---|
| Original audit | 48 | 6 | 2 | 5 | Historical 61-row baseline |
| Reconciled historical evidence | 50 | 5 | 1 | 5 | Only row 16 OUTSTANDING -> SATISFIED and row 42 PARTIAL -> SATISFIED |
| Fully current-checkpoint certification | Undetermined | Undetermined | Undetermined | Undetermined | Scoped PE3-R3 runtime evidence does not supply full checkpoint or fresh CI certification |

The second row totals 61 and retains the original IDs and bounded evidence
meaning. All other original row classifications carry forward in that historical
view; it does not silently add new requirements or declare current operational
readiness. Row 56 cites historical CI run 47439542716 and its earlier synthetic
merge checkout, not HEAD 8030782a51364bfdf2fa4dc639ea794a23f7051e.
Current-head Windows/Linux CI and PR state were not assessed. Thus 49 other
satisfied rows plus that historical CI row explain the 50; **50 is not a claim
that all 50 have fresh current-head verification**. A reliable fully current
acceptance tally remains undetermined pending the final audit and current evidence.

### Documented closures

**Row 16:** Task 5E3 records one actual completed Qc Qd versus As Kh calculation,
source 8e4d04a8cf2a6dcb92828abc442460ae3806804f, attempt
eb99b68298b28766705513b83bebb91b. W=975909, L=730541, T=5854, N=1712304,
H2=1957672, V2=1466936. These exchange original B's W/L and doubled numerators
while retaining T/N. Actual completion was validated before historical comparison;
the separate result review passed. This meets the bounded swap requirement.
No new reverse run or independent reverse oracle is needed to close that row.

**Row 42:** Task 5E1 documents strict PID/nonce/selected-entry framing, unique
terminated READY, refusal of malformed/duplicate records, START prevention,
final capture revalidation, test-first regressions and synthetic smoke evidence.
Its final review records no outstanding findings. Task 5F1 preserves the parser
and extends selected-child binding for the range entry; static source agrees.
This closes the original parser gap. The later wrapper gate is now superseded by the owner directive.


### Historical timings, not new measurements

These numbers are retained observations from the primary audit and 5E3:

| Workload | Kernel seconds | Supervised milliseconds | Limitation |
|---|---:|---:|---|
| A1: Ac Ad / Ah As | 10.476974 | 10587 | One measured process run |
| A2: same orientation | 5.3753623 | 5431 | Repeated counts, not stable timing proof |
| B1: As Kh / Qc Qd | 6.8079724 | 6869 | One fixed-pair measurement |
| C1: 7c 6c / Ad Kh | 6.1947303 | 6259 | Another fixed identity, not a worst-case bound |
| BR: Qc Qd / As Kh | 6.1394076 | 6217 | Successful bounded reverse; not a public range request |

Kernel time includes validation, board traversal, both rankings, counters and
cooperative checks. Supervised time additionally includes child launch and exit
observation; it excludes build/preparation. Rounded harness duration and outer
Cargo duration are different clocks. None isolates validation, enumeration or
evaluator cost. No current-host benchmark, percentile, cache benefit, general
request latency or performance-target achievement is claimed.


The independent full Candidate B comparison uses distinct reference ranking and
traversal with shared card conventions; it is not a third-party or universal proof.
Unequal-weight analytic/synthetic fixtures remain evidence for aggregation;
the planned three-row public case conditions to one opponent and cannot establish
real multi-opponent aggregation. No larger range ceiling is authorized.

The historical wrapper suites each recorded 21 passed / 1 failed; they cannot be
combined into a complete pass. Their supplemental acceptance requirement is now
superseded. The original investigation-only checklist is retained solely in
[Git history](https://github.com/art-harutyunyan/the-study-poker-engine/blob/645288c0a7d4917d2b18b6e745df193c2224da4f/docs/reviews/pe3-acceptance-preparation.md); it is not an active work plan.

## Current PE3 completion checklist

- Preserve exact heads-up showdown mathematics, complete-only publication,
  blocker-conditioned range weighting and the existing explicit workload budgets.
- Retain independent oracle comparisons and the completed asymmetric swap evidence;
  preserve their source identities, limitations and consumed-attempt accounting.
- Review the completed PE3-R3 one-opponent public `range_equity` result above
  for owner acceptance. Preserve ceiling one; no larger genuine range is verified.
- Retain the met D01 criterion for this measured request under its approved direct
  boundary; assess any other applicable representative evidence separately and
  complete D02 validation, enumeration and seven-card evaluator measurements.
- Apply D03's conditional uncached eligibility and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

After independent review and owner acceptance of PE3-R3, remaining performance
and resource acceptance requires a separately authorized task under the roadmap.
This record authorizes no repeat calculation, PE3-R4 or harness rewrite.
