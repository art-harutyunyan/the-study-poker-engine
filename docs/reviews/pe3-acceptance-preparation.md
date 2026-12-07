# PE3 acceptance preparation — non-executing review

Date: 2026-12-07, Asia/Yerevan.
Repository: art-harutyunyan/the-study-poker-engine.
Branch: feature/pe3-heads-up-equity.
Observed HEAD: 8030782a51364bfdf2fa4dc639ea794a23f7051e.

## 1. Executive summary

**PE3 is not complete or finally accepted. Runtime verification remains blocked.**
Continued, separately scoped documentation work is possible.

Later evidence closes two gaps in the historical acceptance matrix: actual full
asymmetric player swap (row 16) and strict production READY framing (row 42).
The original 61-row historical-evidence reconciliation is therefore **50 satisfied,
5 partially satisfied, 1 outstanding and 5 not applicable**, subject to the
current-CI qualification below. This is not a new all-gates verification.

The successful public real-range result is still absent. Security disposition,
the complete external-wrapper synthetic suite and exact executed-byte binding
remain open. Performance/latency/cache and evidence-retention decisions remain
unrecorded or incomplete. The owner reports submitting both scripts to Microsoft;
no final determination for either submission is supplied.

Only this document is created. No tests, builds, benchmarks, application
processes, scripts, equivalent synthetic commands, calculations, dependency
operations or executable verification tools were run. No security configuration
or submitted script was changed, restored, relocated, regenerated or replaced.
No quarantine retrieval, stage, commit, push, reset, clean, merge or deployment
was performed. Read-only repository inspection and this documentation edit are
the entire scope. The checklist below is a future plan; none of it was executed.

## 2. Acceptance baseline and subsequent evidence

### Evidence reviewed

Primary baseline: [original final acceptance audit](pe3-final-acceptance.md),
dated 2026-12-06 at source 11e9eb4d42a46043257543c0fdd6f9973aa26937.
It remains unchanged as the historical record.

Directly relevant requirements and evidence:

- Root AGENTS.md; [PE3 plan](../plans/pe3-equity-plan.md), especially Tasks 4–5;
  [ADR-0004](../decisions/ADR-0004-equity-semantics.md); relevant PE3 performance,
  architecture and acceptance passages in the [roadmap](../plans/implementation-roadmap.md),
  [architecture](../architecture/technical-architecture.md) and [PRD](../PRD/poker-engine-prd.md).
- [4A performance/cache strategy](pe3-task4a-performance-strategy.md) and the
  A1/A2/B1/C1 measurement records reproduced and assessed in the primary audit.
- [5E1 READY hardening](pe3-task5e1-ready-hardening.md),
  [5E2 reverse preparation](pe3-task5e2-reversed-b-preparation.md),
  [5E3 actual reverse result](pe3-task5e3-reversed-b-result.md).
- [5F1 public-range harness](pe3-task5f1-public-range-harness.md),
  [5F2 NOT STARTED](pe3-task5f2-public-range-result.md),
  [5F2A wrapper safety](pe3-task5f2a-wrapper-safety.md),
  [5F2B security disposition](pe3-task5f2b-security-disposition.md).
- Static relevant definitions in [ranges](../../src/ranges.rs),
  [Rust harness](../../tests/equity_supervised.rs) and
  [Rust supervisor](../../tests/support/pe3_supervisor.rs): public exact-provider
  delegation, ceiling one, complete publication, strict READY and result validation.

Historical measurements, prior test counts, artifact hashes and earlier reviews
are attributed to those documents. They were not reproduced, rehashed or promoted
to fresh runtime verification here. No submitted-script execution or restoration
was necessary to assess the documented blocker.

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

Supplemental security/wrapper/byte-binding gates are tracked separately below;
they do not silently increase the original denominator. Their incompleteness
also prevents a final readiness inference from the reconciled counts.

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
This closes the original parser gap, not the newer external-wrapper safety gate.

## 3. Requirement-by-requirement gap analysis

Categories are the owner's requested work classifications, not new acceptance
statuses: S = satisfied by existing documented evidence; D = documentation alone;
I = future implementation; V = future execution/verification; B = Microsoft
security investigation blocks the work; O = project-owner decision.
Multiple categories identify separate parts of one unresolved requirement.

