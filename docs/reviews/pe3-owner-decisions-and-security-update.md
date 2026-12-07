# PE3 owner decisions and historical security update

Original review: 2026-12-07, source `8d00fec89cf55c22f00f58cef46f64de745d3ac0`.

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

## 4. Approved operational decisions

### D01 — APPROVED: bounded offline latency criterion

Arthur adopts the **20-second maximum observed supervised duration** criterion
for the defined bounded offline PE3 representative requests in the operational
record. Preserve its workload and environment qualifications: individual approved
fixed-pair requests and the defined three-row weighted fixture conditioning to
one compatible positive opponent, not arbitrary larger ranges.

The clock starts immediately before calculation-child spawn and ends at observed
child exit. It includes child startup, validation/construction, handshake,
conditioning, exact computation, aggregation and result publication. It excludes
compilation, parent preparation/preflight, Cargo overhead and final post-exit
cleanup. Correct bounded cleanup and valid complete results remain mandatory
separate success conditions. Kernel timing is diagnostic, not this criterion.

This is not an interactive product SLO, percentile claim or universal hardware
guarantee. Existing historical timings are context, not current achievement of
the criterion. More than 20 seconds is a performance-criterion miss even if below
safety deadlines; it grants no retry or larger budget. Approval authorizes no
measurement, repetition or execution and changes no safety limits.

### D02 — APPROVED: targeted profiling with component requirements retained

Arthur adopts targeted profiling and explicitly retains **input validation,
board enumeration and seven-card evaluator costs** within PE3 acceptance.
No waiver or silent deferral outside PE3 applies. This decision selects the
retain-and-measure branch of the earlier proposal; its alternative suggestion
of deferring component expectations is not adopted.

Existing historical fixed-pair characterization may be reused as evidence within
its limitations. Public-path timing and component attribution remain missing.
Instrumentation, exact scenarios, sample/call counts, resource budgets and all
execution require separate approval. Unrelated-run timing subtraction and
theoretical call counts do not become measured component costs.

### D03 — APPROVED: conditional uncached eligibility

Arthur retains the uncached implementation as conditionally eligible for eventual
PE3 acceptance and defers caching until justified by performance and reuse evidence.
Eligibility depends on the other acceptance requirements; it is not acceptance
now. No cache implementation, larger workload, increased ceiling, additional poker
functionality or future phase is authorized. Future caching still needs its own
reviewed design and explicit approval.

### D04 — APPROVED IN PRINCIPLE: custody and recoverability approach

Arthur adopts in principle the proposed evidence custody, tracked manifests,
external retention and recoverability approach. Responsibilities discussed with
the owner are recorded as follows, without asserting completed operational setup:

| Responsibility | Discussed role/location |
|---|---|
| Primary evidence custody | Arthur |
| Implementation and evidence preparation | Codex, within separately authorized tasks |
| Independent review | ChatGPT and separate reviewers where applicable |
| Final acceptance authority | Arthur |
| Tracked documentation and manifests | GitHub; storage location, not a substitute for a human custodian |

This is approval in principle only. No archive, transfer, manifest addition,
storage change or recovery operation is authorized by it or this task.

## 5. Remaining operational decisions

D04 still needs an external backup destination, backup custodian, access
arrangements, final retention details and recovery verification. No backup is
claimed to exist and no recovery has been demonstrated. The discussed roles do
not finalize unresolved assignments or storage details. The existing durable
provenance requirements and incomplete legacy/external-artifact evidence in the
operational record remain applicable; none was independently checked here.

D01 still needs applicable measured request evidence on an approved environment.
D02 still needs separately approved instrumentation/scenarios/counts/budgets and
actual component evidence. D03 does not resolve those dependencies. Any remaining
measurement design is a future proposal until expressly approved, not a new
permission inferred from these decisions.


## Historical evidence classification and provenance

The owner reported independent ChatGPT GitHub static review of
`fcad6ecc67cfef7c36fe6b66ee07ed7f0e8c4b73` and
`8d00fec89cf55c22f00f58cef46f64de745d3ac0`: Critical 0 / Important 0,
and successful CI for the then-reviewed checkpoint. These were attributed owner
reports, without a workflow/run ID, not fresh inspection or current CI evidence.
The original document's independent static review recorded Critical 0 /
Important 0 / Minor 0; it was not runtime or final acceptance certification.

Owner-supplied screenshot accounts reported favorable file scans for both former
PowerShell scripts, with final determinations Pending, and a successful local
Defender intelligence update. They did not establish a final false-positive or
runtime-safety determination. Historical detections and the incomplete wrapper
suites (each 21 passed / 1 failed) remain failures/incomplete evidence, not passed
gates. No new security determination is claimed. The owner has discontinued this
investigation direction and its supplemental gates; no Microsoft follow-up,
Windows wrapper remediation, byte binding or T01 work is an active requirement.
Detailed historical investigation observations and timestamps remain recoverable
in [the original record](https://github.com/art-harutyunyan/the-study-poker-engine/blob/645288c0a7d4917d2b18b6e745df193c2224da4f/docs/reviews/pe3-owner-decisions-and-security-update.md).

The historical acceptance reconciliation remains **50 satisfied, 5 partial,
1 outstanding, 5 not applicable**. It does not certify the cleaned implementation.
Rows 38 (actual public integration), 48 (recoverable evidence), 51 (components),
52 (request cost) and 53 (performance/cache evidence) remained partial; final owner
acceptance remained outstanding. D01-D03 resolve decisions but do not create their
dependent evidence. D04 storage/access/backup/recovery details remain unresolved.
No new measurement, historical evidence rehash, external artifact handling,
security query or endpoint-protection change accompanies this documentation update.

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
