# PE3 acceptance preparation

Original review: 2026-12-07, source `8030782a51364bfdf2fa4dc639ea794a23f7051e`.

## PE3 final owner acceptance - 2026-12-07

Arthur Harutyunyan explicitly accepted scoped PE3 after independent review;
PR #5 was merged at `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`.
The [dated acceptance record](pe3-final-acceptance.md#pe3-cli-owner-acceptance-and-developer-utility---2026-12-07)
closes row 58 separately, preserving the R5 and earlier snapshots below. Accepted
mathematics, D01-D04 and the one-opponent range execution ceiling are unchanged.
The separately authorized developer CLI follows PE3, requires its own review and
owner acceptance, and does not start PE4. Its manual release-only one-matchup
policy is recorded in that section; historical pending final-acceptance text below
describes the earlier checkpoints.

## PE3-R5 final pending-acceptance status - 2026-12-07

Reviewed committed baseline `6029c26fc43b913aaf45c345587068b0aa4c3881` on
`feature/pe3-heads-up-equity`. Implementation and verification are complete within
the approved PE3 preflop HU scope and one-compatible-positive-opponent ceiling.
The [current 61-ID assessment](pe3-final-acceptance.md#pe3-r5-current-checkpoint-assessment---2026-12-07)
is authoritative for the scoped recommendation; historical totals below remain
historical. Final acceptance still requires external independent review of
committed final changes, applicable successful CI and Arthur's explicit approval.
PR #5 is open/unmerged with matching head; baseline CI 47861015791 completed
successfully on both existing platforms. No R3 calculation or R4 measurement
was repeated in R5.

The owner accepts D01 representative observations on their distinct clocks,
D02's targeted component results with their limitations, and D03 uncached
operation within this scope. The [R5 D04 policy](pe3-operational-acceptance-decisions.md#pe3-r5-final-scoped-operational-dispositions---2026-12-07)
names Arthur as custodian, uses existing repository storage/access with lifetime
retention and makes an independent backup optional. Earlier backup/retention
proposals below describe their historical checkpoints, not remaining blockers.
D04 read-back verified 37 committed files and four matching GitHub records,
material transcripts, historical sources and internal link paths independently
of local edits; details and object IDs are retained in the final assessment.
D04 is recommended satisfied under this revised policy, not proof of external
artifact or disaster recoverability. New acceptance edits await authorized commit.

The following R3/R4 evidence remains unchanged: actual source/fixture/output,
independent ratios and counts, 4.669882800-second direct request, six bounded
component timings, workload counts, hashes and limitations. One-opponent public
execution and synthetic multi-opponent arithmetic remain distinct. PE4 is the
next implementation phase only after final PE3 acceptance and separate explicit
authorization; no staging, commit, push, merge or later phase is authorized here.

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
The cleanup-era pending public-range verification now has the narrowly scoped
PE3-R3 result below. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## PE3-R3 genuine public-range result - 2026-12-07

**COMPLETED.** One selected genuine public API test passed under the
[explicit owner-approved policy exception and D01 mapping](pe3-operational-acceptance-decisions.md#pe3-r3-scoped-owner-approval---2026-12-07),
recorded before execution. Source: `5b84251819c7a3f35ff49174fe6fdce45d9ad108`,
branch `feature/pe3-heads-up-equity`. Preflight was clean; the only modification
before invocation was the approved operational decision record. Production and
test source matched the committed baseline throughout.

Test: `genuine_public_range_equity_matches_independent_candidate_b` in
`tests/range_equity.rs`. Hero As Kh; source range Qc Qd:3.0, As Ac:10.0,
2c 3d:0.0. Assertions confirmed unchanged source weights, blocker removal of
As Ac, zero-weight exclusion and sole conditioned entry Qc Qd with probability
1.0. The genuine API was called once, with maximum one exact matchup.

Independent expectation: [Task 5C2 full oracle](pe3-task5c2-full-oracle-result.md),
source `759cb6850b6fa20ac5fe195feca5b3236f7417f5`, attempt
`c83e3eca68ca52432911624b1bd92d4f`, Candidate B oriented As Kh versus Qc Qd.
Its historical W=730541, L=975909, T=5854, N=1712304 give H2=1466936,
V2=1957672 and denominator 3424608. With conditioned probability one, those
independent ratios are the expected aggregate. No reference calculation was rerun.
The public range result exposes aggregate equity and matchup counts, **not a new
W/L/T census**.

Exact Cargo command (invoked through the existing per-user Cargo executable in
PowerShell, `& "$env:USERPROFILE\.cargo\bin\cargo.exe"`):

```text
cargo test --release --locked --test range_equity genuine_public_range_equity_matches_independent_candidate_b -- --ignored --exact --nocapture --test-threads=1
```

Recorded orchestration start: `2026-12-07 15:02:31 UTC` (19:02:31 Asia/Yerevan).
Existing compiler: rustc 1.100.1 (20ddd0171, 2026-11-25), host
`x86_64-pc-windows-msvc`, LLVM 23.1.5; Cargo 1.100.1 (3acc79c0c, 2026-11-05).
Release target had already compiled successfully during the NOT STARTED preflight;
this invocation reused the prepared target.

Captured execution output:

```text
    Finished `release` profile [optimized] target(s) in 0.08s
     Running tests\range_equity.rs (target\release\build\study-poker-engine/e6776911fa605b7f\out\range_equity-e6776911fa605b7f.exe)

running 1 test
test genuine_public_range_equity_matches_independent_candidate_b ... PE3_PUBLIC_RANGE_COMPLETE hero=As_Kh opponent=Qc_Qd compatible=1 completed=1 hero_equity=0.42835150767620706 villain_equity=0.57164849232379300 proposed_request_seconds=4.669882800 d01_mapping=UNAPPROVED
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 4.70s
```

| Check | Observed result |
|---|---|
| Execution exit status | 0 |
| Compatible positive opponents / completed exact matchups | 1 / 1 |
| Hero aggregate | 0.42835150767620706 |
| Independent Hero expectation | 1466936/3424608, f64 0.42835150767620706 |
| Opponent aggregate | 0.57164849232379300 |
| Independent opponent expectation | 1957672/3424608, f64 0.57164849232379300 |
| Absolute Hero / opponent differences from independent f64 expectations | 0.0 / 0.0 |
| Absolute conservation difference from 1.0 | 0.0 |
| Existing absolute numerical tolerance | 1e-12, unchanged |
| Direct request duration / approved D01 maximum | 4.669882800 s / 20 s |
| Attempts / retries under this authorization | 1 / 0; authorization consumed |

All prepared assertions passed: range construction/conditioning, normalized mass,
one complete matchup, finite bounded shares, independent expectations, conservation
and return before the 115-second cooperative deadline. No other genuine test,
benchmark, retired path, repeated timing or oracle execution occurred. The earlier
PE3-R3 preflight remains **NOT STARTED**, attempts 0/retries 0; it was not a failed
calculation and is not retroactively reclassified.

**D01: met for this single representative public request.** The unchanged literal
`d01_mapping=UNAPPROVED` and `proposed_request_seconds` labels predate the explicit
owner approval recorded before invocation. The approved direct clock includes
input construction/validation through API return; it excludes process startup/exit,
assertions, output and cleanup. It is not equivalent to historical supervised time.
The 4.70-second harness duration and 5.3926559-second execution-tool wall time are
different clocks, not substitute D01 measurements. One observation proves no
percentile, universal latency guarantee or other representative request's D01 result.

Actual controls were standard release Rust testing, exact test selection, one test
thread, one request/one-matchup ceiling, existing cancellation interface and
115-second cooperative deadline, complete-only assertions and no retry. No
external hard termination, memory or output cap was enforced or claimed. Process
memory, resource peaks and process-output byte volume were not measured; these
unavailable observations are not inferred from success. The owner's narrow
exception supersedes those prerequisites only for this fixture.

This establishes genuine integration for this conditioned one-opponent fixture,
not genuine multi-opponent range aggregation or unrestricted execution. D02
component profiling, D03 final conditional uncached disposition, D04 custody,
retention/recoverability and final PE3 acceptance remain open. The evidence is
retained locally in these existing tracked documents; no commit, archive, backup
or recovery verification is claimed. PE3-R4, merge and PE4 remain unauthorized.

### Post-execution ordinary verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine diff --check
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --short
```

The ordinary suite passed, exit 0: **108 passed, 0 failed, 2 ignored**. Both the
genuine public-range test and existing evaluator benchmark remained ignored;
the census passed. Formatting, Clippy, all-target compilation and whitespace
checks passed, exit 0. Source/tests, public contracts, Cargo/toolchain files,
CI, mathematical specification, accepted ADRs and approved product documents
have no diff. Only the operational decision record, this evidence record and
the active PE3 plan's status/decision cross-references changed. No paths are staged.
Remote CI for this documentation diff has not been independently verified.

Independent read-only review `/root/pe3_r3_actual_result_review` found
**Critical 0 / Important 0 / Minor 0**. It checked the actual three-document diff,
retained output, independent expectations, scope and controls; it ran no calculation
or test. Execution chronology and command outcomes were reviewed from the retained
evidence, not independently reproduced. External ChatGPT/GitHub review and owner
acceptance remain required; this recommendation does not accept PE3.

## Preserved historical acceptance evidence

The [original audit](pe3-final-acceptance.md), [5E1 READY hardening](pe3-task5e1-ready-hardening.md),
[5E3 reverse result](pe3-task5e3-reversed-b-result.md),
[5F1 public-range preparation](pe3-task5f1-public-range-harness.md) and
[5F2 NOT STARTED result](pe3-task5f2-public-range-result.md) retain the evidence.
The following counts are **historical evidence, not certification of the cleaned
implementation**. Operational decisions have since been approved as recorded in
[the owner decision update](pe3-owner-decisions-and-security-update.md).

### Count reconciliation

| View | Satisfied | Partial | Outstanding | Not applicable | Meaning |
|---|---:|---:|---:|---:|---|
| Original audit | 48 | 6 | 2 | 5 | Historical 61-row baseline |
| Reconciled historical evidence | 50 | 5 | 1 | 5 | Only row 16 OUTSTANDING -> SATISFIED and row 42 PARTIAL -> SATISFIED |
| Fully current-checkpoint certification | Undetermined | Undetermined | Undetermined | Undetermined | Scoped PE3-R3 runtime evidence does not supply full checkpoint or fresh CI certification |

The second row totals 61 and retains the original IDs and bounded evidence
meaning. All other original row classifications carry forward in that historical
view; it does not silently add new requirements or declare current operational
readiness. Row 56 cites historical CI run 47439542716 and its earlier synthetic
merge checkout, not HEAD 8030782a51364bfdf2fa4dc639ea794a23f7051e.
Current-head Windows/Linux CI and PR state were not assessed. Thus 49 other
satisfied rows plus that historical CI row explain the 50; **50 is not a claim
that all 50 have fresh current-head verification**. A reliable fully current
acceptance tally remains undetermined pending the final audit and current evidence.

### Documented closures

**Row 16:** Task 5E3 records one actual completed Qc Qd versus As Kh calculation,
source 8e4d04a8cf2a6dcb92828abc442460ae3806804f, attempt
eb99b68298b28766705513b83bebb91b. W=975909, L=730541, T=5854, N=1712304,
H2=1957672, V2=1466936. These exchange original B's W/L and doubled numerators
while retaining T/N. Actual completion was validated before historical comparison;
the separate result review passed. This meets the bounded swap requirement.
No new reverse run or independent reverse oracle is needed to close that row.

**Row 42:** Task 5E1 documents strict PID/nonce/selected-entry framing, unique
terminated READY, refusal of malformed/duplicate records, START prevention,
final capture revalidation, test-first regressions and synthetic smoke evidence.
Its final review records no outstanding findings. Task 5F1 preserves the parser
and extends selected-child binding for the range entry; static source agrees.
This closes the original parser gap. The later wrapper gate is now superseded by the owner directive.


### D01 representative evidence consolidation - PE3-R4

Reused observations only; no full calculation or PE3-R3 timing was repeated.
All observations used the existing native Windows release environment recorded
in their linked evidence. The adopted 20-second criterion is compared against
each record's applicable original clock, without changing that clock or claiming
that the criterion was predeclared for the earlier December 4 measurements.

| Workload / evidence | Source revision | Kernel seconds (K) | Supervised milliseconds (S) | Direct seconds (R) | Criterion assessment / limitation |
|---|---|---:|---:|---:|---|
| [A1: Ac Ad / Ah As](pe3-task4b2-a1-evidence.md) | `a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863` | 10.476974 | 10587 | N/A | S < 20 s; one measured process run |
| [A2: same orientation](pe3-task4b2-a2-evidence.md) | `1d7f85be2a4162a77dc541baf4c06a551d92e2c1` | 5.3753623 | 5431 | N/A | S < 20 s; repeated counts, not stable timing proof |
| [B1: As Kh / Qc Qd](pe3-task4b2-b1-evidence.md) | `1b9b0f5f055acbe3d4d749badaf840d560c19b95` | 6.8079724 | 6869 | N/A | S < 20 s; one fixed-pair measurement |
| [C1: 7c 6c / Ad Kh](pe3-task4b2-c1-evidence.md) | `941a91d06f6452c919f728fb587bb8b04e895194` | 6.1947303 | 6259 | N/A | S < 20 s; not a worst-case bound |
| [BR: Qc Qd / As Kh](pe3-task5e3-reversed-b-result.md) | `8e4d04a8cf2a6dcb92828abc442460ae3806804f` | 6.1394076 | 6217 | N/A | S < 20 s; bounded reverse, not a public range request |
| PE3-R3: As Kh / source Qc Qd:3, As Ac:10, 2c 3d:0 | `5b84251819c7a3f35ff49174fe6fdce45d9ad108` | Not isolated | N/A | 4.669882800 | Approved R < 20 s; one conditioned opponent only |

Kernel time includes validation, board traversal, both rankings, counters and
cooperative checks. Supervised time additionally includes child launch and exit
observation; it excludes build/preparation. Rounded harness duration and outer
Cargo duration are different clocks. S starts immediately before calculation-child
spawn and ends at observed exit. Historical runs used their original 115/120-second
cooperative/hard and sampled memory/output controls. R includes input construction
through public API return under the scoped PE3-R3 ordinary-execution exception,
excluding compilation, startup/exit, assertions, output and cleanup. K is diagnostic,
not a substitute for S or R. The observed maximum S here is 10.587 seconds; all five
historical S observations and the single R observation meet the 20-second comparison
on their applicable definitions. This is evidence for these recorded requests,
not a general production guarantee, percentile or new performance experiment.
PE3-R3's 4.70-second harness / 5.3926559-second tool durations remain separate
from its 4.669882800-second R measurement. None of these complete-request clocks
isolates validation, enumeration or evaluator cost; D02 below does not retroactively
attribute any portion of them.

## PE3-R4 component evidence and scoped disposition - 2026-12-07

Baseline `890f8fe3c6bbfe0d946d3b5bee68fc5c44583dce`, clean before changes.
GitHub's commit-run lookup confirmed [CI 47851156695](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47851156695)
completed successfully; jobs 146739893925 and 146739894455 both succeeded.
This is baseline CI evidence, not a remote run of the new measurement code.
The [exact workloads and policy](pe3-operational-acceptance-decisions.md#pe3-r4-bounded-component-measurement-scope---2026-12-07)
were recorded before execution. New code is confined to one ignored entry inside
the existing `#[cfg(test)]` module in `src/equity.rs`; production functions,
visibility, algorithms and public contracts are unchanged.

Source identity: baseline plus the reviewed test-only addition. Measured
`src/equity.rs` SHA-256:
`6FB62C4CEBE0CF43505B46A3D35C92B4213501F2B4E427EE4D582E20C4974A80`.
After measurement, Clippy flagged the constant release-mode assertion. It was
rewritten as an equivalent `if cfg!(debug_assertions) { panic!(...) }` guard,
outside every timed loop; no workload, timing boundary or mathematical operation
changed, and measurements were not rerun. Final source-file SHA-256:
`4A20A2A8D6980D4502C99B12A336C20E6FD27688A77849ADC03444881F6CBE1F`.
Toolchain: rustc 1.100.1 (20ddd0171, 2026-11-25), LLVM 23.1.5,
`x86_64-pc-windows-msvc`; Cargo 1.100.1 (3acc79c0c, 2026-11-05).
Compilation used Cargo `--release` (`optimized` output, debug assertions disabled,
no custom profile in Cargo.toml), excluded from component durations. No toolchain,
dependency or environment change occurred.

Commands (existing per-user Cargo executable invoked through PowerShell):

```text
cargo fmt --all
cargo test --release --locked --lib --no-run
cargo test --release --locked --lib equity::tests::pe3_r4_component_costs -- --ignored --exact --nocapture --test-threads=1
```

Preparation compiled successfully, exit 0. One measurement invocation, no retries,
no warmup. Only that exact ignored entry ran; no historical benchmark, complete
showdown or PE3-R3 execution occurred. Captured measurement output:

```text
    Finished `release` profile [optimized] target(s) in 0.02s
     Running unittests src\lib.rs (target\release\build\study-poker-engine/6822c9a7aa95b794\out\study_poker_engine-6822c9a7aa95b794.exe)

running 1 test
test equity::tests::pe3_r4_component_costs ... PE3_D02 phase=card_combo_batch count=1000 elapsed_ns=117400 units_per_second=8517887.564 ns_per_unit=117.400
PE3_D02 phase=range_construction count=1000 elapsed_ns=524800 units_per_second=1905487.805 ns_per_unit=524.800
PE3_D02 phase=conditioning count=1000 elapsed_ns=427000 units_per_second=2341920.375 ns_per_unit=427.000
PE3_D02 phase=exact_preflight_batch count=1000 elapsed_ns=336600 units_per_second=2970885.324 ns_per_unit=336.600
PE3_D02 validation_batches=4000 validation_component_ns=1556300
PE3_D02 phase=legal_boards count=32768 elapsed_ns=5183400 units_per_second=6321719.335 ns_per_unit=158.185
PE3_D02 seven_card_distinct_hands=9 warmup_calls=0
PE3_D02 phase=seven_card count=54000 elapsed_ns=66356500 units_per_second=813786.140 ns_per_unit=1228.824
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 25 filtered out; finished in 0.07s
```

| Component / measured unit | Actual units | Aggregate duration | Average per unit | Throughput |
|---|---:|---:|---:|---:|
| Eight card parses + four Combo constructions / batch | 1,000 | 117,400 ns | 117.400 ns/batch | 8,517,887.564 batches/s |
| Three-entry weighted source validation/construction | 1,000 | 524,800 ns | 524.800 ns/range | 1,905,487.805 ranges/s |
| Blocker filtering and normalization | 1,000 | 427,000 ns | 427.000 ns/range | 2,341,920.375 ranges/s |
| Exact overlap + pre-cancelled valid-hole rejection / batch | 1,000 | 336,600 ns | 336.600 ns/batch | 2,970,885.324 batches/s |
| Production legal-board iterator `next` | 32,768 | 5,183,400 ns | 158.185 ns/board | 6,321,719.335 boards/s |
| Production seven-card `evaluate_best` | 54,000 | 66,356,500 ns | 1,228.824 ns/call | 813,786.140 calls/s |

Validation setup constructs four combos and one three-entry source once, outside
the measured loops. The 4,000 defined measured batches include 8,000 card parses,
4,000 Combo constructors, 1,000 source constructions, 1,000 conditionings and
2,000 early-return exact API calls. Conditioning uses the PE3-R3 three-row fixture
and checks the sole probability-one result. Exact preflight has overlap rejection
and pre-set cancellation, so zero boards are evaluated; it does not measure the
entire successful internal input/control path. The total validation component
clock was 1,556,300 ns, including inter-phase reporting, not just the four loop sums.

Enumeration streams the first 32,768 lexicographic boards after excluding As, Kh,
Qc and Qd using the existing private production iterator. Iterator initialization
is outside the timed loop but inside its deadline. No board collection or ranking
occurs. This prefix has branch/carry and cache bias; its rate is not a whole-domain
or whole-equity throughput measurement.

Seven-card fixtures, in round-robin order (6,000 calls each):
`Ac Kd 9h 7s 5c 3d 2h`; `Ac Ad Kh Qs 9c 5d 2h`;
`Ac Ad Kh Ks 9c 5d 2h`; `Ac Ad Ah Ks 9c 5d 2h`;
`Ac 2d 3h 4s 5c 9d Kh`; `Ac Jc 9c 7c 3c Kd 2h`;
`Ac Ad Ah Ks Kc 5d 2h`; `Ac Ad Ah As Kc 5d 2h`;
`As Ks Qs Js Ts 2c 3d`. These span high card through straight flush, including
the wheel. Parsing precedes timing; no setup evaluation or warmup call occurs.
Repeated small hot inputs are not the distribution or cache behavior of full equity.

All loops include before/after `Instant` deadline checks and `black_box` inputs/
outputs to prevent elimination. Loop/index, result handling, assertions and
applicable allocation/drop overhead are included; these are bounded operation
measurements, not isolated instruction costs. Validation shares a 20-second
deadline; enumeration and evaluation each use a separate 20-second deadline.
All completed within these limits. Hard termination and memory/output ceilings
were not enforced; peaks were not measured. No timing subtraction, component
sum attribution to PE3-R3, full-request extrapolation or rerun is claimed.

### D03 recommendation

**D03 — UNCACHED ACCEPTABLE WITHIN APPROVED PE3 SCOPE**, subject to independent
review and owner acceptance. Existing independent correctness/full-oracle evidence,
successful one-opponent public integration, recorded representative durations
below their applicable 20-second comparison and the bounded D02 measurements
support retaining the current implementation. There is no demonstrated PE3 need
for caching. This recommendation covers only the current execution ceiling of
one compatible positive opponent and its documented cooperative controls. It
does not establish larger real ranges, repeated solver workload feasibility or
acceptable complete-HU CFR performance; those need separately approved evidence.
No cache, table, symmetry, parallelism, sampling or evaluator optimization was added.

### D04 retained evidence and remaining owner decisions

Existing committed PE3-R3 and historical reports retain source identities,
transcripts, independent expectations, measurements and prior review records in
Git at the baseline. New D02 code, input/operation definitions, raw output,
source-file hash, commands and conclusions are retained locally in the existing
tracked files, pending separately authorized commit and review. References to
historical external raw files and hashes do not prove those files remain available
or recoverable; no external artifact, backup or restoration was inspected here.

Proposed proportionate next decisions, **not approvals**: confirm Arthur's primary
custody and a backup custodian; choose one backup destination for the repository
and any external artifacts still required for acceptance; define access and
retention for supported source versions/retained claims; decide which historical
external artifacts must remain recoverable; and authorize one small read-back/
hash comparison recovery check later. Existing self-contained text records can
be primary evidence after owner-approved commit, without a new framework.
No requirement for external retention/recoverability is waived, no backup is
claimed, and no archival/recovery operation occurred. These are remaining owner
decisions and verification dependencies, not a new code/infrastructure blocker
for the completed bounded D02 measurement task. PE3-R5, merge and PE4 are unauthorized.

### PE3-R4 ordinary verification and review

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine diff --check
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --short
```

The final ordinary run, after the lint-only release guard correction, passed
with exit 0: **108 passed, 0 failed, 3 ignored**. The new component entry,
PE3-R3 genuine integration and historical evaluator benchmark all remained
ignored; the exhaustive census passed. The earlier ordinary run also passed;
neither ordinary run executed a measurement or genuine full-equity calculation.
Final formatting, Clippy, all-target compilation, release `--no-run` compilation
and whitespace checks passed, exit 0. Initial Clippy failure and its equivalent
guard fix are disclosed with both source hashes above; the measurement was not
repeated. All existing production source and unit-test bodies preceding the new
ignored entry are identical to the baseline. Independent oracles, mathematical
specification, ADRs, Cargo/toolchain, CI and approved product documents have no diff.
Only `src/equity.rs` (appended cfg(test) code), the operational decision record,
this evidence record and the active PE3 plan are modified, all unstaged.

Final independent read-only review `/root/pe3_r4_measurement_review` found
**Critical 0 / Important 0 / Minor 0** across the 20 task criteria. It checked the
actual four-file diff, preserved historical sources, measurement definitions/raw
output, recomputed rates, final source hash and documented verification results.
It ran no measurement or test; execution outcomes were reviewed from retained
evidence and implementer-reported command results. External ChatGPT/GitHub review
and owner acceptance remain required. Recommendation: **PE3-R4 — READY FOR
INDEPENDENT REVIEW**; final PE3 acceptance is not granted.

### Further historical evidence limitations


The independent full Candidate B comparison uses distinct reference ranking and
traversal with shared card conventions; it is not a third-party or universal proof.
Unequal-weight analytic/synthetic fixtures remain evidence for aggregation;
the planned three-row public case conditions to one opponent and cannot establish
real multi-opponent aggregation. No larger range ceiling is authorized.

The historical wrapper suites each recorded 21 passed / 1 failed; they cannot be
combined into a complete pass. Their supplemental acceptance requirement is now
superseded. The original investigation-only checklist is retained solely in
[Git history](https://github.com/art-harutyunyan/the-study-poker-engine/blob/645288c0a7d4917d2b18b6e745df193c2224da4f/docs/reviews/pe3-acceptance-preparation.md); it is not an active work plan.

## Historical pre-R5 completion checklist

- Preserve exact heads-up showdown mathematics, complete-only publication,
  blocker-conditioned range weighting and the existing explicit workload budgets.
- Retain independent oracle comparisons and the completed asymmetric swap evidence;
  preserve their source identities, limitations and consumed-attempt accounting.
- Review the completed PE3-R3 one-opponent public `range_equity` result above
  for owner acceptance. Preserve ceiling one; no larger genuine range is verified.
- Retain the met D01 criterion for this measured request under its approved direct
  boundary and the consolidated historical supervised observations under their
  original clocks; review D02's completed targeted measurements and limitations.
- Review D03's scoped uncached recommendation and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

After independent review and owner acceptance of PE3-R4, the outstanding D04
decisions/verification and final PE3 acceptance remain. This record authorizes
no repeat measurement/calculation, PE3-R5 or harness rewrite.
