# PE6.4-P2.6-A — Rust-native genuine payoff generator design

Date: 2026-12-11 (Asia/Yerevan). Owner: Arthur Harutyunyan.
**Design and bounded P2.6-B implementation owner-approved; genuine workloads remain unauthorized.**

## 1. Acceptance, checkpoint and evidence

The P2.6-A request explicitly accepts [P2.5-C](pe6-4-p2-5-c-evaluator-adoption.md)
and closes scoped P2.5 A/B1/B2/C after external review, CI #86 and ordinary
308 passed /0 failed /6 ignored. Production exact_equity uses the checked direct
seven-card evaluator; the subset reference remains independent. Historical B1
20.489677078× and B2 14.123631122× speedups are not new measurements here.
R2 remains FAILED/INCOMPLETE with **0 Critical /2 Important /1 Minor open**.
The generator design responds prospectively; it does not close those findings.

Read-only preflight verified clean initial working tree including untracked files,
branch `feature/pe6-independent-verification`, HEAD
`1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3`, accepted B2
`aab44154f5ae589abe31829c9bd133651da6a33c` ancestry, and exactly the five adoption
paths: evaluator.rs, evaluator/direct_seven.rs, equity.rs,
equity/evaluator_comparison.rs and the C review document.
[PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9) is open,
unmerged and at this HEAD. [CI #86](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48842346845)
completed successfully. Actual job logs inspected read-only:

| Existing job | Job ID | Actual result across 26 targets |
| --- | ---: | --- |
| Verify (windows-latest) | 150185460196 | 308/0/6; A, census and B2 adapter passed |
| Verify (ubuntu-latest) | 150185460884 | 308/0/6; A, census and B2 adapter passed |

Both jobs also passed formatting, Clippy and compilation. This is inspection of
existing CI, not an operating-system investigation or a new workflow invocation.
No historical allowance is reused. Governing context is AGENTS/README, approved
PRD/architecture/roadmap, mathematical specification and ADR-0005–0008; applicable
PE2/PE3, P1/P2.1–P2.3, original/R1/R2/R3 and P2.5/A/B1/B2/C evidence is retained.
No mathematical or historical body is edited.

## 2. Existing APIs, exact work and orientation

| Existing implementation | Reuse / constraint |
| --- | --- |
| Card, Combo, PrivateDeal, game::Position | Checked exact cards; SB/Hero and BB/Villain roles, not 169-class equity |
| CanonicalCatalog::build / representatives / statistics | Sealed ordered inventory; reuse algorithm and reported budgets |
| SourceInventory::prepare / mappings | One association pass over that catalog, immutable thereafter |
| production exact_equity | Direct evaluator through existing generic kernel; every-board control checks, typed errors, complete-only output |
| ExactOutcomeCounts::new / CanonicalOutcomeRecord::new | Checked W,T and self reversal; counts must already be canonical |
| SourceManifest / ImplementationClaim | Declared method and bounded implementation claims, not execution attestation |
| encode_candidate / SourceCandidate::validate | Existing framing, ordered complete coverage, immutable owned validated records |
| private source_identity | Normative domain-separated identity; reuse, never reimplement in generator |
| utility / CLI / B2 | Preserve utility mathematics, CLI policy and independent reference; no subprocess equity execution or B2 rerun |

Accepted inventory: 1,326 combos, 1,624,350 ordered compatible deals, 93,769
suit-only classes, 47,008 combined representatives, 247 self reversals, orbit
sizes 6/8/12/24/48; 2,652 strategic information sets stay unchanged.
Each calculation has N=1,712,304 boards; W+L+T=N; W,T are checked u32,
L=N−W−T. Equity numerators are 2W+T and 2L+T over 3,424,608.
Fresh complete success means **47,008 calls /80,491,986,432 boards /
160,983,972,864 seven-card entries**. These are source-derived counts, not
instrumented hot-loop measurements.

Source inspection confirms each initialization (also each independently approved
resume/assembly process that needs sealed inventory):

| Operation | Transformations | Compatible visits | Address checks | Covered deals |
| --- | ---: | ---: | ---: | ---: |
| Catalog build | 2,256,384 | 1,624,350 | 1,758,276 | 1,624,350 |
| Inventory prepare | 2,256,384 | 0 | 0 | 0 |
| Total | 4,512,768 | 1,624,350 | 1,758,276 | 1,624,350 |

Catalog visits all 1,326² addresses and applies 48 transformations to each of
47,008 discovered orbits. Inventory constructs one mapping per representative.
Existing tests assert these exact totals. Initialization is once per approved
process, not once per worker or board; budget before allocation, keep actual
capacities, and retain usage after failure. No such initialization runs now.

For task ordinal i take `inventory.mappings()[i].canonical().deal()` and obtain
SB/BB combos through Position. Verify its tuple/key against the frozen plan row.
Call public exact_equity once. Require full N and checked conservation/numerators;
checked-convert W,T and construct ExactOutcomeCounts and CanonicalOutcomeRecord
using that same sealed mapping. A mapping's `original`/orientation describes a
requested deal, not a command to reverse canonical results. Counts enumerated on
the canonical deal are stored directly: **never apply an extra reversal**.
Self reversal requires W=L; T remains genuinely calculated.

All 47,008 complete-run records are fresh. Original pilot/R2/B2 results and
synthetic records are comparison evidence only. A separate calibration root must
never seed the complete source. Only verified committed records of the same
generation identity may survive an explicitly authorized continuation.

## 3. Architecture and exact proposed implementation scope

**Recommended:** a private module owned by a small developer binary, coordinator
also serving as the single logical journal writer, bounded scoped workers and
append-only session segments. No distributed service, database, async runtime,
process supervisor or new dependency. Standard-library channels plus existing
sha2 suffice. A separate writer thread adds another failure/queue boundary without
benefit here. A mutex-protected shared Receiver is possible but unnecessary;
per-worker dispatch avoids lock ownership and hidden task claims.

Proposed ten paths, requiring explicit implementation approval:

| Path | Responsibility |
| --- | --- |
| NEW src/bin/payoff-generator.rs | Argument parsing/main, private path-included generation module, no automatic execution |
| NEW src/generation/mod.rs | Immutable plan/authority types, admission/state projection, coordinator/workers, CLI operations |
| NEW src/generation/journal.rs | Bounded codecs, sole file writer, lock, replay/recovery |
| NEW src/generation/assembly.rs | Self-contained P2.3 encoding/validation and candidate-file persistence helpers |
| NEW src/generation/tests.rs | cfg(test) deterministic injected-executor/fault fixtures |
| src/matchup_source.rs | Add only the approved encoder-plus-identity API below; normative algorithms unchanged |
| tests/matchup_source.rs | Reuse its sole complete synthetic fixture/inventory for one assembly/readback case |
| AGENTS.md | Append only `--bin payoff-generator` to ordinary selection |
| .github/workflows/ci.yml | Same binary-target addition only; platforms/toolchain/shell unchanged |
| This document | Design, later approval/plan/evidence; no additional framework reports |

The binary includes `../generation/mod.rs` privately; generation code imports
public study_poker_engine APIs. No lib.rs or Cargo.toml change is needed for the
auto-discovered binary. All test injection is cfg(test), never a production CLI
provider/flag. Production workers always call genuine exact_equity. Tests carry
Synthetic kind in plan/journal/manifest; their roots and publication cannot be
mistaken for a GenuineComplete lineage. No generator API is exposed to application
backend/solver requests. Existing evaluator/equity/canonical/outcome/utility bodies
and P2.3 wire schema stay unchanged.

## 4. Immutable plan and explicit authority

GenerationPlan is an owned immutable value and create-new bounded binary file,
maximum 1MiB. Version1 encoding has fixed field order, little-endian integers,
length-prefixed bounded UTF-8 strings and no optional unknown fields. Fields:
magic/version/kind; generator/evaluator claims; eight accepted rules/encoding
identities and source version; N/count; ordered inventory rows; scope bitmap;
normalized approved absolute root; initial/max worker configuration; per-task,
session/cumulative time, attempts/board, scoped data/stack and disk limits;
zero-automatic-retry/continuation policy; owner approval reference. Reject unknown
versions, trailing bytes, nonzero reserved bits, bad lengths or overflow.

Each inventory row is tuple[4], key:u32, orbit:u8, self-reversing:u8 (10 bytes);
ordinal is its position. Full table=470,080 bytes, scope bitmap=5,876 bytes.
Reconstruct/verify against the actual sealed inventory before execution or mutable
recovery. Digest is SHA256(domain `the-study/p2.6/plan/v1\0` || exact canonical
plan bytes); a separately domain-tagged digest binds the inventory table. Root
UTF-8 path is bounded to 1,024 bytes; unsupported paths fail, not get lossy encoding.

ImplementationClaim constraints are reused: ID 1–64 bytes, ASCII alphanumeric
first then alphanumeric/._-; version ≤32 bytes, three decimal u32 components,
no leading zeroes; revision exactly 40 lowercase hex characters. Genuine execution
must use an actual reviewed **committed** generator checkpoint and verified adopted
evaluator identity, not an uncommitted parent's HEAD. Proposed component IDs are
study-native-generator / study-direct-seven, version1.0.0, subject to approval;
revisions remain pending actual commits. The package's0.1.0 is not attestation.
A small reviewed source/build manifest and release-binary digest may bind the
actual later execution; define its actual files/count at that future gate, not a
custody framework. Hashes/claims identify content; they do not prove execution.

SessionAuthority is a separate bounded (≤1MiB) immutable owner-approved file:
PlanID, monotonic session ID, previous authority digest, exact sorted task scope,
worker count, new-attempt cap and N-multiple board cap, wall/data/disk limits,
explicit unresolved-attempt retry set and approval reference (≤128 UTF-8 bytes).
Its digest and scope digest enter SessionOpened. No implicit full scope/default
workers. Proposed implementation parsing ceiling16 workers is a safety bound,
not an approved production count; B verification covers only P=1,2.

The plan binds initial limits and an explicit extension policy: only separately
owner-approved authority amendments may add attempt/board/time capacity or
retry an unresolved representative. They append to the authority chain; they
never rewrite original plan/consumption. Mathematical/source compatibility must
stay identical. Committed representatives cannot be re-admitted. Neither file
cryptographically authenticates the owner; the real execution approval and reviewed
identity are external prerequisites. Implementation approval grants no genuine scope.

## 5. Workers, credits and shutdown

Use standard scoped threads; each worker owns one task Receiver from
`sync_channel(1)`. The coordinator owns all task senders. One shared bounded
result channel has capacity P and clonable senders, one coordinator Receiver.
Receivers are not cloned. Workers borrow immutable mappings/plan, use local
equity state, and never hold a lock or journal handle while calculating.
The [standard channel contract](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html)
supports this bounded multi-producer/single-consumer arrangement.

One credit per worker spans admission through durable terminal handling. Never
send a second task to that worker until its complete result has been validated
and durably committed. Select new tasks in ascending ordinal order; completion
order may differ. Stable identity is (PlanID, ordinal, key, session, global attempt).

| Bound | Maximum |
| --- | ---: |
| Task-channel capacity | 1 per worker |
| Queued tasks | P |
| Running calculations | P |
| Returned but uncommitted tasks (queue/worker/coordinator combined) | P |
| All admitted but not durably committed tasks combined | **P**, not sum of the rows |

The categories partition those P credits. A failed/unknown task does not free
admission capacity for retry. A worker sets shared cancellation before reporting
a typed failure or caught panic. The first coordinator-observed or shared-signaled
failure stops further admission for the session. Check the stop flag before each
admission and again after persistence, before dispatch. An admission already being
persisted may finish and remains charged, but is not dispatched once stop is
observed. This is an observable concurrency boundary, not globally instantaneous
failure detection.
Reserve attempt/N/disk capacity and durably append TaskAdmitted before dispatch.
Recheck session deadline/cancellation after persistence; a slow sync cannot grant
late dispatch. Dispatch failure is charged and recorded as known-not-started if
possible. Worker report contains actual start/end/elapsed, execution-started flag,
complete result or original typed failure/progress. No per-board logging/hashing.

Deadline passed to exact_equity is min(task absolute deadline, session deadline).
Shared cancellation is checked by the existing kernel. Coordinator observes
results/cancel requests using bounded receive timeouts (proposed100ms poll cadence,
not a workload deadline). On error, panic, disconnection, invalid result, identity,
budget or persistence failure: stop admission, set cancellation, close task senders.
Catch worker unwind around task execution and report elapsed/progress-unavailable;
also inspect unexpected finished/disconnected workers. Abort/OOM/host death is
not catchable. No automatic reference fallback or task retry.

Drain at most P terminal reports and commit valid completed results only while the
writer remains healthy; their success does not make the failed session successful.
If writer fails, freeze that segment immediately, retain live reports in bounded
failure output and let recovery classify uncommitted work. On exit/unwind, a stop
guard cancels and drops task senders and result receiver before joining workers,
so blocked recv/send does not cause a channel deadlock. Capacity P and one credit
mean coordinator persistence cannot require a worker's second send. No nested
workers. Joining/cooperative I/O are not hard termination guarantees.

## 6. Journal format and durability

Root creation is create-new, never overwrite/delete an existing root. A persistent
lock file is opened without truncation and held by one File handle under
`try_lock`; don't clone or delete that handle/path. Status uses a shared lock or
returns Busy. Mutating operations require exclusive lock; unsupported/error fails
closed. Closing the handle releases the lock, so leftover file presence is not a
stale ownership claim. These coordinate cooperating generator processes, not an
adversarial writer ignoring the protocol. [File locking and sync_all](https://doc.rust-lang.org/std/fs/struct.File.html)
are available in the pinned standard library; locks were stabilized in1.89.
Context7 served current documentation, then the official page was checked against
its displayed1.100.1 version. No local filesystem/OS capability test ran.

Journal segments `journal-<session>.bin` are create-new and append-only while
active. Fixed512-byte little-endian event frame:

| Bytes | Field |
| --- | --- |
| 0–7 | Magic bytes `TSP26JR\0` (final byte NUL) |
| 8–11 | version:u16=1, kind:u16 |
| 12–15 | length:u32, exactly512 |
| 16–39 | sequence:u64, session:u64, attempt:u64 |
| 40–47 | ordinal:u32, key:u32; MAX sentinel for non-task event |
| 48–79 | PlanID[32] |
| 80–111 | previous accepted event digest[32] |
| 112–115 | payload length:u16, reserved:u16=0 |
| 116–479 | kind-specific payload (≤364), zero padding |
| 480–511 | SHA256(domain `the-study/p2.6/journal/v1\0` || bytes0..480) |

Sequence/attempt/session increments are checked; unknown kinds/versions, nonzero
padding, illegal fields/transitions or duplicate identities fail closed. No JSON
or unbounded message payload. Exact event kinds and payload schema:

Payload notation: D=32 raw digest bytes; T=u64 monotonic session-relative
nanoseconds (u64::MAX means unavailable only where expressly allowed);
B=u8 boolean restricted to0/1; S[k]=u8 byte length followed by exactly k UTF-8
bytes/zero padding (length≤k); all numeric fields little-endian. No native enum
discriminants or platform-sized integers. In the following table fields are in
wire order; kind numbers are fixed. No implicit alignment bytes.

| Kind | Ordered payload |
| --- | --- |
| 1 Initialized | inventory:D, run_kind:u8 (1Synthetic/2Calibration/3GenuineComplete) |
| 2 SessionOpened | authority:D, scope:D, workers:u16, attempts:u64, boards:u64, wall:T, task_wall:T, data_bytes:u64, stack_bytes:u64, disk_bytes:u64, approval:S[128] |
| 3 TaskAdmitted | tuple:[u8;4], reserved_boards:u64, worker:u16, deadline:T, admitted:T, remaining:T |
| 4 TaskCompleted | tuple:[u8;4], W:u32, L:u32, Ties:u32, N:u32, started:T, ended:T, elapsed:T, evaluated:u64 |
| 5 TaskFailed | category:u8, source:S[48], board_present:B, board:[u8;5], started_flag:B, progress_known:B, evaluated:u64, started:T, ended:T, elapsed:T, limit_kind:u8, limit_value:u64, observed:u64, diagnostic_truncated:B, diagnostic:S[128] |
| 6 SessionStopped | reason:u8, elapsed:T, limit_kind:u8, limit_value:u64, observed:u64, counters:C |
| 7 SessionCompleted | elapsed:T, counters:C |
| 8 RecoveryOpened | predecessor_session:u64, prefix_bytes:u64, prefix_digest:D, tail_bytes:u64, tail_digest:D, opaque_attempts:u64, opaque_boards:u64, authority:D |
| 9 AssemblyStarted | filename:S[112], expected_identity:D |
| 10 SourcePublished | filename:S[112], bytes:u64, content_digest:D, source_identity:D |
| 11 GenerationTerminal | disposition:u8 (1Success/2Failed/3Incomplete), elapsed:T, counters:C |

C is exactly twelve ordered u64 counters: admitted, confirmed_started,
start_unavailable, reserved_boards, known_evaluated, observed_complete,
observed_validated, unique_committed, failed, cancelled, unknown, remaining;
then actual_closed_wall:T, reserved_wall:T and published:B. Unavailable live
complete/validated observations after interruption are represented by one following
B observation_unavailable, never asserted as measured zero. Failure category codes
1..9 mean equity/validation/identity/deadline/cancellation/dispatch/panic/channel/
persistence. Limit codes0..6 mean none/task-time/session-time/attempts/boards/data/
disk; stop reasons1..5 mean failure/cancel/deadline/budget/interruption. Source
retains the original typed variant name, diagnostic bounded context. Absent board
bytes are zero; present bytes are checked Card indices. Unknown progress requires
evaluated=0 with progress_known=0 (not a claim of zero work). Unavailable failure
times use MAX; completion times must be present and consistent. TaskCompleted
follows coordinator validation. SessionCompleted requires the entire authorized
scope. PlanID is already in every frame; full authority bytes remain separately
retained. All payloads fit364 bytes (largest SessionOpened=251).

Each has a fixed schema in journal.rs, fits364 bytes, and rejects unused fields;
non-task attempt0 and ordinal/key MAX are mandatory. No record-size-dependent
allocation before validating length. Full scan uses one512-byte buffer and bounded
per-ordinal state, not an in-memory journal copy.

Commit protocol: reserve logical disk space including pending terminal/session
records; write_all the full event, flush explicit buffers, File::sync_all,
seek/read back exactly that frame and verify bytes/digest/sequence, restore append
position. Only then acknowledge commit, dispatch admission or count completion
durable. Creation of plan/authority/segment files is likewise synced/read back
before references/dispatch. Readback alone is not synchronization. Failed write,
flush, sync or readback stops mutation/admission; never append past uncertain tail.

This requests file content/metadata synchronization; it does **not** establish
universal directory-entry durability, atomic rename or host/power-loss guarantees.
Portable std-only code does not claim parent-directory fsync. Lost directories,
files or previously acknowledged records invalidate recoverability and require
conservative external authorization accounting, not a fresh zero-counter start.
No filesystem/Defender investigation, process-tree supervisor or policy change.

## 7. Task state, authoritative counts and recovery

Live states: Planned → durably Admitted → execution requested/Running →
MathematicallyComplete → Validated → durably Committed. Admission/completion/
failure are journal facts; Running/complete-before-write are observations, not
durable source records. Failure, cancellation and UnknownAfterInterruption are
terminal for that attempt. Later recomputation needs a new explicitly approved
attempt identity. Completion and failure cannot both be accepted for one attempt.

Summary always separates: durable admissions; confirmed execution-started versus
unavailable starts; conservative N reservations; known evaluated boards; mathematical
complete and validated observations; durable unique committed representatives;
failed/cancelled/unknown attempts; remaining unique representatives; actual versus
reserved session time; source published flag. Recovered mathematical observations
not in committed events are unavailable, not zero. Canonical_count is the committed
bitmap popcount, including valid commits before a later failure or assembly error.

Recover only after acquiring the exclusive lock and explicit recovery authority.
Read-only status does not mutate, initialize a catalog, grant continuation or call
equity; it reports plan/journal consistency, not sealed-inventory certification.
Mutating recovery/resume/assembly reconstructs and checks the sealed inventory once
under its separately approved initialization allowance, then checks plan digest,
claims/versions, table/scope, authority chain, segments, sequences, hashes, fields
and all state transitions/canonical result associations.

| Observed condition | Permitted recovery action |
| --- | --- |
| Complete valid prefix, closed session | Reconstruct commits/counters; no new work without continuation authority |
| Durable admission without terminal record | Keep full N charge, Unknown; never silently rerun or refund |
| Full valid terminal frame present but prior sync acknowledgement unknown | Revalidate; explicit recovery sync/readback fence may establish commitment now, not claim earlier durability |
| Incomplete final frame (<512 bytes), last unsealed segment only | Preserve old bytes untouched; hash tail; new create-new segment links valid prefix/tail via RecoveryOpened |
| Final complete frame with bad checksum/version or corrupt middle record | Stop; no skipping, truncating or automatic salvage; owner disposition required |
| Missing plan/authority/segment or evidence of lost acknowledged records | Block continuation; consumption unavailable up to prior approved scope, never zero |
| Duplicate/conflicting completion or incompatible identity | Stop; no last-writer-wins or implicit replacement |
| Complete commits, failed/unpublished source assembly | Explicit assembly-only continuation; zero new equity |

A partial tail can conceal one admission write, since the sole writer cannot
proceed after that failed boundary. In addition to already charged valid admissions,
charge one opaque N/attempt if that session had remaining authorized admission
capacity; retain it as unassigned unknown work, not a committed representative.
This may conservatively charge a partial non-task event. No debit exceeds that
session's original cap. If storage loss cannot be bounded to that last frame,
this narrow rule does not apply: charge uncertainty up to the full approved scope
and block automatic continuation. Unknown elapsed for an interrupted session
retains its full reserved wall allowance. Closed-session observations are retained
separately; no automatic reservation refund.

Recovery never edits a damaged old segment or removes tail evidence. New segment
continues global sequence/hash chain at the verified prefix, explicitly linking
the preserved tail. On later replay an older segment's preserved torn tail is
allowed only when its exact length/digest/prefix is linked by the verified next
RecoveryOpened; an unlinked older tail blocks continuation. Segment/session count and actual retained lengths consume
the approved disk envelope, including abandoned candidates. An owner-approved
SessionAuthority amendment must specify any extra attempt/N/time capacity and
unresolved retry ordinals; it cannot retry committed records or change mathematical
identity. Summaries are derived from this chain, never default counter literals.

## 8. SourceIdentity adapter and complete-only publication

Choose additive public `encode_candidate_with_identity(manifest,records,budget)`
returning `(Vec<u8>, SourceIdentity)` in matchup_source.rs. The developer binary
is a separate crate, so a crate-private adapter alone would be inaccessible without
new public generator/library coupling. This helper calls unchanged encode_candidate,
existing private frame and source_identity; no copied hashing/framing algorithm.
`source_identity` hashes SOURCE_DOMAIN || first20 header bytes || manifest bytes
|| content digest. The helper returns a **candidate** identity, not provenance or
complete-coverage attestation; partial candidates remain subject to strict validation.
Existing public APIs and expected-identity checking stay unchanged. This additive
API requires explicit owner approval; no current source change.

Assembly requires GenuineComplete plan, all47,008 durable unique commits and
verified canonical associations, no missing/duplicate/conflicting records. Build
sorted records by ordinal, reconstruct approved claims and declared-exhaustive
SourceManifest, encode via the helper, then SourceCandidate::validate(expected,
inventory,budget). Existing strict format stays VERSION[1,0,0,0,0,0],12 bytes/record,
564,096 payload bytes, framed size564,324–564,504. Integrity validation remains
generation-unattested without the separately retained journal lineage.

Persist a unique create-new `source-<identity>-<session>.candidate` under the root,
sync_all, read back/compare actual bytes, and validate retained bytes again using
the same expected identity. Append/commit SourcePublished only after all succeed.
That journal event is the sole logical publication marker: consumers must verify
it and the referenced bytes, not infer publication from filename presence. No
rename/overwrite/atomic-directory claim, no partial data exposed through a complete
source API. A failed candidate file is retained; retrying assembly requires explicit
assembly-only authority/new unique destination or verified reuse of an already
complete matching unpublished candidate. Never repeat equity merely for serialization.
GenerationTerminal and exit must accurately reflect final commit/summary failures.

SourceBudget is phase-local: its maximum duration is120s, so never create one at
start of a multi-hour generation and reuse it for final assembly. Use separately
approved initialization and assembly budgets under the overall session controls.

## 9. Developer CLI and safe defaults

Proposed private binary `payoff-generator`; no args/help → usage only, never a solve.
Operations require named paths and reject missing/unknown/duplicate arguments:

| Operation | Behavior |
| --- | --- |
| plan --input FILE | Read-only bounded format/digest inspection; no catalog or equity |
| prepare --proposal FILE --root NEW --authority FILE | Authorized structural initialization only; create-new plan/root, no equity |
| status --root ROOT | Shared-lock bounded journal replay or Busy; no mutation/init/equity |
| recover --root ROOT --authority FILE | Verified recovery/new linked segment only; no equity |
| start / resume --root ROOT --authority FILE | Release-only, exact approved task set/limits; resume requires verified compatible state and explicit retry scope |
| assemble --root ROOT --authority FILE | Complete committed-state verification/assembly only, no equity |
| cancel --root ROOT --session ID | Create-new bounded stop request for that session; no journal write or equity |

Authority files are approval records, not permission inferred from CLI flags.
Start/resume cannot default to47,008 or discover tasks outside the approved bitmap.
Status/recover must never dispatch. No subprocess/PowerShell wrapper/server/API.
Cancellation request is a48-byte file (8-byte magic, PlanID32, session:u64), created,
synced/read back by the operator command; it is not authoritative generation state.
Coordinator polls the session-specific request at receive boundaries/timeout,
checks identity, sets the shared flag and records actual stop. Old requests do not
cancel a new session. Malformed/read-error requests cause fail-closed stop.
No interactive signal handler is promised; abrupt termination uses conservative
recovery. The journal writer remains the only writer of authoritative state.

## 10. Resources, cost and operational obligations

Full generation values are **not approved now**. Implementation validates explicit
task set, attempts/N reservations, worker/outstanding bound, finite deadlines,
scoped memory/stack, actual retained disk and event/session caps with checked
arithmetic. No admission after deadline/cancel; no hidden retries. Per-call and
total limits will be frozen in a future concrete plan, not inferred from B2 means.
Cooperative kernel checks cannot preempt blocked file synchronization or guarantee
thread/process termination. No hard RSS/process-tree claim.

Memory accounting uses actual capacities and type sizes: catalog reports its
construction scratch (coverage bytes1,758,276 plus1,326 combo/mask inventory and
47,008 CanonicalMatchup storage), then retains only representatives/statistics;
SourceInventory retains47,008 mappings. Add at most47,008 state/commit slots,
records, ≤1MiB plan/authority buffers each,512-byte scan frame, P task/result slots,
per-worker seven-card/counter scratch, encoded/readback source buffers and validated
owned records. Use size_of/capacity checks, not invented measured struct sizes.
Request thread stacks explicitly (PROPOSED2MiB/worker via Builder::spawn_scoped),
separate from application data; the platform may increase the requested size under
the [Builder contract](https://doc.rust-lang.org/stable/std/thread/struct.Builder.html).
Actual allocator/channel/thread runtime and RSS
remain unmeasured. A64MiB data ceiling is a candidate to validate, not a whole-process
promise;16 requested stacks alone add32MiB outside that data figure.

Disk: two512-byte events/representative give **48,136,192 bytes**, not the old
256-byte illustration24,068,096. Session/failure/recovery/assembly events, immutable
authority files, retained tails and unpublished candidates also count. Proposed
planning envelope:64MiB journal (≤131,072 frames), ≤16 sessions/authority files,
≤1MiB plan, ≤16 candidate files each≤564,504 and ≤4MiB bounded summaries;
total reserved root≤96MiB. These are proposed parser/planning ceilings, not a full
run authorization or disk/RSS measurement. Before admission reserve enough logical
disk for outstanding terminal events and session failure closure; a real disk-full
error still stops. No full-dataset rewrite per completed task or journal compaction.

Historical B2 calculation-only sequential min/mean/median/max projections remain
4.030937306 /5.405654057 /5.540838836 /6.691930914h for47,008; illustrative
1.5×max gives10.037896371h, not a bound. Low-rank selected cases are not a population
benchmark. Measure catalog/inventory, calculation, coordination, write/flush/sync/
readback, recovery, assembly and validation separately. No reuse of PowerShell
overhead. Per-call worker clocks and coordinator session clocks are distinct and
overlapping; don't add concurrent elapsed times to claim batch wall duration.

| Historical open obligation | Prospective implementation and verification |
| --- | --- |
| Detached18s processing threshold | One justified session/resource plan; actual stage costs/violated limits, no unrelated secondary gate |
| Missing live counters/failed timing | Durable admission, actual report timing/progress/limit fields, conservative unknowns and bounded failure projection; test failures before/after commit |
| canonical_count0 on failed summary | Journal-derived unique committed bitmap, retained before later failure/assembly error; dedicated accounting fixture |

These remain open historical findings until future actual verification/disposition;
design alone establishes no failure-safe generator or power-loss durability.

## 11. Exact proposed synthetic verification matrix

One new binary unit target `generation::tests::synthetic_suite`:63 deterministic
cases, internal injected executors/store/clock only. No genuine evaluator calls.
Case64 reuses the existing complete source-integrity test's sealed inventory and
synthetic records, avoiding another complete catalog. Tests use separate Synthetic
roots/claims and cannot publish GenuineComplete output.

| Group | Count | Fixed cases (each entry one case) |
| --- | ---: | --- |
| Plan/entry | 10 | plan roundtrip; invalid claim; unknown version; inventory digest; ordinal/key mismatch; empty scope; invalid workers; resource overflow; authority mismatch; missing args launches nothing |
| Workers/admission | 10 | P1; P2; forced out-of-order; duplicate admission; P-credit cap; backpressure; typed error; worker panic; result disconnect; queued cancellation |
| Accounting | 8 | reservation vs started; known partial failure; unknown progress; no refund/retry; counter overflow; committed count after failure; actual timing/violated limit; dropped uncommitted result |
| Journal codec/state | 12 | roundtrip event kinds; bad length; checksum; sequence gap; previous digest; duplicate admission; duplicate completion; conflict; unknown version; plan mismatch; padding; wrong session/attempt |
| Persistence/recovery | 14 | pre-dispatch fence; admission interruption; computed/uncommitted; durable completion; torn final; corrupt middle; incompatible resume; opaque-tail debit; writer failure; existing root; lock contention; released lock/stale file; cancel request; sync/readback failure |
| Assembly | 10 | missing; duplicate; canonical mismatch; no double reversal; sorted order; self reversal; synthetic rejected as genuine; write failure; existing destination; complete source/readback via existing fixture (case64) |

No all-byte truncation/corruption sweep or duplicated P2.3 fixture matrix. Each
small case uses ≤32 event records; task fixtures use the six fixed B2 identities
plus one exchanged request to prove orientation. Per63-case invocation construct
exactly7 small CanonicalMappings,336 transformations,0 compatible catalog visits,
0 catalog builds,0 boards/ranks. Reuse those mappings across cases. Bound injected
executor attempts≤128, hashes≤4,096 /32MiB hashed input, logical persistence calls
≤480, retained temporary bytes≤16MiB and120s cooperative body. These are measured
test-interface caps, not invented actual syscall counts; write_all may perform
multiple OS writes. Virtual clocks/barriers test order/deadlines without sleeps.

Seven of those63 cases use real temporary files: existing-root rejection, valid
commit/readback fence, lock contention, released-lock reuse, torn-tail preservation,
cancel request and existing destination. Other fault cases use the same writer/
replay logic with injected write/flush/sync/readback results. No process kill or
power-loss experiment; memory-store faults and constructed interruption do not
prove host durability. Owned fixture directories stay under target and are bounded;
no source/root overwrite or unexpected-file cleanup.

assembly.rs remains independent of coordinator-private types: its crate-visible
helpers consume the existing public SourceManifest/record/inventory/budget types.
tests/matchup_source.rs path-includes only this helper file (no nested test module)
inside its already existing complete fixture. Case64 encodes SyntheticArithmetic,
derives identity, validates, writes/syncs/reads an unpublished fixture candidate,
compares retained bytes and validates again; independent existing reference hashing
checks identity. It does not construct genuine lineage/publication. Its separate
new budget is1 encoding,3 framing attempts,94,016 record visits,≤8 hashes,
≤4MiB input/hash bytes,≤2MiB output,≤32 logical file operations,64MiB scoped data,
120s; no new mappings/catalogs. P2.3's original assertions/budget stay intact.

## 12. Finite implementation verification proposal

All allocations below require owner approval; current turn executes none.

- One focused RED invocation of the new binary's synthetic_suite: first plan
  fixture/stub only,1 fixture attempt,0 mappings/hashes/executor calls.
- One focused GREEN invocation: all63 unit cases once.
- One local final complete ordinary selection, unchanged targets plus
  `--bin payoff-generator`:63 unit cases plus case64 in existing source target.
- Conditional on separate owner Git publication, one existing two-job CI attempt,
  same target selection and fixtures once/job; six existing ignored tests excluded.
- Required fmt/Clippy/all-target compilation/Git checks; ordinary necessary
  formatting/lint corrections are not given artificial micro-quotas. No automatic
  additional mathematical/structural/fixture repetition after a failed allocation.
- Fresh independent implementation/evidence review, no reviewer workloads.

Focused command (once RED, once GREEN):
`cargo test --locked --bin payoff-generator generation::tests::synthetic_suite -- --exact --nocapture`.
No ignored flags/benchmark/release execution. Normal library/CLI and both test
targets compile; inspect help/default behavior using unit parser fixtures only.
Expected new ordinary inventory309/0/6 (one new binary unit test), not a result now.

Cumulative proposed new cases:1+63+3×64=**256 fixture attempts** across local/CI.
Four full unit passes mean28 small mappings /1,344 transformations, ≤512 fake
executor attempts, ≤16,384 hashes and128MiB hashed input, ≤1,920 logical persistence
calls; three case64 extensions add≤24 hashes/12MiB input/hash,282,048 record visits,
≤96 file calls and3 encodings. No extra complete catalog beyond ordinary targets.

Fresh existing ordinary allocation, one local + two conditional CI selections:

| Existing work | Per suite | All3 selections |
| --- | ---: | ---: |
| A reference/direct attempts | 96,466 /96,306 | 289,398 /288,918 |
| A reference-five charge | 2,022,202 | 6,066,606 |
| Mandatory census | 2,598,960 | 7,796,880 |
| B2 adapter scenarios/reference/direct/callbacks/reference-five | 45 /29 /28 /59 /546 | 135 /87 /84 /177 /1,638 |
| Zero-rank board inventory iterations | 3,424,608 | 10,273,824 |
| Existing complete catalogs | 2 | 6 |
| Symmetry/source transformation ceilings | 2,356,384 /4,516,864 | 7,069,152 /13,550,592 |

Other accepted ordinary solver/source/utility/equity fixtures retain existing
per-suite limits/independence; no new solver work or genuine range call. Actual
failed work counts toward these ceilings; additional work needs a revised approval.
The CI/AGENTS binary-selection change and additive source API require explicit
approval, not an inferred exception to earlier no-CI-change instructions.

## 13. Future genuine gates and decisions

Recommended cohesive sequence: A design; B implementation/synthetic verification;
C separately approved bounded genuine validation; D explicitly approved complete
fresh generation; E independent complete integrity/provenance acceptance. These
are gates on this one reusable generator, not five frameworks/reports.

Future C should use the actual coordinator/journal with two workers and the six
fixed B2 cases:6 new candidate calls,10,273,824 boards, no warmup/retry. Isolated
Calibration plan/root, no import into D. Record calculation clocks, batch wall,
worker occupancy, queue/coordination, journal sync/readback costs, durable commits,
exact counts, memory accounting and failure projection. Compare retained B2 values
for correctness; historical sequential timings are contextual, not a controlled
same-host/current-build scaling baseline. If controlled efficiency is needed,
propose an additional six-call one-worker run separately; do not silently double
the genuine allowance. No actual scaling implementation/execution now.

Before D the owner must approve actual committed generator/evaluator/build identity,
immutable complete plan/table,47,008 fresh representatives,80,491,986,432 base
board reservations, chosen workers/deadlines/session/cumulative wall, data/stack/
disk budgets, root, journal/continuation policy, initialization and source-validation
work, no automatic retry and final acceptance criteria. B approval is not C/D
authorization. Proposed16-worker/schema/resource ceilings here do not approve
any real worker count or generation time. Full source provenance acceptance is
separate from P2.3 integrity success; no P2.7/solver integration follows.

Owner implementation decision requested: this ten-path architecture, additive
encoder/identity API, std-only worker/locking/journal/recovery/publication semantics,
new binary in ordinary CI/AGENTS selection and exact finite synthetic/ordinary
allocation. Actual genuine identities/plans/limits remain later decisions.
Risks: portable file/directory durability limitations, cooperating-process locks,
unmeasured sync/RSS/scaling costs, conservative lost-work accounting and configured
worker ceiling beyond P1/P2 synthetic evidence. No claimed failure safety before
implementation verification. No new dependency or unsafe code is proposed.

## 14. Independent design review and stopping point (historical design stage)

Fresh independent architecture/design/builder review inspected the actual source
APIs, workload arithmetic and this proposal. Initial result:0 Critical /0 Important
/1 Minor (concurrent failure observation). Resolved with worker-signaled cancellation
and explicit coordinator observation/dispatch boundaries. Final independent review:
**0 Critical /0 Important /0 Minor outstanding**; builder reports no material
unanswered implementation question. This is design review, not runtime verification.

Final strict UTF-8 decoding, local-link existence and trailing-whitespace checks
passed. Git diff --check passed, tracked diff is empty and HEAD remains
1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3. Final status:
`?? docs/reviews/pe6-4-p2-6-generator-design.md` only. Git status emits an existing
external user-ignore permission warning; no Git configuration was changed.
Owner implementation approval remains pending; all proposals remain PROPOSED.

Current change is only this document. No implementation, build, tests, hashes,
initialization, synthetic workload, evaluator/benchmark/genuine call, worker
experiment, source publication, Git staging/commit/push/merge/deploy, CI/platform/
toolchain/environment/security change or PokerCoachApp work.

**PE6.4-P2.6-A — GENERATOR DESIGN READY FOR OWNER APPROVAL**.

## 15. Owner approval and focused P2.6-B implementation plan

2026-12-11: Arthur explicitly answered “Approve design and bounded P2.6-B
implementation” to the concrete ten-path design/finite-allocation request.
This approves implementation and non-genuine verification only. No genuine
calculation, scaling, publication or Git operation is authorized.

Execution: native, one final independent read-only implementation review.
The existing feature checkout is the requested working location. No new worktree,
baseline workload or skill scratch files are needed; this document is the durable
plan/ledger, preserving the approved ten-path scope and finite workload allowances.
The approval explicitly includes preparing this focused plan and implementing it;
no second approval of the same design is inferred as necessary.

Goal: implement the private Rust-native generator described in §§2–13.
Architecture: coordinator-owned journal, P credits and scoped worker channels;
immutable source assembly through the additive identity helper.
Stack: pinned Rust, std and existing sha2. Spec: this approved design and the
original P2.6-A request. Preserve existing mathematics and all workload caps.

### Task 1 — executable boundary and RED

- [x] Add the binary/module/test entry; first fixture asserts rejection of an
  invalid empty plan. Run the exact §12 focused command once. Expected: one
  assertion failure at the deliberately unimplemented validation boundary, no
  structural/hash/executor work. Record result before implementation.

### Task 2 — immutable inputs, journal and assembly

- [x] Implement GenerationPlan/SessionAuthority canonical codecs and validation;
  journal frame codec, single-writer persistence, replay/state projection and
  conservative recovery; assembly helper and encoder/identity addition.
- [x] Interfaces: owned Plan/Authority/Event/Projection; Journal::commit receives
  validated event and acknowledges only sync/readback success; assembly helpers
  consume public SourceManifest/records/inventory/SourceBudget. Tests inject
  storage errors into the same commit logic.

### Task 3 — coordinator and complete synthetic matrix

- [x] Implement strict CLI operations and bounded scoped-worker coordination,
  typed failure/cancellation and complete-only publication; write all §11 cases
  before their implementation, retaining the one approved RED execution prefix.
- [x] Reuse the existing complete-source fixture for case64; add only the binary
  target to ordinary AGENTS/CI selection. Run one focused 63-case GREEN; expected
  one passing binary test, no genuine/catalog/rank work.

### Task 4 — verification and independent review

- [x] Run formatting, Clippy and all-target check, correcting static issues.
- [x] Run the full approved ordinary selection once: expected309/0/6, with
  original mathematical assertions/limits unchanged and case64 included.
- [x] Independently review actual implementation, scope and executed evidence;
  report findings/limitations and stop before genuine execution. No extra
  workload after a failed allocation without revised owner approval.

Review focus: interruption before/after persistence acknowledgement; damaged-tail
replay across more than one session; concurrent stop/admission; conflict and
authority replay; source bytes versus publication lineage. The §11 persistence,
worker, identity and assembly cases pin these boundaries. Host/power loss and
actual scaling remain unverified.

Pre-flight interfaces: worker reports feed validated events; replay and coordinator
share the same Projection transition rules; assembly consumes committed ordinal
records only. No implementation interface conflict identified.

Progress is recorded below; the original pending status above is historical.

## 16. P2.6-B implementation and verification ledger

- Task1 complete: the sole RED prefix failed (reported shell exit1) on the binary unit test's
  assertion “empty plan must be rejected.” The stub accepted empty bytes.
  One fixture attempt, no mappings/hashes/executor/filesystem work. No retry.
- Tasks2/3 implemented in the approved ten paths. The additive encoder uses
  unchanged P2.3 framing/identity; evaluator and equity algorithm bodies untouched.
  CI/AGENTS change only adds the new binary to the existing ordinary selection.
- Initial GREEN returned0:63 cases,7 mappings,336 transformations,26 synthetic
  executor calls,550 hashes/228,196 bytes and465 logical persistence calls;
  zero boards. Body0.10s. The deliberate caught-worker-panic case prints its
  panic hook; it is not a failed test. The PowerShell redirected log also
  decorates native stderr with NativeCommandError; Cargo's actual exit is0.
- Static preparation found/fixed a File::flush trait-name collision, a fixture
  borrow conflict, array-reference conversion and Clippy style findings. These
  checks execute no mathematical fixtures. Final Clippy/check passed before the
  ordinary invocation; there is no automatic fixture retry.
- Fresh independent implementation review initially found0 Critical /4 Important
  /0 Minor: segment/opened-session confusion; healthy-writer early exits; resource
  reservations; named tests insufficient for claimed coverage. Follow-up static
  inspection exposed unlinked-tail loss, repeated opaque charges, inaccessible
  closure reserve and misattributed deadline observations within those areas.
  Corrections and bounded regressions are included in the same existing cases.
- Final static independent review reports **0 Critical /0 Important /0 Minor
  outstanding**. Runtime disposition is pending the one ordinary run below.

Consequential implementation details / rulings:

1. Constant-sized task rollback and an indexed bounded attempt ledger avoid
   copying a growing full inventory on every task. Plan/inventory digests are
   cached only on private validated objects; cloning resets those caches.
2. Assembly-only authority has empty scope/zero attempts/boards. It cannot launch
   equity. Recovery closes its own non-executing session; another continuation
   needs fresh owner authority. Durable SourcePublished without final terminal
   closure is verified and finalized in place, without a second publication.
3. Segment identity is distinct from the latest opened execution session. Empty
   or RecoveryOpened-only successors can be recovered. An empty/partial successor
   over an **unlinked torn predecessor** blocks continuation for owner disposition;
   it cannot discard that tail or reset its uncertain consumption. Opaque charges
   only concern the segment of an actually opened admission session and consume
   its original capacity. Partial recovery/session-header writes cannot conceal
   launched tasks before their required admission fences.
4. Separate hard/admission journal limits let pending terminal and closure events
   spend reserved space after admission stops. Root reservations include retained
   metadata, candidate files, cancellation requests and bounded summaries. Disk
   errors still fail closed; logical lengths are not filesystem free-space proof.
5. The invocation clock starts before parsing/initialization. Task limits include
   admission persistence; session and worker clocks remain separate. Journal
   write/flush/sync/readback times include failed calls. The synced summary records
   a snapshot before its own/final terminal fences; final stdout adds observations
   after those fences. No claim of a self-timing durable final write.
6. Invalid reports, cancellation-read and budget failures stop admission and drain
   healthy results. Missing reports retain unknown start/progress; writer failure
   freezes that segment and retains at most P bounded live observations in failure
   output. No automatic retry/reference fallback.
7. The strengthened fixed matrix uses smaller2/4-task synthetic scopes for the
   credit/backpressure cases, retaining all63 named cases and the same caps. It
   now forces real out-of-order report delivery, observes simultaneous P2 activity,
   checks readback fences before dispatch, injects actual result disconnection,
   drains a valid result alongside an invalid result, scans interrupted recovery
   segments and exercises the actual assembly persistence seam. Case64 additionally
   checks missing-parent/existing-destination failures before validation; its
   encoding/framing/visit budget is unchanged. No additional invocation allocated.

Costs/limitations of these rulings: conservative blocked recovery can require
owner disposition; std allocator/channel/thread overhead and host durability remain
unverified; timing snapshots cannot attest their own final persistence. The source
claims/lineage and finite execution plan still require separate genuine approval.
Historical R2 remains FAILED/INCOMPLETE with0 Critical /2 Important /1 Minor open.

Final ordinary invocation completed once, exit0, including the exact approved
target selection plus `-- --nocapture` for retained accounting output. No ignored
flags, genuine calculations, additional catalogs or benchmarks. No repeat.

### Final executed evidence

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator -- --nocapture
```

Actual27 result blocks, independently summed by both implementer and reviewer:

| Target | Passed / failed / ignored |
| --- | --- |
| lib | 75/0/4 |
| equity-calculator | 12/0/0 |
| payoff-generator | 1/0/0 |
| best_response | 10/0/0 |
| cards | 20/0/0 |
| cfr | 13/0/0 |
| chance | 13/0/0 |
| combos | 14/0/0 |
| equity | 4/0/0 |
| equity_cli | 3/0/0 |
| equity_differential | 9/0/0 |
| evaluator | 15/0/0 |
| evaluator_census | 1/0/0 |
| evaluator_differential | 5/0/1 |
| fixed_policy | 17/0/0 |
| game | 14/0/0 |
| hu_cfr | 14/0/0 |
| hu_cfr_results | 7/0/0 |
| information | 6/0/0 |
| kuhn | 10/0/0 |
| matchup_outcomes | 8/0/0 |
| matchup_source | 3/0/0 |
| matchup_symmetry | 8/0/0 |
| policy_value | 8/0/0 |
| quality | 1/0/0 |
| range_equity | 15/0/1 |
| utility | 3/0/0 |
| **Total** | **309/0/6** |

Final generator63-case body0.13s, all passed. Actual accounting:

```text
GENERATOR_WORK cases=63 mappings=7 transforms=336 fake_calls=25 hashes=623
hash_bytes=256932 logical_store_calls=459 boards=0
GENERATOR_CASE64 synthetic unpublished readback PASS
SourceUsage attempts=3 record_visits=94016 encodings=1 hashes=6
input_bytes=1693008 output_bytes=564336 hash_bytes=1693389
peak_scoped_bytes=4523576 allocation_requests=4 allocation_bytes=2068948
```

Case64's separate independent reference uses1 hash/262 bytes, giving7 total hashes
and1,693,651 hashed bytes, below8 /4MiB. Candidate-file operations7 plus directory
creation/read2=9, below32. Both expected missing-parent/existing-destination failures
occur before validation; the retained synthetic candidate is unchanged/unpublished.
The complete-source target finished19.05s. Its original budget/assertions stayed
separate, with one catalog/inventory4,512,768 transformations /1,624,350 visits;
the symmetry target performed its existing second catalog. A correctness, the
2,598,960-hand census and45-scenario B2 adapter passed under their approved
ordinary allocations; six ignored experiments remained ignored.

Cumulative **new** local fixture work:1 RED +63 GREEN +64 final ordinary =128
fixture attempts;14 mappings /672 transformations;51 synthetic executor calls;
1,173 unit hashes /485,128 hashed bytes plus case64's7 /1,693,651;924 unit logical
persistence calls plus case64's9. All per-invocation/cumulative approved ceilings
remain intact. No genuine board or rank work was added by generator fixtures.
The two conditional CI passes remain unused and require separate owner publication.
The single RED prefix is the approved bounded TDD allocation; there is no claim
that each later case was independently observed failing before implementation.

Verification closeout:

| Command/check | Actual result |
| --- | --- |
| cargo fmt --all -- --check | exit0 after final source changes |
| cargo clippy --all-targets --locked -- -D warnings | exit0 after final source changes |
| cargo check --all-targets --locked | exit0 after final source changes |
| git diff --check | exit0 |
| Fresh independent implementation/evidence review | **0 Critical /0 Important /0 Minor outstanding** |

The reviewer read the actual final ordinary transcript, independently reconciled
all27 results and generator counters, and inspected the corrected final source.
No reviewer workload ran. No source change followed the ordinary invocation.
Raw local supplemental transcripts: target/p26-green.txt and
target/p26-ordinary.txt (the latter131,140 bytes). This document retains the
commands/results/accounting; ignored target artifacts are not claimed as permanent
or independently recoverable evidence.

Tasks1–4 are complete within bounded P2.6-B. No implementation blocker or deferred
minor remains. Deliberately unverified: actual genuine generation, scaling,
full-source provenance acceptance, actual later build/plan identity, whole-process
RSS, host/power-loss durability and remote CI for these unpublished changes.
CI#86 remains historical evidence for the accepted parent only. No fresh CI run,
Git publication or owner acceptance of a later phase is claimed.

Final source scope: five new generator Rust paths, the additive matchup_source
helper, existing complete fixture extension and the two exact binary-selection
additions; this document is the tenth path. Cargo/toolchain/dependencies, existing
evaluator/equity/math bodies and all other project paths are unchanged. No new
manual source hashes, genuine/scaling/benchmark/solver experiment, process wrapper,
security/environment change, PokerCoachApp edit or Git write/publication occurred.

Final HEAD remains `1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3` on
`feature/pe6-independent-verification`. Working status:

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M src/matchup_source.rs
 M tests/matchup_source.rs
?? docs/reviews/pe6-4-p2-6-generator-design.md
?? src/bin/payoff-generator.rs
?? src/generation/
```

Existing user-ignore permission and LF/CRLF warnings were reported by read-only
Git checks; no configuration was changed. The new evidence is not committed.

**PE6.4-P2.6-B — READY FOR REVIEW.** Stop before genuine execution or scaling.
