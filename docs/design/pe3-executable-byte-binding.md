# PE3 executable-byte binding design (T01)

Date: 2026-12-07, Asia/Yerevan. Status: **PROPOSED — not implementation approval**.
Repository: art-harutyunyan/the-study-poker-engine, PR #5.
Reviewed branch: feature/pe3-heads-up-equity.
Reviewed HEAD: b910f9f42c81000f97ba91ccab398c56b35375bd.
Initial working tree: clean, verified by read-only Git.

## 1. Problem and scope

T01 is a broken link between candidate approval and actual process selection.
The wrapper hashes ApprovedExecutablePath, then starts Cargo, which independently
selects or rebuilds the parent test executable. Source consistency is useful but
does not establish equality with the externally approved artifact bytes.

This design proposes closing that link for the existing Windows public-range
verification only. It is neither an implemented guarantee nor execution permission.
No source, frozen script, test, configuration or existing document changes here.
The requested docs/design location introduces a focused design document; no
repository instruction found requires such designs to live elsewhere. Historical
architecture/acceptance records remain authoritative within their stated scope.

Supporting records: [T01 applicability assessment](../reviews/pe3-security-applicability-review.md),
[5F2A wrapper controls](../reviews/pe3-task5f2a-wrapper-safety.md),
[historical audit](../reviews/pe3-final-acceptance.md), and
[owner decisions](../reviews/pe3-owner-decisions-and-security-update.md).
S01 security applicability and V01 complete containment evidence remain separate
open gates. No Microsoft/security investigation or full acceptance audit is repeated.

## 2. Current architecture

- [Wrapper](../../scripts/pe3-public-range-once.ps1): Test-Pe3Runtime checks
  source/branch/origin/clean status, toolchain, candidate SHA-256 and repository
  path string. Invoke-Pe3FutureExecution hashes eleven source/build inputs,
  creates durable attempt evidence, and calls Core.Run with Cargo and the fixed
  public-parent test selector. Core.Run already uses creation-time Job assignment,
  suspended process creation, membership verification, a watchdog, bounded capture
  and unconditional cleanup with bounded acknowledgements.
- [Rust harness](../../tests/equity_supervised.rs): the ignored parent and child
  require exact selection, release/Windows and the existing workload/authorization
  guards. The public child cannot enter range_equity before connect accepts START.
- [Rust supervisor](../../tests/support/pe3_supervisor.rs): BUILD_INPUTS embeds
  eleven files and validates disk bytes. The parent obtains current_exe, spawns
  that executable with the selected child entry, assigns its Job, validates strict
  PID/nonce/entry READY and sends START only after monitoring checks.
- [Synthetic tests](../../scripts/pe3-public-range-wrapper-tests.ps1) exercise the
  outer launch/capture/filesystem/accounting controls. Their incomplete final suite
  cannot certify this proposed change.

Cargo.toml defines one unpublished edition-2024 library, no third-party packages;
Cargo.lock records only this package. rust-toolchain.toml pins 1.100.1. No build.rs
or repository .cargo configuration was found in targeted inspection. That does
not establish absence of configuration in user/ancestor directories or the build
environment; future preparation must account for those effective inputs.

## 3. Existing identity guarantees

Reuse exact ignored-test selection, authorization/workload checks, source SHA,
embedded-input comparison, native compiler guard and the current-executable child
path. Reuse the outer atomic evidence/consumption controls and both Job layers.
They already prevent many stale-source or wrong-entry cases.

Neither candidate path naming, a repository string in a binary, source SHA,
an environment variable nor a printed digest independently authenticates the
actual process image. Embedded inputs do not prove compiler options, trusted
toolchain provenance or a particular binary hash. A Git blob ID is not a file
SHA-256. Owner approval remains a human decision, not an automatic build result.

## 4. Missing guarantees and threat boundary

Missing: a reviewed build-to-artifact record; stable artifact/path identity from
approval validation through launch and child lifetime; actual parent image binding;
explicit child image validation before calculation START; retained identity results
that fail closed on uncertainty.