| Original ID / requirement | Current evidence status | Category | Supporting repository evidence | Missing evidence/work | Proposed next action | Dependencies/blockers |
|---|---|---|---|---|---|---|
| 16 Actual completed asymmetric player swap | SATISFIED; formerly outstanding | S | 5E2 preparation and 5E3 actual reverse result above | None for this bounded requirement | Carry the documented closure into the eventual new audit; preserve old audit | Preserve provenance and consumed historical allowance; no rerun |
| 38 Successful public real-range integration | PARTIALLY SATISFIED | B, V | 5F1 dedicated public API bridge and fixed input; 5F2 explicitly NOT STARTED; 5F2A/B blockers | No successful actual range result, completion/cleanup record or actual range timing | After all supplemental gates, seek separate approval for one exact authorized public-range run | Both security dispositions, complete synthetic suite, byte binding, review, clean preflight and fresh execution approval |
| 42 Strict production READY framing | SATISFIED; formerly partial | S | 5E1 source/regression/smoke review; 5F1 preservation; current Rust parser definition | None for original framing requirement | Record bounded closure, without treating it as wrapper clearance | No authority to execute submitted scripts or synthetic workloads |
| 48 Long-term recoverable evidence ownership | PARTIALLY SATISFIED | D, O; V for recovery proof | Original audit local manifests; 5E3 retention limitation; 5F2B | Accountable custodian, approved backup destination/access/retention, recovery procedure and evidence are not established | Draft owner decision and custody/recovery policy using existing manifests; separately authorize any transfer/recovery demonstration | Owner operational decisions; documentation does not prove an actual recoverable backup |
| 51 Separate validation/board/evaluator costs | PARTIALLY SATISFIED | V, O; I if instrumentation is needed | PE3 plan Task 4; 4A definitions; original audit whole-kernel measurements; 5E3 timing | Component attribution remains unmeasured | Preserve the measurement gap; owner decides a bounded profiling task or formally records any acceptance-scope disposition | Security release and separate measurement/implementation approval; no subtraction of unrelated timings |
| 52 Real request cost versus latency budget | PARTIALLY SATISFIED | D, O, B, V | 4A; audit row 52; 5F1 path; 5F2 absent execution | Approved representative request/clock/target and actual public-range latency comparison | Specify workload and proposed acceptance fields now; obtain owner targets, then separately approved applicable measurements | Row 38 blockers; no latency target or new run allowance is implied |
| 53 Reviewed cache/performance disposition | PARTIALLY SATISFIED | D, O; V only if decision requires new data | 4A explicitly proposed, uncached/defer-cache recommendation; audit and 5E3 caveats | Explicit owner disposition/reuse rationale and treatment of remaining performance gaps | Prepare a decision record recommending uncached operation pending demonstrated need; do not implement a cache | Owner approval; any new evidence acquisition separately scoped; recommendations are not accepted decisions |
| 58 Owner final acceptance / phase gate | OUTSTANDING | O | Original audit and all subsequent reports reserve acceptance | Explicit owner decision on completed evidence and any formally recorded gap disposition | Present a new final audit only after remaining gates; await owner decision | No automatic acceptance, merge or PE4 authorization |

Documentation can establish decisions, terminology, policy, evidence indexing and
proposed measurement scope. It cannot make an unmeasured component measured,
prove a backup restore, clear a security detection or create a successful range
result. Any deferral/amendment of an existing acceptance expectation must be an
explicit owner disposition, not a status change manufactured by this report.

### Supplemental gates and freshness

These labels are local tracking labels, not extra rows in the original 61.

| Label | Status/category | Evidence | Missing work / proposed next action | Dependencies |
|---|---|---|---|---|
| SEC | BLOCKED / B, O, D | 5F2A/B; current owner reports both files submitted | Record both case IDs, submitted identities, receipts, final determinations, scope and remediation; no clearance supplied | Microsoft response plus owner/security disposition |
| WRAP | Incomplete / B, V | 5F2A full and selected suites each 21 passed / 1 failed; first blocked case excluded from final selected suite | Full final process-tree suite, including root exits before descendants and child/grandchild creation, with no unexplained skip/block | Explicit post-security resumption and approved protected environment |
| BYTE | Open / D, O; I/V if needed | 5F2B engineering risk: candidate path is hashed, Cargo is invoked | Specify and demonstrate how actual launched parent bytes are bound to approved bytes, including rebuild/artifact-selection risks | Separate design/remediation authorization; source snapshots alone do not close it |
| CI-56 | Current-head freshness undetermined / V | Original row 56 historical CI; later reports do not establish this head's CI | Obtain current exact-head CI/PR evidence in a separately permitted review; any missing build/test run awaits release of the freeze | Do not launch workflows or infer current status from old successful CI |
| FINAL-REVIEW | Future final audit/review pending / D, O | Historical audit and task-specific reviews | Reconcile all original IDs plus these gates in the final candidate's independent review | Does not erase already completed historical row 57 review; no final approval now |

