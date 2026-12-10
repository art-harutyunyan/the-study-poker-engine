# PE6.4-P2.4-R1 — Pilot controller correction design

Date: 2026-12-10. Owner: Arthur Harutyunyan.

**Current disposition:** implementation approved and completed; both full fixture
runs passed. See sections15 onward for executed evidence, review and limitations.
The design-stage and blocked-stage statements below describe their dated stages;
they are preserved as chronology, not the current implementation status.

**PROPOSED — focused design awaiting explicit owner approval.**
This record authorizes no implementation or fixture execution. R1 permits zero
genuine calculations at every stage. Original P2.4 remains FAILED / INCOMPLETE;
its six-call authorization is closed, including the five unused slots.

## 1. Authority and verified checkpoint

The R1 request accepts both original Important findings as defects and authorizes
preparation, followed by implementation only after focused design approval.
P2.3 remains accepted at5f1255b9208ad298704bf594f102eccac1cf00ae.
Current committed failed-pilot checkpoint is
9ff0471b121ffdf98d1e9bd42c9a51c9fd23376e on
feature/pe6-independent-verification.

Read-only checks confirmed exact HEAD/branch, initially clean working tree and
P2.3 ancestry (merge-base --is-ancestor exit0). The complete diff from P2.3 is
exactly two additions:

- docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md
- examples/pe6_4_p2_4_validate.rs

