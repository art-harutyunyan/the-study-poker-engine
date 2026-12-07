# PE3 final acceptance audit and gap assessment

Audit date: 2026-12-06 (client date, Asia/Yerevan).
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Reviewed source: `11e9eb4d42a46043257543c0fdd6f9973aa26937`.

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
Actual bounded public-range verification remains pending. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## 1. Historical recommendation and scope

**B. CONDITIONAL — SPECIFIC ACCEPTANCE GAPS REMAIN.**

The exact kernel, blocker conditioning and bounded range aggregation have source
and regression evidence. A complete authored independent calculation agrees
exactly with production Candidate B. This is substantial evidence for the
implemented model, not universal validation of every input or owner acceptance.

The mandatory actual reversed asymmetric matchup is not recorded. Successful
execution through the public real range API is also not demonstrated. Request
latency targets, representative reuse and the final performance/cache decision
remain undecided. These gaps are not waived by this audit. No numerical mismatch
or demonstrated execution escape was found. The legacy production READY parser
also needs a documented follow-up, discussed in section 7.

This task creates only this report. It changes no source, tests, ADR, roadmap,
configuration or CI. No experiment, ignored entry, permit, authorization variable,
commit, push, merge, deployment or PE4 work was performed. All earlier individual
execution authorizations are consumed, including the first failed attempt. None
is available for reuse. Historical unchecked plan boxes describe staged approvals;
this report provided the acceptance assessment at its historical checkpoint.

## 2. Preflight and evidence inventory

