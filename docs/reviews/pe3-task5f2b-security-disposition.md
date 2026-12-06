# PE3 Task 5F2B — Security disposition

Date: 2026-12-06, Asia/Yerevan.
Repository: art-harutyunyan/the-study-poker-engine.
Branch: feature/pe3-heads-up-equity.
Verified committed HEAD: f21b1b96e879b71fd2b7b78666e44f283ba7224f.

**Decision recommendation: A, with D maintained while security review is pending.**
Seek owner approval for a narrowly scoped Microsoft review submission using
existing artifacts and event evidence. Keep genuine public-range execution
blocked. No submission, environment migration, redesign, test or execution is
authorized or performed by this report.

## 1. Scope and baseline

The exact HEAD, feature branch and expected origin
https://github.com/art-harutyunyan/the-study-poker-engine.git were verified.
Initial porcelain status including all untracked files was empty.
Applicable root AGENTS.md and the requested reports, scripts, Rust supervisor
and tests were read. Git used command-local safe.directory; inaccessible
global-ignore warnings were nonfatal. No persistent configuration changed.

This task performed source/document reads, hashes, read-only event queries,
official Microsoft documentation lookup and documentation checks. No PowerShell
synthetic script, execution-wrapper mode, Cargo command, Rust test, flagged
command or genuine calculation was run. No execution variable, permit, marker,
security policy, source, CI or prior report was changed.

## 2. Evidence inventory and provenance

SHA-256 values below identify the current retained files, not fresh test runs.
The wrapper and test hashes match those recorded in Task 5F2A.

| Evidence | Current SHA-256 | What it supports |
|---|---|---|
| [5F2 NOT STARTED](pe3-task5f2-public-range-result.md) | 4006ce66f77a6eeaead2b017d50b87facc874c10ea8c1258082c157a802fd278 | Original I1/I2/M1, no genuine invocation, no actual public-range result |
| [5F2A safety report](pe3-task5f2a-wrapper-safety.md) | 68db785c048123c6ff4dd0b29e7c4417b7b0f26b12daefa0300a8431a6523a15 | Corrections, historical RED/GREEN, unsuccessful full/selected suites and open security gate |
| [5F1 harness report](pe3-task5f1-public-range-harness.md) | 31bf8564821d9adb897ee844d629c0af49c8b98e2d0a9f81d0e5d8344d81f90a | Dedicated public-range path and its implementation-only review |
| [External wrapper](../../scripts/pe3-public-range-once.ps1) | 1cf17277721783e06ede475641becf822af77d294d3f2d92dc5bf2c272f8e292 | Current source of filesystem, accounting, outer process and capture controls |
| [Synthetic suite](../../scripts/pe3-public-range-wrapper-tests.ps1) | 311d3cdc662f19869070ed2ee4b91e49f62958026fff31507fcfb0b08981f6b3 | Test definitions, including retained blocked scenarios and optional selection |
| [Rust harness](../../tests/equity_supervised.rs) | b295182ab52236e78b3cbcf02999f30a7a9606dd1d8ee55ac93e03eaf13a0cd8 | Distinct parent/child, fixed range, public API call, protocol/control tests |
| [Rust supervisor](../../tests/support/pe3_supervisor.rs) | f6b4b9a85e31bd8bc8b6552489880d5cb9b0acc948814514b83c1a174d683a94 | Calculation-child containment, resource/identity/result verification |

Local Defender events 14703 and 14716 were successfully read from
Microsoft-Windows-Windows Defender/Operational using exact EventRecordID filters.
No raw EVTX/XML export or additional evidence file was created. The XML hashes
below are SHA-256 of UTF-8 Get-WinEvent.ToXml() text observed in this task; they
are not hashes of the original EVTX container or an independently preserved
forensic export. The report and current log are the available evidence sources;
prior full console transcripts are not newly reconstructed or certified here.

## 3. Detection details and limitations

Both records have provider Microsoft-Windows-Windows Defender, event ID 1116,
product Microsoft Defender Antivirus 4.18.26100.4, detection name
**!#SLF:CMD_HSTR:General.ML.B**, severity **Severe**, category **Trojan**, source
**System**, and execution/origin **Unknown**. These are Defender classifications,
not an independent malware or false-positive determination.