GitHub connector independently confirms [PR#9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
open/unmerged at this exact head. [CI#77](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48598441700)
is completed/success; both existing verification jobs and their mathematical,
format/lint/check steps succeeded. No CI change or new local regression is
inferred. Accepted ordinary306 passed /0 failed /3 ignored remains historical.

Applicable root AGENTS/README, approved product/architecture/roadmap, mathematical
specification, ADR0005–0008, P1 especially sections14–15, P2.1–P2.3 records,
original P2.4 source/evidence, Rust helper and accepted CLI/equity implementation
were inspected. Historical pending statements are superseded narrowly by explicit
owner decisions, not rewritten. No mathematical convention needs changing.

## 2. Actual defect analysis and affected lifecycle

Original P2.4 section14 contains the actual inline controller. It is evidence,
not a source to execute. Section15 retains consumption/failure/closure, and
sections16–17 retain raw A, offline arithmetic, identities and two findings.

- Near accepts only Double/Int32/Int64. The retained JSON parsing evidence shows
  System.Decimal percentage values. Its type predicate fails before the finite/
  absolute-difference comparison; the diagnostic incorrectly calls this numerical
  disagreement. Recorded eight-field offline converted differences are0 under
  the original1e-12 percentage-point tolerance. No new probe ran during R1 design.
- Per-attempt measurements live in scattered variables; only successful entry
  construction assembles them. The failure handler builds a smaller independent
  field list. Therefore measured external timing, PID/timestamps and memory
  observations vanish after the first percentage failure.
- Additional affected risks: a launch-request flag is not actual process creation;
  sample maxima initialized to0 can be mistaken for measurements; partial capture/
  digest/persistence errors inside catch can conceal the original error; helper
  or final-closure failures must preserve earlier CLI observations and prevent
  later launches. Aggregate null sums from an empty validated collection must
  not conceal actual consumed or reported-complete work.

Verified historical A: CLI exit0, W730541/L975909/T5854/N1712304,
calculation_ms2887.8493. One attempt consumed; B–F unlaunched. Missing original
observations stay unavailable. Nothing in R1 repairs that historical acceptance.

## 3. Approach and proposed files

**Recommended, PROPOSED:** narrowly extract controller functions into one
developer-only module, retain a separate blocked pilot entry, and test the actual
module using JSON/state fixtures. No new Rust calls or dependencies.

| Approach | Benefit | Cost / disposition |
|---|---|---|
| Separate module + blocked entry + fixture harness | One observation schema and shared persistence path; actual functions testable without process execution; separately reviewable correction | Small tracked PowerShell artifacts and explicit future binding gate; recommended |
| Edit original inline script or test copied validation logic | Fewer files initially | Alters historical evidence or tests a second implementation; does not meet R1 preservation/direct-test requirements |
| General runner, OS adapter or supervision framework | Broader runtime facilities | Unnecessary scope, more process/security complexity and unapproved infrastructure; excluded |

Exact intended changes after approval:

| File | Role |
|---|---|
| scripts/pe6-4-p2-4-controller.psm1 | Explicitly exported numeric, result-validation, observation, accounting, snapshot and persistence functions; no process launch/import of pilot entry |
| scripts/pe6-4-p2-4-pilot.ps1 | Corrected narrow original CLI orchestration using that module; unconditional R1 execution refusal before imports, file creation, helper or process effects |
| scripts/pe6-4-p2-4-controller-tests.ps1 | One dependency-free fixture suite; imports only module; bounded assertions, synthetic observations and scratch evidence I/O |
| tests/fixtures/pe6-4-p2-4/retained-a.json | Verbatim historical captured A JSON, not newly generated or reserialized output |
| docs/reviews/pe6-4-p2-4-r1-controller-correction.md | This design, approval chronology, later RED/GREEN/results/review and separate R2 proposal |

Original P2.4 Markdown, Rust helper and ignored original attempt directory remain
byte-for-byte unchanged. No README/AGENTS/ADR/product/CI updates are needed.
Five files is the proposed complete scope, not permission for adjacent refactoring.

R1's pilot entry always refuses execution; there is no command-line switch,
environment variable, fixture mode, approval-string parameter or old authorization
that opens it. A future R2 task must separately approve and review its concrete
binding/activation against a clean committed checkpoint. Source can retain the
corrected intended orchestration behind that refusal for static review, but
fixtures never load or invoke it. R1 does not establish runtime integration.

## 4. Numeric contract — PROPOSED

Use untyped input parameters so PowerShell parameter coercion cannot turn a string
or Boolean into an accepted number before checking its actual type.

A small conversion function validates type before casting. Only System.Double,
System.Decimal, System.Int32 and System.Int64 are supported. Actual and expected
values must be present and finite; strings/Boolean/null/arrays/objects are rejected.
No additional numeric types are proposed.

Comparison is explicitly in binary64, matching the accepted Rust floating readouts
and original absolute-difference contract. Decimal fractions are converted to
binary64; this is representation handling, not an exact-decimal mathematics claim.
Restrict comparison operands to absolute value<=2^53; integral values in this
domain convert exactly, and the modest supported percentage/utility/time domains
are well inside it. Reject larger operands as UnsafeNumericConversion rather
than silently losing integral distinctions. Fractional readouts retain the narrow
original representation tolerance; they are not used to validate exact counts.
Detect nonfinite conversion/difference; never accept overflow by comparison quirks.

Validate tolerance separately before conversion: one of the same four types,
present, finite, nonnegative, <=2^53. Production callers retain the exact fixed
tolerances below; this upper conversion bound is not permission to choose a wider
acceptance tolerance. The comparison remains abs(actual64-expected64)<=tolerance64.
Zero tolerance compares converted binary64 values, not arbitrary Decimal precision.

Diagnostics carry case, field, role (actual/expected/tolerance) and category:

- MissingValue for absent/null actual or expected.
- UnsupportedNumericType before any attempted conversion.
- NonFiniteValue for NaN/infinity in an operand.
- UnsafeNumericConversion for operands outside the defined conversion domain.
- InvalidTolerance for missing, wrong-type, negative, nonfinite or unsafe tolerance.
- NumericMismatch only for a genuine finite difference exceeding tolerance.

Production tolerance constants remain1e-12 percentage points and
32*2.2204460492503131e-16*max(1,abs(expected)) in the corresponding chip/BB units.
Internal calculation time gets typed finite/range validation against existing
115000ms and measured invocation duration+1ms; avoid the old self-comparison as
a surrogate for validation.

Count validation is separate and unchanged in meaning: only Int32/Int64, exact
0<=value<=1712304; N must equal1712304; exact W+L+T=N and opposing-player reversal.
Reject Decimal and Double counts even if integer-valued. No count rounding,
string coercion or weakened denominator/conservation check.

A shared captured-result function validates bounded JSON, the original method
exact_preflop_heads_up_enumeration, exact fixed cards, required root/player field
sets and scalar types, exact counts, all eight percentages and internal time.
Retain the original raw-key occurrence check, use ordinal/case-sensitive names,
and require the correct field set at each object: aggregate key counts alone
are not a schema. Extra/missing/duplicate/misplaced fields fail closed. This is
a bounded validator for the accepted CLI shape, not a general JSON parser.
Historical A, B comparison to actual A, C reversal, F W=L and helper association/
fraction checks remain unchanged in the blocked entry.

## 5. One failure-safe attempt record — PROPOSED

New-P24Attempt creates a fresh record before consumption or launch; no shared
mutable collections, prior process variable or previously captured paths.
One central schema is the source for both success and failure snapshots.

| Group | Required fields and initial meaning |
|---|---|
| Identity | Run/attempt/case/index, exact cards, intended executable/arguments and source/build/digest references |
| Consumption | Requested=false, conservatively_consumed=false, consumed_record_persisted=false; cumulative reservations and known counters |
| Launch | launch_attempted=false, process_created=false, PID=null; launch-request UTC and process-start UTC separately null |
| Exit/timing | Process-exit UTC, exit-observed UTC, exit code, external elapsed and internal calculation ms null; elapsed basis/finality and internal-time validation status explicit |
| Memory | sample_count=0 is a known count of observations, not a measured0-byte value; first/last sample time, last/max working set, last/max observed peak all null |
| Coverage | not_started/no_sample/sampled/read_failed/exit_race distinctions, observation errors and last coverage interval; full_lifetime_peak_verified=false |
| Streams | stdout/stderr path, observed length, digest and raw retention status; null unknown length/hash, legitimate empty stream length0 |
| Validation | Current stage, parsed/complete/validated statuses, requested/canonical association when available |
| Failures | Immutable first failure category/message/stage; separate cleanup, observation and persistence errors |
| Cleanup | not_needed/not_attempted/requested/confirmed/unconfirmed/failed, exit confirmation when known |
| Work | Slot charge, reservation, reported boards, validated boards and known/unknown remaining work separately |
| Persistence | Per-destination attempted/succeeded/readback status, errors; overall failed/stopped remains sticky |

Before Start-Process, persist conservative consumption; failure to persist means
no launch and no refund. Launch attempted is recorded before the call; immediately
after it returns record actual process creation and PID before any Handle or
property read that can fail. No fabricated actual process start timestamp: a
launch request timestamp is labelled as such; actual start/exit metadata remains
null if not obtained.

Update the same record as each timing/property read succeeds. Maxima initialize
from the first real sample, not0. Append observation errors without discarding
prior samples. Threshold violations are outside exit-race suppression.
After confirmed exit, persist measured external duration into the state before
JSON validation. Internal calculation time is stored with parse/validation status
as soon as safely read, even if a subsequent percentage/helper check fails.

On failure preserve the first error, then best-effort capture latest elapsed,
known process/exit properties and bounded raw streams. Cleanup errors are secondary
and cannot replace the trigger. If cleanup observes exit, distinguish its later
elapsed basis from the earlier calculation/invocation measurements. No fake
synthetic process object is passed as if it were a real process.

## 6. Shared persistence, accounting and closure — PROPOSED

Small module functions: New-P24Attempt, numeric/count/result validators,
record-observation/failure/cleanup updates, New-P24Snapshot, Save-P24Snapshot,
fixed-slot admission/consumption and final closure. Final names can follow existing
PowerShell conventions, but responsibilities and isolation remain fixed.
No generic process-provider framework or OS abstraction.

The blocked entry's success and catch/finally paths call the same snapshot and
persistence functions. Snapshot fields derive from the central record rather
than a second failure-only list. A bounded error list (at most16 entries; if
exceeded mark truncation and fail closed) keeps primary and secondary errors.

Write new immutable consumed/attempt/closure files with CreateNew, UTF-8 without
BOM, Flush(true) and readback. Never overwrite original evidence or another run.
Attempt-result publication stays provisional until required file/report readback,
size and closure checks succeed. A later material failure supersedes provisional
labels; the authoritative overall disposition never returns to success.
Keep failures during summary generation, hashing, writes and final size/time
readback inside the terminal failure handling too.

Each required destination is tried independently while writable; record actual
errors. If all persistence fails, keep the accessible in-memory snapshot and bounded
terminal diagnostic, exit failed and prevent further admissions; do not promise
durability. Fixture diagnostics use generated R1 scratch paths only.

Consumption and measurement are distinct: never refund115s or a consumed slot.
Represent reported complete boards even before final validation, alongside
validated boards and conservatively charged/unknown work. Explicit0 totals only
mean known zero, not unavailable measurements. Fixed next-case checks, no duplicate
ID, no retry, sticky run failure and no later admission enforce finite accounting.

The original genuine policy is retained for future review: fixed A–F, sequential
single process,115s cooperative deadline,690s reservations,720s pilot wall planning,
120s admission/invocation observation,256MiB sampled memory threshold,8KiB streams,
1MiB evidence, source/executable checks and complete-only validated acceptance.
R1 grants none of these genuine calls. Sampled controls remain sampled; no hard
time/memory/output or parent-death/process-tree guarantees are introduced.

## 7. Fixture isolation and exact coverage — PROPOSED

The test harness imports only the module, never dot-sources the historical document,
never imports the pilot entry and never invokes the existing CLI or Rust helper.
The module contains no process launch/termination, dynamic command evaluation,
job, native interop or import of execution code. Numeric/state/persistence tests
therefore do not possess the genuine launch entry. Inspect the entry's unconditional
refusal statically; do not launch even that script during R1.

Copy the historical raw A JSON verbatim from the committed evidence's unescaped
stdout block, with recorded source location and SHA-256
a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01
for its512 captured UTF-8/LF bytes. Verify extraction identity, do not regenerate
using ConvertTo-Json or run any producer. If extracted bytes disagree, stop and
resolve the provenance/encoding discrepancy before testing.

Register65 fixed case IDs; each case asserts behavior of actual module functions.
No unrelated duplicate Near or failure projection in test code.

| Group | Cases | Required coverage |
|---|---:|---|
| A |1| Retained actual A; all8 percentages, exact W/L/T/N, method/cards; synthetic timing/memory context explicitly labelled |
| B |12| Four supported types x3 values:0, interior and100; fractional Double/Decimal and integral Int32/Int64 |
| C |18| Null, numeric/nonnumeric string, Boolean, array, object, NaN, +/-infinity, unsafe Int64/Decimal, missing/wrong/nonfinite expected, negative/nonfinite/wrong/missing tolerance; group a few related tolerance variants within one case |
| D |4| Exact, inside, boundary, outside; expected0 and the same binary64 tolerance make boundary representable; cover original percentage and utility tolerances without relaxation |
| E |12| Valid strict counts plus fractional/negative/overflow/missing/string/Boolean, integer-valued Decimal, bad denominator/conservation/opposing reversal |
| F |12| Prelaunch, launch failure, PID available, sampled, measured exit, JSON parse failure, unsupported type, mismatch, helper failure, cleanup failure, persistence failure, final closure failure |
| G |5| Attempt isolation; no refund; stop/no retry; CreateNew refuses overwrite; finite cumulative and sticky-failure accounting |
| H |1| Static import/export/entry guard and forbidden-effect inspection; test harness/module cannot invoke genuine execution |

For F, assert the complete schema on every snapshot, exact preservation of all
available fixture observations and explicit null/status for unavailable ones.
Use distinct synthetic PID/timestamps/memory values, never claim recovered A
measurements. Include both successful and failed publication via the same module
snapshot/persistence functions. The original A-style post-exit failure fixture
uses retained output plus clearly synthetic observations and an injected validation
failure; valid A percentages must now pass. A separate original-behavior RED
demonstrates the old Decimal rejection.

Persistence uses small bounded generated scratch files for actual CreateNew,
readback and overwrite checks. Simulated error events cover measurement/cleanup
without running processes. Persistence/closure failure fixtures can use an already
existing destination or absent parent under the private scratch root, exercising
actual writer failure handling without changing permissions. Do not touch the
original target directory; no recursive deletion is required.

No process integration claim follows. Any need for actual process integration
testing must be proposed separately, not silently added to R1.

## 8. Finite implementation/verification allowance — PROPOSED

Only the document is created now. After design approval:

- One fixture suite, planned3 invocations: one RED selection containing2 defect
  cases, one65-case GREEN, one65-case final verification:132 case executions.
- Allow at most one additional bounded65-case correction invocation if needed:
  absolute ceiling4 invocations /197 case executions, including failed prefixes.
  Charge each started case and each invocation before execution; no reset.
- RED copies only the historical numeric function and failure projection into the
  new testable module as minimal known-fault behavior, never executes the inline
  controller. The two intended regressions must fail for the actual Decimal guard
  and missing post-exit observation fields, not missing functions/imports.
  Then correct those same module functions and run GREEN/final.
- Each case:<=32 scalar validator calls,<=32 state-transition/observation updates,
  <=256 assertions. Totals<=6304 scalar calls,<=6304 state updates and<=50432
  assertions. Event loops are fixed length; no randomized/unbounded testing.
- Each suite invocation<=15s observed execution target; cumulative<=60s for all
  fixture invocations. Check monotonic time between cases and stop/fail on excess.
  These are measured acceptance bounds, not preemptive OS hard limits.
- <=4MiB cumulative generated scratch-file writes (count failed write reservations);
  <=8MiB scoped scratch/live fixture data,<=1MiB retained R1 report/transcripts.
  Emit<=32KiB per invocation,<=128KiB combined fixture transcripts; never dump
  unbounded exceptions or objects. Snapshots<=8KiB; oversized evidence fails.
- <=64 task SHA-256 operations /16MiB hashed bytes for historical/fixture/protected
  artifact checks and new artifacts, counting failures. Git object operations are
  read-only source checks, not new poker/hash benchmarks.
- Zero genuine attempts/boards/evaluator/solver calls, zero catalog constructions,
  zero Rust mappings/structural applications, zero Rust helper invocations,
  zero synthetic child processes, zero new dependencies.

Keep an append/readback R1 ledger under a fresh ignored target/pe6-4-p2-4-r1/
run directory, bound to the future approval; no overwrite/reset. Record invocation,
selected IDs, consumed cases/calls/events/assertions, pass/fail counts, duration,
write/hash/output bytes, failure reasons and safety counters. The Markdown retains
the final sufficient transcript and accounting; scratch files are supplemental.

Stop for a revised finite allowance if these ceilings are insufficient. Do not
silently borrow original pilot, P2.3 or ordinary regression budgets.

## 9. Verification and independent review plan — PROPOSED

Before implementation: explicit owner approval of this design and budgets.
Then required writing-plans/TDD/implementation/review workflows within this scope.

After approval run only the focused fixture selection and PowerShell parser/static
checks on the three new artifacts. No execution-policy or security changes; if
the existing environment blocks a command, report the blocker. Do not invoke
PowerShell's process launcher merely to run fixtures; use the existing shell.

Check protected-path equality against current9ff0471 and accepted P2.3 where
applicable: all tracked source/config/CI and historical pilot/helper unchanged;
the existing two historical additions are the only P2.3-to-current difference.
Check original evidence bytes before/after R1 work. Run git diff --check, explicit
new-file whitespace checks and git status --short. No Rust source changes are
planned, so no build, Rust helper or full ordinary suite is proposed.

A fresh independent correction reviewer must inspect actual functions, RED/GREEN,
all12 failure stages, numeric diagnostics/tolerances/counts, fixture isolation,
preservation/accounting and closed entry. Reviewers run zero genuine calculations.
Do not close either Important finding based on this design alone. Any necessary
process integration or new workload requires separate approval.

Completion requires actual passing regressions, bounded accounting, preserved
history, zero genuine work and no outstanding Critical/Important findings.
Only then use PE6.4-P2.4-R1 — READY FOR INDEPENDENT REVIEW.
This is not P2.4 acceptance or R2 authorization.

## 10. Fresh P2.4-R2 proposal — DOCUMENTATION ONLY

After R1 correction evidence and external/owner review, propose a new six-call
pilot from A through F, not remaining B–F from the old authorization:

A As Kh/Qc Qd; B Ac Kd/Qh Qs; C Qc Qd/As Kh;
D As Ah/Kc Kd; E As Ks/Qh Jh; F As Kh/Ah Ks.

Propose6 new attempts,0 retries, at most10273824 newly completed boards, the
original115s/690s/720s/256MiB/8KiB-stream/1MiB-evidence envelope subject to new
explicit review. Use a new unique ledger/run identity and clean committed source/
executable checkpoint; keep the old run separate. Obtain six comparable resource/
timing observations through the corrected record, preserving sampled limitations.

Lifetime accounting would be1 historical consumed attempt plus6 newly authorized
attempts=7 if all new slots are used. Never merge histories, erase original A,
refund its charge or count offline arithmetic as genuine execution.
The concrete future entry activation, run/build identities, preservation and
execution gate require separately approved R2 instructions. No R2 implementation,
process integration or genuine invocation occurs in R1.

## 11. Preparation ledger, review and approval gate

Preparation checklist:

- [x] Verify clean exact current checkpoint, accepted ancestry, expected additions.
- [x] Verify remote PR#9 and CI#77; inspect actual controller and governing evidence.
- [x] Prepare alternatives, exact files, state/numeric contracts, fixture isolation
  and cumulative finite budgets.
- [x] Fresh read-only builder/design review; resolve material questions.
- [x] Explicit owner approval before implementation or fixture execution.

Preparation executed only read-only Git/connector/source/document inspection and
creation of this design record. No build/test/fixture/helper/process/equity workload
or security/environment change occurred. Original lifetime consumed attempts=1;
new R1 genuine attempts=0, boards=0, mappings=0, fixtures executed=0.

No material product choice remains outside the proposed design/budgets. Exact
function naming and fixture organization are builder choices within these
contracts. The separate blocked entry and binary64 Decimal readout semantics are
explicit proposals for the owner to approve, not previously approved facts.

R1 section17 and the Superpowers brainstorming written-design gate require the
owner to approve this document before correction implementation. Do not stage,
commit, push, merge, deploy, activate R2 or start P2.5.

### Fresh design review and final preparation verification

The independent r1_design_review inspected the R1 request, applicable instructions,
full proposed design, actual original controller and final failed-pilot findings.
Result: **0 Critical /0 Important /0 Minor**; nothing important left unanswered
for the builder. The reviewer independently checked fixture-budget arithmetic,
numeric semantics, shared state/persistence, blocked entry, isolation and history.
No edits or workload execution occurred during review. The two original Important
implementation defects remain open until correction and actual RED/GREEN evidence.

Final read-only protected-path comparison against9ff0471 shows no tracked changes,
including original pilot evidence and helper. git diff --check and explicit
new-document trailing-whitespace checks pass. The only new working-tree file is:

```text
?? docs/reviews/pe6-4-p2-4-r1-controller-correction.md
```

Git's known sandbox warning about inaccessible user-global ignore is retained as
an environment limitation; relevant commands exited0 and untracked-files=all was
used. No configuration or permission change was made. No test, build, fixture,
mapping, helper or genuine workload ran. No stage/commit/push/merge/deploy occurred.

**PE6.4-P2.4-R1 — DESIGN READY FOR OWNER APPROVAL; IMPLEMENTATION NOT STARTED.**


## 12. Owner approval and implementation plan — 2026-12-10

The owner explicitly replied **“Approve design and implement R1.”**
The focused design and finite non-equity budgets are approved. All earlier
PROPOSED/preparation labels remain historical. No genuine workload or policy
change is authorized.

### R1 correction implementation plan

For agentic workers: required execution workflow is executing-plans, inline in
this session, with TDD and one fresh independent correction reviewer at the end.

Goal: correct numeric handling and shared failure evidence, with zero genuine
calculations and no changes to accepted Rust behavior.

Architecture: one developer module shared by success/failure; a separate always
blocked genuine entry; one fixture-only harness and retained historical A fixture.
Tech stack: existing PowerShell and built-in .NET file/JSON facilities only.
Spec: sections3–9 of this approved record and the R1 owner request.

Global constraints: five approved files only; no policy/environment/CI changes;
4 invocation/197 case/60s ceilings, including failed work; original evidence and
helper unchanged; no stage/commit/push/merge/deploy.

Review focus: unsupported values before coercion; missing versus measured-zero
fields; launch request versus actual creation; secondary failures preserve the
first failure; closure cannot publish success after any material failure.

Ruling: continue in the explicitly requested feature checkout, preserving the
current design addition. Use this record as plan/ledger and the approved ignored
R1 target directory for supplemental evidence, rather than creating unrelated
workspace infrastructure or a second plan file. Owner's approved file/scope
constraints take precedence over skill defaults.

Pre-flight shared interfaces: numeric/count/result functions feed observation
state; both outcome paths feed the same snapshot/writer; fixtures import only
the module. No interface conflict found.

### Task1 — Demonstrate both defects

Files: controller-tests.ps1, retained-a.json and minimal controller.psm1 historical
functions, at the exact paths in section3.

Interfaces: Assert-P24Near(Actual,Expected,Tolerance,Context);
New-P24Snapshot(State), initially retaining the original failure projection.
The RED state fixture is synthetic and includes PID424242, external_ms3210.25
and two memory samples; none is a recovered A observation.

- [x] Write A01 retained-JSON validation and F05 post-exit preservation regressions.
- [x] Extract the exact512-byte A fixture and verify its historical digest.
- [ ] Run only A01/F05 once and confirm the intended behavioral failures.
  Command: & ./scripts/pe6-4-p2-4-controller-tests.ps1 -Selection Red
  Expected: Decimal guard rejection and lost measured-field assertions, not an
  import, syntax or environment error.

### Task2 — Correct module and complete65 fixtures

Interfaces: four-type binary64 conversion, exact Int32/Int64 counts, fixed-result
validation, fresh attempt record, observation/failure/cleanup updates, shared
snapshot/persistence, admission/consumption and sticky final closure as specified
in sections4–7.

- [ ] Write remaining65-case coverage before correcting affected functions.
- [ ] Implement the smallest shared numeric/state/persistence functions.
- [ ] Create separate blocked entry using those functions; never execute it.
- [ ] Run65-case GREEN within the remaining cumulative allowance.

### Task3 — Verify and review

- [ ] Inspect/parser-check files and test isolation; verify protected paths.
- [ ] Obtain fresh independent correction review with zero genuine execution.
- [ ] Resolve material findings within remaining authorized workload limits.
- [ ] Run final65-case focused verification, diff/whitespace/status checks.
- [ ] Record actual counters/results and close only with direct evidence.
- [ ] Retain original failed pilot and unexecuted R2 proposal.

### Execution-environment preflight

Read-only Get-ExecutionPolicy reports Restricted. All scopes in
Get-ExecutionPolicy -List report Undefined. No policy change was made.
The design expressly prohibits execution-policy changes and requires reporting
an environment-blocked check. The exact approved RED invocation will therefore
be attempted once with normal script loading, without a new PowerShell process,
alternate evaluation mechanism or security override. An environment failure is
not a meaningful TDD RED and will stop correction implementation.

## 13. Actual environment blocker — correction not implemented

The approved normal RED invocation was attempted once in the existing shell:

```text
& ./scripts/pe6-4-p2-4-controller-tests.ps1 -Selection Red
```

Windows refused to load the script before any fixture or module function ran:

```text
File C:\Arthur\Repos\Poker\the-study-poker-engine\scripts\pe6-4-p2-4-controller-tests.ps1
cannot be loaded because running scripts is disabled on this system.
Exception: System.Management.Automation.PSSecurityException
FullyQualifiedErrorId: UnauthorizedAccess
Command exit:1
```

This is **ENVIRONMENT_BLOCKED_NOT_A_TDD_RED**. No defect regression, GREEN result
or controller correction is claimed. The two original Important findings remain
open. R1 is not READY FOR INDEPENDENT REVIEW.

### Files actually prepared

- This record: owner approval, implementation plan and blocker/evidence ledger.
- scripts/pe6-4-p2-4-controller-tests.ps1: only the two intended RED regressions,
  not the completed65-case suite.
- scripts/pe6-4-p2-4-controller.psm1: explicitly labelled minimal historical
  known-fault functions for the approved RED phase, **not corrected code**.
- tests/fixtures/pe6-4-p2-4/retained-a.json: exact512 historical bytes with SHA-256
  a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01.

The blocked genuine-entry artifact has not been created. No production source
or original evidence was changed. Do not import these RED-stage functions for
real execution or mistake the scaffolding for the completed correction.

### Actual accounting and preservation

Supplemental directory: target/pe6-4-p2-4-r1/r1-9ff0471-20261210.
It contains preparation.json,01-red-reserved.json,01-red.txt,
01-red-blocked.json and blocked-summary.json, totaling4409 bytes. No overwrite or
new run identity was used after the blocker.

- Fixture-command invocations consumed:1/4; remaining capacity3, with no reset.
- Selected RED cases:A01/F05; actual cases started/passed/failed:0/0/0.
- Actual validator calls/state updates/assertions:0/0/0.
- Observed blocked-command elapsed:101.8704ms; no fixture execution time claimed.
- Genuine attempts/new boards/Rust mappings/helper invocations:0/0/0/0.
- Task hashes:7 operations/337292 bytes, including failed preparation work.
- Initial metadata assembly failed after3 hashes because this shell's
  Measure-Object did not project a length property from hashtables. Metadata
  entries were changed to PSCustomObject before writing preparation.json; two
  repeated protected-file hashes were charged, not discarded. This was not a
  fixture execution or meaningful RED.
- Two final protected-file hashes confirmed exact original bytes:
  historical P2.4 record c20608f3b4e42a9dbf4966ded4c6f7b661e06fdb83ef1fa530f921dd7d4b73d4;
  Rust helper8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa.
- Static parser checks on the two new PowerShell files found0 errors. Parsing
  is not execution and does not establish either regression or its correction.

R1 section9 explicitly forbids execution-policy/security changes and requires
reporting an environment-blocked check. No policy, environment, permissions or
CI change was made; no alternate script-evaluation mechanism, child PowerShell
process, genuine command or automatic retry was used. Correction implementation
stopped at the missing meaningful RED gate, as the approved plan requires.

Continuation requires a separate explicit owner decision resolving this policy
restriction. A narrowly scoped process-only RemoteSigned exception for R1 fixture
verification is a possible owner decision, not authorization already granted by
“Approve design and implement R1.” User/machine policy would remain unchanged;
no genuine execution would be authorized. It has not been applied.

Final Git comparison to9ff0471 shows no tracked changes. Only the four listed
new files are present; all are unstaged/uncommitted. Final diff/whitespace checks
are recorded with the closing response. No build, ordinary regression, independent
correction review, stage, commit, push, merge, deploy, R2 or P2.5 work occurred.

**PE6.4-P2.4-R1 — BLOCKED BY EXISTING EXECUTION POLICY; CORRECTION INCOMPLETE.**

## 14. Explicit process-only exception and resumed R1 — 2026-12-10

The owner explicitly replied **“Allow process-only RemoteSigned for R1 fixtures.”**
This narrowly supersedes the no-policy-change restriction for PowerShell processes
performing R1 fixture verification only. Use Set-ExecutionPolicy -Scope Process
-ExecutionPolicy RemoteSigned in the existing verification shell; do not change
user/machine policy or launch another PowerShell process. Genuine work remains
prohibited. Historical blocked status above is retained.

Continue the same run ledger: invocation1 remains consumed,0 cases executed.
Invocations2/3/4 are reserved for meaningful RED,65-case GREEN and65-case final;
no automatic extra invocation or budget reset is authorized.

## 15. Executed correction and meaningful RED — 2026-12-10

After the explicit process-only exception, invocation2 ran the two original
behavioral regressions against the extracted known-fault functions. It exited1
with exactly the intended failures, not an import or policy failure:

```text
FAIL A01: Floating mismatch: 42.664211495155065 / 42.6642114951551
FAIL F05: Lost measured external elapsed time after failure
R1_RED cases=2 failed=2 scalar_requests=1 assertions=2 genuine=0 boards=0
```

The A01 diagnostic reproduces the original Decimal type rejection. F05 uses
explicitly synthetic3210.25ms/PID424242/two-sample observations; these are not
recovered measurements of the original pilot. Actual elapsed180.0173ms;
2 cases,1 scalar request,0 updates,2 assertions. Persistent policies unchanged.
Artifacts:02-red-reserved.json,02-red.txt,02-red-result.json in the same ledger.

The corrected module and complete65-case fixture harness then replaced the
RED scaffolding. Exactly the five files in section3 now exist. Original P2.4
evidence and helper were not edited. No production Rust or dependency changed.

### Corrected numeric behavior

Inputs remain untyped until actual runtime-type validation. Double, Decimal,
Int32 and Int64 are accepted within the approved conversion domain. Null,
strings, Boolean, collections, unsupported types, nonfinite operands and unsafe
conversions fail with distinct categories before comparison. Invalid tolerance
is distinct from a finite NumericMismatch. Decimal handling uses the approved
binary64 comparison semantics; it does not promise arbitrary decimal exactness.

Tolerances remain1e-12 percentage points and
32*2.2204460492503131e-16*max(1,abs(expected)) chips/BB. Counts remain exact
Int32/Int64 only, bounded by1712304, with denominator, conservation and player
reversal checks. No coercion, rounding, clipping or wider tolerance was added.
The retained512-byte A passes all eight percentage checks and exact counts,
including calculation_ms2887.8493. No calculation was performed to obtain it.

### Shared observation and persistence behavior

One per-attempt state and snapshot schema now serves successful and failing
paths. Known measurements survive validation, helper, cleanup and persistence
failures. Unavailable observations remain null; launch requested is separate
from actual process creation; first/last sampled memory and observed maxima
are labelled sampling evidence, not full-lifetime peaks. First material failure
stays authoritative, secondary errors are retained and run stoppage is sticky.
Arrays and nested maps are copied so later attempts cannot mutate earlier
snapshots. Consumed slots/reservations are never refunded; durable consumption
read-back is required before launch admission.

Evidence uses CreateNew, UTF-8 bytes, Flush(true) and read-back. Attempt and
report destinations are tried independently; a surviving report can retain a
failed attempt-file write. If both fail, accessible in-memory evidence is kept
without claiming durability. Write failures stop continuation. Closure is
CLOSURE_PENDING/provisional until final checks; a failure record overrides that
candidate. Completed attempt records remain VALIDATED_PENDING_CLOSURE until
run closure. Missing required observations cannot be labelled completed.

The new module's evidence root is restricted to the R1 target subtree. It has
no child-process launching capability. The separate pilot entry begins with an
unconditional throw before imports or effects, with a second unbound-plan
refusal in dormant code. Fixtures never import or execute that entry. Dormant
orchestration received static review only; runtime integration is unverified.

## 16. Actual GREEN and final regression evidence

Only the module/harness fixture paths ran. For each authorized verification
shell, the owner-approved exception used:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy RemoteSigned -Force
& './scripts/pe6-4-p2-4-controller-tests.ps1' -Selection Full -Invocation 3
# Separate final invocation used the same command with -Invocation 4.
```

Output was redirected to03-full.txt/04-full.txt respectively, in the existing
ledger. Both outer commands exited0. CurrentUser and LocalMachine policies
were Undefined before/after; no new PowerShell child process was launched.
A later fresh diagnostic shell again had all policy scopes Undefined (effective
Restricted). No persistent policy change was made.

| Invocation | Result | Cases | Assertions | Scalar calls | State updates | Observed elapsed ms |
|---|---|---:|---:|---:|---:|---:|
|1 normal RED loading | Environment blocked, exit1 |0 |0 |0 |0 |101.8704 |
|2 meaningful RED |2 expected failures, exit1 |2 |2 |1 |0 |180.0173 |
|3 full GREEN |65 passed,0 failed, exit0 |65 |1407 |375 |148 |7235.4345 |
|4 final full |65 passed,0 failed, exit0 |65 |1407 |375 |148 |7183.0625 |

Full-run output in both transcripts lists PASS for every fixed case:
A01; B01–B12; C01–C18; D01–D04; E01–E12; F01–F12; G01–G05; H01.
The corresponding03-result.json and04-result.json agree with the transcripts.
Each reports116202 charged write bytes (excluding its own result record),
1 fixture hash/512 bytes, and zero genuine/boards/mappings/synthetic processes.
No fifth fixture invocation is authorized or attempted.

Coverage is the approved65-case inventory: retained A; four numeric types at
zero/interior/100; invalid operands and tolerances; exact/inside/boundary/outside
comparisons; strict counts and malformed result/time validation; lifecycle
failures before launch, on launch, after PID/memory/exit/JSON/percentage/helper,
cleanup and persistence; failed closure; attempt isolation, conservative
accounting, immutable evidence, and static execution isolation. Lifecycle checks
assert schema completeness and known field values through snapshot and actual
persisted read-back. Invalid edited-output fixtures do not inherit a fabricated
digest. The tests exercise actual exported corrected functions, not copied
arithmetic or copied persistence implementations.

This is fixture verification of controller behavior. It does not establish
process-tree cleanup, real sampling coverage, hard resource enforcement,
Defender disposition or end-to-end genuine CLI integration. No such scenario
was substituted for the approved fixtures.

## 17. Independent review and findings disposition

A fresh independent correction reviewer inspected actual source, original
defects, meaningful RED, full GREEN and persisted failure/closure records.
It executed no module, script, test, build, hash, helper, process or calculation.

Two interim Important findings were corrected before GREEN:

1. A closure candidate could carry a premature success label. Corrected to
   provisional CLOSURE_PENDING with failure precedence; F12 directly checks
   pending closure and subsequent FAILED_STOPPED evidence.
2. Lifecycle fixtures did not assert all retained observation fields. Expanded
   assertions now cover complete schema, earlier measurements, raw retention,
   digests when actually known, errors, helper/cleanup/persistence and isolation.

Read-back of actual F04, F09 and F12 evidence confirmed both fixes. Reviewer
reported0 Critical /0 Important /0 Minor outstanding after GREEN. Original
numeric and observation-loss Important defects are closed only for the R1
correction, supported by meaningful RED and actual passing regressions. Historical
P2.4 remains failed/incomplete. Final evidence/preservation review is recorded
below after its read-only closure.

## 18. Cumulative budgets and preservation

All work, including failed preparation hashes and blocked loading, is charged.

| Resource | Actual or conservative accounting | Approved ceiling |
|---|---:|---:|
| Fixture command invocations |4 |4 |
| Started cases |132 |197 |
| Scalar requests |751 |6304 |
| State updates |296 |6304 |
| Assertions |2816 |50432 |
| Sum of observed verification intervals |14700.3847ms |60000ms |
| Full-run fixture interval maximum |7235.4345ms |15000ms per invocation |
| SHA operations / bytes |11 /450576 |64 /16777216 |
| Scratch files / retained bytes at closing inventory |228 /220429 |8388608 bytes scoped data |
| Four captured transcript bytes combined |4905 |131072 bytes combined |
| Genuine attempts / boards / mappings / helper invocations / synthetic processes |0 /0 /0 /0 /0 |0 each |

Both complete suites enforced per-case32 scalar calls,32 updates and256
assertions. Their charged writes total232404 bytes including failed write
reservations but excluding their own result records. Conservatively adding the
entire220429-byte scratch inventory again gives452833 bytes, below524288 and
the4194304-byte generated-write allowance; this intentionally double-counts
successful files instead of losing failed-write charges or outer artifacts.
The retained report plus transcripts remain below the1MiB retention limit.
The scoped fixture data also includes the512-byte historical input. No directory
reset, identity replacement, attempt deletion or automatic retry occurred.

Final protected-file SHA-256 read-back (two hashes included above):

| Preserved file | Bytes | SHA-256 |
|---|---:|---|
| docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md |99196 |c20608f3b4e42a9dbf4966ded4c6f7b661e06fdb83ef1fa530f921dd7d4b73d4 |
| examples/pe6_4_p2_4_validate.rs |13064 |8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa |

Both match preparation exactly. The A fixture hash remains
a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01,
checked by each full suite. Missing historical timing/memory observations stay
unavailable. The original one genuine consumed attempt is not erased by R1.

## 19. Scope, final status and next approval gate

Final checkpoint remains9ff0471b121ffdf98d1e9bd42c9a51c9fd23376e,
feature/pe6-independent-verification. No tracked baseline change; exactly the
five section3 additions are untracked/unstaged. Git requires the established
command-local safe.directory value in this sandbox; no Git configuration was
changed. Status succeeds with warnings that the sandbox cannot read the user's
global ignore file. No alternative environment investigation was undertaken.

No Rust suite, build, benchmark, ignored workload, helper, solver, CLI calculation,
genuine entry, retired wrapper or security-blocked process command ran. Rust,
production mathematics, Cargo files, toolchain, CI and environment configuration
are unchanged. CI#77 remains historical committed-baseline evidence, not CI for
these uncommitted PowerShell additions. No stage/commit/push/merge/deploy occurred.

The section12 implementation checklist is now fulfilled by the section15–18
evidence; its unchecked design-stage boxes are preserved as chronology. R1
corrects controller behavior only and does not accept or complete P2.4.

Section10 remains a **PROPOSED, UNEXECUTED** fresh R2 six-call A–F plan, not reuse
of the old five unused slots. If later approved/executed in full, lifetime genuine
attempt accounting would be the historical1 plus6 new attempts. Separate owner
authorization must approve the concrete clean committed source/build/run binding,
entry activation, evidence-root binding, finite validation/resource envelope and
execution limitations. Module root restriction and dormant entry plan binding
must be resolved in that separately authorized work. No R2 implementation,
activation or genuine integration verification is claimed here. R2/P2.5 remain
unauthorized; approval of R1 or passing fixtures grants neither.

### Final independent closure and static checks

The independent reviewer read final04-result.json/04-full.txt, source and this
chronological report. It confirmed65/65 final passes and the cumulative totals,
the exact five approved untracked paths, no tracked changes and matching recorded
preservation digests. It did not independently rehash protected files; the
executed preservation read-back is the implementer's evidence in section18.
Final findings: **0 Critical /0 Important /0 Minor outstanding.** No reviewer
workload or edit occurred. Both original controller findings are closed within
R1; no genuine-integration conclusion was substituted for fixture evidence.

Final static parsing of all three new PowerShell files returned0 errors without
loading them. A separate text check found0 trailing-whitespace lines in all five
additions. git diff --check exited0; tracked diff/stat was empty. Because these
files are untracked, the explicit new-file parser/text checks supplement Git's
tracked diff check. Report plus four transcripts were under54KiB at closure,
well below1MiB. Final fresh-shell effective execution policy was Restricted.
No further fixture, hash or genuine execution followed final verification.

**PE6.4-P2.4-R1 — READY FOR INDEPENDENT REVIEW**


