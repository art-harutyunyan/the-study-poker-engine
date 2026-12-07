# PE3 static security applicability review

Date: 2026-12-07, Asia/Yerevan.
Repository: art-harutyunyan/the-study-poker-engine; PR #5.

## 1. Executive summary

**Disposition A — additional applicable security evidence required.**
**B also applies — executable-identity review/remediation and containment evidence remain open.**

Microsoft's owner-reported Completed submissions and favorable analyst findings
advance the file-review evidence. They do not establish the submitted bytes,
coverage of generated commands, a false-positive disposition for the historical
runtime detections or compatibility of the updated protected host. Material
uncertainty remains; disposition C is not recommended at this checkpoint.

The reviewed source explains intended containment and fail-closed accounting, but
does not prove all safety properties at runtime. The actual Cargo-selected parent
is not bound by the existing candidate-executable hash check. The complete
mandatory synthetic suite remains unpassed. Further static preparation is possible;
no execution freeze is lifted and no implementation or verification is authorized.

## 2. Reviewed checkpoint, method and evidence

Read-only Git confirmed branch **feature/pe3-heads-up-equity**, HEAD
**fc091daa4dddca76374e1a576d52ee902d71ac78**, exactly the expected reviewed
checkpoint, and a clean initial tracked/untracked working tree.

Reviewed root AGENTS.md and the relevant portions of:

- [Historical acceptance audit](pe3-final-acceptance.md) and
  [acceptance preparation](pe3-acceptance-preparation.md).
- [Operational proposals](pe3-operational-acceptance-decisions.md) and
  [approved owner decisions/security update](pe3-owner-decisions-and-security-update.md).
- [5F2A wrapper safety evidence](pe3-task5f2a-wrapper-safety.md) and
  [5F2B security disposition](pe3-task5f2b-security-disposition.md).
- [Wrapper source](../../scripts/pe3-public-range-once.ps1), especially
  Core.Run, New-Pe3Marker, Get-Pe3ConsumptionState, Add-Pe3Ledger,
  Test-Pe3Runtime and Invoke-Pe3FutureExecution.
- [Synthetic definitions](../../scripts/pe3-public-range-wrapper-tests.ps1),
  especially fixture construction, generation handshakes, cleanup assertions,
  accounting and optional test selection.
- [Rust supervisor](../../tests/support/pe3_supervisor.rs), embedded build inputs,
  selected-child protocol and current-executable launch; relevant public-range
  definitions in [Rust harness](../../tests/equity_supervised.rs).

This is focused text/history inspection, not a repeated acceptance audit or
runtime verification. No original screenshot was available for independent image
inspection; new Microsoft information is attributed to the owner's supplied
screenshot account. The owner reports the latest commit's independent GitHub
static review found Critical 0, Important 0, Minor 0, with one authorized document
added and no existing edits. That is not a fresh remote review by this task.

## 3. Updated Microsoft submission results

Owner-supplied screenshot account, December 7, 2026:

| Field | Wrapper submission | Synthetic-test submission |
|---|---|---|
| File | pe3-public-range-once.ps1 | pe3-public-range-wrapper-tests.ps1 |
| Submission ID | 868da39c-934f-40a2-9005-1e7d23998ba1 | 4a1725d1-1b69-44b4-88f0-1b058ab1c3c0 |
| Overall status | Completed | Completed |
| Submitted, portal-displayed | December 7, 2026, 10:52:44 AM | December 7, 2026, 11:02:37 AM |
| User opinion | Incorrect detection | Incorrect detection |
| Earlier cloud/client detection | No malware detected / No malware detected | No malware detected / No malware detected |
| Earlier client definition | 1.463.646.0 | 1.463.646.0 |
| Earlier per-file final determination | Pending | Pending |

Both analyst responses, as supplied by the owner, substantively state: scanners
found no positive detection; no telemetry indicators were reported for the
submitted files; submissions would be closed with no further action pending;
further assistance is available through existing correspondence with additional
incorrect-detection information. Microsoft advises updating Security Intelligence
before reproduction and providing diagnostic data if troubleshooting is necessary.
This paraphrase is not an expanded analyst statement or execution instruction.

Overall Completed is newly supported. The earlier per-file Pending fields have
not been shown to change. Those fields and overall/correspondence closure are
different observations; this review neither treats the cases as still globally
Pending nor invents a final per-file false-positive determination. User opinion
Incorrect detection is the submitter's characterization, not Microsoft's finding.
No telemetry indicators for the files does not mean no historical runtime event.