| Field | Record 14703 | Record 14716 |
|---|---|---|
| Event UTC | 2026-12-06T10:44:31.9238221Z | 2026-12-06T10:59:50.0876532Z |
| Local +04:00 | 14:44:31.9238221 | 14:59:50.0876532 |
| Detection ID | {42D52F3F-29DA-4983-82EC-77C715655BBD} | {1105FDA7-FF2F-45DD-85C1-01723A4DB9AE} |
| Threat ID | 268638300 | 268636934 |
| AV/AS/NIS intelligence version | 1.463.621.0 | 1.463.633.0 |
| Engine AM/NIS version | 1.1.26100.4 | 1.1.26100.4 |
| Recorded Path field length | 1023 characters | 1023 characters |
| Observed XML SHA-256 | 7750c2bada2d47ebbc7c19b9da8451d489710316989c424f34f7a6ad8a26ff93 | 0ec50186fd956834be9d21121f948b84cb7623b16983f503034c3b2ce8e2553b |

The retained command-line fields are truncated. They cannot establish complete
payload identity by themselves. Task 5F2A correlates 14703 with the root-exit
fixture's CreateProcess Win32 error 5, and 14716 with failed descendant PID-file
handshakes and CLIXML/empty PID output. Its recorded prefix inspection associated
the latter with the unique synthetic temporary path and child.pid filename.
This task did not decode, regenerate or execute those commands.

The exact event records independently confirm detections; their correlation to
test outcomes also relies on retained Task 5F2A evidence. Event 1116 alone is
not a process-lifecycle transcript. Action Name is Not Applicable and Error Code
is 0x00000000 in both events: neither field proves a clean payload, process exit
0, successful cleanup, removal of a block or an approved security disposition.
No quarantine/remediation outcome or precise detection mechanism is inferred.

Different threat IDs/intelligence versions are verified differences, not proof
of what caused the later block. No Microsoft submission ID or final
determination is present in the inspected evidence. No false positive is assumed.

## 4. Current verification status

| Area | Supported conclusion | Remaining boundary |
|---|---|---|
| Original 5F2 run | Stopped before genuine invocation | No public-range equity result exists |
| Wrapper source review | 5F2A records zero unresolved Critical/Important code findings after corrections | Static review does not prove runtime or security compatibility |
| Atomic directory/marker tests | Historical exclusive-create, collision, concurrency, rename and reparse tests passed | Not rerun here; fresh final environment still needs the complete gate |
| Supported cleanup cases | Historical success, nonzero exit, timeout/fault/capture/consumption tests and PID checks | Applies to those specific fixtures/runs |
| Earlier two-generation runs | PID handshakes and disappearance were recorded, e.g. 35188/38800 and 30776/15144 | Cannot replace the final blocked descendant scenarios |
| Full pre-final suite | 21 passed / 1 failed, exit 1 | Root exits before descendant scenario blocked |
| Final selected suite | 21 passed / 1 failed, exit 1; first blocked fixture excluded | Child/grandchild creation fixture also blocked |
| Ordinary Cargo checks | 5F2A reports 195 passed, 18 ignored, fmt/clippy/check passed | Neither wrapper lifecycle tests nor security clearance; not rerun here |
| GitHub CI | No current CI assessment performed | Passing ordinary CI would not resolve these Windows wrapper gates |

The two unsuccessful suite observations cannot be combined into a passing suite.
Absence of required PID handshakes does not prove a descendant was created and
terminated. Known failures/exclusions must remain visible. Sandbox access denial
at the profile ancestor is a separate environmental failure from Defender
detection; approved historical outside-sandbox directory tests did not clear AV.

## 5. Control ownership and engineering risks

**Rust calculation supervisor:** exact ignored-entry/source/compiler guards and
embedded build inputs; shared single-run mutex; one calculation child; its named
Job; exact READY/PID/nonce/entry and START protocol; cooperative/hard deadlines;
memory/output/gap monitoring; cancellation, reaping and zero-member validation.
The public child calls range_equity with the validated fixed three-row input.
PE3_RANGE_VERIFIED follows process/complete-result validation and only then
historical B comparison. Source inspection confirms these paths, not a run.

**External wrapper:** exclusive evidence creation and ancestor leases; durable
one-attempt accounting; Cargo/descendant outer containment; merged bounded
capture; outer watchdog, reader and handle lifetime; environment cleanup and
durable terminal reporting. Rust's child Job does not replace these duties or
internally enforce the external one-use allowance.

Risks requiring explicit closure:

- Security disposition is unresolved. A good source review or intended benign
  purpose does not invalidate a detection.
- Custom NT/Win32 interop, overlapping I/O, nested Jobs and watchdog lifetime
  increase the review surface. Earlier passes do not prove all failure paths.