**Proposed trust boundary:** trusted Windows kernel/local filesystem, compiler,
linker and reviewed launcher/supervisor code; ordinary concurrent builds, stale
artifacts, mistaken selection and file/path replacement are in scope. Administrator
or same-user process injection, compromised OS/toolchain, malicious storage drivers,
runtime memory patches and complete loaded-DLL attestation are not solved by T01.
The promise is the reviewed main executable image under these assumptions, not
proof that every instruction or system DLL is benign. No protection is weakened.

## 5. Required identity contract

| Identity | Required binding |
|---|---|
| Source | Full reviewed clean commit, repository/origin/branch, fixed build-input list with byte hashes; unchanged at preparation and invocation |
| Configuration | Native x86_64-pc-windows-msvc, release test target, Rust 1.100.1, exact compiler commit/Cargo/linker/SDK identities, locked dependencies, exact build arguments and approved effective configuration/environment |
| Artifact | Owner-reviewed manifest identifies the unique compiler-produced test executable, absolute approved path, length and SHA-256; never infer newest matching filename |
| Parent process | Explicit application path is the pinned approved file; returned suspended process handle is queried and bound to that same file object before resume |
| Child process | Same pinned executable object; parent checks actual child image through its process handle before START, and child holds/checks its own binding before READY |
| Workload/context | Exact public parent/child entries, existing authorization, source, fixed range, attempt/manifest identity, nonce and resource envelope; no broad ignored selector |
| Evidence | Reviewed build manifest plus attempt-bound file-object, process-image, child and protocol records, outcomes, consumption and cleanup, with independent review |

All comparisons are exact validated values. Missing, duplicate, malformed, unknown
schema, mismatched or unqueryable required identity means reject. File IDs identify
a local file object, not content approval or a portable artifact ID; SHA-256 binds
content, while retained handles keep the selected object stable during invocation.

## 6. Options and trade-offs

| Option | Approach/guarantee | Limitations and changes | Compatibility, tests and cost |
|---|---|---|---|
| A. Keep Cargo at invocation and observe its child | Discover selected artifact and gate it before useful work | Cargo JSON alone cannot prevent a rebuild or process-selection race; reliable interception requires new process/launcher integration or trusted self-attestation tied to approved bytes | Retains command shape but materially complicates process control, negative tests and maintenance; Windows-specific enforcement still needed |
| B. Prepare with Cargo; directly launch the approved pinned test artifact | Separate build/approval from invocation, remove runtime selection, pin file/namespace and validate suspended parent plus child before START | Changes the frozen wrapper's genuine invocation path and Rust identity gates; supported local filesystem and native API evidence required | Reuses libtest parent/child selectors, Job/capture/accounting and Rust logic; focused race/identity tests; moderate Windows interop, no new package/framework |
| C. Dedicated compiled launcher/runner | Separate program owns manifest and image verification | Adds another executable approval/build/provenance chain and duplicates or relocates current launch controls | Possible future architecture, but highest implementation/review/maintenance cost now; cross-platform packaging adds work without removing OS-specific identity requirements |

**Recommend B.** It removes the independent selection that causes T01 and reuses
the existing suspended contained launch. A self-reported hash alone is insufficient;
neither signing infrastructure nor another launcher is necessary for this scope.
All options need Windows-native verification; none makes operational PE3 execution
portable to Linux. Portable parsing/policy tests may run there in future authorized
CI, but cannot certify Windows sharing, file identity or Job behavior.

## 7. Recommended architecture and lifecycle

### A. Separate preparation and approval (no calculation)

Under separate future build permission, prepare only the existing integration-test
artifact with release/locked/no-run and Cargo JSON build messages. Proposed fixed
preparation arguments are cargo test --release --locked --no-run --test
equity_supervised --message-format=json; this is specification text, not a command
executed in this task. No ignored test or full permit is selected during preparation.

Parse bounded JSON messages, require successful build completion and exactly one
matching compiler-artifact executable for this package/manifest/test target,
release configuration and native host target. Reject missing/ambiguous artifacts,
unexpected target/profile, path outside the existing native target/release/deps
tree, or any failed build. Do not use a glob, latest timestamp or binary listing
as selection authority. Cargo's [documented JSON artifact messages](https://doc.rust-lang.org/cargo/reference/external-tools.html)
provide build output identity; they do not provide owner approval or proof of a
byte-reproducible build.

