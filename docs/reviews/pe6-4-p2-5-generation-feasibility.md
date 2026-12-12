# PE6.4-P2.5 — Complete genuine equity generation feasibility

Date: 2026-12-11 (Asia/Yerevan). Decision owner: Arthur Harutyunyan.

**PROPOSED architecture and future workloads — independently reviewed, awaiting owner decision.**
**Current recommendation: Option 3, with a measured go/no-go gate and Option 2 fallback.**
Develop and independently validate an isolated direct seven-card evaluator first;
retain the accepted subset evaluator as the reference. Then use a narrowly scoped
Rust offline generator with bounded representative-level workers and one durable
journal writer, assembling the unchanged P2.3 source only after complete validation.
No evaluator, generator, benchmark, genuine calculation or later phase is authorized
by this document. All proposed choices below require owner approval.

## 1. Owner disposition, verified checkpoint and scope

The owner explicitly adopts Option B in the
[R3 assessment](pe6-4-p2-4-r3-acceptance-assessment.md): selected-case mathematical
evidence and limited timing observations are accepted as inputs to **P2.5 documentation
only**. P2.4 is accepted in that limited research scope. Original P2.4 and R2 Gate C
operational histories stay **FAILED / INCOMPLETE**. Missing runtime counters, failed
timing sample and successful receipts remain unavailable; the R2 findings
**0 Critical /2 Important /1 Minor remain open**, not resolved by this scoped decision.