Initial and resumed preflight confirmed the exact branch/source, expected origin
and clean tracked/untracked tree. Rust was `rustc 1.100.1
(20ddd0171 2026-11-25)`, Cargo 1.100.1, host `x86_64-pc-windows-msvc`;
the compiler commit is `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.
The user Cargo bin directory was added to the shell PATH. No PE3 execution
authorization variables or active equity experiment were found at preflight.
Git diagnostics used command-local
`-c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`;
no persistent Git setting or permissions changed. Global-ignore access warnings
were nonfatal. Final status is given in section 10.

Requirements inspected: [roadmap](../plans/implementation-roadmap.md),
[PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[mathematical specification](../specifications/mathematical-specification.md)
sections 4, 9, 10 and 12, and [PE2 acceptance](pe2-final-acceptance.md).
ADR sections 1–2 accept semantics/architecture; its later sections remain the
historical proposals, with subsequent task approvals recorded in the reports.

All PE3 reports were inspected in their historical scope:

| Stage | Evidence |
|---|---|
| Architecture | [Task 1](pe3-task1-evidence.md) |
| Kernel and supervisor | [2A](pe3-task2a-evidence.md), [2B](pe3-task2b-evidence.md) |
| Initial failure, correction, successful second attempt | [2C failure](pe3-task2c-first-full-equity.md), [Git correction](pe3-task2c-git-preflight-correction.md), [2C success](pe3-task2c-second-attempt.md) |
| Range validation and aggregation | [3A](pe3-task3a-evidence.md), [3B](pe3-task3b-evidence.md) |
| Performance strategy and harness | [4A](pe3-task4a-performance-strategy.md), [4B1](pe3-task4b1-harness-evidence.md) |
| Production measurements | [A1](pe3-task4b2-a1-evidence.md), [A2](pe3-task4b2-a2-evidence.md), [B1](pe3-task4b2-b1-evidence.md), [C1](pe3-task4b2-c1-evidence.md) |
| Independent preparation/calibration | [5A](pe3-task5a-oracle-preparation.md), [5B1](pe3-task5b1-harness-evidence.md), [5B2](pe3-task5b2-reference-calibration.md) |
| Full independent harness/result | [5C1](pe3-task5c1-full-oracle-harness.md), [5C2](pe3-task5c2-full-oracle-result.md) |

Source inspected includes [equity](../../src/equity.rs),
[ranges](../../src/ranges.rs), [exports](../../src/lib.rs),
[equity tests](../../tests/equity.rs),
[range tests](../../tests/range_equity.rs),
[differential tests](../../tests/equity_differential.rs),
[production child](../../tests/equity_supervised.rs),
[production supervisor](../../tests/support/pe3_supervisor.rs),
[reference ranking](../../tests/support/reference_evaluator.rs),
[reference traversal](../../tests/support/reference_equity.rs),
[calibration](../../tests/reference_supervised.rs) and
[full reference](../../tests/reference_full_supervised.rs),
[calibration supervisor](../../tests/support/pe3_reference_supervisor.rs) and
[full supervisor](../../tests/support/pe3_reference_full_supervisor.rs).
No production dependency on the authored test oracle
was introduced. The PE2 evaluator evidence remains applicable; this phase does
not replace its census, differential checks or ranking contract.

## 3. Mathematical and API assessment

The model is preflop, two exact disjoint two-card combos, a uniform standard
52-card Hold'em deck, no other dead cards or known board. Equity is showdown
share, not chip EV, a strategy or a tournament recommendation. Removing exactly
four hole cards leaves 48, and
`48*47*46*45*44/120 = C(48,5) = 1,712,304` equally likely boards.
The hole-deal probability `1/(1326*1225)` in mathematical section 12 is a
different conditional layer and is not multiplied into fixed-pair equity.

Production `LegalBoards` uses ascending remaining-card IDs and an iterative
lexicographic index successor. Source plus board-only enumeration tests establish
legality, strict order, first/last boundaries and full count for selected
exclusions without retaining a giant set. The plan's illustrative reference to
production nested loops is not the actual implementation. Reference traversal
uses independent binomial prefix-block unranking at each ordinal, not that
successor. Mathematical coverage and executed count evidence are distinct.

Both production hands use unchanged `evaluate_best` on seven cards. Each outcome
increments one checked `u64` counter. Result construction is private and validates
`W+L+T=N`, `H2=2W+T`, `V2=2L+T`, and `H2+V2=2N=3,424,608` before publication.
Half ties are never integer-truncated. Integers are below `2^53`, so their f64
conversions are exact; division need not be. Fixed-pair floating conservation
uses the predeclared absolute bound `4*f64::EPSILON`, not an adjusted tolerance.
Synthetic all-win/loss/tie, odd-tie and invalid/overflow fixtures check arithmetic
separately from expensive execution.

`EquityControl` requires a cancellation flag and absolute deadline; there is no
default unbounded mode. Lowest-ID shared-card rejection precedes control checks.
Checks occur before each board and immediately before complete publication.
One production interval may contain both seven-card evaluations. Cancellation
and deadline errors retain completed-board context, not a partial exact result.
Board mismatch, counter invariant and contextual evaluator errors preserve typed
causes. Tests cover cheap error/control paths; successful full runs do not
independently prove every possible error path.

Swapping players proves the same legal domain and tie count with exchanged W/L
and doubled numerators. Per-board swapped fixtures and deterministic differential
samples support this. They are not a completed reversed full matchup. In
particular the production candidate allowlist has no reversed Candidate B entry.

For `Ac Ad | Ah As`, the suit permutation c↔h, d↔s exchanges players and bijects
boards. Therefore W=L and equity=1/2. It does not predict T. The completed AA
runs below provide counts as a separate evidence type. A1/A2 repeat the same
orientation; their source differences add documentation only, leaving engine and
harness unchanged. This demonstrates count repeatability, not stable timing.

## 4. Recorded executions and provenance

Every successful production/full-reference row below has N=1,712,304 and
D2=3,424,608. B/256 is explicitly a sample, not a full-equity result.

| Record | Source SHA | Hero / Villain | W / L / T | H2 / V2 | Hero / Villain equity |
|---|---|---|---|---|---|
| 2C failed | `d75cefcff2799bae32811256d327965ddb75b72b` | intended Ac Ad / Ah As | unavailable | unavailable | unavailable |
| 2C successful | `f11781d0fb81a085ab4253e572725aee903b6116` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| A1 | `a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| A2 | `1d7f85be2a4162a77dc541baf4c06a551d92e2c1` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| B1 | `1b9b0f5f055acbe3d4d749badaf840d560c19b95` | As Kh / Qc Qd | 730,541 / 975,909 / 5,854 | 1,466,936 / 1,957,672 | 0.42835150767620706 / 0.571648492323793 |
| C1 | `941a91d06f6452c919f728fb587bb8b04e895194` | 7c 6c / Ad Kh | 720,259 / 985,515 / 6,530 | 1,447,048 / 1,977,560 | 0.4225441276782627 / 0.5774558723217372 |
| B/256 reference | `31c9f425376154de0bf3a98e14e6de99e9ebace0` | As Kh / Qc Qd | 114 / 142 / 0 (N=256) | 228 / 284 | 0.4453125 / 0.5546875 (sample only) |
| B full reference | `759cb6850b6fa20ac5fe195feca5b3236f7417f5` | As Kh / Qc Qd | 730,541 / 975,909 / 5,854 | 1,466,936 / 1,957,672 | 0.42835150767620706 / 0.571648492323793 |