The owner already updated local Security Intelligence to **1.463.648.0** on
December 7, 2026 at **12:38 PM**, Windows UI-displayed time. That precaution is
complete on supplied evidence, but no reproduced runtime resolution follows.
Portal/UI timezones are not supplied or inferred; earlier rescan times are not
silently substituted for the newly supplied submission times. No completed Full
scan result has been supplied, and this review does not require or initiate one
as a substitute for applicability evidence.

## 4. Submitted-artifact identity assessment

### Verified repository identity

Read-only path history lists one introducing commit for both scripts:
**f21b1b96e879b71fd2b7b78666e44f283ba7224f** (5F2A wrapper safety correction).
Git tree entries at that commit and the reviewed HEAD have identical content IDs:

| Repository path | Git blob ID at both checkpoints |
|---|---|
| scripts/pe3-public-range-once.ps1 | 44e837138978a98d7f4f35ddfcf86d156705f81b |
| scripts/pe3-public-range-wrapper-tests.ps1 | 8f357b98a52438c5d5fcdc48d92e837ec9bd4529 |

The path-limited diff between those commits is empty. Initial working-tree status
is clean; Git reports index and working files use LF, with text/eol/filter/
working-tree-encoding attributes unspecified. These observations support unchanged
tracked script content since the first committed incident-era versions; they do
not identify an external uploaded copy. Git blob IDs are not SHA-256 file hashes.
No new file hash executable or verification script was run.

### Historically documented artifact identity

5F2A records its pre-change HEAD as c97c1d378e3deac81f930b0624f6aa1409540f1c;
the new scripts were then untracked before introduction in f21b1b9. Its final
hashes, also reported as matching by 5F2B, are:

| Script | Historically recorded SHA-256 |
|---|---|
| pe3-public-range-once.ps1 | 1cf17277721783e06ede475641becf822af77d294d3f2d92dc5bf2c272f8e292 |
| pe3-public-range-wrapper-tests.ps1 | 311d3cdc662f19869070ed2ee4b91e49f62958026fff31507fcfb0b08981f6b3 |

These are attributed historical file identities, not newly computed hashes or
Microsoft-provided upload identities. Static Git continuity and historical hashes
are different kinds of evidence. No claim is made that every intermediate edit
or generated command during 5F2A had the final script identity.

### Submission equivalence — unverified

The owner account associates file names with the two case IDs, but supplies no
submitted-file digest, attachment receipt or provenance connecting selected upload
bytes to the reviewed versions. Identical names and unchanged repository content
are insufficient to establish that link.

Minimum additional owner evidence: a case-linked portal/vendor artifact digest
and identity record matching the relevant historical SHA-256, or an existing
submission-time digest/attachment record with credible provenance identifying the
exact file selected for that case and its correspondence to the reviewed version.
If no such record exists, seek Microsoft confirmation of submitted-file identity;
retain the gap rather than asserting equivalence. Hashing today's repository copy
alone cannot prove yesterday's upload. Any further artifact access/measurement
needs separate authorization; no missing, external or quarantined copy is retrieved,
restored, regenerated or resubmitted by this task.

## 5. File-level versus runtime applicability

**Documented historical facts:** 5F2A/B record Defender event ID 1116, records
14703 and 14716, detection **!#SLF:CMD_HSTR:General.ML.B**, on December 6, 2026.
5F2B records Defender 4.18.26100.4 and intelligence 1.463.621.0 / 1.463.633.0.
Recorded local +04:00 times are 14:44:31.9238221 and 14:59:50.0876532 respectively.
The retained command fields are truncated to 1023 characters. No event query,
payload decoding or reconstruction occurs here.

**Documented correlations:** 5F2A associates 14703 with root-exit-before-descendant
CreateProcess error 5 before launch, and 14716 with failed child/grandchild PID
handshakes and CLIXML/empty descendant output. Its earlier prefix inspection
associated the latter with a unique synthetic path/handshake file. 5F2B verified
the events independently in that task. Current review relies on those records,
not a new independent attribution of complete historical payloads.

**Static observation:** test helpers construct commands dynamically from fixture
logic and temporary paths and invoke PowerShell descendants. Generated command
content, process ancestry, timing and endpoint state form a runtime review surface
distinct from scanning the two source files. Static fixture definitions explain
intended behavior, but cannot establish the full identity of truncated events.

