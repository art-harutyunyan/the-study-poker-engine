# PE3 owner decisions, security evidence and resumption preparation

Date: 2026-12-07, Asia/Yerevan.
Repository: art-harutyunyan/the-study-poker-engine; PR #5.

## 1. Executive summary

**FAVORABLE FILE SCANS — RUNTIME SECURITY RESOLUTION PENDING.**

Arthur approved D01–D03 on December 7, 2026 and approved D04 in principle, as
recorded below. These decisions resolve specific decision ambiguity; they do not
create measurement evidence, accept PE3, authorize execution or authorize PE4.
The execution freeze remains active, including both submitted PowerShell scripts
and equivalent workloads through other mechanisms.

Owner-supplied accounts of screenshots report no malware in current scans of
both submitted files, with final determinations still Pending. The owner also
reports a successful local Defender intelligence update. Protection history
supports historical command-line detections, not their resolution. Neither a
false-positive determination nor safety of all generated commands is established.

The reconciled historical baseline remains **50 satisfied, 5 partially satisfied,
1 outstanding, 5 not applicable**. Current-checkpoint certification remains
undetermined. PE3 is incomplete; runtime execution, PR #5 merge and PE4 remain
unauthorized. All future work described below is a plan, not permission.

## 2. Reviewed repository checkpoint

Read-only Git inspection confirmed:

- Branch: feature/pe3-heads-up-equity.
- HEAD: 8d00fec89cf55c22f00f58cef46f64de745d3ac0, exactly the expected reviewed checkpoint.
- Initial tracked/untracked working tree: clean.

Applicable root AGENTS.md and directly relevant records were reviewed:
[historical audit](pe3-final-acceptance.md),
[acceptance preparation](pe3-acceptance-preparation.md),
[operational proposals](pe3-operational-acceptance-decisions.md),
[5F2A wrapper safety](pe3-task5f2a-wrapper-safety.md) and
[5F2B security disposition](pe3-task5f2b-security-disposition.md).
Those historical documents are preserved. This record supplies later owner
decisions and evidence without rewriting their earlier proposal/status statements.
No full acceptance audit was repeated.

## 3. Independent review disposition and provenance

The owner reports ChatGPT's independent GitHub static review of
fcad6ecc67cfef7c36fe6b66ee07ed7f0e8c4b73 and
8d00fec89cf55c22f00f58cef46f64de745d3ac0: **Critical 0, Important 0**, with only
authorized documentation additions in both commits. The owner also reports a
successful GitHub CI workflow for the latest reviewed checkpoint. These are
attributed supplied results, not a fresh GitHub inspection or runtime safety
certification by this task. No workflow/run ID or additional CI coverage is invented.

The screenshots were supplied in the owner's ChatGPT conversation. Their contents
below are transcribed from the owner's present task description; the original
screenshots are not accessible here and were not independently inspected. Portal
times and Windows UI times retain their displayed form; no timezone is assigned.
No new event logs, diagnostics, external evidence artifacts or security portal
records were accessed. Historical event details are attributed to tracked reports.
Independent static review of this new document is recorded in section 13.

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
| Microsoft submissions | Arthur |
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

## 6. Microsoft submission evidence

Owner-supplied screenshot account, December 7, 2026:

| Field | Submission 1 | Submission 2 |
|---|---|---|
| File | pe3-public-range-once.ps1 | pe3-public-range-wrapper-tests.ps1 |
| Last rescan request, portal-displayed | December 7, 2026, 6:52:44 AM | December 7, 2026, 7:02:37 AM |
| Cloud current detection | No malware detected | No malware detected |
| Client current detection | No malware detected | No malware detected |
| Client definition version | 1.463.646.0 | 1.463.646.0 |
| Final determination | Pending | Pending |

The portal also shows closure-related guidance, advice to update security
intelligence and to supply diagnostic data if detection recurs. Its closure-related
text and Pending final-determination fields are distinct observations. The text
does not establish final closure or override Pending; its applicability requires
clarification rather than an invented resolution.

These are favorable current **file-level** scans. No submission IDs, receipts,
submitted hashes or portal timezone were supplied. Historical repository hashes
in 5F2A/B are not proof that those exact versions were submitted. No confirmed
final false-positive determination or Microsoft verification of every generated
runtime command follows from these scans.

## 7. Local Defender update evidence

The owner reports manually updating through Windows Security on December 7, 2026,
with screenshot-confirmed fields:

- Security intelligence: **1.463.648.0**.
- Version created: December 7, 2026, **7:00 AM**.
- Last update: December 7, 2026, **12:38 PM**.
- Result: **Update successful**.