The first 2C failure was `git metadata unavailable`, before the calculation
child launch according to the captured output and control flow. No equity was
produced. The initial report explicitly limits executable/source attestation;
it is not retroactively promoted to a successful run. The separately approved
Git correction normalized the native path, added command-local safe-directory
handling and bounded command diagnostics. The second attempt was separately
authorized. Modern atomic reference permits were not present in the legacy
production attempts; their consumed-attempt accounting is the historical reports
and external ledgers, not a claim that a reusable static token prevents replay.

External ledgers/output were inspected read-only. Roots are
`C:\Arthur\Repos\Poker\pe3-experiment-evidence`,
`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence` and
`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence`.
The individual reports supply directory identities, complete transcripts and
artifact manifests. Selected independently checked SHA-256 anchors:

| Record | Supervised output file SHA-256 | Attempt ledger SHA-256 |
|---|---|---|
| A1 | `e31d1f3ee98550a0ac070e628f5f2bb2d478ba2b349d3b4e31fa4c1d4acd1f54` | `a24216ec49044c5064655542145cdf2401d0a25eb6d53fca561f7928a0ca4ad2` |
| A2 | `fd9bdbac4c5d686405844d5de0e68e63b758a7ea1c978188271b216f2312d6fa` | `292ba4a9598384c0abd85bf51b1abbddfcf51f6055958204db82bec9d75de293` |
| B1 | `87c0fd608e92bcaf172c2f471b626f192756f9b8db72a6648f61c483243dc352` | `c0be4f7574c52209f2c7d67df0f39c6d5f209bb0207d1e6409e7840fc21c16e6` |
| C1 | `5926d8573c6e68e52d40a4cda709cbfed995b4399472306096905dd80dfb9832` | `950f3f1eefe7156ace199ace9601fd6c473e40ae419197c9e691d8f0c491df56` |
| B/256 | `42c898db20308547d88373290305bc42c8c8288cbcb293b7a34f3f215ea72fed` | `11b62c0a7063886ed3582504cb7b759ddb0d5fdd026da2938d6bf0336a8a0795` |
| B full | `389a33695bf27241e35ad3fa9086963a5924401fc095ff63916884b2ddd0a423` | `b1c528e504d5516a70bff6fc97c598b34913e6ee28c33377f7f9a45920055c49` |

These local artifacts and tracked reports support this audit. A hash identifies
bytes; it does not independently prove poker correctness, timestamp authenticity
or off-machine recoverability. Long-term backup/retention ownership is not
established here. The tracked 2C success report retains its earlier transcript;
it has no equivalent modern external ledger manifest.

### Independent complete-count comparison

PE2's authored reference ranks five cards with BTreeMap multiplicities, rank
bitsets/straight logic and suit checks, compares lexicographic `OracleRank`
vectors, and selects the best five-card subset by bitmask. It does not call
production `evaluate_best` or compare production `HandRank` values. Card/deck
conventions are shared deliberately. This is algorithmic independence, not a
third-party implementation or proof that no common conceptual bug is possible.

The calibration selector `lex-spread-v1` remains capped at 256. Full reference
uses `lex-full-v1`, independently unranking every ordinal `0..1,712,304` of the
48-card deck. It computes both player outcomes, checked W/L/T, completion and
canonical integer/rational fields. Historical B1 values are compared by the
parent only after validating the independently computed complete child result;
they are not used as the reference computation.

Task 5C2 attempt `c83e3eca68ca52432911624b1bd92d4f` has one exact READY record,
27 sparse progress records ending at 1,712,304, one child result and a parent
validated re-emission. It reports complete, matched=true, and exactly B1's
W/L/T/N/H2/V2. Source implies 3,424,608 reference seven-card calls and 71,916,768
five-card subset evaluations, not separately instrumented call counts.
The permit SHA-256 is
`2aa55766dfb08a7bcf8fb50104e094a16556676bf14d39a7cf4840cb0cc67668`;
the consumed marker is
`be4dd8b27f5d38a7fadf982781d890c72b830f2067563a405deeda35e51ea3f2`.
The full attempt's four retained files total 13,958 bytes. Earlier retained
production/calibration artifacts were unchanged. The audit HEAD differed from the
5C2 execution source only by adding its result report; executable source is
unchanged.

The ordinary differential suite also checks 17 independently specified boards
and 256 boards for each A/B/C, with player swaps and two suit maps. Primary
sample counts A=6/3/247, B=114/142/0, C=113/143/0 are subset observations.
Neither those tests nor the single full B comparison validate every one of
`1326*1225=1,624,350` ordered compatible pairs. There is no established external
third-party poker oracle; the approved authored full-reference alternative meets
the one-complete-comparison requirement without claiming that additional source.