- Source attestation and exact executed-binary identity differ. The wrapper
  hashes ApprovedExecutablePath, but starts Cargo. That check alone does not
  prove Cargo chooses those exact bytes, particularly if it rebuilds/selects
  another artifact. Rust's embedded-input check establishes source consistency,
  not equality with the externally approved executable hash. No historical
  binary substitution is alleged; this is an open preflight design concern.
- Missing/partial evidence must remain consumed or uncertain, never trigger a
  retry. OS/storage failure cannot be converted into a successful disposition.
- A different protected environment may establish compatibility there only.
  Its clean result does not explain or clear this endpoint's detections.
- External submission can disclose source and local metadata. Owner approval
  and an appropriate account/security contact are required before sending data.

## 6. Safe options

| Option | Prerequisites and smallest work | Risks/limitations | Verification and preservation of constraints |
|---|---|---|---|
| **A — Microsoft review** | Owner approves an external submission. Use existing scripts, hashes, detection IDs/XML context and retained outcomes; identify command-line truncation and request review of the behavior/detections, not merely an unrelated file scan. | Vendor turnaround/decision uncertain; a file-only verdict might not cover generated command behavior. Disclosure must be reviewed. No execution or protection changes are needed to request review. | Retain submission ID, exact submitted versions and final determination; resolve any residual concerns. Then separately authorize the full synthetic suite under active protection. Preserves all original limits and guards; vendor review is not execution approval. |
| **B — Separately approved trusted environment** | Owner/security reviewer approves a protected native Windows environment, custody of exact committed artifacts, compiler, storage and required test permissions. Do not choose it merely for weak or disabled protection. | Environment drift, sample-transfer risk, different AV detections, nested-Job/ACL differences; original endpoint remains unresolved. | Complete suite with protections active, environment/security records, exact inputs/hashes and independent review. If it becomes the real execution host, approve that host and its evidence-store mapping explicitly; do not silently substitute the fixed local path. All original resource/one-attempt constraints remain mandatory. |
| **C — Simpler wrapper proposal** | Separately approve a design/implementation task. Prefer thin fixed-manifest orchestration plus one small typed compiled launcher owning process containment/capture/cleanup; use managed safe ownership/async I/O where semantics are verified, and keep the minimal atomic filesystem boundary. | Relocation or a new language alone does not reduce complexity or establish safety. New dependencies/runtime/API behavior need review. Redesign is not a detection-clearing technique. | Retain exclusive creation, complete-tree ownership, bounded capture/acknowledgement, durable conservative accounting and all Rust guards. Keep the exact approved Cargo selector, or obtain explicit approval for a changed direct-parent invocation. Resolve actual executable binding; full RED/GREEN and independent review required. Preserves constraints only if those obligations are demonstrated. |
| **D — Remain blocked; documentation work** | Keep current run prohibition. Separately authorize any additional acceptance/performance/retention documentation task. | Successful real public-range evidence stays outstanding; cannot claim full PE3 acceptance. | No calculation or changed guard is needed. Preserve historical evidence and label the gap explicitly. Fully preserves execution restrictions. |