**Inference and limits:** the evidence strongly correlates two test failures with
security detections, rather than ordinary assertion bugs alone. It does not prove
the precise detection mechanism or that every Protection history entry is from
this repository. Updated definitions and no positive file scan do not demonstrate
runtime compatibility. Microsoft's reported file findings apply most directly to
the submitted files, whose repository equivalence is still unverified; there is
no explicit finding resolving those event records or all generated behavior.

## 6. Static execution-architecture findings

| Boundary/control | Static finding | Guarantee not established by inspection |
|---|---|---|
| Owner → wrapper | Fixed future guards check source, clean checkout, wrapper/candidate identities, compiler, environment and scope before attempting genuine invocation | No permission exists now; intended guards are not a security disposition or immutable launch binding |
| Wrapper → Cargo tree | Core.Run creates a kill-on-close Job; creation-time Job-list assignment, suspended creation and membership check precede resume; explicit inheritance list restricts handles | API behavior on the intended host, all crash/failure paths and absence of surviving descendants need complete verification |
| Cargo → Rust parent → calculation child | Rust rechecks reviewed source/embedded inputs and uses its current executable for the selected child; nonce/PID/entry READY/START and child Job controls are separate | Parent bytes need external launch binding; child protocol cannot certify the outer wrapper or authorize the parent |
| Test controller → synthetic generations | Dedicated disposable paths, generation/PID handshakes and cleanup assertions expose intended descendant behavior; fixtures exercise lifecycle, not poker computation | Source ownership does not prove safety; missing handshakes cannot prove descendants were created and terminated |
| Output and cleanup | Merged overlapped capture has bounded retention/overflow handling; watchdog and finally cleanup request whole-Job termination and bounded acknowledgements; false cleanup/orphan reports prevent success | Ordinary root exit is insufficient; kernel/storage hangs and abrupt host loss cannot be turned into acknowledged cleanup |
| Filesystem/evidence | Exclusive native directory creation, ancestor leases, create-new flushed markers and durable monotonic ledger are designed to reject overwrite/races and preserve uncertainty | Their complete scenario coverage, durable storage readiness and recovery remain evidence obligations |

The fixtures and launch helpers are trusted test code with authority to start
processes. They are not an adversarial-code sandbox. Parent/child result strings
are validated protocol data; a plausible result or source label cannot replace
process identity, complete counts and cleanup validation. The Job boundary manages
lifetime; it does not establish that the contained program is benign.

No new demonstrated escape, malicious behavior or corrected code defect is claimed.
Source design and earlier reviewed fixes support intended controls. Native API,
overlapped I/O, handle lifetime and nested process complexity still require full
bounded runtime evidence. The earlier source review's zero Critical/Important
code findings does not close current applicability or verification findings.

### Current technical findings by severity

- **Critical: 0 identified by this focused static review.** This is not universal assurance.
- **Important S01 — security applicability/identity gap:** no submitted-byte binding
  or explicit runtime-event disposition. Required evidence is in sections 4 and 11.
- **Important T01 — executable-byte binding gap:** candidate hashing does not bind
  the actual Cargo-selected parent. Requirements are in section 7.
- **Important V01 — incomplete mandatory containment evidence:** the final blocked
  scenarios and complete suite remain unresolved. Requirements are in section 8.
- **Minor: 0 additional findings identified.**

These are open acceptance/security evidence findings, not newly demonstrated
exploit vulnerabilities. No source correction is implemented or asserted complete.

## 7. Executable-byte binding assessment

At wrapper Test-Pe3Runtime, lines 449–463, the supplied candidate path is hashed,
its bytes searched for the repository path, and source/toolchain/clean checks
performed. Invoke-Pe3FutureExecution constrains the candidate to the release test
artifact naming/location and records its approved digest and eleven build-input
hashes. It repeats preflight before initiation. These are useful fail-closed
candidate/source checks, not a proof that a later launched process is that candidate.

At wrapper lines 500–542, Cargo is separately resolved and passed to Core.Run
with the fixed public-parent test selector. Cargo may select or rebuild a test
artifact. The candidate path is not itself the process application in that call.
The Rust supervisor's embedded-source checks reject stale relevant inputs and
its current-executable child launch preserves parent-to-child image selection;
neither compares the actual parent image with the externally approved digest.
A repository-path string inside a candidate also does not authenticate its origin.

**Missing acceptance evidence:** bind reviewed source/build configuration and
approved executable digest to the actual launched parent's bytes, while preserving
the authorized selector, child identity, clean-source checks and resource guards.
Address replacement between approval/check and launch, stale or alternate artifacts,
Cargo rebuilding/selection, and mismatch rejection before useful calculation work.
Retain launch identity/provenance and independent positive/negative verification
evidence, including rejection rather than execution on mismatch or uncertainty.
Do not treat source SHA, path equality or a recorded preflight hash alone as enough.