## 5. Weighted ranges and numerical coverage

Source validation precedes blocking. Canonical duplicate identities fail even
when blocked, zero-weight or constructed with reversed cards. Empty input,
negative/NaN/infinite weights, all-blocked and all-zero mass have typed errors;
zero and negative zero contribute no positive mass. Entries are sorted by
canonical Combo identity and source weights are preserved. Tests cover the
1,326-combo inventory and 1,225 compatible positive combos for selected Heroes.

Conditioning excludes blocked/zero rows before selecting the maximum. Compatible
positive weights are divided by that maximum and accumulated with Neumaier
compensation. The scaled denominator lies in [1,1225]. Scaling or normalization
that erases positive mass underflows with `WeightDynamicRangeUnsupported`;
unsupported ratios are not silently discarded. Normalized probabilities must
be finite, positive and sum to one within absolute `1e-12`. No tolerance widening
or clamping is used. Subnormal relative accuracy is not promised.

Independent analytic fixtures include 2/5,3/5 and 1/5,3/10,1/2 after blocking,
permutation and repeat determinism, power-of-two scaling, extreme equal finite
weights, surviving tiny positive weights and rejected unsupported ratios. The
1,224-tiny-weight fixture checks compensation. The normal-value naive summation
bound `gamma(1224) ≈ 1.36e-13` is below `1e-12`; compensation and explicit runtime
invariant checks add protection. This is a bounded numerical argument plus
analytic fixtures, not a formal relative-error guarantee for all subnormals.
ADR's high-precision/analytic alternative is met by analytic evidence; a missing
third-party multiprecision dependency is not itself an acceptance gap.

The public range control accepts only budgets 0 or 1. Conditioning and required
positive-compatible count are checked before any exact call. Budget >1 is
rejected, as is a request needing more calls than its budget. The shared absolute
deadline and flag are not reset between calls. Results have private construction,
are complete-only normalized f64 shares, and do not invent aggregate integer
W/L/T. Exact evaluator failures retain the villain identity and nested cause.
Controls are checked before/after providers and before publication. Positive
weighted-contribution underflow and numerical invariant failures fail closed.

The private provider seam verifies unequal-weight arithmetic: 2/5 and 3/5 with
equities 4/5 and 3/10 gives 1/2 (observed 0.50000000000000011); 1/4 and 3/4 with
1 and 0 gives 1/4; a blocked positive row with surviving weights 2 and 3 and
equities 1/2 and 4/5 gives 17/25 (observed 0.68000000000000016). Synthetic failure,
deadline and late cancellation tests cover transactional aggregation.

**No recorded successful public `range_equity` execution using the real exact
provider was found.** Public tests exercise preflight rejection; successful
aggregation uses the private synthetic provider. The production delegation is
visible in source but is not an end-to-end execution result. Under the current
ceiling a successful real range has one compatible positive opponent, probability
one. Unequal multi-opponent real execution is outside the approved ceiling.

## 6. Performance and resource feasibility

Kernel time encloses the calculation. Supervised time measures child launch to
observed exit and excludes compilation/metadata preparation. It is frozen before
output-thread joins, followed by explicit reaping/cleanup. Outer Cargo duration
and rounded test-harness time are not kernel measurements.

| Record | Kernel ns (seconds) | Supervised ms | Peak child bytes | Max monitor gap ms | Raw / retained child bytes |
|---|---:|---:|---:|---:|---:|
| 2C success | unmeasured (harness rounded 3.52 s) | 3,568 | 5,718,016 | 22 | 316 / 316 |
| A1 | 10,476,974,000 (10.476974) | 10,587 | 5,259,264 | 38 | 400 / 400 |
| A2 | 5,375,362,300 (5.3753623) | 5,431 | 5,791,744 | 23 | 398 / 398 |
| B1 | 6,807,972,400 (6.8079724) | 6,869 | 5,828,608 | 22 | 427 / 427 |
| C1 | 6,194,730,300 (6.1947303) | 6,259 | 5,799,936 | 26 | 427 / 427 |
| B/256 reference | 23,940,900 (0.0239409) | 114 | 5,898,240 | 21 | 534 / 534 |
| B full reference | 181,029,963,800 (181.0299638) | 181,099 | 5,857,280 | 82 | 1,643 / 1,643 |

