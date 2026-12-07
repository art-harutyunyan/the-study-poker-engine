# PE3 operational acceptance decision record

Original proposals: 2026-12-07, source `fcad6ecc67cfef7c36fe6b66ee07ed7f0e8c4b73`.
Arthur subsequently approved D01-D03 and D04 in principle, as recorded in
[the owner update](pe3-owner-decisions-and-security-update.md). The decisions below
supersede the earlier proposal statuses; they do not supply missing measurements.

## PE3 final acceptance and CLI exception - 2026-12-07

Arthur Harutyunyan's PE3-CLI instruction records final scoped PE3 acceptance and
PR #5 merger at `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`. D01-D04 below retain
their accepted scope. The [dated owner record](pe3-final-acceptance.md#pe3-cli-owner-acceptance-and-developer-utility---2026-12-07)
closes only final requirement 58 and documents the separately authorized CLI
policy: one release-mode exact matchup per manual invocation, existing 115-second
cooperative deadline/cancellation, complete results only and no retry or external
supervision requirement. No hard-kill/memory/output guarantee or interactive
cancellation is claimed. Codex may perform only one Candidate B smoke run during
implementation; the owner-controlled manual policy is not unlimited agent-run
authorization. The CLI's direct API timing is distinct from D01. Prior pending
phase-acceptance text below is historical; new CLI acceptance and PE4 authorization
remain separate. No product architecture, mathematical or range-limit change.

## PE3-R5 final scoped operational dispositions - 2026-12-07

Authority: Arthur Harutyunyan's **PE3-R5 — Final Equity Engine Acceptance**
instruction, reviewed baseline `6029c26fc43b913aaf45c345587068b0aa4c3881`.
These explicit decisions supersede conflicting earlier pending-decision text
below; they neither rewrite historical outcomes nor grant final phase acceptance.

| Decision | Owner-approved disposition |
|---|---|
| D01 | Accepted within bounded PE3 scope. Reuse A1 10.587 s, A2 5.431 s, B1 6.869 s, C1 6.259 s and BR 6.217 s on their original supervised clock, plus PE3-R3 4.669882800 s on its approved direct-request clock. All are below 20 s; clocks are not equivalent and the earlier experiments did not predeclare the later criterion. No universal/percentile or larger-range guarantee. |
| D02 | Accepted after confirming the retained PE3-R4 output, workload definitions, source hashes, release settings and cooperative budgets. Four 1,000-batch validation phases, 32,768 generated boards and 54,000 evaluator calls were measured once; include documented loop/check/assertion overhead, hot-input/prefix bias and incomplete internal-path isolation. No full-request attribution or repeat required. |
| D03 | **UNCACHED ACCEPTABLE WITHIN APPROVED PE3 SCOPE.** No cache/table/optimization is required. Applies only to at most one compatible positive opponent; no larger-range, repeated solver, CFR or tournament-throughput feasibility is established. |
| D04 | Revised proportionate policy below; tracked-evidence read-back supports recommending satisfaction under that policy, not under superseded external-backup requirements. |

### D04 approved policy and verification boundary

- Primary custodian and final acceptance authority: **Arthur Harutyunyan**.
  Codex prepares authorized evidence; ChatGPT/authorized reviewers independently
  review it. The existing private GitHub repository is the primary durable store;
  the local repository is an additional working copy, not a certified backup.
- Retain required source revisions, specifications/ADRs, mathematical tests,
  independent derivations, actual execution/measurement transcripts, fixtures,
  counts/controls, timing definitions/limitations, verification/review records and
  owner decisions throughout the project's lifetime unless the owner explicitly
  revises retention. Use existing access permissions; no permissions change.
- An independent backup is recommended, **not a PE3 acceptance prerequisite**.
  No dedicated backup custodian or external destination is required by the revised
  policy. Their previous pending requirements are superseded, not fulfilled.
- Historical external logs, permits and consumed markers are supplemental where
  committed records sufficiently support material claims. Keep references/hashes;
  no external artifact was deleted or asserted accessible/intact/recoverable.
  A materially unsupported claim would still be a gap; a summary alone is not
  automatically equivalent to the underlying record.
- The R5 tracked-evidence read-back verified committed objects and material
  transcripts independently of working-tree edits, with GitHub retrieval checks.
  Exact scope/results are in [final acceptance](pe3-final-acceptance.md#pe3-r5-current-checkpoint-assessment---2026-12-07).
  This is retrieval/content verification, **not** disaster recovery, full backup
  restoration or historical external-file recovery certification. No archive,
  backup infrastructure, external backup or automated recovery was created.

Disposition: **D04 SATISFIED UNDER REVISED PE3 POLICY**, recommended on the verified
committed evidence. This task's new decision/acceptance edits are still local and
must pass the later authorized commit, external review, CI and owner gate before
final PE3 acceptance. No more measurement/calculation, merge or PE4 is authorized.

### Historical operational context

Earlier R3/R4 approval boundaries, recommendations and pending owner decisions
below describe their original checkpoints. The scoped exceptions remain narrow;
R5 accepts their retained evidence and revises D04 explicitly, not retrospectively.

## PE3-R4 bounded component measurement scope - 2026-12-07

The owner authorized D01 evidence consolidation, D02 small sequential component
measurements, a scoped D03 recommendation and D04 retention assessment. Baseline
`890f8fe3c6bbfe0d946d3b5bee68fc5c44583dce` matched the clean checkout. GitHub
confirmed CI run [47851156695](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47851156695)
completed successfully, with both existing platform jobs successful. No CI change
or alternative environment investigation is required.

Exact workloads selected and recorded **before measurement** for the ignored
unit entry `equity::tests::pe3_r4_component_costs`:

- Validation: four sequential phases of 1,000 batches each (4,000 measured
  batches total). Each card/combo batch parses eight cards and constructs four
  combos from the PE3-R3 fixture; each range-construction batch validates the
  three source weights; each conditioning batch filters/normalizes that source;
  each exact-preflight batch makes two public calls, overlap rejection followed
  by pre-cancelled disjoint-hole rejection with zero completed boards.
- Enumeration: 32,768 boards from the production `LegalBoards` iterator, As Kh
  versus Qc Qd exclusions, deterministic lexicographic prefix. Iterator setup is
  outside the measured loop; no ranking or board collection is performed.
- Evaluator: 54,000 calls to production `evaluate_best`, round-robin over nine
  distinct seven-card hands (6,000 each), spanning the nine hand categories.
  Input parsing is setup, outside evaluator timing. No warmup or retry.

The four validation phases share one 20-second cooperative deadline; enumeration
and evaluation each have their own 20-second deadline. Checks occur before and
after each operation/batch. Standard `Instant` timing and `black_box` are used;
timings include loop, deadline-check, black-box, result handling/assertion and
applicable allocation/drop overhead. Fixed fixture setup is not warmup and is
excluded from component timings. No complete showdown calculation or historical
ignored benchmark is authorized. Release mode and exact single-entry selection
are required; ordinary regression execution must keep this entry ignored.

The owner permits ordinary execution for these bounded components without custom
external supervision. Hard termination and memory/output caps are not provided
or claimed. This policy applies only to these measurements, not larger workloads.
Actual evidence and D03/D04 conclusions are retained in
[acceptance preparation](pe3-acceptance-preparation.md). The single measurement
entry completed within the recorded bounds without a genuine showdown or retry.
The recommendation is **D03 — UNCACHED ACCEPTABLE WITHIN APPROVED PE3 SCOPE**,
limited to the existing one-opponent ceiling and subject to owner acceptance;
it establishes no larger-range or solver feasibility. D04's outstanding owner
decisions and final PE3 acceptance are not waived. PE3-R5, merge and PE4 remain
unauthorized.

## PE3-R3 scoped owner approval - 2026-12-07

Arthur explicitly approved the revised PE3-R3 execution policy and direct-request
D01 measurement in the task **PE3-R3 — Approved Execution Policy Revision and
Genuine Public-Range Equity Verification**. This decision was recorded before
the genuine invocation. It supersedes conflicting prerequisites below only for
`genuine_public_range_equity_matches_independent_candidate_b` in
`tests/range_equity.rs`, source `5b84251819c7a3f35ff49174fe6fdce45d9ad108`.

The sole approved fixture is Hero As Kh, opponent source Qc Qd weight 3.0,
As Ac weight 10.0 and 2c 3d weight 0.0. Mandatory controls remain one genuine
public request, maximum one compatible positive opponent, release mode, the
existing 115-second cooperative deadline and cancellation interface, complete-only
results, independent expectations, existing numerical tolerances, no concurrent
genuine calculation, no retry and durable execution evidence.

For this fixture only, external 120-second forced termination, 512 MiB memory
enforcement, 1 MiB output enforcement and custom supervision are superseded as
mandatory execution prerequisites, **not enforced or satisfied**. The owner accepts
that ordinary execution cannot guarantee forced termination of an unresponsive
process and does not externally cap memory or output. This exception does not
apply to other requests, larger ranges, solver experiments or production workloads.
It changes no production API, mathematical specification or accepted ADR.

**D01 mapping APPROVED for this representative public-range request:** start
immediately before input construction; end immediately after the public
`range_equity` API returns. Include card parsing, request/range/control construction,
input validation, blocker conditioning, exact calculation, aggregation and result
availability. Exclude compilation, Cargo overhead, test-process startup/exit,
post-calculation assertions, output formatting and cleanup. The criterion remains
at most **20 seconds** under the documented conditions, not a universal latency
guarantee. This boundary supersedes the historical child-spawn-to-observed-exit
boundary for this request only; the two clocks are not equivalent. Historical
measurements retain their original definitions.

The prepared test is unchanged. Its literal `d01_mapping=UNAPPROVED` output label
and proposal comments predate this approval; this decision governs interpretation.
See [acceptance preparation](pe3-acceptance-preparation.md) for the actual outcome
and attempt accounting. D02 component measurements, D03 conditional uncached
eligibility, D04 custody/recoverability and final PE3 acceptance remain separate.
PE3-R4, merge and PE4 remain unauthorized.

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
The cleanup-era pending public-range verification now has the scoped PE3-R3
result in [acceptance preparation](pe3-acceptance-preparation.md). PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## 4. Approved operational decisions

### Original D01 approval and historical supervised boundary

The original definition below remains historical evidence. The scoped PE3-R3
approval above supersedes its boundary only for the specified public-range request.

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

That clock is the historical measurement definition, not a requirement to execute
retired supervisors. A future proportionate verification approach requires an
explicitly reviewed and owner-approved mapping of this boundary. Until that
mapping is approved, do not substitute kernel, direct-call or other timing for
D01, or claim the criterion is satisfied. This alignment neither designs the
replacement measurement mechanism nor authorizes PE3-R2 or any calculation.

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

## 5. Historical pending operational decisions (superseded by R5 where specified)

D04 still needs an external backup destination, backup custodian, access
arrangements, final retention details and recovery verification. No backup is
claimed to exist and no recovery has been demonstrated. The discussed roles do
not finalize unresolved assignments or storage details. The existing durable
provenance requirements and incomplete legacy/external-artifact evidence in the
operational record remain applicable; none was independently checked here.

D01 evidence for the single scoped public-range request is now recorded in
[acceptance preparation](pe3-acceptance-preparation.md); its criterion was met
under the newly approved direct boundary. Other applicable representative evidence
must be assessed separately; historical clocks are not reinterpreted.
D02 now has the separately authorized PE3-R4 bounded validation, enumeration and
seven-card measurements with their limitations in acceptance preparation. D03's
scoped uncached recommendation follows that evidence, not an optimization or
waiver. Remaining measurement designs or workloads still need explicit approval;
none is authorized by this decision record.


## Evidence and limitations

[Acceptance preparation](pe3-acceptance-preparation.md) retains historical timings
and the 50 satisfied / 5 partial / 1 outstanding / 5 not applicable reconciliation.
These counts do not certify the cleaned implementation. Original proposal detail
is available in [Git history](https://github.com/art-harutyunyan/the-study-poker-engine/blob/645288c0a7d4917d2b18b6e745df193c2224da4f/docs/reviews/pe3-operational-acceptance-decisions.md).

D04 remains proportionate durable custody and retention, not a requirement to
rebuild the discontinued Windows artifact infrastructure. Preserve source/toolchain
identity, exact commands/configuration, inputs, complete or failed outcomes,
measurement boundaries, resource observations, artifact hashes and independent
review provenance. Hashes do not prove correctness or recover missing artifacts.
No archive, transfer, recovery exercise or external evidence access is performed.

## Historical pre-R5 completion checklist

- Preserve exact heads-up showdown mathematics, complete-only publication,
  blocker-conditioned range weighting and the existing explicit workload budgets.
- Retain independent oracle comparisons and the completed asymmetric swap evidence;
  preserve their source identities, limitations and consumed-attempt accounting.
- Review the completed scoped PE3-R3 public `range_equity` result for owner
  acceptance. Preserve ceiling one; larger genuine ranges remain unverified.
- Retain the met D01 criterion for that request under its approved direct boundary,
  assess the consolidated historical supervised evidence on its original clock,
  and review the completed targeted D02 measurements and limitations.
- Review D03's bounded uncached recommendation and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

PE3-R4 measurement work is recorded for independent review and owner acceptance.
No repeat measurement/calculation, PE3-R5 or harness rewrite is authorized by this
record; the remaining D04 decisions and final PE3 acceptance are not waived.