This completes the local definition-update precaution as owner-supplied evidence.
The installed version is newer than submission-scan version 1.463.646.0.
It does not establish that historical runtime detections are resolved or that
the same behavior would now be permitted. A standard Defender Full scan was
recommended to the owner as an additional precaution; no completed result was
supplied. It is not recorded as performed or passed, and no scan is initiated here.

## 8. Protection history findings and correlation limits

The owner-supplied screenshot account describes December 6, 2026 historical
alerts between approximately **2:31 PM and 3:00 PM**. Several are titled
**Threat blocked**; expanded entries show **Severe**, **Trojan**, **Removed**, and
the description **This program has potentially unwanted behavior**. Expanded
examples show detail times around **2:40, 2:41, 2:45 and 3:00 PM**. Some header
times differ from expanded detail times; they are not silently treated as the
same timestamp or converted to the event-log timestamps below.

Several expanded affected-item fields display a PowerShell invocation with
powershell.exe, -NoProfile, -NonInteractive and -EncodedCommand. Other visible
alerts have similar severity/category/status but do not expose their affected
command lines. No historical payload is reproduced, reconstructed, decoded or run.

These observations support historical command-line detections and reported
blocking/removal of the displayed items, with a similar repeated pattern. Several
show commands rather than a direct script path. They do not establish that every
alert came from this repository, that the commands were identical, that either
submitted script was removed, that a command was safe, that a detection was a
false positive, or that the updated environment would permit the behavior.

Separately, tracked 5F2A/B records correlate Defender event ID **1116**, records
**14703** and **14716**, detection **!#SLF:CMD_HSTR:General.ML.B**, with the
root-exits-before-descendant and child/grandchild-timeout fixtures respectively.
Their recorded local times are 2026-12-06 14:44:31.9238221+04:00 and
14:59:50.0876532+04:00. The first had CreateProcess Win32 error 5 before launch;
the latter lacked required descendant PID handshakes. Retained command fields
were truncated, so complete payload identity is not established. This historical
correlation does not identify every screenshot alert or resolve timing differences.

5F2B did not infer remediation from event 1116 alone. The newer owner account of
Protection history adds UI-reported Removed/blocked status for displayed items;
it does not retroactively turn event fields into proof of process cleanup or
clearance. Earlier successful descendant tests remain evidence only for their
runs. Full and selected suites each recorded 21 passed / 1 failed; the selected
suite excluded the first blocked fixture. They cannot be combined into a complete
pass, and absence of uncreated descendants is not termination evidence.

## 9. Security disposition and unresolved questions

**FAVORABLE FILE SCANS — RUNTIME SECURITY RESOLUTION PENDING.**

Separately authorized documentation and static review may continue. Execution
remains frozen. Applicable closure requires, without assuming any one item alone
is sufficient:

1. Applicable final Microsoft determinations or clarification for both submissions,
   including the apparent closure/Pending distinction.
2. Binding submitted artifact identities to reviewed repository versions.
3. Understanding the relationship between the scripts and historically detected
   generated commands, within the limits of retained evidence.
4. Assessing whether Microsoft's file-level findings cover the original runtime
   detection and intended protected host; use supported vendor review/diagnostic
   processes for residual questions, not alternate execution paths.
5. Explicit owner authorization for any resumption, scoped separately for static
   remediation, implementation, ordinary gates, synthetic tests and genuine work.
6. Complete mandatory synthetic containment verification, exact executed-byte
   binding and independent review of resulting evidence.

Rust child containment/protocol/resource controls and the wrapper's outer
Cargo-tree, capture, filesystem and accounting controls remain separate duties.
Passing Cargo or CI does not clear the wrapper or Defender gate. In particular,
hashing an approved executable while invoking Cargo does not prove Cargo executed
those bytes. Source/build-input consistency alone does not close that binding gap.
No bypass, exclusion, re-encoding or alternative detection-avoidance mechanism is
proposed. No protection or Protection history is changed.

## 10. Acceptance implications

The 61-row historical reconciliation stays **50 / 5 / 1 / 5** (satisfied / partial /
outstanding / not applicable). Current-checkpoint certification is undetermined.
Rows 38 (actual public integration), 48 (recoverable evidence), 51 (components),
52 (request cost against budget), 53 (performance/cache disposition) remain
PARTIAL in this carried-forward reconciliation; row 58 final owner acceptance
remains OUTSTANDING. D01–D03 resolve decision ambiguity and inform future review,
but do not automatically reclassify a row or satisfy its dependent evidence.
D04 is still incomplete operationally.