Preparation inventories approved effective Cargo configuration (including relevant
ancestor/CARGO_HOME configuration), compiler/Cargo binaries, linker/SDK, target,
profile options and environment. Default policy rejects unreviewed RUSTFLAGS,
encoded flags, compiler wrappers, target overrides and injected build settings.
Any permitted nondefault value must be explicit in the reviewed build record.
Do not collect credentials or dump the whole environment. Unknown effective inputs
block approval rather than being described as a standard build.

Create a bounded immutable schema-v1 artifact manifest as future evidence, not a
new repository configuration. Fields: source/repository identity; target/package;
full build-input path/hash inventory; toolchain/configuration identities; build
arguments and successful artifact message; approved path/length/SHA-256; exact
parent/child selectors and workload; resource limits; review/owner approval
reference. Parse at most 16384 UTF-8 bytes; reject duplicate object keys before
JSON conversion can discard them, unknown fields and out-of-range numbers. Hash
fields are exactly 64 lowercase hex characters, source SHA 40, attempt ID 32;
file length is a checked nonnegative u64, volume serial 16 hex and file ID 32 hex.
These proposed bounds do not enlarge existing evidence budgets; reject a packet
that cannot fit the existing allowance. The source closure includes any new
support file and its embedded-input
definition, not just today's eleven files. Artifact review and execution permission
are separate; a manifest is evidence, not a reusable permit.

After approval, any changed content/configuration/source or rebuild invalidates
that artifact approval. There is no build, Cargo call, artifact copying, automatic
repair or selection fallback inside the genuine invocation stage.

### B. Pin the selected object and namespace

The future wrapper acquires a read-only/no-write-delete manifest lease, reads one
bounded byte buffer and computes its SHA-256 against a separately owner-reviewed
manifest digest before parsing that same buffer. A digest stored only inside the
manifest or a mutable approval-reference string is not its approval authority.
Keep the validated immutable in-memory record and manifest lease through terminal
publication. Repeat existing clean source/toolchain/workload guards and acquire
a noninheritable artifact lease before hashing. Support normal local NTFS paths
only initially; reject remote/device,
alternate-stream, reparse, delete-pending, nonregular or noncanonical paths and
unsupported identity APIs. Extend the existing handle-based ancestor traversal to
open existing directories without creating anything. Ancestor leases must prevent
both rename/delete substitution and in-place reparse-target modification: require
read/list/attribute access with FILE_SHARE_READ only, excluding conflicting write
and delete access, and reject acquisition failures. Existing no-delete leases
alone are insufficient. Record each ancestor's file identity and non-reparse status;
recheck those held handles before root creation and at root-image comparison.
Keep their protective leases throughout child START/execution/cleanup. The leases
must prevent mutation between checks; repeated checks alone
cannot close a race. Native review/tests must establish these sharing semantics for
the supported directory operations. Lexical normalization or pinning only the leaf
is insufficient. Unsupported semantics block the design's runtime gate rather than
permit a weaker fallback.

Open the existing executable with read access and FILE_SHARE_READ only: no write
or delete sharing. Hash the retained handle's bytes, compare length/SHA-256 with
the manifest, and record volume serial plus 128-bit file ID from FileIdInfo.
Microsoft documents that incompatible existing writes/writable mappings or delete
access conflict with those share restrictions; the restrictions persist while
the handle is open. See [CreateFileW sharing](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew).
An inability to acquire/maintain the lease is failure, not permission to relax it.

The lease and ancestor handles stay live and noninheritable through parent/child
execution, cleanup acknowledgement and terminal evidence publication. Release
only during final disposal. Files remain in place; no new staging/copy subsystem
is introduced. A concurrent build may be denied access and must not trigger a
fallback or retry. Recheck object metadata after hashing; changed or uncertain
identity is rejected. File-object IDs are for this open lifetime, not long-term
reuse across reboot/copy or proof of cryptographic content.

### C. Bind the outer process before resume

Core.Run's future identity-enabled path consumes the validated lease, not an
unrelated caller-supplied executable string. Supply the exact absolute executable
as CreateProcess's application name and only the existing parent libtest arguments:
pe3_public_range_supervisor, --ignored, --exact, --nocapture, --test-threads=1.
There is no Cargo process in this invocation. Preserve creation-time Job-list
assignment, restricted inherited handles, suspended startup and membership check.