## 4. Microsoft security blockers and the current freeze

The owner's current instruction supersedes the historical 5F2B observation that
no submission had yet been made: **both scripts are now owner-reported submitted**.
No submission IDs, receipts, final determinations or remediation instructions
were provided in this task. Submission itself is not a security disposition.

The affected files are pe3-public-range-once.ps1 and
pe3-public-range-wrapper-tests.ps1. Neither may be executed, changed, renamed,
relocated, restored, regenerated or replaced until the owner explicitly authorizes
that action following security resolution. Equivalent workloads through another
shell, runtime or mechanism are also prohibited. No dependency updates, builds,
tests, application processes, benchmarks, synthetic workloads or real-range
calculation are permitted by the current task. Quarantined material must not be
retrieved. Missing files would be a blocker, not permission to restore them.

Retained 5F2A/B evidence records Defender event ID 1116, records 14703 and 14716,
detection !#SLF:CMD_HSTR:General.ML.B. Command-line fields were truncated.
One scenario failed CreateProcess with Win32 error 5; the later selected suite
did not establish the required descendant PID handshakes. Earlier successful
handshakes are evidence for those runs, not a passing final suite. These are
historical findings, not event-log queries or recreated commands in this task.
No false-positive determination or maliciousness conclusion is assumed.

The Rust supervisor's child Job/protocol/resources and the external wrapper's
Cargo-tree/capture/evidence/accounting responsibilities are separate. The strict
READY fix, prior Cargo pass or historical CI cannot clear external-wrapper runtime
or security concerns. A favorable file verdict must be assessed for coverage of
the submitted versions and intended execution paths, including generated behavior.

## 5. Performance and operational readiness findings

### Preserve accepted scope; distinguish proposals

ADR-0004 sections 1–2 accept exact preflop HU semantics/architecture; later
proposals are not self-executing approvals. Subsequent task reports record their
own bounded permissions and results. The public range ceiling remains one exact
matchup. No cache, batching, Monte Carlo, parallelism, global matrix, multiway,
new runtime budget or performance target is adopted here.

The production envelope remains cooperative 115000 ms, child hard 120000 ms,
536870912-byte memory trigger, 1048576-byte combined output including 65536-byte
reserve, 250 ms maximum monitor gap, one calculation child and zero retries.
These are stop-trigger constraints, not an interactive latency SLA or an
instantaneous physical memory ceiling. Prior per-attempt authorization is not
permission for another attempt; the unconsumed 5F2 allowance also does not
override its failed gates or the current explicit freeze.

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

**Component profiling (51):** The phase plan includes validation/board costs;
4A also explicitly leaves evaluator/enumeration-only probes unmeasured and
separately scoped. Preserve the gap. A documentation decision can define the
needed attribution or formally dispose of scope; it is not measurement evidence.

**Latency (52):** No approved numeric request-latency target was found in the
directly relevant evidence. Recommendation only: ask the owner to specify the
supported request, execution host, timing boundary, target/statistic and required
sample evidence before comparing results. Build/startup/conditioning inclusion
must be explicit. Any repeat/sample count would need separate authorization;
none is proposed as a current run allowance.

**Weighted ranges (33/35/38/39):** Unequal-weight analytic/synthetic arithmetic
and rejection-before-work evidence remain documented. Source delegates to real
exact_equity, but static delegation is not a successful public call. The prepared
three-row case conditions to Qc Qd probability one and can close only the bounded
single-opponent integration gate. It cannot prove real multi-opponent aggregation
or justify increasing the ceiling; original row 39 remains not applicable.

**Cache (53/54):** No implemented cache or adopted cache decision is evidenced.
Recommend retaining uncached operation pending an explicit owner decision.
Do not describe absent-cache tests as missing implemented-feature correctness,
or mark the performance decision satisfied merely because no cache exists.
If a future cache is separately approved, 4A already identifies identity,
orientation, exact counts/provenance, schema/invalidation, corruption, atomic
publication, bounded storage, miss/control and no-hidden-computation concerns.
Those remain conditional design recommendations, not new implementation here.