No count increases follow solely from owner decisions, favorable file scans,
updated intelligence, historical alerts or reported CI success. Any later status
change requires applicable evidence and a reviewed acceptance reconciliation.
Supplemental security, complete-wrapper and executed-byte gates remain open.

## 11. Ordered post-security verification plan — NOT AUTHORIZATION

Every stage is future work, conditional on its prerequisites and explicit scope.
Stop on any new detection or unresolved security concern; do not retry, evade,
restore quarantined material or expand limits. A future change to a frozen script
needs explicit authorization after applicable security review; source changes
invalidate affected prior reviews and require a new reviewed checkpoint.

| Stage | Prerequisites and required evidence | Implementation / execution necessary? | Owner authorization and stop conditions |
|---|---|---|---|
| 1. Applicable security disposition | Owner-provided final determinations/clarifications for both cases, receipts/identities and scope covering retained behavior concerns | No implementation or runtime; evidence review only | Separately scope evidence review. Stop if file-only findings do not resolve applicable runtime questions or submitted identity is unknown |
| 2. Vendor clarification/diagnostics | Stage 1 gaps recorded; ask Microsoft through the existing submission/support route about Pending/closure and runtime scope; retain replies | No implementation. Collection, transfer or diagnostics only if vendor requests and separately approved; none assumed | Owner approves exact disclosure/collection beforehand. Stop if requests exceed authorization, require reproduction or conflict with security controls; seek clarification rather than run |
| 3. Explicit resumption decision | Applicable security disposition and protected host/environment identified; outstanding prerequisites inventoried | No implementation/runtime for the decision itself | Arthur explicitly approves each subsequent activity and frozen-artifact handling as applicable; no blanket real-run permission. Stop while applicable concerns remain unresolved |
| 4. Wrapper architecture static review | Security disposition and authorized static scope; review Job ownership, atomic creation, capture/cancellation, handle/watchdog lifetime and durable accounting | Static review required; implementation only if a separately approved correction is needed; no runtime in static review | Separate review/design and any implementation approval. Stop on Critical/Important findings, weakened guarantees or scope drift; do not switch invocation paths silently |
| 5. Actual executed-byte binding | Stage 4 review; demonstrate reviewed source/toolchain/build inputs/wrapper and actual launched parent bytes, including Cargo rebuild/selection risk | Design/evidence review required; implementation and later runtime proof may be necessary, not presumed complete | Approve any correction and exact proof method separately. Stop if actual launch identity is ambiguous or source attestation is the only proof |
| 6. Complete synthetic containment suite | Stages 1–5 applicable issues resolved, approved clean committed candidate, protected host, exact fixture inventory and bounded synthetic budget | Synthetic execution required; no genuine calculation. Corrections require separate implementation scope | Explicit synthetic-only approval. Require every mandatory case below, numeric outcomes and complete bounded evidence; stop on detection, unexplained skip/block, incomplete handshakes, cleanup, accounting or identity |
| 7. Current-checkpoint quality and CI | Stable reviewed candidate and permission to run ordinary gates; exact source/CI identity retained | Ordinary tests/build/lint execution required when authorized; no ignored real workloads selected | Separately authorize local gates and any workflow launch. Require cargo test --locked, cargo fmt --all -- --check, cargo clippy --all-targets --locked -- -D warnings, cargo check --all-targets --locked, plus applicable exact-head Windows/Linux CI evidence. Stop on failures or wrong checkpoint; CI is not containment clearance |
| 8. One bounded public-range integration | Security, byte binding, complete suite, quality/CI, durable evidence readiness and independent preflight review; clean committed source and no unresolved Critical/Important findings | Genuine calculation required only under a new exact one-attempt permit | Separate fresh Arthur authorization for the fixed parent/child workload, zero retries. Old allowance not reused. Stop before launch on any gate failure; after initiation preserve consumed/uncertain status and all safety limits |
| 9. Apply approved D01 | Stage 8 valid complete actual result, duration and cleanup evidence on approved environment | Review retained measurement; no additional run needed or permitted by this stage | Approve evidence review only. Compare spawn-to-observed-exit duration to 20 seconds; stop acceptance advancement on target miss or wrong clock, without retry/limit increase |
| 10. Complete retained D02 component profiling | Applicable security release, separately reviewed instrumentation/method, exact validation/enumeration/seven-card inputs and sample/call counts with budgets | Instrumentation may be necessary; bounded component execution necessary to obtain missing evidence | Separate implementation and measurement approval. Stop at budget, security issue, invalid methodology or misleading attribution. No waiver/defer-outside-PE3 and no hidden full calculations |
| 11. Complete D04 custody/recovery | Final named backup custodian, approved destination/access/retention, manifest plan and artifact-handling clearance | Documentation and separately authorized storage/recovery operations necessary; implementation not assumed | Owner approves exact archive/transfer/recovery scope beforehand. Stop on missing artifacts, identity/access failures, quarantine/security restrictions or unverifiable recovery; do not regenerate calculations |
| 12. Independent review and acceptance preparation | All prior applicable evidence retained, D01/D02 met, D03 limitations recorded, D04 fulfilled, current source/CI identified | Static reconciliation/review; no automatic execution | Authorize final audit/review; require no unresolved Critical/Important findings, trace rows/gates to evidence and request Arthur's explicit final acceptance. Stop if any mandatory gap remains; neither acceptance nor merge/PE4 is automatic |

