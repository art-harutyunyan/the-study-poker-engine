# PE6.4-P2.5-B2 — Shared-kernel matchup validation design

Date: 2026-12-11 (Asia/Yerevan). Owner: Arthur Harutyunyan.
**Gate1 design retained below; Gate2 subsequently owner-approved.**
Current implementation/evidence is chronological section11. Gate3 genuine
execution remains unauthorized; the proposed execution criterion/limits require
separate concrete approval.
Independent design/builder review: **0 Critical /0 Important /0 Minor remaining**.

## 1. Chronological owner acceptance and verified checkpoint

The B2 request explicitly accepts and closes [B1](pe6-4-p2-5-b1-rank-performance.md)
after external review0/0/0, successful CI#84 and the valid single rank experiment:
32,768 calls,40,960 exact comparisons,204,800 tiebreak checks, zero discrepancies.
Accepted reference/candidate medians19.3525/0.9445ms and20.489677078x ratio
(~95.1194936055% reduction) are **rank-only** observations, not equity speedup.
Candidate production adoption remains unauthorized. Historical P2.4/R2 failures
and **0 Critical /2 Important /1 Minor open** findings remain unchanged.

Verified branch `feature/pe6-independent-verification`, initially clean including
untracked files, HEAD **`752366b2f5c8f1ab654d55c546a4630e4c94d3af`**.
Accepted A `3e74decd47034274b780fc2dbddf7c3d2bd214fd` is an ancestor.
The B1 commit changes exactly its document, tests.rs child declaration and
rank_performance.rs; no reference/candidate algorithm or equity change.
[PR#9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
is open/unmerged at this head.
[CI#84](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48785297669)
completed/success. Existing jobs/logs inspected read-only:

| Job | ID | Results across26 ordinary targets |
|---|---:|---|
| Verify (windows-latest) |149983983876 |307 passed /0 failed /4 ignored; A correctness and census passed; B1 ignored |
| Verify (ubuntu-latest) |149983984333 |Same counts and dispositions |

This inspects existing CI, not OS settings. B1 and A allowances are exhausted;
no reuse. New Gate2 ordinary allocations below require fresh owner approval.

Governing unchanged context: AGENTS/README; approved [PRD](../PRD/poker-engine-prd.md),
[architecture](../architecture/technical-architecture.md), [roadmap](../plans/implementation-roadmap.md),
[mathematics](../specifications/mathematical-specification.md), ADRs
[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md),
[0008](../decisions/ADR-0008-genuine-payoff-source.md), accepted
[PE2](pe2-final-acceptance.md), PE3 evidence reconciled by
[P2.5](pe6-4-p2-5-generation-feasibility.md), [P2.1](pe6-4-p2-1-canonical-matchup-mapping.md),
[P2.2](pe6-4-p2-2-exact-outcome-representation.md),
[P2.3](pe6-4-p2-3-source-integrity.md), original/R1/R2 pilot records and
[R3](pe6-4-p2-4-r3-acceptance-assessment.md), plus [A](pe6-4-p2-5-a-direct-seven-card-evaluator.md)
and B1. Previously inspected mathematical bodies remain unchanged; historical
plans do not grant current execution authority.

## 2. Actual kernel and alternatives

[Equity source](../../src/equity.rs) currently provides:
- LegalBoards: fixed remaining[Card;48], increasing five-index tuples, no board heap.
- board_outcome: builds two seven-card arrays, calls evaluate_best twice, preserves
  the first evaluator failure and actual board in EquityError.
- run_boards: control.check(0), zero checked counters, then **every** board checks
  control before board_outcome/record; publish validates full N then rechecks control.
- exact_equity: lowest shared Card rejection **before** cancellation/deadline,
  then control.check(0), LegalBoards construction and run_boards.
- EquityControl: cancellation precedence over deadline, available completed_boards.
- EquityResult: private checked u64 W/L/T/N; atomic record updates; N=1,712,304,
  conservation and exact numerators validated before result publication.

[Reference](../../src/evaluator.rs) and [candidate](../../src/evaluator/direct_seven.rs)
keep whole-input duplicate checks and identical private HandRank semantics.
Candidate currently has pub(super) function visibility inside a private cfg(test)
module. [Cards](../../src/cards.rs), [combos](../../src/combos.rs),
[canonical mapping](../../src/matchup_symmetry.rs) and
[outcome arithmetic](../../src/matchup_outcomes.rs) preserve existing identities.
Current tests already exercise fixed boards, cancellation prefixes, typed errors,
incomplete publication and synthetic complete counts. No replacement generator,
counter system or evaluator is needed.

| Option | Trade-off |
|---|---|
| Shared private generic evaluator injection | One validation/enumeration/count/publication path, static dispatch; small explicitly reviewed production refactor. **Recommended** |
| Duplicate candidate equity loop | Risks drifting controls/counting/order and unfair comparison. Reject |
| Per-board runtime mode/function-pointer dispatch | More hot-path overhead and premature selector surface. Unnecessary |
| Remove candidate test-only boundary | Expands adoption scope. Reject |

## 3. Proposed exact five-file scope and interfaces

Future Gate2 scope, not modified now:

1. This document: actual approval, plan, selector evidence, verification and later results.
2. `src/evaluator.rs`: keep private cfg(test) direct_seven module; add only
   cfg(test) crate-private re-export `evaluate_seven_candidate`.
3. `src/evaluator/direct_seven.rs`: change evaluate_seven visibility from
   pub(super) to pub(crate) **inside that cfg(test) module**; algorithm body unchanged.
   This supports the re-export without making the child module/public API visible.
4. `src/equity.rs`: minimal private shared-kernel parameterization and
   cfg(test) child declaration. No public signatures/type/error changes.
5. New `src/equity/evaluator_comparison.rs`: bounded ordinary adapter test,
   one separately ignored structural selector and one separately ignored
   release genuine experiment. No generic framework/dependency.

Private evaluator contract:
`F: FnMut([Card;7]) -> Result<HandRank,EvalError>`.
Function items monomorphize for actual reference/candidate; no trait object,
mode check or allocation inside board traversal.

Proposed helpers:
- reference_hand([Card;7]) delegates to unchanged evaluate_best(&cards).
- board_outcome_with(..., evaluator:&mut F) moves the existing two-hand/error
  logic, calling F twice in the same order.
- run_boards_with(..., evaluator:F) moves the existing loop/counters, using the
  generic board helper and unchanged publish.
- exact_equity_with(..., evaluator:F) moves the current public input/overlap/control/
  LegalBoards boundary verbatim, then invokes the shared run helper.
- Public exact_equity becomes a thin unconditional call to
  exact_equity_with(..., reference_hand).
- Retain the old private board_outcome/run_boards call signatures as cfg(test)
  thin reference wrappers, since existing tests/ignored legacy measurements use
  them. Their mathematical logic lives only in the shared helpers. Normal builds
  use the public boundary/shared kernel; wrappers have no production caller.

Do not duplicate overlap/counting logic or relax validation. No unchecked public
rank/result constructor, private partial-result API, global switch or production
feature. Public selection is structurally the fixed reference function item;
fresh source review must verify it. Outcomes alone cannot prove which of two
agreeing algorithms was called. Public rejected-input tests, reference-wrapper
fixed-board tests and compilation complement that structural check.

Keep LegalBoards implementation, EquityResult::record/validate, publish and
EquityControl::check bodies unchanged. Preserve all existing test bodies/call sites
through wrappers. Existing A/B1 sources and ignored behavior remain unchanged.

## 4. Representative evidence gap and bounded Gate2 proposal

[P1 evidence](pe6-4-p1-payoff-feasibility.md) and P2.1 retain histograms and named
canonical fixtures, not the six required minima or a retained full catalog file.
Concrete retained rows include:

| Retained requested hands | Canonical tuple/key | Orbit / self |
|---|---|---|
| As Kh / Qc Qd (plus equivalent/reverse) |[40,41,46,51] /1672075 |24 /false |
| As Ah / Kc Kd |[44,45,50,51] /1722473 |12 /false |
| As Ks / Qh Jh |[36,40,45,49] /1604442 |24 /false |
| As Kh / Ah Ks |[44,49,45,48] /1727759 |12 /true |

The accepted test also witnesses As Ks/Qs Js as orbit8 but does not retain its
canonical tuple/key as one of the requested minima. These are not six distinct
required minima; relabelled/reversed B rows are one representative. No retained
orbit6/orbit48 minimum list was found in relevant source/evidence/artifact names.
Do not fabricate keys/cards or assert that a named historical fixture is lowest.

**Recommended:** preserve all six selection slots below and request a small
structural prefix selection within Gate2. No full catalog, equity or evaluator.

Enumerate only the first four hero Combos in accepted all_combos order:
IDs[0,1], [0,2], [0,3], [0,4]. For each, iterate all1,326 opponent Combos in order,
filter compatibility, and call existing CanonicalMapping::new only for compatible
deals. Exactly5,304 opponent checks and at most/exactly4*1,225=4,900 mappings if
the full proposed prefix completes;48 transformations each, **235,200 maximum**.
Reuse mapping metadata; do not remap selected rows or build CanonicalCatalog.

Retain at most4,900 bounded descriptors. Select minima over that prefix for orbit6,
orbit8, non-self orbit12, orbit24 and orbit48; then the least self-reversing tuple
not among those five. Sort/select metadata only; no second transformation sweep.
Check all chosen tuples equal the original canonical requested orientation
(Preserved), six unique keys/tuples, legal disjoint Cards, and complete metadata.
Print exact IDs/strings, SB/BB assignment, tuple, key, orbit/self flag, reason,
prefix count and actual StructuralBudget consumption.

**Why a prefix can certify global minima:** it is a complete initial segment of
lexicographic ordered compatible deals. Every omitted hero Combo is larger than
[0,4], so every omitted requested tuple is greater than every tuple in this
prefix. Orbit size/self-reversal are invariant within a combined class. Once a
slot has a canonical witness in the prefix, no later tuple can beat its minimum.
For the sixth slot, choose after the first five are fixed; duplicates of their
classes are excluded. Check canonical/original equality for chosen rows rather
than assuming every traversed deal is canonical.

A four-distinct-rank same-suit witness can already have hero[0,4], making this a
small plausible prefix for orbit8. This is justification for the bounded attempt,
**not a fabricated six-case result**. If any slot is absent or any certificate fails,
stop, retain failure and ask for revised scope; do not extend the prefix or run
the full catalog automatically.

Proposed selector: one exact ignored debug test invocation, <=30s cooperative,
32MiB scoped data,64KiB bounded output,5,304 checks/4,900 mappings/235,200
transformations, zero rank/board/equity calls. It stays ignored in ordinary CI.
No structural work ran in Gate1. Gate2 approval must explicitly include this
new structural allowance, separate from existing ordinary catalog budgets.

### Gate1 case slots — historical pending status, resolved in section11

| Case | Required selection | Current identity |
|---|---|---|
| S1 | Lowest orbit6 | Pending authorized selector |
| S2 | Lowest orbit8 | Pending authorized selector |
| S3 | Lowest non-self orbit12 | Pending authorized selector |
| S4 | Lowest orbit24 | Pending authorized selector |
| S5 | Lowest orbit48 | Pending authorized selector |
| S6 | Lowest self-reversing not already selected | Pending authorized selector |

After selector success, freeze all six complete rows as literal experiment data
and in this document before final Gate2 review/Gate3 approval. Actual private-hand
structures must be reported and coverage reviewed then; no claim of representative
performance sampling. Genuine invocation is impossible to approve concretely with
these placeholders. Historical fixed-fixture substitution is an alternative only
through explicit owner revision; it is not the recommendation.

## 5. Proposed Gate2 fixed-board/synthetic correctness allocation

One ordinary unit test:
`equity::evaluator_comparison::adapter_suite`.
Every full pass executes **45 scenarios** below; no full LegalBoards evaluation.

Use Ac Ad as Hero and Kh Ks as Villain for control/error prefixes unless a row
states otherwise. Preflight checks call the public reference boundary or private
candidate boundary, always rejected **before** complete enumeration.

| Group | Exact scenarios/full pass | Expected behavior / rank work |
|---|---:|---|
| A:4 preflight conditions*2 paths |8 | Two shared cards:Ac Ad/Ac Ad with cancelled+expired ->lowest Ac overlap; one shared:Ac Ad/Kc Ac ->Ac overlap; valid holes cancelled+expired ->Cancelled0; valid holes expired only ->DeadlineExceeded0. Zero ranks/boards |
| B:8 literal boards below*2 evaluators |16 | Exact manual outcome;16 real reference and16 candidate seven-card calls |
| C:3 invalid boards*2 evaluators |6 | Ac 2d 3h 4s 8c ->DuplicateAc; Kh 2d 3h 4s 8c ->DuplicateKh;2c 2d 3h 4s 2c ->Duplicate2c. Preserve board/source;4 reference+4 candidate attempts, only1 reference input is legal |
| D:3 bounded iterator conditions*2 paths |6 | Cancel when third item yielded ->2 completed,3 visits; two-item prefix ->BoardCountMismatch2; empty ->BoardCountMismatch0.8 real reference+8 candidate calls; no complete result |
| E:synthetic publication/counters/injected failure |9 | Detailed below;1 extra real reference call, zero candidate calls |

Literal B boards (all taken from accepted manually reasoned tests, not generated
from either evaluator):

| Hero | Villain | Five fixed board Cards | Hero result |
|---|---|---|---|
| Kh Ks | Ac Ad |2c 3d 7h 9s Jc |Less |
| Ah Kh | Qc Qd |2h 5h 9h Js 3c |Greater |
| As Qd | Ah Jd |Ac 7s 6h 4c 2d |Greater |
|2c 3d |4c 5d |Th Jh Qh Kh Ah |Equal |
| As 2d | Kc Kd |3c 4h 5s 9d Jh |Greater |
| Ac Ad | Kc Kd |Ah Kh 2c 2d 3s |Greater |
| As 2d | Kh 3d |9c 9d 9h 9s 4c |Greater |
| Qc 3c | Jc 4c |Ac Ad Kc Kd 2s |Greater |

D uses only the literal sequence B's first board then
[2h,5h,9h,Js,3c] then [2c,5h,8s,9c,Jh], all compatible with Ac Ad/Kh Ks.
For cancellation, iterator inspection sets the shared AtomicBool on yielding
item3; item3 must be blocked before ranking. No sleeping or timing-sensitive
deadline race. Pre-expired and final-publication tests cover deadline errors;
source review verifies the same unchanged check executes every board.

E's nine scenarios:
1. Synthetic complete counts(5,N-6,1,N), valid control ->exact validated result.
2. Same counts cancelled+expired ->Cancelled(N), cancellation first.
3. Same counts expired ->DeadlineExceeded(N).
4. Starting zero, record Greater/Less/Equal ->private counts(1,1,1,3);
   publish rejects incomplete N=3.
5. Counter initialized wins=u64::MAX,total0; record Greater fails atomically.
6. One literal board, injected first/Hero evaluator error InvalidCardCount(4):
   preserve cause/board,1 callback, no actual rank call.
7. Same board, injected second/Villain error: first callback invokes real reference
   once on legal Hero seven cards, second returns InvalidCardCount(4); exact cause/
   board retained,2 callbacks. No candidate call.
8. Shared-hole private generic boundary with a panic-if-called spy: overlap
   rejection makes0 callbacks.
9. Pre-cancelled valid private generic boundary with that spy:0 callbacks.

E uses existing private synthetic-result construction/record/publication mechanisms,
not an unchecked public result or genuine generation claim. B/C/D test both real
algorithms; E's artificial failures are explicitly test-only.

Per full pass: **29 reference seven-card entry attempts** (26 legal,3 duplicate
errors), **28 candidate attempts** (25 legal,3 duplicate errors), **59 total F
callbacks** including2 injected errors, **546 reference five-card calls/charge**.
Groups B/C/D contain30 board_outcome attempts, E adds2, total32;24 finish ranking
both hands. Cancellation's yielded-but-blocked board is not a completed board.
No other evaluator calls for expectations or fixture verification.

### Finite RED/GREEN/final and ordinary allocations

- One RED filtered invocation: first B row/reference path calls an unimplemented
  generic board helper and fails intentionally;1 fixture attempt,0 evaluator calls.
- One focused GREEN invocation: one full45-scenario pass.
- One local final ordinary selection: existing AGENTS/CI command once, including
  adapter_suite once, A correctness once and census once. No baseline/extra suite.
- If later separately owner-published: at most one existing two-job CI attempt,
  adapter_suite once/job, A correctness and census once/job; no selector/B1/B2 run.

Maximum new adapter work over4 full passes+RED:181 scenario attempts,
116 reference entries,112 candidate entries,236 F callbacks,2,184 reference
five-card calls. Local portion2 full passes+RED:91 scenarios,58 reference,
56 candidate,118 callbacks,1,092 five-card calls. Proposed full-pass guard30s,
32MiB scoped,1MiB concise diagnostic allowance; RED<=30s. These test guards are
cooperative, not performance targets. No automatic test retry.

**Fresh existing-work allocation** for that one local ordinary suite explicitly
includes A's256 goldens +65,536 differential +28,672 metamorphic +2,002 subspace
cases:96,466 reference/96,306 candidate entries and2,022,202 reference-five
charges; mandatory census2,598,960 hands. The two conditional CI jobs reserve twice
those amounts and two censuses. Across all3 ordinary selections, A contributes
289,398 reference/288,918 candidate entries,6,066,606 reference-five charges,
and census7,796,880 hands, separate from adapter work.

The proposed fresh ordinary allocation also explicitly includes these unchanged
existing structural/inventory tests; these are not part of the new fixed-board
adapter tests or genuine equity calculations:

| Existing work | Per ordinary selection | Local plus two conditional CI jobs |
| --- | ---: | ---: |
| Two legal-board inventory tests, zero rank calls | 3,424,608 board iterations | 10,273,824 board iterations |
| Complete canonical catalog builds, one in each structural/source target | 2 builds | 6 builds |
| matchup_symmetry target transformation ceiling | 2,356,384 | 7,069,152 |
| matchup_source catalog plus inventory-preparation transformation ceiling | 4,516,864 | 13,550,592 |

The symmetry target retains its 3,248,700 compatible-visit and120s ceilings;
the source target retains its 1,624,350 compatible-visit,120s and64MiB structural
limits. Inventory preparation in the source target is included in that target's
transformation ceiling. These are fresh requested allocations, not authority for
an additional full catalog in the selector. If this ordinary allocation is not
approved, stop for revised scope; do not silently omit mandatory ordinary tests.
Other current ordinary targets retain their existing accepted per-suite budgets,
including CFR/supplied-payoff verification. No ignored workloads run through the
ordinary selection.
This is a proposed new allocation, not reuse of exhausted A/B1 authority.

## 6. Gate2 command and review sequence — all require approval

1. Add RED fixture/stub/declarations and run only exact adapter_suite once.
2. Implement shared kernel, fixed tests and ignored selector/experiment bodies.
   Run only the separately approved selector once; freeze the six verified rows.
3. Run adapter_suite GREEN once, then the one ordinary suite once.
4. Format/compile/lint, independent actual source/non-genuine evidence review,
   exact release list and bounded source manifest; present concrete Gate3 plan.

Proposed exact filtered RED/GREEN command:
`cargo test --locked --lib equity::evaluator_comparison::adapter_suite -- --exact --nocapture`

Selector command, exactly once (debug, non-genuine):
`cargo test --locked --lib equity::evaluator_comparison::select_representatives -- --ignored --exact --nocapture`

Release list once after literal cases/source freeze:
`cargo test --release --locked --lib equity::evaluator_comparison::complete_matchup_release -- --ignored --exact --list`

Require exactly one listed ignored experiment; no execution by listing.
One release compile/list command, no extra --no-run/release suite. Ordinary mode
discovers the selector and genuine experiment ignored; existing4 ignored behaviors
unchanged. No CI configuration change.

Non-executing gates: rustc -Vv and cargo -V once each; fmt check/Clippy --all-targets
--locked -D warnings/cargo check --all-targets --locked **at most2 each**.
Use second invocation only for a concrete correction from the first check/review;
do not run it to exhaust allowance. These bounded compilation allowances do not
grant another test/selector/benchmark run. Format writes are ordinary source
preparation, not evaluator verification. Fresh Gate2 review is read-only, zero
reviewer workload; substantive changes needing further mathematical execution
require revised remaining-work scope/approval.

Until Gate3, no command may invoke complete_matchup_release (other than --list).
No B1 execution, direct equity CLI or substitute calculation.

## 7. Proposed genuine contract — Gate3 only, not authorized now

After Gate2, owner must approve actual source manifest, all6 literal canonical
rows and the exact command below, unchanged constants/limits and the following
order. Missing identities/results prevent approval; no automatic progression.

| Case | First calculation | Second calculation |
|---|---|---|
| S1 |Reference |Candidate |
| S2 |Candidate |Reference |
| S3 |Reference |Candidate |
| S4 |Candidate |Reference |
| S5 |Reference |Candidate |
| S6 |Candidate |Reference |

Reference calls public exact_equity; candidate calls private exact_equity_with
with the test-only function item. Both enter the same validation, LegalBoards,
checks, counts and publish path. One outer choice per invocation is outside the
board hot loop; no indirect dispatch/selection branch per board.
No validation/control frequency change or per-board logging/comparison for either.
Compiler inlining/monomorphization may affect timings; do not promise zero
abstraction cost or subtract guessed overhead.

Exact future command, once only after Gate3:
`cargo test --release --locked --lib equity::evaluator_comparison::complete_matchup_release -- --ignored --exact --nocapture`

Check release mode before any genuine work. Prepare combos/control/evidence
outside calculation timing. Start each calculation interval immediately before
its complete public/private boundary call; include overlap validation, LegalBoards
setup, all enumeration/two-hand evaluations/counting/controls and complete publish.
Stop immediately upon return. Both calls use equivalent control policy, Cards and
board order. Retain body-relative start/end nanoseconds, wall/UTC observation if
available without extra investigation, and separate elapsed value.
Comparison/reporting stay outside calculation intervals. No warmup.

| Genuine success-path work | Proposed exact count |
|---|---:|
| Calls:reference/candidate/total |6 /6 /12 |
| N per call |1,712,304 |
| Boards:reference/candidate/total |10,273,824 /10,273,824 /20,547,648 |
| Seven-card evaluations:reference/candidate/total |20,547,648 /20,547,648 /41,095,296 |
| Reference five-card subset calls |431,500,608 |
| Candidate five-card subset calls |0 |
| Full-matchup warmups/retries/parallel calls |0 /0 /0 |

Call counts/complete N are retained observations; derived2 ranks/board and
21 reference-five/rank are **source-based algorithmic counts**, not additional
instrumented hot-loop counters. No partial result may be presented as exact.

Each of6 pairs compares W,L,T,N,Hero2,Villain2,denominator explicitly (7 integers)
and full EquityResult equality:48 pair-level checks. Each of12 results independently
checks W+L+T=N, both exact numerator formulas and H2+V2=2N using checked arithmetic.
For every flagged self-reversal (including any orbit6 selection), also require
W=L and H2=V2=N, exactly1/2 without floating substitution; T is genuinely measured.
If keys match retained historical genuine rows, compare new counts in correct
orientation as an additional check, never as a replacement. Record whether an
overlap exists after selector freeze. No per-board differential pass; aggregate
agreement does not prove identical outcomes on every board/all possible ranks.

## 8. Execution controls, identity and failure evidence

Propose per-call **115s cooperative deadline**, whole body **1560s**, shared
AtomicBool cancellation,12-attempt/20,547,648-board reservation caps, sequential
execution.1560s covers12*115=1380s calculation reservations plus180s planning
headroom for setup/comparison/reporting; it is not a predicted duration.
Admit only when remaining body allowance>=120s (115s plus5s reporting headroom);
record actual remaining/required values if denied. No18s secondary processing gate.

The shared kernel retains check before traversal, every board and before publish.
A valid returned result may outlive a clock observation due to scheduling after
its final cooperative check; report measured duration rather than inventing a
new hard-time guarantee. An overall body-control failure is still an operational
failure even if prior mathematical results are valid.

Scoped data<=256MiB; bounded transcript<=16MiB, conservatively charged with actual
capacities, fixed records and explicit margins. No matrix, per-board retention,
cache, worker pool, parent-death enforcement or process RSS guarantee. Deadline/
cancellation are cooperative, scoped accounting is not allocator/RSS measurement,
actual process RSS may be unavailable. No OS/security/hardware/deployment work.

Before each call, emit/flush a bounded structured admission record:
run/plan identity, case/key/IDs/roles/evaluator, ordinal, N reservation, cumulative
attempted/reserved/completed values. Only then invoke. After return retain result
or original typed error, start/end/elapsed, available completed_boards and actual
guard values/limits, update cumulative totals, flush before the next call.
Compare each pair before admitting the next. No per-board instrumentation.

Stop immediately and admit no further calculation on the first calculation or
control failure, invalid result, pair discrepancy, admission/accounting failure,
or transcript write/flush failure. Preserve available evidence without retrying
the failed operation, identify every remaining unexecuted call, and report a
failed/incomplete experiment. Failure to retain additional output does not permit
continuation or erase conservative consumption accounting.

A simple Rust stdout transcript is proposed, not a generation journal. Flushing
is not fsync, independent backup or crash durability. On timeout/cancel, use actual
error.completed_boards; for evaluator/panic/other errors without progress retain
**unavailable**, charge admitted full N conservatively, and do not label it zero.
Keep prior successful rows/durations and current partial observation in failure
output. Abrupt missing admissions/counters require conservative uncertainty
(up to full12-call reservation if none is recoverable), no automatic refund or
retry. Owner Gate3 approval must explicitly accept these limitations.
A failed operation remains failed; the mathematical/result and experiment
dispositions are separate.

### Minimal bounded identity plan

Gate2 final immutable source snapshot:13 SHA256 files:
src/lib.rs, src/cards.rs, src/combos.rs, src/evaluator.rs,
src/evaluator/direct_seven.rs, src/equity.rs,
src/equity/evaluator_comparison.rs, src/chance.rs, src/game.rs,
src/matchup_symmetry.rs, Cargo.toml, Cargo.lock, rust-toolchain.toml.
Bind accepted baseline, exact dirty paths/diff, actual file hashes, actual6-case
constant table/order/controls/command and run ID in this document.
The new experiment source hash binds its literal plan constants; no separate
plan-file framework/digest is needed. HEAD alone is insufficient if uncommitted.

Gate3 pre-execution: repeat that13-file snapshot once, require exact match to
owner-approved values; Gate3 post-execution: once again. **39 source SHA operations
maximum**, <=1MiB/snapshot, <=3MiB cumulative input. No runtime/per-case/per-board
hashing. Gate2 existing ordinary SHA work retains its separate accepted budgets.
If source/profile/plan changes, stop for revised identity and approval, no hidden
new hash/compile loop. Source identity is not a universal build/custody attestation.
Owner publication remains separately controlled; no committing to establish a gate.

## 9. Performance, interpretation and future planning

**New PROPOSED B2 target:** sum(reference calculation seconds) /
sum(candidate calculation seconds)>=2.0. Owner approval must freeze it before
execution, distinct from B1. Report every per-case ratio/reduction, including a
candidate slowdown. A slowdown on any case prevents an unqualified adoption
recommendation pending review of its size/uncertainty; aggregate2x alone is
insufficient for automatic adoption. Do not change target or rerun after a miss.

For each evaluator report min/max/mean/median, summed calculation time and
10,273,824/summed_seconds board throughput. Also report all6 pair ratios,
median paired ratio, ratio of medians, min/max ratio; these are different metrics.
Retain all samples. Report body elapsed and non-calculation remainder through
observed completion, plus preparation/comparison/report clocks without summing
overlapping scopes. Require positive finite calculation intervals; no causal,
significance, sustained-load or universal guarantee from6 selected cases.

After success only, use actual candidate min/mean/median/max durations t to compute
47,008*t seconds, /3600 hours, /86400 continuous days. A conservative planning
scenario may use an explicitly labelled assumption such as1.5*observed maximum,
not a bound. Separate persistence/validation/recovery/coordination overhead as
unknown. Hypothetical P2/P4/P8/P16 use Tseq/(P*eta), eta50/75/90% assumptions,
not observed capacity/scaling. Do not divide historical equity time by B1's rank
ratio and call it a candidate measurement.

Future P2 scaling (6 additional candidate calls /10,273,824 boards) remains a
separate proposal and authorization; no pool/generator/source/adoption changes.
No full-generation budget follows solely from B2.

## 10. Gates, open decisions and review

- **Gate1 now:** only this written design and fresh independent read-only review.
- **Gate2 requested next:** five-file shared-kernel/visibility implementation;
  45-scenario suite with one RED prefix/two local full passes, one new local
  ordinary suite and conditional future two-job CI; one bounded prefix selector;
  finite compile/list/source-snapshot allocation; fresh source/non-genuine evidence
  review. This authorizes **zero genuine calculations**.
- **Gate3 later:** actual verified source/plan identity, frozen six complete
  literal rows, exact12-call order/command,2x criterion and all finite controls/
  transcript limitations explicitly approved by owner before one execution.
- **Gate4 later:** actual evidence review and independent owner evaluator-selection
  decision; no automatic activation, scaling, generator or P2.6.

Open until Gate2: six literal identities/keys/structures, actual adapter source
and verification evidence, concrete source hashes and historical-overlap result.
These were Gate1 open items; section11 records their subsequent disposition.
Gate3 cannot be requested against placeholders. No approved mathematical/product
body or historical failure document is edited.

Fresh independent read-only design/builder review: initially0 Critical /1 Important
/0 Minor. The Important finding required explicit first-failure admission closure;
section8 now states it. Narrow independent correction readback confirmed
**0 Critical /0 Important /0 Minor remaining**, including the expanded ordinary
inventory/catalog allocations. Builder check: nothing important left unanswered
for Gate2 planning. Actual cases/source/evidence remain later Gate2 outputs.
Final documentation/reference/encoding/protected-path/Git checks: **passed**.
Strict UTF-8 readback, all relative Markdown destinations and new-document
whitespace passed. git diff --check passed; tracked diff is empty. Final Git
status: only `?? docs/reviews/pe6-4-p2-5-b2-equity-performance.md`; branch/HEAD
remain the verified baseline above. Git emitted the existing external user-ignore
permission warning; no configuration change or investigation was performed.
Current changes intended: only this document. No source modification, build/test,
hash, evaluator/corpus/catalog/selector/helper/benchmark/genuine calculation or
solver workload; no dependency/CI/environment/security change or Git publication.

**PE6.4-P2.5-B2 — DESIGN READY FOR OWNER APPROVAL** is the intended stopping point.

## 11. Gate2 owner authorization and implementation ledger

Owner explicitly approved Gate2 design and non-genuine implementation in chat.
This includes the five-file scope and finite allocations above, not Gate3.
The existing feature checkout is retained; no Git publication is authorized.
This section is the progress ledger, within the authorized document scope.
Pre-flight: shared generic helper contracts feed the fixed-board suite and later
experiment; literal selector output must be frozen before final verification.
RED allocation: reserved one filtered adapter invocation, first B/reference fixture
only, unimplemented helper, zero evaluator calls. No other test is selected.

### Actual preparation and finite consumption

- RED ran once: exit1, intended unimplemented adapter panic;0 evaluator calls.
- A preparation-only text replacement encountered a CRLF matching error; inspected
  actual source and corrected the helper declaration before compiling. No workload
  retry, source reset or evaluator/body change resulted.
- Selector ran once: exit0,1 passed,5,304 opponent checks,4,900 mappings,
  235,200 transformations,639.8517ms body. Zero ranks/boards/equity. Its temporary
  unused ids_combo warning preceded adding its planned experiment caller.
- GREEN ran once: exit0,1 passed,45 scenarios,29 reference/28 candidate attempts,
  59 callbacks,546 reference-five charge;1.5076ms body. No discrepancy.
- Version queries ran once each: rustc1.100.1 (20ddd0171,2026-11-25),
  x86_64-pc-windows-msvc, LLVM23.1.5; cargo1.100.1 (3acc79c0c,2026-11-05).
- Remaining local full adapter pass is reserved within the sole final ordinary
  suite. No repeat selector/GREEN/RED or genuine execution authority remains.

### Frozen literal cases from actual selector output

All rows are canonical requested orientation Preserved; Hero=SB, Villain=BB.
They passed original/canonical equality, disjointness and distinctness checks.

| Slot / reason | Hero IDs / cards | Villain IDs / cards | Canonical tuple | Key | Orbit | Self reversing |
| --- | --- | --- | --- | ---: | ---: | --- |
| S1 lowest orbit6 |0,1 /2c 2d |2,3 /2h 2s |0,1,2,3 |101 |6 |true |
| S2 lowest orbit8 |0,4 /2c 3c |8,12 /4c 5c |0,4,8,12 |4361 |8 |false |
| S3 lowest non-self orbit12 |0,1 /2c 2d |4,5 /3c 3d |0,1,4,5 |198 |12 |false |
| S4 lowest orbit24 |0,1 /2c 2d |2,6 /2h 3h |0,1,2,6 |104 |24 |false |
| S5 lowest orbit48 |0,1 /2c 2d |2,4 /2h 3c |0,1,2,4 |102 |48 |false |
| S6 lowest remaining self reversal |0,4 /2c 3c |1,5 /2d 3d |0,4,1,5 |4032 |12 |true |

The prefix certificate in section4 now has actual successful witnesses. These
minima emphasize low ranks and repeated-rank/suit structure, not typical player
frequency or a statistically representative distribution. S2 has four distinct
ranks in one suit; S1 is one rank in four suits; S3 two pairs; S4/S5 three-of-rank
plus another rank with different suit patterns; S6 two suited consecutive hands
with the same ranks. Coverage does not justify universal timing claims.
None matches retained P2.4/R2 historical canonical keys1672075,1722473,1604442,
1727759, so those genuine counts supply no expected B2 row. No historical
result was reused or converted into a fresh calculation claim.

Source review identified missing explicit per-call fractions/throughput, pair
reductions/range and preparation/report clocks. Added these to the ignored
runner before final verification. Also labelled the completion footer provisional
until its final body check and test exit: a footer flush can itself cross the
cooperative cap. Operational success requires the final passing test disposition,
not a standalone success-looking line. Body/remainder observations exclude the
last reporting/footer flush and test teardown; these scopes are disclosed.
This resolves a material evidence-interpretation risk without executing the runner.

Self-review also found that a slow admission flush could invalidate the earlier
remaining-time observation. The ignored runner now rechecks body/120s remaining
immediately after flush, before control creation and actual invocation. A denied
reserved slot remains charged and is explicitly reported as unexecuted; the
failure footer's unadmitted_slots counts slots without a reservation. Source
review confirmed this closes the launch gap. This final ignored-runner correction
occurred after the ordinary suite had compiled its snapshot; final compile/lint/
release-list checks cover the final source. Adapter/kernel mathematical bodies
have not changed since GREEN. No extra fixture or ordinary invocation is added.

Preparation static checks so far: Clippy invocation1 passed; cargo check
invocation1 passed; formatting check1 passed. Source-review output/admission
corrections justify the allocated second compile/lint/fmt checks on frozen source.
Independent actual source review/readback currently has0 Critical /0 Important
/0 Minor; final verification evidence review remains pending.

### Final local verification results

The sole final ordinary invocation used exactly the existing CI target selection:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source
```

Exit0: **308 passed /0 failed /6 ignored**,26 targets. Lib75/0/4; all other
targets233/0/2. A correctness and exhaustive census passed; new adapter passed
once again. The selector and genuine B2 experiment were ignored in this suite,
as were the four previously ignored measurements/genuine tests. No mandatory
ordinary coverage skipped. Cargo compilation12.17s; lib12.51s; census14.57s.
The captured PowerShell native-stderr formatting labelled Cargo's ordinary
"Compiling" stderr line NativeCommandError; Cargo and the containing command
returned0 and every target result was successful. This was not a failed test
or a reason to retry.

In target execution order, passed counts were:
75,12,10,20,13,13,14,4,3,9,15,1,5,17,14,14,7,6,10,8,3,8,8,1,15,3
(sum308). The ordinary source-integrity test retained its accepted synthetic
47,008-record fixture, not genuine generation.

Local adapter allocation consumed: RED1 plus2 complete passes,91 scenario
attempts,58 reference/56 candidate attempts,118 callbacks,1,092 reference-five
charge. A once:96,466 reference/96,306 candidate and2,022,202 reference-five
charge; census once2,598,960 hands. Existing inventory once per each of its two
tests:3,424,608 zero-rank board iterations; two existing catalogs once each.
No separate extra catalog, third adapter pass, ordinary rerun or genuine call.

Final Clippy invocation2, cargo check invocation2 and formatting check2 all
passed on final frozen source. Their second allocations verified the concrete
review corrections above; none remain for automatic repeats. Release list and
source snapshot evidence follows; no Gate3 authority is implied by compilation.


### Concrete Gate2 source snapshot and Gate3 proposal

The following final snapshot consumed exactly13 SHA256 operations. Source files
are frozen at baseline HEAD752366b2f5c8f1ab654d55c546a4630e4c94d3af plus the
reviewed three tracked source diffs and new test module. This document is evidence,
not an input to this digest set; editing evidence does not change source identity.
No claim of executable-byte custody or universal build attestation is made.

| Path | Bytes | SHA256 |
| --- | ---: | --- |
| src/lib.rs | 494 | ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 |
| src/cards.rs | 5525 | 31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 |
| src/combos.rs | 6600 | 187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91 |
| src/evaluator.rs | 5031 | 62e466801c379d97b2c3646abbb558fbe9c2478397356a18ba8f878ed8603315 |
| src/evaluator/direct_seven.rs | 4177 | 63186a8fd1fd03d3b26e1b34a1715ea9863a93ceafc595739109c24225797eb8 |
| src/equity.rs | 29033 | 3c134d3549f83eb483c8a430cd36674dbc42a3bba763a00b4d1e411b09845538 |
| src/equity/evaluator_comparison.rs | 27059 | 033b2eb60d000a66e790c5f167a23a8d7a9245bfd65546569b051a15181e5fb9 |
| src/chance.rs | 11755 | db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff |
| src/game.rs | 27726 | 86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4 |
| src/matchup_symmetry.rs | 24049 | e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4 |
| Cargo.toml | 235 | 2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 |
| Cargo.lock | 2401 | db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 |
| rust-toolchain.toml | 91 | db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d |

Total input bytes: 144176; snapshot count13, within1MiB. No other new B2 source hashes performed. Gate3 still requires exactly one13-file precheck and one13-file postcheck (39 total including this snapshot), no automatic repeats.

Release compile/list ran exactly once, exit0,21.28s compilation. Exact output:

```text
equity::evaluator_comparison::complete_matchup_release: test
1 test, 0 benchmarks
```

The `--ignored --exact --list` selection discovered only the intended ignored
experiment. It did not run its body, an evaluator, selector or genuine calculation.
No extra build or release execution was performed.

The concrete proposed Gate3 plan is now:

- Source: all13 actual digest/byte rows above, unchanged baseline and five-file scope.
- Experiment source digest:033b2eb60d000a66e790c5f167a23a8d7a9245bfd65546569b051a15181e5fb9.
- Run ID:b2-752366b-six-minima-01; plan ID:B2-six-minima-alternating-v1.
- Actual six literal cases in section11, CASES table in the bound test source.
- Fixed order:S1 R,C; S2 C,R; S3 R,C; S4 C,R; S5 R,C; S6 C,R.
- Exactly one invocation of the section7 command;12 independent genuine calls,
  20,547,648 boards maximum, no warmups/retries/parallelism/substitute calls.
-115s cooperative/call,1560s body,120s observed admission rule before and after
  flush;256MiB scoped and16MiB evidence, without universal hard/RSS/output/cleanup
  guarantees. Fresh pre/post source snapshots only as specified, no extra builds,
  ordinary checks, fixtures, selectors, benchmarks or helper calls.
- Freeze the new aggregate2x target before execution; report misses/regressions,
  exact counts and uncertainty. No evaluator activation or full generation.
- stdout write/flush is bounded and checked, but not fsync/crash durability or a
  durable transaction journal. Calculation panics are caught only for conservative
  failure evidence; abrupt termination may leave full-reservation uncertainty.
- Final completion footer is provisional until the final cooperative body check
  and passing test exit. Preserve failed experiments and consumed reservations.
- The future genuine runner is compiled and statically reviewed, not runtime
  verified. Its successful calculation/evidence path and failure paths have not
  been invoked. The bounded adapter suite verifies shared kernel behavior, not
  execution of this ignored orchestration path. Gate3 owner must accept this
  explicit one-shot verification scope; no covert synthetic or genuine rehearsal.

Gate2 does not authorize that plan's execution. Pending final evidence readback,
stop for separate explicit owner approval. New CI has not run or been published;
CI#84 is the previously verified accepted baseline, not proof of these changes.

### Gate2 closure and remaining authorization

Fresh independent whole-scope source/non-genuine evidence review and correction
readback: **0 Critical /0 Important /0 Minor remaining**. Reviewer independently
reconciled scenario/evaluator/callback counts, canonical keys/prefix certificate,
ordinary totals and future genuine arithmetic through source/Git reads and scalar
arithmetic only. No reviewer workloads or hashes were run. No deferred findings.
The prior reporting finding and footer/admission interpretation risks are resolved;
historical P2.4/R2 findings remain separate and unchanged.

Final documentation strict UTF-8, relative links, whitespace and git diff --check
passed. Only the approved five paths differ:

```text
 M src/equity.rs
 M src/evaluator.rs
 M src/evaluator/direct_seven.rs
?? docs/reviews/pe6-4-p2-5-b2-equity-performance.md
?? src/equity/evaluator_comparison.rs
```

HEAD remains752366b2f5c8f1ab654d55c546a4630e4c94d3af. Tracked diff is57 additions/
5 deletions in equity.rs,3 additions in evaluator.rs and one visibility-line
replacement in direct_seven.rs. Other source, existing tests, dependencies,
Cargo.lock/toolchain, CI and historical reports remain unchanged. No staging,
commit, push, merge, deployment, environment/security change or application edit.
Git's existing external ignore permission and LF/CRLF warnings were reported;
no configuration or environment investigation was undertaken.

All authorized local Gate2 runtime/compilation allocations are consumed. The
conditional two CI jobs remain unused and require separate owner publication
permission; no new remote CI result is claimed. The one Gate2 source snapshot is
consumed. No further local verification/retry is implied.

**PE6.4-P2.5-B2 — GATE2 READY FOR OWNER REVIEW**

Shared-kernel implementation and non-genuine verification are complete within
this scope. Candidate remains test-only; production exact equity uses reference.
No genuine B2 call has run. Gate3 requires a fresh explicit owner decision on the
actual source snapshot, six literal cases, fixed twelve-call order/command,
new2x criterion, limits, accounting and disclosed one-shot evidence limitations.
The post-genuine phrase READY FOR INDEPENDENT REVIEW is deliberately not claimed.

## 12. Gate3 owner authorization and one-shot execution

The owner explicitly approved this bound one-shot Gate3 plan in chat, including
all13 source identities, six literal cases, fixed twelve-call order, aggregate
2x target, cooperative/scoped limits and evidence limitations. No production
activation, scaling, full generation, Git publication or extra verification.

Pre-execution snapshot consumed13 SHA256 operations (26 cumulative including
Gate2); results follow. The full one-command authorization is conservatively
reserved before invocation; a failure or lost transcript does not permit retry.

| Path | Actual bytes | Actual SHA256 | Matches approved |
| --- | ---: | --- | --- |
| src/lib.rs | 494 | ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 | True |
| src/cards.rs | 5525 | 31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 | True |
| src/combos.rs | 6600 | 187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91 | True |
| src/evaluator.rs | 5031 | 62e466801c379d97b2c3646abbb558fbe9c2478397356a18ba8f878ed8603315 | True |
| src/evaluator/direct_seven.rs | 4177 | 63186a8fd1fd03d3b26e1b34a1715ea9863a93ceafc595739109c24225797eb8 | True |
| src/equity.rs | 29033 | 3c134d3549f83eb483c8a430cd36674dbc42a3bba763a00b4d1e411b09845538 | True |
| src/equity/evaluator_comparison.rs | 27059 | 033b2eb60d000a66e790c5f167a23a8d7a9245bfd65546569b051a15181e5fb9 | True |
| src/chance.rs | 11755 | db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff | True |
| src/game.rs | 27726 | 86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4 | True |
| src/matchup_symmetry.rs | 24049 | e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4 | True |
| Cargo.toml | 235 | 2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 | True |
| Cargo.lock | 2401 | db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 | True |
| rust-toolchain.toml | 91 | db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d | True |

Precheck bytes=144176; mismatch=False; observation UTC=2026-12-11T13:27:03.5264702Z.

Exact command, single invocation:

```text
cargo test --release --locked --lib equity::evaluator_comparison::complete_matchup_release -- --ignored --exact --nocapture
```

Actual stdout/stderr readback (line-oriented; flush is not fsync):

```text
    Finished `release` profile [optimized] target(s) in 0.16s
     Running unittests src\lib.rs (target\release\build\study-poker-engine/80011efecd0c54ed\out\study_poker_engine-80011efecd0c54ed.exe)

running 1 test
B2_PREPARATION nanoseconds=100 utc=SystemTime { intervals: 134414692238918771 } utc_is_observation_not_duration=true
B2_BEGIN run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 baseline=752366b2f5c8f1ab654d55c546a4630e4c94d3af call_seconds=115 body_seconds=1560 admission_seconds=120 attempts_limit=12 boards_limit=20547648 scoped_limit=268435456 evidence_limit=16777216 rss=unavailable cooperative=true parent_death_cleanup=false
B2_CASE_SETUP case=S1 nanoseconds=100
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=1 case=S1 tuple=[0, 1, 2, 3] key=101 orbit=6 self_reversing=true hero=[Card(0), Card(1)] villain=[Card(2), Card(3)] evaluator=Reference reservation=1712304 attempted=1 reserved=1712304 completed=0 unknown_progress=0 remaining=1559.9998859s required=120s
B2_RETURN ordinal=1 case=S1 evaluator=Reference body_start_ns=137600 body_end_ns=5774820200 elapsed_ns=5774682300 result=Ok(EquityResult { wins: 35668, losses: 35668, ties: 1640968, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([35668, 35668, 1640968, 1712304, 1712304, 1712304, 3424608]) boards_per_second=Some(296519.1695480806) attempted=1 reserved=1712304 completed=1712304 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=2 case=S1 tuple=[0, 1, 2, 3] key=101 orbit=6 self_reversing=true hero=[Card(0), Card(1)] villain=[Card(2), Card(3)] evaluator=Candidate reservation=1712304 attempted=2 reserved=3424608 completed=1712304 unknown_progress=0 remaining=1554.2250475s required=120s
B2_RETURN ordinal=2 case=S1 evaluator=Candidate body_start_ns=5774966700 body_end_ns=6208531100 elapsed_ns=433564200 result=Ok(EquityResult { wins: 35668, losses: 35668, ties: 1640968, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([35668, 35668, 1640968, 1712304, 1712304, 1712304, 3424608]) boards_per_second=Some(3949366.6681889324) attempted=2 reserved=3424608 completed=3424608 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S1 exact_checks=8 fields=[35668, 35668, 1640968, 1712304, 1712304, 1712304, 3424608] equality=true comparison_ns=600 speedup=13.319093919654806 reduction_percent=92.49198176668524
B2_CASE_SETUP case=S2 nanoseconds=0
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=3 case=S2 tuple=[0, 4, 8, 12] key=4361 orbit=8 self_reversing=false hero=[Card(0), Card(4)] villain=[Card(8), Card(12)] evaluator=Candidate reservation=1712304 attempted=3 reserved=5136912 completed=3424608 unknown_progress=0 remaining=1553.7913927s required=120s
B2_RETURN ordinal=3 case=S2 evaluator=Candidate body_start_ns=6208618500 body_end_ns=6623719400 elapsed_ns=415100700 result=Ok(EquityResult { wins: 480669, losses: 899174, ties: 332461, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([480669, 899174, 332461, 1712304, 1293799, 2130809, 3424608]) boards_per_second=Some(4125032.793247518) attempted=3 reserved=5136912 completed=5136912 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=4 case=S2 tuple=[0, 4, 8, 12] key=4361 orbit=8 self_reversing=false hero=[Card(0), Card(4)] villain=[Card(8), Card(12)] evaluator=Reference reservation=1712304 attempted=4 reserved=6849216 completed=5136912 unknown_progress=0 remaining=1553.3762068s required=120s
B2_RETURN ordinal=4 case=S2 evaluator=Reference body_start_ns=6623805600 body_end_ns=12813764700 elapsed_ns=6189958900 result=Ok(EquityResult { wins: 480669, losses: 899174, ties: 332461, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([480669, 899174, 332461, 1712304, 1293799, 2130809, 3424608]) boards_per_second=Some(276626.0693588773) attempted=4 reserved=6849216 completed=6849216 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S2 exact_checks=8 fields=[480669, 899174, 332461, 1712304, 1293799, 2130809, 3424608] equality=true comparison_ns=100 speedup=14.91194522196662 reduction_percent=93.29396678223502
B2_CASE_SETUP case=S3 nanoseconds=100
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=5 case=S3 tuple=[0, 1, 4, 5] key=198 orbit=12 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(4), Card(5)] evaluator=Reference reservation=1712304 attempted=5 reserved=8561520 completed=6849216 unknown_progress=0 remaining=1547.1861944s required=120s
B2_RETURN ordinal=5 case=S3 evaluator=Reference body_start_ns=12813811700 body_end_ns=18805043500 elapsed_ns=5991231700 result=Ok(EquityResult { wins: 280610, losses: 1345882, ties: 85812, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([280610, 1345882, 85812, 1712304, 647032, 2777576, 3424608]) boards_per_second=Some(285801.6657910259) attempted=5 reserved=8561520 completed=8561520 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=6 case=S3 tuple=[0, 1, 4, 5] key=198 orbit=12 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(4), Card(5)] evaluator=Candidate reservation=1712304 attempted=6 reserved=10273824 completed=8561520 unknown_progress=0 remaining=1541.1949224s required=120s
B2_RETURN ordinal=6 case=S3 evaluator=Candidate body_start_ns=18805085000 body_end_ns=19113785400 elapsed_ns=308700100 result=Ok(EquityResult { wins: 280610, losses: 1345882, ties: 85812, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([280610, 1345882, 85812, 1712304, 647032, 2777576, 3424608]) boards_per_second=Some(5546820.3606024105) attempted=6 reserved=10273824 completed=10273824 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S3 exact_checks=8 fields=[280610, 1345882, 85812, 1712304, 647032, 2777576, 3424608] equality=true comparison_ns=200 speedup=19.40793572791198 reduction_percent=94.84746850968891
B2_CASE_SETUP case=S4 nanoseconds=100
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=7 case=S4 tuple=[0, 1, 2, 6] key=104 orbit=24 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(2), Card(6)] evaluator=Candidate reservation=1712304 attempted=7 reserved=11986128 completed=10273824 unknown_progress=0 remaining=1540.8861379s required=120s
B2_RETURN ordinal=7 case=S4 evaluator=Candidate body_start_ns=19113874800 body_end_ns=19626361300 elapsed_ns=512486200 result=Ok(EquityResult { wins: 1025545, losses: 587497, ties: 99262, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([1025545, 587497, 99262, 1712304, 2150352, 1274256, 3424608]) boards_per_second=Some(3341170.9427492875) attempted=7 reserved=11986128 completed=11986128 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=8 case=S4 tuple=[0, 1, 2, 6] key=104 orbit=24 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(2), Card(6)] evaluator=Reference reservation=1712304 attempted=8 reserved=13698432 completed=11986128 unknown_progress=0 remaining=1540.3735725s required=120s
B2_RETURN ordinal=8 case=S4 evaluator=Reference body_start_ns=19626442000 body_end_ns=25280172500 elapsed_ns=5653730400 result=Ok(EquityResult { wins: 1025545, losses: 587497, ties: 99262, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([1025545, 587497, 99262, 1712304, 2150352, 1274256, 3424608]) boards_per_second=Some(302862.6904459399) attempted=8 reserved=13698432 completed=13698432 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S4 exact_checks=8 fields=[1025545, 587497, 99262, 1712304, 2150352, 1274256, 3424608] equality=true comparison_ns=100 speedup=11.031966129039182 reduction_percent=90.93543264815033
B2_CASE_SETUP case=S5 nanoseconds=0
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=9 case=S5 tuple=[0, 1, 2, 4] key=102 orbit=48 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(2), Card(4)] evaluator=Reference reservation=1712304 attempted=9 reserved=15410736 completed=13698432 unknown_progress=0 remaining=1534.7197373s required=120s
B2_RETURN ordinal=9 case=S5 evaluator=Reference body_start_ns=25280270100 body_end_ns=30927867600 elapsed_ns=5647597200 result=Ok(EquityResult { wins: 1086446, losses: 520917, ties: 104941, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([1086446, 520917, 104941, 1712304, 2277833, 1146775, 3424608]) boards_per_second=Some(303191.59447136207) attempted=9 reserved=15410736 completed=15410736 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=10 case=S5 tuple=[0, 1, 2, 4] key=102 orbit=48 self_reversing=false hero=[Card(0), Card(1)] villain=[Card(2), Card(4)] evaluator=Candidate reservation=1712304 attempted=10 reserved=17123040 completed=15410736 unknown_progress=0 remaining=1529.0720691s required=120s
B2_RETURN ordinal=10 case=S5 evaluator=Candidate body_start_ns=30927945600 body_end_ns=31302539200 elapsed_ns=374593500 result=Ok(EquityResult { wins: 1086446, losses: 520917, ties: 104941, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([1086446, 520917, 104941, 1712304, 2277833, 1146775, 3424608]) boards_per_second=Some(4571099.07139339) attempted=10 reserved=17123040 completed=17123040 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S5 exact_checks=8 fields=[1086446, 520917, 104941, 1712304, 2277833, 1146775, 3424608] equality=true comparison_ns=100 speedup=15.076602236824717 reduction_percent=93.36720579151785
B2_CASE_SETUP case=S6 nanoseconds=0
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=11 case=S6 tuple=[0, 4, 1, 5] key=4032 orbit=12 self_reversing=true hero=[Card(0), Card(4)] villain=[Card(1), Card(5)] evaluator=Candidate reservation=1712304 attempted=11 reserved=18835344 completed=17123040 unknown_progress=0 remaining=1528.6974139s required=120s
B2_RETURN ordinal=11 case=S6 evaluator=Candidate body_start_ns=31302592600 body_end_ns=31742026000 elapsed_ns=439433100 result=Ok(EquityResult { wins: 122148, losses: 122148, ties: 1468008, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([122148, 122148, 1468008, 1712304, 1712304, 1712304, 3424608]) boards_per_second=Some(3896620.4412002643) attempted=11 reserved=18835344 completed=18835344 unknown_progress=0 call_limit=115 body_limit=1560
B2_ADMIT run=b2-752366b-six-minima-01 plan=B2-six-minima-alternating-v1 ordinal=12 case=S6 tuple=[0, 4, 1, 5] key=4032 orbit=12 self_reversing=true hero=[Card(0), Card(4)] villain=[Card(1), Card(5)] evaluator=Reference reservation=1712304 attempted=12 reserved=20547648 completed=18835344 unknown_progress=0 remaining=1528.2578917s required=120s
B2_RETURN ordinal=12 case=S6 evaluator=Reference body_start_ns=31742128700 body_end_ns=37566302100 elapsed_ns=5824173300 result=Ok(EquityResult { wins: 122148, losses: 122148, ties: 1468008, total_boards: 1712304 }) fields_W_L_T_N_H2_V2_D=Some([122148, 122148, 1468008, 1712304, 1712304, 1712304, 3424608]) boards_per_second=Some(293999.49345600687) attempted=12 reserved=20547648 completed=20547648 unknown_progress=0 call_limit=115 body_limit=1560
B2_PAIR case=S6 exact_checks=8 fields=[122148, 122148, 1468008, 1712304, 1712304, 1712304, 3424608] equality=true comparison_ns=200 speedup=13.253833860034666 reduction_percent=92.4550133149369
B2_RATIO_RANGE minimum=11.031966129039182 maximum=19.40793572791198
B2_STATS samples_reference=[5.7746823, 6.1899589, 5.9912317, 5.6537304, 5.6475972, 5.8241733] samples_candidate=[0.4335642, 0.4151007, 0.3087001, 0.5124862, 0.3745935, 0.4394331] tuple_order=min_max_mean_median_sum reference=(5.6475972, 6.1899589, 5.846895633333333, 5.7994278, 35.0813738) candidate=(0.3087001, 0.5124862, 0.4139796333333334, 0.42433244999999997, 2.4838778) ratios=[13.319093919654806, 14.91194522196662, 19.40793572791198, 11.031966129039182, 15.076602236824717, 13.253833860034666] median_paired=14.115519570810713 ratio_of_medians=13.66717958996537 aggregate=14.123631122271796 target=2 target_achieved=true reference_boards_per_second=292856.94621229457 candidate_boards_per_second=4136203.479897441 any_candidate_slowdown=false pair_checks=48 independent_results=12
B2_PROJECTION basis=min seconds=14511.374300799998 hours=4.030937305777777 continuous_days=0.16795572107407405 persistence_recovery_coordination=unknown not_a_bound=true
B2_HYPOTHETICAL basis=min workers=2 efficiency=0.5 seconds=14511.374300799998 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=2 efficiency=0.75 seconds=9674.249533866665 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=2 efficiency=0.9 seconds=8061.874611555554 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=4 efficiency=0.5 seconds=7255.687150399999 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=4 efficiency=0.75 seconds=4837.1247669333325 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=4 efficiency=0.9 seconds=4030.937305777777 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=8 efficiency=0.5 seconds=3627.8435751999996 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=8 efficiency=0.75 seconds=2418.5623834666662 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=8 efficiency=0.9 seconds=2015.4686528888885 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=16 efficiency=0.5 seconds=1813.9217875999998 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=16 efficiency=0.75 seconds=1209.2811917333331 measured_scaling=false
B2_HYPOTHETICAL basis=min workers=16 efficiency=0.9 seconds=1007.7343264444443 measured_scaling=false
B2_PROJECTION basis=mean seconds=19460.354603733336 hours=5.405654056592593 continuous_days=0.22523558569135807 persistence_recovery_coordination=unknown not_a_bound=true
B2_HYPOTHETICAL basis=mean workers=2 efficiency=0.5 seconds=19460.354603733336 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=2 efficiency=0.75 seconds=12973.569735822224 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=2 efficiency=0.9 seconds=10811.308113185187 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=4 efficiency=0.5 seconds=9730.177301866668 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=4 efficiency=0.75 seconds=6486.784867911112 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=4 efficiency=0.9 seconds=5405.654056592593 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=8 efficiency=0.5 seconds=4865.088650933334 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=8 efficiency=0.75 seconds=3243.392433955556 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=8 efficiency=0.9 seconds=2702.8270282962967 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=16 efficiency=0.5 seconds=2432.544325466667 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=16 efficiency=0.75 seconds=1621.696216977778 measured_scaling=false
B2_HYPOTHETICAL basis=mean workers=16 efficiency=0.9 seconds=1351.4135141481484 measured_scaling=false
B2_PROJECTION basis=median seconds=19947.0198096 hours=5.540838836 continuous_days=0.23086828483333333 persistence_recovery_coordination=unknown not_a_bound=true
B2_HYPOTHETICAL basis=median workers=2 efficiency=0.5 seconds=19947.0198096 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=2 efficiency=0.75 seconds=13298.013206399999 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=2 efficiency=0.9 seconds=11081.677672 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=4 efficiency=0.5 seconds=9973.5099048 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=4 efficiency=0.75 seconds=6649.0066031999995 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=4 efficiency=0.9 seconds=5540.838836 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=8 efficiency=0.5 seconds=4986.7549524 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=8 efficiency=0.75 seconds=3324.5033015999998 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=8 efficiency=0.9 seconds=2770.419418 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=16 efficiency=0.5 seconds=2493.3774762 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=16 efficiency=0.75 seconds=1662.2516507999999 measured_scaling=false
B2_HYPOTHETICAL basis=median workers=16 efficiency=0.9 seconds=1385.209709 measured_scaling=false
B2_PROJECTION basis=max seconds=24090.9512896 hours=6.691930913777778 continuous_days=0.27883045474074075 persistence_recovery_coordination=unknown not_a_bound=true
B2_HYPOTHETICAL basis=max workers=2 efficiency=0.5 seconds=24090.9512896 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=2 efficiency=0.75 seconds=16060.634193066668 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=2 efficiency=0.9 seconds=13383.861827555556 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=4 efficiency=0.5 seconds=12045.4756448 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=4 efficiency=0.75 seconds=8030.317096533334 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=4 efficiency=0.9 seconds=6691.930913777778 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=8 efficiency=0.5 seconds=6022.7378224 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=8 efficiency=0.75 seconds=4015.158548266667 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=8 efficiency=0.9 seconds=3345.965456888889 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=16 efficiency=0.5 seconds=3011.3689112 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=16 efficiency=0.75 seconds=2007.5792741333335 measured_scaling=false
B2_HYPOTHETICAL basis=max workers=16 efficiency=0.9 seconds=1672.9827284444445 measured_scaling=false
B2_PROJECTION basis=assumed_1.5_max seconds=36136.4269344 hours=10.037896370666667 continuous_days=0.4182456821111111 persistence_recovery_coordination=unknown not_a_bound=true
B2_HYPOTHETICAL basis=assumed_1.5_max workers=2 efficiency=0.5 seconds=36136.4269344 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=2 efficiency=0.75 seconds=24090.951289599998 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=2 efficiency=0.9 seconds=20075.79274133333 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=4 efficiency=0.5 seconds=18068.2134672 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=4 efficiency=0.75 seconds=12045.475644799999 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=4 efficiency=0.9 seconds=10037.896370666665 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=8 efficiency=0.5 seconds=9034.1067336 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=8 efficiency=0.75 seconds=6022.7378223999995 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=8 efficiency=0.9 seconds=5018.948185333333 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=16 efficiency=0.5 seconds=4517.0533668 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=16 efficiency=0.75 seconds=3011.3689111999997 measured_scaling=false
B2_HYPOTHETICAL basis=assumed_1.5_max workers=16 efficiency=0.9 seconds=2509.4740926666664 measured_scaling=false
B2_REPORTING nanoseconds=379900 scope=final_statistics_and_projection_including_flushes final_footer_excluded=true
B2_COMPLETE mathematical_agreement=true execution_valid=provisional_until_final_body_check_and_test_exit performance_target_achieved=true body_seconds=37.5667413 calculation_seconds=37.5652516 non_calculation_remainder_seconds=0.0014896999999951532 attempted=12 reserved=20547648 completed=20547648 unknown_progress=0 evidence_bytes_before_final=19261 scoped_margin_bytes=262144 rss=unavailable adoption=not_authorized
test equity::evaluator_comparison::complete_matchup_release ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 37.57s

```

Command exit=0; captured UTF-8 bytes=20060; exit observation UTC=2026-12-11T13:27:41.5423625Z. No retry authorized.

### Post-execution source identity

Exactly13 post-execution SHA256 operations;39 cumulative B2 source operations.

| Path | Actual bytes | Actual SHA256 | Matches approved |
| --- | ---: | --- | --- |
| src/lib.rs | 494 | ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 | True |
| src/cards.rs | 5525 | 31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 | True |
| src/combos.rs | 6600 | 187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91 | True |
| src/evaluator.rs | 5031 | 62e466801c379d97b2c3646abbb558fbe9c2478397356a18ba8f878ed8603315 | True |
| src/evaluator/direct_seven.rs | 4177 | 63186a8fd1fd03d3b26e1b34a1715ea9863a93ceafc595739109c24225797eb8 | True |
| src/equity.rs | 29033 | 3c134d3549f83eb483c8a430cd36674dbc42a3bba763a00b4d1e411b09845538 | True |
| src/equity/evaluator_comparison.rs | 27059 | 033b2eb60d000a66e790c5f167a23a8d7a9245bfd65546569b051a15181e5fb9 | True |
| src/chance.rs | 11755 | db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff | True |
| src/game.rs | 27726 | 86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4 | True |
| src/matchup_symmetry.rs | 24049 | e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4 | True |
| Cargo.toml | 235 | 2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 | True |
| Cargo.lock | 2401 | db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 | True |
| rust-toolchain.toml | 91 | db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d | True |

Postcheck bytes=144176; mismatch=False. All source SHA allocations consumed; no repeat or extra hashes authorized.

### Actual mathematical and performance disposition

One authorized command, exit0; one ignored test executed and passed,0 failed,
0 ignored at execution. All12 admitted calculations completed. All6 pairs passed
seven explicit integer comparisons plus full EquityResult equality (48 checks),
and all12 results passed complete-count/exact-numerator invariants. Both selected
self-reversing cases passed W=L and exact half-equity checks. No discrepancy,
control failure, unknown progress, retry, warmup or parallel calculation.

| Case | W | L | T | N | Hero2 | Villain2 | Denominator |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| S1 |35668 |35668 |1640968 |1712304 |1712304 |1712304 |3424608 |
| S2 |480669 |899174 |332461 |1712304 |1293799 |2130809 |3424608 |
| S3 |280610 |1345882 |85812 |1712304 |647032 |2777576 |3424608 |
| S4 |1025545 |587497 |99262 |1712304 |2150352 |1274256 |3424608 |
| S5 |1086446 |520917 |104941 |1712304 |2277833 |1146775 |3424608 |
| S6 |122148 |122148 |1468008 |1712304 |1712304 |1712304 |3424608 |

Each row is the fresh matching result from both evaluators, not a reused fixture.
Exact share is numerator/denominator; no floating equality substitutes for counts.
This is complete aggregate differential agreement on6 selected matchups, not a
per-board outcome differential or proof for every matchup. The reference remains
the accepted independent subset evaluator; no new external oracle ran.

| Case | Reference seconds | Candidate seconds | Speedup | Reduction percent |
| --- | ---: | ---: | ---: | ---: |
| S1 |5.7746823 |0.4335642 |13.319093920 |92.491981767 |
| S2 |6.1899589 |0.4151007 |14.911945222 |93.293966782 |
| S3 |5.9912317 |0.3087001 |19.407935728 |94.847468510 |
| S4 |5.6537304 |0.5124862 |11.031966129 |90.935432648 |
| S5 |5.6475972 |0.3745935 |15.076602237 |93.367205792 |
| S6 |5.8241733 |0.4394331 |13.253833860 |92.455013315 |

**Approved new aggregate2x target achieved:14.123631122x**, using
35.0813738 reference seconds /2.4838778 candidate seconds. All6 candidate calls
were faster; no per-case regression. This end-to-end ratio includes shared input
validation, legal-board traversal, both rankings, checked counts, cooperative
controls and complete publication; it is distinct from B1's rank-only result.

| Statistic, seconds | Reference | Candidate |
| --- | ---: | ---: |
| Minimum |5.6475972 |0.3087001 |
| Maximum |6.1899589 |0.5124862 |
| Mean |5.846895633333333 |0.4139796333333334 |
| Median |5.7994278 |0.42433245 |
| Sum |35.0813738 |2.4838778 |

Median paired speedup14.115519571x differs from ratio of medians13.667179590x.
Paired range11.031966129–19.407935728x. Aggregate throughput is292,856.946
reference boards/s versus4,136,203.480 candidate boards/s; each model completed
10,273,824 boards. Timing scopes and every raw observation are retained above;
six single observations per model are not sustained-load/statistical evidence.

### Consumption and actual resource observations

- Genuine calls:6 reference+6 candidate=12, all consumed, no permission remaining.
- Boards:10,273,824/model;20,547,648 total admitted/reserved/completed,0 unknown.
- Source-derived rank work:20,547,648 seven-card entries/model;41,095,296 total;
  431,500,608 reference five-card subset calls,0 candidate subset calls. These are
  algorithmic counts from complete N and unchanged bodies, not hot-loop counters.
- Source hashes:13 Gate2+13 pre+13 post=39, all identities matched;
  432,528 cumulative input bytes, within3MiB. No hash repeat or runtime hash.
- Body observation37.5667413s, summed calculation37.5652516s;
  non-calculation remainder0.0014897s through observed reporting boundary.
  Final statistics/projection reporting0.0003799s is nested in body/remainder,
  not additional time. Footer flush/test teardown and Cargo process overhead
  are outside that body observation. Test reported37.57s and final exit0.
- Every calculation was below115s; maximum reference6.1899589s and candidate
  0.5124862s. All admissions met120s remaining; whole body far below1560s.
  These are actual observations under cooperative checks, not hard guarantees.
- Captured stdout/stderr20,060 UTF-8 bytes, below16MiB. Runner's recorded pre-final
  evidence bytes19,261 excludes its own final record and Cargo/test wrapper lines.
  The collector retained all lines directly in this document. No truncation of
  repository evidence occurred; a tool-display excerpt was truncated only in chat.
- Fixed data/per-record capacity checks plus256KiB conservative margin stayed
  within256MiB scoped limit. No process RSS/full-lifetime memory measurement,
  parent-death cleanup proof, filesystem fsync or independent backup is claimed.
- No fixture, ordinary suite, build, helper, catalog, selector, B1 or solver reran.
  Cargo reported an up-to-date release target, finishing preparation in0.16s;
  no compilation line/build occurred. Gate2 ordinary308/0/6 remains historical
  evidence for this unchanged source, not a new Gate3 suite invocation.

### Updated generation-feasibility interpretation

Using candidate single-call min/mean/median/max, ideal47,008-class sequential
calculation-only projections are4.030937306 /5.405654057 /5.540838836 /
6.691930914 hours. The explicit1.5*observed-max planning assumption gives
10.037896371 hours; none is a guaranteed full-catalog bound or measured generation
run. Selected low-rank minima need not represent the full class distribution.
Persistence, validation, recovery, scheduling, thermal/sustained behavior and
coordination overhead remain unknown. All hypothetical P2/P4/P8/P16 efficiency
scenarios in the transcript are scalar estimates; no scaling experiment ran.

The end-to-end candidate result materially improves the evidence for feasible
future generation. Recommend considering the candidate for a separately approved
production integration decision after owner review; no production activation,
parallel scaling, complete payoff source or generation authorization follows.
The current public exact_equity still uses the reference implementation.

Fresh post-genuine independent source/evidence review: pending. Gate3 execution
permission is consumed in full. No correction, rerun or new phase is authorized.

### Fresh independent post-genuine review and final closure

Fresh reviewer b2_genuine_evidence_review independently inspected actual source,
retained transcript and scalar arithmetic: **0 Critical /0 Important /0 Minor**.
Verified unchanged production reference selection/test-only candidate, six literal
identities/order, twelve complete results, six exact comparisons, conservation,
exact numerators, self reversals, workload, elapsed statistics, throughput and
projection arithmetic. No reviewer edits, hashes, builds, tests or workloads.
No unresolved or deferred B2 findings; historical R2 findings remain separate.

The reviewer reproduced14.123631122x aggregate speedup,14.115519571x median
paired speedup,13.667179590x ratio of medians, the calculation/remainder totals
and all sequential/hypothetical projection formulas. Scope limits remain:
aggregate six-matchup agreement is not per-board/universal equivalence; selected
minima are not representative workload frequencies; scoped/cooperative controls
are not process RSS/hard termination; source identity is not executable custody;
stdout flush/readback is not crash durability or independent backup. Successful
execution verifies this actual happy path, not all fault-injection paths.

Final strict UTF-8, relative-reference, document-whitespace and git diff --check
readback passed. Retained transcript has exactly12 admission lines,12 return
lines and6 pair lines. No source edit followed the approved snapshot. HEAD stays
752366b2f5c8f1ab654d55c546a4630e4c94d3af, branch remains
feature/pe6-independent-verification; final working-tree status remains exactly:

```text
 M src/equity.rs
 M src/evaluator.rs
 M src/evaluator/direct_seven.rs
?? docs/reviews/pe6-4-p2-5-b2-equity-performance.md
?? src/equity/evaluator_comparison.rs
```

No staging, commit, push, merge, deployment, dependency/CI/toolchain/security/
environment change or PokerCoachApp modification. No new remote CI invocation;
CI#84 remains accepted baseline evidence only. The reviewed Gate2 local ordinary
308/0/6 and static checks were not repeated during Gate3.

Final scoped dispositions:

- Mathematical agreement: achieved for all6 complete paired matchups.
- Execution validity: successful single approved command, final test and exit0;
  limits/disclosed observations satisfied,0 unknown-progress calls.
- Approved aggregate performance target: achieved14.123631122x versus2x.
- Consumption:12/12 genuine calls and20,547,648 boards,39/39 source hashes;
  authorization consumed, no retry or additional workload allowance.
- Candidate selection recommendation: favorable evidence for separately reviewed
  and explicitly owner-authorized production integration; still test-only now.
- Full generation/source readiness: not established or authorized; projections
  are calculation-only assumptions with unmeasured overhead/scaling.
- Next gate: owner acceptance/evaluator-selection decision. Any source activation,
  scaling, generation or subsequent phase needs its own explicit scope/approval.

**PE6.4-P2.5-B2 — READY FOR INDEPENDENT REVIEW**

Actual execution and the required fresh independent review are complete within
this bounded task. This status does not assert production adoption or phase
acceptance by the owner.