All successful rows record child exit 0, reaped=true, final Job active processes
0, no forced termination and no resource trigger. Production and calibration
used cooperative/hard limits 115,000/120,000 ms; full reference used
600,000/660,000 ms. All used a 512 MiB child-memory trigger, 1 MiB output limit
with 64 KiB parent diagnostic reserve, and maximum monitor gap 250 ms. Observed
values are below their envelopes. Raw/retained child bytes differ conceptually
from full external transcript files and total retained ledgers. Build artifacts
are excluded, not claimed to fit the experiment disk cap.

Full reference kernel throughput is about 9,458.68 boards/s (supervised 9,455.07).
Extrapolating its B/256 kernel linearly gives 160.13319856875 s; actual full time
is 20.89676523125 s, about 13.05%, higher. Calibration was feasibility evidence,
not a promised bound. The full run itself establishes feasibility for this one
input/environment under its separately approved budget.

Production timings vary substantially: identical A counts took roughly 1.95
times as long in A1 as A2. Machine/load snapshots do not isolate causes. The
reported Windows i7-1165G7 environment, background workload, power and scheduling
are uncontrolled; no causal attribution or general throughput SLO follows.
Only three distinct production pair identities were measured. PE2 hot evaluator
benchmarks are not full-equity or request latency measurements.

Task 4A's measure-first/defer-cache strategy remains appropriate as a
historical recommendation. D03 has since approved conditional uncached eligibility,
without supplying the missing public-path and component measurements.
Validation/enumeration/evaluator component costs, real range request latency,
representative reuse/hit rates, service latency targets, cache lookup/validation
cost, actual cache storage overhead and invalidation lifecycle are unmeasured
or undecided. No cache, global precomputation, parallelism, approximation,
batch range or limit increase is adopted. All-pairs work would visit
2,781,381,002,400 boards naively; payload arithmetic in Task 4A is not permission
or measured storage for such a computation.

## 7. Historical operational safety assessment

The Windows test supervisors provide Job membership, kill-on-close, one child,
nonce-bound IPC/heartbeat, cooperative stop, separate hard watchdog, bounded
output readers, sampled memory/log limits and final reaping/zero-active checks.
Controlled smoke/failure regression evidence is in 2B/4B1/5B1/5C1, separate from
the successful calculations. Production library controls alone are cooperative;
they do not constitute an OS memory cap or hard process deadline. Sampled stop
triggers allow detection latency and are not instantaneous physical ceilings.
Linux CI runs portable regressions, not the Windows operational implementation.

Reference calibration/full supervision adds stable external atomic consumed
markers, source/permit/attempt attestation, exact single-record READY framing,
bounded canonical result parsing, full completion/conservation validation and
rejection of malformed/duplicate protocol records. Source snapshots require the
reviewed clean checkout; the modern result reports retain source identity and
permit consumption. This audit does not generate or replay a permit.

**Legacy production parser limitation (source finding):**
`pe3_supervisor.rs` detects READY using
`text.contains(format!("PE3_READY={pid}:{nonce}"))`. It does not require a complete
unique exact line; later reference supervisors do. The trusted production child
prints the exact record only after verifying its current nonce and Job membership,
then requires a nonce-bound valid START; the parent launches its own reviewed
test executable and retains hard/resource controls. Source does not establish
that an untrusted process can supply stdout or bypass these checks. Consequently
this audit treats the discrepancy as protocol hardening/verification debt, not
an observed breach or a disproved historical count. No malformed transcript was
executed to probe it in this documentation task.

The historical parser finding was subsequently closed by Task 5E1, as recorded
in [acceptance preparation](pe3-acceptance-preparation.md). Its earlier wording
and Windows operational assessment describe the audited checkpoint only.

## 8. Historical requirement traceability matrix

Every status and action in this matrix describes the original audit checkpoint,
not a current instruction or certification. Rows 16 and 42 were later closed in
[acceptance preparation](pe3-acceptance-preparation.md); Windows supplemental
requirements are now superseded. The original 48/6/2/5 totals below and later
50/5/1/5 reconciliation are historical counts, not cleaned-checkpoint certification.

Evidence types: D=mathematical derivation; S=source inspection;
T=ordinary tests/recorded regression evidence; R=recorded supervised execution;
I=authored independent reference calculation; M=measurement;
G=live GitHub metadata/logs. A satisfied bounded requirement does not imply
universal input coverage. Status totals are mechanically checked in section 10.

