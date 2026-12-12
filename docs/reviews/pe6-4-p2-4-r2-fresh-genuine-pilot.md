# PE6.4-P2.4-R2 — Fresh bounded genuine equity pilot

Date: 2026-12-10. Owner: Arthur Harutyunyan.

**Current status — 2026-12-11:** Gate A/B are owner-accepted at cd1129c.
The separately approved concrete Gate C caller ran once and FAILED_STOPPED on
CumulativeProcessingTimeBudget after all six fresh CLI/helper results had passed
their per-case checks. Six genuine slots and10273824 new boards are consumed.
No success terminal or caller-completion receipt exists; the failure override
is authoritative. Fresh post-execution review:0 Critical /2 Important /1 Minor.
No retry or controller correction was performed. Parent P2.4 remains incomplete.
See sections22 onward; earlier preparation/pending statements are chronology.

**Gate A: PROPOSED integration design; awaiting explicit owner approval.**
This turn creates documentation only. R1 is owner-accepted and closed. Parent
P2.4 remains IN PROGRESS; its original pilot remains FAILED / INCOMPLETE.
No R2 implementation, fixture, build, helper or genuine calculation is authorized
by this document. Gate B and Gate C are separate decisions, not automatic steps.

## 1. Verified baseline, authority and preservation

The R2 owner request explicitly accepts R1 following external review, zero
outstanding findings, RED/GREEN/final fixtures and successful CI#78. This narrow
chronological acceptance supersedes historical pending/uncommitted statements
in the R1 report without editing that report or the original failed-pilot record.

Executed read-only verification in the existing development environment:

- HEAD exactly `acb0917b415ebfd9c698d3280dfe3fccda4a5109`.
- Branch `feature/pe6-independent-verification`; accepted R1 ancestry exit0.
- Initial `git status --short --untracked-files=all`: empty. R1 commit adds exactly
  its report, controller module, blocked pilot entry, fixture harness and A JSON.