**Retention (47/48):** Local hashes/manifests and tracked reports support bounded
historical provenance. They do not prove off-machine custody, durable recovery
or a successful restore. Documentation can name a custodian, approved destination,
retention/access policy and recovery method. Physical transfer/recovery evidence
requires a separately authorized operational activity, not a fictitious document
sign-off. No external artifact or backup was accessed or changed here.

**Executable bytes:** A source snapshot establishes relevant source consistency.
It does not itself prove that Cargo executed the exact preflight-hashed candidate
file. 5F2B's binding concern remains a future design/verification gate. If closing
it needs code or an invocation-path change, obtain explicit approval; do not
modify the submitted scripts or substitute a direct invocation now.

**Independent verification:** The original audit's complete authored independent
B comparison remains bounded evidence for row 22, with a distinct ranking/traversal
and shared card conventions. It is not a third-party oracle or universal proof.
5E3 adds the required actual swap. No new oracle/reverse run is justified merely
to restate those closures. Future public-range evidence needs its own actual
result/process validation and separate independent evidence review.

## 6. Decisions requiring project-owner approval

All entries below are pending decisions, not approvals granted by this document.

| Decision | Documentation that can be prepared without execution | Boundary requiring explicit approval |
|---|---|---|
| D1 Security disposition | Record both submission IDs, exact submitted identities, responses and unresolved questions when supplied | Accept applicable security disposition and explicitly permit any resumption; a vendor receipt alone is insufficient |
| D2 Remediation and byte binding | Describe the missing guarantee and compare designs statically | Authorize any code/script/configuration/invocation change after security resolution; no replacement workaround |
| D3 Performance acceptance | Draft supported one-opponent workload, clocks and owner target fields | Owner selects targets and component-profiling scope; any implementation/measurement task needs separate approval |
| D4 Cache disposition | Proposed record: remain uncached pending demonstrated need, with current limitations retained | Owner accepts or rejects that recommendation; no automatic cache development or larger workload |
| D5 Evidence custody | Draft accountable owner, approved storage/access, retention, manifests and recovery procedure | Owner approves custody/destination; transfer, recovery exercise or external disclosure is separately authorized |
| D6 Final acceptance | Prepare evidence-indexed gap dispositions and final audit questions | Owner alone accepts PE3 after gates; this does not authorize PE4, merge or deployment |

Documentation-only preparation can clarify these items now. It cannot silently
waive approved requirements. No numeric SLO, profiling exemption, retention period,
cache size, new benchmark quota or changed resource limit is introduced.

## 7. Ordered post-security verification checklist — not executed

Labels: **OWNER** = explicit project-owner authorization/decision; **REVIEW** =
non-executing review under its approved scope; **VERIFY** = routine verification
only after the owner has explicitly released the current execution freeze for
that named activity. VERIFY never implies permission to calculate real equity.

1. **REVIEW / OWNER:** Obtain Microsoft's final determinations for both
   submissions. Match submitted versions/identities and assess intended paths
   and generated behavior. Review required remediation and residual concerns.
   Record the owner's security disposition; keep blocked if either case is open,
   incomplete or inapplicable.
2. **OWNER:** Explicitly approve the protected environment and bounded scope for
   resuming verification. This permission must name allowed scripts/tools/builds/
   tests; security resolution alone does not revoke the current prohibition.
   Do not disable protections, add exclusions, restore quarantine or use an
   equivalent alternate workload as a workaround.
3. **REVIEW / OWNER:** Settle D2–D5 and applicable performance criteria before
   measuring. If remediation or executable binding needs implementation, authorize
   a separate preparation task. Submitted scripts remain frozen until explicit
   permission following security resolution; no automatic edits or restoration.
4. **OWNER / REVIEW:** Complete only approved remediation, with its required
   test-first and independent review workflow. Authorize any commit separately
   and establish a reviewed clean committed source checkpoint. Retain the exact
   approved command and workload, or explicitly approve a changed path.
5. **VERIFY:** Under that permission, identify the actual compiler/host/build
   inputs and prepare approved artifacts without selecting real experiments.
   Establish actual launched-executable byte binding, record hashes and protect
   against stale/rebuilt/different artifacts. Check exact source/branch/origin
   and clean status including untracked files.
6. **VERIFY:** Complete the entire approved synthetic suite: exclusive directory/
   marker creation, concurrent creators, reparse/rename rejection, success/nonzero
   exit, descendants/grandchildren and inherited pipes, root exit before
   descendants, deadline, post-launch exception, capture/overflow/reader failure,
   bounded shutdown, orphan/unconfirmed-cleanup rejection and conservative
   interrupted consumption. Require actual generation identities and cleanup,
   numeric exits and bounded complete evidence. No mandatory skipped or blocked
   case can be counted as passing; a new detection means stop and report.