| Requirement | Evidence source | Verification type | Status | Missing evidence / action |
|---|---|---|---|---|
| 01. Accepted model and architecture/approval boundary | ADR §§1–2; Task 1 | D/S | SATISFIED | Exact preflop HU only; subsequent approvals remain task-specific |
| 02. Existing Card/Combo/evaluator; stdlib, streaming state | equity.rs; PE2; Task 2A | S/T | SATISFIED | No alternate encoding, result archive or dependency |
| 03. Exclude exactly four hole cards | LegalBoards; equity tests | D/S/T | SATISFIED | Selected exclusion sets tested |
| 04. Independent C(48,5) derivation | ADR; reference choose/unranking | D/S/T | SATISFIED | N=1,712,304 |
| 05. Unique ascending legal board traversal and complete count | LegalBoards; board-only censuses | D/S/T/R | SATISFIED | Executions corroborate total; tests do not archive all boards |
| 06. Seven-card ranking and ties | PE2 acceptance; differential tests; full B | T/I/R | SATISFIED | Shared card conventions acknowledged |
| 07. Checked W/L/T and no integer half-tie truncation | equity counters; arithmetic fixtures | D/S/T/R | SATISFIED | None for bounded contract |
| 08. Doubled numerators and exact conservation | result validation; B1/full B | D/T/R/I | SATISFIED | H2+V2=3,424,608 |
| 09. Boundary f64 and fixed 4EPS absolute bound | ADR; equity tests; recorded results | D/S/T/R | SATISFIED | Rational values remain primary |
| 10. Private complete-only result and accessors | equity.rs; tests | S/T | SATISFIED | No partial success constructor |
| 11. Typed overlap and deterministic validation precedence | equity.rs; equity tests | S/T | SATISFIED | Lowest shared ID before controls |
| 12. Board/count/evaluator failures retain context and causes | equity.rs; tests | S/T | SATISFIED | Error fixtures distinct from full successful run |
| 13. Explicit cancellation/absolute deadline, no unbounded default | control; Task 2A tests | S/T | SATISFIED | Cooperative library contract |
| 14. Mid-work and prepublication stop, no partial exact result | checkpoints; controlled fixtures | S/T | SATISFIED | Two production evaluations can occur between polls |
| 15. Approved release full-pair completion | 2C success; A/B/C reports | R | SATISFIED | Three distinct identities only |
| 16. Actual completed asymmetric player-swap counts | Plan Tasks 2/5; ADR §6 | D/T (no full reverse R) | OUTSTANDING | Separately authorize reviewed reverse harness then one run |
| 17. Repeated-run count determinism | A1/A2; documentation-only source delta | R/S | SATISFIED | Timing reproducibility not asserted |
| 18. AA suit-bijection golden proof and actual counts | ADR; 2C/A1/A2 | D/R | SATISFIED | Proof does not predict T |
| 19. Independent explicit winners/ties | 17 fixtures; PE2 goldens | T | SATISFIED | None for fixture requirement |
| 20. Bounded differential outcomes, swap and suit maps | Task 5A; 768 primary boards | T | SATISFIED | Samples are not whole-matchup counts |
| 21. Independent ranking and distinct full traversal | reference_evaluator/equity; 5C1 | S/T | SATISFIED | Authored reference, not third party |
| 22. At least one complete independent W/L/T comparison | B1; 5C2 full B | I/R | SATISFIED | Exact seven-integer agreement |
| 23. Full reference source/permit/result attestation | 5C1/5C2; external ledger/marker | S/T/R | SATISFIED | Permit consumed; code unchanged at audit HEAD |
| 24. External third-party oracle alternative | ADR §6 alternative; 5A | S | NOT APPLICABLE | Authored full-reference alternative used; no external oracle claim |
| 25. Validate weights before blocking | ranges.rs; 3A tests | S/T | SATISFIED | Includes blocked invalid rows |
| 26. Canonical ordering, duplicate/zero/blocked rejection rules | 3A; ranges.rs | S/T | SATISFIED | Zero is allowed; duplicate identity is not |
| 27. Empty/all-blocked/all-zero typed errors | 3A tests | T | SATISFIED | No false zero equity |
| 28. Maximum inventory and positive-compatible counts | 1326/1225 fixtures | D/T | SATISFIED | Selected Heroes; source preserves weights |
| 29. Block before max scaling and renormalize | 3A analytic blocked fixtures | D/S/T | SATISFIED | None for conditioning contract |
| 30. Compensated denominator, finite checks and underflow rejection | ranges.rs; extreme fixtures | S/T | SATISFIED | No all-subnormal relative-error guarantee |
| 31. Analytic fixtures and 1e-12 numerical argument | 3A/3B; section 5 | D/T | SATISFIED | Absolute policy, no silent tolerance changes |
| 32. Permutation/repeat/common-scale determinism | 3A tests | T | SATISFIED | Supported f64 dynamic range only |
| 33. Correct unequal-weight aggregation and blocking | 3B rational synthetic fixtures | D/T | SATISFIED | Provider is synthetic; separate real-path row below |
| 34. Finite compensated weighted products/complement | 3B tests; ranges.rs | S/T | SATISFIED | Positive-product underflow rejects |
| 35. Public budget ceiling one and reject before exact work | range tests; RangeEquityControl | S/T | SATISFIED | Zero budget supported; >1 rejected |
| 36. Whole-request deadline/cancellation, complete-only aggregate | 3B private provider fixtures | S/T | SATISFIED | Absolute deadline retained |
| 37. Preserve exact error source and opponent context | ranges.rs; 3B failure fixtures | S/T | SATISFIED | No sampled or synthetic integer totals |
| 38. Successful public real range integration | public delegation; synthetic success tests | S/T | PARTIALLY SATISFIED | No successful real execution; reviewed one-opponent bridge then separate authorization |
| 39. Multi-opponent real range execution | current approved ceiling; 3B | S | NOT APPLICABLE | Budget one excludes multi-opponent execution; private arithmetic still tested |
| 40. Supervised smoke/control failure checks before costly runs | 2B/4B1/5B1/5C1 | T | SATISFIED | Historical controlled workloads, not new audit experiments |
| 41. Windows one-child Job, nonce, heartbeat, watchdog and cleanup | supervisor sources; reports | S/T/R | SATISFIED | Sampled limits; not Linux runtime certification |
| 42. Strict production READY framing | legacy contains check versus reference parser | S | PARTIALLY SATISFIED | Separate implementation-only parser correction before next production experiment |
| 43. Reviewed clean source identity and fail-closed metadata | Git correction; source snapshots | S/T/R | SATISFIED | Initial failed attempt has explicitly limited attestation |
| 44. Consumed attempts; no retry/automatic budget expansion | attempt reports; reference atomic markers | S/R | SATISFIED | Legacy accounting is procedural; no authorization remains |
| 45. Time/memory/log/monitor metrics and abort policy | execution table; supervisor tests | M/T/R | SATISFIED | Peaks/detection gaps are observations, not physical ceilings |
| 46. Compilation separate from experiment accounting | harness clocks; reports | S/M | SATISFIED | Cargo artifacts not within child disk budget |
| 47. Durable identified output/ledgers and tracked evidence | report manifests; inspected hashes | R/S | SATISFIED | Local evidence present and hashes match |
| 48. Long-term recoverable evidence ownership | local external roots | S | PARTIALLY SATISFIED | Off-machine backup/recovery policy not established |
| 49. Representative bounded release matchup timings | A1/A2/B1/C1 | M/R | SATISFIED | Not universal throughput or worst-case bounds |
| 50. Measured full authored-reference feasibility | B/256 and full B | M/I/R | SATISFIED | Only Candidate B; extrapolation limitation quantified |
| 51. Separate validation/board/evaluator component costs | Task 4 plan; current measurements | S/M | PARTIALLY SATISFIED | Full kernel measured; component attribution unmeasured |
| 52. Real request costs versus owner latency budgets | Task 4A; no real range success | M/S | PARTIALLY SATISFIED | Define workload/latency targets; measure only under later approval |
| 53. Reviewed post-measurement cache/performance decision | Task 4A; section 6 recommendation | S/M | PARTIALLY SATISFIED | Owner disposition/reuse evidence pending; retain uncached recommendation |
| 54. No unapproved cache/precompute/MC/parallelism/limit increase | source/status; task records | S | SATISFIED | No architecture or budget adoption by this audit |
| 55. Ordinary regression, fmt, lint and check gate | section 10 actual commands | T | SATISFIED | Ignored experiments unselected |
| 56. Current Windows/Linux CI and PR evidence | CI run 47439542716; PR #5 | G | SATISFIED | CI tested PR merge ref; no experiments or owner approval implied |
| 57. Separate final read-only review and disposition | section 9 | S | SATISFIED | Critical 0, Important 0, Minor 1 documented source follow-up |
| 58. Owner final acceptance/phase gate | this recommendation; plan | S | OUTSTANDING | Owner must decide; no automatic PE4 |
| 59. All ordered pairs/full matrix verification | ADR prohibition; bounded roadmap gate | D/S | NOT APPLICABLE | Not authorized/required as exhaustive acceptance evidence; no such claim |
| 60. Partial board/dead cards/multiway/range-v-range models | ADR model boundary | S | NOT APPLICABLE | Outside fixed-Hero preflop HU scope |
| 61. CFR/pot utilities/BR/GTOpen/strategy publication | mathematical spec later-phase contracts | S | NOT APPLICABLE | PE4 and later require separate authorization |