- GitHub connector confirms [PR#9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
  open/unmerged at that head. [CI#78](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48615563581)
  completed successfully; both existing Windows and Ubuntu jobs and their
  mathematical/format/Clippy/check steps succeeded. This checks existing CI
  evidence only; no platform investigation or configuration change occurred.
- Accepted ordinary Rust baseline306 passed /0 failed /3 intentionally ignored
  is retained in P2.3's executed evidence and supplied by the owner. It was not
  rerun in this design turn. Successful CI is separate evidence, not new local
  fixture or genuine-execution verification.
- Actual retained R1 `03-result.json` and `04-result.json` were read: each65/65
  passed,1407 assertions,375 scalar calls,148 updates;7235.4345ms/7183.0625ms.
  They report zero genuine/boards/mappings/synthetic processes. R1's four fixture
  invocations are exhausted and were not repeated.

Three current preservation SHA-256 reads,112772 bytes total:

| Protected input | Bytes | SHA-256 |
|---|---:|---|
| Original P2.4 report |99196 |c20608f3b4e42a9dbf4966ded4c6f7b661e06fdb83ef1fa530f921dd7d4b73d4 |
| examples/pe6_4_p2_4_validate.rs |13064 |8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa |
| tests/fixtures/pe6-4-p2-4/retained-a.json |512 |a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01 |

All match R1's preservation record. Historical A consumed one genuine attempt,
completed1712304 boards, produced730541/975909/5854 and internal2887.8493ms.
Missing historical invocation/memory observations remain unavailable. B–F never
ran. Old authorization is closed; no remaining slots can be reused. R1 used zero
genuine attempts. No historical artifact was overwritten or repaired.

## 2. Governing contracts inspected

Applicable root AGENTS/README, approved PRD, technical architecture, roadmap,
mathematical specification, ADR-0005 through0008, P1 especially sections14–15,
P2.1/P2.2/P2.3 implementation/evidence and original P2.4/R1 evidence were inspected
for the relevant contracts. PE3 final evidence retains Candidate B counts and
the scoped uncached/cooperative-control and evidence-custody limitations.
Actual controller/module/fixtures/helper and accepted equity, CLI, mapping,
outcome, source and utility definitions were inspected statically.

The existing CLI calls exact_equity once, with its115s cooperative deadline,
per-board cancellation/deadline checks and complete-only publication. Sealed
CanonicalMapping costs48 transformations per fixed mapping. P2.2 reconstructs
requested orientation and delegates utility to unchanged signed integer and
quotient/remainder conversion. The helper is arithmetic-only: mapping plus three
utility conversions, no enumeration. IntegrityValidatedSource still requires
all47008 representatives; a four-representative pilot cannot satisfy it.

Product boundaries remain Frontend ↔ Backend ↔ Rust Engine. No application/API,
strategic EV, solver-quality or tournament-GTO claim follows from this pilot.
ADR-0007 thresholds and configurations do not authorize training or dense work.
Stale authorization paragraphs in older documents are superseded only by the
owner's explicit scoped decisions; no mathematical contradiction was found.

## 3. Actual integration findings and proposed corrections

These are verified static properties of dormant code, not newly observed runtime
failures. R1 never claimed this integration was verified.

| ID | Existing definition / consequence | Minimal proposed correction |
|---|---|---|
| I01 | pilot.ps1 first throws; plan remains null behind a second refusal | Preserve that accepted entry unchanged. Add a narrow R2 entry with explicit plan/checkpoint/approval binding and default refusal. |
| I02 | New-P24Run/Get-P24EvidencePath allow only the R1 subtree | Add explicit scoped R2 root policy, preserving R1 default behavior; no unrestricted root argument. |
| I03 | SourceGate trusts the declared path subset; source_manifest_sha256 is merely copied | Validate manifest completeness against fixed tracked-input selection, actual manifest bytes/digest and exact committed checkpoint; freeze bytes for subsequent comparisons. |
| I04 | StartTime/ExitTime errors are recorded but Complete-P24Attempt does not require those fields | Required timestamp, final exit/timing and memory coverage validator; missing required values stop the run. Explicit exit-race handling retains earlier samples/errors. |
| I05 | helper uses synchronous call operator with no external deadline; state retains only helper_status | Reuse narrow observed-process execution for one bounded helper; shared nested helper evidence retains raw/structured results and errors. No new runner framework. |
| I06 | helper association uses coercive -ne for integer fields, omits tuple/orbit/self-reversal checks | Strict actual integer/Boolean/string/array schema, duplicate/extra/missing-field rejection, complete structural and utility validation. |
| I07 | result snapshot precedes Complete-P24Attempt; durable record can still say PENDING | Stage a validated candidate, persist/read back its truthful provisional status, then publish completion; retain immutable receipts and failure precedence. |
| I08 | Close-P24Run stores only last_attempt and CLOSURE_PENDING; six-case success exists only in memory | Durable six-case summary, independent terminal receipt and authoritative failure precedence; explicit counts and four canonical identities. |
| I09 | startup failures are outside per-attempt catch;120s admission ignores helper/closure reserve | Wrap run initialization/closure in a bounded failure path; pre-consumption and pre-launch remaining-time gates include helper/cleanup/closure reserves. |
| I10 | scalar/update counters are observed, not admission-enforced cumulative R2 limits | New R2 ledger with counters charged before work, bounded output/error/state size and no resets after failure. |

The accepted four numeric representations, exact count validation, tolerances,
shared snapshots, first-failure precedence, sticky stoppage, CreateNew/read-back,
no refunds and no retries are retained. No production Rust change is proposed.

R2 uses an explicit versioned run/state profile. Stricter R2 helper/observation/
terminal predicates apply only to R2 states; preserve accepted R1 fixture
expectations under the legacy profile. R1 states/receipts can never be promoted
or admitted to an R2 run. Fixtures test both this compatibility and rejection.
The legacy entry remains unconditionally closed, so compatibility does not grant
legacy execution or weaken R2 acceptance.

## 4. Approaches and exact file scope — PROPOSED

| Approach | Advantage | Disadvantage / decision |
|---|---|---|
| Preserve R1 entry; add R2 entry and reuse the corrected module | Keeps historical refusal/evidence intact; separately auditable plan, root, helper and terminal changes | One new entry and harness; recommended within this request's explicit design scope |
| Activate/expand the accepted R1 entry in place | Fewer paths | Blurs accepted R1 refusal with R2 activation and still needs every integration correction; not recommended |
| New general process supervisor/native infrastructure | Broader containment | Unnecessary complexity and excluded infrastructure; not proposed |

The recommended approach is a proposal, not an owner selection or implementation
approval. Exact Gate B change set:

1. Modify `scripts/pe6-4-p2-4-controller.psm1`: narrowly scoped shared plan/root,
   helper, observation, candidate/receipt and final-summary functions. Keep old
   numeric semantics and R1 root default; R2 receives an explicit validated policy.
2. Add `scripts/pe6-4-p2-4-r2-pilot.ps1`: sole R2 process orchestration; validation
   and arithmetic-readiness modes cannot launch equity; execution mode requires
   independently approved plan identity and explicit launch authorization.
3. Add `scripts/pe6-4-p2-4-r2-controller-tests.ps1`: new ledger, fixture-only,
   shared production functions, no genuine entry import or child-process launch.
4. Add `tests/fixtures/pe6-4-p2-4/retained-helper-a.json`: extract retained original
   post-stop helper output verbatim, labelled historical arithmetic-only evidence.
   Read-only inventory confirms the original2518-byte
   `target/pe6-4-p2-4-pilot/p24-5f1255b9-20261210/A.offline-helper.stdout.txt`
   is present; its historical digest is
   6bea61b4f0f856eb9852e9a72bfe2ed788e0956569d7caeef20f90e0e7615544.
   Gate B must verify that digest before copying; no copy/new hash was run now.
   If a complete exact captured object cannot be recovered, stop and revise this
   fixture proposal; do not invent a runtime transcript. Mutations are synthetic.
5. Update this R2 report chronologically with approvals and actual evidence.

Keep R1 entry, R1 test harness, original A fixture, R1/original reports and Rust
helper unchanged. No other source, Cargo, dependency, CI, product/spec/ADR or
environment change. User-designated report path and no-commit rule supersede
generic skill design-directory/commit defaults. No worktree/environment change
is needed for this documentation turn in the existing dedicated feature checkout.

## 5. Gate B: committed source, build and external plan binding

Design approval permits implementation/preparation only. The R2 entry must reject
equity execution throughout Gate B. Its supported validation mode may read/check
a plan but must not create a genuine attempt or call Start-Process for the CLI.
The sole arithmetic-readiness mode launches only the fixed helper A command
within the separate finite preparation allowance below.

Implement an explicit invocation contract: execution requires literal
`-Mode Execute`, `-PlanPath`, `-PlanSha256`, `-ExpectedCheckpoint` and
`-OwnerAuthorizationId`. No environment variable, old approval string, fixture
switch, default parameter or CI result grants genuine admission. Gate B does not
have a genuine owner-authorization record; fixture plans are explicitly labelled
synthetic and rejected by the genuine adapter. These checks prevent accidental
execution; an approval ID is an audit reference, not cryptographic user identity.
The agent must independently verify the actual Gate C owner message.

Owner-controlled publication is required after source changes. Do not call an
uncommitted controller change the clean execution checkpoint. At Gate B's end,
return source, fixture/readiness results and review for owner commit/push. After
the owner supplies the actual committed integration revision, read back its exact
source/CI and clean state; obtain acceptance before concrete Gate C approval.
Existing CI Rust success does not prove new PowerShell runtime behavior.

Source manifest selection is deterministic: all tracked `src/**`, Cargo.toml,
Cargo.lock, rust-toolchain.toml, the unchanged arithmetic helper, all current
controller/entry/harness files and both retained fixture inputs; plus tracked
`.cargo/**` or root build.rs if present. Reject unexpected build-script/config
inputs instead of silently omitting them. Bound the actual selection to64 files,
8MiB source bytes,32KiB manifest, sorted ordinal repository-relative unique paths.
Record absent optional inputs. Reject traversal, absolute paths, case collisions,
reparse ancestors and missing/untracked substitutions. Read relevant inherited
Cargo configuration/environment for build provenance without changing it; if
unexpected compilation inputs invalidate the selected binding, stop for review.

Manifest entries retain exact worktree byte length/SHA-256 and tracked identity;
clean Git state binds them to the accepted commit, including normal checkout
line-ending behavior. Freeze bytes after verifying declared digests. Recheck
HEAD/branch/clean status and frozen bytes before every CLI admission and at
closure. Source manifest digest must be computed from its actual retained bytes.
Do not merely copy a caller-supplied digest.

Preparation commands, not executed now:

```text
cargo build --release --locked --bin equity-calculator
cargo build --release --locked --example pe6_4_p2_4_validate
```

Record actual cargo/rustc versions, commands, duration/exit, lock/config/input
identities, binary paths/length/SHA-256. No alternate toolchain investigation,
installation or rebuild during the timed pilot. If the owner publication changes
any build input, stop and obtain a revised preparation allowance; do not silently
consume a third build. A documentation-only commit can retain binaries with a
verified identical build-input manifest, while recording build SHA and execution
SHA separately. This relationship requires readiness review, not inference.

Use one separately retained immutable JSON execution-plan artifact after the
integration commit/build identities exist, outside tracked source under
`target/pe6-4-p2-4-r2/plans/<run-id>.json`. Schema binds actual execution SHA,
build SHA/input digest, full source manifest/digest, exact two executables/digests,
fixed A–F arguments, every resource limit, evidence root, unique run ID and owner
approval reference. Validate actual JSON types and exact field sets; no coercive
number/string matching, duplicate keys, arbitrary command paths or extra cases.
Bound plan to64KiB. Exclude its own digest from its payload; retain computed plan
SHA externally in the approval and ledger. No commit or plan contains its own
future SHA. The owner approves that exact plan digest and commands at Gate C.

CLI path is the fixed repository `target/release/equity-calculator.exe`; helper
path is `target/release/examples/pe6_4_p2_4_validate.exe`. Require combined binary
bytes<=16MiB for the proposed hash budget; otherwise revise before execution.
Rehash both before each case, CLI after return, helper after return and both at
closure. Source/byte/digest checks are observations, not hostile concurrent-file
replacement protection or native executable leases. No such guarantee is added.

## 6. Evidence root, state and helper integration

R2 fixtures use only `target/pe6-4-p2-4-r2/fixtures/<ledger-id>/<invocation>/`;
genuine runs only `target/pe6-4-p2-4-r2/runs/<approved-run-id>/`. Exact bound roots
are distinct from plans and historical R1/original directories. Normalize paths,
check component boundaries/ancestor reparse attributes and reject escapes and
pre-existing run destinations. Atomically reserve a fresh run ID with a
CreateNew ledger claim before directory creation; never adopt an existing root.
Retain failed claims rather than retrying under another ID. This prevents
accidental reuse, not adversarial namespace mutation. No native leases/framework.

Keep each consumed slot durably written/read back before launch request, executable
rehash and final time check. An admitted slot remains consumed on failed launch
or a subsequent gate failure; no return to READY or later case after failure.
All attempt evidence goes through the shared snapshot/persistence functions.

Populate actual PID, StartTime/ExitTime UTC, launch/exit-observation timestamps,
monotonic invocation duration and final/last-observed basis. Require actual
process timestamps, exit0, finite positive external time<=120s, at least one
valid memory sample and successful required captures before completion. A missing
required timestamp or unexplained sampling failure is a material stop. A final
exit race may retain earlier samples with explicitly labelled limited coverage;
it does not turn a failed live read into verified full-lifetime coverage. Record
all earlier observations before handling errors. Never populate synthetic values
in genuine state. Sampling begins promptly after process creation, then bounded
polling; retain first/last times, sample count and observed maxima, not a fabricated
physical/full-lifetime peak. No automatic tolerance relaxation.

Add a nested helper record to the same state: executable/digest, exact arguments,
attempted/created/PID/exit, monotonic duration, stdout/stderr paths/byte lengths/
SHA-256/text, retention and parsing/validation stages, structured validated report,
actual counters and primary/secondary errors. Keep available evidence even on
nonzero exit, timeout, malformed output or later failure. One helper invocation
per successful CLI result; no helper retry. Capture raw stream bytes before text
decoding/digest validation; retain encoding identity. Per-stream<=8192 bytes.

Helper external timeout is2s, bounded by remaining pilot time and cleanup/closure
reserve; use the same narrow ordinary Start-Process/observation/termination path,
not the unbounded call operator. Its internal structural120s limit is not the
outer allowance. Success requires exit0, empty stderr, bounded complete stdout
and all association/arithmetic checks. Charge a mapping/48 applications/three
utilities conservatively on admission even when helper execution fails; actual
reported counters remain separately labelled when unavailable.

Strict helper validation covers every emitted field: Boolean valid, exact
classification/case strings, four integer tuple entries, integer key/orbit and
Boolean self-reversal, orientation, original and canonical W/L/T/N, both equity
numerators/denominator, applications48/visits0/address_checks0, exactly three
utility objects. Exact signed integers use Int32/Int64 only with field-specific
bounds (utility numerators may be signed and exceed N). No Decimal/Double/string
integer coercion. Require exact object field sets and raw duplicate-key rejection.
For utility stacks500/1000/1500, blinds50/100, verify signed S*(W−L), denominatorN,
GCD-reduced SB fraction and BB negative, four finite floating readouts under
unchanged32*EPS*max(1,abs(expected)) tolerances. Reuse the Rust helper/accepted
P2.2 APIs, not a new canonicalizer. Independently specified expectations below
avoid treating self-consistency alone as a mathematical oracle.

## 7. Durable completion and failure precedence

Maintain an isolated ordered collection of every attempted case and immutable
references/digests to its consumed, CLI, helper and validation artifacts. Stage
successful candidates only after complete mathematical and required operational
checks. Publish a truthful VALIDATED_PENDING_CLOSURE result, persist/read back,
then advance counters. A persistence failure retains consumption, snapshots
available evidence and stops; it cannot be hidden by an earlier successful write.

Use bounded shared entry/attempt/closure error handling, including startup
failures before any process. Attempt-file and report fallback remain independent.
If no durable destination works, report accessible memory/raw artifacts honestly;
do not manufacture a durable terminal status.

Authoritative closure protocol:

1. Produce `summary.pending.json` with all attempted case records/references,
   exact consumed/launched/validated counts, reservations, measured timing scopes,
   work counters, canonical keys and evidence limitations. Success candidate
   requires all A–F in order, six validated CLI/helper pairs and exactly four keys.
2. Flush/read back; verify referenced artifact identities and predeclared bounded
   byte inventory; perform final source/executable checks and wall-time gate.
3. Create/read back `terminal.json` containing candidate-summary digest, identity,
   six/four counts and terminal SUCCESS or FAILED_STOPPED. It does not contain
   its own digest. Include its known serialized bytes in the size check before
   writing. A success terminal is accepted only after read-back and final clock
   observation within720s. Process exit must agree.
4. Any later material error through controller exit writes an authoritative
   failure override/report if possible. Readers require absence of a failure
   override, consistent summary/artifacts/terminal and an exit receipt in the
   tracked record; pending records alone are never completion. If the controller
   is interrupted before post-write checks/exit evidence, certification remains
   undetermined even if a candidate terminal file exists.

The tracked review records terminal SHA and actual final clock/exit observed
after read-back; neither is embedded recursively into the hashed terminal file.
No claim that a receipt anticipates its own write/read duration or survives
every crash. Final successful evidence must be independently inspectable rather
than relying on in-memory SIX_COMPLETE_VALIDATED. Failures supersede prior pending
success. Failure summaries contain actual attempted cases only, no padded results.

### Existing-shell caller contract

Here "controller exit" means completion/return of the R2 script invocation in
the existing approved PowerShell shell, not exit of a new PowerShell process.
Gate C's exact owner-approved command text includes a bounded outer caller:
start one monotonic pilot clock, invoke the R2 entry once, catch its terminating
error or retain its explicit completion result, then record the observed outcome
and clock through shared module evidence functions. The entry uses that same
clock. Bind the exact caller text/digest in the external plan; it is part of the
reviewed execution command, not another source file or process framework.

After script return the caller checks terminal/summary identity, no failure
override, matching returned status and budgets, then writes/read-backs
`caller-completion.json` with terminal digest and actual script-return outcome.
The receipt labels its clock reading as pre-receipt-write. After read-back the
caller observes the final monotonic elapsed/time and byte inventory, prints the
bounded final observation into the retained command transcript and returns
success only if every check passed within720s. The later tracked report retains
that actual post-read-back interval and receipt/transcript identities; no receipt
pretends to include its own future completion. A caught error, final overrun or
post-receipt failure emits a failure override where writable and a failing caller
outcome. An interrupted/missing caller receipt or missing final observation is
uncertified, not successful. No subsequent genuine launch or automatic retry is
possible from this caller. Its writes/hashes/time count in the same Gate C limits;
fixture C08 tests missing/mismatched caller completion through the shared pure
validation function, without starting a shell child or executing the entry.

## 8. New Gate B preparation budgets — PROPOSED, not consumed

One new cumulative R2 preparation ledger; charge reservations before work, retain
failed/rejected commands and never reset. No reuse of R1 invocation counters.
The three authorized Gate A preservation reads (112772 bytes) are the opening
R2 hash consumption and carry forward within the proposed256-operation/256MiB
total, leaving253 operations rather than resetting to zero. No Gate B fixture,
build, helper or mathematical work has occurred.

| Resource | Proposed Gate B maximum |
|---|---:|
| Fixture script invocations |4 total, including blocked/rejected invocations |
| Fixed cases per full suite |112:65 retained R1 expectations plus47 integration cases |
| Planned executions |6 focused RED +112 GREEN +112 final =230 cases |
| Absolute case executions |342:6 +3*112; unused capacity is not an automatic retry |
| Scalar validation requests |128/case;43776 cumulative |
| State updates |64/case;21888 cumulative |
| Assertions |512/case;175104 cumulative |
| Observed fixture interval |20s/invocation;80s cumulative |
| Generated fixture/evidence write reservations |8MiB including failed writes |
| Scoped retained fixture data |16MiB |
| Combined fixture console output / tracked report evidence |256KiB /1MiB |
| Plan / source manifest / source bytes |64KiB /32KiB /8MiB across<=64 files |
| Preparation SHA operations / bytes |256 /256MiB |
| Release builds |2 commands above, once each;180s observed each/360s combined |
| Arithmetic helper invocations |1 fixed A readiness invocation;2s observed |
| Mapping / transformations / utility conversions |1 /48 /3 |
| Additional structural preflight |0 |
| Complete catalogs / compatible visits / board evaluations / solver work |0 each |
| Genuine CLI / synthetic process trees / new PowerShell child processes |0 each |
| Non-build evidence/readiness processing intervals |30s cumulative; measured separately from fixture/helper intervals |

Build timeouts are observed limits in the existing Cargo environment, not a new
hard process supervisor. If blocked/failed/over-budget, stop; do not repeat build
or fixture commands automatically. Fourth fixture invocation is contingency for
one reviewed correction or a consumed environment-blocked command only; account
for all prior work before use and stop if a fifth invocation would be needed.
No ordinary Rust suite or helper Rust test rerun is proposed because no Rust
implementation changes; accepted ordinary evidence stays historical. Any newly
identified production defect requires separate approval, not an expanded run.

The one preparation helper command is proposed after builds, using its bound
binary and the new observed-helper adapter, with no genuine CLI path:

```text
target/release/examples/pe6_4_p2_4_validate.exe --case A 730541 975909 5854 1712304
```

It validates real arithmetic-helper launch/capture/timing wiring without equity.
It is not an independent generation of A. Any failure consumes that one helper
allowance; no preflight/smoke substitution or retry. Full equity-process runtime
integration and genuine observations remain unverified until Gate C.

### Fixed integration fixture allocation and RED expectations

Preserve the65 accepted R1 expectations in the new harness under its new ledger,
without invoking/changing the exhausted historical harness. They call actual
shared corrected functions. The47 additional cases are fixed groups:

| Group | Count | Required scenarios |
|---|---:|---|
| P01–P10 plan/source |10 | Valid synthetic plan; wrong checkpoint; wrong branch/dirty tree; incomplete manifest; bad manifest digest; changed binary; wrong approval/digest; wrong order/count/allowance; duplicate/extra/type-invalid fields; missing authorization/default refusal |
| R01–R06 root/evidence |6 | Approved fresh R2 fixture root; existing run claim/root; R1 destination; traversal/prefix collision; reparse/absolute escape; CreateNew/read-back failure |
| H01–H12 helper |12 | Complete retained A; failure retains all earlier helper observations; strict identity integers; signed utility integers; malformed/duplicate/missing/extra schema; tuple/key; orientation/orbit/self-reversal; counts/equity; exact/reduced fractions/all stacks; float tolerance boundary; timeout/output failure; budget/counter retention |
| O01–O08 observation |8 | Missing actual start/end; valid final observations; exit race with prior sample; required live sampling failure; unavailable exit code; nonfinite/incorrect clock basis; launch failure; cleanup failure with primary error preserved |
| C01–C08 closure |8 | Complete six/four summary; missing case; failed case; wrong distinct-key count; truthful provisional attempt record; pending/terminal write/read-back failure; post-terminal material failure; interrupted/no exit receipt remains uncertified |
| B01–B03 accounting |3 | Time/helper/cleanup/closure admission; cumulative budget exhaustion; no refund/retry/later case after failure |

Six focused defect regressions before behavioral corrections: R01 R2 root rejection;
O01 missing required timestamps accepted; H01 helper_status alone accepted without
complete helper evidence; C01 last-attempt-only closure; C05 durable PENDING attempt
despite completion; H03 coercive helper integer association. Extract dormant helper
validation without changing its behavior first where necessary for direct tests.
RED must be the expected behavioral assertion, not syntax/import/missing-command
failure. New plan behavior follows TDD within the same finite suite. If the actual
extraction cannot produce meaningful RED within six selected cases, stop and revise
the plan; do not substitute new workloads silently. Fixture observations are
explicitly synthetic and do not attest genuine runtime memory/timestamps.

Module/harness AST/static checks ensure no genuine entry loading, executable
equity invocation, dynamic evaluation or process-tree launch. Test actual shared
validation/candidate/closure/admission functions and immutable persistence, not
a copied controller. Lifecycle adapters take synthetic observations; actual
process management wiring is reviewed statically plus the one arithmetic helper
readiness invocation. No synthetic process tests or security command regeneration.

## 9. Policy restriction and decisions required

The read-only `Get-ExecutionPolicy` result is currently Restricted. No R2 script
was attempted, so this is a known policy prerequisite, not a reproduced R2
PSSecurityException. R1's RemoteSigned exception expired with its fixture scope;
it does not authorize R2.

Propose a **separate explicit exception**: process-only RemoteSigned in existing
PowerShell processes performing approved R2 Gate B fixtures/readiness only,
preserving CurrentUser/LocalMachine policy, no new PowerShell child and no
genuine execution. Request this alongside design approval; do not apply it by
default. A Gate C script execution exception, if needed, needs its own explicit
owner approval together with the concrete genuine plan. No bypass/encoding,
exclusions, permanent policy change or security/environment investigation.

## 10. Fresh Gate C six-call proposal — NOT AUTHORIZED

After clean committed integration acceptance and fresh readiness review with no
material findings, bind this exact order into the concrete plan. Each is a new
independent release calculation; B/C cannot be reconstructed instead of run.

| Case | Fixed CLI arguments | Tuple / key | Orientation / orbit / self reversal |
|---|---|---|---|
| A | --json As Kh Qc Qd |[40,41,46,51] /1672075 |Exchanged /24 /false |
| B | --json Ac Kd Qh Qs |[40,41,46,51] /1672075 |Exchanged /24 /false |
| C | --json Qc Qd As Kh |[40,41,46,51] /1672075 |Preserved /24 /false |
| D | --json As Ah Kc Kd |[44,45,50,51] /1722473 |Exchanged /12 /false |
| E | --json As Ks Qh Jh |[36,40,45,49] /1604442 |Exchanged /24 /false |
| F | --json As Kh Ah Ks |[44,49,45,48] /1727759 |Preserved /12 /true |

All use the exact approved `target/release/equity-calculator.exe` digest. Concrete
controller command/plan path/SHA/checkpoint/owner reference are unavailable until
Gate B publication/binding. The later proposal must show their actual values;
the table is not permission to execute direct commands now.

For every case require integer W,L,T>=0, W+L+T=N1712304; exact equity numerators
2W+T and2L+T over3424608; both-player reversal; all eight finite percentages
within1e-12. A/B require730541/975909/5854; B matches fresh A; C requires
975909/730541/5854 and fresh A reversal. A/B/C canonical counts are
975909/730541/5854. D/E have no prescribed W/L/T. F requires W=L, exact half equity
and zero utility, without assuming its tie count. Exactly four distinct canonical
records, not necessarily distinct equities, follow only after six actual successes.

Every case invokes the arithmetic-only helper once after complete CLI validation,
retaining/validating its full report. For S500/1000/1500, s50,b100, SB exact utility
is S*(W−L)/N, BB negative. A/B reduced fractions are -7667750/107019,
-15335500/107019, -7667750/35673; C negatives of those; F zero. D/E derive from
their actual counts. Verify integer numerators, denominators, GCD reductions,
configured blind division and original floating tolerances. No game tree/solver.

### Proposed original execution envelope and supplementary finite work

| Resource | Proposed Gate C maximum |
|---|---:|
| New genuine CLI attempts / retries / parallel genuine processes |6 /0 /0 |
| Complete boards per attempt / new complete boards |1712304 /10273824 |
| Cooperative calculation deadline / no-refund aggregate reservations |115s /690s |
| Observed external CLI duration / total timed pilot |120s /720s |
| Scoped working-data / sampled working-set and peak threshold |256MiB /256MiB |
| Per-stream output / retained pilot evidence target |8KiB /1MiB |
| Arithmetic helpers / mapping applications / utility conversions |6 /288 /18 |
| Additional structural preflight / catalogs / compatible visits |0 /0 /0 |
| Helper observed duration |2s each;12s cumulative |
| Non-helper evidence/validation intervals |18s cumulative; part of720s |
| SHA operations / bytes |160 /256MiB |
| Scalar validation requests / state updates |2048 /24000 |
| Memory polls |720 cumulative across CLI/helper paths |
| Evidence write reservations |4MiB, including failed writes and append/read-back records |
| Individual attempt snapshot / summary serialization |32KiB /128KiB |

These are proposals, not consumed allowances. Gate B1 helper mapping plus six
future helpers would total7 mappings/336 applications/21 conversions across R2;
actual totals must include failures and stop early. No extra helper preflight.
Raw reported work is distinguished from conservative reservations. Immutable
terminal/summary/source manifests fit the1MiB retained evidence target; reserve
space for failure evidence before admitting a next case. If a bound is inadequate,
revise before approval, never silently enlarge it during execution.

Pilot clock begins before genuine run claim/ledger writes and ends after final
terminal/read-back/exit observation, including source checks, helpers, validation
and evidence processing. Builds/fixtures/readiness are separate. Retain nested
intervals without double-counting them in totals. Each consumed attempt reserves
115s, never refunded. Actual elapsed time does not reduce reservation consumption.

Admission before consumption and again before launch requires at least129s
remaining:120 CLI +2 helper +5 cleanup observation +2 closure margin. Also check
remaining explicit evidence-processing allowance. This conservative gate may
stop before six attempts if earlier work is slow; permission for six is not a
guarantee of six completions. Six120s invocations plus helpers cannot fit720s;
do not claim otherwise. Normal success may complete far earlier, but no new timing
measurement is asserted. Preserve690s calculation reservations separately.

Observed CLI timeout, stream/memory/time failure triggers ordinary termination
and immediate stop. At most one active child (CLI or arithmetic helper) exists.
One cleanup observation wait is capped at min(5s, remaining pilot time); no extra
post720s success allowance. When time is exhausted or exit cannot be confirmed,
record cleanup unconfirmed/failed and report failure; never launch another case.
All actual cleanup time is included in reported pilot wall. A blocked native call
can overshoot an observed limit; record the overrun rather than claiming hard
enforcement. Polling, cooperative deadlines, ordinary Kill and sampled thresholds
provide no hard memory/output/process-tree or parent-death cleanup guarantee.
No descendant tree is intentionally created, and no native supervision added.

Before every invocation require durable consumed-record read-back, actual source/
binary/plan identities and time/resource admission. Stop on any source, launch,
capture, observation, math, helper, persistence, size/time or closure failure.
No retries, replacement run ID, later case after failure or automatic resumption.
Never fabricate partial W/L/T on failed enumeration. Every launched slot remains
consumed even if no complete output exists.

## 11. Evidence, review and acceptance boundaries

The eventual tracked record must retain bounded raw CLI/helper output and
essential structured reports for each actual attempt, source/executable/plan
identities, chronological approvals, consumed ledger, failure snapshots, memory
scope/timestamps, helper counters and authoritative terminal/exit disposition.
Ignored files are supplemental; no executable needs committing. Preserve file
digests, commands, exit/duration and environment metadata. Append result evidence
only after the clean timed execution ends, avoiding source mutation between cases.

For six successful cases report internal/external duration, N/duration throughput,
sample coverage/maxima, output/evidence size and helper/validation durations;
then min/max/mean/median/sums and actual total wall. No six-case statistics on a
partial run. Deliberately selected cases do not certify complete-generation
throughput, full47008 feasibility, solver convergence or production applicability.
D01's historical PE3 representative clock is not a universal R2 limit.

Fresh readiness review must inspect actual changed functions/orchestration,
preserved numeric semantics, identity/root/authorization, all observation/helper
fields, terminal receipts/failure precedence, direct RED/GREEN evidence, counters
and zero-genuine isolation. Resolve material findings before owner publication
and genuine approval. After execution obtain a fresh independent mathematical,
source and evidence review without repeating any genuine calculation. Internal
review does not replace external ChatGPT review or final owner acceptance.

Actual R2 new genuine attempts/boards now:0/0. Current P2.4 lifetime remains1
genuine attempt and1712304 complete board evaluations in a failed operational
pilot. Only if six future calls succeed would lifetime become7 attempts and
11986128 complete board evaluations. These are projections, not actual R2 totals.
No complete source, certification type, payoff provider, P2.5 work, optimization,
solver experiment or acceptance of parent P2.4 follows from this design.

## 12. Approval checklist and current turn disposition

- [x] Verify accepted R1 checkpoint, clean baseline, ancestry, PR and CI.
- [x] Read actual R1 evidence and preserve historical hashes; no harness rerun.
- [x] Inspect dormant integration; specify defects, alternatives and five files.
- [x] Define noncircular source/build/plan identity and distinct R2 root.
- [x] Define helper retention, required observations and durable terminal evidence.
- [x] Propose finite preparation and six-call envelopes with timing limitations.
- [x] Identify Restricted policy and separate process-only approval prerequisite.
- [x] Fresh independent read-only design/builder review and resolution.
- [ ] Explicit owner approval of Gate B design, preparation budgets and any
  separately stated process-only fixture/readiness exception.
- [ ] Gate B implementation/RED/GREEN/final/build/helper/readiness evidence.
- [ ] Owner-controlled committed integration checkpoint and acceptance.
- [ ] Concrete immutable plan digest, execution commands and separate Gate C
  genuine/policy authorization.
- [ ] Actual six-call pilot and post-pilot review; external acceptance.

Only this R2 document is created in Gate A. No runtime verification, integration
modification or gate removal occurred. No stage/commit/push/merge/deploy. Final
read-only review/check results will be appended below. Do not use the task's
genuine-result READY FOR INDEPENDENT REVIEW label before all six actual results
and required evidence exist. Current state is DESIGN PREPARATION ONLY.

## 13. Fresh independent design review and final Gate A evidence

A fresh isolated reviewer inspected the owner request, this proposed design,
actual dormant R1 entry/module, relevant helper and accepted evidence. It used
read-only source/Git inspection only: no import, script, fixture, build, helper,
hash, process, arithmetic, mapping or equity workload and no edits.

Initial findings:0 Critical /1 Important /0 Minor. The Important finding asked
who observes final controller completion/time in the existing-shell model. The
explicit section7 caller contract now binds that observer, script-return/error
semantics, shared clock, immutable receipt and final transcript observation to
the exact future Gate C command. Missing caller evidence leaves certification
undetermined. No additional shell process or implementation framework is added.

After reading the correction, the reviewer closed the finding and reported
**0 Critical /0 Important /0 Minor outstanding**. Builder check:
**nothing important left**. This is design review only; actual readiness,
execution and external/owner acceptance remain separate gates.

Gate A actual workload: read-only Git/connector/document/source inspections,
three preservation SHA reads totalling112772 bytes, policy read and this design
document. Zero fixture invocations, tests, builds, helper calls, mappings,
transformations, utility conversions, genuine attempts or new boards. One patch
attempt found no matching context and made no change; the corrected documentary
patch succeeded. No command or workload was retried through an alternative
mechanism. No execution-policy change was applied.

Final Git HEAD/branch remain the accepted R1 baseline above. Tracked diff is
empty; only `docs/reviews/pe6-4-p2-4-r2-fresh-genuine-pilot.md` is untracked and
unstaged. `git diff --check` exited0; explicit text inspection of this untracked
addition found no trailing whitespace. Command-local safe.directory was used,
without Git configuration changes; the sandbox warns that it cannot read the
user's global ignore file. Status completed successfully. No stage, commit,
push, merge, deploy or unrelated change.

### Owner decisions requested now

1. Approve the proposed five-file Gate B integration design and finite fixture,
   two-build and one arithmetic-only helper readiness allowances in section8.
2. Separately approve process-only RemoteSigned for those R2 Gate B fixture/
   readiness processes, if desired, with user/machine policies unchanged.

Neither decision authorizes genuine equity. Do not remove the R1 refusal, launch
the R2 CLI or start P2.5. After Gate B, owner-controlled publication/acceptance
and a separate exact-plan/digest Gate C authorization are still required.

**PE6.4-P2.4-R2 — DESIGN READY FOR OWNER APPROVAL; GENUINE EXECUTION NOT AUTHORIZED.**

## 14. Owner approval and Gate B implementation plan — 2026-12-10

The owner explicitly replied **Approve Gate B design and preparation**, and
separately **Allow process-only RemoteSigned for R2 Gate B**. These approve only
the design/preparation limits above; Gate C genuine equity remains unauthorized.
Record the exception per verification process and confirm persistent policy
unchanged. Existing dedicated feature checkout is retained as the approved
workspace; no worktree/environment/publication change is requested or necessary.

### Gate B implementation plan

Goal: implement only the five approved paths and verify non-equity readiness.
Architecture: shared pure module validation/state/evidence functions; separate
R2 entry with fixed helper readiness and explicitly gated future execution;
new fixture ledger/harness preserving all65 R1 expectations.
Tech stack: existing Windows PowerShell/.NET and pinned Rust; no dependencies.
Spec: sections3–11 above. Execute inline using executing-plans/TDD; final fresh
independent review. User scope overrides generic extra plan/workspace/commit files.

Review focus: exact helper integer types; required timestamp absence; accidental
R1-root access; missing/failed completion receipt; exhausted allowance/refund.

1. [x] Prepare new ledger/retained helper fixture; write six behavioral RED cases.
   Extract only original helper comparison and closure/candidate projection into
   testable module functions without correcting behavior first. Run invocation1
   RED, require6 intended failures and no syntax/import failure.
2. [x] Write remaining fixed112-case suite before correcting functions. Extend
   New-P24Run/Complete-P24Attempt with explicit R2 profile; add strict helper/plan/
   manifest/observation checks, candidate/summary/receipt and scoped persistence.
   Preserve legacy expectations and no genuine/module process capability.
3. [x] Add gated R2 entry with ValidatePlan/Readiness/Execute contracts, narrow
   bounded process observation, full helper evidence and shared caller closure.
   Never invoke Execute in Gate B. Run invocation2 GREEN within remaining limits.
4. [x] Build CLI/helper once each, retain commands/versions/inputs/executable
   identities; run exactly one bounded arithmetic-only A readiness invocation.
   Obtain fresh source/evidence review; resolve material findings using remaining
   capacity. Run invocation3 final112 cases; invocation4 is bounded contingency.
5. [x] Recheck protected hashes and exact scope, retain actual accounting/raw
   readiness evidence and report. Return for owner-controlled commit/push;
   bind final clean execution plan only after that separate accepted checkpoint.

No task authorizes staging, commit, push, merge, genuine launch or P2.5.

## 15. Executed RED, full correction pass and blocked final — 2026-12-11

Supplemental ledger remains the single
`target/pe6-4-p2-4-r2/fixtures/r2-acb0917-20261210/` identity. Its date identifies
the original preparation, not permission to restart on the new calendar date.
No reset, deletion, overwritten result or attempt refund occurred.

### Invocation1: meaningful six-case RED

After behavior-preserving dormant validation/projection extraction, the new
R2 fixture harness ran only the six approved regressions. Exact output:

```text
FAIL R01: EvidencePath: R1 root required
FAIL O01: Expected rejection was absent
FAIL H01: Expected rejection was absent
FAIL C01: Durable summary lost the six attempt collection
FAIL C05: Durable validated candidate still PENDING
FAIL H03: Expected rejection was absent
```

Exit1;6 cases,5 reached assertions,36 scalar requests,2 state updates,
472.1233ms,0 genuine/boards. R01 fails the intended positive root admission
before its assertion. Other failures are assertions of the documented defects,
not syntax/import failures. `01-red.txt` and `01-result.json` retain evidence.

### Invocation2: full112-case correction pass

Result:95 passed /17 failed,1476 assertions,10952.1940ms. All65 retained R1
expectations passed in the new ledger; the historical R1 harness was not run.
The fresh reviewer identified six Important integration issues, detailed below.
R2P02/P07 directly reproduced missing build/caller identity rejection. A
PowerShell argument-mode `-2568456000L` string conversion error prevented helper
utility validation in multiple cases; it was corrected to explicit parenthesized
Int64 values. These conversion failures are not mathematical mismatches.

Synthetic summary failures were traced to Copy-P24Value checking PSCustomObject
before dictionary/array types: pipeline wrappers could copy adapter properties
rather than record entries. Dictionary/array handling now precedes an exact CLR
PSCustomObject check. Assertions/expected counts were retained; no tolerance was
changed. `02-full.txt`/`02-result.json` preserve all17 failures rather than
rewriting them as successful verification.

### Invocation3: full GREEN

Result: **112 passed /0 failed**,1502 assertions,12487.2518ms. Full output lists
PASS for A01, B01–B12, C01–C18, D01–D04, E01–E12, F01–F12, G01–G05, H01,
R2P01–P10, R2R01–R06, R2H01–H12, R2O01–O08, R2C01–C08 and R2B01–B03.
Counters:1478 scalar requests,275 state updates,204318 charged write bytes,
1 fixture evidence hash/885 bytes;0 genuine/boards/mappings/synthetic processes.
Evidence: `03-full.txt` and `03-result.json`.

This passing run predates the later ledger-filter correction. It is not final
verification of the current harness. Runtime observation fixtures remain
explicitly synthetic, with fixture profiles/paths, not genuine CLI measurements.

### Invocation4: command blocked, zero cases; allowance consumed

The final command was attempted once after helper readiness. Its broad
`*-result.json` prior-result selection incorrectly counted `readiness-result.json`
alongside the three numbered fixture records, and failed the expected ledger
count before the invocation reservation or fixture loop:

```text
Invocation ledger gap
...pe6-4-p2-4-r2-controller-tests.ps1:407 char:36
if($prior.Count -ne $Invocation-1){throw 'Invocation ledger gap'}
```

Command exit1;0 cases,0 assertions,0 validator calls/updates/hashes,0 genuine/
boards. Observed outer command interval1106.6766ms is conservatively charged;
no internal fixture stopwatch began. `04-result.json` is explicitly labelled
**manually recorded after the blocked command**, not a harness-produced pass.
The original `04-full.txt` redirect is empty: the terminating error surfaced in
the session tool result. `04-command-error-transcript.txt` preserves a labelled
verbatim copy of that tool error (chunk e146e4), not invented redirected output.

The harness now selects only case-sensitive `^[0-9]{2}-result\.json$` names.
The loader actually uses this shared selector, and R2B02 now asserts exclusion
of readiness-result while retaining03-result. Static parsing/review passed.
**This correction and regression have not been runtime verified.**

Four commands are consumed even though the fourth started no cases. Invocation
guards still allow at most4; no fifth command, replacement identity or implicit
retry was attempted. Final verification requires a separate owner exception.

### Policy exception actually used

Each fixture/readiness verification process used only the separately approved
process-scoped RemoteSigned exception. CurrentUser/LocalMachine policies were
checked unchanged. A fresh final shell reports effective Restricted. No nested
PowerShell child, permanent policy or Defender/security change occurred.

## 16. Implemented corrections and independent readiness review

Only the five approved paths changed. The original R1 pilot entry/harness and
both historical reports remain unchanged. Module exports preserve the numeric
contract and explicitly separate R1-compatible fixtures from strict R2 states;
no R1 state/receipt promotion to R2 or legacy entry activation is allowed.

Fresh independent source review initially found0 Critical /6 Important:

| Finding | Correction / executed evidence |
|---|---|
| Actual runs-parent claim rejected | Narrow claim-file exception at approved parent; R2R02 checks actual path contract without writing a genuine run claim. |
| Caller receipt digests not associated | Pure terminal validator now requires observed summary/terminal digests and run identity; R2C08 rejects mismatch and missing receipt. |
| Build checkpoint/input and caller unbound | Strict build-input/build-binding/caller digests and retained metadata; P02/P07 reject mismatches. Actual build record below. |
| Processing intervals undercounted | Shared total clock minus measured CLI/helper intervals includes source checks, capture, hashes and closure. No manual interval gaps or double counting. Actual genuine timing integration remains unexecuted. |
| Helper success allowed missing observations | Require helper timestamps, executable/arguments, output paths/lengths/text/digests and complete report; H11 rejects missing fields; actual readiness below confirms current successful path. |
| Cleanup could replace primary helper error | Shared helper failure registered before cleanup; helper cleanup/final exit attributed to helper, preserving CLI cleanup; H12 verifies first failure. |

A further Important review finding required freezing external plan/manifest/
build/caller artifacts, not merely tracked source. All five external artifact
byte sets are now compared before CLI/helper launches and closure; attempt-set
comes from validated frozen plan bytes. Final source review closed this finding.
Raw capture digests and12 frozen consumption/result snapshots form a36-artifact
closure manifest; hash/space reservations include these checks and the caller.
Success remains provisional without the correctly bound existing-shell receipt
and final observed outcome. Failure summaries retain every attempted case, not
only the last attempt, with durable failure precedence and honest persistence
limitations. No new native supervision or process-tree framework was introduced.

The reviewer read actual GREEN3, both builds and full helper readiness evidence;
it found no remaining material static source blocker. After invocation4 it
reviewed the anchored selector fix and confirmed the guard remains closed to
extra runs. It explicitly states **Gate B is not final verified/ready** because
that regression has not run. Review performed only source/Git/evidence reads;
no scripts/imports/tests/builds/hashes/helpers or mathematical workloads.

The new filter defect is corrected in source but remains an open verification
gate. No unqualified final0/0/0 readiness/acceptance claim is made. Independent
final evidence closure is required after an authorized passing final run.

## 17. Actual release builds and arithmetic-only readiness

Existing toolchain: rustc1.100.1 (20ddd0171,2026-11-25), host
x86_64-pc-windows-msvc, LLVM23.1.5; cargo1.100.1 (3acc79c0c,2026-11-05).
No installation, alternate environment or toolchain change.

| Exact build command | Exit | Observed outer build ms |
|---|---:|---:|
| cargo build --release --locked --bin equity-calculator |0 |475.8223 |
| cargo build --release --locked --example pe6_4_p2_4_validate |0 |300.2456 |

Both commands ran exactly once and reported Finished release profile. Existing
cached artifacts were reused; these are measured build invocations, not fresh
compilation benchmarks. PowerShell wrapped Cargo's normal stderr progress line
as NativeCommandError in the retained stderr text; actual Cargo exit codes are0.
This is not a failed build or security detection. Combined observed776.0679ms.

Read-back of current relevant Cargo configuration found none in the repository/
ancestors or active Cargo home. Recorded RUSTFLAGS, encoded flags, wrappers,
build target, target directory, RUSTC and RUSTUP_TOOLCHAIN overrides are unset.
Only current build context was read; no alternative installation/OS investigation.

Build-input manifest:38 files/451400 bytes, SHA-256
`b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748`.
Rust/Cargo/helper inputs are unchanged from accepted R1. Build checkpoint is
acb0917; controllers are uncommitted Gate B changes, not a clean execution
checkpoint. Retained build binding includes exact commands/results, versions,
environment/configuration, input digest and binary identities:

| Executable | Bytes | SHA-256 |
|---|---:|---|
| target/release/equity-calculator.exe |184320 |2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e |
| target/release/examples/pe6_4_p2_4_validate.exe |208384 |8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f |

Build binding SHA-256:
`d49387cb022c16d8311e1b7330ef37e1b7b596366a050d25d34dae722ad9eb9f`.
These identities establish retained build evidence, not final clean-checkpoint
or genuine-source provenance. No rebuild occurred during readiness.

Exactly one approved arithmetic readiness entry was invoked:

```text
pe6-4-p2-4-r2-pilot.ps1 -Mode Readiness -HelperSha256 8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f
```

It launched only the fixed helper command:

```text
target/release/examples/pe6_4_p2_4_validate.exe --case A 730541 975909 5854 1712304
```

Readiness entry exit0; outer1078.2506ms. Actual helper PID28648, exit0,
external72.6161ms. Start2026-12-10T21:28:27.9032248Z;
end2026-12-10T21:28:27.9632840Z (local client date2026-12-11).
Stdout1257 bytes, SHA-256
`9c5defef68bf72f3ea6220712c62ff531ac19cc62cead691d24b99bd65ecbb49`;
stderr0, empty SHA-256e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.
Current native capture and historical2518-byte captured helper fixture retain
their distinct raw identities; no byte-equality claim is made.

Full structured report validated: A tuple[40,41,46,51], key1672075, Exchanged,
orbit24, not self-reversing; requested730541/975909/5854/N1712304; canonical
975909/730541/5854; exact equity1466936/3424608 and1957672/3424608.
Utilities at S500/1000/1500 and blinds50/100:

| S | Exact SB numerator /N | Reduced SB | SB chips | SB BB |
|---:|---|---|---:|---:|
|500 |-122684000/1712304 |-7667750/107019 |-71.64849232379296 |-0.7164849232379297 |
|1000 |-245368000/1712304 |-15335500/107019 |-143.29698464758593 |-1.4329698464758593 |
|1500 |-368052000/1712304 |-7667750/35673 |-214.94547697137892 |-2.149454769713789 |

BB values are exact negatives, with their four floating readouts actually checked.
Helper usage: **1 mapping,48 transformations,3 utilities,0 compatible visits,
0 address checks,0 boards,0 genuine calculations**. Shared state/report persists
the complete helper output, executable/argument/timestamp/capture identities and
validated structured object. `readiness-result.json`, `A.readiness.json` and raw
helper files retain actual evidence. This supplied-count arithmetic does not
regenerate or repair historical A, nor complete fresh R2 A–F.

### Source identity and preservation before additional verification

Current45-file source manifest covers602377 bytes. Its SHA-256 is
`ef7721b63ae03cde1769bc4a3ed7887b1979d0c1d246fe90e575c419cdf8cacf`;
it is explicitly named source-manifest-before-additional-verification.json.
Modified/new code identities:

| File | Bytes | SHA-256 |
|---|---:|---|
| controller.psm1 |46415 |00200c612898cbec0d10d8b5ba77136d12ac9b4b1ea3c46308adf23704391189 |
| r2-controller-tests.ps1 |37834 |3d03a077283cca79fb8a983e8a4f351575f40b3728f820c93a7354f06144feac |
| r2-pilot.ps1 |25055 |5931e614ecb6601edb9eeb78cd09ab8429273abab715bbf70886317087af6e6e |

The original report/helper/A fixture digests still exactly match section1;
new retained-helper-a.json exactly matches historical6bea61b4…5544. No original
evidence was changed. A metadata-only Measure-Object projection could not read
Hashtable bytes and recorded a null source_bytes; the persisted manifest was
summed into a separate size-correction record without repeating any hash or
fixture command. All48 source-identity hash operations remain charged.

## 18. Cumulative preparation accounting and final static checks

The same `target/pe6-4-p2-4-r2/fixtures/r2-acb0917-20261210` ledger is retained;
the client date change does not reset consumption. No failed invocation is erased.

| Resource | Actual cumulative consumption | Approved ceiling / status |
|---|---:|---|
| Fixture command invocations |4 |4; exhausted, including blocked invocation4 |
| Fixture cases started |230 |342; unused cases do not authorize another command |
| Fixture assertions |2983 |175104 |
| Fixture scalar calls / updates |2285 /526 |43776 /21888 |
| Including readiness scalar calls / updates |2358 /535 |Within the same conservative ceilings |
| Observed fixture/blocked-command intervals |25018.2457ms |80000ms cumulative; longest full run12487.2518ms <20000ms |
| Charged module writes, including readiness |388720 bytes |8MiB generated-write reservation |
| Preparation SHA operations / bytes |98 /2092198 |256 /256MiB, including Gate A and failures |
| Release builds |2 |2; exhausted |
| Arithmetic readiness calls |1 |1; exhausted |
| Readiness mapping / transformations / utilities |1 /48 /3 |Approved single arithmetic readiness only |
| Genuine CLI attempts / newly evaluated boards |0 /0 |Not authorized |
| Rust test/solver workloads / synthetic process trees / new PowerShell children |0 /0 /0 |Not authorized |

Invocation4 time is the conservative outer command interval, not a started
fixture stopwatch. Build intervals total776.0679ms; helper interval72.6161ms
(entry outer1078.2506ms), separately recorded. These observations do not measure
all interactive editing/review wall time or certify an unexecuted genuine pilot.

Read-only scratch inventory after retaining the labelled error transcript and
metadata correction:410 files/415993 bytes. Adding that entire inventory again
to module write charges gives804713 bytes, a conservative duplicate-inclusive
accounting of retained generated data, below8MiB. Scoped stored fixture data is
below16MiB. Report was59981 bytes before this closing section; retained report
plus scratch evidence remain below1MiB. Failed/empty redirect artifacts remain.
No unobserved hard memory, output or cleanup guarantee is inferred.

Final read-only Git checks use a command-local
`-c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine` because the
sandbox account differs from the owner. Initial bare Git commands rejected
dubious ownership; no persistent Git configuration or permissions were changed.
Command-local checks resolve HEAD to
`acb0917b415ebfd9c698d3280dfe3fccda4a5109`. Git warns that the owner's external
ignore file is inaccessible and that LF may become CRLF on a future Git write;
these are recorded limitations, not execution or acceptance evidence.

Final working-tree status contains exactly the approved five paths:

```text
 M scripts/pe6-4-p2-4-controller.psm1
?? docs/reviews/pe6-4-p2-4-r2-fresh-genuine-pilot.md
?? scripts/pe6-4-p2-4-r2-controller-tests.ps1
?? scripts/pe6-4-p2-4-r2-pilot.ps1
?? tests/fixtures/pe6-4-p2-4/retained-helper-a.json
```

`git diff --check` exited0 for tracked changes. New files also require direct
whitespace inspection because ordinary Git diff does not include untracked
content. Direct inspection of all four untracked files found no trailing
whitespace; repeated tracked `git diff --check` exited0. No staging, commit,
push, merge, environment change or genuine run.

## 19. Remaining owner decision and acceptance gates

**Gate B remains incomplete: final fixture verification is blocked by the
exhausted four-command allowance.** GREEN3 predates the ledger selector fix and
its added assertion; neither is claimed runtime verified. The latest independent
static review found no additional material source defect, but does not replace
the missing final run or independent final evidence closure.

Independent read-only closure of sections15–19 found no material misstatement:
GREEN3 versus unverified final source, consumed blocked invocation4, labelled
session-error copy, build/helper records and cumulative fixture totals agree.
The reviewer read recorded hashes without recomputation and ran no workloads.
This closes the current incomplete-status report review, not Gate B verification.

Smallest next action, **PROPOSED, NOT AUTHORIZED**: owner approval for exactly
one fifth full112-case fixture invocation, with only the harness invocation guard
extended from4 to5. Preserve the existing ledger and all consumed work. The
cumulative cases would reach342 exactly; retain the original20s invocation,
80s cumulative fixture, scalar/update/assertion, write/hash and other ceilings.
The process-only RemoteSigned exception must explicitly cover that fifth R2
fixture invocation, preserving user/machine policy. This proposal grants no
additional build, arithmetic-helper, genuine calculation or automatic retry.
If it fails or reaches any ceiling, stop and report; another run needs a new
owner decision. Refresh changed-source identity within the remaining hash budget
and obtain independent read-only closure after the authorized final evidence.

Subsequent gates remain separate: owner-controlled clean committed integration
checkpoint; complete concrete build/source/executable/plan/caller binding and
review; separate explicit owner six-case genuine authorization; actual complete
six-case execution and durable closure; fresh independent mathematical/evidence
review; external review and explicit owner acceptance. No P2.5 authorization.
No full R2 READY FOR INDEPENDENT REVIEW status is issued by this preparation.

## 20. Owner-approved fifth invocation — 2026-12-11

The owner explicitly replied **Approve one fifth fixture invocation and
process-only RemoteSigned** to the precise section19 exception. This authorizes
exactly one additional112-case command and the narrow guard extension4 to5;
the same ledger,342-case cumulative ceiling,20s/80s fixture limits and all other
limits remain. No extra builds, helper calls, genuine equity or automatic retries.
The harness guard now admits5; all reservation/case/ledger checks remain unchanged.
The fifth command has not run at the time of this approval entry.

## 21. Final Gate B preparation evidence - 2026-12-11

The single fifth command was:

```text
& ./scripts/pe6-4-p2-4-r2-controller-tests.ps1 -Selection Full -Invocation 5
```

It ran in the existing verification PowerShell process with the separately
approved process-only RemoteSigned exception. CurrentUser/LocalMachine remained
Undefined before and after; no new PowerShell child or permanent policy change.
Exit0. Retained05-full.txt ends with R2B02PASS, R2B03PASS and:

```json
{"invocation":5,"selection":"Full","started":112,"passed":112,"failed":0,"assertions":1503,"usage":{"scalar_calls":1478,"state_updates":275,"write_bytes":204318},"hash_usage":{"bytes":885,"operations":1},"elapsed_ms":9916.6553,"genuine":0,"boards":0,"mappings":0,"synthetic_processes":0}
```

This exercises the corrected selector and the added readiness-record exclusion
assertion. No sixth fixture command, additional build or helper call occurred.
No genuine CLI invocation or newly evaluated board occurred.

Final cumulative fixture accounting:5 commands,342 cases,4486 assertions,
3763 scalar calls,801 updates,34934.9010ms observed fixture/blocked intervals.
Including arithmetic readiness:3836 scalar calls,810 updates,593038 charged
module-write bytes. All original non-invocation ceilings remain unchanged.
All five command slots and342 cases are exhausted; no further retry is authorized.
Builds remain2/2 and arithmetic readiness1/1.

Final identity read-back first rehashed the six selected protected/controller
identities from the prior identity record:6 operations/125400 bytes/108.9177ms.
Only the harness changed. An OrderedDictionary Select-Object display showed null
fields; the saved JSON was read back and has the actual counts. No hash repeated
for that display correction. Then the complete45-file source manifest was
refreshed:45 source hashes plus manifest hash,46 operations/607955 bytes,
257.5551ms. Exactly the harness differs from the earlier complete manifest;
its two authorized guard edits account for the2-byte increase.

Final harness37836 bytes, SHA-256:
`1895f1eae4657e59ba475779dade73dc068b54031a4207555bf9c905be86dc34`.
Final45-file source602379 bytes; manifest5576 bytes, SHA-256:
`b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b`.
Records:builds/source-identity-after-fifth-verification.json,
builds/source-manifest-after-fifth-verification.json and associated accounting.
Protected original report/helper/A, retained helper and unchanged module/entry
identities agree with earlier evidence. No binary identity changed or rebuilt.

Total preparation SHA consumption is151 operations/2826438 bytes, including
Gate A, all fixture hashes and both final identity groups; below256/256MiB.
Scratch inventory after these records:607 files/622418 bytes, below16MiB.
Adding that complete inventory again to charged module writes gives1215456
bytes, conservatively below8MiB. Report plus scratch retained evidence remain
below1MiB. All previously recorded failures and the blocked invocation remain.
No hard memory, process-tree, parent-death or universal termination guarantee.

Fresh independent read-only review confirmed112/112, R2B02 regression coverage,
342/342 cumulative cases,4486 assertions and34934.9010ms, consistent scalar/update/
write consumption and no unresolved material source findings. It ran no scripts,
imports, hashes, tests, builds or mathematical workloads. It distinguishes Gate B
preparation from clean-checkpoint acceptance and genuine Gate C authorization.

A documentation append used the shell default encoding at the section20
boundary; it was normalized to UTF-8 before final inspection. No source,
fixture evidence or execution was changed or repeated for this formatting fix.

### Retained actual arithmetic-readiness stdout

The following is the actual1257-byte helper capture retained earlier, presented
as text (the byte digest and original raw file identity remain in section17).
This is supplied-count arithmetic only, not a fresh equity result:

```json
{"case":"A","canonical_tuple":[40, 41, 46, 51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0}

```

Gate B preparation is READY FOR OWNER REVIEW. Genuine R2 execution remains
unauthorized. No staging, commit, push, merge or P2.5 work.

Final report/evidence closure review: **0 Critical /0 Important /0 Minor
outstanding**, within Gate B preparation only. All three PowerShell files parse
with zero errors. Scripts/report pass strict UTF-8 inspection. Applying that
check initially to the exact retained helper capture rejected its existing
UTF-16LE BOM; the capture was preserved and checked with BOM-aware text decoding
and JSON parsing instead. No encoding change or new helper call occurred.
All five scoped files have no trailing whitespace; tracked git diff --check
exited0. Final Git status remains exactly the five paths listed in section18,
with no staging. Fresh shell policy list has all five scopes Undefined.
Final report before this closing note was71615 bytes; report plus622418-byte
scratch evidence remain below1MiB. No further fixture command is authorized.

## 22. Owner acceptance of Gate A/B and concrete Gate C binding - 2026-12-11

The owner explicitly accepted Gate A/B following external review, successful
CI79/run48655417932,112/0 final fixtures and342 cumulative cases. Accepted HEAD
cd1129c21b9b9b445ef636470155cd648878c50b was clean, including untracked inspection,
on feature/pe6-independent-verification; R1 acb0917 is an ancestor. PR9 was open/
unmerged at that SHA. GitHub connector independently returned CI completed/success.
Historical ordinary Rust306/0/3 was not rerun. Only the exact five approved Gate B
paths changed between commits; no production Rust/Cargo/helper change occurred.
Original P2.4/R1 reports, original A and legacy entries remained unchanged.

Execution SHA cd1129c21b9b9b445ef636470155cd648878c50b and retained build SHA
acb0917b415ebfd9c698d3280dfe3fccda4a5109 were bound separately. The actual validator
compared45 current source files/602379bytes against the exact retained manifest,
matched38 build inputs/451400bytes and verified both retained binary hashes.
No line-ending assumption or rebuild. Plan/caller/source/build artifacts are
retained verbatim below. Source/build/executable/plan identities were verified
again by the single genuine entry before admission under the approved caller.

Plan SHA256:
7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5
Caller SHA256:
7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be
Run ID:r2-gatec-cd1129c-20261211-01
Audit ID:Arthur-Harutyunyan-GateC-r2-cd1129c-20261211-01
The audit ID does not authenticate or authorize execution by itself.

Exactly one non-executing ValidatePlan call, separately approved process-only
RemoteSigned, returned VALID_PLAN_NO_EXECUTION/exit0 in2139.0363ms with52 actual
hashes/1024178bytes. Manual binding5hashes/29095bytes/776.9853ms; cumulative
preparation208/256hashes/3879711bytes. No preparation CLI/helper launch or board.
Fresh independent concrete readiness review0Critical/0Important/0Minor; caller
review was static, not a synthetic runtime check. Two timing findings were
corrected before immutable caller/plan digests were formed. No exhausted Gate B
fixture/build/arithmetic-readiness allowance was reused.

## 23. Explicit genuine approval and exact one-call execution

The owner replied **Approve this bound six-case execution and process-only
RemoteSigned** to the request binding both full digests above, clean cd1129c,
ordered six genuine A-F cases,10273824 new-board ceiling, unchanged limits and
zero retries/builds/fixture reruns. The actual owner message is the authority;
owner-execution-approval.json below is the retained audit record.

Exact existing-shell command executed once:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy RemoteSigned -Force
& ([scriptblock]::Create([IO.File]::ReadAllText('C:\Arthur\Repos\Poker\the-study-poker-engine\target\pe6-4-p2-4-r2\plans\r2-gatec-cd1129c-20261211-01\caller-command.txt'))) -ApprovedPlanSha256 '7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5' -ApprovedCallerSha256 '7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be'
```

No new PowerShell child, permanent policy change or security bypass. CurrentUser/
LocalMachine were Undefined before, and a fresh post-run shell shows all five
policy scopes Undefined. The accepted entry called six CLI processes and six
arithmetic helpers in A-F order, without retry, batching, replacement or parallel
execution. No controller/source/limit/tolerance change occurred during execution.
All UTC timestamps below are labelled UTC; the owner-facing date is2026-12-11
Asia/Yerevan. No host-local timezone assumption is used.

## 24. Actual failed operational disposition

**FAILED_STOPPED / Gate C incomplete.** Caller command exited1. Its actual tool
output, retained below as a labelled session transcript copy, reports:
script_returned=false, elapsed_ms79492.4992, primary CumulativeProcessingTimeBudget.
Six CLI processes exited0 and six helper processes exited0; all per-case
mathematical checks and results were persisted. Complete-P24Attempt recorded F
before the next ProcessingGate threw. This is a processing-budget failure,
not a mathematical or CLI/helper failure and not a Defender/security detection.

The unchanged processing gate requires <=18000ms outside observed CLI/helper
intervals. Its failed sampled value was not persisted. The failure code and
source identify the violated gate; do not substitute the later final residual
for that earlier sample. At caller failure observation, wall79492.4992 minus
59251.7345 CLI minus721.6614 helper =19519.1033ms, including subsequent failure
handling/persistence. No profiling was performed to attribute component costs.
No timing threshold is relaxed and no environment alternative is investigated.

Authoritative failure-override.json and summary.failed.json are retained.
There is NO summary.pending.json, terminal.json, caller-completion.json,
caller-observation.json or caller-transcript.txt success artifact. The caller
never received a successful entry return, so its success receipt protocol did
not execute. Its failed final observation exists in the actual session transcript.
The six pending result files cannot establish successful pilot completion.
F.result.json records the earlier validated pending state; later failure records
correctly supersede it. Persistence booleans in snapshots describe their sampling
instant, not anticipation of the write containing that snapshot.

No genuine attempt was retried or compensated manually. All six slots are
consumed and the authorization is closed. No controller correction is implemented.
Parent P2.4 remains IN PROGRESS and original failed pilot remains separate.

## 25. Mathematical outcomes and limited performance observations

Every fresh result has N1712304 and W+L+T=N. Each came from its own genuine
complete CLI enumeration, not historical substitution, suit derivation or reversal
instead of execution. Accepted historical A is reproduced; fresh B equals fresh A;
fresh C reverses A. F has W=L, exact one-half equity and zero called utility.

| Case | W | L | T | SB equity numerator /3424608 | SB equity % | Key /orientation |
|---|---:|---:|---:|---:|---:|---|
| A | 730541 | 975909 | 5854 | 1466936 | 42.835150767621 | 1672075 /Exchanged |
| B | 730541 | 975909 | 5854 | 1466936 | 42.835150767621 | 1672075 /Exchanged |
| C | 975909 | 730541 | 5854 | 1957672 | 57.164849232379 | 1672075 /Preserved |
| D | 1388072 | 317694 | 6538 | 2782682 | 81.255489679403 | 1722473 /Exchanged |
| E | 1069685 | 634101 | 8518 | 2147888 | 62.719236771041 | 1604442 /Exchanged |
| F | 12666 | 12666 | 1686972 | 1712304 | 50.000000000000 | 1727759 /Preserved |

BB equity numerator is2L+T, with the same3424608 denominator. Four distinct
canonical keys are independently derived from the helper records:
A/B/C1672075 canonical975909/730541/5854;
D1722473 canonical317694/1388072/6538;
E1604442 canonical634101/1069685/8518;
F1727759 canonical12666/12666/1686972. Requested orientation reconstruction
matches every input. D/F have orbit12; A/B/C/E have orbit24. Only F is
self-reversing.
The failed summary reports canonical_count0; this is a diagnostic discrepancy,
not the count of genuine helper representatives. See review findings below.

For S500/1000/1500, blinds50/100, all18 supplied-count utility conversions satisfy
U_SB=S*(W-L)/N, U_BB=-U_SB, BB units=chips/100. Exact signed numerators, reduced
fractions and floating values remain in the raw helper reports below. The helper
is arithmetic-only; it does not independently establish outcome generation.
No strategic EV, equilibrium, training or full-generation throughput is claimed.

| Case | Internal ms | External CLI ms | Boards/s using internal time | Helper ms | Samples | Max sampled working /peak bytes | CLI/helper stdout bytes |
|---|---:|---:|---:|---:|---:|---|---|
| A | 8936.7596 | 9107.6699 | 191602.33 | 135.8670 | 9 | 3981312 /3981312 | 512 /1257 |
| B | 9415.8186 | 9522.5866 | 181853.97 | 118.6103 | 10 | 3981312 /3981312 | 512 /1257 |
| C | 9165.7447 | 9279.6371 | 186815.59 | 119.5916 | 9 | 3981312 /3981312 | 512 /1254 |
| D | 10627.4078 | 10733.2440 | 161121.51 | 124.5562 | 11 | 3981312 /3981312 | 519 /1247 |
| E | 9920.4369 | 10032.0336 | 172603.69 | 107.1004 | 10 | 3985408 /3985408 | 518 /1258 |
| F | 10477.8293 | 10576.5633 | 163421.64 | 115.9359 | 11 | 3981312 /3981312 | 485 /971 |

Internal durations:minimum8936.7596ms; maximum10627.4078ms;
mean9757.3328166667ms; median9668.12775ms; total58543.9969ms.
External CLI total59251.7345ms; helper total721.6614ms. Conservative reserved
calculation allowance690seconds is not actual elapsed time. Failed caller wall
79492.4992ms is not a successful final receipt clock. Internal throughput reflects
only these six selected cases and current environment, not a generation forecast.

All CLI/helper stderr captures are empty. All60 CLI memory samples were retained,
maximum working/peak sample3985408bytes, below268435456. First/last sample times,
observation status, errors, actual start/end/PIDs and capture digests are retained
below for every case. full_lifetime_peak_verified=false: no lifetime peak guarantee,
hard memory/output enforcement, process-tree or parent-death cleanup claim.
F cleanup was not_needed after already observed exit; no cleanup retry occurred.

## 26. Actual accounting, limitations and lifetime consumption

Fresh consumed/launched/calculation-complete/helper-validated attempts:6 each.
Fresh complete enumerated boards10273824; helpers6, mappings6, transformations288,
utilities18. No solver/catalog/complete-source generation or additional experiment.
Lifetime P2.4 consumed attempts7 and complete boards11986128, including historical
attempt1/1712304boards; R1 and Gate B contributed zero genuine work. Mathematical
completion does not retroactively accept either failed operational pilot.

The retained run directory has40 files/189632bytes. Every CLI/helper stream is
within8192bytes, each external CLI <120seconds, each helper <2seconds, wall<720s.
These observations do NOT mean all budgets passed: the18000ms processing gate
failed. Actual final module scalar/update/write/hash and poll counter snapshots
were NOT retained on this failure path and are unavailable after process exit.
Do not invent values, treat missing counters as zero, or certify full resource
accounting from small output sizes. No module was reimported or workload repeated
to manufacture counters. All190k of retained run evidence is copied below;
actual byte inventory is distinct from cumulative attempted-write accounting.

Source-trace reconstruction, NOT a measured counter:52 entry SourceFacts hashes
+6*(2admission binaries+2CLI streams+1postCLI binary+1prehelper binary+
2helper streams+1posthelper binary)+2failure-path F CLI streams=108 entry;
plus2 caller preidentity hashes=110 total. The final36-artifact verification,
final binaries/closure hashes and caller-success hashes did not run. This inferred
trace is below160 but cannot replace the absent actual hash/byte counters or
prove every required resource budget. Preparation's actual208hashes/3879711bytes
remain separately recorded; no supplemental evidence rehashes were executed.

No successful final36-artifact closure manifest was produced. Individual captured
stream identities remain in each snapshot. Current Git checks before evidence
append showed clean source at cd1129c; only this approved report is now modified.
No production/source/fixture/CI/toolchain/environment change, staging, commit,
push, merge, deployment or P2.5 work occurred. The usual external-ignore Git
permission warning remains a recorded sandbox limitation, not a new investigation.

## 27. Fresh post-execution independent review and remaining gates

A fresh reviewer read the approved plan/caller/owner record, source and actual
six-case/failure evidence, independently checked arithmetic and timing, and ran
no hashes, scripts, imports, tests, builds, helpers, equity or solver workloads.
Final scoped findings: **0 Critical /2 Important /1 Minor**.

- Important1:actual cumulative processing failure prevents Gate C acceptance;
  authoritative failure, absent terminal and absent caller-success receipt remain.
- Important2:the failure path does not persist actual live resource counters/
  failed processing sample; complete required resource accounting is uncertified.
- Minor1:failed summary canonical_count0 comes from raw Run.attempts rather than
  enriched Run.records; key lives in helper.report in the raw attempts. The
  successful completion path enriches copied records with key before publication;
  no success-path canonical-count defect is established. Four helper keys remain
  directly inspectable. The failed summary is preserved without correction.

No mathematical outcome discrepancy was found in the retained data. Reviewer
initially considered a broader canonical defect, then corrected that hypothesis
upon reading Complete-P24Attempt; only the failed-summary diagnostic finding
above is retained as the verified conclusion.

Owner review is required for this failed disposition. The smallest proposed next
engineering task would inspect measured processing overhead and durable failure
counter retention, plus correct the failed-summary diagnostic if authorized.
No such implementation, profiling, workload, threshold change or rerun is granted
by this report. Any new genuine execution needs fresh explicit finite authorization;
unused time/boards elsewhere cannot reopen the six consumed slots. External
review and explicit owner acceptance remain required for parent P2.4; P2.5 gated.

## 28. Verbatim retained artifacts for external review

The following UTF-8 text copies preserve actual run artifacts, including complete
CLI/helper stdout, empty stderr, identities, exact utility reports, attempt records,
chronological report and failed summary/override. Nothing is regenerated from
expected results. Empty captures are explicitly labelled0bytes. JSON numbers/text
are retained as originally written, including negative-zero representations inside
raw helper output strings. Existing source/plan digests identify original bytes;
Markdown fences and labels are presentation, not a claim of byte-identical files.
Plan/caller/build/approval/validation records are copied too so review does not
depend exclusively on ignored local files. No executable is embedded.

### run/A.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-A","case":"A","cards":["As","Kh","Qc","Qd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Qc","Qd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":1,"reserved_seconds":115,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/A.helper.stderr.txt (0 bytes)

```text

```

### run/A.helper.stdout.txt (1257 bytes)

```text
{"case":"A","canonical_tuple":[40, 41, 46, 51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0}

```

### run/A.result.json (6827 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-A","case":"A","cards":["As","Kh","Qc","Qd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Qc","Qd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":1,"reserved_seconds":115,"launch_attempted":true,"process_created":true,"pid":35128,"launch_request_utc":"2026-12-11T09:38:19.5387907Z","start_utc":"2026-12-11T09:38:19.5951799Z","end_utc":"2026-12-11T09:38:28.6387880Z","exit_observed_utc":"2026-12-11T09:38:28.6690749Z","exit_code":0,"external_ms":9107.6699,"external_final":true,"external_basis":"exit_observed","calculation_ms":8936.7596,"calculation_validated":true,"sample_count":9,"first_sample_ms":94.4427,"last_sample_ms":8471.0654,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"827f4814d59c4d8ebef30c37c504a505b9064e544ce2016802776c3c3502b88f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":8936.7596}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","A","730541","975909","5854","1712304"],"pid":8508,"exit_code":0,"elapsed_ms":135.86700000000002,"start_utc":"2026-12-11T09:38:29.8051158Z","end_utc":"2026-12-11T09:38:29.9261664Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"9c5defef68bf72f3ea6220712c62ff531ac19cc62cead691d24b99bd65ecbb49","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"A\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"A","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":8936.7596,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}}
```

### run/A.stderr.txt (0 bytes)

```text

```

### run/A.stdout.txt (512 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Kh"],"wins":730541,"losses":975909,"ties":5854,"win_percent":42.664211495155065,"loss_percent":56.99390995991366,"tie_percent":0.3418785449312739,"equity_percent":42.8351507676207},"player2":{"cards":["Qc","Qd"],"wins":975909,"losses":730541,"ties":5854,"win_percent":56.99390995991366,"loss_percent":42.664211495155065,"tie_percent":0.3418785449312739,"equity_percent":57.1648492323793},"total_boards":1712304,"calculation_ms":8936.7596}

```

### run/attempt-set.json (7684 bytes)

```text
{"version":1,"phase":"GateC","checkpoint":"cd1129c21b9b9b445ef636470155cd648878c50b","build_checkpoint":"acb0917b415ebfd9c698d3280dfe3fccda4a5109","build_input_sha256":"b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748","build_binding_sha256":"d49387cb022c16d8311e1b7330ef37e1b7b596366a050d25d34dae722ad9eb9f","branch":"feature/pe6-independent-verification","run_id":"r2-gatec-cd1129c-20261211-01","run_root":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01","owner_authorization":"Arthur-Harutyunyan-GateC-r2-cd1129c-20261211-01","caller_sha256":"7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be","source_manifest":{"entries":[{"path":"Cargo.lock","sha256":"db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891","bytes":2401},{"path":"Cargo.toml","sha256":"2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575","bytes":235},{"path":"examples/pe6_4_p2_4_validate.rs","sha256":"8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa","bytes":13064},{"path":"rust-toolchain.toml","sha256":"db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d","bytes":91},{"path":"scripts/pe6-4-p2-4-controller.psm1","sha256":"00200c612898cbec0d10d8b5ba77136d12ac9b4b1ea3c46308adf23704391189","bytes":46415},{"path":"scripts/pe6-4-p2-4-controller-tests.ps1","sha256":"7542ff027d44cc9ca659011095e7b8da2b9731e4f7029d211d5919dd0bc50bef","bytes":25202},{"path":"scripts/pe6-4-p2-4-pilot.ps1","sha256":"874056e44df361ebf0e5402ca5e165a7cdc624ecd8243839c881599c678384ac","bytes":13441},{"path":"scripts/pe6-4-p2-4-r2-controller-tests.ps1","sha256":"1895f1eae4657e59ba475779dade73dc068b54031a4207555bf9c905be86dc34","bytes":37836},{"path":"scripts/pe6-4-p2-4-r2-pilot.ps1","sha256":"5931e614ecb6601edb9eeb78cd09ab8429273abab715bbf70886317087af6e6e","bytes":25055},{"path":"src/bin/equity-calculator.rs","sha256":"9281e37233431f8805ec7174500ef567771d1a5fed5c990b61392f46c656f84e","bytes":8412},{"path":"src/bin/equity-calculator/tests.rs","sha256":"ce8cfdb56997a423c088e0fa1b4b16b520b82300fd15f16950a58facad9d4054","bytes":8800},{"path":"src/cards.rs","sha256":"31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4","bytes":5525},{"path":"src/cfr/mod.rs","sha256":"dcdde5a7c7c82d443afc01b99a52f4a20630436f060282cfbce59326944694a6","bytes":15333},{"path":"src/chance.rs","sha256":"db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff","bytes":11755},{"path":"src/combos.rs","sha256":"187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91","bytes":6600},{"path":"src/equity.rs","sha256":"56f95f47db67d4755c5ac128e801be94f736f480ef65b84022111f18c35c851c","bytes":28701},{"path":"src/evaluator.rs","sha256":"d5dfe5d5e861ce04c169712f0210c9d1a65f39a0f1c7214f57eec39d9e742c74","bytes":4906},{"path":"src/fixed_policy.rs","sha256":"e34252ff158d3465f0d0c6d2f2c026311e02a6d92c7ce06d46c34af5962a3b2c","bytes":24893},{"path":"src/game.rs","sha256":"86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4","bytes":27726},{"path":"src/game/tests.rs","sha256":"7faa6e1b68c59d2ead03389df6a1bc0105a26d49de75e4753819cd3a250e79c7","bytes":13018},{"path":"src/hu_cfr/arithmetic.rs","sha256":"cd7ac5274e0b21e242f1cb91303c579cf2af17f5675bc57da207b067e3cdfd9d","bytes":1390},{"path":"src/hu_cfr/evaluation.rs","sha256":"167b6a0d63451ce14a5db77f5ef8f04a372b6df7f69a339150979f4e0a57dfea","bytes":9151},{"path":"src/hu_cfr/mod.rs","sha256":"2dcf6ad092eb4e2134ba1e1ff1b879407aa9aae706c3607f2bf88febdfb51836","bytes":6843},{"path":"src/hu_cfr/reference.rs","sha256":"5d94d90b264aa4141a7b3fb8e112df365892b99358980c32f579f6243cfc0e5e","bytes":6655},{"path":"src/hu_cfr/results.rs","sha256":"81b0c0ea4dafe6303b91198eb7b8b75609dd52c68260c60c029e0d8e0319c215","bytes":20812},{"path":"src/hu_cfr/solver.rs","sha256":"f0f307a5514bc38189de4af0eb6c72e515bd7f357f2148ffecb9d890ae64fd5e","bytes":11341},{"path":"src/information.rs","sha256":"70196e72ca567b2ff2d0fa0a7551f4bc717e33ea029a2e146fc2c71dbc8f0510","bytes":8562},{"path":"src/kuhn/arithmetic.rs","sha256":"4685321b81ba80ea3e0639fe53c15718ad6591cebde1b7a510d740ae0831d561","bytes":1229},{"path":"src/kuhn/direct.rs","sha256":"a8e816672cc07a6aaa318aca558414e9e737724fa203b92eba91f61997a3e556","bytes":2219},{"path":"src/kuhn/mod.rs","sha256":"8c80a3341f9e8443ea2798fab55e8ca9fa606e10a1382b7b84c57cea3cebd3fc","bytes":8271},{"path":"src/kuhn/solver.rs","sha256":"09a4bb7a88961fb301d140bb894db0285a112f25af577d286c0ee1383f49ae4d","bytes":8936},{"path":"src/kuhn/traversal.rs","sha256":"051cf6d41fefd7ec6232e6b978548779ba7bde5a9c190ff08277248bd71d728a","bytes":4416},{"path":"src/lib.rs","sha256":"ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4","bytes":494},{"path":"src/matchup_outcomes.rs","sha256":"0824b20f5e3432c1f335a78fc7ea346cbb393f7fda1e2f3ebd1be35e329b950a","bytes":6556},{"path":"src/matchup_source.rs","sha256":"81fbc89bf2962ce19496607096f2d10455dd67a4b4e2dbeb0547be465e4383fb","bytes":35290},{"path":"src/matchup_symmetry.rs","sha256":"e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4","bytes":24049},{"path":"src/ranges.rs","sha256":"3f082cbdca652bd9ab873eab02973a95db9a876ed49ad27bba04772f599b4b06","bytes":32365},{"path":"src/utility.rs","sha256":"d00be23104e97208f2024037139a7d393fbb3a9946427fdd2c6e9bd542df1455","bytes":9628},{"path":"src/utility/tests.rs","sha256":"1679c74e817264d606b4c7ea77da820f78d471d7865bba3ac05bfeb9231a86d9","bytes":11492},{"path":"src/verification/best_response.rs","sha256":"f7c5115e52ed22ab38ed7a4ca2e0460fa80ec61e2acf85bc5a21fd67c9f90176","bytes":31311},{"path":"src/verification/mod.rs","sha256":"6976c42a218d78df30c911c536363946b6c1cc9e1a5c6cbe59994ac576befc34","bytes":145},{"path":"src/verification/policy_value.rs","sha256":"9adf1b0a72e2a03ff7d4118cb09860ea5e0f4ca8a7bfad53ba4070aa3be8f86b","bytes":17958},{"path":"src/verification/quality.rs","sha256":"ff0738af1b953d7f77873f9bae51d517e0d559faacff2db017642dc68c78cb9f","bytes":20827},{"path":"tests/fixtures/pe6-4-p2-4/retained-a.json","sha256":"a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01","bytes":512},{"path":"tests/fixtures/pe6-4-p2-4/retained-helper-a.json","sha256":"6bea61b4f0f856eb9852e9a72bfe2ed788e0956569d7caeef20f90e0e7615544","bytes":2518}]},"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","helper_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","limits":{"attempts":6,"boards":1712304,"new_boards":10273824,"deadline_seconds":115,"reservation_seconds":690,"invocation_seconds":120,"wall_seconds":720,"memory_bytes":268435456,"stream_bytes":8192,"evidence_bytes":1048576,"helper_seconds":2,"helper_calls":6,"applications":288,"utilities":18,"hashes":160,"hash_bytes":268435456,"scalar_calls":2048,"state_updates":24000,"polls":720,"write_bytes":4194304,"processing_ms":18000},"cases":[{"orientation":"Exchanged","key":1672075,"id":"A","cards":["As","Kh","Qc","Qd"]},{"orientation":"Exchanged","key":1672075,"id":"B","cards":["Ac","Kd","Qh","Qs"]},{"orientation":"Preserved","key":1672075,"id":"C","cards":["Qc","Qd","As","Kh"]},{"orientation":"Exchanged","key":1722473,"id":"D","cards":["As","Ah","Kc","Kd"]},{"orientation":"Exchanged","key":1604442,"id":"E","cards":["As","Ks","Qh","Jh"]},{"orientation":"Preserved","key":1727759,"id":"F","cards":["As","Kh","Ah","Ks"]}]}
```

### run/B.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-B","case":"B","cards":["Ac","Kd","Qh","Qs"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Ac","Kd","Qh","Qs"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":2,"reserved_seconds":230,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/B.helper.stderr.txt (0 bytes)

```text

```

### run/B.helper.stdout.txt (1257 bytes)

```text
{"case":"B","canonical_tuple":[40, 41, 46, 51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0}

```

### run/B.result.json (6828 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-B","case":"B","cards":["Ac","Kd","Qh","Qs"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Ac","Kd","Qh","Qs"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":2,"reserved_seconds":230,"launch_attempted":true,"process_created":true,"pid":35408,"launch_request_utc":"2026-12-11T09:38:32.0279607Z","start_utc":"2026-12-11T09:38:32.0404515Z","end_utc":"2026-12-11T09:38:41.5435824Z","exit_observed_utc":"2026-12-11T09:38:41.5509469Z","exit_code":0,"external_ms":9522.5866,"external_final":true,"external_basis":"exit_observed","calculation_ms":9415.8186,"calculation_validated":true,"sample_count":10,"first_sample_ms":30.1534,"last_sample_ms":9345.216,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"7250acdb998970176efcb61ae3f205d6136c3d10095fbb7857e42da4e3c09663","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Ac\",\"Kd\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qh\",\"Qs\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":9415.8186}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","B","730541","975909","5854","1712304"],"pid":18160,"exit_code":0,"elapsed_ms":118.61030000000001,"start_utc":"2026-12-11T09:38:42.2623088Z","end_utc":"2026-12-11T09:38:42.3647181Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"1d3ae355c6dbb96070edb5db5864722f7c0c245fa165ea2050c915d811a5cb08","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"B\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"B","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9415.8186,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}}
```

### run/B.stderr.txt (0 bytes)

```text

```

### run/B.stdout.txt (512 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["Ac","Kd"],"wins":730541,"losses":975909,"ties":5854,"win_percent":42.664211495155065,"loss_percent":56.99390995991366,"tie_percent":0.3418785449312739,"equity_percent":42.8351507676207},"player2":{"cards":["Qh","Qs"],"wins":975909,"losses":730541,"ties":5854,"win_percent":56.99390995991366,"loss_percent":42.664211495155065,"tie_percent":0.3418785449312739,"equity_percent":57.1648492323793},"total_boards":1712304,"calculation_ms":9415.8186}

```

### run/C.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-C","case":"C","cards":["Qc","Qd","As","Kh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Qc","Qd","As","Kh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":3,"reserved_seconds":345,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/C.helper.stderr.txt (0 bytes)

```text

```

### run/C.helper.stdout.txt (1254 bytes)

```text
{"case":"C","canonical_tuple":[40, 41, 46, 51],"key":1672075,"orientation":"Preserved","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":975909,"losses":730541,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1957672,"bb_equity_numerator":1466936,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":122684000,"bb_numerator":-122684000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":107019,"sb_chips":71.64849232379296,"bb_chips":-71.64849232379296,"sb_bb":0.7164849232379297,"bb_bb":-0.7164849232379297},{"stack":1000,"sb_numerator":245368000,"bb_numerator":-245368000,"denominator":1712304,"reduced_sb_numerator":15335500,"reduced_denominator":107019,"sb_chips":143.29698464758593,"bb_chips":-143.29698464758593,"sb_bb":1.4329698464758593,"bb_bb":-1.4329698464758593},{"stack":1500,"sb_numerator":368052000,"bb_numerator":-368052000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":35673,"sb_chips":214.94547697137892,"bb_chips":-214.94547697137892,"sb_bb":2.149454769713789,"bb_bb":-2.149454769713789}],"applications":48,"visits":0,"address_checks":0}

```

### run/C.result.json (6809 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-C","case":"C","cards":["Qc","Qd","As","Kh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Qc","Qd","As","Kh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":3,"reserved_seconds":345,"launch_attempted":true,"process_created":true,"pid":15244,"launch_request_utc":"2026-12-11T09:38:43.7488598Z","start_utc":"2026-12-11T09:38:43.7624851Z","end_utc":"2026-12-11T09:38:53.0256486Z","exit_observed_utc":"2026-12-11T09:38:53.0287654Z","exit_code":0,"external_ms":9279.6371,"external_final":true,"external_basis":"exit_observed","calculation_ms":9165.7447,"calculation_validated":true,"sample_count":9,"first_sample_ms":26.738,"last_sample_ms":8325.3982,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"efae0a631110104313825b91b590710b3388aa19e3f04b7d8827a0cfbe932f1f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"player2\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"total_boards\":1712304,\"calculation_ms\":9165.7447}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","C","975909","730541","5854","1712304"],"pid":596,"exit_code":0,"elapsed_ms":119.5916,"start_utc":"2026-12-11T09:38:53.8360316Z","end_utc":"2026-12-11T09:38:53.9410951Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stderr.txt","stdout_bytes":1254,"stderr_bytes":0,"stdout_sha256":"e141e1c79c7a87d94461d81e80283f34b521d0bef751fc5b2c770e6553e0b4ff","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"C\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Preserved\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":975909,\"losses\":730541,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1957672,\"bb_equity_numerator\":1466936,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":122684000,\"bb_numerator\":-122684000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":107019,\"sb_chips\":71.64849232379296,\"bb_chips\":-71.64849232379296,\"sb_bb\":0.7164849232379297,\"bb_bb\":-0.7164849232379297},{\"stack\":1000,\"sb_numerator\":245368000,\"bb_numerator\":-245368000,\"denominator\":1712304,\"reduced_sb_numerator\":15335500,\"reduced_denominator\":107019,\"sb_chips\":143.29698464758593,\"bb_chips\":-143.29698464758593,\"sb_bb\":1.4329698464758593,\"bb_bb\":-1.4329698464758593},{\"stack\":1500,\"sb_numerator\":368052000,\"bb_numerator\":-368052000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":35673,\"sb_chips\":214.94547697137892,\"bb_chips\":-214.94547697137892,\"sb_bb\":2.149454769713789,\"bb_bb\":-2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"C","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Preserved","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":975909,"losses":730541,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1957672,"bb_equity_numerator":1466936,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":122684000,"bb_numerator":-122684000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":107019,"sb_chips":71.64849232379296,"bb_chips":-71.64849232379296,"sb_bb":0.7164849232379297,"bb_bb":-0.7164849232379297},{"stack":1000,"sb_numerator":245368000,"bb_numerator":-245368000,"denominator":1712304,"reduced_sb_numerator":15335500,"reduced_denominator":107019,"sb_chips":143.29698464758593,"bb_chips":-143.29698464758593,"sb_bb":1.4329698464758593,"bb_bb":-1.4329698464758593},{"stack":1500,"sb_numerator":368052000,"bb_numerator":-368052000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":35673,"sb_chips":214.94547697137892,"bb_chips":-214.94547697137892,"sb_bb":2.149454769713789,"bb_bb":-2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9165.7447,"losses":730541,"total":1712304,"wins":975909,"ties":5854,"percentage_fields_validated":8}}
```

### run/C.stderr.txt (0 bytes)

```text

```

### run/C.stdout.txt (512 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["Qc","Qd"],"wins":975909,"losses":730541,"ties":5854,"win_percent":56.99390995991366,"loss_percent":42.664211495155065,"tie_percent":0.3418785449312739,"equity_percent":57.1648492323793},"player2":{"cards":["As","Kh"],"wins":730541,"losses":975909,"ties":5854,"win_percent":42.664211495155065,"loss_percent":56.99390995991366,"tie_percent":0.3418785449312739,"equity_percent":42.8351507676207},"total_boards":1712304,"calculation_ms":9165.7447}

```

### run/D.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-D","case":"D","cards":["As","Ah","Kc","Kd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ah","Kc","Kd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":4,"reserved_seconds":460,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/D.helper.stderr.txt (0 bytes)

```text

```

### run/D.helper.stdout.txt (1247 bytes)

```text
{"case":"D","canonical_tuple":[44, 45, 50, 51],"key":1722473,"orientation":"Exchanged","orbit":12,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1388072,"losses":317694,"ties":6538,"total":1712304,"canonical_wins":317694,"canonical_losses":1388072,"canonical_ties":6538,"sb_equity_numerator":2782682,"bb_equity_numerator":641926,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":535189000,"bb_numerator":-535189000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":4554,"sb_chips":312.55489679402723,"bb_chips":-312.55489679402723,"sb_bb":3.125548967940272,"bb_bb":-3.125548967940272},{"stack":1000,"sb_numerator":1070378000,"bb_numerator":-1070378000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":2277,"sb_chips":625.1097935880545,"bb_chips":-625.1097935880545,"sb_bb":6.251097935880544,"bb_bb":-6.251097935880544},{"stack":1500,"sb_numerator":1605567000,"bb_numerator":-1605567000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":1518,"sb_chips":937.6646903820816,"bb_chips":-937.6646903820816,"sb_bb":9.376646903820816,"bb_bb":-9.376646903820816}],"applications":48,"visits":0,"address_checks":0}

```

### run/D.result.json (6822 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-D","case":"D","cards":["As","Ah","Kc","Kd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ah","Kc","Kd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":4,"reserved_seconds":460,"launch_attempted":true,"process_created":true,"pid":14576,"launch_request_utc":"2026-12-11T09:38:55.2483980Z","start_utc":"2026-12-11T09:38:55.2693851Z","end_utc":"2026-12-11T09:39:05.9849552Z","exit_observed_utc":"2026-12-11T09:39:05.9903722Z","exit_code":0,"external_ms":10733.244,"external_final":true,"external_basis":"exit_observed","calculation_ms":10627.4078,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.230500000000003,"last_sample_ms":10333.1687,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stderr.txt","stdout_bytes":519,"stderr_bytes":0,"stdout_sha256":"d02c0a6a77e5283965c1ae8ab0a18e5e07f73292d5248799d92186fb4805b83b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ah\"],\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"win_percent\":81.06457731804633,\"loss_percent\":18.553597959240882,\"tie_percent\":0.38182472271278933,\"equity_percent\":81.25548967940273},\"player2\":{\"cards\":[\"Kc\",\"Kd\"],\"wins\":317694,\"losses\":1388072,\"ties\":6538,\"win_percent\":18.553597959240882,\"loss_percent\":81.06457731804633,\"tie_percent\":0.38182472271278933,\"equity_percent\":18.74451032059728},\"total_boards\":1712304,\"calculation_ms\":10627.4078}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","D","1388072","317694","6538","1712304"],"pid":25028,"exit_code":0,"elapsed_ms":124.5562,"start_utc":"2026-12-11T09:39:06.7932233Z","end_utc":"2026-12-11T09:39:06.9045135Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stderr.txt","stdout_bytes":1247,"stderr_bytes":0,"stdout_sha256":"58f127eb1686e4dd9a2f7b258bc01f65195bbd22aeb5f0402271762c54b2b871","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"D\",\"canonical_tuple\":[44, 45, 50, 51],\"key\":1722473,\"orientation\":\"Exchanged\",\"orbit\":12,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"total\":1712304,\"canonical_wins\":317694,\"canonical_losses\":1388072,\"canonical_ties\":6538,\"sb_equity_numerator\":2782682,\"bb_equity_numerator\":641926,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":535189000,\"bb_numerator\":-535189000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":4554,\"sb_chips\":312.55489679402723,\"bb_chips\":-312.55489679402723,\"sb_bb\":3.125548967940272,\"bb_bb\":-3.125548967940272},{\"stack\":1000,\"sb_numerator\":1070378000,\"bb_numerator\":-1070378000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":2277,\"sb_chips\":625.1097935880545,\"bb_chips\":-625.1097935880545,\"sb_bb\":6.251097935880544,\"bb_bb\":-6.251097935880544},{\"stack\":1500,\"sb_numerator\":1605567000,\"bb_numerator\":-1605567000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":1518,\"sb_chips\":937.6646903820816,\"bb_chips\":-937.6646903820816,\"sb_bb\":9.376646903820816,\"bb_bb\":-9.376646903820816}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"D","canonical_tuple":[44,45,50,51],"key":1722473,"orientation":"Exchanged","orbit":12,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1388072,"losses":317694,"ties":6538,"total":1712304,"canonical_wins":317694,"canonical_losses":1388072,"canonical_ties":6538,"sb_equity_numerator":2782682,"bb_equity_numerator":641926,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":535189000,"bb_numerator":-535189000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":4554,"sb_chips":312.55489679402723,"bb_chips":-312.55489679402723,"sb_bb":3.125548967940272,"bb_bb":-3.125548967940272},{"stack":1000,"sb_numerator":1070378000,"bb_numerator":-1070378000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":2277,"sb_chips":625.1097935880545,"bb_chips":-625.1097935880545,"sb_bb":6.251097935880544,"bb_bb":-6.251097935880544},{"stack":1500,"sb_numerator":1605567000,"bb_numerator":-1605567000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":1518,"sb_chips":937.6646903820816,"bb_chips":-937.6646903820816,"sb_bb":9.376646903820816,"bb_bb":-9.376646903820816}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10627.4078,"losses":317694,"total":1712304,"wins":1388072,"ties":6538,"percentage_fields_validated":8}}
```

### run/D.stderr.txt (0 bytes)

```text

```

### run/D.stdout.txt (519 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Ah"],"wins":1388072,"losses":317694,"ties":6538,"win_percent":81.06457731804633,"loss_percent":18.553597959240882,"tie_percent":0.38182472271278933,"equity_percent":81.25548967940273},"player2":{"cards":["Kc","Kd"],"wins":317694,"losses":1388072,"ties":6538,"win_percent":18.553597959240882,"loss_percent":81.06457731804633,"tie_percent":0.38182472271278933,"equity_percent":18.74451032059728},"total_boards":1712304,"calculation_ms":10627.4078}

```

### run/E.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-E","case":"E","cards":["As","Ks","Qh","Jh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ks","Qh","Jh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":5,"reserved_seconds":575,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/E.helper.stderr.txt (0 bytes)

```text

```

### run/E.helper.stdout.txt (1258 bytes)

```text
{"case":"E","canonical_tuple":[36, 40, 45, 49],"key":1604442,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1069685,"losses":634101,"ties":8518,"total":1712304,"canonical_wins":634101,"canonical_losses":1069685,"canonical_ties":8518,"sb_equity_numerator":2147888,"bb_equity_numerator":1276720,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":217792000,"bb_numerator":-217792000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":107019,"sb_chips":127.19236771040656,"bb_chips":-127.19236771040656,"sb_bb":1.2719236771040656,"bb_bb":-1.2719236771040656},{"stack":1000,"sb_numerator":435584000,"bb_numerator":-435584000,"denominator":1712304,"reduced_sb_numerator":27224000,"reduced_denominator":107019,"sb_chips":254.38473542081312,"bb_chips":-254.38473542081312,"sb_bb":2.5438473542081312,"bb_bb":-2.5438473542081312},{"stack":1500,"sb_numerator":653376000,"bb_numerator":-653376000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":35673,"sb_chips":381.5771031312197,"bb_chips":-381.5771031312197,"sb_bb":3.815771031312197,"bb_bb":-3.815771031312197}],"applications":48,"visits":0,"address_checks":0}

```

### run/E.result.json (6848 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-E","case":"E","cards":["As","Ks","Qh","Jh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ks","Qh","Jh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":5,"reserved_seconds":575,"launch_attempted":true,"process_created":true,"pid":23580,"launch_request_utc":"2026-12-11T09:39:08.2385521Z","start_utc":"2026-12-11T09:39:08.2529426Z","end_utc":"2026-12-11T09:39:18.2676559Z","exit_observed_utc":"2026-12-11T09:39:18.2727216Z","exit_code":0,"external_ms":10032.0336,"external_final":true,"external_basis":"exit_observed","calculation_ms":9920.4369,"calculation_validated":true,"sample_count":10,"first_sample_ms":28.5558,"last_sample_ms":9310.301300000001,"last_working_bytes":3985408,"maximum_working_bytes":3985408,"last_peak_bytes":3985408,"maximum_peak_bytes":3985408,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stderr.txt","stdout_bytes":518,"stderr_bytes":0,"stdout_sha256":"d52a03e991e81b766787f49fe7ae20a1fee482baef01a16577655b3b8b3e0c93","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ks\"],\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"win_percent\":62.47050757342154,\"loss_percent\":37.032034031340224,\"tie_percent\":0.4974583952382287,\"equity_percent\":62.719236771040656},\"player2\":{\"cards\":[\"Qh\",\"Jh\"],\"wins\":634101,\"losses\":1069685,\"ties\":8518,\"win_percent\":37.032034031340224,\"loss_percent\":62.47050757342154,\"tie_percent\":0.4974583952382287,\"equity_percent\":37.280763228959344},\"total_boards\":1712304,\"calculation_ms\":9920.4369}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","E","1069685","634101","8518","1712304"],"pid":18340,"exit_code":0,"elapsed_ms":107.10040000000001,"start_utc":"2026-12-11T09:39:19.0137582Z","end_utc":"2026-12-11T09:39:19.1056881Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stderr.txt","stdout_bytes":1258,"stderr_bytes":0,"stdout_sha256":"eda10f78cb27c41324740628e8bd09f5244aafa22d5267979c3ae13fdf98da74","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"E\",\"canonical_tuple\":[36, 40, 45, 49],\"key\":1604442,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"total\":1712304,\"canonical_wins\":634101,\"canonical_losses\":1069685,\"canonical_ties\":8518,\"sb_equity_numerator\":2147888,\"bb_equity_numerator\":1276720,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":217792000,\"bb_numerator\":-217792000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":107019,\"sb_chips\":127.19236771040656,\"bb_chips\":-127.19236771040656,\"sb_bb\":1.2719236771040656,\"bb_bb\":-1.2719236771040656},{\"stack\":1000,\"sb_numerator\":435584000,\"bb_numerator\":-435584000,\"denominator\":1712304,\"reduced_sb_numerator\":27224000,\"reduced_denominator\":107019,\"sb_chips\":254.38473542081312,\"bb_chips\":-254.38473542081312,\"sb_bb\":2.5438473542081312,\"bb_bb\":-2.5438473542081312},{\"stack\":1500,\"sb_numerator\":653376000,\"bb_numerator\":-653376000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":35673,\"sb_chips\":381.5771031312197,\"bb_chips\":-381.5771031312197,\"sb_bb\":3.815771031312197,\"bb_bb\":-3.815771031312197}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"E","canonical_tuple":[36,40,45,49],"key":1604442,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1069685,"losses":634101,"ties":8518,"total":1712304,"canonical_wins":634101,"canonical_losses":1069685,"canonical_ties":8518,"sb_equity_numerator":2147888,"bb_equity_numerator":1276720,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":217792000,"bb_numerator":-217792000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":107019,"sb_chips":127.19236771040656,"bb_chips":-127.19236771040656,"sb_bb":1.2719236771040656,"bb_bb":-1.2719236771040656},{"stack":1000,"sb_numerator":435584000,"bb_numerator":-435584000,"denominator":1712304,"reduced_sb_numerator":27224000,"reduced_denominator":107019,"sb_chips":254.38473542081312,"bb_chips":-254.38473542081312,"sb_bb":2.5438473542081312,"bb_bb":-2.5438473542081312},{"stack":1500,"sb_numerator":653376000,"bb_numerator":-653376000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":35673,"sb_chips":381.5771031312197,"bb_chips":-381.5771031312197,"sb_bb":3.815771031312197,"bb_bb":-3.815771031312197}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9920.4369,"losses":634101,"total":1712304,"wins":1069685,"ties":8518,"percentage_fields_validated":8}}
```

### run/E.stderr.txt (0 bytes)

```text

```

### run/E.stdout.txt (518 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Ks"],"wins":1069685,"losses":634101,"ties":8518,"win_percent":62.47050757342154,"loss_percent":37.032034031340224,"tie_percent":0.4974583952382287,"equity_percent":62.719236771040656},"player2":{"cards":["Qh","Jh"],"wins":634101,"losses":1069685,"ties":8518,"win_percent":37.032034031340224,"loss_percent":62.47050757342154,"tie_percent":0.4974583952382287,"equity_percent":37.280763228959344},"total_boards":1712304,"calculation_ms":9920.4369}

```

### run/F.consumed.json (2620 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":6,"reserved_seconds":690,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
```

### run/F.helper.stderr.txt (0 bytes)

```text

```

### run/F.helper.stdout.txt (971 bytes)

```text
{"case":"F","canonical_tuple":[44, 49, 45, 48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":-0,"sb_bb":0,"bb_bb":-0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":-0,"sb_bb":0,"bb_bb":-0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":-0,"sb_bb":0,"bb_bb":-0}],"applications":48,"visits":0,"address_checks":0}

```

### run/F.result.json (6237 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}
```

### run/F.stderr.txt (0 bytes)

```text

```

### run/F.stdout.txt (485 bytes)

```text
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Kh"],"wins":12666,"losses":12666,"ties":1686972,"win_percent":0.7397050990945533,"loss_percent":0.7397050990945533,"tie_percent":98.5205898018109,"equity_percent":50},"player2":{"cards":["Ah","Ks"],"wins":12666,"losses":12666,"ties":1686972,"win_percent":0.7397050990945533,"loss_percent":0.7397050990945533,"tie_percent":98.5205898018109,"equity_percent":50},"total_boards":1712304,"calculation_ms":10477.8293}

```

### run/failure-override.json (6268 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"FAILED_STOPPED","failed":true,"failure_category":"AttemptFailure","failure_message":"CumulativeProcessingTimeBudget","failure_stage":"validated","secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_needed","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":false,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}
```

### run/report.txt (68694 bytes)

```text
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-A","case":"A","cards":["As","Kh","Qc","Qd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Qc","Qd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":1,"reserved_seconds":115,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-A","case":"A","cards":["As","Kh","Qc","Qd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Qc","Qd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":1,"reserved_seconds":115,"launch_attempted":true,"process_created":true,"pid":35128,"launch_request_utc":"2026-12-11T09:38:19.5387907Z","start_utc":"2026-12-11T09:38:19.5951799Z","end_utc":"2026-12-11T09:38:28.6387880Z","exit_observed_utc":"2026-12-11T09:38:28.6690749Z","exit_code":0,"external_ms":9107.6699,"external_final":true,"external_basis":"exit_observed","calculation_ms":8936.7596,"calculation_validated":true,"sample_count":9,"first_sample_ms":94.4427,"last_sample_ms":8471.0654,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"827f4814d59c4d8ebef30c37c504a505b9064e544ce2016802776c3c3502b88f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":8936.7596}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","A","730541","975909","5854","1712304"],"pid":8508,"exit_code":0,"elapsed_ms":135.86700000000002,"start_utc":"2026-12-11T09:38:29.8051158Z","end_utc":"2026-12-11T09:38:29.9261664Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"9c5defef68bf72f3ea6220712c62ff531ac19cc62cead691d24b99bd65ecbb49","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"A\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"A","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":8936.7596,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-B","case":"B","cards":["Ac","Kd","Qh","Qs"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Ac","Kd","Qh","Qs"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":2,"reserved_seconds":230,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-B","case":"B","cards":["Ac","Kd","Qh","Qs"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Ac","Kd","Qh","Qs"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":2,"reserved_seconds":230,"launch_attempted":true,"process_created":true,"pid":35408,"launch_request_utc":"2026-12-11T09:38:32.0279607Z","start_utc":"2026-12-11T09:38:32.0404515Z","end_utc":"2026-12-11T09:38:41.5435824Z","exit_observed_utc":"2026-12-11T09:38:41.5509469Z","exit_code":0,"external_ms":9522.5866,"external_final":true,"external_basis":"exit_observed","calculation_ms":9415.8186,"calculation_validated":true,"sample_count":10,"first_sample_ms":30.1534,"last_sample_ms":9345.216,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"7250acdb998970176efcb61ae3f205d6136c3d10095fbb7857e42da4e3c09663","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Ac\",\"Kd\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qh\",\"Qs\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":9415.8186}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","B","730541","975909","5854","1712304"],"pid":18160,"exit_code":0,"elapsed_ms":118.61030000000001,"start_utc":"2026-12-11T09:38:42.2623088Z","end_utc":"2026-12-11T09:38:42.3647181Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"1d3ae355c6dbb96070edb5db5864722f7c0c245fa165ea2050c915d811a5cb08","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"B\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"B","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9415.8186,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-C","case":"C","cards":["Qc","Qd","As","Kh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Qc","Qd","As","Kh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":3,"reserved_seconds":345,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-C","case":"C","cards":["Qc","Qd","As","Kh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Qc","Qd","As","Kh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":3,"reserved_seconds":345,"launch_attempted":true,"process_created":true,"pid":15244,"launch_request_utc":"2026-12-11T09:38:43.7488598Z","start_utc":"2026-12-11T09:38:43.7624851Z","end_utc":"2026-12-11T09:38:53.0256486Z","exit_observed_utc":"2026-12-11T09:38:53.0287654Z","exit_code":0,"external_ms":9279.6371,"external_final":true,"external_basis":"exit_observed","calculation_ms":9165.7447,"calculation_validated":true,"sample_count":9,"first_sample_ms":26.738,"last_sample_ms":8325.3982,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"efae0a631110104313825b91b590710b3388aa19e3f04b7d8827a0cfbe932f1f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"player2\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"total_boards\":1712304,\"calculation_ms\":9165.7447}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","C","975909","730541","5854","1712304"],"pid":596,"exit_code":0,"elapsed_ms":119.5916,"start_utc":"2026-12-11T09:38:53.8360316Z","end_utc":"2026-12-11T09:38:53.9410951Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stderr.txt","stdout_bytes":1254,"stderr_bytes":0,"stdout_sha256":"e141e1c79c7a87d94461d81e80283f34b521d0bef751fc5b2c770e6553e0b4ff","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"C\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Preserved\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":975909,\"losses\":730541,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1957672,\"bb_equity_numerator\":1466936,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":122684000,\"bb_numerator\":-122684000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":107019,\"sb_chips\":71.64849232379296,\"bb_chips\":-71.64849232379296,\"sb_bb\":0.7164849232379297,\"bb_bb\":-0.7164849232379297},{\"stack\":1000,\"sb_numerator\":245368000,\"bb_numerator\":-245368000,\"denominator\":1712304,\"reduced_sb_numerator\":15335500,\"reduced_denominator\":107019,\"sb_chips\":143.29698464758593,\"bb_chips\":-143.29698464758593,\"sb_bb\":1.4329698464758593,\"bb_bb\":-1.4329698464758593},{\"stack\":1500,\"sb_numerator\":368052000,\"bb_numerator\":-368052000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":35673,\"sb_chips\":214.94547697137892,\"bb_chips\":-214.94547697137892,\"sb_bb\":2.149454769713789,\"bb_bb\":-2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"C","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Preserved","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":975909,"losses":730541,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1957672,"bb_equity_numerator":1466936,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":122684000,"bb_numerator":-122684000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":107019,"sb_chips":71.64849232379296,"bb_chips":-71.64849232379296,"sb_bb":0.7164849232379297,"bb_bb":-0.7164849232379297},{"stack":1000,"sb_numerator":245368000,"bb_numerator":-245368000,"denominator":1712304,"reduced_sb_numerator":15335500,"reduced_denominator":107019,"sb_chips":143.29698464758593,"bb_chips":-143.29698464758593,"sb_bb":1.4329698464758593,"bb_bb":-1.4329698464758593},{"stack":1500,"sb_numerator":368052000,"bb_numerator":-368052000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":35673,"sb_chips":214.94547697137892,"bb_chips":-214.94547697137892,"sb_bb":2.149454769713789,"bb_bb":-2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9165.7447,"losses":730541,"total":1712304,"wins":975909,"ties":5854,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-D","case":"D","cards":["As","Ah","Kc","Kd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ah","Kc","Kd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":4,"reserved_seconds":460,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-D","case":"D","cards":["As","Ah","Kc","Kd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ah","Kc","Kd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":4,"reserved_seconds":460,"launch_attempted":true,"process_created":true,"pid":14576,"launch_request_utc":"2026-12-11T09:38:55.2483980Z","start_utc":"2026-12-11T09:38:55.2693851Z","end_utc":"2026-12-11T09:39:05.9849552Z","exit_observed_utc":"2026-12-11T09:39:05.9903722Z","exit_code":0,"external_ms":10733.244,"external_final":true,"external_basis":"exit_observed","calculation_ms":10627.4078,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.230500000000003,"last_sample_ms":10333.1687,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stderr.txt","stdout_bytes":519,"stderr_bytes":0,"stdout_sha256":"d02c0a6a77e5283965c1ae8ab0a18e5e07f73292d5248799d92186fb4805b83b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ah\"],\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"win_percent\":81.06457731804633,\"loss_percent\":18.553597959240882,\"tie_percent\":0.38182472271278933,\"equity_percent\":81.25548967940273},\"player2\":{\"cards\":[\"Kc\",\"Kd\"],\"wins\":317694,\"losses\":1388072,\"ties\":6538,\"win_percent\":18.553597959240882,\"loss_percent\":81.06457731804633,\"tie_percent\":0.38182472271278933,\"equity_percent\":18.74451032059728},\"total_boards\":1712304,\"calculation_ms\":10627.4078}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","D","1388072","317694","6538","1712304"],"pid":25028,"exit_code":0,"elapsed_ms":124.5562,"start_utc":"2026-12-11T09:39:06.7932233Z","end_utc":"2026-12-11T09:39:06.9045135Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stderr.txt","stdout_bytes":1247,"stderr_bytes":0,"stdout_sha256":"58f127eb1686e4dd9a2f7b258bc01f65195bbd22aeb5f0402271762c54b2b871","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"D\",\"canonical_tuple\":[44, 45, 50, 51],\"key\":1722473,\"orientation\":\"Exchanged\",\"orbit\":12,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"total\":1712304,\"canonical_wins\":317694,\"canonical_losses\":1388072,\"canonical_ties\":6538,\"sb_equity_numerator\":2782682,\"bb_equity_numerator\":641926,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":535189000,\"bb_numerator\":-535189000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":4554,\"sb_chips\":312.55489679402723,\"bb_chips\":-312.55489679402723,\"sb_bb\":3.125548967940272,\"bb_bb\":-3.125548967940272},{\"stack\":1000,\"sb_numerator\":1070378000,\"bb_numerator\":-1070378000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":2277,\"sb_chips\":625.1097935880545,\"bb_chips\":-625.1097935880545,\"sb_bb\":6.251097935880544,\"bb_bb\":-6.251097935880544},{\"stack\":1500,\"sb_numerator\":1605567000,\"bb_numerator\":-1605567000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":1518,\"sb_chips\":937.6646903820816,\"bb_chips\":-937.6646903820816,\"sb_bb\":9.376646903820816,\"bb_bb\":-9.376646903820816}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"D","canonical_tuple":[44,45,50,51],"key":1722473,"orientation":"Exchanged","orbit":12,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1388072,"losses":317694,"ties":6538,"total":1712304,"canonical_wins":317694,"canonical_losses":1388072,"canonical_ties":6538,"sb_equity_numerator":2782682,"bb_equity_numerator":641926,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":535189000,"bb_numerator":-535189000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":4554,"sb_chips":312.55489679402723,"bb_chips":-312.55489679402723,"sb_bb":3.125548967940272,"bb_bb":-3.125548967940272},{"stack":1000,"sb_numerator":1070378000,"bb_numerator":-1070378000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":2277,"sb_chips":625.1097935880545,"bb_chips":-625.1097935880545,"sb_bb":6.251097935880544,"bb_bb":-6.251097935880544},{"stack":1500,"sb_numerator":1605567000,"bb_numerator":-1605567000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":1518,"sb_chips":937.6646903820816,"bb_chips":-937.6646903820816,"sb_bb":9.376646903820816,"bb_bb":-9.376646903820816}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10627.4078,"losses":317694,"total":1712304,"wins":1388072,"ties":6538,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-E","case":"E","cards":["As","Ks","Qh","Jh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ks","Qh","Jh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":5,"reserved_seconds":575,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-E","case":"E","cards":["As","Ks","Qh","Jh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ks","Qh","Jh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":5,"reserved_seconds":575,"launch_attempted":true,"process_created":true,"pid":23580,"launch_request_utc":"2026-12-11T09:39:08.2385521Z","start_utc":"2026-12-11T09:39:08.2529426Z","end_utc":"2026-12-11T09:39:18.2676559Z","exit_observed_utc":"2026-12-11T09:39:18.2727216Z","exit_code":0,"external_ms":10032.0336,"external_final":true,"external_basis":"exit_observed","calculation_ms":9920.4369,"calculation_validated":true,"sample_count":10,"first_sample_ms":28.5558,"last_sample_ms":9310.301300000001,"last_working_bytes":3985408,"maximum_working_bytes":3985408,"last_peak_bytes":3985408,"maximum_peak_bytes":3985408,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stderr.txt","stdout_bytes":518,"stderr_bytes":0,"stdout_sha256":"d52a03e991e81b766787f49fe7ae20a1fee482baef01a16577655b3b8b3e0c93","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ks\"],\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"win_percent\":62.47050757342154,\"loss_percent\":37.032034031340224,\"tie_percent\":0.4974583952382287,\"equity_percent\":62.719236771040656},\"player2\":{\"cards\":[\"Qh\",\"Jh\"],\"wins\":634101,\"losses\":1069685,\"ties\":8518,\"win_percent\":37.032034031340224,\"loss_percent\":62.47050757342154,\"tie_percent\":0.4974583952382287,\"equity_percent\":37.280763228959344},\"total_boards\":1712304,\"calculation_ms\":9920.4369}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","E","1069685","634101","8518","1712304"],"pid":18340,"exit_code":0,"elapsed_ms":107.10040000000001,"start_utc":"2026-12-11T09:39:19.0137582Z","end_utc":"2026-12-11T09:39:19.1056881Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stderr.txt","stdout_bytes":1258,"stderr_bytes":0,"stdout_sha256":"eda10f78cb27c41324740628e8bd09f5244aafa22d5267979c3ae13fdf98da74","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"E\",\"canonical_tuple\":[36, 40, 45, 49],\"key\":1604442,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"total\":1712304,\"canonical_wins\":634101,\"canonical_losses\":1069685,\"canonical_ties\":8518,\"sb_equity_numerator\":2147888,\"bb_equity_numerator\":1276720,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":217792000,\"bb_numerator\":-217792000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":107019,\"sb_chips\":127.19236771040656,\"bb_chips\":-127.19236771040656,\"sb_bb\":1.2719236771040656,\"bb_bb\":-1.2719236771040656},{\"stack\":1000,\"sb_numerator\":435584000,\"bb_numerator\":-435584000,\"denominator\":1712304,\"reduced_sb_numerator\":27224000,\"reduced_denominator\":107019,\"sb_chips\":254.38473542081312,\"bb_chips\":-254.38473542081312,\"sb_bb\":2.5438473542081312,\"bb_bb\":-2.5438473542081312},{\"stack\":1500,\"sb_numerator\":653376000,\"bb_numerator\":-653376000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":35673,\"sb_chips\":381.5771031312197,\"bb_chips\":-381.5771031312197,\"sb_bb\":3.815771031312197,\"bb_bb\":-3.815771031312197}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"E","canonical_tuple":[36,40,45,49],"key":1604442,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1069685,"losses":634101,"ties":8518,"total":1712304,"canonical_wins":634101,"canonical_losses":1069685,"canonical_ties":8518,"sb_equity_numerator":2147888,"bb_equity_numerator":1276720,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":217792000,"bb_numerator":-217792000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":107019,"sb_chips":127.19236771040656,"bb_chips":-127.19236771040656,"sb_bb":1.2719236771040656,"bb_bb":-1.2719236771040656},{"stack":1000,"sb_numerator":435584000,"bb_numerator":-435584000,"denominator":1712304,"reduced_sb_numerator":27224000,"reduced_denominator":107019,"sb_chips":254.38473542081312,"bb_chips":-254.38473542081312,"sb_bb":2.5438473542081312,"bb_bb":-2.5438473542081312},{"stack":1500,"sb_numerator":653376000,"bb_numerator":-653376000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":35673,"sb_chips":381.5771031312197,"bb_chips":-381.5771031312197,"sb_bb":3.815771031312197,"bb_bb":-3.815771031312197}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9920.4369,"losses":634101,"total":1712304,"wins":1069685,"ties":8518,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":false,"consumed":6,"reserved_seconds":690,"launch_attempted":false,"process_created":false,"pid":null,"launch_request_utc":null,"start_utc":null,"end_utc":null,"exit_observed_utc":null,"exit_code":null,"external_ms":null,"external_final":false,"external_basis":"unavailable","calculation_ms":null,"calculation_validated":false,"sample_count":0,"first_sample_ms":null,"last_sample_ms":null,"last_working_bytes":null,"maximum_working_bytes":null,"last_peak_bytes":null,"maximum_peak_bytes":null,"sampling_status":"not_started","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"stdout_retention":"unavailable","stderr_retention":"unavailable","validation_stage":"consumed_before_launch","helper_status":"unavailable","status":"PENDING","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":null,"validated_boards":null,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":false,"process_created":false,"executable":null,"sha256":null,"arguments":[],"pid":null,"exit_code":null,"elapsed_ms":null,"start_utc":null,"end_utc":null,"stdout_path":null,"stderr_path":null,"stdout_bytes":null,"stderr_bytes":null,"stdout_sha256":null,"stderr_sha256":null,"stdout_text":null,"stderr_text":null,"report":null,"validated":false,"applications":null,"utilities":null,"reserved_applications":0,"reserved_utilities":0,"error":null,"cleanup":null}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":false,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"FAILED_STOPPED","failed":true,"failure_category":"AttemptFailure","failure_message":"CumulativeProcessingTimeBudget","failure_stage":"validated","secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_needed","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":false,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}
{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"FAILED_STOPPED","failed":true,"failure_category":"AttemptFailure","failure_message":"CumulativeProcessingTimeBudget","failure_stage":"validated","secondary_errors":[{"message":"CumulativeProcessingTimeBudget","category":"RunFailure"}],"errors_truncated":false,"cleanup":{"status":"not_needed","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}

```

### run/summary.failed.json (40593 bytes)

```text
{"canonical_count":0,"reserved_seconds":690,"version":2,"profile":"R2","completed":6,"attempts":[{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-A","case":"A","cards":["As","Kh","Qc","Qd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Qc","Qd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":1,"reserved_seconds":115,"launch_attempted":true,"process_created":true,"pid":35128,"launch_request_utc":"2026-12-11T09:38:19.5387907Z","start_utc":"2026-12-11T09:38:19.5951799Z","end_utc":"2026-12-11T09:38:28.6387880Z","exit_observed_utc":"2026-12-11T09:38:28.6690749Z","exit_code":0,"external_ms":9107.6699,"external_final":true,"external_basis":"exit_observed","calculation_ms":8936.7596,"calculation_validated":true,"sample_count":9,"first_sample_ms":94.4427,"last_sample_ms":8471.0654,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"827f4814d59c4d8ebef30c37c504a505b9064e544ce2016802776c3c3502b88f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":8936.7596}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","A","730541","975909","5854","1712304"],"pid":8508,"exit_code":0,"elapsed_ms":135.86700000000002,"start_utc":"2026-12-11T09:38:29.8051158Z","end_utc":"2026-12-11T09:38:29.9261664Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\A.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"9c5defef68bf72f3ea6220712c62ff531ac19cc62cead691d24b99bd65ecbb49","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"A\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"A","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":8936.7596,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}},{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-B","case":"B","cards":["Ac","Kd","Qh","Qs"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Ac","Kd","Qh","Qs"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":2,"reserved_seconds":230,"launch_attempted":true,"process_created":true,"pid":35408,"launch_request_utc":"2026-12-11T09:38:32.0279607Z","start_utc":"2026-12-11T09:38:32.0404515Z","end_utc":"2026-12-11T09:38:41.5435824Z","exit_observed_utc":"2026-12-11T09:38:41.5509469Z","exit_code":0,"external_ms":9522.5866,"external_final":true,"external_basis":"exit_observed","calculation_ms":9415.8186,"calculation_validated":true,"sample_count":10,"first_sample_ms":30.1534,"last_sample_ms":9345.216,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"7250acdb998970176efcb61ae3f205d6136c3d10095fbb7857e42da4e3c09663","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Ac\",\"Kd\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qh\",\"Qs\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":9415.8186}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","B","730541","975909","5854","1712304"],"pid":18160,"exit_code":0,"elapsed_ms":118.61030000000001,"start_utc":"2026-12-11T09:38:42.2623088Z","end_utc":"2026-12-11T09:38:42.3647181Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\B.helper.stderr.txt","stdout_bytes":1257,"stderr_bytes":0,"stdout_sha256":"1d3ae355c6dbb96070edb5db5864722f7c0c245fa165ea2050c915d811a5cb08","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"B\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":730541,\"losses\":975909,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1466936,\"bb_equity_numerator\":1957672,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":-122684000,\"bb_numerator\":122684000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":107019,\"sb_chips\":-71.64849232379296,\"bb_chips\":71.64849232379296,\"sb_bb\":-0.7164849232379297,\"bb_bb\":0.7164849232379297},{\"stack\":1000,\"sb_numerator\":-245368000,\"bb_numerator\":245368000,\"denominator\":1712304,\"reduced_sb_numerator\":-15335500,\"reduced_denominator\":107019,\"sb_chips\":-143.29698464758593,\"bb_chips\":143.29698464758593,\"sb_bb\":-1.4329698464758593,\"bb_bb\":1.4329698464758593},{\"stack\":1500,\"sb_numerator\":-368052000,\"bb_numerator\":368052000,\"denominator\":1712304,\"reduced_sb_numerator\":-7667750,\"reduced_denominator\":35673,\"sb_chips\":-214.94547697137892,\"bb_chips\":214.94547697137892,\"sb_bb\":-2.149454769713789,\"bb_bb\":2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"B","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":730541,"losses":975909,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1466936,"bb_equity_numerator":1957672,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":-122684000,"bb_numerator":122684000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":107019,"sb_chips":-71.64849232379296,"bb_chips":71.64849232379296,"sb_bb":-0.7164849232379297,"bb_bb":0.7164849232379297},{"stack":1000,"sb_numerator":-245368000,"bb_numerator":245368000,"denominator":1712304,"reduced_sb_numerator":-15335500,"reduced_denominator":107019,"sb_chips":-143.29698464758593,"bb_chips":143.29698464758593,"sb_bb":-1.4329698464758593,"bb_bb":1.4329698464758593},{"stack":1500,"sb_numerator":-368052000,"bb_numerator":368052000,"denominator":1712304,"reduced_sb_numerator":-7667750,"reduced_denominator":35673,"sb_chips":-214.94547697137892,"bb_chips":214.94547697137892,"sb_bb":-2.149454769713789,"bb_bb":2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9415.8186,"losses":975909,"total":1712304,"wins":730541,"ties":5854,"percentage_fields_validated":8}},{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-C","case":"C","cards":["Qc","Qd","As","Kh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","Qc","Qd","As","Kh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":3,"reserved_seconds":345,"launch_attempted":true,"process_created":true,"pid":15244,"launch_request_utc":"2026-12-11T09:38:43.7488598Z","start_utc":"2026-12-11T09:38:43.7624851Z","end_utc":"2026-12-11T09:38:53.0256486Z","exit_observed_utc":"2026-12-11T09:38:53.0287654Z","exit_code":0,"external_ms":9279.6371,"external_final":true,"external_basis":"exit_observed","calculation_ms":9165.7447,"calculation_validated":true,"sample_count":9,"first_sample_ms":26.738,"last_sample_ms":8325.3982,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.stderr.txt","stdout_bytes":512,"stderr_bytes":0,"stdout_sha256":"efae0a631110104313825b91b590710b3388aa19e3f04b7d8827a0cfbe932f1f","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"player2\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"total_boards\":1712304,\"calculation_ms\":9165.7447}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","C","975909","730541","5854","1712304"],"pid":596,"exit_code":0,"elapsed_ms":119.5916,"start_utc":"2026-12-11T09:38:53.8360316Z","end_utc":"2026-12-11T09:38:53.9410951Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\C.helper.stderr.txt","stdout_bytes":1254,"stderr_bytes":0,"stdout_sha256":"e141e1c79c7a87d94461d81e80283f34b521d0bef751fc5b2c770e6553e0b4ff","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"C\",\"canonical_tuple\":[40, 41, 46, 51],\"key\":1672075,\"orientation\":\"Preserved\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":975909,\"losses\":730541,\"ties\":5854,\"total\":1712304,\"canonical_wins\":975909,\"canonical_losses\":730541,\"canonical_ties\":5854,\"sb_equity_numerator\":1957672,\"bb_equity_numerator\":1466936,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":122684000,\"bb_numerator\":-122684000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":107019,\"sb_chips\":71.64849232379296,\"bb_chips\":-71.64849232379296,\"sb_bb\":0.7164849232379297,\"bb_bb\":-0.7164849232379297},{\"stack\":1000,\"sb_numerator\":245368000,\"bb_numerator\":-245368000,\"denominator\":1712304,\"reduced_sb_numerator\":15335500,\"reduced_denominator\":107019,\"sb_chips\":143.29698464758593,\"bb_chips\":-143.29698464758593,\"sb_bb\":1.4329698464758593,\"bb_bb\":-1.4329698464758593},{\"stack\":1500,\"sb_numerator\":368052000,\"bb_numerator\":-368052000,\"denominator\":1712304,\"reduced_sb_numerator\":7667750,\"reduced_denominator\":35673,\"sb_chips\":214.94547697137892,\"bb_chips\":-214.94547697137892,\"sb_bb\":2.149454769713789,\"bb_bb\":-2.149454769713789}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"C","canonical_tuple":[40,41,46,51],"key":1672075,"orientation":"Preserved","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":975909,"losses":730541,"ties":5854,"total":1712304,"canonical_wins":975909,"canonical_losses":730541,"canonical_ties":5854,"sb_equity_numerator":1957672,"bb_equity_numerator":1466936,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":122684000,"bb_numerator":-122684000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":107019,"sb_chips":71.64849232379296,"bb_chips":-71.64849232379296,"sb_bb":0.7164849232379297,"bb_bb":-0.7164849232379297},{"stack":1000,"sb_numerator":245368000,"bb_numerator":-245368000,"denominator":1712304,"reduced_sb_numerator":15335500,"reduced_denominator":107019,"sb_chips":143.29698464758593,"bb_chips":-143.29698464758593,"sb_bb":1.4329698464758593,"bb_bb":-1.4329698464758593},{"stack":1500,"sb_numerator":368052000,"bb_numerator":-368052000,"denominator":1712304,"reduced_sb_numerator":7667750,"reduced_denominator":35673,"sb_chips":214.94547697137892,"bb_chips":-214.94547697137892,"sb_bb":2.149454769713789,"bb_bb":-2.149454769713789}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9165.7447,"losses":730541,"total":1712304,"wins":975909,"ties":5854,"percentage_fields_validated":8}},{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-D","case":"D","cards":["As","Ah","Kc","Kd"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ah","Kc","Kd"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":4,"reserved_seconds":460,"launch_attempted":true,"process_created":true,"pid":14576,"launch_request_utc":"2026-12-11T09:38:55.2483980Z","start_utc":"2026-12-11T09:38:55.2693851Z","end_utc":"2026-12-11T09:39:05.9849552Z","exit_observed_utc":"2026-12-11T09:39:05.9903722Z","exit_code":0,"external_ms":10733.244,"external_final":true,"external_basis":"exit_observed","calculation_ms":10627.4078,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.230500000000003,"last_sample_ms":10333.1687,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.stderr.txt","stdout_bytes":519,"stderr_bytes":0,"stdout_sha256":"d02c0a6a77e5283965c1ae8ab0a18e5e07f73292d5248799d92186fb4805b83b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ah\"],\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"win_percent\":81.06457731804633,\"loss_percent\":18.553597959240882,\"tie_percent\":0.38182472271278933,\"equity_percent\":81.25548967940273},\"player2\":{\"cards\":[\"Kc\",\"Kd\"],\"wins\":317694,\"losses\":1388072,\"ties\":6538,\"win_percent\":18.553597959240882,\"loss_percent\":81.06457731804633,\"tie_percent\":0.38182472271278933,\"equity_percent\":18.74451032059728},\"total_boards\":1712304,\"calculation_ms\":10627.4078}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","D","1388072","317694","6538","1712304"],"pid":25028,"exit_code":0,"elapsed_ms":124.5562,"start_utc":"2026-12-11T09:39:06.7932233Z","end_utc":"2026-12-11T09:39:06.9045135Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\D.helper.stderr.txt","stdout_bytes":1247,"stderr_bytes":0,"stdout_sha256":"58f127eb1686e4dd9a2f7b258bc01f65195bbd22aeb5f0402271762c54b2b871","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"D\",\"canonical_tuple\":[44, 45, 50, 51],\"key\":1722473,\"orientation\":\"Exchanged\",\"orbit\":12,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1388072,\"losses\":317694,\"ties\":6538,\"total\":1712304,\"canonical_wins\":317694,\"canonical_losses\":1388072,\"canonical_ties\":6538,\"sb_equity_numerator\":2782682,\"bb_equity_numerator\":641926,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":535189000,\"bb_numerator\":-535189000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":4554,\"sb_chips\":312.55489679402723,\"bb_chips\":-312.55489679402723,\"sb_bb\":3.125548967940272,\"bb_bb\":-3.125548967940272},{\"stack\":1000,\"sb_numerator\":1070378000,\"bb_numerator\":-1070378000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":2277,\"sb_chips\":625.1097935880545,\"bb_chips\":-625.1097935880545,\"sb_bb\":6.251097935880544,\"bb_bb\":-6.251097935880544},{\"stack\":1500,\"sb_numerator\":1605567000,\"bb_numerator\":-1605567000,\"denominator\":1712304,\"reduced_sb_numerator\":1423375,\"reduced_denominator\":1518,\"sb_chips\":937.6646903820816,\"bb_chips\":-937.6646903820816,\"sb_bb\":9.376646903820816,\"bb_bb\":-9.376646903820816}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"D","canonical_tuple":[44,45,50,51],"key":1722473,"orientation":"Exchanged","orbit":12,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1388072,"losses":317694,"ties":6538,"total":1712304,"canonical_wins":317694,"canonical_losses":1388072,"canonical_ties":6538,"sb_equity_numerator":2782682,"bb_equity_numerator":641926,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":535189000,"bb_numerator":-535189000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":4554,"sb_chips":312.55489679402723,"bb_chips":-312.55489679402723,"sb_bb":3.125548967940272,"bb_bb":-3.125548967940272},{"stack":1000,"sb_numerator":1070378000,"bb_numerator":-1070378000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":2277,"sb_chips":625.1097935880545,"bb_chips":-625.1097935880545,"sb_bb":6.251097935880544,"bb_bb":-6.251097935880544},{"stack":1500,"sb_numerator":1605567000,"bb_numerator":-1605567000,"denominator":1712304,"reduced_sb_numerator":1423375,"reduced_denominator":1518,"sb_chips":937.6646903820816,"bb_chips":-937.6646903820816,"sb_bb":9.376646903820816,"bb_bb":-9.376646903820816}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10627.4078,"losses":317694,"total":1712304,"wins":1388072,"ties":6538,"percentage_fields_validated":8}},{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-E","case":"E","cards":["As","Ks","Qh","Jh"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Ks","Qh","Jh"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":5,"reserved_seconds":575,"launch_attempted":true,"process_created":true,"pid":23580,"launch_request_utc":"2026-12-11T09:39:08.2385521Z","start_utc":"2026-12-11T09:39:08.2529426Z","end_utc":"2026-12-11T09:39:18.2676559Z","exit_observed_utc":"2026-12-11T09:39:18.2727216Z","exit_code":0,"external_ms":10032.0336,"external_final":true,"external_basis":"exit_observed","calculation_ms":9920.4369,"calculation_validated":true,"sample_count":10,"first_sample_ms":28.5558,"last_sample_ms":9310.301300000001,"last_working_bytes":3985408,"maximum_working_bytes":3985408,"last_peak_bytes":3985408,"maximum_peak_bytes":3985408,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.stderr.txt","stdout_bytes":518,"stderr_bytes":0,"stdout_sha256":"d52a03e991e81b766787f49fe7ae20a1fee482baef01a16577655b3b8b3e0c93","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Ks\"],\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"win_percent\":62.47050757342154,\"loss_percent\":37.032034031340224,\"tie_percent\":0.4974583952382287,\"equity_percent\":62.719236771040656},\"player2\":{\"cards\":[\"Qh\",\"Jh\"],\"wins\":634101,\"losses\":1069685,\"ties\":8518,\"win_percent\":37.032034031340224,\"loss_percent\":62.47050757342154,\"tie_percent\":0.4974583952382287,\"equity_percent\":37.280763228959344},\"total_boards\":1712304,\"calculation_ms\":9920.4369}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"VALIDATED_PENDING_CLOSURE","failed":false,"failure_category":null,"failure_message":null,"failure_stage":null,"secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_attempted","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","E","1069685","634101","8518","1712304"],"pid":18340,"exit_code":0,"elapsed_ms":107.10040000000001,"start_utc":"2026-12-11T09:39:19.0137582Z","end_utc":"2026-12-11T09:39:19.1056881Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\E.helper.stderr.txt","stdout_bytes":1258,"stderr_bytes":0,"stdout_sha256":"eda10f78cb27c41324740628e8bd09f5244aafa22d5267979c3ae13fdf98da74","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"E\",\"canonical_tuple\":[36, 40, 45, 49],\"key\":1604442,\"orientation\":\"Exchanged\",\"orbit\":24,\"self_reversing\":false,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":1069685,\"losses\":634101,\"ties\":8518,\"total\":1712304,\"canonical_wins\":634101,\"canonical_losses\":1069685,\"canonical_ties\":8518,\"sb_equity_numerator\":2147888,\"bb_equity_numerator\":1276720,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":217792000,\"bb_numerator\":-217792000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":107019,\"sb_chips\":127.19236771040656,\"bb_chips\":-127.19236771040656,\"sb_bb\":1.2719236771040656,\"bb_bb\":-1.2719236771040656},{\"stack\":1000,\"sb_numerator\":435584000,\"bb_numerator\":-435584000,\"denominator\":1712304,\"reduced_sb_numerator\":27224000,\"reduced_denominator\":107019,\"sb_chips\":254.38473542081312,\"bb_chips\":-254.38473542081312,\"sb_bb\":2.5438473542081312,\"bb_bb\":-2.5438473542081312},{\"stack\":1500,\"sb_numerator\":653376000,\"bb_numerator\":-653376000,\"denominator\":1712304,\"reduced_sb_numerator\":13612000,\"reduced_denominator\":35673,\"sb_chips\":381.5771031312197,\"bb_chips\":-381.5771031312197,\"sb_bb\":3.815771031312197,\"bb_bb\":-3.815771031312197}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"E","canonical_tuple":[36,40,45,49],"key":1604442,"orientation":"Exchanged","orbit":24,"self_reversing":false,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":1069685,"losses":634101,"ties":8518,"total":1712304,"canonical_wins":634101,"canonical_losses":1069685,"canonical_ties":8518,"sb_equity_numerator":2147888,"bb_equity_numerator":1276720,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":217792000,"bb_numerator":-217792000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":107019,"sb_chips":127.19236771040656,"bb_chips":-127.19236771040656,"sb_bb":1.2719236771040656,"bb_bb":-1.2719236771040656},{"stack":1000,"sb_numerator":435584000,"bb_numerator":-435584000,"denominator":1712304,"reduced_sb_numerator":27224000,"reduced_denominator":107019,"sb_chips":254.38473542081312,"bb_chips":-254.38473542081312,"sb_bb":2.5438473542081312,"bb_bb":-2.5438473542081312},{"stack":1500,"sb_numerator":653376000,"bb_numerator":-653376000,"denominator":1712304,"reduced_sb_numerator":13612000,"reduced_denominator":35673,"sb_chips":381.5771031312197,"bb_chips":-381.5771031312197,"sb_bb":3.815771031312197,"bb_bb":-3.815771031312197}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":9920.4369,"losses":634101,"total":1712304,"wins":1069685,"ties":8518,"percentage_fields_validated":8}},{"run_id":"r2-gatec-cd1129c-20261211-01","attempt_id":"r2-gatec-cd1129c-20261211-01-F","case":"F","cards":["As","Kh","Ah","Ks"],"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe","arguments":["--json","As","Kh","Ah","Ks"],"source_manifest_sha256":"b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b","cli_sha256":"2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e","helper_sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","current_slot_consumed":true,"consumed_record_persisted":true,"consumed":6,"reserved_seconds":690,"launch_attempted":true,"process_created":true,"pid":6448,"launch_request_utc":"2026-12-11T09:39:20.5938139Z","start_utc":"2026-12-11T09:39:20.6070548Z","end_utc":"2026-12-11T09:39:31.1656595Z","exit_observed_utc":"2026-12-11T09:39:31.1696300Z","exit_code":0,"external_ms":10576.5633,"external_final":true,"external_basis":"exit_observed","calculation_ms":10477.8293,"calculation_validated":true,"sample_count":11,"first_sample_ms":27.878500000000003,"last_sample_ms":10345.361700000001,"last_working_bytes":3981312,"maximum_working_bytes":3981312,"last_peak_bytes":3981312,"maximum_peak_bytes":3981312,"sampling_status":"sampled","observation_errors":[],"full_lifetime_peak_verified":false,"stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.stderr.txt","stdout_bytes":485,"stderr_bytes":0,"stdout_sha256":"565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"player2\":{\"cards\":[\"Ah\",\"Ks\"],\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"win_percent\":0.7397050990945533,\"loss_percent\":0.7397050990945533,\"tie_percent\":98.5205898018109,\"equity_percent\":50},\"total_boards\":1712304,\"calculation_ms\":10477.8293}\n","stderr_text":"","stdout_retention":"file_and_memory_utf8","stderr_retention":"file_and_memory_utf8","validation_stage":"validated","helper_status":"passed","status":"FAILED_STOPPED","failed":true,"failure_category":"AttemptFailure","failure_message":"CumulativeProcessingTimeBudget","failure_stage":"validated","secondary_errors":[],"errors_truncated":false,"cleanup":{"status":"not_needed","error":null,"exit_confirmed":null},"slot_board_charge":1712304,"reported_boards":1712304,"validated_boards":1712304,"completion_recorded":true,"persistence":{"file_readback":true,"attempted":true,"report_readback":true,"errors":[]},"profile":"R2","helper":{"attempted":true,"process_created":true,"executable":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe","sha256":"8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f","arguments":["--case","F","12666","12666","1686972","1712304"],"pid":10408,"exit_code":0,"elapsed_ms":115.9359,"start_utc":"2026-12-11T09:39:31.9503349Z","end_utc":"2026-12-11T09:39:32.0487743Z","stdout_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stdout.txt","stderr_path":"C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-r2\\runs\\r2-gatec-cd1129c-20261211-01\\F.helper.stderr.txt","stdout_bytes":971,"stderr_bytes":0,"stdout_sha256":"88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b","stderr_sha256":"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855","stdout_text":"{\"case\":\"F\",\"canonical_tuple\":[44, 49, 45, 48],\"key\":1727759,\"orientation\":\"Preserved\",\"orbit\":12,\"self_reversing\":true,\"classification\":\"supplied_counts_arithmetic_only\",\"valid\":true,\"wins\":12666,\"losses\":12666,\"ties\":1686972,\"total\":1712304,\"canonical_wins\":12666,\"canonical_losses\":12666,\"canonical_ties\":1686972,\"sb_equity_numerator\":1712304,\"bb_equity_numerator\":1712304,\"equity_denominator\":3424608,\"utilities\":[{\"stack\":500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1000,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0},{\"stack\":1500,\"sb_numerator\":0,\"bb_numerator\":0,\"denominator\":1712304,\"reduced_sb_numerator\":0,\"reduced_denominator\":1,\"sb_chips\":0,\"bb_chips\":-0,\"sb_bb\":0,\"bb_bb\":-0}],\"applications\":48,\"visits\":0,\"address_checks\":0}\n","stderr_text":"","report":{"case":"F","canonical_tuple":[44,49,45,48],"key":1727759,"orientation":"Preserved","orbit":12,"self_reversing":true,"classification":"supplied_counts_arithmetic_only","valid":true,"wins":12666,"losses":12666,"ties":1686972,"total":1712304,"canonical_wins":12666,"canonical_losses":12666,"canonical_ties":1686972,"sb_equity_numerator":1712304,"bb_equity_numerator":1712304,"equity_denominator":3424608,"utilities":[{"stack":500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1000,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0},{"stack":1500,"sb_numerator":0,"bb_numerator":0,"denominator":1712304,"reduced_sb_numerator":0,"reduced_denominator":1,"sb_chips":0,"bb_chips":0,"sb_bb":0,"bb_bb":0}],"applications":48,"visits":0,"address_checks":0},"validated":true,"applications":48,"utilities":3,"reserved_applications":48,"reserved_utilities":3,"error":null,"cleanup":null},"result":{"calculation_ms":10477.8293,"losses":12666,"total":1712304,"wins":12666,"ties":1686972,"percentage_fields_validated":8}}],"evidence_manifest":null,"run_id":"r2-gatec-cd1129c-20261211-01","status":"FAILED_STOPPED","consumed":6}
```

### plan/caller-command.txt (9090 bytes)

```text
param(
    [Parameter(Mandatory=$true)][string]$ApprovedPlanSha256,
    [Parameter(Mandatory=$true)][string]$ApprovedCallerSha256
)
# Owner approval of these concrete digests is required before invoking this text.
# Plan digest is an external argument, avoiding circular caller/plan digests.
$ErrorActionPreference='Stop'
$repo='C:\Arthur\Repos\Poker\the-study-poker-engine'
$checkpoint='cd1129c21b9b9b445ef636470155cd648878c50b'
$runId='r2-gatec-cd1129c-20261211-01'
$ownerId='Arthur-Harutyunyan-GateC-r2-cd1129c-20261211-01'
$planDir=Join-Path $repo ('target/pe6-4-p2-4-r2/plans/'+$runId)
$planPath=Join-Path $planDir 'plan.json'
$callerPath=Join-Path $planDir 'caller-command.txt'
$root=[IO.Path]::GetFullPath((Join-Path $repo ('target/pe6-4-p2-4-r2/runs/'+$runId)))
$script:callerHashes=0L;$script:callerHashBytes=0L;$returned=$false;$result=$null
$script:observedWorkMs=0.0
$clock=[Diagnostics.Stopwatch]::StartNew()
function CallerDigest([string]$Path) {
    $script:callerHashes++;$script:callerHashBytes+=(Get-Item -LiteralPath $Path).Length
    if($script:callerHashes -gt 8 -or $script:callerHashBytes -gt 1048576){throw 'CallerHashReservation'}
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}
function CheckBudgets {
    $hash=Get-P24R2HashUsage;$usage=Get-P24Usage
    if($hash.operations+$script:callerHashes -gt 160 -or $hash.bytes+$script:callerHashBytes -gt 268435456){throw 'CombinedCallerHashBudget'}
    Assert-P24R2Budget $usage 'Pilot'
    if($clock.Elapsed.TotalMilliseconds -ge 720000){throw 'FinalCallerWallBudget'}
    if($null -ne $result){
        $processing=$clock.Elapsed.TotalMilliseconds-$script:observedWorkMs
        if($processing -lt 0 -or $processing -gt 18000 -or $result.polls -gt 720){throw 'CallerProcessingOrPollBudget'}
    }
}
function Inventory {
    $files=@(Get-ChildItem -LiteralPath $root -File -Recurse)
    if($files.Count -gt 64){throw 'FinalEvidenceFileCount'}
    $sum=0L
    foreach($file in $files){
        if(($file.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or $file.DirectoryName -cne $root){throw 'FinalEvidenceNamespace'}
        $sum+=$file.Length
    }
    if($sum -gt 1048576){throw 'FinalEvidenceByteBudget'}
    return @{files=$files.Count;bytes=$sum}
}
try {
    if($ApprovedPlanSha256 -cnotmatch '^[a-f0-9]{64}$' -or $ApprovedCallerSha256 -cnotmatch '^[a-f0-9]{64}$'){throw 'ExplicitApprovedDigestsRequired'}
    if((CallerDigest $callerPath) -cne $ApprovedCallerSha256 -or (CallerDigest $planPath) -cne $ApprovedPlanSha256){throw 'ApprovedArtifactIdentity'}
    if((Get-Location).Path -cne $repo -or (Test-Path -LiteralPath $root) -or (Test-Path -LiteralPath ($root+'.claim.json'))){throw 'ExistingRunOrWrongWorkingDirectory'}
    # Exactly one entry invocation; no launch, retry or recovery path elsewhere.
    $result=& (Join-Path $repo 'scripts/pe6-4-p2-4-r2-pilot.ps1') -Mode Execute -PlanPath $planPath -PlanSha256 $ApprovedPlanSha256 -ExpectedCheckpoint $checkpoint -OwnerAuthorizationId $ownerId -PilotClock $clock
    $returned=$true
    if($null -eq $result -or $result -is [array] -or $result.status -cne 'SUCCESS_PENDING_CALLER' -or $result.root -cne $root -or $result.consumed -ne 6 -or $result.completed -ne 6){throw 'EntryReturnUncertified'}
    $result.Add('caller_return_ms',$clock.Elapsed.TotalMilliseconds)
    $terminalPath=Join-Path $root 'terminal.json'
    $summaryPath=Join-Path $root 'summary.pending.json'
    $terminalDigest=CallerDigest $terminalPath;$summaryDigest=CallerDigest $summaryPath
    if($terminalDigest -cne $result.terminal_sha256){throw 'ReturnedTerminalIdentity'}
    $terminal=Get-Content -Raw -LiteralPath $terminalPath|ConvertFrom-Json
    $summary=Get-Content -Raw -LiteralPath $summaryPath|ConvertFrom-Json
    foreach($attempt in $summary.attempts){$script:observedWorkMs+=[double]$attempt.external_ms+[double]$attempt.helper.elapsed_ms}
    if($terminal.consumed -ne 6 -or $terminal.completed -ne 6 -or $terminal.canonical_count -ne 4 -or $terminal.requires_caller_receipt -ne $true){throw 'TerminalSixFourCounts'}
    # The entry verified all36 artifact digests immediately before closure.
    # Here require complete unique inventory and unchanged lengths at caller read-back.
    if($summary.evidence_manifest.Count -ne 36){throw 'FinalEvidenceManifestCoverage'}
    $names=@{}
    foreach($item in $summary.evidence_manifest){
        if($item.path -notmatch '^[A-Za-z0-9.-]+$' -or $names.ContainsKey($item.path) -or $item.sha256 -cnotmatch '^[a-f0-9]{64}$'){throw 'FinalEvidenceManifestIdentity'}
        $names[$item.path]=$true
        if((Get-Item -LiteralPath (Join-Path $root $item.path)).Length -ne $item.bytes){throw 'FinalEvidenceArtifactLength'}
    }
    CheckBudgets
    $before=Inventory
    $receipt=[ordered]@{status='SUCCESS';run_id=$runId;script_returned=$returned;script_status=$result.status;terminal_sha256=$terminalDigest;summary_sha256=$summaryDigest;plan_sha256=$ApprovedPlanSha256;caller_sha256=$ApprovedCallerSha256;checkpoint=$checkpoint;owner_authorization=$ownerId;consumed=6;completed=6;canonical_count=4;elapsed_before_receipt_ms=$clock.Elapsed.TotalMilliseconds;elapsed_basis='before receipt write/read; final observation follows';hash_operations_before_receipt=(Get-P24R2HashUsage).operations+$callerHashes;hash_bytes_before_receipt=(Get-P24R2HashUsage).bytes+$callerHashBytes}
    $identity=@{summary_sha256=$summaryDigest;terminal_sha256=$terminalDigest;run_id=$runId}
    Assert-P24R2Terminal $summary $terminal $receipt $clock.Elapsed.TotalMilliseconds (Test-Path -LiteralPath (Join-Path $root 'failure-override.json')) $identity
    Write-P24FreshText $root 'caller-completion.json' ($receipt|ConvertTo-Json -Depth 6 -Compress)
    $receiptPath=Join-Path $root 'caller-completion.json'
    $readback=Get-Content -Raw -LiteralPath $receiptPath|ConvertFrom-Json
    $receiptDigest=CallerDigest $receiptPath
    Assert-P24R2Terminal $summary $terminal $readback $clock.Elapsed.TotalMilliseconds (Test-Path -LiteralPath (Join-Path $root 'failure-override.json')) $identity
    CheckBudgets
    $inventory=Inventory
    $observation=[ordered]@{status='SUCCESS';run_id=$runId;script_returned=$returned;caller_receipt_sha256=$receiptDigest;terminal_sha256=$terminalDigest;summary_sha256=$summaryDigest;elapsed_after_receipt_readback_ms=$clock.Elapsed.TotalMilliseconds;evidence_before_observation=$inventory;hash_usage=@{operations=(Get-P24R2HashUsage).operations+$callerHashes;bytes=(Get-P24R2HashUsage).bytes+$callerHashBytes};usage=(Get-P24Usage);polls=$result.polls;processing_ms=$clock.Elapsed.TotalMilliseconds-$observedWorkMs}
    Write-P24FreshText $root 'caller-observation.json' ($observation|ConvertTo-Json -Depth 8 -Compress)
    $null=Get-Content -Raw -LiteralPath (Join-Path $root 'caller-observation.json')|ConvertFrom-Json
    $transcript='R2 caller returned SUCCESS_PENDING_CALLER; six attempts validated; four canonical representatives; caller receipt read back. Final post-transcript observation follows in command output.'+[Environment]::NewLine+($observation|ConvertTo-Json -Depth 8 -Compress)
    if([Text.Encoding]::UTF8.GetByteCount($transcript) -gt 4096){throw 'CallerTranscriptReservation'}
    Write-P24FreshText $root 'caller-transcript.txt' $transcript
    $null=[IO.File]::ReadAllText((Join-Path $root 'caller-transcript.txt'))
    $transcriptDigest=CallerDigest (Join-Path $root 'caller-transcript.txt')
    CheckBudgets
    $inventory=Inventory
    if(Test-Path -LiteralPath (Join-Path $root 'failure-override.json')){throw 'AuthoritativeFailureOverride'}
    # Actual post-write/read observation; cannot anticipate its own future printing.
    $finalMs=$clock.Elapsed.TotalMilliseconds;$finalProcessing=$finalMs-$observedWorkMs
    if($finalMs -ge 720000 -or $finalProcessing -lt 0 -or $finalProcessing -gt 18000){throw 'FinalSampledCallerTimeBudget'}
    $final=[ordered]@{status='SUCCESS';run_id=$runId;script_returned=$returned;elapsed_final_ms=$finalMs;evidence=$inventory;caller_receipt_sha256=$receiptDigest;caller_transcript_sha256=$transcriptDigest;hash_usage=@{operations=(Get-P24R2HashUsage).operations+$callerHashes;bytes=(Get-P24R2HashUsage).bytes+$callerHashBytes};usage=(Get-P24Usage);processing_ms=$finalProcessing}
    Write-Output ('R2_CALLER_FINAL '+($final|ConvertTo-Json -Depth 8 -Compress))
    return $final
} catch {
    $primary=$_.Exception.Message
    if($primary.Length -gt 800){$primary=$primary.Substring(0,800)}
    $failure=[ordered]@{status='FAILED_STOPPED';run_id=$runId;script_returned=$returned;elapsed_ms=$clock.Elapsed.TotalMilliseconds;primary_failure=$primary;genuine_retry=$false}
    try {
        if([IO.Directory]::Exists($root) -and -not [IO.File]::Exists((Join-Path $root 'failure-override.json'))){Write-P24FreshText $root 'failure-override.json' ($failure|ConvertTo-Json -Compress)}
    } catch {Write-Output ('R2_CALLER_SECONDARY '+$_.Exception.Message.Substring(0,[Math]::Min(400,$_.Exception.Message.Length)))}
    Write-Output ('R2_CALLER_FINAL '+($failure|ConvertTo-Json -Compress))
    throw
}

```

### plan/source-manifest.json (5576 bytes)

```text
{"entries":[{"path":"Cargo.lock","sha256":"db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891","bytes":2401},{"path":"Cargo.toml","sha256":"2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575","bytes":235},{"path":"examples/pe6_4_p2_4_validate.rs","sha256":"8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa","bytes":13064},{"path":"rust-toolchain.toml","sha256":"db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d","bytes":91},{"path":"scripts/pe6-4-p2-4-controller.psm1","sha256":"00200c612898cbec0d10d8b5ba77136d12ac9b4b1ea3c46308adf23704391189","bytes":46415},{"path":"scripts/pe6-4-p2-4-controller-tests.ps1","sha256":"7542ff027d44cc9ca659011095e7b8da2b9731e4f7029d211d5919dd0bc50bef","bytes":25202},{"path":"scripts/pe6-4-p2-4-pilot.ps1","sha256":"874056e44df361ebf0e5402ca5e165a7cdc624ecd8243839c881599c678384ac","bytes":13441},{"path":"scripts/pe6-4-p2-4-r2-controller-tests.ps1","sha256":"1895f1eae4657e59ba475779dade73dc068b54031a4207555bf9c905be86dc34","bytes":37836},{"path":"scripts/pe6-4-p2-4-r2-pilot.ps1","sha256":"5931e614ecb6601edb9eeb78cd09ab8429273abab715bbf70886317087af6e6e","bytes":25055},{"path":"src/bin/equity-calculator.rs","sha256":"9281e37233431f8805ec7174500ef567771d1a5fed5c990b61392f46c656f84e","bytes":8412},{"path":"src/bin/equity-calculator/tests.rs","sha256":"ce8cfdb56997a423c088e0fa1b4b16b520b82300fd15f16950a58facad9d4054","bytes":8800},{"path":"src/cards.rs","sha256":"31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4","bytes":5525},{"path":"src/cfr/mod.rs","sha256":"dcdde5a7c7c82d443afc01b99a52f4a20630436f060282cfbce59326944694a6","bytes":15333},{"path":"src/chance.rs","sha256":"db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff","bytes":11755},{"path":"src/combos.rs","sha256":"187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91","bytes":6600},{"path":"src/equity.rs","sha256":"56f95f47db67d4755c5ac128e801be94f736f480ef65b84022111f18c35c851c","bytes":28701},{"path":"src/evaluator.rs","sha256":"d5dfe5d5e861ce04c169712f0210c9d1a65f39a0f1c7214f57eec39d9e742c74","bytes":4906},{"path":"src/fixed_policy.rs","sha256":"e34252ff158d3465f0d0c6d2f2c026311e02a6d92c7ce06d46c34af5962a3b2c","bytes":24893},{"path":"src/game.rs","sha256":"86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4","bytes":27726},{"path":"src/game/tests.rs","sha256":"7faa6e1b68c59d2ead03389df6a1bc0105a26d49de75e4753819cd3a250e79c7","bytes":13018},{"path":"src/hu_cfr/arithmetic.rs","sha256":"cd7ac5274e0b21e242f1cb91303c579cf2af17f5675bc57da207b067e3cdfd9d","bytes":1390},{"path":"src/hu_cfr/evaluation.rs","sha256":"167b6a0d63451ce14a5db77f5ef8f04a372b6df7f69a339150979f4e0a57dfea","bytes":9151},{"path":"src/hu_cfr/mod.rs","sha256":"2dcf6ad092eb4e2134ba1e1ff1b879407aa9aae706c3607f2bf88febdfb51836","bytes":6843},{"path":"src/hu_cfr/reference.rs","sha256":"5d94d90b264aa4141a7b3fb8e112df365892b99358980c32f579f6243cfc0e5e","bytes":6655},{"path":"src/hu_cfr/results.rs","sha256":"81b0c0ea4dafe6303b91198eb7b8b75609dd52c68260c60c029e0d8e0319c215","bytes":20812},{"path":"src/hu_cfr/solver.rs","sha256":"f0f307a5514bc38189de4af0eb6c72e515bd7f357f2148ffecb9d890ae64fd5e","bytes":11341},{"path":"src/information.rs","sha256":"70196e72ca567b2ff2d0fa0a7551f4bc717e33ea029a2e146fc2c71dbc8f0510","bytes":8562},{"path":"src/kuhn/arithmetic.rs","sha256":"4685321b81ba80ea3e0639fe53c15718ad6591cebde1b7a510d740ae0831d561","bytes":1229},{"path":"src/kuhn/direct.rs","sha256":"a8e816672cc07a6aaa318aca558414e9e737724fa203b92eba91f61997a3e556","bytes":2219},{"path":"src/kuhn/mod.rs","sha256":"8c80a3341f9e8443ea2798fab55e8ca9fa606e10a1382b7b84c57cea3cebd3fc","bytes":8271},{"path":"src/kuhn/solver.rs","sha256":"09a4bb7a88961fb301d140bb894db0285a112f25af577d286c0ee1383f49ae4d","bytes":8936},{"path":"src/kuhn/traversal.rs","sha256":"051cf6d41fefd7ec6232e6b978548779ba7bde5a9c190ff08277248bd71d728a","bytes":4416},{"path":"src/lib.rs","sha256":"ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4","bytes":494},{"path":"src/matchup_outcomes.rs","sha256":"0824b20f5e3432c1f335a78fc7ea346cbb393f7fda1e2f3ebd1be35e329b950a","bytes":6556},{"path":"src/matchup_source.rs","sha256":"81fbc89bf2962ce19496607096f2d10455dd67a4b4e2dbeb0547be465e4383fb","bytes":35290},{"path":"src/matchup_symmetry.rs","sha256":"e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4","bytes":24049},{"path":"src/ranges.rs","sha256":"3f082cbdca652bd9ab873eab02973a95db9a876ed49ad27bba04772f599b4b06","bytes":32365},{"path":"src/utility.rs","sha256":"d00be23104e97208f2024037139a7d393fbb3a9946427fdd2c6e9bd542df1455","bytes":9628},{"path":"src/utility/tests.rs","sha256":"1679c74e817264d606b4c7ea77da820f78d471d7865bba3ac05bfeb9231a86d9","bytes":11492},{"path":"src/verification/best_response.rs","sha256":"f7c5115e52ed22ab38ed7a4ca2e0460fa80ec61e2acf85bc5a21fd67c9f90176","bytes":31311},{"path":"src/verification/mod.rs","sha256":"6976c42a218d78df30c911c536363946b6c1cc9e1a5c6cbe59994ac576befc34","bytes":145},{"path":"src/verification/policy_value.rs","sha256":"9adf1b0a72e2a03ff7d4118cb09860ea5e0f4ca8a7bfad53ba4070aa3be8f86b","bytes":17958},{"path":"src/verification/quality.rs","sha256":"ff0738af1b953d7f77873f9bae51d517e0d559faacff2db017642dc68c78cb9f","bytes":20827},{"path":"tests/fixtures/pe6-4-p2-4/retained-a.json","sha256":"a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01","bytes":512},{"path":"tests/fixtures/pe6-4-p2-4/retained-helper-a.json","sha256":"6bea61b4f0f856eb9852e9a72bfe2ed788e0956569d7caeef20f90e0e7615544","bytes":2518}]}
```

### plan/build-input-manifest.json (4602 bytes)

```text
{"entries":[{"path":"Cargo.lock","sha256":"db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891","bytes":2401},{"path":"Cargo.toml","sha256":"2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575","bytes":235},{"path":"examples/pe6_4_p2_4_validate.rs","sha256":"8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa","bytes":13064},{"path":"rust-toolchain.toml","sha256":"db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d","bytes":91},{"path":"src/bin/equity-calculator.rs","sha256":"9281e37233431f8805ec7174500ef567771d1a5fed5c990b61392f46c656f84e","bytes":8412},{"path":"src/bin/equity-calculator/tests.rs","sha256":"ce8cfdb56997a423c088e0fa1b4b16b520b82300fd15f16950a58facad9d4054","bytes":8800},{"path":"src/cards.rs","sha256":"31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4","bytes":5525},{"path":"src/cfr/mod.rs","sha256":"dcdde5a7c7c82d443afc01b99a52f4a20630436f060282cfbce59326944694a6","bytes":15333},{"path":"src/chance.rs","sha256":"db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff","bytes":11755},{"path":"src/combos.rs","sha256":"187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91","bytes":6600},{"path":"src/equity.rs","sha256":"56f95f47db67d4755c5ac128e801be94f736f480ef65b84022111f18c35c851c","bytes":28701},{"path":"src/evaluator.rs","sha256":"d5dfe5d5e861ce04c169712f0210c9d1a65f39a0f1c7214f57eec39d9e742c74","bytes":4906},{"path":"src/fixed_policy.rs","sha256":"e34252ff158d3465f0d0c6d2f2c026311e02a6d92c7ce06d46c34af5962a3b2c","bytes":24893},{"path":"src/game.rs","sha256":"86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4","bytes":27726},{"path":"src/game/tests.rs","sha256":"7faa6e1b68c59d2ead03389df6a1bc0105a26d49de75e4753819cd3a250e79c7","bytes":13018},{"path":"src/hu_cfr/arithmetic.rs","sha256":"cd7ac5274e0b21e242f1cb91303c579cf2af17f5675bc57da207b067e3cdfd9d","bytes":1390},{"path":"src/hu_cfr/evaluation.rs","sha256":"167b6a0d63451ce14a5db77f5ef8f04a372b6df7f69a339150979f4e0a57dfea","bytes":9151},{"path":"src/hu_cfr/mod.rs","sha256":"2dcf6ad092eb4e2134ba1e1ff1b879407aa9aae706c3607f2bf88febdfb51836","bytes":6843},{"path":"src/hu_cfr/reference.rs","sha256":"5d94d90b264aa4141a7b3fb8e112df365892b99358980c32f579f6243cfc0e5e","bytes":6655},{"path":"src/hu_cfr/results.rs","sha256":"81b0c0ea4dafe6303b91198eb7b8b75609dd52c68260c60c029e0d8e0319c215","bytes":20812},{"path":"src/hu_cfr/solver.rs","sha256":"f0f307a5514bc38189de4af0eb6c72e515bd7f357f2148ffecb9d890ae64fd5e","bytes":11341},{"path":"src/information.rs","sha256":"70196e72ca567b2ff2d0fa0a7551f4bc717e33ea029a2e146fc2c71dbc8f0510","bytes":8562},{"path":"src/kuhn/arithmetic.rs","sha256":"4685321b81ba80ea3e0639fe53c15718ad6591cebde1b7a510d740ae0831d561","bytes":1229},{"path":"src/kuhn/direct.rs","sha256":"a8e816672cc07a6aaa318aca558414e9e737724fa203b92eba91f61997a3e556","bytes":2219},{"path":"src/kuhn/mod.rs","sha256":"8c80a3341f9e8443ea2798fab55e8ca9fa606e10a1382b7b84c57cea3cebd3fc","bytes":8271},{"path":"src/kuhn/solver.rs","sha256":"09a4bb7a88961fb301d140bb894db0285a112f25af577d286c0ee1383f49ae4d","bytes":8936},{"path":"src/kuhn/traversal.rs","sha256":"051cf6d41fefd7ec6232e6b978548779ba7bde5a9c190ff08277248bd71d728a","bytes":4416},{"path":"src/lib.rs","sha256":"ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4","bytes":494},{"path":"src/matchup_outcomes.rs","sha256":"0824b20f5e3432c1f335a78fc7ea346cbb393f7fda1e2f3ebd1be35e329b950a","bytes":6556},{"path":"src/matchup_source.rs","sha256":"81fbc89bf2962ce19496607096f2d10455dd67a4b4e2dbeb0547be465e4383fb","bytes":35290},{"path":"src/matchup_symmetry.rs","sha256":"e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4","bytes":24049},{"path":"src/ranges.rs","sha256":"3f082cbdca652bd9ab873eab02973a95db9a876ed49ad27bba04772f599b4b06","bytes":32365},{"path":"src/utility.rs","sha256":"d00be23104e97208f2024037139a7d393fbb3a9946427fdd2c6e9bd542df1455","bytes":9628},{"path":"src/utility/tests.rs","sha256":"1679c74e817264d606b4c7ea77da820f78d471d7865bba3ac05bfeb9231a86d9","bytes":11492},{"path":"src/verification/best_response.rs","sha256":"f7c5115e52ed22ab38ed7a4ca2e0460fa80ec61e2acf85bc5a21fd67c9f90176","bytes":31311},{"path":"src/verification/mod.rs","sha256":"6976c42a218d78df30c911c536363946b6c1cc9e1a5c6cbe59994ac576befc34","bytes":145},{"path":"src/verification/policy_value.rs","sha256":"9adf1b0a72e2a03ff7d4118cb09860ea5e0f4ca8a7bfad53ba4070aa3be8f86b","bytes":17958},{"path":"src/verification/quality.rs","sha256":"ff0738af1b953d7f77873f9bae51d517e0d559faacff2db017642dc68c78cb9f","bytes":20827}]}
```

### plan/build-binding.json (2143 bytes)

```text
{
    "cli_sha256":  "2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e",
    "helper_sha256":  "8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f",
    "toolchain":  {
                      "cargo_version":  "cargo 1.100.1 (3acc79c0c 2026-11-05)",
                      "rustc_verbose":  "rustc 1.100.1 (20ddd0171 2026-11-25)\nbinary: rustc\ncommit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf\ncommit-date: 2026-11-25\nhost: x86_64-pc-windows-msvc\nrelease: 1.100.1\nLLVM version: 23.1.5"
                  },
    "build_input_sha256":  "b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748",
    "environment":  {
                        "CARGO_TARGET_DIR":  null,
                        "RUSTC_WORKSPACE_WRAPPER":  null,
                        "CARGO_ENCODED_RUSTFLAGS":  null,
                        "RUSTFLAGS":  null,
                        "RUSTC":  null,
                        "RUSTC_WRAPPER":  null,
                        "RUSTUP_TOOLCHAIN":  null,
                        "CARGO_BUILD_TARGET":  null
                    },
    "build_checkpoint":  "acb0917b415ebfd9c698d3280dfe3fccda4a5109",
    "builds":  [
                   {
                       "elapsed_ms":  475.82230000000004,
                       "command":  "cargo build --release --locked --bin equity-calculator",
                       "exit_code":  0
                   },
                   {
                       "elapsed_ms":  300.2456,
                       "command":  "cargo build --release --locked --example pe6_4_p2_4_validate",
                       "exit_code":  0
                   }
               ],
    "configurations":  [
                           {
                               "present":  false,
                               "path":  "C:\\Users\\CodexSandboxOffline\\.cargo\\config"
                           },
                           {
                               "present":  false,
                               "path":  "C:\\Users\\CodexSandboxOffline\\.cargo\\config.toml"
                           }
                       ]
}
```

### plan/owner-execution-approval.json (695 bytes)

```text
{
    "owner_reply":  "Approve this bound six-case execution and process-only RemoteSigned",
    "plan_sha256":  "7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5",
    "caller_sha256":  "7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be",
    "checkpoint":  "cd1129c21b9b9b445ef636470155cd648878c50b",
    "run_id":  "r2-gatec-cd1129c-20261211-01",
    "attempts":  6,
    "new_boards":  10273824,
    "retries":  0,
    "process_only_RemoteSigned":  true,
    "current_user_policy_before":  "Undefined",
    "local_machine_policy_before":  "Undefined",
    "recorded_utc":  "2026-12-11T09:38:05.2634598Z",
    "genuine_invocation_reserved":  true
}
```

### plan/validation-result.json (1124 bytes)

```text
{
    "mode":  "ValidatePlan",
    "invocation":  1,
    "result":  {
                   "status":  "VALID_PLAN_NO_EXECUTION",
                   "hash_usage":  {
                                      "bytes":  1024178,
                                      "operations":  52
                                  },
                   "plan_sha256":  "7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5",
                   "checkpoint":  "cd1129c21b9b9b445ef636470155cd648878c50b"
               },
    "failure":  null,
    "elapsed_ms":  2139.0363,
    "hash_usage":  {
                       "bytes":  1024178,
                       "operations":  52
                   },
    "prior_cumulative_operations":  156,
    "prior_cumulative_bytes":  2855533,
    "cumulative_operations":  208,
    "cumulative_bytes":  3879711,
    "persistent_policy_unchanged":  true,
    "process_policy":  "RemoteSigned",
    "current_user_before":  "Undefined",
    "local_machine_before":  "Undefined",
    "run_root_absent":  true,
    "genuine":  0,
    "helper_calls":  0,
    "boards":  0
}
```

### plan/manual-identity-accounting.json (1703 bytes)

```text
{
    "operations":  5,
    "bytes":  29095,
    "elapsed_ms":  776.9853,
    "prior_operations":  151,
    "prior_bytes":  2826438,
    "cumulative_operations":  156,
    "cumulative_bytes":  2855533,
    "reserved_validator_operations":  52,
    "projected_cumulative_operations":  208,
    "artifacts":  [
                      {
                          "path":  "source-manifest.json",
                          "bytes":  5576,
                          "sha256":  "b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b"
                      },
                      {
                          "path":  "build-input-manifest.json",
                          "bytes":  4602,
                          "sha256":  "b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748"
                      },
                      {
                          "path":  "build-binding.json",
                          "bytes":  2143,
                          "sha256":  "d49387cb022c16d8311e1b7330ef37e1b7b596366a050d25d34dae722ad9eb9f"
                      },
                      {
                          "path":  "caller-command.txt",
                          "bytes":  9090,
                          "sha256":  "7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be"
                      },
                      {
                          "path":  "plan.json",
                          "bytes":  7684,
                          "sha256":  "7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5"
                      }
                  ],
    "no_genuine_execution":  true,
    "validator_not_yet_invoked":  true
}
```

### plan/independent-readiness-review.txt (1313 bytes)

```text
Independent concrete Gate C readiness closure,2026-12-11
Reviewer: /root/gatec_readiness_review
Final findings:0 Critical /0 Important /0 Minor outstanding.
Read-only source/plan/caller/artifact/evidence review; no scripts/imports/hashes/
fixtures/builds/helpers/equity/solver workloads or edits performed by reviewer.
Two concrete-caller timing findings corrected before digest creation.
Actual VALID_PLAN_NO_EXECUTION result:52SHA/1024178bytes/2139.0363ms.
Cumulative208/256 SHA,3879711bytes,2916.0216ms measured added identity/validation.
All21 unchanged limits,45 source files,38 build inputs,6 cases and exact identities
consistent with retained validator evidence. Prior reviewer22-limit wording was
corrected; the validator compared all actual21 limits successfully.
Current source and binary bytes are verified by the actual validator, not an
independent reviewer rehash. Caller is statically reviewed, not runtime executed.
Clean execution checkpoint and no run root maintained. Genuine approval and its
process-only RemoteSigned exception remain pending owner decision bound to:
Plan7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5
Caller7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be
Ready for concrete owner approval only. Not genuine completion or parent acceptance.
```

### plan/actual-caller-output-transcript.txt (803 bytes)

```text
Retained copy of actual session execution output, not a new invocation.
Caller exec session35776; initial chunkceb7c8; completion chunkf779e4; exit_code1.

R2_CALLER_FINAL {"status":"FAILED_STOPPED","run_id":"r2-gatec-cd1129c-20261211-01","script_returned":false,"elapsed_ms":79492.4992,"primary_failure":"CumulativeProcessingTimeBudget","genuine_retry":false}
CumulativeProcessingTimeBudget
At C:\Arthur\Repos\Poker\the-study-poker-engine\scripts\pe6-4-p2-4-r2-pilot.ps1:75 char:75
+ ... cript:processingMs -gt 18000){throw 'CumulativeProcessingTimeBudget'}
+                                   ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
    + CategoryInfo          : OperationStopped: (CumulativeProcessingTimeBudget:String) [], RuntimeException
    + FullyQualifiedErrorId : CumulativeProcessingTimeBudget
```

### plan/post-execution-reconciliation.json (25125 bytes)

```text
{
    "cases":  [
                  {
                      "case":  "A",
                      "wins":  730541,
                      "losses":  975909,
                      "ties":  5854,
                      "total":  1712304,
                      "equity_numerator":  1466936,
                      "equity_denominator":  3424608,
                      "equity_percent":  42.8351507676207,
                      "key":  1672075,
                      "orientation":  "Exchanged",
                      "internal_ms":  8936.7596,
                      "external_ms":  9107.6699,
                      "boards_per_second":  191602.33425099630071732040325,
                      "helper_ms":  135.86700000000002,
                      "cli_pid":  35128,
                      "helper_pid":  8508,
                      "start_utc":  "2026-12-11T09:38:19.5951799Z",
                      "end_utc":  "2026-12-11T09:38:28.6387880Z",
                      "samples":  9,
                      "sample_first_ms":  94.4427,
                      "sample_last_ms":  8471.0654,
                      "max_working_bytes":  3981312,
                      "max_peak_bytes":  3981312,
                      "cli_stdout_bytes":  512,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  1257,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  -122684000,
                                            "bb_numerator":  122684000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -7667750,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  -71.64849232379296,
                                            "bb_chips":  71.64849232379296,
                                            "sb_bb":  -0.7164849232379297,
                                            "bb_bb":  0.7164849232379297
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  -245368000,
                                            "bb_numerator":  245368000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -15335500,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  -143.29698464758593,
                                            "bb_chips":  143.29698464758593,
                                            "sb_bb":  -1.4329698464758593,
                                            "bb_bb":  1.4329698464758593
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  -368052000,
                                            "bb_numerator":  368052000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -7667750,
                                            "reduced_denominator":  35673,
                                            "sb_chips":  -214.94547697137892,
                                            "bb_chips":  214.94547697137892,
                                            "sb_bb":  -2.149454769713789,
                                            "bb_bb":  2.149454769713789
                                        }
                                    ]
                  },
                  {
                      "case":  "B",
                      "wins":  730541,
                      "losses":  975909,
                      "ties":  5854,
                      "total":  1712304,
                      "equity_numerator":  1466936,
                      "equity_denominator":  3424608,
                      "equity_percent":  42.8351507676207,
                      "key":  1672075,
                      "orientation":  "Exchanged",
                      "internal_ms":  9415.8186,
                      "external_ms":  9522.5866,
                      "boards_per_second":  181853.97072114367199045232244,
                      "helper_ms":  118.61030000000001,
                      "cli_pid":  35408,
                      "helper_pid":  18160,
                      "start_utc":  "2026-12-11T09:38:32.0404515Z",
                      "end_utc":  "2026-12-11T09:38:41.5435824Z",
                      "samples":  10,
                      "sample_first_ms":  30.1534,
                      "sample_last_ms":  9345.216,
                      "max_working_bytes":  3981312,
                      "max_peak_bytes":  3981312,
                      "cli_stdout_bytes":  512,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  1257,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  -122684000,
                                            "bb_numerator":  122684000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -7667750,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  -71.64849232379296,
                                            "bb_chips":  71.64849232379296,
                                            "sb_bb":  -0.7164849232379297,
                                            "bb_bb":  0.7164849232379297
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  -245368000,
                                            "bb_numerator":  245368000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -15335500,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  -143.29698464758593,
                                            "bb_chips":  143.29698464758593,
                                            "sb_bb":  -1.4329698464758593,
                                            "bb_bb":  1.4329698464758593
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  -368052000,
                                            "bb_numerator":  368052000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  -7667750,
                                            "reduced_denominator":  35673,
                                            "sb_chips":  -214.94547697137892,
                                            "bb_chips":  214.94547697137892,
                                            "sb_bb":  -2.149454769713789,
                                            "bb_bb":  2.149454769713789
                                        }
                                    ]
                  },
                  {
                      "case":  "C",
                      "wins":  975909,
                      "losses":  730541,
                      "ties":  5854,
                      "total":  1712304,
                      "equity_numerator":  1957672,
                      "equity_denominator":  3424608,
                      "equity_percent":  57.1648492323793,
                      "key":  1672075,
                      "orientation":  "Preserved",
                      "internal_ms":  9165.7447,
                      "external_ms":  9279.6371,
                      "boards_per_second":  186815.58957233447708837013538,
                      "helper_ms":  119.5916,
                      "cli_pid":  15244,
                      "helper_pid":  596,
                      "start_utc":  "2026-12-11T09:38:43.7624851Z",
                      "end_utc":  "2026-12-11T09:38:53.0256486Z",
                      "samples":  9,
                      "sample_first_ms":  26.738,
                      "sample_last_ms":  8325.3982,
                      "max_working_bytes":  3981312,
                      "max_peak_bytes":  3981312,
                      "cli_stdout_bytes":  512,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  1254,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  122684000,
                                            "bb_numerator":  -122684000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  7667750,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  71.64849232379296,
                                            "bb_chips":  -71.64849232379296,
                                            "sb_bb":  0.7164849232379297,
                                            "bb_bb":  -0.7164849232379297
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  245368000,
                                            "bb_numerator":  -245368000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  15335500,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  143.29698464758593,
                                            "bb_chips":  -143.29698464758593,
                                            "sb_bb":  1.4329698464758593,
                                            "bb_bb":  -1.4329698464758593
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  368052000,
                                            "bb_numerator":  -368052000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  7667750,
                                            "reduced_denominator":  35673,
                                            "sb_chips":  214.94547697137892,
                                            "bb_chips":  -214.94547697137892,
                                            "sb_bb":  2.149454769713789,
                                            "bb_bb":  -2.149454769713789
                                        }
                                    ]
                  },
                  {
                      "case":  "D",
                      "wins":  1388072,
                      "losses":  317694,
                      "ties":  6538,
                      "total":  1712304,
                      "equity_numerator":  2782682,
                      "equity_denominator":  3424608,
                      "equity_percent":  81.25548967940273,
                      "key":  1722473,
                      "orientation":  "Exchanged",
                      "internal_ms":  10627.4078,
                      "external_ms":  10733.244,
                      "boards_per_second":  161121.51074131172420051482357,
                      "helper_ms":  124.5562,
                      "cli_pid":  14576,
                      "helper_pid":  25028,
                      "start_utc":  "2026-12-11T09:38:55.2693851Z",
                      "end_utc":  "2026-12-11T09:39:05.9849552Z",
                      "samples":  11,
                      "sample_first_ms":  27.230500000000003,
                      "sample_last_ms":  10333.1687,
                      "max_working_bytes":  3981312,
                      "max_peak_bytes":  3981312,
                      "cli_stdout_bytes":  519,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  1247,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  535189000,
                                            "bb_numerator":  -535189000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  1423375,
                                            "reduced_denominator":  4554,
                                            "sb_chips":  312.55489679402723,
                                            "bb_chips":  -312.55489679402723,
                                            "sb_bb":  3.125548967940272,
                                            "bb_bb":  -3.125548967940272
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  1070378000,
                                            "bb_numerator":  -1070378000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  1423375,
                                            "reduced_denominator":  2277,
                                            "sb_chips":  625.1097935880545,
                                            "bb_chips":  -625.1097935880545,
                                            "sb_bb":  6.251097935880544,
                                            "bb_bb":  -6.251097935880544
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  1605567000,
                                            "bb_numerator":  -1605567000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  1423375,
                                            "reduced_denominator":  1518,
                                            "sb_chips":  937.6646903820816,
                                            "bb_chips":  -937.6646903820816,
                                            "sb_bb":  9.376646903820816,
                                            "bb_bb":  -9.376646903820816
                                        }
                                    ]
                  },
                  {
                      "case":  "E",
                      "wins":  1069685,
                      "losses":  634101,
                      "ties":  8518,
                      "total":  1712304,
                      "equity_numerator":  2147888,
                      "equity_denominator":  3424608,
                      "equity_percent":  62.719236771040656,
                      "key":  1604442,
                      "orientation":  "Exchanged",
                      "internal_ms":  9920.4369,
                      "external_ms":  10032.0336,
                      "boards_per_second":  172603.68845247128178397062331,
                      "helper_ms":  107.10040000000001,
                      "cli_pid":  23580,
                      "helper_pid":  18340,
                      "start_utc":  "2026-12-11T09:39:08.2529426Z",
                      "end_utc":  "2026-12-11T09:39:18.2676559Z",
                      "samples":  10,
                      "sample_first_ms":  28.5558,
                      "sample_last_ms":  9310.301300000001,
                      "max_working_bytes":  3985408,
                      "max_peak_bytes":  3985408,
                      "cli_stdout_bytes":  518,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  1258,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  217792000,
                                            "bb_numerator":  -217792000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  13612000,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  127.19236771040656,
                                            "bb_chips":  -127.19236771040656,
                                            "sb_bb":  1.2719236771040656,
                                            "bb_bb":  -1.2719236771040656
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  435584000,
                                            "bb_numerator":  -435584000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  27224000,
                                            "reduced_denominator":  107019,
                                            "sb_chips":  254.38473542081312,
                                            "bb_chips":  -254.38473542081312,
                                            "sb_bb":  2.5438473542081312,
                                            "bb_bb":  -2.5438473542081312
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  653376000,
                                            "bb_numerator":  -653376000,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  13612000,
                                            "reduced_denominator":  35673,
                                            "sb_chips":  381.5771031312197,
                                            "bb_chips":  -381.5771031312197,
                                            "sb_bb":  3.815771031312197,
                                            "bb_bb":  -3.815771031312197
                                        }
                                    ]
                  },
                  {
                      "case":  "F",
                      "wins":  12666,
                      "losses":  12666,
                      "ties":  1686972,
                      "total":  1712304,
                      "equity_numerator":  1712304,
                      "equity_denominator":  3424608,
                      "equity_percent":  50,
                      "key":  1727759,
                      "orientation":  "Preserved",
                      "internal_ms":  10477.8293,
                      "external_ms":  10576.5633,
                      "boards_per_second":  163421.63543359119240470924641,
                      "helper_ms":  115.9359,
                      "cli_pid":  6448,
                      "helper_pid":  10408,
                      "start_utc":  "2026-12-11T09:39:20.6070548Z",
                      "end_utc":  "2026-12-11T09:39:31.1656595Z",
                      "samples":  11,
                      "sample_first_ms":  27.878500000000003,
                      "sample_last_ms":  10345.361700000001,
                      "max_working_bytes":  3981312,
                      "max_peak_bytes":  3981312,
                      "cli_stdout_bytes":  485,
                      "cli_stderr_bytes":  0,
                      "helper_stdout_bytes":  971,
                      "helper_stderr_bytes":  0,
                      "helper_exit":  0,
                      "cli_exit":  0,
                      "utilities":  [
                                        {
                                            "stack":  500,
                                            "sb_numerator":  0,
                                            "bb_numerator":  0,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  0,
                                            "reduced_denominator":  1,
                                            "sb_chips":  0,
                                            "bb_chips":  0,
                                            "sb_bb":  0,
                                            "bb_bb":  0
                                        },
                                        {
                                            "stack":  1000,
                                            "sb_numerator":  0,
                                            "bb_numerator":  0,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  0,
                                            "reduced_denominator":  1,
                                            "sb_chips":  0,
                                            "bb_chips":  0,
                                            "sb_bb":  0,
                                            "bb_bb":  0
                                        },
                                        {
                                            "stack":  1500,
                                            "sb_numerator":  0,
                                            "bb_numerator":  0,
                                            "denominator":  1712304,
                                            "reduced_sb_numerator":  0,
                                            "reduced_denominator":  1,
                                            "sb_chips":  0,
                                            "bb_chips":  0,
                                            "sb_bb":  0,
                                            "bb_bb":  0
                                        }
                                    ]
                  }
              ],
    "fresh_attempts":  6,
    "fresh_complete_boards":  10273824,
    "lifetime_attempts":  7,
    "lifetime_complete_boards":  11986128,
    "internal_total_ms":  58543.9969,
    "internal_min_ms":  8936.7596,
    "internal_max_ms":  10627.4078,
    "internal_mean_ms":  9757.332816666666666666666667,
    "internal_median_ms":  9668.12775,
    "external_total_ms":  59251.7345,
    "helper_total_ms":  721.66140000000004,
    "caller_failure_elapsed_ms":  79492.4992,
    "outside_cli_helper_through_failure_ms":  19519.10329999999996,
    "canonical_keys":  [
                           1604442,
                           1672075,
                           1722473,
                           1727759
                       ],
    "run_file_count":  40,
    "run_bytes":  189632,
    "terminal_exists":  false,
    "caller_completion_exists":  false,
    "failure_override_exists":  true,
    "status":  "FAILED_STOPPED",
    "note":  "Derived by read-only arithmetic from retained results, not a new equity/helper/test workload; failure processing interval includes failure handling"
}
```

## 29. Final evidence read-back and Git disposition

Read-back verified strict UTF-8 and presence of all40 labelled raw run artifacts
with their complete text. Combined report/run evidence was521413bytes before
this closing note, below1MiB; report itself331781bytes before the orbit wording
correction and this note. No supplemental hashes were run. Final tracked diff
whitespace check exited0; no Rust/tests/builds/fixtures/helper/CLI rerun.
Independent report review corrected one narrative orbit statement: D and F have
orbit12, A/B/C/E orbit24, only F self-reversing. Raw artifacts were already correct
and were preserved. The retained0Critical/2Important/1Minor findings remain open
as described in section27; no successful-pilot acceptance is claimed.

HEAD remains cd1129c21b9b9b445ef636470155cd648878c50b. Final Git status:

```text
 M docs/reviews/pe6-4-p2-4-r2-fresh-genuine-pilot.md
```

No stage, commit, push, merge, deploy, controller correction or subsequent phase.
All six genuine slots are consumed; no execution authorization remains reusable.
Final disposition: **PE6.4-P2.4-R2 - FAILED / INCOMPLETE**.