7. **VERIFY / REVIEW:** Complete the permitted ordinary regression/fmt/lint/check
   gates and obtain relevant exact-checkpoint Windows/Linux CI evidence without
   broad ignored selection. Separate review must resolve every Critical/Important
   finding, including runtime and byte-binding gaps. Historical CI is not current
   CI evidence. Any code change after review requires the applicable renewed gate.
8. **OWNER:** Only after those prerequisites, obtain fresh explicit authorization
   for one public real-range parent invocation and one child, zero retries, the
   exact source/input/command, unchanged limits and durable evidence/accounting.
   Do not reuse earlier allowances or infer permission from this checklist.
9. **VERIFY, only within step 8:** Perform the authorized one-opponent calculation
   through public range_equity, not the child directly. Validate complete actual
   result/process/cleanup first, then historical B comparison under the existing
   1e-12 range policy. Record compatible/completed counts, actual equities, kernel/
   supervised clocks and resource observations. The public aggregate does not
   expose W/L/T counters. Failure/uncertainty means preserve evidence, no retry.
10. **VERIFY / OWNER:** Compare only applicable measured request costs to the
    predeclared criteria. One approved result does not establish a latency
    distribution or component profile. Any extra measurement, repeat or
    instrumentation requires separate authorization; do not add it to step 8.
11. **REVIEW / authorized operations:** Retain source/binary/input/attempt identities,
    full bounded output, exit/cleanup and consumption records, failed outcomes
    and manifests. Establish approved custody and recovery evidence without
    overwriting history. Run only the permitted post-run ordinary gates and
    obtain separate independent actual-result/evidence review.
12. **REVIEW:** Produce a new final PE3 audit against the candidate checkpoint:
    all original IDs, supplemental security/byte-binding gates, current CI,
    performance decisions, retention and limitations. Preserve the old audit.
13. **OWNER / REVIEW:** Authorize any final documentation commit separately and
    establish the clean reviewed delivery checkpoint with its evidence links.
    Obtain the explicit PE3 acceptance decision. PE4 and all other phases remain
    separately unauthorized even if PE3 is accepted.

The prepared case remains As Kh versus source Qc Qd weight 3.0, As Ac weight
10.0 and 2c 3d weight 0.0, conditioned Qc Qd probability one, max=1. This
description is not an execution command, token or new attempt allowance.

## 8. Recommended next controlled task

**Propose an owner-reviewed, documentation-only PE3 operational acceptance
decision record.** Use existing evidence to resolve or explicitly leave open
D3–D5: component-profile scope, request/latency acceptance definition, uncached
disposition and accountable retention/recovery policy. Add both Microsoft case
identities and responses only when the owner supplies them; do not infer a
vendor decision or submit anything again.

That proposed task should retain the complete execution/script freeze, touch
only separately authorized documentation, and mark every recommendation pending
owner approval. It can make the next post-security task precise without
performing it. No new task or artifact beyond this file was started here.

## 9. Final readiness and delivery state

| Area | Assessment |
|---|---|
| Continued documentation work | READY for separately authorized static/documentation tasks and owner decisions |
| Runtime verification | BLOCKED by unresolved security investigation and explicit execution freeze; complete suite and byte binding still open |
| Final PE3 acceptance | NOT READY: row 38, rows 48/51/52/53, supplemental gates, current evidence freshness and owner row 58 remain |
| PE4 | UNAUTHORIZED; no planning or implementation performed |

Separate read-only assessor pe3_acceptance_reconciliation reviewed the original
matrix and subsequent reports, independently confirmed the 16/42 closures and
50/5/1/5 historical tally, and flagged current-head CI freshness. It ran no
tests, builds, scripts, applications, workloads or verification tools and made
no writes. Its assessment is static, not a final runtime or PE3 approval.
It also read this preparation document and found no substantive corrections needed.

Initial Git status was clean. Only this new document is authorized and created:

    ?? docs/reviews/pe3-acceptance-preparation.md

The old audit, source, tests, submitted scripts, configuration, dependencies and
other documentation remain untouched. No tests/builds, lints, executable
verification or benchmark commands were used to check this document; review
consisted of reading it and read-only Git scope inspection. Existing unrelated
work would be preserved; none was reported at initial inspection.

Stop here for project-owner review. **No final PE3 approval or execution
authorization is granted.**