## 9. Independent final review

Separate read-only reviewer `pe3_final_independent_review` inspected the draft,
requirements and relevant source/evidence for completeness, math, provenance,
full B equality, swap/repeat, range coverage, resources/performance, READY framing
and recommendation. Findings: **Critical 0, Important 0, Minor 1**. The Minor
finding is the legacy production READY framing limitation already documented in
section 7, retained for a separately authorized source-hardening task. No
unaddressed documentation finding remains. The reviewer independently supports B,
does not find a demonstrated material safety bypass, and confirms the missing
actual reverse and public real-range success evidence. No new numerical blocker
was identified. The reviewer checked relative links and made no edits or test,
experiment or Git mutations. Earlier task-specific reviews, including the
full-result review, do not replace this separate final review. No source
correction is within this task's scope.

## 10. Historical verification and delivery state

| Command/evidence | Actual result |
|---|---|
| `cargo test --locked` | PASS, exit 0: 174 passed, 15 ignored, 0 failed; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| Report arithmetic, links, SHA formats and matrix totals | PASS: relative links resolve; counts, equity fractions, rates, extrapolation and status totals independently recomputed; all 14 retained-file hash anchors match |
| `git diff --check` / new-file whitespace | PASS; new report separately checked because untracked files are not covered by ordinary diff |
| `git status --short` | Only `?? docs/reviews/pe3-final-acceptance.md`; no staged or modified tracked files |