A separately scoped requirement/design review is necessary. The present code does
not establish the required binding; implementation is likely necessary unless
that review demonstrates an already-supported equivalent guarantee. Separately
authorized verification is necessary to close the gap either way. This task
chooses no implementation mechanism, changes no invocation path and produces no
executable. No historical binary substitution is alleged.

## 8. Synthetic containment readiness

Historical full pre-final suite: **21 passed / 1 failed**, root-exit scenario
blocked. Final selected suite: **21 passed / 1 failed**, first blocked scenario
excluded and child/grandchild timeout scenario newly blocked. The complete final
mandatory suite has not passed. Earlier real PID handshakes/termination observations
cannot replace the blocked final cases, and two failed suites do not combine into
a pass. Optional selection in the test runner is not permission to omit a gate.

| Mandatory area | Required future acceptance evidence | Work still needed |
|---|---|---|
| Root exit before descendants; inherited pipes | Prove descendant creation, root exit, bounded whole-tree termination, pipe shutdown and no false success | Applicable security clarification and separately approved complete synthetic verification |
| Child and grandchild timeout | Both generation handshakes from that attempt, bounded timeout, observed descendants gone and Job active count zero | Same; absence without creation evidence is insufficient |
| Success, nonzero and post-launch faults | Numeric exit, bounded capture, whole-tree cleanup, reader/output disposal and watchdog acknowledgement; failure cannot claim success | Complete final-suite evidence, including error/cancel/overflow and unacknowledged cleanup cases |
| Deadlines/resources | Watchdog/monitor operation, output cap and resource-trigger outcomes within approved scenario budgets; no silent limit growth | Separately scoped synthetic evidence; retain existing Rust memory/gap/deadline obligations |
| Atomic attempts/evidence | First-create, existing-object rejection, one concurrent winner, rename/reparse protections, no overwrite and atomic markers | Historical passes retained; complete final gate still required |
| Conservative accounting/interruption | Pre/post-marker, collision, partial/missing terminal and crash evidence; monotonic durable state, invocation consumed and ambiguity uncertain | Full evidence and review; no retry or resume inferred from absent success |
| Final scope/identity | Exact suite/input/toolchain/host identity, every mandatory case accounted for, actual executable binding and clean reviewed committed source | Static binding review/remediation as needed; explicit owner resumption/synthetic approval and independent evidence review |

No new containment code defect is established here. Additional static review must
resolve T01 and review any correction; only an approved implementation task may
change code or frozen scripts. S01 needs owner identity evidence and Microsoft
clarification. V01 needs separately authorized synthetic execution under active
protection after applicable concerns are resolved. Owner decisions must specify
the protected host, exact synthetic scope/budget, artifact handling and approval
checkpoint; ordinary CI cannot substitute for this Windows containment gate.

## 9. Security applicability disposition

**Select A, with B as a concurrent technical blocker.** Favorable file analysis
does not cover the unresolved distinctions above, and the owner requested a
conservative disposition where uncertainty is material. No allegation that the
scripts are malware follows; neither is safety inferred from intent or repository
membership. Do not select C until applicable security evidence and technical
prerequisites support consideration of a bounded protected proposal.

This does not prohibit separately approved static design/clarification work while
blocked. No runtime permission, synthetic fixture redesign for detection avoidance,
alternative encoding or alternative execution route is recommended.

## 10. Remaining blockers and preserved operational gates

S01 requires case-bound upload identity and applicable vendor/owner security
disposition for the historical behavior, not merely Completed status. T01 requires
actual executed-byte binding. V01 requires complete final containment evidence.
Any source change requires new review and a clean committed checkpoint through
separately authorized work; this task does not commit or authorize a commit.

D01's approved 20-second bounded offline spawn-to-observed-exit criterion,
environment/clock limits and separate cleanup requirements remain intact. D02
retains validation, enumeration and seven-card evaluator costs within PE3; no
profiling is waived. D03 is conditional uncached eligibility, not acceptance or
cache permission. D04 remains approved in principle with external backup storage,
backup custody, access, retention and recovery details unresolved. No external
evidence availability, backup or recovery is verified here.