Stage 6's mandatory inventory includes both descendant generations proven by
handshakes; root exit before descendants; descendants retaining pipes; timeout;
post-launch exceptions; success and nonzero exit; output overflow/capture/cancel
failures; bounded root/Job/I/O/watchdog acknowledgement and disposal; failure
reporting that cannot claim success with orphans or unconfirmed cleanup. Filesystem
cases must prove first-create, existing-object rejection, exactly one concurrent
winner, rename/reparse protection, no overwrite of existing objects and atomic
markers. Accounting must cover collisions, pre/post-marker failures, partial/crash
records and monotonic durable transitions. Any invocation is consumed; uncertainty
forbids retry. Earlier passes do not excuse the two blocked final scenarios.

Stage 8 remains Hero As Kh with Qc Qd=3.0, As Ac=10.0, 2c 3d=0.0, conditioning
to Qc Qd probability one, maximum one exact matchup through the dedicated public
range parent/child and range_equity path. Preserve 115000/120000 ms cooperative/
child-hard limits, 536870912-byte memory trigger, 1048576-byte combined output
including 65536-byte reserve, maximum monitor gap 250 ms, one calculation child,
one attempt and zero retries. The 130000 ms outer Cargo guard cannot extend the
child watchdog. Complete actual-result validation must precede historical golden
comparison; retain range-verification publication, cleanup and conservative
consumption evidence. A clean process exit alone is insufficient.

D04 readiness is a prerequisite to stage 8 evidence preservation even though its
full custody/recovery closure is listed at stage 11. If no permissible durable
store/ownership is ready, stage 8 must stop. Component scenarios and their order
relative to a future genuine run require separately approved bounded planning;
this ordered gate outline provides no counts, permits or hidden warmups.

## 12. Recommended next controlled task

Arthur should obtain or clarify both Microsoft case dispositions and supplied
artifact identities through the existing supported review process. Then authorize
a narrowly scoped **documentation/static security applicability review** of those
responses and identities, including file-versus-runtime coverage. In parallel,
separately scoped documentation can finalize D04's backup ownership/destination/
access/retention/recovery plan. No diagnostic collection, external evidence access,
script handling, synthetic execution or genuine calculation is implied. Continue
the freeze until applicable concerns and explicit resumption gates are resolved.

## 13. New-document review and scope record

Independent static reviewer: owner_update_static_review. Findings: **Critical 0,
Important 0, Minor 0**. The reviewer checked owner-decision accuracy, supplied
security-evidence transcription/attribution, uncertainty, all twelve plan stages,
preserved acceptance requirements and absence of execution authorization/bypass
or scope expansion. No substantive documentation corrections were required.
This review is not runtime safety certification or final PE3 acceptance.

Final read-only Git inspection confirmed the expected branch/HEAD, empty tracked
diff and only this new untracked file:

    ?? docs/reviews/pe3-owner-decisions-and-security-update.md

Git warned that the user's global ignore file was inaccessible; no configuration
or permissions were changed. Only the authorized documentation addition was made.
All existing documentation, source, scripts, tests, configurations and CI remain
unchanged. No tests, builds, benchmarks, applications, verification executables,
synthetic or real calculations, dependency operations, blocked-command recreation,
Defender queries/diagnostic collection, security-setting changes, artifact handling
or external evidence access/transfer occurred. No frozen script was executed,
modified, restored, renamed, relocated, regenerated or replaced. No equivalent
workload, quarantine restoration or detected-item allowance occurred. No stage,
commit, push, merge, reset, clean or deployment occurred. Runtime remains
unauthorized, PR #5 merge remains unauthorized and PE4 remains unauthorized.