Ordinary test log: `target/pe3-task5d-ordinary-test.log` (ignored build directory).
No ignored real-equity, reference, calibration, smoke or timing entry was selected.

Live [PR #5](https://github.com/art-harutyunyan/the-study-poker-engine/pull/5)
is open, non-draft, unmerged, mergeable=true at the reviewed head. These are
observations, not merge authorization or a review approval. Current successful
[CI run 47439542716](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716)
is associated with this head. The
[Windows job](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716/job/145413331880)
ran 174 passed/15 ignored/0 failed; the
[Ubuntu job](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716/job/145413332513)
ran 148 passed/15 ignored/0 failed. Both also passed fmt/clippy/check with
Rust 1.100.1. Different totals reflect Windows-only supervisor tests.
Job logs show checkout of synthetic PR merge commit
`2fbd4574d2af81df2490c3e9aad12531ea169b10`, merging reviewed head into base
`6d4466ab27738b05179fc333ba650d1750028343`, rather than a direct head checkout.
CI is not evidence of ignored experiment execution or independent full counts.

Matrix totals, mechanically counted across **61 requirements**:

| Status | Count |
|---|---:|
| SATISFIED | 48 |
| PARTIALLY SATISFIED | 6 |
| OUTSTANDING | 2 |
| NOT APPLICABLE | 5 |

Outstanding rows are actual full player-swap evidence and the owner acceptance
decision. Partial rows are real range integration, production READY framing,
long-term evidence recovery, component profiling, request latency versus budgets,
and the final performance/cache disposition. Numerical fixtures themselves are
not marked missing. File hashes were recomputed against retained bytes; historical
repository commit IDs resolve locally, with the CI synthetic merge identity
verified from job logs and the compiler identity from `rustc -Vv`, rather than
misclassifying either as an engine commit. HEAD remains the reviewed baseline.

## Current PE3 completion checklist

- Preserve exact heads-up showdown mathematics, complete-only publication,
  blocker-conditioned range weighting and the existing explicit workload budgets.
- Retain independent oracle comparisons and the completed asymmetric swap evidence;
  preserve their source identities, limitations and consumed-attempt accounting.
- Obtain actual bounded public `range_equity` verification under a separately
  reviewed, authorized scope; source delegation and historical fixed-pair counts
  cannot substitute for a successful public request. Preserve ceiling one.
- Complete D01's host-qualified 20-second representative request comparison and
  D02's targeted validation, enumeration and seven-card evaluator measurements.
- Apply D03's conditional uncached eligibility and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

The smallest next verification task is to scope the portable, bounded public-range
verification and retained component measurements using preserved mathematical
fixtures, with exact inputs, budgets, host and evidence custody reviewed before
execution. This record authorizes no genuine calculation or harness rewrite.