Before resume, query the returned process handle using
[QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew).
Resolve/open its returned path within the pinned namespace and compare its volume/
file ID to the lease, plus approved path policy and length. The existing digest
was taken from that retained immutable object; another pathname hash is not the
proof. [FILE_ID_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info)
defines same-object comparison using volume and file ID together. Querying a
process path alone is not an API returning the mapped backing-file handle;
the inference depends on the stable namespace and no-write/delete leases.

Arm/retain the existing watchdog before resume. Unsupported queries, mismatch,
early process exit, lease loss or expired deadline cause termination/cleanup of
the still-suspended root without resuming it. No application entry code has run
before this check under [CREATE_SUSPENDED semantics](https://learn.microsoft.com/en-us/windows/win32/procthread/process-creation-flags).
This is a proposed guarantee requiring native tests, not a claim tested here.

### D. Bind the Rust parent and calculation child

Add a bounded BindingContext with schema, attempt ID, source SHA, manifest SHA-256,
approved artifact SHA-256 and observed volume/file ID. The wrapper supplies it
only on its validated path. These fields are correlation data, not authorization;
preserve all existing authorization/source/platform/workload guards. No secret
token enters identity evidence. The genuine public parent rejects absent or
malformed binding context before creating a calculation child.

The parent opens current_exe with a separate read-only/no-write-delete lease,
obtains its object identity and compares it to the validated context. Keep this
guard to final child cleanup; the outer namespace lease is still required. The
approved parent was already externally checked before resume, so Rust need not
introduce a second SHA-256 implementation or trust an environment digest as proof.
Use the already selected current-executable path for the sole child, never search
for another executable. Bind the existing fresh parent nonce and attempt context.

After spawning/assigning the child using the existing owned-child path, query its
image using its retained OS process handle and compare the opened file object to
the parent's retained artifact. Child startup also opens/checks its own read lease
against the same context before READY and retains it until return. Only a unique,
strict existing READY plus successful parent-side image comparison can permit
the unchanged nonce-bound START. A child self-report alone cannot establish binding.

The Rust child is currently not created suspended: startup/identity/IPC code may
run before the parent checks its image. This design guarantees rejection before
genuine calculation, not before every child instruction. The pinned same-file
selection and trusted reviewed child code enforce no range_equity before START.
Do not silently change the Rust creation/Job model or READY grammar in this task.
If implementation cannot validate this chain, stop and obtain a revised design;
do not substitute an unreviewed launcher or direct calculation-child call.

## 8. Components, interfaces and invariants

Proposed future interfaces (names are design proposals, not existing APIs):

- PowerShell Validate-Pe3ArtifactManifest returns a validated immutable approval
  record; it must not build or start a process. Use existing JSON facilities.
- Native helper AcquireExecutableLease(path, expectedSha256, expectedLength)
  returns an IDisposable lease containing handles, canonical path and FileIdentity.
  Hash reads use that lease's stream, not a second unpinned path.
- Native VerifyProcessImage(processHandle, lease) returns observed FileIdentity
  or an error; Core.Run accepts the lease on the genuine path and checks it before
  resume. Generic synthetic helper entry remains distinct and cannot select a
  genuine workload or bypass this guard.
- Rust BindingContext::parse accepts bounded fixed fields; ArtifactGuard::open_self
  and verify_child_image use small Windows FFI plus std file ownership. No JSON
  or cryptographic dependency is needed in Rust; the approved digest is externally
  established and carried only as evidence context. Isolate this support in
  tests/support/pe3_executable_identity.rs and embed that file in BUILD_INPUTS.

Mandatory invariants: no build at invocation; exact one approved file object; no
resume of a mismatched parent; no START/calculation with unbound child; no lease
inheritance/leak; no lost outer/inner Job ownership; no alternate selector; no
identity failure converted to success or unconsumed permission. Source guards and
strict protocol remain cumulative requirements. Main-image integrity does not
replace trusted compiler provenance or authenticate arbitrary manually forged
direct invocations outside the owner-approved wrapper/authorization contract.

Preserve 115000/120000 ms cooperative/child-hard limits, 130000 ms outer failure
guard, 536870912-byte memory trigger, 1048576-byte combined output including
65536-byte reserve, 250 ms monitor-gap ceiling, one calculation child and zero
retries. Outer capture retains its 983040-byte allocation. Parent/child identity
work stays within the existing monitored execution envelope; never reset clocks
or enlarge budgets to accommodate it. Preparation/outer artifact pinning precedes
invocation; D01's child-spawn-to-observed-exit clock includes child binding/startup.
Final cleanup remains separately mandatory. New records must fit existing caps.

Mandatory future changes are the manifest/selection contract, stable leases,
pre-resume parent check, pre-START child checks, embedded-input closure and bounded
evidence validation. An additional human-readable identity summary is optional;
it cannot replace the structured evidence. A new launcher, signing service,
framework, dependency or cross-platform execution layer is not required.

## 9. Failure and accounting behavior

| Failure | Required outcome |
|---|---|
| Stale source, wrong build/profile/toolchain or missing approval | Reject before invocation markers/child creation where possible; existing embedded-input rejection still applies |
| Wrong/ambiguous artifact or post-approval rebuild | Reject digest/configuration mismatch; no rebuild, reselection, copy, fallback or retry |
| File mutation/replacement or ancestor substitution | Sharing/namespace lease must prevent it; inability to pin or identity inconsistency aborts |
| Unknown actual parent identity | Never resume; terminate/reap contained root, preserve identity error and conservative state |
| Child identity/context mismatch or missing evidence | Withhold START, cancel/terminate/reap whole tree and record failure; no replacement child |
| Capture/query/lease/evidence I/O/cleanup failure | Fail closed, preserve bounded reason and observed state; no success on unconfirmed cleanup |
| Interrupted/ambiguous invocation | Retain consumed/uncertain accounting; absence of terminal result never grants another attempt |

Keep PREPARED → REVIEWED → ABOUT_TO_INVOKE → INVOKED → TERMINAL semantics and
create-new/flushed markers. Durably record conservative initiation before the
single native process-start call, including failures while creating or verifying
the suspended parent. A post-initiation binding failure remains consumed/uncertain,
not a refundable preflight. Only positively established preparation-only evidence
without invocation markers can be NOT STARTED under existing recovery rules.

Close identity handles in existing finally ownership paths after cleanup and
bounded terminal publication; publication/cleanup exceptions must not leak handles.
If cleanup is unconfirmed, maintain surviving watchdog/guard ownership safely and
report failure; do not claim indefinite protection after a host process dies.
OS/host loss retains uncertainty, not a completed cleanup guarantee.

## 10. Verification evidence

Future packets must retain: approved manifest and its SHA-256/review reference;
source/input/configuration/toolchain provenance; approval distinct from execution
permit; candidate hash/length and file-object identity; actual suspended-root PID,
creation identity, queried image path/object comparison and resume decision;
parent/child object comparisons, PID/nonce/attempt binding and whether START was
sent; exact selectors/workload; monotonic timing, resource/capture outcomes;
durable invocation state, failure reasons, cleanup and independent review.

Use bounded structured parent identity diagnostics separate from unchanged READY
and result records. Define one exact versioned record per role, reject duplicate/
missing/malformed records during final validation, and validate records against
OS observations and the manifest. Logged assertions alone are insufficient. No
reusable authorization secret is retained; redact irrelevant host details without
erasing required identity. D04 retention/recovery obligations remain applicable.

## 11. Test-first strategy (future permission required)

For every task below: write an observable regression, run it under its separately
approved test scope to establish the intended failure, implement the smallest
change, rerun targeted tests and obtain independent review. None is done here.

| Layer/case | Expected outcome and acceptance criterion |
|---|---|
| Unit: matching/wrong/missing manifest fields, digest/length, duplicate/unknown schema | Only complete exact approved identity accepted; owner-reviewed digest covers the same bytes parsed, not a changed second read; parser policy has no build/start side effect |
| Unit: stale inputs/profile/compiler, zero/two Cargo artifacts, unexpected executable target/path | Reject; no newest-file selection and no approval manufactured from JSON |
| Native synthetic: matching approved disposable executable | Root is contained and suspended, OS image/object matches leased bytes before resume; no poker entry/permit involved |
| Native synthetic: wrong candidate or substituted launch path, process-query failure | Reject before resume; numeric error and bounded cleanup evidence, no work sentinel |
| Native synthetic: writer/writable mapping, overwrite/truncate, rename/delete, hard-link write, ancestor rename/reparse swap | Lease acquisition rejects conflicting access, or mutation attempt fails while held; no false acceptance. Verify guard release after final disposal |
| Synthetic: Cargo rebuild after approval or artifact replaced before lease | Hash/configuration rejection before invocation, no automatic build or fallback |
| Rust unit: missing/partial/stale context, parent/child IDs or nonce mismatch, malformed evidence | Reject and withhold START; counters/sentinel show zero calculation/provider calls |
| Windows synthetic: matching parent and child, wrong child object, lease/query failure after spawn | Both identities bound before START; mismatch leads to full cleanup, no calculation and no second child |
| Regression: strict READY, duplicate/malformed identity records, resource/deadline/output faults | Existing protocol, caps/watchdog, bounded capture and complete cleanup still hold; new records never extend limits |
| Accounting/interruption: before marker, after marker, suspended launch failure, after resume, failed terminal publication | Positively absent invocation alone may be NOT STARTED; otherwise consumed/uncertain, no refund/retry; no overwrite |

Pure policy tests may be portable; Windows-native API/Job/race tests are mandatory
on the approved protected host. Disposable synthetic executables require their own
separately approved preparation/identity and exact bounded scenarios. Do not reuse
or recreate Defender-blocked payloads for this design. Full mandatory wrapper
suite, including both unresolved descendant cases, remains necessary after its
security gate; newly targeted T01 passes cannot replace it.

Eventual acceptance additionally requires reviewed clean committed implementation,
current-checkpoint ordinary quality/CI gates, complete synthetic coverage and
independent evidence review with no unresolved Critical/Important findings, then
separate explicit authorization for the existing one public-range calculation.
There is no automatic full-run test step or authority in this strategy.

## 12. Incremental implementation plan

All tasks are proposals. Each needs explicit owner scope and review; permission
for one never grants the next, tests/builds, frozen-script changes or calculation.
Use this design as the spec with the established TDD/executing-plans workflow
when implementation is actually authorized. No commits are prescribed or granted.

### T01.1 — Manifest and build-selection policy (recommended first)

**Objective/files:** add pure validation/selection helpers in the existing wrapper
and focused policy cases in its test script; no launch-path switch. Define manifest
fields from section 7A and binding-context serialization from section 8.
**Dependencies:** owner approves this design and explicitly authorizes changes to
both frozen scripts; security freeze remains otherwise active.
**Acceptance/tests:** incomplete/stale/mismatched manifests, zero/multiple/wrong
target Cargo artifacts and unreviewed configuration rejected; valid fixtures
accepted with no build, process, permit or production-store side effects. Test
data is inert JSON/bytes, not generated commands. RED then GREEN requires separate
policy-test execution permission.
**Review/risks:** independent schema/provenance/scope review; JSON coercion, ambiguous
selection and accidental execution coupling are the main risks. Deliverable is
independently reviewable policy; T01 remains open.

### T01.2 — Stable artifact lease and suspended-root check

**Objective/files:** extend wrapper native helper and synthetic test definitions
with existing-directory pinning, retained-handle hashing/FileIdentity and process
image comparison; expose the proposed lease/verify interfaces without enabling
genuine execution.
**Dependencies:** T01.1 interface, explicit frozen-script/native implementation
and bounded synthetic preparation/test authorization; applicable security release.
**Acceptance/tests:** matching root passes; wrong/unknown root never resumes;
replacement/mapping/ancestor cases and error cleanup in section 11 pass under the
approved NTFS/API environment. All lease lifetimes are observable and bounded.
**Review/risks:** independent Windows interop review; share compatibility, mapped
files, namespace races and resource leaks require evidence, not API assumptions.

### T01.3 — Rust parent/child binding before START

**Objective/files:** create tests/support/pe3_executable_identity.rs; modify
tests/support/pe3_supervisor.rs and tests/equity_supervised.rs for BindingContext,
self/child guards and bounded identity diagnostics. Update embedded BUILD_INPUTS
and manifest input closure to include the new file.
**Dependencies:** approved context/identity contract, T01.2 stable outer namespace,
separate Rust implementation and any unit/synthetic execution approval.
**Acceptance/tests:** missing/wrong context/image withholds START and performs zero
calculation; valid synthetic parent/child binds exact file objects; strict READY,
owned-child cleanup and caps remain unchanged. Child self-guard persists to return.
**Review/risks:** independent protocol/FFI/ownership review; early returns, stale
embedded input closure, untrusted environment fields and handle lifetimes.

### T01.4 — Integrate approved direct-parent invocation and accounting

**Objective/files:** wrapper and test script; pin/read/hash/parse the manifest
against its separately reviewed digest, consume artifact lease, remove Cargo
from genuine invocation only, wire root verification and context, preserve durable
markers and terminal publication. Update source snapshot closure for new Rust file.
**Dependencies:** T01.1–3 reviewed, explicit owner approval of invocation-path change
and frozen-script edits; separate integration-test authorization.
**Acceptance/tests:** no build occurs in execution path; exact parent selector,
one child, all limits and no retries; every injected failure preserves conservative
consumption, bounded cleanup and immutable evidence. Full mandatory suite still
requires its separately approved security/runtime gate.
**Review/risks:** independent end-to-end identity/containment/accounting review;
argument drift, success-label mistakes, evidence overflow and accidental retry.

### T01.5 — Prepared-artifact approval and acceptance evidence

**Objective/files:** future tracked review/manifest evidence under docs/reviews
using D04's approved storage approach; no new engine behavior or CI redesign.
**Dependencies:** approved committed implementation, explicit build/no-run permission,
protected host/security clearance, retention readiness and independent preflight.
**Acceptance/tests:** actual prepared artifact/provenance reviewed, quality/CI and
complete synthetic evidence applicable to the final candidate, mismatch/failure
evidence retained; obtain a distinct permit before any genuine calculation.
**Review/risks:** independent final T01 assessment; document-only approval cannot
prove native binding, and a new build can invalidate earlier artifact approval.

## 13. Risks, decisions and unchanged phase gates

Owner must approve option B, its direct-parent invocation replacing Cargo at run
time, supported local NTFS host/API policy and trust assumptions, exact manifest/
configuration requirements, and each future implementation/test scope. Both scripts
remain frozen now; this design supplies no exception. User/ancestor build settings
and linker provenance must be reviewable before artifact approval. If API or
sharing behavior differs from the proposal, stop and revise the design rather
than silently weaken the lease or substitute another execution path.

No loaded-module or compromised-host attestation is claimed. Native feasibility,
sharing compatibility with the OS image loader and complete failure-path behavior
are unverified implementation gates. Preparation records need not prove identical
binary reproduction, but must honestly bind an observed trusted build to the
approved bytes. Security clearance remains separate from identity correctness.

D01 retains its 20-second bounded offline criterion, D02 retains component costs,
D03 retains conditional uncached eligibility and D04 remains approved in principle
with unresolved custody/storage/recovery details. Historical acceptance remains
50 satisfied, 5 partial, 1 outstanding, 5 not applicable; current certification is
undetermined. T01 remains open until approved implementation and verification.
PE3 is incomplete; no merge or PE4 authorization follows.

## 14. Independent technical review and scope

Independent technical reviewer: t01_design_review. Final unresolved design
findings: **Critical 0, Important 0, Minor 0**. One Important finding was raised
and resolved: no-delete ancestor leases alone did not establish protection against
in-place namespace mutation. Section 7B now requires write/delete/reparse protection,
explicit held-handle checks and native evidence, with no weaker fallback. Review
also confirmed manifest approval binding, parent-before-resume versus child-before-
START boundaries, failure/accounting behavior and the small-task plan.

This is independent static review of a proposal, not native feasibility/runtime
certification or owner approval. T01 remains open. The final editorial note
distinguishes mandatory changes from optional report rendering.

Final read-only Git inspection: expected branch/HEAD unchanged, empty tracked diff,
and only the authorized new document untracked:

    ?? docs/design/pe3-executable-byte-binding.md

Git's global-ignore access warnings were nonfatal; no configuration was changed.
Only this design document was created. No implementation, frozen-path change,
test/build/benchmark/application/calculation, equivalent workload, artifact restore,
dependency/security change, external evidence access, stage, commit, push, merge,
reset or clean occurred. Official documentation was read to ground API assumptions;
no tool or artifact was installed or executed. Stop for owner and independent
GitHub review. PE3 remains incomplete; runtime, merge and PE4 remain unauthorized.
