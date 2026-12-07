# PE3 operational acceptance decision record

Date: 2026-12-07 (Asia/Yerevan).
Repository: art-harutyunyan/the-study-poker-engine.
Branch: feature/pe3-heads-up-equity.
Observed source checkpoint: fcad6ecc67cfef7c36fe6b66ee07ed7f0e8c4b73.

**PROPOSED — project-owner approval pending. Documentation and decision preparation only.**

## Scope, authority and evidence

This record addresses four operational decisions. It does not repeat the PE3
audit, approve implementation, permit execution, accept PE3 or authorize PE4.
All recommendations below are **PROPOSED**, including suggested thresholds,
profiling scope, conditional dispositions and retention procedures. Descriptions
of existing requirements are distinguished from those recommendations.

The [acceptance preparation](pe3-acceptance-preparation.md) reconciles the
[historical audit](pe3-final-acceptance.md) to **50 satisfied, 5 partially
satisfied, 1 outstanding and 5 not applicable**. Current-checkpoint certification
is undetermined. This record changes neither classification nor count.

Direct decision sources are the [PE3 plan, Tasks 4–5](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[Task 4A performance strategy](pe3-task4a-performance-strategy.md), and the
[PRD performance and evidence requirements](../PRD/poker-engine-prd.md).
ADR-0004's accepted semantics and architecture do not make its later proposal
sections blanket approvals. Task 4A recommendations likewise remain proposals.
Historical runtime evidence comes from the audit and
[5E3 reversed-B result](pe3-task5e3-reversed-b-result.md); public-range limitations
come from [5F1](pe3-task5f1-public-range-harness.md),
[5F2](pe3-task5f2-public-range-result.md),
[5F2A](pe3-task5f2a-wrapper-safety.md) and
[5F2B](pe3-task5f2b-security-disposition.md), as reconciled in acceptance preparation.
Relevant implementation definitions are in [ranges](../../src/ranges.rs),
[the Rust harness](../../tests/equity_supervised.rs) and
[the Rust supervisor](../../tests/support/pe3_supervisor.rs).

The Microsoft investigation remains unresolved. Owner-reported submissions are
not a security disposition; receipts, case IDs and final determinations are not
supplied in the reconciled evidence. No false-positive conclusion is assumed.
The two submitted PowerShell scripts remain frozen. This task runs no scripts,
tests, builds, benchmarks, applications, verification executables or calculations,
and performs no security changes or equivalent execution by another mechanism.
Historical results are attributed evidence, not measurements reproduced here.

## D01 — Latency acceptance criteria

**Status: PROPOSED.**

### Existing approved requirements

PE3 requires bounded representative measurements and comparison with realistic
request costs. No approved numeric interactive latency SLO was identified in the
reviewed requirements. Existing production supervision uses a 115,000 ms
cooperative limit, 120,000 ms child hard limit, 536,870,912-byte memory trigger,
1,048,576-byte combined output allowance including 65,536-byte diagnostic reserve,
maximum monitor gap 250 ms, one calculation child and zero retries. The separate
130,000 ms outer Cargo failure guard does not extend the child limit. These are
safety controls, not user-facing latency promises or instantaneous physical caps.

### Current implementation and documented evidence

The uncached exact kernel enumerates 1,712,304 boards for one legal disjoint
heads-up pair. The public range control permits at most one compatible positive
opponent; larger required work is rejected before provider execution.

| Historical record | Kernel seconds | Supervised milliseconds |
|---|---:|---:|
| A1: Ac Ad / Ah As | 10.476974 | 10,587 |
| A2: same pair | 5.3753623 | 5,431 |
| B1: As Kh / Qc Qd | 6.8079724 | 6,869 |
| C1: 7c 6c / Ad Kh | 6.1947303 | 6,259 |
| Reversed B: Qc Qd / As Kh | 6.1394076 | 6,217 |

These are observations on historical checkpoints, not a distribution, worst-case
bound or current-checkpoint certification. A1/A2 differ by roughly 1.95 times;
load, scheduling and power were not experimentally controlled. There is no
successful actual public-range timing in the retained reviewed reports.

### Open question

What responsiveness is sufficient for the bounded offline PE3 surface, separately
from safety deadlines and future product expectations?

### Options and trade-offs

| Option | Advantages | Disadvantages |
|---|---|---|
| A. Accept successful completion within existing safety limits alone | No additional performance threshold; preserves current envelope | Could accept nearly two-minute requests; weak operational responsiveness criterion |
| B. PROPOSED 20-second maximum observed supervised duration per approved representative production request | Concrete, reviewable performance criterion with headroom over recorded observations | Engineering choice requiring owner approval; small historical sample cannot establish reliability across hosts or inputs |
| C. Establish percentile-based product SLOs before PE3 | Stronger product planning once representative demand exists | Requires workload/environment definitions and separately authorized sampling; exceeds present evidence and bounded scope |

### Recommended option and rationale

**PROPOSED: Option B**, limited to an owner-approved environment and representative
PE3 inputs. Twenty seconds is a chosen engineering budget, approximately twice
the largest supervised observation above; it is not measured capacity, a predicted
worst case or a percentile claim. Approve the criterion and workload before any
future measurement. A successful result above 20 seconds would miss this proposed
performance criterion, even below safety deadlines; it would not itself invalidate
the mathematics, expand resource limits or permit a retry.

For this proposal, supervised duration runs from immediately before child spawn
to observed child exit. It includes child startup, its validation/construction,
handshake, conditioning, exact computation, aggregation and result publication.
It excludes compilation, parent preparation/preflight, Cargo overhead and final
post-exit cleanup. Correct bounded cleanup remains a separate mandatory success
condition; exclusion from this clock does not excuse incomplete cleanup. Kernel
duration is a diagnostic submeasurement, not a substitute for request duration.

| Workload class | PROPOSED disposition |
|---|---|
| Individual hand versus hand | Apply 20 seconds to each approved representative production request; preserve all exact-result and safety checks |
| Current weighted opponent range | Apply the same criterion to the defined three-row fixture that conditions to one compatible positive opponent; actual public-path evidence is still required. Do not extrapolate to arbitrary range sizes or more than one exact matchup |
| Interactive user-facing calculations | Future product requirement, outside PE3. Product owner must define end-to-end latency, responsiveness/progress/cancellation and any percentile targets; no interactive SLO is approved here |
| Future batch analysis | Outside current execution ceiling. Separately define throughput, queue/job duration and resources; multiplying single-pair time is neither measured batch performance nor authorization |

### Risks, dependencies and acceptance impact

Host differences and uncontrolled load may invalidate comparison. No universal
hardware guarantee follows. Historical observations provide context only; the
public integration and current checkpoint remain unverified. Row 52 remains
PARTIAL until owner-approved criteria and applicable evidence are reviewed.

### Required project-owner approval

Approve or replace the proposed threshold, clock, representative inputs and
environment scope. Any subsequent measurement needs separate execution approval
after security and containment gates; this decision is not that approval.

## D02 — Minimum performance profiling scope

**Status: PROPOSED.**

### Existing approved requirements

PE3 Task 4 calls for bounded representative measurement of actual release
throughput, validation and board costs, time, memory and storage, with realistic
request/budget comparison and a reviewed cache decision. Existing run permits
are input-, checkpoint- and attempt-specific, not reusable profiling authority.

### Current implementation and documented evidence

The table in D01 covers three original pair identities, a repeat and an actual
reverse. Successful historical reports also retain peak working set, monitoring
gap, bounded capture, exit and cleanup observations. The full independent oracle
used a different implementation and separately approved reference envelope; its
timing is not production latency. Production kernel timing includes validation,
enumeration, evaluation and control overhead. Public-range kernel timing surrounds
the range call; initial range construction and READY are outside that subclock.
No measured component attribution, realistic reuse rate or cache overhead exists.

### Open question

Which missing measurements are necessary for PE3, without converting acceptance
into an optimization campaign or implicitly authorizing more full calculations?

### Options and trade-offs

| Option | Advantages | Disadvantages |
|---|---|---|
| A. Reuse historical fixed-pair measurements only | No new calculation burden | Cannot establish public-path request cost or component attribution |
| B. Reuse historical coverage, obtain the missing bounded public-path evidence, explicitly disposition component profiling | Smallest targeted evidence package; exposes rather than hides gaps | Requires security resolution, fresh permission and an owner decision on remaining component scope |
| C. Broad repeated input, profiler and cache experiments | More performance detail | Unapproved cost and execution surface; not justified as minimum PE3 work |

### Recommended option and rationale

**PROPOSED: Option B**, with the following scope; none is executed by this task.

1. Reuse A1/A2/B1/C1/reversed-B reports for existing characterization. Do not
   automatically repeat, warm up or rerun either production or oracle workloads.
2. After all security/containment gates and separate authorization, obtain the
   one defined public three-row request that conditions to one positive matchup.
   Record actual public-path and supervised time, peak sampled child working set,
   monitor gap, raw/retained bytes, exit, exact result checks, cleanup and durable
   attempt outcome. Compare against the approved D01 criterion, without deriving
   a latency distribution from a single sample.
3. Keep component-cost row 51 PARTIAL. To satisfy its existing scope as written,
   propose separately bounded validation-only, enumeration-only without ranking,
   and representative seven-card evaluator probes. Specify exact inputs, sample
   and call counts, resource budgets, timing boundaries and instrumentation
   overhead before approval. Avoid a clock around every hot evaluator call.
   Alternatively, the owner may explicitly disposition/defer this component
   expectation with a documented acceptance-scope decision. Approving the minimum
   characterization package alone does not close row 51.

**PROPOSED measurement method and evidence:** release build with locked dependencies;
full source SHA and reviewed clean status; compiler/Cargo identity, target and
build options; binary identity bound to the actual launch; Windows version,
CPU/architecture, RAM, relevant power/load conditions; exact cards, weights,
conditioning and compatible count; monotonic clock boundaries; approved limits,
attempt identity and no retries. Retain raw bounded observations and interpretation
separately. Record unavailable metadata and limitations. Theoretical evaluator
call counts are not measured component costs. Do not subtract timings from
different runs to invent attribution or infer future cache/storage savings.

Expected evidence is a source-bound request report, retained result and failure
records, timing/resource observations, comparison to the approved criterion and
an independent review. Record total attempt/evidence disk footprint separately
from captured child-output bytes and excluded build artifacts; neither output
size nor cache payload arithmetic measures total retained storage. Report kernel
and supervised throughput using actual completed board counts and their respective
durations, without treating either as isolated evaluator throughput.
Component evidence must explain methodology and overhead;
no component-specific numeric threshold is proposed without data and a need.

### Risks, dependencies and acceptance impact

Security disposition, complete mandatory synthetic containment coverage and exact
executed-byte binding precede any genuine public request. Profiling cannot replace
correctness or failure-path evidence. An owner scope change must be explicit;
this proposal does not silently waive Task 4. Optional future work includes
statistical repeatability, broad input coverage, reuse/hit-rate studies, cache
prototypes and optimization. No batch, parallelism or extra phase is authorized.
Rows 51 and 52 remain PARTIAL until their approved dispositions have evidence.

### Required project-owner approval

Approve the minimum scenarios, environment/method, component-profiling disposition
and evidence expectations. Any instrumentation, probe or calculation requires a
separately approved implementation/execution scope and bounded attempt budget.

## D03 — Disposition of the uncached implementation

**Status: PROPOSED.**

### Existing approved requirements

Accepted exact semantics and streaming architecture remain the foundation.
Task 4 requires profiling before adopting a cache and a justified identity,
orientation, provenance, reproducibility, storage and invalidation design if
one becomes necessary. No cache implementation or global precomputation is
approved. Task 4A's measure-first/defer-cache strategy is a recommendation.

### Current implementation and documented evidence

The current path computes exact results on demand without caching. Historical
fixed-pair W/L/T evidence and independent oracle/swap checks support the reviewed
mathematical path. Missing public-range execution, security and current-checkpoint
certification limit operational conclusions. Seconds of historical latency and
the one-compatible-opponent ceiling limit likely interactive and batch utility.
No measured repeated-query demand, hit rate or net cache benefit is available.

### Open question

Must caching precede PE3 acceptance, or can the existing implementation remain
eligible for acceptance once the other requirements are satisfied?

### Options and trade-offs

| Option | Advantages | Disadvantages |
|---|---|---|
| A. Require caching before PE3 | Potential repeated-query benefit | Unproven need; new correctness, integrity, invalidation, storage and failure-path work; does not accelerate unseen keys |
| B. Conditionally retain uncached implementation for PE3 eligibility | Simple exact execution/provenance path; avoids speculative infrastructure | Repeated computations retain full cost; no promise of immediate UI responses or batch scalability |
| C. Defer disposition until expanded profiling | More evidence before choosing architecture | Delays the decision; expanded work still needs explicit approval and may be unnecessary for bounded PE3 |

### Recommended option and rationale

**PROPOSED: Option B.** Caching need not be a prerequisite solely because the
implementation is uncached. Retain conditional eligibility subject to approved
latency/performance disposition, successful public integration, all safety and
evidence gates, independent review and final owner acceptance. This is not
conditional PE3 acceptance now. Reconsider caching only after actual performance
and reuse evidence demonstrates a requirement it can address; any implementation
belongs to a future explicitly authorized scope, not an authorized future phase.

### Risks, dependencies and acceptance impact

Uncached execution does not change exact arithmetic semantics; absence of a cache
does not prove correctness either. The implementation may satisfy offline PE3
while being unsuitable for a future interactive product. If approved latency or
throughput needs are missed, first profile the actual bottleneck. Cache design
becomes a candidate when repeated compatible identities and net benefit justify
it; unique-query cost may require another separately reviewed approach.

**PROPOSED conditions for any future cache review:** exact model/encoding and
orientation identity, schema/provenance compatibility, exact integer W/L/T and
board-count retention with derived equity, explicit invalidation, corrupt/truncated
record handling, atomic publication, storage/eviction bounds and independently
reviewed hit/miss behavior. Misses must preserve existing budget, deadline,
cancellation and authorization constraints without hidden computation. These are
future review recommendations, not an accepted cache contract or implementation.

Row 53 remains PARTIAL until the owner records a reviewed disposition and its
dependencies are resolved. Cache deferral cannot waive rows 38, 48, 51, 52, security
or final acceptance.

### Required project-owner approval

Approve uncached eligibility and its limitations, or require additional evidence.
Any later cache design, changed execution ceiling or optimization requires its own
explicit approval. No implementation is requested or authorized by this record.

## D04 — Evidence retention and ownership

**Status: PROPOSED.**

### Existing approved requirements

The PRD requires durable versioned verification records: source identity,
code/license/dependency provenance, precise commands/configuration, results and
quality traces, artifact hashes, human review and known limitations. Temporary
paths alone are insufficient. Large binaries/caches may remain outside Git with
a stable tracked manifest, reproducible acquisition/build instructions and a
retention policy. Third-party sources and engine-generated results remain distinct.

### Current implementation and documented evidence

Tracked reports reference local sibling evidence roots named pe3-experiment-evidence,
pe3-reference-attempt-evidence and pe3-reference-full-attempt-evidence. Modern
attempts document ledgers and consumption records; legacy 2C retains a transcript
without an equivalent modern manifest. This task has not inspected those external
roots or verified their availability, integrity, backup or recoverability. Neither
an accountable long-term custodian nor an independently recoverable archive has
been established in the reconciled evidence. Row 48 remains PARTIAL.

### Open question

Who owns reproducible recovery and review traceability, and where will accepted,
failed, blocked and uncertain attempt records survive the local workstation?

### Options and trade-offs

| Option | Advantages | Disadvantages |
|---|---|---|
| A. Store all artifacts in Git | Unified version history and discovery | Large binaries/transcripts impose repository cost; security/privacy and distribution concerns remain |
| B. Retain reports plus local paths only | Least immediate administration | Single-device loss and unclear custody; does not demonstrate durable recovery |
| C. Small tracked index plus controlled external packets and approved off-device backup | Traceability without binary repository growth; recoverability can be tested | Requires named owners, approved storage/access, manifest maintenance and recovery procedure |

### Recommended option and rationale

**PROPOSED: Option C.** The following operational details extend the existing PRD
requirements and require approval; no archive, index or transfer is created now.

- **Ownership:** owner nominates a named accountable evidence custodian and backup,
  an independent reviewer, a security-submission contact and the final acceptance
  approver. These roles are proposed, not assigned by this document.
- **Repository location:** retain existing reports; propose a future tracked
  docs/reviews/pe3-evidence-manifest.md linking immutable evidence records to source,
  task and review. Reference existing external roots without claiming recovery or
  moving/reformatting artifacts. Distinguish production, reference and legacy
  packets and explicitly record missing legacy fields.
- **Identity/integrity:** index source SHA, permitted scope, attempt ID, exact
  input/configuration, schemas, component provenance and retained artifact sizes
  and hashes. Bind the reviewed binary to actual launched bytes; source hashes
  alone do not establish this. Record approved build/acquisition instructions.
  A hash detects mismatch but does not itself establish trustworthy provenance.
- **Environment/results:** retain compiler/Cargo/target/build profile and locked
  dependencies, OS/CPU/RAM, relevant power/load conditions, clock definitions,
  UTC timestamps/local offset, resource budgets, bounded stdout/stderr, capture
  counts/truncation indicators, exits, stop reasons, cleanup, result validation
  and limitations. Preserve failed, incomplete and uncertain attempts and durable
  conservative consumption state; missing success evidence is not an unused permit.
- **Sensitive information:** retain authorization references and safe identity
  metadata, not reusable authorization tokens, credentials or unnecessary personal
  data. Review access and redaction without silently overwriting evidentiary originals.
- **Reviews/security:** retain reviewer identity, reviewed artifact/checkpoint,
  findings/severity, dispositions and remediation links. Record submission receipts,
  case IDs, submitted-artifact identity and vendor determinations for both scripts
  when available. Submission or a vendor response alone does not approve the wrapper.
- **Retention/recovery:** owner approves destination, access and duration. Propose
  no expiry/deletion while security or acceptance is unresolved; retain baseline
  packets for the active lifetime of versions depending on them, subject to longer
  holds and a separately approved disposal policy. Propose two independently
  recoverable copies, one off-device, updated after each finalized attempt, review
  or security decision. Future approved recovery checks should compare retained
  identities without regenerating calculations. No copy, quarantine restoration,
  executable launch or recovery exercise is authorized now; security restrictions
  govern whether artifacts may be accessed or transferred at all.
- **Acceptance traceability:** map original row IDs and supplemental gates to
  versioned evidence, independent review and explicit owner decisions. Record final
  accepted source and CI identities; historical counts cannot certify a new head.

### Risks, dependencies and acceptance impact

Local paths can disappear; hashes cannot recover missing data. External storage
adds access, privacy and operational obligations. Retaining blocked submissions
must respect the security freeze and any investigation hold. Reproducible build
instructions do not prove byte-identical rebuilds or recoverability. Acceptance
requires evidence of the adopted retention approach and review, not this proposal
alone; row 48 remains PARTIAL until those obligations are fulfilled.

### Required project-owner approval

Nominate owners; approve destination/access, packet/manifest requirements,
retention duration and recovery procedure. Any future transfers, artifact access
or recovery actions need applicable security permission and separately scoped
authorization. No currently frozen artifact is changed or restored.

## Approval record and remaining gates

| Decision | Status | Required owner disposition |
|---|---|---|
| D01 | PROPOSED | Latency criterion, clock, inputs and environment |
| D02 | PROPOSED | Minimum measurement scope and explicit component-cost disposition |
| D03 | PROPOSED | Conditional uncached eligibility and reconsideration conditions |
| D04 | PROPOSED | Named custody, retention/access/storage and recovery approach |

No decision takes effect until explicitly approved. Approval of a decision is
separate from implementation permission, calculation permission and final acceptance.

The remaining PE3 gates are unchanged: appropriate security disposition; complete
mandatory synthetic process-tree coverage with no unexplained blocked/skipped
cases; atomic attempt/evidence creation, bounded capture, cleanup and conservative
consumption; exact executed-byte binding; clean reviewed committed checkpoint;
independent review without unresolved Critical/Important findings; separately
authorized successful public-range integration; the owner-dispositioned performance,
latency/cache and retention evidence; current-checkpoint quality/CI evidence and
explicit final owner acceptance. Current certification remains undetermined.
PE3 is not complete; PE4 remains unauthorized.

## Review and final working-tree record

This is a static documentation review. No runtime evidence was generated and no
security finding was resolved. Only this document is created; existing acceptance
records, source, CI and frozen scripts remain unchanged.

Independent static reviewer: pe3_operational_decision_review. Review found no
material findings and no unresolved Critical or Important findings for this
documentation scope. It did not certify source, runtime safety or acceptance.
The final editorial clarification separates retained disk footprint from output
capture and makes throughput denominators explicit; it introduces no execution.

Final read-only Git inspection: HEAD and branch match the checkpoint above;
the only working-tree entry is the untracked
docs/reviews/pe3-operational-acceptance-decisions.md. Tracked diff is empty.
Git reported permission warnings reading the user's global ignore file; no
configuration was changed. No external evidence availability or remote CI was
verified. Nothing was staged, committed, pushed, merged or deployed.
