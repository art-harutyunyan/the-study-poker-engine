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
Actual bounded public-range verification remains pending. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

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
| Fully current-checkpoint certification | Undetermined | Undetermined | Undetermined | Undetermined | No fresh runtime or current-head CI certification is claimed |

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
- Obtain actual bounded public `range_equity` verification under a separately
  reviewed, authorized scope; source delegation and historical fixed-pair counts
  cannot substitute for a successful public request. Preserve ceiling one.
- Complete D01's host-qualified 20-second representative request comparison and
  D02's targeted validation, enumeration and seven-card evaluator measurements.
- Apply D03's conditional uncached eligibility and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

The smallest next verification task is to scope the portable, bounded public-range
verification and retained component measurements using preserved mathematical
fixtures, with exact inputs, budgets, host and evidence custody reviewed before
execution. This record authorizes no genuine calculation or harness rewrite.
