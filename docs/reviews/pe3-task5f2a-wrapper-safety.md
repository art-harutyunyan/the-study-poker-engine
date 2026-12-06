# PE3 Task 5F2A — Execution wrapper safety correction

Baseline and unchanged HEAD: `c97c1d378e3deac81f930b0624f6aa1409540f1c`.
Branch: `feature/pe3-heads-up-equity`. Date: 2026-12-06, Asia/Yerevan.

**Prepared for review; runtime verification remains BLOCKED.** Independent source
review found zero unresolved Critical or Important code findings. Microsoft
Defender blocks descendant-creation fixtures. The complete synthetic
suite is not green and this wrapper is not ready for genuine execution.

**No real equity calculation, genuine permit, execution authorization variable,
production consumption marker or production attempt was performed.**

## Preflight, scope and implementation plan

The expected repository, origin, feature branch, exact HEAD and fully clean
tracked/untracked checkout were verified before changes. No PE3 variables or
equity/reference/Cargo/rustc processes existed. Rust 1.100.1 MSVC, compiler
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, LLVM 23.1.5 and Cargo 1.100.1
were active. Git used command-local safe.directory; no persistent configuration
or permission changed. Global-ignore access warnings were nonfatal.

Read AGENTS.md, [PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[acceptance audit](pe3-final-acceptance.md),
[5F1 evidence](pe3-task5f1-public-range-harness.md),
[5F2 NOT STARTED report](pe3-task5f2-public-range-result.md), and
[5E3 evidence](pe3-task5e3-reversed-b-result.md).
The untrusted old ignored draft was read, never executed or modified.

The detailed owner specification supplied the design. The plan, recorded here
under the three-file restriction, was: reproduce I1/I2/M1 with synthetic contracts;
implement atomic creation and leases; implement process-tree ownership and bounded
capture/cleanup; implement durable monotonic accounting; preserve inert/fixed future
guards; verify synthetic RED/GREEN, Cargo gates and independent review.
Review focus included directory races/reparses/rename, descendants retaining pipes,
post-launch exceptions, partial evidence, unconfirmed cleanup and automatic retries.

## I1 correction: atomic filesystem creation

NtCreateFile uses FILE_CREATE and FILE_DIRECTORY_FILE relative to a locked
parent handle: exclusive creation and opening occur atomically. Every existing
object rejects; no Test-Path/idempotent CreateDirectory exclusivity remains.
Ancestors are opened component by component with FILE_OPEN_REPARSE_POINT,
validated as ordinary directories, and retained with no delete sharing.
The created directory remains leased too. List-directory access is requested:
a RED rename test demonstrated that attribute-only handles allowed rename.
The corrected lease rejected Directory.Move.

UNC/device/noncanonical/invalid/alternate-stream paths, reparses and unexpected
objects fail closed. Existing objects are never overwritten or deleted.
Four simultaneous creator processes produced exactly one winner and three rejects.

## I2 correction: tree, capture and cleanup

CreateProcess uses a creation-time Job-list attribute, CREATE_SUSPENDED and
explicit membership verification before resume. Kill-on-close has no breakaway
permission. A handle-list attribute limits inheritance to the output pipe/NUL
stdin; Job handles are not inherited. Unsupported operations fail closed.

Stdout/stderr share a byte-preserving overlapped named pipe. There are no
foreground capture readers or blocking synchronous pipe reads. Polling records
observed/retained bytes and overflow, with bounded retention. An independent
background watchdog and the monitor enforce the outer process deadline.

All post-launch outcomes enter finally: terminate the Job; bound root-exit and
active-members-zero acknowledgement; cancel pipe I/O; bound completion
acknowledgement; close streams/handles; bound watchdog shutdown. Unstarted threads
are never joined. Output disposal has its own finally, even if Flush(true) fails.
Numeric process exit is read after exit acknowledgement. Unconfirmed members,
capture, output disposal or watchdog shutdown prevent success.

The watchdog owns a separately duplicated noninherited Job handle and closes it
in its own finally. Main closes that duplicate only if the watchdog never started.
It can safely close its original handle even when joining times out: a live
watchdog cannot use a recycled main-thread handle. Pending watchdogs are tracked.
The delayed-watchdog regression requires non-success, then explicitly waits for
the actual background watchdog to finish.

Synthetic orphan-report/cleanup-report injections deliberately force non-success
while physical cleanup still runs. Even a future clean Cargo exit is labelled
PROCESS COMPLETED pending independent actual-range evidence validation.

## M1 correction: durable consumption

New-Pe3Marker uses FileMode.CreateNew and Flush(true); existing markers never
overwrite. Add-Pe3Ledger locks the writer, durably appends bounded records and
rejects malformed, repeated or backwards states:

PREPARED -> REVIEWED -> ABOUT_TO_INVOKE -> INVOKED -> TERMINAL.

Recovery reads disk evidence, not a terminal boolean. Positively absent marker
and preparation-only evidence can mean NOT STARTED. Any marker, including an
empty/partial marker, or uncertain evidence/access means CONSUMPTION UNCERTAIN
unless INVOKED is durably established. Any valid INVOKED record means CONSUMED,
including with missing marker, truncated terminal record or failed publication.
No missing terminal record grants a retry.

Future source/attempt markers flush before the sole process-start call. Invocation
initiation is durably and conservatively recorded; actual Started/exit evidence
is separate. No resume/retry exists. These are external procedural controls,
not an internal one-use production-supervisor permit.

## Future guards and limits

Inspect is inert with respect to execution/permits/attempts; Library loads test
helpers. Execute requires explicit future owner approval, exact reviewed runtime
source, wrapper/executable hashes, review reference, fixed input and separately
supplied SecureString authorization. Only its digest is embedded, never a reusable
valid token.

Only pe3_public_range_supervisor can be selected; never the child directly.
Fixed input: `As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1`.
Hero As Kh; Qc Qd/As Ac/2c 3d weights 3.0/10.0/0.0;
conditioned Qc Qd probability one; maximum one exact matchup.

Future gates bind checkout/origin/branch/clean status/source, Rust 1.100.1 MSVC,
compiled manifest path, reviewed binary hash, eleven build inputs, absent PE3
variables, competing-process absence, exact shared mutex and established sibling
store. Only invocation-owned environment variables are cleared on failure.
Metadata must fit the reserved budget before invocation; historical files are
inventoried without overwriting.

Limits remain 115000/120000 ms cooperative/child-hard, 536870912-byte memory
trigger, 1048576-byte combined output, 65536-byte reserve, 250 ms monitor gap,
maximum one matchup and zero retries. The outer Cargo guard is 130000 ms and
does not enlarge the Rust child watchdog. Capture cap is 983040 bytes.

## RED/GREEN and runtime evidence

Initially PowerShell Restricted policy blocked script loading (exit 1,
UnauthorizedAccess); these were infrastructure failures, not RED. The owner
explicitly approved process-only RemoteSigned. No user/machine policy changed;
final parent scopes remained Undefined.

| Regression | RED observation, followed by targeted GREEN |
|---|---|
| Legacy directory mechanism, recreated with disposable data | Existing directory accepted; exit 1 |
| Legacy consumed flag, synthetic marker | False unconsumed after marker; exit 1 |
| Legacy capture source contract, read only | No Job containment/termination; exit 1 |
| Missing new API | Missing native implementation; exit 1 |
| Rename substitution | Attribute-only lease accepted Directory.Move |
| Watchdog-start injection | Unstarted-thread Join aborted finally |
| Flush injection | Dispose skipped and output file remained locked |
| Future literals | Broken path escapes/shared-mutex mismatch |
| Watchdog handle lifetime | No independently owned handle |
| Environment ownership | Missing conditional cleanup for caller variables |

The delayed-watchdog timing seam was strengthened after an intermediate selected
run showed the artificial delay did not always exceed timeout plus cleanup.
The corrected targeted test returned 1 passed / 0 failed, numeric exit 0.

The full pre-final suite returned **21 passed / 1 failed, exit 1**. Its remaining
failure was root-exits-before-descendant: native CreateProcess was denied with
**Win32 error 5 before launch**. Defender Operational event **1116**, record
**14703**, at **2026-12-06T14:44:31.9238221+04:00**, identifies that exact encoded
PowerShell command with **!#SLF:CMD_HSTR:General.ML.B**. Adjacent record 14704
reports the detection too. This verifies a security block; no false-positive or
malware determination about the wrapper is claimed. No Defender exclusion or
setting changed. After confirmation, that command was not retried or re-encoded.

Sandbox ancestor traversal failed closed at C:\Users\Lenovo
(NTSTATUS 0xC0000022). Approved outside-sandbox synthetic runs verified the
directory primitives without weakening checks or changing permissions.

Final selected-suite command (synthetic only):

    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File scripts/pe3-public-range-wrapper-tests.ps1 -Only '^(?!root exit with).*'

Result: **21 passed / 1 failed, numeric exit 1**, with the known blocked root-exit
fixture explicitly excluded and retained in the suite. The new failure was the
child/grandchild timeout fixture: it no longer established either PID-file
handshake, and its root capture contained CLIXML plus an empty descendant PID.
Defender event **1116**, record **14716**, at
**2026-12-06T14:59:50.0876532+04:00**, records the newly blocked synthetic child
command with the same detection name; record 14717 is adjacent corroboration.
Read-only decoding of the recorded command prefix confirmed its unique synthetic
temporary path and child.pid handshake filename; the recorded Base64 was
truncated, so no complete-command decoding claim is made.
No further synthetic tests were run after confirming this second security block.
Neither fixture was removed or altered to evade Defender. Both remain uncleared
runtime gates; the complete suite cannot be called passing.

Supported cleanup fixtures verified root exit, Job active count zero, reader
shutdown, output disposal and watchdog shutdown. Actual PID-file handshakes
proved both descendant generations existed before timeout and were gone afterward;
examples: **35188/38800** and **30776/15144**. Orphan/cleanup-report injections
cannot claim success. All observed synthetic roots/descendants and tracked
watchdogs must be gone at suite completion. The final suite's observed roots
were confirmed gone: 37776, 37308, 35956, 32200, 28160, 27832, 27324, 17432,
35136, 29984, 38572 and 25348. Its tracked watchdog count was zero. The
second blocked fixture did not launch the required descendant generations, so
their absence is not new evidence of descendant termination. An early RED
cleanup-failure temporary directory was removed after its test process exited.

All synthetic markers/ledgers/directories use unique disposable OS-temp paths,
not the external production evidence store. Early negative tests selected Execute
without approval solely to verify immediate missing-approval rejection. They
stopped at the first guard before runtime evidence or authorization preparation.
Those calls were removed; final tests never select Execute. No genuine execution
body, Cargo equity invocation or valid execution authorization was used.

## Independent review

Separate read-only reviewer wrapper_safety_review initially found Important
future-path/mutex, disposal/thread-start and descendant-evidence issues; later it
found the watchdog raw-handle lifetime race. All were corrected with regressions.
Final source assessment: **zero unresolved Critical or Important code findings**.

The reviewer explicitly left the Defender-blocked runtime gate uncleared:
the wrapper must not be described as fully verified or ready for genuine execution.
No reviewer script/test/build/calculation, environment/marker change or Git
mutation occurred.

## Ordinary gates and exact scope

| Command | Result |
|---|---|
| cargo test --locked | PASS: 195 passed, 18 ignored, 0 failed; 0 doc tests; exit 0 |
| cargo fmt --all -- --check | PASS, exit 0 |
| cargo clippy --all-targets --locked -- -D warnings | PASS, exit 0 |
| cargo check --all-targets --locked | PASS, exit 0 |
| git diff --check | PASS, exit 0 |

All ignored real-equity/range/reference/calibration entries stayed unselected.
No Rust mathematical/supervisor/test source, Cargo/CI, old report or audit changed.
Only three new files exist:

- scripts/pe3-public-range-once.ps1
- scripts/pe3-public-range-wrapper-tests.ps1
- docs/reviews/pe3-task5f2a-wrapper-safety.md

Final script SHA-256 identities:

| File | SHA-256 |
|---|---|
| scripts/pe3-public-range-once.ps1 | 1cf17277721783e06ede475641becf822af77d294d3f2d92dc5bf2c272f8e292 |
| scripts/pe3-public-range-wrapper-tests.ps1 | 311d3cdc662f19869070ed2ee4b91e49f62958026fff31507fcfb0b08981f6b3 |

Verified final status (all three files untracked; no staged or tracked changes):

    ?? docs/reviews/pe3-task5f2a-wrapper-safety.md
    ?? scripts/pe3-public-range-once.ps1
    ?? scripts/pe3-public-range-wrapper-tests.ps1

Final PE3 environment enumeration and equity/reference/Cargo/rustc process
enumeration were empty.

## Limitations and remaining gate

An in-process wrapper cannot guarantee completion under hung kernel/storage,
abrupt OS/machine failure or forcible host termination. Creation-time Job
kill-on-close mitigates host death after containment takes effect. Durable
records preserve uncertainty. On unacknowledged I/O cancellation, native buffers/
events are retained instead of unsafely freed and cleanup is unconfirmed.
Canonical local-drive paths and supported Job-list/overlapped APIs are required.

The blocked descendant scenarios are not fully verified in the final environment.
Resolve the security/testing blocker through an owner-approved review path; no bypass is
proposed. Require a passing full synthetic suite, review, a committed clean
checkpoint and separate future owner execution approval before any real run.
No PE3 acceptance, PE4/PokerCoachApp work, commit, push, merge or deployment occurred.

## Primary API references

- [NtCreateFile](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntcreatefile)
- [Job/handle-list process attributes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)
- [Job objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)
- [PeekNamedPipe blocking caveat](https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-peeknamedpipe)
- [Cancellation is not completion](https://learn.microsoft.com/en-us/windows/win32/api/ioapiset/nf-ioapiset-cancelioex)