Verified branch `feature/pe6-independent-verification`, initially clean including
untracked files, at accepted R3 HEAD
`a27900f76190443ec0c53bc331ea23e37d529ae0`.
R3 `bd36a44583a6e3cf02815d21f2122510592fb442` is an ancestor; the latest commit
adds only the R3 assessment. Protected source/controllers/fixtures/Cargo and failed
reports are unchanged. [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
is open/unmerged at this HEAD; [CI #81](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48762311855)
is completed/success, independently read through the GitHub connector. Ordinary
306 passed /0 failed /3 ignored is accepted historical evidence, not a new local run.

Governing context: AGENTS/README; approved [PRD](../PRD/poker-engine-prd.md),
[architecture](../architecture/technical-architecture.md), [roadmap](../plans/implementation-roadmap.md),
[mathematics](../specifications/mathematical-specification.md), ADRs
[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md),
[0008](../decisions/ADR-0008-genuine-payoff-source.md), accepted
[P1](pe6-4-p1-payoff-feasibility.md), [P2.1](pe6-4-p2-1-canonical-matchup-mapping.md),
[P2.2](pe6-4-p2-2-exact-outcome-representation.md),
[P2.3](pe6-4-p2-3-source-integrity.md) and original/R1/R2/R3 pilot records.
Relevant PE6 [value](pe6-1-independent-policy-value.md),
[response](pe6-2-best-response.md) and [quality](pe6-3-quality-metrics.md) records
keep genuine source provenance, independent quality verification and production
acceptance separate. Historical pending authorization statements are not current
authority; the new owner request controls only this assessment.

## 2. Accepted mathematics and exact workload

H=C(52,2)=1326; each has C(50,2)=1225 compatible opponents:
D=1624350 ordered private deals. Exchange has no fixed compatible identical pair,
so orientation-only gives812175. Accepted suit classes93769 and combined
representatives47008 come from P1/P2.1, not a new catalog computation. There are247
self-reversing representatives and nonuniform orbit sizes6/8/12/24/48.

Four private cards leave48 cards:
N=C(48,5)=48*47*46*45*44/120=**1712304** unordered legal boards.
Per representative: **3424608 seven-card evaluations**; currently21 five-card
evaluations per seven-card hand, hence **71916768 five-card evaluations**.
These are algorithmic calls, not measured machine instructions or elapsed cost.

| Scheme | Matchups | Boards | Seven-card evaluations | Current five-card evaluations |
|---|---:|---:|---:|---:|
| Ordered | 1,624,350 | 2,781,381,002,400 | 5,562,762,004,800 | 116,818,002,100,800 |
| Orientation only | 812,175 | 1,390,690,501,200 | 2,781,381,002,400 | 58,409,001,050,400 |
| Suit only | 93,769 | 160,561,033,776 | 321,122,067,552 | 6,743,563,418,592 |
| Combined | 47,008 | 80,491,986,432 | 160,983,972,864 | 3,380,663,430,144 |

Combined generation reduces work by **34.5547566372x** versus ordered deals,
**17.2773783186x** versus orientation-only, and **1.9947455752x** versus suit-only.
It is not a universal48x reduction. All47008, including247 self-reversing cases,
need genuine counts; W=L does not determine T.

Retain u32 W,T and checked L=N-W-T; exact shares(2W+T)/(2N), (2L+T)/(2N);
called utility S*(W-L)/N. Source is stack-independent, supporting approved
5/10/15BB configurations (S500/1000/1500, blinds50/100). Payoff symmetry does
not reduce2652 strategic information sets or alter joint chance weights, game,
information, CFR, utility or solver-quality semantics. No approximation or rounded
equity substitutes for exact counts.

### Reuse of four R2 canonical records — default NO

Default planning remains **all47008** fresh representatives. Limited Option B
acceptance did not approve records as inputs to a complete genuine source.
If reuse were separately approved,47004 fresh representatives would require:

- 80485137216 boards;160970274432 seven-card evaluations;
- 3380375763072 current five-card evaluations;
- saving6849216 boards, only **0.00850919%** of the default representative workload.

P2.3 can validate structural/count contracts of mixed records, not the truth of
their genuine outcomes. It has one dataset-level
generator claim and one evaluator claim, not per-record provenance. A changed
evaluator/generator cannot silently relabel old records as newly produced by it.
Reuse needs compatible rules/IDs/orientation/source identities, explicit historical
custody, and an owner-approved honest composite provenance policy/sidecar (or a
separately approved format change if required). Uniform fresh generation is simpler
than that policy burden for this negligible saving. Do not automatically reuse,
discard, regenerate or rewrite the accepted R2 evidence.

## 3. Actual current implementation inspection

| Source | Current behavior | Consequence / unmeasured opportunity |
|---|---|---|
| [cards](../../src/cards.rs) | Validated private u8 Card; rank-major ID4*rank+suit; ranks2–14, c/d/h/s; bit mask1<<id | Preserve exact encoding; no suit strength |
| [combos](../../src/combos.rs) | Two distinct sorted Cards; overlap via masks;1326 lazy combos | Validate once at public boundaries; no generic169-class equity |
| [evaluator](../../src/evaluator.rs) | evaluate_best checks count5–7 and all duplicate cards, then enumerates1/6/21 five-card subsets | Correct accepted reference; repeated validation and subset work are source-derived hypotheses, not profiled bottlenecks |
| evaluate_five | Again checks duplicates; fills rank counts[15] and ranks[5], sorts ranks and groups[(count,rank);5], detects flush/straight/wheel, selects category/kickers | Stack arrays and in-place sorting; no heap allocation on this production path |
| HandRank | Private category +[u8;5] tiebreak, derived lexicographic Ord; greater is stronger, suits never break ties | A candidate must return exactly equal ranks/ties, not only equal category |
| [equity](../../src/equity.rs) | LegalBoards owns remaining[Card;48], indices[usize;5], done flag; increasing index tuples stream each board exactly once | Bounded storage, no board-vector materialization; fixed four-card blockers |
| board_outcome/run_boards | Builds each player's seven cards, calls evaluate_best twice, compares ranks; checked u64 W/L/T/N updates | Independent per-representative work; no shared hot atomic outcome counters needed |
| exact_equity | Rejects overlap (lowest shared Card), checks cancellation/deadline before traversal, every board and before publication; validates exact N/conservation | Complete-only result; typed error carries completed_boards on cancellation/deadline, not a partial EquityResult |
| [outcomes](../../src/matchup_outcomes.rs) | Checked W,T, canonical binding and self-reversal; exact orientation reconstruction | Reuse sealed constructors, never unchecked records |
| [source](../../src/matchup_source.rs) | Owned immutable records, sealed reusable inventory, bounded encoder/decoder and domain-separated identity | Dataset integrity is not generation attestation |
| [utility](../../src/utility.rs) | i128 signed numerator and complete counts; quotient/remainder conversion, opposite seats | Do not introduce a second production conversion |
| [CLI](../../src/bin/equity-calculator.rs) | One release exact matchup,115s cooperative deadline, complete JSON output | Useful developer utility; per-matchup subprocess orchestration is unnecessary inside a full Rust generator |
| Cargo | Root library/edition2024 and pinned toolchain unchanged; sole direct dependency sha2=0.10.9 with force-soft | No worker/evaluator dependency currently installed or approved |

Potential repetition includes two rank scans per board,42 five-card rank/count/
group sorts, duplicate checking at both levels, and common board data across both
players and adjacent boards. Removing those operations might help, but their share
of wall time is unmeasured. Allocations in test/reference code are not evidence
of heap allocation in the production evaluator/kernel.

Input validation must remain at public boundaries. A future private path may
avoid redundant checks only where sealed Cards/Combos and the proven unique-board
iterator establish the same preconditions; it must not expose unchecked public
construction or weaken invalid-count/duplicate errors.

## 4. Existing measurements and scope

[R3](pe6-4-p2-4-r3-acceptance-assessment.md#9-timing-reconciliation-and-limits)
reconciles the following deliberately selected fixtures, not a representative
benchmark of47008 classes:

| Case | Internal ms | External CLI ms |
|---|---:|---:|
| A |8936.7596|9107.6699|
| B |9415.8186|9522.5866|
| C |9165.7447|9279.6371|
| D |10627.4078|10733.2440|
| E |9920.4369|10032.0336|
| F |10477.8293|10576.5633|

Internal total58543.9969ms, mean9757.3328166667ms, median9668.12775ms;
external CLI total59251.7345ms; helpers721.6614ms; failed caller79492.4992ms;
residual19519.1033ms includes subsequent failure handling, not the missing
failed18s sample. External minus internal totals707.7376ms are different timing
scopes, not an isolated process-creation benchmark. Do not project the old
PowerShell residual as Rust-native generator overhead.

Separate [original pilot](pe6-4-p2-4-genuine-equity-pilot.md) A internal observation:
**2887.8493ms**. [Accepted PE3 evidence](pe3-final-acceptance.md) retains A1
10.476974s, A2 5.3753623s, B1 6.8079724s, C1 6.1947303s kernel clocks, and
[PE3 direct request](pe3-operational-acceptance-decisions.md)4.6698828s on its
different request clock. These contexts must not be pooled into a representative
average. No cause of their variation is established. Historical supervised
durations include additional orchestration and are not substituted for kernel
durations. No new measurement, profile or benchmark occurred.

## 5. Sequential cost scenarios — arithmetic only, not feasibility guarantees

For R47008 and assumed duration t: seconds=R*t, hours=seconds/3600,
continuous days=seconds/86400. Observed t values below are individual historical
or selected-pilot observations, not population bounds; the fresh mean is only
the six-case arithmetic mean. The minimum-duration row is the fastest retained
relevant observation, not a promised lower bound or a guaranteed rate.

| Calculation/request scenario | Seconds/rep | Projected seconds | Hours | Continuous days |
|---|---:|---:|---:|---:|
| Original P2.4 A (historical minimum duration) | 2.8878493 | 135752.020 | 37.709 | 1.571 |
| PE3 direct request (different clock scope) | 4.6698828 | 219521.851 | 60.978 | 2.541 |
| PE3 A2 kernel | 5.3753623 | 252685.031 | 70.190 | 2.925 |
| PE3 B1 kernel | 6.8079724 | 320029.167 | 88.897 | 3.704 |
| PE3 C1 kernel | 6.1947303 | 291201.882 | 80.889 | 3.370 |
| PE3 A1 kernel | 10.4769740 | 492501.594 | 136.806 | 5.700 |
| Fresh six-case minimum | 8.9367596 | 420099.195 | 116.694 | 4.862 |
| Fresh six-case mean | 9.7573328 | 458672.701 | 127.409 | 5.309 |
| Fresh six-case maximum | 10.6274078 | 499573.186 | 138.770 | 5.782 |
| Conservative calculation assumption (not a bound) | 15.0000000 | 705120.000 | 195.867 | 8.161 |

The15s row is a deliberately conservative **illustrative calculation assumption**,
not a measured rate, proven worst case, or owner-approved execution allowance.
It still excludes overhead. Even the largest observed sample is not a bound.

Complete wall model:
`T = T_calc/(P*eta*s) + T_startup_and_coordination + T_persistence + T_assembly_and_validation + T_independent + T_recovery`.
Here s is a possible future evaluator speedup, **unknown**; no numeric optimization
speedup is assumed. P/eta are hypothetical below. Startup/worker coordination,
checkpoint writes, source validation, independent verification and recovery costs
are unmeasured for the new design: **unknown, not zero**. They need separate
observations before a full-generation time budget. Failure recovery may consume
new attempts/boards; no retries are embedded in the base47008 calculation.
No row predicts or guarantees completion within the displayed time.

## 6. Parallelism choices and hypothetical costs

| Choice | Benefit | Cost/risk | Disposition |
|---|---|---|---|
| A: sequential representatives | Simplest deterministic baseline, minimal coordination | Days in the fresh illustrative scenarios | Supported baseline/fallback |
| B: fixed representative worker pool | Independent exact tasks; local evaluator/counters; amortizes process startup | Scaling, contention, thermal/load variability and persistence stalls unknown | **Recommended** |
| C: partition boards within one matchup | Can accelerate a single request, finer load balancing | Needs a new audited partition/reduction interface; original API has no partial board-range result | Defer until representative-level pool is measured |
| D: nested parallelism | More scheduling freedom | Oversubscription, cancellation/budget complexity and more state | Not justified now |

Use standard-library scoped threads plus bounded coordination first; immutable
catalog/inventory can be borrowed, each worker owns its state. A dependency such
as Rayon is an optional architectural alternative, requiring separate approval and
evaluation of its explicit pool/queue behavior. No claim about its current version,
license, maintenance or measured speed is made and none is installed. There is
no need to select an external evaluator library from remembered benchmarks;
a named dependency investigation, if desired later, must be scoped and current.

P is an explicit owner-approved configuration input with an admission cap, not
an inferred hardware property or automatic16-worker setting. No current core count,
OS setting, affinity, deployment infrastructure or alternative environment was
inspected. Default planning supports P1; actual P selection follows measurements
and the approved host's available capacity. No linear scaling assumption.

Illustration using the fresh-mean sequential calculation458672.7010458667s:
`T_calc = T_seq/(P*assumed_eta)`. One worker has100% efficiency.

| Workers | Hours at50% efficiency (P1 uses100%) | Hours at75% | Hours at90% |
|---:|---:|---:|---:|
| 1 | 127.409 at 100% | — | — |
| 2 | 127.409 | 84.939 | 70.783 |
| 4 | 63.705 | 42.470 | 35.391 |
| 8 | 31.852 | 21.235 | 17.696 |
| 16 | 15.926 | 10.617 | 8.848 |

All efficiencies are assumptions, not observed scaling, and all overhead terms
remain additional. For example P8/75% gives21.235 calculation hours; it does not
promise that this host supports8 workers or finishes in a day. Parallelism alone
could make a one-off dataset plausible; its suitability is not established.

## 7. Exact evaluator alternatives and recommendation

| Candidate | Correctness/development implications | Performance/memory evidence | Recommendation |
|---|---|---|---|
| A — Existing subset evaluator | Accepted census, category/tiebreak fixtures, differential tests and genuine outcomes; lowest change risk | Current42 five-card calls/board; historical/pilot rates only | Preserve as production baseline until a candidate is accepted; retain as slow reference afterwards |
| B — Direct seven-card rank/suit evaluation | Separate histogram/presence/per-suit masks; must preserve every HandRank component | Eliminates21-subset decomposition algorithmically; **speedup unmeasured**, small bounded scratch proposed | **Preferred isolated optimization investigation** |
| C — Lookup/perfect-hash | Needs construction/provenance, immutable table identity, exact ordering and initialization policy | Table size/initialization/cache effects unknown until a concrete scheme is selected | Defer; not a free or automatically faster replacement |
| D — Partial board/card-state reuse | Shared board masks/histograms or incremental updates; more index/state invariants | Might remove repeated scans; cost of copying/updating/cache lookup unknown | Consider narrowly after direct evaluation, not a new global cache by default |
| E — External exact library | License, deterministic ties/order, transparent validation, maintenance and source/build identity must be vetted | No reliable candidate-specific benchmark/memory evidence established here | Separate research if needed; no named library selected |

Direct evaluation must handle straight flush before flush/straight, wheel and
multiple straights, highest quads/kicker, two trip ranks for full house, top five
flush ranks out of6/7 suited cards, highest two pairs among three, and all kickers.
Suits never break ties. A category-only agreement is insufficient.

**Prefer Option3 conditionally:** the full current workload includes3.380663430144
trillion five-card evaluations. Removing a structural21-fold subset decomposition
is a credible optimization opportunity with application relevance, but **not a
claim of21x speedup**. An isolated candidate can be checked against a preserved,
independent algorithm before generator integration. This is worth investigating
before committing sustained generation work.

This is not a requirement to replace the evaluator at any cost. Proposed go/no-go:
zero exact-rank mismatches and at least2x median throughput improvement in the
specified small rank benchmark, then verify that full-matchup work benefits.
The2x threshold is an owner-reviewable engineering decision proposal, not a measured
result or correctness tolerance. If benefit is smaller, implementation cost grows,
or validation fails, stop and reconsider Option2 with the accepted evaluator.
No default switch, automatic fallback/retry after partial genuine work, or library
API change is authorized. Only owner acceptance may activate a faster production path.

Keep five/six-card public behavior unchanged; a new checked internal seven-card path
can return the same private HandRank contract. Preserve the public exact_equity
signature/control/errors and complete-only publication. Keep the old evaluator
available for explicit differential/reference mode. Do not make an evaluator
failure silently launch the reference and double an authorized attempt.

Reference independence: do not implement the candidate by calling evaluate_five,
share its group-sorting logic, or replace the existing independent reference tests.
Sharing the accepted Card encoding and HandRank comparison is intentional; fixed
hand-reasoned goldens, the independent differential fixtures and existing census
limit shared representation/classification defects. Passing a census of five-card
reference hands alone does not prove the direct seven-card algorithm.

## 8. Proposed future correctness contract — zero work executed here

Every row below is **PROPOSED**, needs explicit implementation/workload approval,
and is separate from performance and genuine equity. One listed pass has the
finite counts shown. Before authorization, freeze cumulative local RED/GREEN/final
and existing-CI invocations; no unbounded reruns or hidden duplicate coverage.
Suggested implementation envelope: at most2 full local passes of each new corpus;
CI repetitions need their separately recorded publication/verification allowance.
Existing CI platforms/configuration are not changed.

| Workload / purpose | One-pass exact count | Proposed resource/stop rule | Acceptance |
|---|---:|---|---|
| Independent boundary/category/kicker fixtures | 256 cases:192 valid (64 each5/6/7 cards),64 invalid (32 count,32 duplicates) | <=120s,256MiB scoped data,<=1MiB diagnostics; stop on mismatch/budget | Exact expected rank/error; all rare cases in section7 and board-only ties covered |
| Deterministic seven-card differential corpus | 65536 unique hands;65536 reference+candidate comparisons; reference1376256 five-card calls | <=120s,256MiB,1MiB diagnostics; fixed predeclared corpus, no retries | Zero full HandRank mismatches |
| Metamorphic checks on a fixed1024-hand slice | 24 global suit maps each=24576 comparisons;4 fixed input permutations each=4096; total28672 | <=120s,256MiB,1MiB diagnostics; actual transformed identities checked | Exact equality with reference and original ranks |
| Bounded exhaustive hand subspace | Fixed2 distinct cards plus every5 from a predeclared14-card set disjoint from them: C(14,5)=2002 | <=60s,256MiB,1MiB diagnostics | Zero mismatches; **not** a full matchup or all seven-card coverage |
| Mandatory existing five-card census | 2598960 five-card hands | Ordinary existing workflow and its accepted guards; no ignored flags | All9 independently fixed category counts and total unchanged |
| Existing evaluator/equity differential and error regressions | Existing selected ordinary targets, unchanged | Approved ordinary suite under the future implementation authorization | No regressions; census/differential independence retained |

The65536+28672+2002 seven-card comparisons total96210 and2020410 reference
five-card calls per pass (excluding fixtures/census). Full C(52,7)=133784560
differential hands would require2809475760 reference five-card calls plus candidate
work; it is not the default proposal. No broad exhaustive seven-card run is granted.
Future corpus construction is not a canonical matchup catalog or a genuine board
enumeration; its exact fixed inputs must be retained before execution.

All public input sizes/errors, rank order, tie equivalence, suit/permutation
invariance and private constructor semantics must pass. Add new mathematical
coverage to the ordinary local/CI selection when implemented, without changing
platforms; do not substitute ignored benchmarks for mandatory coverage.
Full exact-matchup differential calls require the separate gate in section15.

## 9. Board-level opportunities and boundaries

- A board-only five-card subset appears in both players'21 subsets. Sharing just
  that rank saves at most1 of42 five-card evaluations per board (~2.38% of that
  call count), not a measured2.38% elapsed gain. It is less compelling than direct
  evaluation and does not justify a large cache on its own.
- With direct evaluation, create one board histogram/suit state and extend it
  independently with each two-card hand. Copy/update costs, mutation isolation
  and exact kickers need tests. Do not assume sharing alone is faster.
- Adjacent boards share prefixes. Incremental state or straight bitmasks can
  reduce repeated counting, but must exactly undo cards and preserve blockers.
- An internal trusted path may avoid duplicate validation only after public
  overlap validation and the iterator's no-duplicate proof; all public validation
  remains. Do not weaken checks for benchmark speed.
- Partitioned board work must be disjoint and cover exactly C(48,5), with integer
  W/L/T reduction and approved per-board cancellation checks. It needs a separately
  reviewed range/partition API; no current partial-result API is assumed.
- A count of unique seven-card ranks/hands is not the number of actual board
  enumerations. Caching or a table does not make80491986432 board comparisons
  disappear without a new proven algorithm. No approximation is the default.

## 10. Recommended offline Rust generator — PROPOSED

```mermaid
flowchart LR
    A[Accepted immutable canonical catalog] --> B[Fixed plan and admission journal]
    B --> C[Bounded representative workers]
    C --> D[Single validated result writer]
    D --> E[Durable journal and checkpoints]
    E --> F[Complete ordered assembly]
    F --> G[Existing P2.3 validation]
    G --> H[Immutable complete source plus provenance]
```

Prefer a narrow developer generator executable wrapping cohesive internal library
logic and the accepted exact-equity/outcome/source APIs. It remains an explicit
offline engineering operation, not a server, web-backend job API or solver request.
A sequential mode is the same mechanism with P1; bounded workers are an extension
of task scheduling, not a new game/equity model.

Before workers start, bind the immutable plan, catalog/IDs, generator/evaluator
source/build/executable identities, control policy, output root and approval
reference. Build/validate the catalog once and prepare the reusable SourceInventory
once. Their future structural budgets must be explicit: one accepted catalog
2256384 applications plus47008 mapping associations*48=2256384, total4512768,
if those exact current paths are used. Nothing was built here.

Workers own matchup counters, scratch and EquityControl. The shared catalog is
immutable; no shared outcome mutation/locks in the per-board hot loop. The
coordinator alone admits IDs and writes results. Proposed bounds: queued tasks<=P,
active<=P, completed-result queue<=2P; therefore up to4P admitted-but-not-durably-
committed tasks can exist. Count **all** admitted work, including queued items.
Bound queues and handle backpressure without admission/result deadlock.

Results arrive out of order but are stored by stable catalog ordinal; final output
uses exact sorted tuple order, never arrival order. Checked integer admission,
board-reservation and completion counters remain deterministic. On error/panic:
stop admission, signal cooperative cancellation, drain/join workers and durably
record every admitted task's state. Already complete validated results may be
retained while the session is failed; partial mathematical results never become
a complete record. Blocking I/O/uncooperative termination is not given a hard
time/parent-death guarantee. No nested pool or extra PowerShell layer.

Compare alternatives: PowerShell subprocess-per-matchup repeats external
orchestration/evidence overhead and the failed controller's complexity; a Rust
sequential CLI is the simplest useful baseline; bounded native workers offer
parallel tasks and direct structured results. A database/cloud/service/process-
supervision framework is unnecessary for a sub-megabyte final dataset.

## 11. Durable recovery and conservative consumption

Use a single append-only framed journal with bounded event size, checksums,
sequence/ordinal and one writer. Admission is durably flushed/read back **before**
dispatch. Completion is committed only after N/count/self-reversal/identity checks.
Keep the actual calculation, scheduler/wait, persistence, validation and session
clocks separate. Retain actual counters and the value/limit/measurement instant
that triggers a failure, even when the task's mathematics completed.

Per representative distinguish planned, admitted/reserved, running, mathematically
complete, validated, durably committed, failed/cancelled and unknown-after-crash.
An atomic-looking file name is not a durability proof; future fault fixtures must
test flush/read-back, torn tails, conflicting duplicates and crash windows.
Preserve a bad/torn tail as evidence; recover only a verified committed prefix,
never reinterpret an incomplete checkpoint as a complete source.

Completed verified IDs may be reused on an explicitly authorized resume with the
same plan/generator/evaluator/format/catalog identities and compatible control
policy. Reject changed identities, conflicting duplicate W/T, unknown journal
versions and silent missing IDs. Session IDs are new; cumulative generation
identity and consumption persist. Do not rewrite the entire dataset per result.

A crash can lose live per-board progress. The current exact_equity API exposes
completed boards on returned control errors, not an in-flight progress callback.
Therefore reserve/charge a full N for every admission; retain actual complete or
returned-error counts where available, otherwise **unavailable**, not zero.
A lost admitted task is not automatically refunded/retried. Base authorization
for47008 attempts cannot silently cover recomputation: an additional attempt for
an incomplete ID needs explicit new continuation authority and board/time budget.
Outstanding reservations/results are reconciled before any new admission.

Per-record files create47008 filesystem entries; metadata cost is unmeasured.
Chunks amortize writes but risk losing uncommitted results. Recommend the journal
first, with optional compact ordered checkpoint segments every1024 committed
representatives (<=46 segments), only after persistence measurements. Per-result
durability remains, or any batch durability window must be explicitly approved
and charged conservatively. Compaction writes a new verified checkpoint and
retains the old verified recovery point until the replacement is committed.
No claim of universally atomic multi-file/rename durability is made.

## 12. P2.3 source compatibility and mixed-provenance limits

Actual format:52 fixed bytes (20-byte framing/header +32-byte content digest),
manifest176–356 bytes, and12 bytes/record: canonical tuple[4]+W u32 LE+T u32 LE.
Thus47008 records are564096 bytes; a complete encoded source is
**564324–564504 bytes**, bounded by existing MAX_SOURCE_BYTES564504.
Raw logical W/T alone is376064 bytes, not the complete encoded source.

Reuse `CanonicalOutcomeRecord`, `encode_candidate`, sealed SourceInventory and
`SourceCandidate::validate(expected_identity,...)`; retain existing semantic
versions/rules/card/combo/canonical/orientation/denominator/coverage checks,
sorted unique identities, self-reversal W=L, exact W/T bounds, no trailing bytes,
expected identity and immutable owned output. Encoder acceptance of a prefix is
not complete-source acceptance: validation rejects missing inventory coverage.

No wire-schema change is needed for uniformly fresh output. There is an explicit
integration detail: encode_candidate returns bytes, while validation requires an
externally supplied **SourceIdentity**, not a generic whole-file SHA. Current
derivation is private: domain-separated source hash binds header, full manifest
and content digest; the content hash binds record bytes and its accepted domain.
A future generator must compute the expected identity through that normative
specification or an owner-approved narrow read-only derivation adapter. Prefer
the small adapter to duplicating framing logic; approve that API change explicitly
in the generator task, while leaving versions/validation unchanged.
Do not treat identity calculated from untrusted bytes as genuine attestation.

The manifest has one generator and evaluator claim and a declared-generation
method. A complete `IntegrityValidatedSource` still establishes integrity,
**not generation provenance**. Retain the approved plan, executable/source identities,
journal, complete coverage/count evidence and independent generation review as the
provenance chain. Journals use a distinct internal version/domain and are never
loadable as a complete P2.3 source. Consumer/provider/solver integration is P2.7.

## 13. Storage and memory model — payloads versus runtime measurements

| Item | Source-based arithmetic / proposed envelope | Limitation |
|---|---|---|
| Catalog representative card payload |47008*4=188032 bytes (accepted P2.1 payload) | Construction scratch/vector capacity separate |
| Logical W/T |47008*8=376064 bytes | No keys/header/provenance |
| Encoded identity+W/T records |47008*12=564096 bytes | Not the owned Rust struct size |
| Final framed source |564324–564504 bytes | Metadata-length dependent; unmodified schema |
| Owned CanonicalOutcomeRecord |47008*sizeof(record); illustrative16 bytes gives752128 | Includes self-reversing bool/padding; verify actual size/capacity in future build |
| Reusable SourceInventory |47008*sizeof(CanonicalMapping); illustrative24 bytes gives1128192 | Includes original/canonical/orientation/bool/usize; not an ABI promise |
| Seen bitmap |ceil(47008/8)=5876 bytes | Existing completeness check |
| Kernel per worker |48 Card IDs +5 usize indices +bounded evaluator arrays/counters | No per-board heap; true stack frame/compiler temporaries not measured |
| Task/result queues |<=P ordinals and<=2P bounded results, plus<=P active | Include all capacities and wrapper/header sizes |
| Optional evaluator lookup |B_table unknown | No chosen table or invented library memory figure |
| Journal example |2 events/rep *256-byte **proposed maximum**=24068096 bytes (22.953125MiB) | Extra session/failure events require reserved allowance; repeated attempts increase it |
| Checkpoint segments |<=46 at1024 records/segment; raw records total564096 bytes | Headers/digests/retained generations add storage |
| Final validation |Encoded input +owned records +inventory +5876 bitmap +hash buffers; catalog/scratch counted if retained | SourceBudget already tracks capacities; avoid candidate copies |
| Evidence/provenance |Plan/source identities, compact per-task counts/times and bounded errors | No per-board log across80b boards; not the old verbose JSON controller |

As an **illustration**, catalog +logical W/T +16-byte owned records +24-byte
mappings +maximum encoded buffer +bitmap +4096 margin totals3018892 bytes.
Some terms may coexist only during assembly, others may be unnecessary duplicates;
this is not a measured peak or a layout guarantee. A provisional64MiB scoped
domain-data ceiling is plausible for approval/testing, not a process RSS claim.
Model process memory as domain capacities +P*thread-stack/runtime cost +shared
optional table; stack/runtime overhead remains unmeasured. Historical ~4MiB CLI
samples do not predict a native multithreaded process or candidate evaluator.

A provisional64MiB journal/checkpoint/provenance disk envelope could cover the
24.1MB two-event journal plus checkpoints, final source and bounded metadata, but
must be validated against chosen event size, failures, compaction generations
and recovery allowance. No overhead beyond that example is silently free.
Do not allocate a dense1624350*f64 payoff array (12994800 bytes/config) for generation;
such materialization is unnecessary and remains a separate consumer question.

## 14. Operational obligations and proportionate future controls

| Existing finding / future requirement | Prospective native design response | Enforcement kind |
|---|---|---|
| Important1:18s processing failure | Measure calculation and persistence/assembly separately; approve realistic shared session budget from observations, no arbitrary18s secondary gate | Future time budget cooperative; observations not a retroactive waiver |
| Important2:missing counters/failed sample | Durable admission reservations, success/failure snapshots, actual triggering value/limit/time, recovery unknown labels | Journal integrity/accounting enforced; crash-instant live values may remain unavailable with conservative charge |
| Minor:failed canonical count0 | Count attempted, mathematical complete, validated, committed and distinct canonical IDs separately from authoritative journal | Checked deterministic summaries, not raw-attempt projection |
| Long running sessions | Versioned verified checkpoints, identity-compatible explicit resume and preserved cumulative budgets | Reject incompatibility/duplicate admission; no implicit retry |
| Full source/provenance | Complete47008 sorted records, P2.3 validation, approved generation ledger and independent review | Integrity checks enforce data contract; provenance remains separate review |

All three R2 findings are **still open now**. The proposed design must actually
implement and validate these responses before P2.6 execution; it does not resolve
history by describing them.

Minimal control set: exact admitted-ID/attempt cap; N-reserved board cap; approved
P; bounded queues; existing per-task cooperative deadline/cancellation; total
session/generation wall budget; bounded journal/evidence bytes; cumulative
admitted/completed/failed accounting; explicit resume authority and errors.
Configured admission, queue and byte limits can be enforced inside the application.
Cancellation/deadlines are cooperative. Allocated capacities are scoped estimates;
RSS/output sampled observations are not hard limits. Flush/I/O/abrupt process death
have no new hard termination or parent-death guarantee. Do not introduce OS-specific
supervision, security investigations or replacement legacy infrastructure.

No full-generation wall cap or worker count is accepted yet: approve them only
after the chosen evaluator/persistence/scaling evidence. Base full-generation
reservation is exactly47008*N boards, not unlimited resumptions. Valid mathematical
records can remain retained pending durable completion after an operational failure;
they never imply the overall session/source succeeded. Real failures and unknowns
must be recorded rather than hidden by loosening thresholds.

## 15. Small future performance/fault assessment — all separately authorized

Current evidence suffices to choose **architectural direction**, not a production
speedup, worker count, full-generation budget or final evaluator acceptance.
Propose the following gated experiments; none ran here. Avoid the old controller.

| Experiment | Exact proposed work | Controls / evidence / decision |
|---|---|---|
| Rank-only reference vs candidate | Fixed4096-hand slice from correctness corpus.1 warmup +3 measured passes each implementation =32768 total seven-card calls; reference344064 five-card calls | <=120s total,256MiB scoped,1MiB output; same release build/settings, retain corpus digest and rank checksum, separate validation/timing; zero mismatches, proposed candidate median<=0.5 reference |
| Complete matchup differential |6 distinct representatives selected deterministically as below; exactly1 reference and1 candidate enumeration each=12 calls/20547648 boards. No full-matchup warmup | New explicit genuine approval,115s cooperative/call, no retry; retain exact W/L/T, identities, internal/external scope and counters. Proposed <=1560s batch planning cap,256MiB scoped data/16MiB evidence; stop first mismatch/control failure. This cap is not a promise or a new authorization |
| Minimal scaling test |Only after prior checks: same6 unique representatives on candidate P2, each once=6 further calls/10273824 boards | Separate explicit permission; compare all counts to prior results; same finite controls, proposed <=840s batch cap; record throughput, persistence, waiting and memory. Skip with recorded reason if approved host cannot support2 workers; do not infer success/scaling |
| Persistence-only comparison |2 strategies (per-result journal vs batches16),1 warmup+3 measured passes each,256 synthetic representative-shaped fixtures/pass;2 events each=4096 events total | No canonical construction/equity. Proposed<=256 bytes/event=1MiB raw event payload,4MiB scoped disk,60s. Label synthetic, retain checksums, flush/read-back times and crash semantics; no fabricated production source |
| Recovery/state-machine fixtures |8 failure classes*32 synthetic task states=256 fixtures | Proposed<=60s,64MiB scoped/4MiB disk; test admission-before-dispatch, worker panic, cancellation, torn tail, conflict, identity mismatch, pre/post-flush interruption and summary/assembly failure; no genuine work |

The6 genuine inputs must be frozen before approval using the already accepted
catalog: lowest lexicographic representative in each orbit6,8,12(non-self),24,48,
plus lowest self-reversing representative not already selected. Reject duplicate
IDs and record literal cards/keys/source identity in that future plan; this
assessment does not pretend those inputs have already been materialized.
The set includes a self-reversal and multiple structures; if selection lacks a
required structure, amend the finite plan for owner review before execution.
No new catalog is built to choose them now.

Maximum proposed full-matchup assessment if both genuine gates are approved:
**18 calls /30821472 boards**, not18 calls plus hidden warmups. Reference/candidate
sequential data provide the comparison for P2; no P4/P8/P16 measurement matrix is
needed initially. Efficiency>=50% at P2 is a **proposed** practical gate for more
workers, not an acceptance fact; if worse, measure scheduling/persistence contention
within a new approved scope before growing P. Mathematical agreement remains exact.

Existing A–F evidence stays historical comparison, not a command to rerun the old
PowerShell experiment. Benchmark medians/checksums must prevent dead-code elimination
and distinguish setup/validation, pure rank/equity, scheduling, flush, final source
validation and independent verification. Timing comparisons need compatible
compiler/settings/context and explicit limitations, not a statistical SLO claim.

## 16. Recommended sequence and owner decision matrix

| Option | Correctness / complexity | Performance scenario and memory | Evidence/maintenance/architecture consequences |
|---|---|---|---|
|1:existing evaluator,sequential |Lowest math risk; simple offline journal |Fresh mean illustration127.409 calculation h +unknown overhead; bounded kernel scratch |No evaluator maintenance; still needs durable generation/provenance implementation |
|2:existing evaluator,bounded Rust pool |Retains accepted mathematics; moderate scheduling/recovery work |E.g P4/75%=42.470h or P8/75%=21.235h, assumptions only; memory scales with workers/queues |Lowest-risk efficient fallback; no new dependency needed, scaling not measured |
|3:validated faster exact evaluator +pool |Higher isolated category/kicker validation cost, then same generator |T_seq/(P*eta*s), s unknown; no asserted speedup/table footprint |Recommended staged investigation; preserve slow reference and compatible public math; accept candidate before generation relies on it |
|4:vetted external exact evaluator +pool |License/semantics/source/table provenance and dependency review |No reliable candidate-specific rate/memory numbers available |Potential later research; no named dependency or measured benefit selected |

**Smallest recommended next task (PROPOSED):** an isolated checked direct
seven-card evaluator task, retaining the old reference, with a focused written
design/approval and the finite correctness allocation in section8. Implementation
and any workload require their own approval; performance/genuine gates are
separate. No generator implementation starts automatically under that task.

Then: accept or reject candidate from correctness and small rank benchmark;
approve the modest matchup/scaling evidence only if needed to choose cost/worker
budgets; otherwise use Option2. Separately approve one cohesive Rust generator/
journal/source-assembly implementation with synthetic recovery tests and the
explicit SourceIdentity adapter decision; then review a complete finite P2.6
generation plan. Only after those gates approve actual complete generation.
Complete-source validation and independent provenance review precede acceptance;
P2.7 provider/solver integration remains separately gated. These are recommended
work units, not newly authorized roadmap phases or mandatory new document tracks.

Concrete owner decisions:

1. Accept/revise Option3's isolated optimization investigation versus Option2 now.
2. Approve the next focused design/implementation scope and finite correctness
   repetitions; no evaluator default switch or genuine work by implication.
3. Decide later whether to authorize the rank-only and genuine/scaling experiments.
4. Approve generator/journal/control design, identity integration and explicit
   resume policy after evidence, retaining unchanged P2.3 wire format.
5. Default to47008 fresh records; reuse needs separate explicit provenance approval.
6. Separately accept actual worker/time/storage budgets and P2.6 execution plan.

## 17. Uncertainties, review and verification

Open: actual candidate speedup and correctness; sustainable parallel efficiency;
approved worker capacity; per-worker stack/runtime and optional-table memory;
persistence/flush/validation overhead; full-inventory timing variation; fault/
resume durability; truthful current-versus-historical generation provenance; total
wall/storage budgets. None is supplied by a cost projection or integrity digest.
Research result acceptance is not full-source, solver-quality or production approval.

One fresh independent read-only assessment review completed on2026-12-11
(`/root/p25_independent_assessment`): **0 Critical /0 Important /0 Minor open**.
One Minor ambiguity about the six-case set's self-reversal coverage was corrected
and verified. The reviewer independently checked source grounding, arithmetic,
format/identity compatibility, prospective budgets, recovery and authority limits;
only file/Git inspection and scalar arithmetic were performed.
Existing R2 operational findings remain **0 Critical /2 Important /1 Minor open**.
The clean assessment review does not resolve them.

Documentation checks: strict UTF-8 decoding,28 local file references including the
R3 timing section, no replacement characters or trailing whitespace, and
`git diff --check` passed. Tracked comparison against accepted HEAD is empty;
all protected paths and historical reports remain unchanged. Git emits the
existing permission warning for the external user ignore file; no configuration
or permissions were changed.

Final Git status: branch `feature/pe6-independent-verification`, HEAD
`a27900f76190443ec0c53bc331ea23e37d529ae0`, with exactly one untracked addition:
`?? docs/reviews/pe6-4-p2-5-generation-feasibility.md`.
No staging or commits. No source/test/Cargo/CI/environment/security/hardware/
deployment change, SHA/evaluator/engine workload, benchmark/profile or genuine
calculation was executed. Scalar combinatorial and cost arithmetic only;
no stage/commit/push/merge/deploy. Stop at owner review.