Preserve one exact compatible matchup, one calculation child and zero retries;
115000/120000 ms cooperative/child-hard limits; 536870912-byte memory trigger;
1048576-byte combined output including 65536-byte reserve; 250 ms monitor-gap
limit; the separate 130000 ms outer Cargo guard does not extend the child deadline.
These are safety controls, not instantaneous physical caps or the D01 latency bar.
No genuine workload, repetitions, profiling or enlarged scope is authorized.

Historical acceptance remains **50 satisfied / 5 partial / 1 outstanding / 5 not
applicable**. Current-checkpoint certification remains undetermined. No count is
raised because submissions are Completed; a future evidence-backed independent
reconciliation and Arthur's final acceptance remain necessary. PE3 is incomplete.

## 11. Microsoft follow-up requirements

Additional clarification is necessary for disposition A. Use existing case
correspondence, not a new reproduction on the owner's workstation under this
freeze. Reference both IDs in section 3 and event ID 1116, records 14703/14716,
detection name, dates and intelligence versions in section 5.

Precise questions: do the completed file findings address those runtime-command
detections, or only file scans/available file telemetry? Can Microsoft identify
the received file digests and clarify the earlier Pending per-file fields? If
runtime concerns remain outside scope, what supported review/diagnostic process
and minimum existing evidence are needed without reproducing the blocked behavior?
Do not demand an assurance that a file scan cannot provide.

Minimum explanation uses the existing case IDs, analyst statements, historical
event metadata and truncation limits, the two scenario/outcome descriptions and
historical script identities. No full payload reconstruction, new log query,
unnecessary personal information, diagnostic package or external artifact access
is required to prepare this question. Actual disclosure of any further artifact
or diagnostics needs separate owner approval and vendor guidance.

### Proposed communication for Arthur — not sent

> Regarding cases 868da39c-934f-40a2-9005-1e7d23998ba1 and
> 4a1725d1-1b69-44b4-88f0-1b058ab1c3c0: thank you for the completed file analysis.
> Do its no-positive-detection/no-file-telemetry findings address the December 6
> runtime detections !#SLF:CMD_HSTR:General.ML.B (Defender event 1116, records
> 14703 and 14716), associated with synthetic descendant-cleanup tests, or only
> the submitted files? Retained command fields are truncated. Please confirm the
> received file digests and clarify the earlier Pending per-file determinations.
> Local intelligence was updated to 1.463.648.0. We have not resumed execution.
> What minimum existing evidence and supported review process would clarify any
> remaining runtime concern without reproducing the blocked behavior?

No contact, submission, collection or transmission is performed here. The existing
[5F2B supported Microsoft review references](pe3-task5f2b-security-disposition.md)
provide historical process context; no new vendor process or response is invented.

## 12. Recommended next controlled task

Arthur supplies existing case-bound upload identity evidence and requests the
clarification above. Separately authorize a **static executable-binding requirements
and design review**, preserving all guards and the freeze; it may prepare a
reviewable remediation specification but not modify or run scripts. Review the
Microsoft response and identity evidence before reconsidering disposition C.
Any implementation, artifact access, synthetic verification, build, genuine run,
commit or phase requires its own applicable approval. No future execution task is
authorized by this recommendation.

## 13. Independent static review and final scope

Independent static reviewer: security_applicability_static_review. **Document
findings: Critical 0, Important 0, Minor 0.** The reviewer inspected the actual
draft and supporting tracked evidence, confirming repository continuity, attributed
historical hashes, unverified upload equivalence, Microsoft scope/status limits,
byte-binding concern, containment requirements and conservative A/B disposition.
No substantive documentation corrections were required. This is distinct from
the unresolved Important S01/T01/V01 gate findings; review does not clear them.

Final read-only Git inspection confirmed the expected branch/HEAD, empty tracked
diff and only this authorized new untracked file:

    ?? docs/reviews/pe3-security-applicability-review.md

Git's global-ignore access warnings were nonfatal; no configuration or permission
was changed. No existing documentation, source, script, test, configuration or CI
was modified. Neither frozen script was executed, modified, restored, renamed,
relocated, regenerated or replaced. No payload decoding/reconstruction/generation,
equivalent workload, test/build/benchmark/application/verification executable,
synthetic or real calculation, dependency operation, new event query, diagnostic
collection/transmission, external evidence access/transfer, security change,
detected-item allowance, quarantine restoration or Microsoft contact occurred.
No stage, commit, push, merge, reset, clean or deployment occurred.

**PE3 remains incomplete. Runtime execution, PR #5 merge and PE4 remain
unauthorized.** This task stops with the documentation addition for owner review.