Microsoft's public process allows submission of suspected or incorrectly detected
files; developers should await a final determination and use the submission's
developer contact route if further review is needed. See the official
[submission guide](https://learn.microsoft.com/en-us/defender-xdr/submission-guide),
[Security Intelligence portal](https://www.microsoft.com/en-us/wdsi/filesubmission)
and [developer FAQ](https://learn.microsoft.com/en-us/defender-xdr/developer-faq).
This is the public submission route, not the portal's Microsoft-internal controls.
No guaranteed turnaround, classification or preapproval is implied.

## 7. Recommended smallest next action

**Choose A while maintaining D.** Ask the owner to approve a minimal Microsoft
review submission from the already retained artifacts and metadata above.
Do not recreate blocked commands or issue an execution allowance to obtain more
evidence. The submission must explain the two distinct scenarios and truncated
command-line evidence, include the exact hashes and relevant versions, and seek
a determination covering the detected behavior. If the portal cannot resolve a
command/behavior case, request the appropriate Microsoft support/review path.

No submission is made in this task. Even a favorable security determination must
be followed by a separately authorized, fully passing synthetic verification in
the intended protected environment. B is a fallback owner decision if a suitable
trusted environment is available, not a way to disregard unresolved detections.
C is justified only by an independently reviewable engineering simplification.
It is larger than the immediate evidence-review action.

No command obfuscation, alternate payload encoding, antivirus exclusion,
protection disabling or security-control bypass is proposed.

## 8. Explicit mandatory gate before reconsidering genuine execution

All requirements below are mandatory; missing evidence means remain blocked:

1. **Security disposition:** record owner/security review and appropriately
   resolved concerns for the exact artifacts, behavior and intended protected
   execution environment. An unexplained detection or mere submission receipt
   is insufficient.
2. **Complete synthetic suite:** account for every required scenario and pass
   the complete final suite with numeric exits and complete bounded evidence.
   No unexplained blocked, skipped or deselected mandatory tests. Specifically
   establish both descendant generations, inherited-pipe behavior, root exit
   before descendants, timeout and exceptions after launch.
3. **Filesystem:** prove first-create success, existing-object rejection, exactly
   one concurrent creator, reparse/rename protection, no overwrite/cleanup of
   pre-existing objects and atomic marker creation.
4. **Lifecycle/capture:** demonstrate containment before useful work, hard-bounded
   outer guard, bounded combined stdout/stderr, overflow/capture/cancel failure
   handling, bounded root/Job/I/O/watchdog acknowledgement and disposal.
   Unconfirmed cleanup or orphan evidence cannot produce success.
5. **Consumption:** demonstrate durable monotonic state transitions, collisions,
   pre/post-marker failures and partial/crash evidence. Invocation is consumed;
   uncertainty forbids retry. No automatic resumption.
6. **Identity/review:** bind actual executed parent bytes, reviewed source, build
   inputs, wrapper, toolchain and workload; resolve the Cargo/candidate-binary
   gap. Independent review must leave no unresolved Critical or Important
   findings, including verification gaps.
7. **Checkpoint/preflight:** a reviewed committed clean checkpoint, including
   untracked status, in the approved host; exact branch/origin; Rust 1.100.1
   x86_64-pc-windows-msvc release; no leftover execution variables or competing
   processes; shared mutex and durable evidence storage available. Build
   preparation must not select real tests.
8. **Separate owner authorization:** only then obtain a fresh explicit approval
   for one exact public-range parent invocation and one calculation child,
   zero retries. No old token or conditional failed task is reused.

The genuine workload remains Hero As Kh, weights Qc Qd=3.0, As Ac=10.0,
2c 3d=0.0; conditioned Qc Qd probability 1; maximum one exact matchup.
The dedicated parent/child and public range_equity path remain fixed.
Keep 115000/120000 ms cooperative/child-hard, 536870912-byte memory trigger,
1048576-byte combined output with 65536-byte reserve, 250 ms maximum monitor
gap, one attempt and zero retries. Any outer guard cannot enlarge the child
watchdog. Real success would still require complete PE3_RANGE_VERIFIED evidence,
valid actual result before historical comparison, cleanup, ordinary checks and
independent evidence review. This report grants none of that execution.

**Optional implementation details:** PowerShell versus a compiled frontend;
the exact Job/API ownership abstraction, asynchronous-I/O library, fixture
programming language and ledger serialization. These may change only through
separately approved design/implementation. Proven equivalent containment,
atomicity, boundedness, auditability and fail-closed behavior are not optional.

## 9. Exact remaining PE3 gates and independent assessment

The wrapper's complete security/runtime gate and actual-executable binding remain
open. Successful real public-range integration evidence is still absent; real
multi-opponent aggregation is not authorized or proved by the one-opponent path.
Final workload/latency requirements, performance/cache disposition, durable
evidence retention and official owner acceptance remain decisions. Prior READY,
reversed-B and independent-oracle work is historical evidence, not permission
to rerun or a new acceptance declaration. No PE4 or integration is started.

Separate read-only assessor pe3_security_evidence_assessment verified the baseline,
reviewed source/evidence boundaries and independently recommended A with D
maintained. It confirmed the two failed suites cannot be treated as a complete
pass and identified the executable-binding concern above. It ran no scripts,
tests, builds or calculations and made no writes or environment changes.
It subsequently read this report and found no substantive corrections needed.
Its report assessment did not independently repeat the event XML or Microsoft
documentation checks; those were performed by the primary assessor.

## 10. Documentation verification and final Git status

No Cargo or CI gate was run in this read-only documentation task. Documentation
links, whitespace, unchanged evidence/source identities and exact Git scope were
checked; passing these checks does not clear any security/runtime gate.
Only this report is created. Verified final status:

    ?? docs/reviews/pe3-task5f2b-security-disposition.md

No tracked/staged edits, commit, push, merge, deployment, submission or genuine
equity execution occurred. **No genuine equity calculation or execution
authorization is granted.**
