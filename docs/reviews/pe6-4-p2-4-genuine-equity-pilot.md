# PE6.4-P2.4 — Bounded genuine exact-equity pilot

Date: 2026-12-10. Decision owner: Arthur Harutyunyan.

**PROPOSED DESIGN AND FINITE EXECUTION PLAN — awaiting explicit owner approval.**
This preparation executes zero genuine calculations, mappings, tests or builds.
No pilot attempt allowance has been granted or consumed. P2.5 and later remain gated.

## 1. Owner acceptance and verified checkpoint

The P2.4 request explicitly accepts P2.3 at
`5f1255b9208ad298704bf594f102eccac1cf00ae`, following external ChatGPT review
0 Critical/0 Important/0 Minor and successful CI #76 (`48588889127`).
Accepted ordinary evidence is306 passed/0 failed/3 intentionally ignored.
This narrowly supersedes older pending-P2.3 statements. Historical evidence and
approved architectural/mathematical bodies remain unchanged.

Read-only checks confirmed the exact branch `feature/pe6-independent-verification`
and HEAD above, initially clean working tree, and accepted PE3/PE4/PE5/PE6.1/
PE6.2/PE6.3/P1/P2.1/P2.2 ancestry (all ancestor checks exited0).
[PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9) remains
open/unmerged and references the accepted HEAD.
[CI #76](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48588889127)
completed successfully; both existing verification jobs and all relevant steps
succeeded. This is remote baseline evidence, not a new local test run.

Governing context is AGENTS/README, approved PRD/architecture/roadmap, mathematical
specification, accepted ADR-0005–0008, accepted PE6 records, P1 sections14–15,
P2.1–P2.3, and PE3 final/historical oracle/operational evidence. Preserve complete
results, restricted-game applicability, exact counts, explicit provenance limits,
and separate execution/phase approvals.

## 2. Source inspection and approach

- `equity::exact_equity` validates disjoint Combos, streams increasing five-card
  combinations from48 remaining cards, evaluates both players and checks the
  supplied cooperative control before/every board/at complete publication.
  EquityResult construction is private and requires N1712304 and conservation.
- `evaluate_best` validates all cards and compares21 five-card subsets for seven
  cards. The inspected evaluator uses fixed arrays, without a payoff matrix or
  per-board heap allocation. It remains unchanged.
- CLI parsing preserves requested card order, checks four exact cards/overlap,
  rejects genuine debug execution, calls exact_equity once and emits complete
  W/L/T/N plus both percentages and calculation_ms in `--json` mode.
  Its deadline is115 seconds; cancellation uses an unset AtomicBool with no
  interactive signal handler. Failures print human stderr, not typed failure JSON.
- `CanonicalMapping::new(PrivateDeal, &mut StructuralBudget)` is the only
  canonicalizer. P2.2 `ExactOutcomeCounts::new`,
  `CanonicalOutcomeRecord::new(&mapping, counts)` and `for_mapping` provide checked
  association/reversal. `RequestedOutcomes::called_utility(&GameConfig)` uses the
  existing arithmetic-only utility bridge; it does not invoke equity.
- P2.3 IntegrityValidatedSource requires47008 representatives. It cannot represent
  this four-representative subset. No full catalog/source encoding is necessary.
- Existing CLI tests use supplied presentation fixtures and actual help/invalid/
  debug-guard invocations. Accepted306/0/3 remains prior evidence. Cargo has only
  the already accepted SHA dependency; CI ordinary selection is unchanged.

| Option | Advantages | Limitations / disposition |
|---|---|---|
| A: existing release CLI + small arithmetic validator | Existing complete-result/deadline path, six distinct process invocations, no kernel change | Separate extraction, canonical association and evidence accounting needed; recommended. |
| B: new genuine pilot utility | Could combine exact_equity and canonical reporting | New genuine execution path and more review; unnecessary given inspected CLI; reject for this task. |
| Manual arithmetic alone | No Rust helper | Would not exercise the accepted record/reconstruction/utility APIs on newly generated counts; insufficient. |

**Recommend A.** After approval, propose only a developer evidence example
`examples/pe6_4_p2_4_validate.rs`, with no new library API, dependencies, real
equity/evaluator calls, file loader, process launcher, provider or complete-source
claim. It accepts a fixed case ID and supplied integer counts and reports
arithmetic/association checks. Its result cannot attest where those inputs arose;
the captured CLI execution/evidence chain supplies that separate limited evidence.

## 3. Fixed genuine invocations and predeclared identities

Exactly this order, with no substitution/retry/seventh calculation:

| ID | CLI arguments | Canonical tuple / key | Orientation | Orbit / self-reversal |
|---|---|---|---|---|
| A | `--json As Kh Qc Qd` | [40,41,46,51] /1672075 | Exchanged |24 /No |
| B | `--json Ac Kd Qh Qs` | [40,41,46,51] /1672075 | Exchanged |24 /No |
| C | `--json Qc Qd As Kh` | [40,41,46,51] /1672075 | Preserved |24 /No |
| D | `--json As Ah Kc Kd` | [44,45,50,51] /1722473 | Exchanged |12 /No |
| E | `--json As Ks Qh Jh` | [36,40,45,49] /1604442 | Exchanged |24 /No |
| F | `--json As Kh Ah Ks` | [44,49,45,48] /1727759 | Preserved |12 /Yes |

The helper must obtain and compare these through sealed mapping APIs, not a
second canonicalizer or a trusted numeric-key constructor. A→B globally sends
s→c,h→d,c→h,d→s. A/B/C share one identity; D/E/F are distinct from that identity
and one another. Numerical equality between distinct identities is permitted.
All six invoke actual enumeration independently; symmetry never substitutes for
executing B or C. Successful results correspond to four representative records.

### Predeclared integer checks

For every case: N=1712304, checked W+L+T=N, each count integral/nonnegative;
H2=2W+T, V2=2L+T, denominator3424608 and H2+V2=3424608.

- A: W730541,L975909,T5854; H2/V2=1466936/1957672. Exact equality, no rounding tolerance.
- B: exact W/L/T/N equality with newly generated A (also the historical A values).
- C: W975909,L730541,T5854; H2/V2 exchange relative to newly generated A.
- D/E: unknown genuine counts; do not populate expectations from external tables.
  Check completeness, structure, reconstruction and arithmetic only.
- F: measured W=L, H2=V2=N, exact equity1/2, utility0; retain actually observed T.

Only finite floating readouts are accepted. Compare CLI percentages to independently
computed `100*numerator/denominator` using conservative absolute1e-12 percentage
points (several binary64 rounding steps on values<=100). Compare helper chip/BB
readouts to independent rational division within `32*EPS*max(1,abs(expected))`
in the corresponding units; justify using the small bounded conversions here,
not as a solver-scale error bound. Exact integer fractions always decide acceptance.

## 4. Canonical association and exact utility validation

The helper's fixed interface after approval:

```text
<validator-executable> --preflight
<validator-executable> --case A <W> <L> <T> <N>
```

The second form permits only one of A–F, each bound to its fixed requested cards.
Parent extraction passes the exact captured nonnegative integer counts, checked
against both player objects/N before invocation. Reject fractional, negative,
nonfinite, missing or out-of-range JSON/count tokens. No invented EquityResult.

For each case, construct the PrivateDeal/mapping once. For Exchanged orientation
canonical W=requested L; otherwise canonical W=requested W. T never changes.
Use checked u32 conversion, ExactOutcomeCounts and CanonicalOutcomeRecord;
reconstruct via for_mapping and compare W/L/T/N and exact equity numerators.
A/B/C canonical W/T/L must all equal975909/5854/730541. Preserve all three original
raw result identities even though their canonical record is the same.

For S500/1000/1500 with SB50/BB100, use GameConfig with fixed distinct SeatIds0/1,
then RequestedOutcomes::called_utility. Check the returned unreduced numerator
equals `i128(S)*(W-L)` and denominator=N; independently reduce with integer gcd
and compare. BB is the exact negative; BB-unit expectation divides chips by100.
Require finite readouts and compare under section3's narrow representation bounds.

A/B reduced SB chip fractions: −7667750/107019, −15335500/107019,
−23003250/107019 respectively; C is their positive counterpart. F is zero at all
three stacks; actual T remains measured. This is showdown expectation, not action
EV, policy value, exploitability or settled GameState accounting.

The helper has no call to exact_equity/evaluator/CLI/called_showdown_utility; only
the arithmetic-only RequestedOutcomes method. Its source and output are reviewed
and hashed separately. Six supplied-count validations are not six extra calculations.

## 5. Preparation after approval, outside the timed pilot

No command in this section has run during design. Proposed sequence:

1. Implement the helper with focused TDD using historical/synthetic counts only;
   test invalid input, count overflow/conservation, structural expectations,
   orientation, A/B/C fractions, F arithmetic witnesses and strict fixed IDs.
   Synthetic D/E fixtures remain explicitly synthetic. Obtain read-only source
   review before any genuine launch, confirming zero hidden genuine calls.
2. Focused helper tests: at most two executing GREEN test passes (initial RED can
   fail at the missing implementation boundary without any mapping work).
   `cargo test --locked --example pe6_4_p2_4_validate` selects this developer helper
   only; do not add a genuine test or new ordinary CI workload.
3. Build helper once and build existing release CLI once:

```text
cargo build --release --locked --example pe6_4_p2_4_validate --message-format=json-render-diagnostics
cargo build --release --locked --bin equity-calculator --message-format=json-render-diagnostics
```

The diagnostic-format flag only identifies artifacts. Capture compiler JSON and
diagnostics separately; require successful `build-finished` and a unique matching
`compiler-artifact.executable` for each named target, then resolve that actual
absolute path. Never guess PATH, select an unverified old artifact, or use
`cargo run` during the six attempts. Cargo may reuse an up-to-date artifact; retain
its actual `fresh` status and bytes/hash rather than claim forced recompilation.
[Cargo's documented artifact messages](https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages)
provide the executable field. Record compilation/preparation duration separately.

4. Hash resolved executables and helper source. Verify original protected source,
   Cargo files, toolchain/config and HEAD remain accepted; record allowed new
   helper/document paths explicitly. Record compiler/Cargo versions and build
   commands/profile; record any active build flags without changing them. If build
   configuration cannot be identified consistently, stop before attempt A.
5. Run helper `--preflight` once (six mappings) and ordinary current-process memory
   property reads to check availability, without a synthetic child or equity call.
   This confirms API availability, not future child-sampling reliability.
6. Create/write/read-back the durable ledger, six fixed pending entries, approval
   text, identities and evidence paths. Check available size allowance and no
   pre-existing consumed entry. If any prerequisite fails, no genuine launch.

No production math/module, Cargo/dependency, CI or toolchain modification is
proposed. The helper is a developer-only evidence artifact, not an ordinary
production feature/target; focused tests and fmt/locked Clippy/check suffice.
The full306/0/3 ordinary suite is prior accepted evidence and is not repeated.

## 6. Proposed launch mechanism and finite control envelope

One ordinary PowerShell session retains one monotonic Stopwatch and the finite
six-case state. It performs one Start-Process call per listed case, awaiting and
validating it completely before the next. Use the actual absolute executable
resolved above; no name-based process selection, shell-evaluated card input or
working-directory ambiguity. No retained execution .ps1 file, native code,
Job Objects, security-policy change or reusable supervisor is introduced.
Only the small arithmetic helper is a proposed source file.

Exact per-case launch forms (the case-specific evidence directory is absolute):

```powershell
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','As','Kh','Qc','Qd') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/A.stdout.txt" -RedirectStandardError "$evidence/A.stderr.txt"
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','Ac','Kd','Qh','Qs') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/B.stdout.txt" -RedirectStandardError "$evidence/B.stderr.txt"
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','Qc','Qd','As','Kh') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/C.stdout.txt" -RedirectStandardError "$evidence/C.stderr.txt"
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','As','Ah','Kc','Kd') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/D.stdout.txt" -RedirectStandardError "$evidence/D.stderr.txt"
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','As','Ks','Qh','Jh') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/E.stdout.txt" -RedirectStandardError "$evidence/E.stderr.txt"
$p = Start-Process -FilePath $cliExe -ArgumentList @('--json','As','Kh','Ah','Ks') -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput "$evidence/F.stdout.txt" -RedirectStandardError "$evidence/F.stderr.txt"
```

These are six **separate** steps with the checks below between them, not a block
to paste/run without validation. No calculation is launched during preparation.
[Start-Process](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.management/start-process?view=powershell-5.1)
provides a process object and separate output files. The process object from this
launch alone is observed/terminated; never kill by name or search for other jobs.

| Proposed resource | Ceiling and actual mechanism |
|---|---|
| Genuine attempts |6 fixed ledger slots, monotonically consumed before launch; no retry/replacement |
| Boards |1712304/complete call;10273824 overall; failure work conservatively consumes its entire slot |
| Calculation |115s cooperative kernel deadline/call;690s aggregate reserved calculation allowance |
| Pilot wall |720s single Stopwatch from before first slot consumption through final evidence validation/read-back |
| Admission |At least120s wall and115s calculation reservation remain; otherwise do not consume/launch next slot |
| Invocation observation |Poll the launched process at most once per1000ms; stop at120s external invocation or720s total |
| Working data |256MiB scoped acceptance budget; no externally enforced allocation/RSS cap |
| Observed memory |Read WorkingSet64/PeakWorkingSet64 on live process; stop if observed value exceeds256MiB (proposed sampled stop trigger, not a hard cap) |
| Output |8KiB/stdout and8KiB/stderr per call;1MiB cumulative pilot evidence; sampled file lengths, no hard disk/output cap |
| Concurrency / retries |One genuine process at a time /0 |

Reservation accounting charges115 seconds at each consumption and never refunds
that *authorization reservation*, even when actual calculation is faster. Actual
calculation_ms is recorded separately and summed. The720s clock includes launch,
polling, validation, helper invocation, hashes and evidence I/O; compilation and
preflight are excluded and reported separately. Before every new slot, also check
the next fixed ID, prior success/validation, the prepared source identity plus
fresh protected-file Git equality, fresh executable hashes, remaining
output/structural/hash capacities and ledger durability. No reset after a failure.

At kernel deadline, the CLI normally exits nonzero and reports completed-board
count in human stderr; preserve exactly what it reports. It exposes no partial
W/L/T. At an observed limit violation, request ordinary `$p.Kill()` once if still
running, then use bounded WaitForExit calls and record confirmed/nonconfirmed exit.
No indefinite wait or further calculation. A kill request is asynchronous and
not a hard termination guarantee; see [Process.Kill](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.kill?view=netframework-4.8.1).
The inspected CLI has no child launches; no descendant-containment guarantee is
claimed. Session/controller interruption leaves the slot consumed and the pilot
aborted, not resumable; the CLI retains its own cooperative deadline. Ordinary
termination of the specifically launched process is available if needed.

No automatic continuation or relaunch across tool/controller interruptions.
Before another case, require successful exit, complete output and all comparisons,
plus no unresolved evidence-write or resource problem. Any monitoring/termination
failure stops launches and is reported; do not investigate environments/security.

### Resource evidence boundaries requiring owner approval

Memory observations use existing ordinary process properties, not infrastructure.
[PeakWorkingSet64](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.peakworkingset64?view=netframework-4.8.1)
is a process physical-memory high-water observation. Retain last observed live
value, maximum sampled value, sample count and coverage interval. Do not label
it an exact final full-lifetime peak if exit races prevent a final read.
If current-process prerequisite reads fail, stop before A. If required child
observations fail after launch or no live sample is obtained, consume the slot,
retain output and stop; no successful resource certification or next attempt.
An ordinary exit-race final read can retain earlier samples with that limitation
explicitly marked; owner approval must accept this sampled-evidence boundary.

Source inspection identifies only fixed live board/evaluator arrays and bounded
helper records, not a growing board collection. After approval report their
explicit size/capacity estimates separately; conservatively reserve1MiB for those
payloads and16MiB for bounded captured text/parsed objects/control metadata,
below256MiB. This is a planning estimate, excluding process image, runtime,
allocator/stack overhead and compilation; it is not measured process memory.
Observed process memory includes different costs and is reported separately.

Limit checks/kill can occur late because polling, scheduling, a blocked write or
the control session itself can stall. The720s and1MiB targets are monitored
acceptance/planning bounds, not OS hard limits. If exceeded, retain available
evidence and fail/stop. No concealed claim of enforceable hard limits.

## 7. Durable attempt/evidence protocol

Primary durable record: this Markdown file. After approval create an absolute
supplemental directory under ignored `target/pe6-4-p2-4-pilot/` with a fresh
attempt-set identifier bound once to this approval; do not overwrite any existing
set or create a second set to reset consumed authorization. Before
first launch append/read-back this file's approval and six-entry ledger.

Minimum ledger schema:

```text
set-id, approval text/reference, baseline SHA, branch, allowed source differences,
compiler/Cargo/build commands, source manifest hash, CLI/helper paths and hashes,
case ID/cards/order, canonical tuple/key/orientation/orbit/self-reversal,
status, consumed count, calculation reservation, monotonic elapsed,
start/end UTC (informational), process ID/exit, external_ms, calculation_ms,
stdout/stderr paths/lengths/hashes, counts/N, validation/helper output identity,
resource samples/coverage, work known/unknown, failure/stop reason
```

Allowed status progression: Pending→Consumed→CompleteValidated or Failed/Unknown.
Before Start-Process: append `Consumed` with exact inputs/command/hash and current
remaining capacities to this tracked-path record; flush/write/read-back, then
launch. No successful durable consumption means no launch. Incomplete consumption
write, ambiguous crash or lost completion update burns the slot conservatively
and stops the whole set. No rewriting failure as Pending; historical lines remain.
This is conservative operator/ledger control, not a cryptographic one-shot permit.

Output files are fresh and separate. Retain captured stdout/stderr without JSON
pretty-printing or replacing them; SHA256 covers the actual capture-file bytes.
Standard redirection may normalize textual encoding/newlines; distinguish those
captured bytes from an asserted byte-exact native pipe stream. Retain the complete
JSON object and stderr text verbatim/as-captured in fenced blocks here, with
encoding/newline convention and digest/length, so review does not depend solely
on ignored files. If capture cannot be retained/read back unambiguously, stop.

Validate exactly one complete JSON object; method, both original card arrays,
integer counts, both swapped player records, percentages and finite nonnegative
calculation_ms must match the inspected contract. Require exit0 and empty stderr
for success. Unexpected/missing/additional content fails closed. Parent compares
the extracted fields to the raw capture and the validator's exact arguments.
Track each helper output/digest and all cross-case comparisons before next launch.

Source identity includes accepted Git SHA plus current protected-file equality
and SHA256 of a manifest of relevant source/build files, prepared exactly once.
Use ordinal-sorted relative paths with `/`, canonical decimal byte lengths,
lowercase SHA256 and UTF-8 without BOM/LF: one `digest length path\n` line per
file; reject newline/ambiguous paths. This framing describes the small inspected
source set, not a new source-data format.
Cover `src/**/*.rs`, Cargo.toml/Cargo.lock, rust-toolchain.toml and repository-local
Cargo configuration if present, plus the helper separately. At each admission,
recheck HEAD/branch, tracked protected-file Git equality, approved untracked-file
allowlist and exact case/ledger identities. Also compare source/helper bytes
directly with the frozen preparation snapshots (without hashing again), so a
Git-normalized line-ending change cannot silently preserve a stale byte identity.
Reuse the prepared source-manifest
digest; do not rehash every source file. Hash both actual resolved executables
before pilot and before/after each case; stop on any mismatch. Helper source is
fixed after review/build; a changed helper or any new source/config file stops
the set. This is an ordinary trusted-workspace check, not an adversarial file lease.
No executable-byte leases, authentication, signatures or T01 mechanisms are
claimed. Hashes bind recorded bytes; reviewed source/build/execution observations
support only these six generated results, not universal provenance or correctness.

All engine/math files remain accepted. Build outputs/executables are never
committed. Supplemental outputs are not an independent backup; the tracked-path
record retains the decisive outputs, identities, arithmetic and failures.

## 8. Finite non-equity validation budget

No full catalog, complete-source synthetic fixture, compatible-deal scan, matrix,
new independent board oracle, policy evaluation, BR, solver or quality experiment.

| Proposed cumulative task maximum | Ceiling |
|---|---:|
| CanonicalMapping constructions |32,1536 transformations total |
| Expected mapping allocation |6 preflight +6 actual result validations +12 over two helper-test passes +8 failure/negative-test reserve |
| Compatible visits /address checks |0 /0 |
| Count/record construction checks |128 |
| Requested reconstruction checks |128 |
| Called-utility conversions |128 (18 actual for6 cases×3 stacks; others are bounded fixtures) |
| Cryptographic hashes |256, including build/source/output/evidence hashes and helper-test reference work |
| Bytes hashed |256MiB, checked cumulatively before hashing |
| Frozen source snapshot /admission comparison bytes |8MiB maximum snapshot;48MiB across6 direct comparisons |
| Process observation iterations |At most720 across the720s session,1000ms bounded waits |
| Helper result captures |At most6 real-result validations plus1 preflight and2 focused fixture-test outputs |
| Scoped structural/validation data |256MiB total acceptance budget; identified payload planning reserve17MiB |

Each helper process uses StructuralBudget with0 visits and exactly its small
mapping allowance; sum all usage—including failed work—in the parent ledger.
There is no full-catalog API call. Exceeding any budget stops; no implicit reset
or growth. SHA preflight verifies source-file count and executable sizes fit the
256-operation/256MiB allowance for all planned before/after checks; otherwise
stop before A and report. Do not consume the full4096-app upper suggestion when
the concrete32-mapping plan suffices. No candidate-source encoding is selected.

Exact hash allocation (including preparation and failed work):

| Hash scope | Maximum operations |
|---|---:|
| Source/build/helper files once |48 (currently34 src files +3 Cargo/toolchain +1 proposed helper; up to10 local config/identity-file slots) |
| Initial source manifest |1 |
| Initial CLI/helper executables |2 |
| Both executables before/after each of6 cases |24 |
| Raw stdout/stderr files |12 |
| Six helper result captures |6 |
| Preflight result |1 |
| Two focused fixture-test transcripts |2 |
| Two builds' stdout/stderr |4 |
| Immutable completed/failed per-case ledger snapshots |6 |
| Final tracked evidence snapshot |1 |
| Specifically bounded fixture/failure-diagnostic hash reserve |8 |
| **Maximum scheduled operations** |**115**, within256 hard budget ceiling |

Hash bytes must admit `13*(CLI_bytes+helper_bytes) + all_manifested_file_bytes +
all_other_scheduled_hash_input_bytes <=256MiB`, with a conservative10MiB reserve
for the final term checked against actual remaining allowance. Hash counters are
charged before each operation. The115 schedule is not permission to consume the
remaining141 operations on extra experiments. Source manifest is not recalculated
at admissions; protected Git and frozen source-byte equality comparisons do
not add SHA256 operations. Any exceptional hash use must fit the explicit8-slot
diagnostic reserve and byte cap, without genuine retries or unrelated work.

Existing ordinary coverage is separately authorized and retained as306/0/3,
not reexecuted for documentation. Helper fixtures are small arithmetic checks,
not a new ordinary equity workload. If any production/ordinary-target change
becomes necessary, stop for a revised design approval.

## 9. Stop conditions and verification

Stop further genuine launches on the first baseline/build/source/executable or
command mismatch; nonzero exit/cancellation/deadline; incomplete/malformed/missing
output; unexpected N; count/equity/historical/suit/reversal/canonical/self-reversal
mismatch; unsupported floating conversion; insufficient remaining allowance;
observed resource violation; evidence/monitor/write/read-back failure; interrupted
controller or unexpected behavior. Preserve consumed status and available evidence.
No replacement, repair of a failed outcome, changed expectation or automatic retry.

If work is incomplete, retain reported completed-board count only if actually
present; otherwise mark unknown and conservatively charge the full1712304-board
slot. Never infer partial W/L/T or call the kernel again to fill an evidence gap.

After successful six-case execution, retain full original/canonical counts and
three-stack rational utilities; compare all relationships independently of solver
code. Fresh independent source/math/evidence review runs zero extra calculations.
Resolve review issues only within non-execution budget; an extra genuine call
requires a new explicit finite authorization. Internal review does not replace
external review or owner acceptance.

Focused helper checks after approval use TDD, fmt, locked all-target Clippy/check
as applicable, protected-file/CI diff checks, documentation checks and Git status.
No full ordinary suite repetition is planned because accepted algorithms and
ordinary targets do not change. No six-case CI job is added.

## 10. Timing report and interpretation

Record compilation/preparation separately. For each attempted case retain the
CLI's calculation_ms (kernel call only), external launch-to-observed-exit duration,
observation resolution, evidence/helper/hash overhead and total monotonic pilot
elapsed. Difference of external/internal times is observed combined overhead,
not a separately instrumented launch cost. UTC timestamps are informational.

Successful results report N/(calculation_ms/1000), min/max/mean/median/sum of the
six internal durations, corresponding external durations, total pilot wall time
and case variation. Failed/incomplete cases are not fabricated into complete-rate
statistics. The six correctness fixtures are deliberately selected, not a random
representative performance sample. No certified generation rate, completion-time
guarantee, component profiling, P2.5 assessment or solver-quality claim follows.

## 11. Files and owner decisions

This turn creates only this design, recording P2.3 acceptance chronologically.
After explicit approval propose:

- `examples/pe6_4_p2_4_validate.rs`: fixed arithmetic-only evidence helper/tests.
- This record: owner execution approval, six-slot ledger, exact captured results,
  identities, resources, independent review and final status.
- Supplemental ignored `target/pe6-4-p2-4-pilot/<set-id>/` artifacts and build logs.
- Minimal chronological P2.3 acceptance/P2.4 status addenda in README/AGENTS/ADR-0008/
  index/P2.3 record if needed; preserve all historical mathematical bodies.

No production implementation, dependencies, CI selection/platform, environment,
security, OS, toolchain, permissions, hosting or deployment changes.

Owner approval is required for **all** of: architecture A and the helper source/
focused tests; exact six launch commands/order; six consumed-at-launch attempts;
115s/690s/720s timing scopes and admission policy; standard sampled monitoring
and ordinary termination; sampled memory/output thresholds and their limitations;
the durable ledger and capture conventions; finite non-equity budgets. In
particular approve that memory is sampled, capture may normalize text and no
parent-death/process-tree/hard-limit guarantee is provided. If these limitations
are unacceptable, keep execution blocked rather than silently adding infrastructure.

No build, helper implementation or genuine invocation occurs until explicit
approval of this written design and finite execution envelope. P2.4 acceptance,
P2.5 and later work remain separately gated.

## 12. Preparation verification and fresh design review

Read-only Git/source/docs/GitHub and primary API-documentation inspection only.
No tests/builds, dependencies, toolchain/environment changes, mapping/board/equity/
solver workloads, stage/commit/push/merge/deploy. Initial HEAD/branch/working tree
match section1. Fresh design review and final lightweight checks are recorded below.

Fresh read-only `p24_design_review` independently checked source/API compatibility,
the six structural/math expectations, exact fractions, control/ledger design and
resource accounting. Initial review found one Important ambiguity: repeated source
rehashing could exceed256 operations. Sections6–8 now provide the exact115-hash
schedule and frozen-byte source comparisons. Closure review reported
**0 Critical /0 Important /0 Minor** and no material unanswered design questions
beyond the explicit owner decisions. The reviewer ran no workloads or edits.

`git diff --check` and the new-document trailing-whitespace check pass. Only this
new unstaged document is present; accepted source/tests/configuration are unchanged:

```text
?? docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md
```

Branch/HEAD remain the verified accepted checkpoint. No execution approval is
inferred from design review or prior CI. No genuine attempt has been consumed.

**PE6.4-P2.4 — DESIGN PREPARED; GENUINE EXECUTION AWAITS OWNER APPROVAL.**

## 13. Explicit execution approval and implementation ledger — 2026-12-10

The owner explicitly replied **“Approve design and six-call pilot.”** This approves
the design, arithmetic-only helper/preparation and fixed finite six-case envelope,
including its documented sampled controls and limitations. Historical preparation
labels above are retained. P2.5 and later remain unauthorized.

### Focused implementation plan

Required skills: writing-plans, executing-plans, TDD, requesting-code-review and
verification-before-completion. Execute inline on the requested feature branch;
this record retains the plan and progress. No stage/commit/push/merge/deploy.

Goal/architecture/spec: sections2–11 above. Rust helper uses existing public
mapping/count/reconstruction/utility APIs only; no production engine changes.
Review focus: typed count validation before conversion; exact requested/canonical
binding; immutable original raw evidence; consumed-before-launch ledger; cumulative
single-clock/structural/hash limits; no accidental seventh calculation.

- [x] Helper TDD: one missing-boundary RED, minimal helper and bounded six-mapping
  fixture GREEN; negative parsing/conservation/count checks and exact historical
  fractions. At most two GREEN fixture passes and32 total mapping constructions.
- [x] Preparation: fmt/locked Clippy/check, second focused helper pass, unique
  Cargo artifact resolution, release helper/CLI builds once, version/source/byte
  fingerprints, preflight mapping/memory/ledger checks and read-only helper review.
- [ ] Execute A–F sequentially under sections6–9, one slot consumed durably before
  each CLI invocation. Validate each complete result before admitting the next.
- [ ] Retain actual stdout/stderr/identities/timings/resources/utility fractions,
  obtain fresh independent evidence review with zero genuine reruns, final checks.

Stage interfaces: fixed Case→CanonicalMapping→supplied complete counts→canonical
record→requested outcome→three stack utilities. The parent only supplies actual
captured W/L/T/N; the helper cannot generate them. Preflight and helper validations
report48 applications per mapping,0 visits/address checks. Source/CLI paths come
from Cargo artifact messages, never PATH. No conflicts with accepted algorithms.

## 14. Implemented preparation and exact controller review

Helper TDD passed both approved GREEN runs. The first executing fixture failed
at A/S1500 because the predeclared exact fraction -23003250/107019 was labelled
fully reduced; its fully reduced equivalent is -7667750/35673. Independent gcd
arithmetic confirmed equality. Comparison now uses exact cross multiplication;
the approved value is preserved. Total fixture work:13 mappings/624 structural
applications/39 utility conversions, including that failed prefix. One subsequent
release preflight used6 mappings/288 applications and zero utility conversions.
All compatible visits/address checks/genuine attempts remain zero at this point.

Both focused GREEN runs, formatting, locked strict all-target Clippy and locked
all-target check passed. The historical ordinary306/0/3 was not rerun. Release
helper build6529.3809ms; CLI build778.5771ms; both artifact messages fresh=false.
Compiler1.100.1 and Cargo1.100.1 were recorded without environment changes.
Stored build/preflight artifacts reside under ignored target/pe6-4-p2-4-pilot/
p24-5f1255b9-20261210. Helper preflight exited0 in79.7955ms; accessing the returned
Process.Handle before waiting made ExitCode available. Current-process memory
reads succeeded; these are not genuine child measurements.

Independent helper source review:0 Critical/0 Important/0 Minor; no hidden equity
execution. Exact inline controller below is retained as documentation, not an
executable script file. It awaits independent boundary review before launch.

```powershell
$ErrorActionPreference='Stop'
$repo='C:\Arthur\Repos\Poker\the-study-poker-engine'
$baseline='5f1255b9208ad298704bf594f102eccac1cf00ae'
$ev=Join-Path $repo 'target\pe6-4-p2-4-pilot\p24-5f1255b9-20261210'
$report=Join-Path $repo 'docs\reviews\pe6-4-p2-4-genuine-equity-pilot.md'
$utf=New-Object System.Text.UTF8Encoding($false)
$lf=[string][char]10
$fence=([string][char]96)*3
$identity=Get-Content -Raw -LiteralPath (Join-Path $ev 'build-identity.json') | ConvertFrom-Json
$hashCount=0; $hashBytes=0L; $consumed=0; $reserved=0; $polls=0; $helperAttempts=0
$records=New-Object 'System.Collections.Generic.List[object]'
$frozen=@{}; $sourceBytes=0L
function GitRead([string[]]$Arguments) {
  $ErrorActionPreference='Continue'
  $s=@(& git -c ('safe.directory='+$repo.Replace('\','/')) @Arguments 2>$null)
  if($LASTEXITCODE -ne 0){throw "Git failed: $Arguments"}
  return $s
}
function FreshText([string]$Path,[string]$Text) {
  $bytes=$utf.GetBytes($Text)
  $fs=[IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::Read)
  try {$fs.Write($bytes,0,$bytes.Length);$fs.Flush($true)} finally {$fs.Dispose()}
  if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($bytes,[IO.File]::ReadAllBytes($Path))){throw "Readback failed: $Path"}
}
function AppendRecord([string]$Text) {
  $bytes=$utf.GetBytes($Text)
  $fs=[IO.File]::Open($report,[IO.FileMode]::Append,[IO.FileAccess]::Write,[IO.FileShare]::Read)
  try {$fs.Write($bytes,0,$bytes.Length);$fs.Flush($true)} finally {$fs.Dispose()}
  if(-not [IO.File]::ReadAllText($report).EndsWith($Text,[StringComparison]::Ordinal)){throw 'Primary report readback failed'}
}
function HashFile([string]$Path) {
  $length=(Get-Item -LiteralPath $Path).Length
  if($script:hashCount+1 -gt 115 -or $script:hashBytes+$length -gt 268435456){throw 'Hash budget'}
  $script:hashCount++;$script:hashBytes+=$length
  return (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant()
}
function CheckSource {
  if((GitRead @('rev-parse','HEAD')) -ne $baseline){throw 'HEAD changed'}
  if((GitRead @('branch','--show-current')) -ne 'feature/pe6-independent-verification'){throw 'Branch changed'}
  if(@(GitRead @('diff','--name-only','HEAD')).Count -ne 0){throw 'Tracked changes'}
  foreach($line in @(GitRead @('status','--porcelain','--untracked-files=all'))) {
    if($line -notin @('?? docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md','?? examples/pe6_4_p2_4_validate.rs')){throw "Unexpected status: $line"}
  }
  foreach($path in $frozen.Keys) {
    if(-not [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($frozen[$path],[IO.File]::ReadAllBytes((Join-Path $repo $path)))){throw "Source bytes changed: $path"}
  }
}
function CheckOutputBudget {
  $total=(Get-ChildItem -LiteralPath $ev -File | Measure-Object -Property Length -Sum).Sum+(Get-Item -LiteralPath $report).Length
  if($total -gt 1048576){throw "Evidence size exceeded: $total"}
  return [long]$total
}
function CountValue($Value) {
  if(($Value -isnot [int] -and $Value -isnot [long]) -or $Value -lt 0 -or $Value -gt 1712304){throw 'Invalid integer count'}
  return [long]$Value
}
function Near($Actual,[double]$Expected,[double]$Tolerance) {
  if(($Actual -isnot [double] -and $Actual -isnot [int] -and $Actual -isnot [long]) -or [double]::IsNaN([double]$Actual) -or [double]::IsInfinity([double]$Actual) -or [Math]::Abs([double]$Actual-$Expected) -gt $Tolerance){throw "Floating mismatch: $Actual / $Expected"}
}
function Gcd([long]$A,[long]$B) {
  $A=[Math]::Abs($A)
  while($B -ne 0){$r=$A%$B;$A=$B;$B=$r}
  return $A
}
if(Test-Path -LiteralPath (Join-Path $ev 'attempt-set.json')){throw 'Existing attempt set: prohibited replay'}
CheckSource
$paths=@(GitRead @('ls-files','--','src','Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo'))+@('examples/pe6_4_p2_4_validate.rs')
foreach($extra in @('.cargo/config','.cargo/config.toml')){if(Test-Path -LiteralPath (Join-Path $repo $extra)){$paths+=@($extra)}}
$paths=@($paths | Sort-Object -Unique)
if($paths.Count -gt 48){throw 'Source file budget'}
$manifest=''
foreach($path in $paths) {
  if($path -notmatch '^[A-Za-z0-9_./-]+$'){throw 'Unexpected source path'}
  $bytes=[IO.File]::ReadAllBytes((Join-Path $repo $path));$sourceBytes+=$bytes.Length
  if($sourceBytes -gt 8388608){throw 'Frozen source byte budget'}
  $frozen[$path]=$bytes
  $manifest+=(HashFile (Join-Path $repo $path))+' '+$bytes.Length+' '+$path+$lf
}
FreshText (Join-Path $ev 'source-manifest.txt') $manifest
$manifestHash=HashFile (Join-Path $ev 'source-manifest.txt')
$cliHash=HashFile $identity.cli_exe
$helperHash=HashFile $identity.helper_exe
if(13*((Get-Item -LiteralPath $identity.cli_exe).Length+(Get-Item -LiteralPath $identity.helper_exe).Length)+$sourceBytes+10485760 -gt 268435456){throw 'Planned hash byte capacity'}
$prep=@{}
foreach($name in @('helper-green-2.txt','helper-build.stdout.txt','helper-build.stderr.txt','cli-build.stdout.txt','cli-build.stderr.txt','build-identity.json','preflight.stdout.txt','preflight.stderr.txt','memory-preflight.json')){$prep[$name]=HashFile (Join-Path $ev $name)}
$preflight=Get-Content -Raw -LiteralPath (Join-Path $ev 'preflight.stdout.txt') | ConvertFrom-Json
if($preflight.applications -ne 288 -or $preflight.visits -ne 0 -or $preflight.address_checks -ne 0){throw 'Stored preflight mismatch'}
$cases=@(
  @{id='A';cards=@('As','Kh','Qc','Qd');key=1672075;orientation='Exchanged'},
  @{id='B';cards=@('Ac','Kd','Qh','Qs');key=1672075;orientation='Exchanged'},
  @{id='C';cards=@('Qc','Qd','As','Kh');key=1672075;orientation='Preserved'},
  @{id='D';cards=@('As','Ah','Kc','Kd');key=1722473;orientation='Exchanged'},
  @{id='E';cards=@('As','Ks','Qh','Jh');key=1604442;orientation='Exchanged'},
  @{id='F';cards=@('As','Kh','Ah','Ks');key=1727759;orientation='Preserved'}
)
$initial=[ordered]@{set_id='p24-5f1255b9-20261210';approval='Approve design and six-call pilot';baseline=$baseline;branch='feature/pe6-independent-verification';build=$identity;cli_sha256=$cliHash;helper_sha256=$helperHash;manifest_sha256=$manifestHash;source_files=$paths.Count;source_bytes=$sourceBytes;preparation_sha256=$prep;preflight=$preflight;cases=$cases;status='pending';consumed=0;reserved_seconds=0}
$initialJson=$initial|ConvertTo-Json -Depth 20
FreshText (Join-Path $ev 'attempt-set.json') $initialJson
AppendRecord ($lf+$lf+'## 15. Durable six-slot pilot evidence'+$lf+$lf+$fence+'json'+$lf+$initialJson+$lf+$fence+$lf+$lf+'Frozen source manifest (SHA-256, byte length, repository path):'+$lf+$lf+$fence+'text'+$lf+$manifest+$fence+$lf)
$null=CheckOutputBudget
$pilot=[Diagnostics.Stopwatch]::StartNew()
$pilotUtc=[DateTime]::UtcNow.ToString('o')
$p=$null;$failed=$false;$failure=$null;$current=$null;$out=$null;$err=$null;$currentConsumed=$false;$currentLaunched=$false
try {
 foreach($c in $cases) {
  $current=$c.id;$p=$null;$out=$null;$err=$null;$currentConsumed=$false;$currentLaunched=$false
  CheckSource
  if($consumed -ge 6 -or $reserved+115 -gt 690 -or 720-$pilot.Elapsed.TotalSeconds -lt 120){throw 'Insufficient admission capacity'}
  if((HashFile $identity.cli_exe) -ne $cliHash -or (HashFile $identity.helper_exe) -ne $helperHash){throw 'Executable admission hash mismatch'}
  $null=CheckOutputBudget
  $out=Join-Path $ev ($c.id+'.stdout.txt');$err=Join-Path $ev ($c.id+'.stderr.txt')
  $ho=Join-Path $ev ($c.id+'.helper.stdout.txt');$he=Join-Path $ev ($c.id+'.helper.stderr.txt')
  $consumePath=Join-Path $ev ($c.id+'.consumed.json');$resultPath=Join-Path $ev ($c.id+'.result.json')
  foreach($path in @($out,$err,$ho,$he,$consumePath,$resultPath)){if(Test-Path -LiteralPath $path){throw "Existing case evidence: $path"}}
  if(720-$pilot.Elapsed.TotalSeconds -lt 120){throw 'Admission margin exhausted before consumption'}
  $consumed++;$reserved+=115;$currentConsumed=$true
  $consume=[ordered]@{case=$c.id;status='consumed_before_launch';consumed=$consumed;reserved_seconds=$reserved;elapsed_ms=$pilot.Elapsed.TotalMilliseconds;utc=[DateTime]::UtcNow.ToString('o');executable=$identity.cli_exe;arguments=@('--json')+$c.cards;cli_sha256=$cliHash;helper_sha256=$helperHash;stdout=$out;stderr=$err;source_manifest_sha256=$manifestHash}
  $consumeJson=$consume|ConvertTo-Json -Depth 10
  FreshText $consumePath $consumeJson
  AppendRecord ($lf+$lf+'### Case '+$c.id+' — CONSUMED before launch'+$lf+$lf+$fence+'json'+$lf+$consumeJson+$lf+$fence+$lf)
  $samples=0;$maxWorking=0L;$maxPeak=0L;$lastPeak=0L;$firstSample=$null;$lastSample=$null
  if(720-$pilot.Elapsed.TotalSeconds -lt 120){throw 'Admission margin exhausted after durable consumption; no launch'}
  $startUtc=[DateTime]::UtcNow.ToString('o');$invocation=[Diagnostics.Stopwatch]::StartNew()
  $currentLaunched=$true
  $p=Start-Process -FilePath $identity.cli_exe -ArgumentList (@('--json')+$c.cards) -WorkingDirectory $repo -WindowStyle Hidden -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
  $null=$p.Handle
  while(-not $p.HasExited) {
   $polls++
   if($polls -gt 720 -or $pilot.Elapsed.TotalSeconds -ge 720 -or $invocation.Elapsed.TotalSeconds -ge 120){throw 'Observed time/poll limit'}
   $memoryRead=$false
   try {
    $p.Refresh()
    if(-not $p.HasExited){$working=$p.WorkingSet64;$peak=$p.PeakWorkingSet64;$memoryRead=$true}
   } catch {if(-not $p.HasExited -or $samples -eq 0){throw}}
   if($memoryRead) {
    if($working -le 0 -or $peak -le 0){throw 'Invalid live memory observation'}
    $samples++;$sampleAt=$invocation.Elapsed.TotalMilliseconds
    if($null -eq $firstSample){$firstSample=$sampleAt};$lastSample=$sampleAt
    $lastPeak=$peak;$maxWorking=[Math]::Max($maxWorking,$working);$maxPeak=[Math]::Max($maxPeak,$peak)
    if($working -gt 268435456 -or $peak -gt 268435456){throw 'Observed memory threshold'}
   }
   foreach($path in @($out,$err)){if((Get-Item -LiteralPath $path).Length -gt 8192){throw 'Observed output threshold'}}
   $null=CheckOutputBudget
   $null=$p.WaitForExit(1000)
  }
  $externalMs=$invocation.Elapsed.TotalMilliseconds;$endUtc=[DateTime]::UtcNow.ToString('o')
  if(-not $p.WaitForExit(1000) -or $samples -eq 0 -or $p.ExitCode -ne 0 -or $externalMs -gt 120000 -or $pilot.Elapsed.TotalSeconds -ge 720){throw "Invocation incomplete/failure: exit=$($p.ExitCode),samples=$samples"}
  if((HashFile $identity.cli_exe) -ne $cliHash){throw 'CLI post-run hash mismatch'}
  if((Get-Item -LiteralPath $out).Length -gt 8192 -or (Get-Item -LiteralPath $err).Length -ne 0){throw 'Final stream size/stderr failure'}
  $raw=[IO.File]::ReadAllText($out)
  $json=$raw|ConvertFrom-Json
  $keys=@([regex]::Matches($raw,'"([a-z_0-9]+)"\s*:')|ForEach-Object{$_.Groups[1].Value})
  $rootKeys=@('method','player1','player2','total_boards','calculation_ms')
  $playerKeys=@('cards','wins','losses','ties','win_percent','loss_percent','tie_percent','equity_percent')
  if($keys.Count -ne 21){throw 'JSON key count'}
  foreach($key in $rootKeys){if(@($keys|Where-Object{$_ -eq $key}).Count -ne 1){throw "Root key count: $key"}}
  foreach($key in $playerKeys){if(@($keys|Where-Object{$_ -eq $key}).Count -ne 2){throw "Player key count: $key"}}
  foreach($key in $keys){if($key -notin ($rootKeys+$playerKeys)){throw "Unknown JSON key: $key"}}
  if($json.method -ne 'exact_preflop_heads_up_enumeration' -or @($json.player1.cards).Count -ne 2 -or @($json.player2.cards).Count -ne 2 -or ($json.player1.cards -join ' ') -ne ($c.cards[0..1] -join ' ') -or ($json.player2.cards -join ' ') -ne ($c.cards[2..3] -join ' ')){throw 'Method/cards mismatch'}
  $w=CountValue $json.player1.wins;$l=CountValue $json.player1.losses;$t=CountValue $json.player1.ties;$n=CountValue $json.total_boards
  if($n -ne 1712304 -or $w+$l+$t -ne $n -or (CountValue $json.player2.wins) -ne $l -or (CountValue $json.player2.losses) -ne $w -or (CountValue $json.player2.ties) -ne $t){throw 'Count conservation/reversal'}
  Near $json.player1.win_percent (100.0*$w/$n) 1e-12
  Near $json.player1.loss_percent (100.0*$l/$n) 1e-12
  Near $json.player1.tie_percent (100.0*$t/$n) 1e-12
  Near $json.player1.equity_percent (100.0*(2*$w+$t)/(2*$n)) 1e-12
  Near $json.player2.win_percent (100.0*$l/$n) 1e-12
  Near $json.player2.loss_percent (100.0*$w/$n) 1e-12
  Near $json.player2.tie_percent (100.0*$t/$n) 1e-12
  Near $json.player2.equity_percent (100.0*(2*$l+$t)/(2*$n)) 1e-12
  Near $json.calculation_ms ([double]$json.calculation_ms) 0
  if($json.calculation_ms -le 0 -or $json.calculation_ms -gt 115000 -or $json.calculation_ms -gt $externalMs+1){throw 'Internal duration mismatch'}
  if($c.id -eq 'A' -and ($w -ne 730541 -or $l -ne 975909 -or $t -ne 5854)){throw 'Historical A mismatch'}
  if($c.id -eq 'B' -and ($w -ne $records[0].wins -or $l -ne $records[0].losses -or $t -ne $records[0].ties)){throw 'Suit equivalence mismatch'}
  if($c.id -eq 'C' -and ($w -ne $records[0].losses -or $l -ne $records[0].wins -or $t -ne $records[0].ties)){throw 'Genuine reversal mismatch'}
  if($c.id -eq 'F' -and $w -ne $l){throw 'Self reversal mismatch'}
  $helperAttempts++
  $helperArgs=@('--case',$c.id,[string]$w,[string]$l,[string]$t,[string]$n)
  & $identity.helper_exe @helperArgs 1> $ho 2> $he
  if($LASTEXITCODE -ne 0 -or (Get-Item -LiteralPath $he).Length -ne 0 -or (Get-Item -LiteralPath $ho).Length -gt 8192){throw 'Arithmetic helper failure'}
  $validated=Get-Content -Raw -LiteralPath $ho|ConvertFrom-Json
  if(-not $validated.valid -or $validated.classification -ne 'supplied_counts_arithmetic_only' -or $validated.case -ne $c.id -or $validated.key -ne $c.key -or $validated.orientation -ne $c.orientation -or $validated.applications -ne 48 -or $validated.visits -ne 0 -or $validated.address_checks -ne 0 -or $validated.wins -ne $w -or $validated.losses -ne $l -or $validated.ties -ne $t -or $validated.total -ne $n -or @($validated.utilities).Count -ne 3){throw 'Helper association mismatch'}
  if($validated.sb_equity_numerator -ne 2*$w+$t -or $validated.bb_equity_numerator -ne 2*$l+$t -or $validated.equity_denominator -ne 2*$n){throw 'Exact equity fraction'}
  for($i=0;$i -lt 3;$i++) {
   $stack=@(500,1000,1500)[$i];$u=$validated.utilities[$i];$numerator=[long]$stack*($w-$l);$g=Gcd $numerator $n
   if($u.stack -ne $stack -or $u.sb_numerator -ne $numerator -or $u.bb_numerator -ne -$numerator -or $u.denominator -ne $n -or $u.reduced_sb_numerator -ne $numerator/$g -or $u.reduced_denominator -ne $n/$g){throw 'Exact utility fraction'}
   $chips=[double]$numerator/$n;$bb=$chips/100
   Near $u.sb_chips $chips (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips)))
   Near $u.bb_chips (-$chips) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($chips)))
   Near $u.sb_bb $bb (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb)))
   Near $u.bb_bb (-$bb) (32*2.2204460492503131e-16*[Math]::Max(1,[Math]::Abs($bb)))
  }
  if((HashFile $identity.helper_exe) -ne $helperHash){throw 'Helper post-validation hash mismatch'}
  $entry=[ordered]@{case=$c.id;status='complete_validated';cards=$c.cards;wins=$w;losses=$l;ties=$t;total=$n;start_utc=$startUtc;end_utc=$endUtc;pid=$p.Id;exit=$p.ExitCode;external_ms=$externalMs;calculation_ms=$json.calculation_ms;boards_per_second=$n/($json.calculation_ms/1000.0);live_memory_samples=$samples;first_sample_ms=$firstSample;last_sample_ms=$lastSample;maximum_sampled_working_bytes=$maxWorking;maximum_observed_peak_bytes=$maxPeak;last_observed_peak_bytes=$lastPeak;final_full_lifetime_peak_verified=$false;stdout_bytes=(Get-Item -LiteralPath $out).Length;stderr_bytes=(Get-Item -LiteralPath $err).Length;stdout_sha256=(HashFile $out);stderr_sha256=(HashFile $err);helper_stdout_sha256=(HashFile $ho);helper_stderr_bytes=(Get-Item -LiteralPath $he).Length;validation=$validated;pilot_elapsed_ms=$pilot.Elapsed.TotalMilliseconds}
  $entryJson=$entry|ConvertTo-Json -Depth 20
  FreshText $resultPath $entryJson
  $snapshotHash=HashFile $resultPath
  AppendRecord ($lf+$lf+'### Case '+$c.id+' — COMPLETE / VALIDATED'+$lf+$lf+'Captured stdout (captured-file SHA-256 in record; text redirection may normalize encoding/newlines):'+$lf+$lf+$fence+'json'+$lf+$raw+$lf+$fence+$lf+$lf+'Captured stderr: empty.'+$lf+$lf+$fence+'json'+$lf+$entryJson+$lf+$fence+$lf+$lf+'Immutable result snapshot SHA-256: '+$snapshotHash+$lf)
  $records.Add([pscustomobject]$entry)
  Write-Output ('P24_CASE '+$c.id+' '+$w+'/'+$l+'/'+$t+' internal_ms='+$json.calculation_ms+' external_ms='+$externalMs)
  $null=CheckOutputBudget
  if($pilot.Elapsed.TotalSeconds -ge 720){throw 'Pilot evidence time exceeded'}
 }
 if($records.Count -ne 6 -or @($records|ForEach-Object{$_.validation.key}|Sort-Object -Unique).Count -ne 4){throw 'Complete representative count'}
} catch {
 $failed=$true;$failure=$_.Exception.Message
 $cleanup='No live launched process'
 if($null -ne $p) {
  try {if(-not $p.HasExited){$p.Kill();$cleanup='Kill requested; exit confirmed='+$p.WaitForExit(5000)}else{$cleanup='Already exited; exit='+$p.ExitCode}}catch{$cleanup='Cleanup unconfirmed: '+$_.Exception.Message}
 }
 $capture=@{}
 foreach($path in @($out,$err)) {
  if($path -and (Test-Path -LiteralPath $path)){
   $length=(Get-Item -LiteralPath $path).Length
   $capture[$path]=@{bytes=$length;retained_file=$path}
   if($length -le 8192){$capture[$path].text=[IO.File]::ReadAllText($path);$capture[$path].sha256=HashFile $path}
  }
 }
$failureRecord=@{case=$current;current_slot_consumed=$currentConsumed;launch_attempted=$currentLaunched;failure=$failure;cleanup=$cleanup;consumed=$consumed;reserved_seconds=$reserved;captures=$capture;work='No retry. Consumed slots are never refunded; complete board counts only from validated records.'}
 FreshText (Join-Path $ev 'failure.json') ($failureRecord|ConvertTo-Json -Depth 12)
 AppendRecord ($lf+$lf+'### STOPPED — FAILED / INCOMPLETE; NO RESUMPTION'+$lf+$lf+$fence+'json'+$lf+($failureRecord|ConvertTo-Json -Depth 12)+$lf+$fence+$lf)
}
$summary=[ordered]@{status=$(if($failed){'FAILED_STOPPED'}else{'SIX_RESULTS_VALIDATED_CLOSURE_PENDING'});pilot_start_utc=$pilotUtc;pilot_end_utc=[DateTime]::UtcNow.ToString('o');pilot_elapsed_before_final_write_ms=$pilot.Elapsed.TotalMilliseconds;consumed=$consumed;reserved_seconds=$reserved;completed=$records.Count;complete_boards=($records|Measure-Object -Property total -Sum).Sum;calculation_ms_sum=($records|Measure-Object -Property calculation_ms -Sum).Sum;external_ms_sum=($records|Measure-Object -Property external_ms -Sum).Sum;poll_count=$polls;helper_validation_attempts=$helperAttempts;total_mapping_constructions=19+$helperAttempts;total_structural_applications=912+48*$helperAttempts;total_utility_conversions=39+3*$helperAttempts;compatible_visits=0;address_checks=0;source_bytes=$sourceBytes;hash_operations_before_summary_hash=$hashCount;hashed_bytes_before_summary_hash=$hashBytes;failure=$failure;records=@($records.ToArray())}
$summaryJson=$summary|ConvertTo-Json -Depth 25
FreshText (Join-Path $ev 'summary.json') $summaryJson
$summaryHash=HashFile (Join-Path $ev 'summary.json')
AppendRecord ($lf+$lf+'### Pilot closure snapshot'+$lf+$lf+$fence+'json'+$lf+$summaryJson+$lf+$fence+$lf+$lf+'Closure snapshot SHA-256: '+$summaryHash+$lf)
$evidenceBytes=0
try {
 $evidenceBytes=CheckOutputBudget
 if($pilot.Elapsed.TotalMilliseconds -gt 720000){throw 'Final closure exceeded720s'}
 $closure=@{status=$(if($failed){'FAILED_STOPPED'}else{'SIX_COMPLETE_VALIDATED'});observed_before_final_readback_ms=$pilot.Elapsed.TotalMilliseconds;consumed=$consumed;completed=$records.Count;failure=$failure}
 FreshText (Join-Path $ev 'closure.json') ($closure|ConvertTo-Json)
 AppendRecord ($lf+$lf+'### Final closure decision (subject to final size/time readback)'+$lf+$lf+$fence+'json'+$lf+($closure|ConvertTo-Json)+$lf+$fence+$lf)
 $evidenceBytes=CheckOutputBudget
 if($pilot.Elapsed.TotalMilliseconds -gt 720000){throw 'Final readback exceeded720s'}
} catch {
 $failed=$true;$failure='Closure failed; any prior success label superseded: '+$_.Exception.Message
 try {FreshText (Join-Path $ev 'closure-failure.json') (@{status='FAILED_STOPPED';failure=$failure;consumed=$consumed;completed=$records.Count}|ConvertTo-Json)} catch {Write-Output ('P24_CLOSURE_FAILURE_WRITE '+$_.Exception.Message)}
 try {AppendRecord ($lf+$lf+'**FAILED_STOPPED: '+$failure+'. No further calculation authorized.**'+$lf)} catch {Write-Output ('P24_PRIMARY_FAILURE_WRITE '+$_.Exception.Message)}
}
$finalMs=$pilot.Elapsed.TotalMilliseconds
$pilot.Stop()
Write-Output ('P24_FINAL '+(@{status=$(if($failed){'FAILED_STOPPED'}else{'SIX_COMPLETE_VALIDATED'});pilot_wall_ms=$finalMs;evidence_bytes=$evidenceBytes;hash_operations=$hashCount;hashed_bytes=$hashBytes;consumed=$consumed;completed=$records.Count;failure=$failure}|ConvertTo-Json -Compress))
if($failed){exit 1}
```

Static boundary review corrected the emitted CLI method string, memory-threshold
exception scope, final closure failure handling, admission timing and failure
attribution before any launch. Closure review:0 Critical/0 Important/0 Minor.
PowerShell parser check:0 errors. Review ran no workloads. This is static review,
not runtime verification or a hard-resource guarantee. The owner-approved six-call
pilot now proceeds using precisely this inline controller; no retry is authorized.

### Pre-pilot preparation failure and correction

The first controller invocation stopped in its initial CheckSource, before any
source hash, attempt-set creation, pilot Stopwatch, consumed entry or process
launch. Git -c safe.directory=C:\Arthur\Repos\Poker\the-study-poker-engine
rev-parse HEAD exited128: fatal detected dubious ownership. The identical command
with C:/Arthur/Repos/Poker/the-study-poker-engine exited0 with accepted HEAD.
The transient Git argument now uses forward slashes; no persistent configuration
or permission change. Isolated corrected GitRead checks verified HEAD/branch,
no tracked changes and exactly the two intended untracked files. Only the nine
preparation artifacts remained; attempt-set/case outputs/consumption files absent.
No active pilot existed and no genuine slot was consumed. Independent correction
review:0/0/0. This is corrected preparation before initial pilot start, not a
retry or resumption of a consumed genuine calculation. The inline block above
contains the corrected argument. All other boundaries remain intact.


## 15. Durable six-slot pilot evidence

```json
{
    "set_id":  "p24-5f1255b9-20261210",
    "approval":  "Approve design and six-call pilot",
    "baseline":  "5f1255b9208ad298704bf594f102eccac1cf00ae",
    "branch":  "feature/pe6-independent-verification",
    "build":  {
                  "helper_exe":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\examples\\pe6_4_p2_4_validate.exe",
                  "cli_exe":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe",
                  "helper_build_ms":  6529.3809,
                  "cli_build_ms":  778.57710000000009,
                  "helper_fresh":  false,
                  "cli_fresh":  false,
                  "versions":  "rustc 1.100.1 (20ddd0171 2026-11-25)\nbinary: rustc\ncommit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf\ncommit-date: 2026-11-25\nhost: x86_64-pc-windows-msvc\nrelease: 1.100.1\nLLVM version: 23.1.5\ncargo 1.100.1 (3acc79c0c 2026-11-05)",
                  "rustflags":  null,
                  "cargo_encoded_rustflags":  null
              },
    "cli_sha256":  "2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e",
    "helper_sha256":  "8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f",
    "manifest_sha256":  "6872842b978ad0b1ab4cfa5bfeda3b6c33fd9f1ca2404359c745bb0a33254fb3",
    "source_files":  38,
    "source_bytes":  451400,
    "preparation_sha256":  {
                               "helper-build.stdout.txt":  "d6874be312b9aa87e0dc21a328cd92bccf68d8b483c694fe06238c83a3af0223",
                               "preflight.stderr.txt":  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
                               "cli-build.stderr.txt":  "c8ababe9262ed0e7a34809beb0a4033ae77a51579a6bf339905fba825f50a15a",
                               "cli-build.stdout.txt":  "8819680f6805f1f5cfe1e4017c6a0023d82b2fed996679a7a8296c2be048746e",
                               "build-identity.json":  "20977c0e592f575dde4615333a412cc59c955d202db86903795ff81166cad48d",
                               "memory-preflight.json":  "0bf114cdb8798e27d15a759ecd707488ceaa2a10762bc2ebb2d5c45bf4cb04f7",
                               "helper-build.stderr.txt":  "6790e6c7ab02448c8720eb0ade21524c10cf2969ac59a5e6fca793adcc553bca",
                               "helper-green-2.txt":  "496a8993000863456efa20665943b8a9f92171fac747e28b243345d1d1c69497",
                               "preflight.stdout.txt":  "4bc754676adbb45f94468eec964dca614f89f1d325876d3c2f9535a0c5aa3ddf"
                           },
    "preflight":  {
                      "preflight":  true,
                      "cases":  [
                                    {
                                        "case":  "A",
                                        "canonical_tuple":  [
                                                                40,
                                                                41,
                                                                46,
                                                                51
                                                            ],
                                        "key":  1672075,
                                        "orientation":  "Exchanged",
                                        "orbit":  24,
                                        "self_reversing":  false
                                    },
                                    {
                                        "case":  "B",
                                        "canonical_tuple":  [
                                                                40,
                                                                41,
                                                                46,
                                                                51
                                                            ],
                                        "key":  1672075,
                                        "orientation":  "Exchanged",
                                        "orbit":  24,
                                        "self_reversing":  false
                                    },
                                    {
                                        "case":  "C",
                                        "canonical_tuple":  [
                                                                40,
                                                                41,
                                                                46,
                                                                51
                                                            ],
                                        "key":  1672075,
                                        "orientation":  "Preserved",
                                        "orbit":  24,
                                        "self_reversing":  false
                                    },
                                    {
                                        "case":  "D",
                                        "canonical_tuple":  [
                                                                44,
                                                                45,
                                                                50,
                                                                51
                                                            ],
                                        "key":  1722473,
                                        "orientation":  "Exchanged",
                                        "orbit":  12,
                                        "self_reversing":  false
                                    },
                                    {
                                        "case":  "E",
                                        "canonical_tuple":  [
                                                                36,
                                                                40,
                                                                45,
                                                                49
                                                            ],
                                        "key":  1604442,
                                        "orientation":  "Exchanged",
                                        "orbit":  24,
                                        "self_reversing":  false
                                    },
                                    {
                                        "case":  "F",
                                        "canonical_tuple":  [
                                                                44,
                                                                49,
                                                                45,
                                                                48
                                                            ],
                                        "key":  1727759,
                                        "orientation":  "Preserved",
                                        "orbit":  12,
                                        "self_reversing":  true
                                    }
                                ],
                      "applications":  288,
                      "visits":  0,
                      "address_checks":  0
                  },
    "cases":  [
                  {
                      "orientation":  "Exchanged",
                      "key":  1672075,
                      "id":  "A",
                      "cards":  [
                                    "As",
                                    "Kh",
                                    "Qc",
                                    "Qd"
                                ]
                  },
                  {
                      "orientation":  "Exchanged",
                      "key":  1672075,
                      "id":  "B",
                      "cards":  [
                                    "Ac",
                                    "Kd",
                                    "Qh",
                                    "Qs"
                                ]
                  },
                  {
                      "orientation":  "Preserved",
                      "key":  1672075,
                      "id":  "C",
                      "cards":  [
                                    "Qc",
                                    "Qd",
                                    "As",
                                    "Kh"
                                ]
                  },
                  {
                      "orientation":  "Exchanged",
                      "key":  1722473,
                      "id":  "D",
                      "cards":  [
                                    "As",
                                    "Ah",
                                    "Kc",
                                    "Kd"
                                ]
                  },
                  {
                      "orientation":  "Exchanged",
                      "key":  1604442,
                      "id":  "E",
                      "cards":  [
                                    "As",
                                    "Ks",
                                    "Qh",
                                    "Jh"
                                ]
                  },
                  {
                      "orientation":  "Preserved",
                      "key":  1727759,
                      "id":  "F",
                      "cards":  [
                                    "As",
                                    "Kh",
                                    "Ah",
                                    "Ks"
                                ]
                  }
              ],
    "status":  "pending",
    "consumed":  0,
    "reserved_seconds":  0
}
```

Frozen source manifest (SHA-256, byte length, repository path):

```text
db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 2401 Cargo.lock
2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 235 Cargo.toml
8344c24825d88c1c268985bc41bb3fce5fa5dd18f261abe841c30e0ce6f188fa 13064 examples/pe6_4_p2_4_validate.rs
db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d 91 rust-toolchain.toml
9281e37233431f8805ec7174500ef567771d1a5fed5c990b61392f46c656f84e 8412 src/bin/equity-calculator.rs
ce8cfdb56997a423c088e0fa1b4b16b520b82300fd15f16950a58facad9d4054 8800 src/bin/equity-calculator/tests.rs
31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 5525 src/cards.rs
dcdde5a7c7c82d443afc01b99a52f4a20630436f060282cfbce59326944694a6 15333 src/cfr/mod.rs
db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff 11755 src/chance.rs
187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91 6600 src/combos.rs
56f95f47db67d4755c5ac128e801be94f736f480ef65b84022111f18c35c851c 28701 src/equity.rs
d5dfe5d5e861ce04c169712f0210c9d1a65f39a0f1c7214f57eec39d9e742c74 4906 src/evaluator.rs
e34252ff158d3465f0d0c6d2f2c026311e02a6d92c7ce06d46c34af5962a3b2c 24893 src/fixed_policy.rs
86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4 27726 src/game.rs
7faa6e1b68c59d2ead03389df6a1bc0105a26d49de75e4753819cd3a250e79c7 13018 src/game/tests.rs
cd7ac5274e0b21e242f1cb91303c579cf2af17f5675bc57da207b067e3cdfd9d 1390 src/hu_cfr/arithmetic.rs
167b6a0d63451ce14a5db77f5ef8f04a372b6df7f69a339150979f4e0a57dfea 9151 src/hu_cfr/evaluation.rs
2dcf6ad092eb4e2134ba1e1ff1b879407aa9aae706c3607f2bf88febdfb51836 6843 src/hu_cfr/mod.rs
5d94d90b264aa4141a7b3fb8e112df365892b99358980c32f579f6243cfc0e5e 6655 src/hu_cfr/reference.rs
81b0c0ea4dafe6303b91198eb7b8b75609dd52c68260c60c029e0d8e0319c215 20812 src/hu_cfr/results.rs
f0f307a5514bc38189de4af0eb6c72e515bd7f357f2148ffecb9d890ae64fd5e 11341 src/hu_cfr/solver.rs
70196e72ca567b2ff2d0fa0a7551f4bc717e33ea029a2e146fc2c71dbc8f0510 8562 src/information.rs
4685321b81ba80ea3e0639fe53c15718ad6591cebde1b7a510d740ae0831d561 1229 src/kuhn/arithmetic.rs
a8e816672cc07a6aaa318aca558414e9e737724fa203b92eba91f61997a3e556 2219 src/kuhn/direct.rs
8c80a3341f9e8443ea2798fab55e8ca9fa606e10a1382b7b84c57cea3cebd3fc 8271 src/kuhn/mod.rs
09a4bb7a88961fb301d140bb894db0285a112f25af577d286c0ee1383f49ae4d 8936 src/kuhn/solver.rs
051cf6d41fefd7ec6232e6b978548779ba7bde5a9c190ff08277248bd71d728a 4416 src/kuhn/traversal.rs
ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 494 src/lib.rs
0824b20f5e3432c1f335a78fc7ea346cbb393f7fda1e2f3ebd1be35e329b950a 6556 src/matchup_outcomes.rs
81fbc89bf2962ce19496607096f2d10455dd67a4b4e2dbeb0547be465e4383fb 35290 src/matchup_source.rs
e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4 24049 src/matchup_symmetry.rs
3f082cbdca652bd9ab873eab02973a95db9a876ed49ad27bba04772f599b4b06 32365 src/ranges.rs
d00be23104e97208f2024037139a7d393fbb3a9946427fdd2c6e9bd542df1455 9628 src/utility.rs
1679c74e817264d606b4c7ea77da820f78d471d7865bba3ac05bfeb9231a86d9 11492 src/utility/tests.rs
f7c5115e52ed22ab38ed7a4ca2e0460fa80ec61e2acf85bc5a21fd67c9f90176 31311 src/verification/best_response.rs
6976c42a218d78df30c911c536363946b6c1cc9e1a5c6cbe59994ac576befc34 145 src/verification/mod.rs
9adf1b0a72e2a03ff7d4118cb09860ea5e0f4ca8a7bfad53ba4070aa3be8f86b 17958 src/verification/policy_value.rs
ff0738af1b953d7f77873f9bae51d517e0d559faacff2db017642dc68c78cb9f 20827 src/verification/quality.rs
```


### Case A — CONSUMED before launch

```json
{
    "case":  "A",
    "status":  "consumed_before_launch",
    "consumed":  1,
    "reserved_seconds":  115,
    "elapsed_ms":  283.8585,
    "utc":  "2026-12-10T16:45:48.2078558Z",
    "executable":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\release\\equity-calculator.exe",
    "arguments":  [
                      "--json",
                      "As",
                      "Kh",
                      "Qc",
                      "Qd"
                  ],
    "cli_sha256":  "2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e",
    "helper_sha256":  "8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f",
    "stdout":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stdout.txt",
    "stderr":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stderr.txt",
    "source_manifest_sha256":  "6872842b978ad0b1ab4cfa5bfeda3b6c33fd9f1ca2404359c745bb0a33254fb3"
}
```


### STOPPED — FAILED / INCOMPLETE; NO RESUMPTION

```json
{
    "failure":  "Floating mismatch: 42.664211495155065 / 42.6642114951551",
    "captures":  {
                     "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stderr.txt":  {
                                                                                                                                             "retained_file":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stderr.txt",
                                                                                                                                             "sha256":  "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
                                                                                                                                             "bytes":  0,
                                                                                                                                             "text":  ""
                                                                                                                                         },
                     "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stdout.txt":  {
                                                                                                                                             "retained_file":  "C:\\Arthur\\Repos\\Poker\\the-study-poker-engine\\target\\pe6-4-p2-4-pilot\\p24-5f1255b9-20261210\\A.stdout.txt",
                                                                                                                                             "sha256":  "a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01",
                                                                                                                                             "bytes":  512,
                                                                                                                                             "text":  "{\"method\":\"exact_preflop_heads_up_enumeration\",\"player1\":{\"cards\":[\"As\",\"Kh\"],\"wins\":730541,\"losses\":975909,\"ties\":5854,\"win_percent\":42.664211495155065,\"loss_percent\":56.99390995991366,\"tie_percent\":0.3418785449312739,\"equity_percent\":42.8351507676207},\"player2\":{\"cards\":[\"Qc\",\"Qd\"],\"wins\":975909,\"losses\":730541,\"ties\":5854,\"win_percent\":56.99390995991366,\"loss_percent\":42.664211495155065,\"tie_percent\":0.3418785449312739,\"equity_percent\":57.1648492323793},\"total_boards\":1712304,\"calculation_ms\":2887.8493}\n"
                                                                                                                                         }
                 },
    "launch_attempted":  true,
    "reserved_seconds":  115,
    "case":  "A",
    "work":  "No retry. Consumed slots are never refunded; complete board counts only from validated records.",
    "current_slot_consumed":  true,
    "cleanup":  "Already exited; exit=0",
    "consumed":  1
}
```


### Pilot closure snapshot

```json
{
    "status":  "FAILED_STOPPED",
    "pilot_start_utc":  "2026-12-10T16:45:47.9101991Z",
    "pilot_end_utc":  "2026-12-10T16:45:51.3315282Z",
    "pilot_elapsed_before_final_write_ms":  3408.2971000000002,
    "consumed":  1,
    "reserved_seconds":  115,
    "completed":  0,
    "complete_boards":  null,
    "calculation_ms_sum":  null,
    "external_ms_sum":  null,
    "poll_count":  3,
    "helper_validation_attempts":  0,
    "total_mapping_constructions":  19,
    "total_structural_applications":  912,
    "total_utility_conversions":  39,
    "compatible_visits":  0,
    "address_checks":  0,
    "source_bytes":  451400,
    "hash_operations_before_summary_hash":  55,
    "hashed_bytes_before_summary_hash":  1477658,
    "failure":  "Floating mismatch: 42.664211495155065 / 42.6642114951551",
    "records":  [

                ]
}
```

Closure snapshot SHA-256: 5ae3c9144706d1b61dfc2d6fba4d8d885410e248e43c7e19af1b885811696d9c


### Final closure decision (subject to final size/time readback)

```json
{
    "failure":  "Floating mismatch: 42.664211495155065 / 42.6642114951551",
    "status":  "FAILED_STOPPED",
    "completed":  0,
    "observed_before_final_readback_ms":  3445.8052000000002,
    "consumed":  1
}
```


## 16. Post-stop offline A arithmetic evidence — no pilot resumption

The genuine pilot remains FAILED_STOPPED:1 consumed,0 timed-pilot validated records. The following separately timed arithmetic-only validation uses the already captured A counts. It adds zero genuine calls/boards and cannot repair missing process-resource evidence or complete B–F. Eight parsed percentage fields are System.Decimal; converting these finite values for the existing1e-12 comparison gives numeric_difference0 for each. The controller failed its type guard, not the numerical tolerance. The actual inline controller above is retained as executed; it must not be reused.

Original captured A stdout (512 captured-file bytes; SHA-256 a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01):

```json
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Kh"],"wins":730541,"losses":975909,"ties":5854,"win_percent":42.664211495155065,"loss_percent":56.99390995991366,"tie_percent":0.3418785449312739,"equity_percent":42.8351507676207},"player2":{"cards":["Qc","Qd"],"wins":975909,"losses":730541,"ties":5854,"win_percent":56.99390995991366,"loss_percent":42.664211495155065,"tie_percent":0.3418785449312739,"equity_percent":57.1648492323793},"total_boards":1712304,"calculation_ms":2887.8493}

```

Original A stderr:0 bytes, SHA-256 e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.

Separate offline validation record; SHA-256 e5e833b13c151577e9aeff8af20a8287bc3b9946ba4004a1584596e35ff64d33:

```json
{
    "classification":  "POST_STOP_OFFLINE_SUPPLIED_COUNT_VALIDATION_ONLY",
    "pilot_status":  "FAILED_STOPPED_NOT_RESUMED",
    "case":  "A",
    "genuine_calls_added":  0,
    "boards_added":  0,
    "helper_exit":  0,
    "helper_validation_ms":  31.0542,
    "helper_sha256":  "8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f",
    "helper_stdout_sha256":  "6bea61b4f0f856eb9852e9a72bfe2ed788e0956569d7caeef20f90e0e7615544",
    "percentage_probes":  [
                              {
                                  "field":  "win_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player1"
                              },
                              {
                                  "field":  "loss_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player1"
                              },
                              {
                                  "field":  "tie_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player1"
                              },
                              {
                                  "field":  "equity_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player1"
                              },
                              {
                                  "field":  "win_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player2"
                              },
                              {
                                  "field":  "loss_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player2"
                              },
                              {
                                  "field":  "tie_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player2"
                              },
                              {
                                  "field":  "equity_percent",
                                  "numeric_difference":  0,
                                  "parsed_type":  "System.Decimal",
                                  "tolerance":  1E-12,
                                  "role":  "player2"
                              }
                          ],
    "validation":  {
                       "case":  "A",
                       "canonical_tuple":  [
                                               40,
                                               41,
                                               46,
                                               51
                                           ],
                       "key":  1672075,
                       "orientation":  "Exchanged",
                       "orbit":  24,
                       "self_reversing":  false,
                       "classification":  "supplied_counts_arithmetic_only",
                       "valid":  true,
                       "wins":  730541,
                       "losses":  975909,
                       "ties":  5854,
                       "total":  1712304,
                       "canonical_wins":  975909,
                       "canonical_losses":  730541,
                       "canonical_ties":  5854,
                       "sb_equity_numerator":  1466936,
                       "bb_equity_numerator":  1957672,
                       "equity_denominator":  3424608,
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
                                     ],
                       "applications":  48,
                       "visits":  0,
                       "address_checks":  0
                   },
    "scoped_work":  {
                        "structural_applications":  48,
                        "mapping_constructions":  1,
                        "utility_conversions":  3,
                        "address_checks":  0,
                        "compatible_visits":  0
                    },
    "cumulative_work":  {
                            "structural_applications":  960,
                            "mapping_constructions":  20,
                            "utility_conversions":  42
                        },
    "limitations":  "Offline checks do not change the aborted pilot, recover unretained process samples/invocation timing or verify B-F."
}
```


## 17. Actual stopped-pilot disposition and independent review

**PE6.4-P2.4 — FAILED / INCOMPLETE. NOT READY FOR INDEPENDENT ACCEPTANCE.**

The owner-approved six-call envelope was not completed. One genuine attempt was
consumed and launched; no retry, replacement, B–F calculation or new genuine
work followed the stop. The remaining five slots do not authorize continuation
of this aborted pilot. A new finite execution decision is required.

### Checkpoint and actual changes

Accepted HEAD5f1255b9208ad298704bf594f102eccac1cf00ae; branch
feature/pe6-independent-verification. PR#9 open/unmerged and successful CI#76
(run48588889127, both existing jobs) were verified during preparation. These are
remote baseline evidence, not a CI run on these uncommitted changes. Prior ordinary
306/0/3 remains historical. No production algorithm, dependency, Cargo configuration,
toolchain, CI, security setting or other application was changed.

Only new files: this review record and examples/pe6_4_p2_4_validate.rs.
They remain unstaged/uncommitted. Supplemental target artifacts remain ignored.
P2.3 owner acceptance is recorded chronologically in sections1/13; P2.4 acceptance,
P2.5 and all later work remain gated.

### Actual six-slot outcome table

| Case | Actual genuine W / L / T / N | Execution and validation disposition | Canonical association |
|---|---|---|---|
| A: As Kh / Qc Qd | 730541 / 975909 / 5854 / 1712304 | Consumed; CLI exit0; controller FAILED_STOPPED at first percentage type guard; separate offline arithmetic validation passed | [40,41,46,51], key1672075, Exchanged, orbit24, not self-reversing |
| B: Ac Kd / Qh Qs | Not generated | Never consumed or launched; aborted | Predeclared identity only; no genuine record |
| C: Qc Qd / As Kh | Not generated | Never consumed or launched; aborted | Predeclared identity only; no genuine record |
| D: As Ah / Kc Kd | Not generated | Never consumed or launched; aborted | Predeclared identity only; no genuine record |
| E: As Ks / Qh Jh | Not generated | Never consumed or launched; aborted | Predeclared identity only; no genuine record |
| F: As Kh / Ah Ks | Not generated | Never consumed or launched; aborted | Predeclared identity only; no genuine record |

The controller summary's completed=0 and null complete_boards/calculation/external
sums describe its empty collection of fully validated timed-pilot records.
They do not mean no calculation ran. A's raw CLI output reports a complete
1712304-board result and calculation_ms2887.8493. Distinguish that measured
calculation from the failed overall verification.

### Verified mathematical observations and limits

A exactly reproduces historical W730541/L975909/T5854. Count conservation,
both players' reversed counts, schema and cards passed before the stop; the
post-stop arithmetic check independently confirms all eight displayed percentages
within1e-12 percentage points (actual converted differences0). Exact SB/BB equity
is1466936/3424608 and1957672/3424608.

The unchanged arithmetic-only helper subsequently validated A's sealed mapping,
canonical W975909/L730541/T5854 and requested-orientation reconstruction, plus
all three called-utility conversions. SB fractions at S500/1000/1500 are
-7667750/107019, -15335500/107019 and -7667750/35673; BB signs reverse.
The last equals the predeclared -23003250/107019 exactly. Actual blind division
remains100. Section16 retains all exact numerators/denominators and float readouts.
This is showdown expectation, not strategic EV or a solve.

Only one genuine canonical representative is evidenced, not four. Global suit
invariance, genuine reversal, D/E outcomes and genuine F self-reversal remain
unverified in this pilot. Synthetic fixtures and historical expectations do not
substitute for those missing calculations. No complete catalog, encoded source,
source padding or complete-source validator execution occurred.

### Actual timing, resources and evidence custody

- Approved6 attempts; consumed1, launched1, remaining calls not run, retries0.
  Calculation reservation115/690s remains consumed with no refund.
- A reports1712304 complete boards, internal2887.8493ms; approximately592933.99
  boards/s for this single call. No six-case throughput, sustained generation
  rate, min/max/mean/median or future feasibility estimate is supported.
- Single pilot Stopwatch through final closure/readback:3458.0388ms, below720s.
  Preparation/builds and31.0542ms offline helper verification are separate.
  A's independently measured external invocation duration was not retained by
  the failure handler and is **unavailable**; do not equate it to pilot wall time
  or calculation_ms or infer launch overhead.
- Three process polls were recorded. Numeric live-working/observed-peak values,
  sample count/coverage, PID and actual start/end timestamps were not retained
  in failure evidence. Do not reconstruct or certify them from the poll count.
  No measured process-memory acceptance is claimed. The17MiB scoped payload/
  capture estimate is only a planning estimate;256MiB remains a sampled threshold,
  not a proven hard memory limit. No hard time/output/process-tree or parent-death
  guarantee was added.
- A stdout512 bytes, stderr0; the original raw output and SHA-256 are retained in
  sections15/16. Redirected captured-file bytes may normalize encoding/newlines.
  Offline helper output2518 bytes; its31.0542ms/exit0 record is explicitly outside
  the aborted pilot.
- Cumulative non-equity work including failed fixture work, both GREEN fixtures,
  release preflight and the one post-stop A helper validation:20 mappings,
  960 structural applications,42 utility conversions;0 compatible visits,
  0 address checks,0 complete-catalog/source-encoding/solver traversals.
  This remains below32 mappings/1536 applications/128 conversion checks.
- Source manifest covers38 files/451400 bytes. CLI SHA-256:
  2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e.
  Helper SHA-256:
  8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f.
  Manifest SHA-256:
  6872842b978ad0b1ab4cfa5bfeda3b6c33fd9f1ca2404359c745bb0a33254fb3.
  Section15 retains per-file source hashes/lengths and exact build/version metadata.
- Controller used56 hashes/1478533 bytes. Offline helper pre/post executable and
  output hashes added3 operations/419286 bytes; offline record hash added1/8037.
  Thus60 hashes/1905856 bytes precede one final document digest. Final accounting
  adds that one document length, remaining below115/256MiB. No digest authenticates
  generation or replaces the retained execution path.
- Primary intended repository evidence is this uncommitted Markdown file; raw
  stdout, consumed/failure/closure records, exact source manifest, build identity,
  offline arithmetic record and hashes are retained here for review without the
  ignored artifacts. The ignored directory is supplemental, not independent
  backup. No commit, external recoverability or authenticated provenance is claimed.

### Fresh independent post-stop review

A fresh reviewer independently examined the request/design, accepted CLI and
helper source, ledger, build identity, raw A output and failed closure, without
running any workload, helper, mapping, hash, build, test or genuine calculation.
Disposition: **0 Critical /2 Important /0 Minor**.

1. **Important — valid Decimal values rejected by controller.** Windows PowerShell
   ConvertFrom-Json produced System.Decimal for the percentage fields; Near only
   permits double/int/long and fails before testing the tolerance. Its generic
   error misleadingly suggests numerical disagreement. The actual eight-field
   data probe establishes this type issue; it is not a poker-result mismatch.
2. **Important — failed-attempt runtime observations not durably retained.**
   The handler saved raw streams and confirmed exit0, but dropped already measured
   invocation time/PID/timestamps/live-memory observations. They cannot be reliably
   recovered. This is a material evidence gap and prevents resource acceptance.

Both findings remain open for any future controller use. The historical inline
controller is retained as executed, not silently corrected after failure.
No repeat calculation was used to conceal either finding. Independent arithmetic
confirmed A's count conservation, exact equity/canonical orientation and all three
exact utility fractions. Internal review does not replace external owner review.

### Smallest next action — PROPOSED, not execution authorization

Prepare a narrow non-executing correction: accept explicitly supported finite
Decimal readouts alongside existing numeric types without accepting strings,
Booleans, NaN/infinity or weakened tolerances; distinguish type and numerical
errors. Initialize failure-safe observation fields before launch and persist all
available PID/timestamps/external-time/memory/output observations in every failure
record, labelling unavailable fields explicitly.

Use retained/synthetic JSON fixtures to test Decimal and other supported parsed
types, malformed fields, tolerance boundaries and failure-record completeness
without running equity or synthetic process trees. Keep original source/executable
identity, durable conservative consumption, finite budgets and fail-closed checks.
Obtain independent correction review. No production mathematics needs changing.

Then seek a separate explicit owner decision approving a new concrete finite
execution allowance and handling of the consumed A slot. Do not assume this
approval permits remaining B–F, repeating A, creating another attempt set or
reusing the prior ledger. Corrected evidence handling cannot retrospectively
recover this attempt's missing measurements. All required six-case and resource
criteria must actually succeed before READY can be claimed.

No further genuine calculation, P2.5 work, staging, commit, push, merge or deploy
is authorized by this failed result or these proposals.

### Closing verification and final Git status

Focused post-stop independent closure review found no new inconsistencies in
sections16–17 or the offline artifact. Both Important findings remain open.
The reviewer confirmed20/960/42 non-equity accounting and60/1905856 pre-document
hash accounting, with no workload execution.

Final cargo fmt --all -- --check, git diff --check and explicit new-file
trailing-whitespace checks passed. Earlier locked strict all-target Clippy/check,
two GREEN helper fixtures and both release builds passed before genuine execution;
the helper source was not changed afterward. No ordinary306/0/3 rerun occurred.
The final Git checks retain accepted HEAD and feature branch; no tracked changes:

```text
?? docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md
?? examples/pe6_4_p2_4_validate.rs
```

Git emitted its known read-only warning that the sandbox cannot access the user's
global ignore file. Commands exited0; explicit untracked-files=all shows the two
expected files. No Git configuration or permissions were changed.

Final document digest/actual byte lengths are reported separately after this
record is closed, avoiding a circular self-digest. With that digest the actual
count is61 and hashed bytes1905856 plus this document's final byte length; below
the approved finite limits. Supplemental bytes remain82523. Resource evidence
missing at failure remains missing. No additional genuine call was made.

**Final: PE6.4-P2.4 FAILED / INCOMPLETE;1 genuine attempt consumed; B–F unrun.**
