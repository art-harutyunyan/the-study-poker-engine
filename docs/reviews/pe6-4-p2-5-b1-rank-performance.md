# PE6.4-P2.5-B1 — Bounded release rank benchmark design

Date: 2026-12-11 (Asia/Yerevan). Decision owner: Arthur Harutyunyan.
**IMPLEMENTED AND EXECUTED under explicit approval — ready for independent review.**
Fresh design and source/evidence reviews:0 Critical /0 Important /0 Minor.
Section10 records owner approval, preparation failure/extension and actual one-shot
results. Earlier proposal/preparation labels are chronological and superseded by
that record within scope. Performance measured here is rank-only; adoption remains gated.

## 1. Owner acceptance and verified baseline

The B1 request explicitly accepts [P2.5-A](pe6-4-p2-5-a-direct-seven-card-evaluator.md)
and closes its candidate-correctness scope after external review0/0/0,
CI#83,307/0/3, bounded local passes and mandatory census. The candidate remains
test-only, not approved as production evaluator. This task authorizes this
focused design only. Existing R2 findings remain **0 Critical /2 Important /
1 Minor open**; no historical failure record changes.

Verified branch `feature/pe6-independent-verification`, initially clean including
untracked files, HEAD **`3e74decd47034274b780fc2dbddf7c3d2bd214fd`**.
Accepted P2.5 `ccf0904bb53f9882b9d618cfa46a0376a18c19ef` is an ancestor.
The P2.5-A commit changes exactly its document, evaluator.rs declaration,
direct_seven.rs and direct_seven/tests.rs. Reference bodies are unchanged;
production equity has no diff.
[PR#9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
is open/unmerged at that exact head.
[CI#83 /48778164495](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48778164495)
completed successfully. Read-only job/log inspection confirms:

| Existing job | Job ID | Ordinary results | Relevant evidence |
|---|---:|---|---|
| Verify (ubuntu-latest) |149959352901 |307 passed /0 failed /3 ignored across26 targets | correctness_pass and exhaustive census passed; Rust/Cargo1.100.1; regressions/fmt/Clippy/check successful |
| Verify (windows-latest) |149959353408 |307 passed /0 failed /3 ignored across26 targets | Same checks and count; no benchmark executed |

This is inspection of existing CI, not investigation or alteration of any OS.
The two published CI jobs consumed P2.5-A's reserved CI passes; its local and CI
allocations are exhausted. No repeat under that authorization.

Applicable AGENTS/README, approved [PRD](../PRD/poker-engine-prd.md),
[architecture](../architecture/technical-architecture.md), [roadmap](../plans/implementation-roadmap.md),
[mathematics](../specifications/mathematical-specification.md#3-showdown-evaluator),
ADRs[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md),
[0008](../decisions/ADR-0008-genuine-payoff-source.md), accepted
[PE2](pe2-final-acceptance.md), PE3 evidence already reconciled in
[P2.5](pe6-4-p2-5-generation-feasibility.md), and [R3](pe6-4-p2-4-r3-acceptance-assessment.md)
govern this design. Unchanged previously inspected mathematical/product bodies
remain applicable; only the new owner request supplies fresh B1 authority.

## 2. Actual source boundary and proposed three-file scope

[Reference](../../src/evaluator.rs): evaluate_best validates count/duplicates,
then evaluates21 five-card subsets for seven Cards, returning exact private
HandRank(category,[u8;5]). [Candidate](../../src/evaluator/direct_seven.rs):
checked seven-card array, first-duplicate validation, direct counts/rank/suit
masks, exact same category/zero-padded keys; no subset calls.
[Existing tests](../../src/evaluator/direct_seven/tests.rs) contain private
pascal(), unrank(&mut Run,...), Run and correctness_pass.
[equity](../../src/equity.rs), Card encoding, Cargo/lock and CI stay unchanged.
The existing sha2 dependency supplies future digest calculation; no new dependency.

| Approach | Trade-off | Proposal |
|---|---|---|
| Benchmark as child of existing tests module | Descendant accesses private pascal/unrank/Run and ancestor rank fields; no helper/body/visibility change | **Recommended** |
| Sibling benchmark plus extracted shared corpus module | Cleaner separation if reused repeatedly; changes existing helper callers/semantics and needs new regression scope | Unnecessary for one experiment |
| Public API/feature or benchmark dependency | Wider integration and maintenance | Outside scope |

Exact proposed future files:
1. This document: approval, actual commands/results/failure disposition.
2. `src/evaluator/direct_seven/tests.rs`: append **only**
   `mod rank_performance;`. Preserve every existing helper/test/constant body.
3. New `src/evaluator/direct_seven/tests/rank_performance.rs`: one ignored
   release-only test plus small local pass/report helpers.

Exact test path:
`evaluator::direct_seven::tests::rank_performance::rank_only_release`.
Use `#[ignore = "Separately authorized P2.5-B1 release rank-only performance experiment"]`.
Check !cfg!(debug_assertions) before corpus work. Keep the parent evaluator
cfg(test) boundary and the existing three ignored workload behaviors intact.
Ordinary selection will discover one additional ignored test (future307/0/4
if unchanged tests pass), not execute it. No CI configuration edit.

No ordinary regression/correctness/census rerun is proposed: this adds an ignored
child declaration, changes no accepted algorithm/helper/test body and is compiled
by the non-executing gates below. If that scope changes, stop for a new explicit
ordinary allocation including census and P2.5-A correctness; do not borrow old
allowances.

## 3. Exact corpus and digest — prepared outside rank timing

Construct exactly4,096 inputs, i=0..4095, using
`x_i=(17+104729*i) mod 133784560` in u64 and the accepted private Pascal/unrank
helpers. Do **not** call corpus(), goldens(), differential(), correctness_pass(),
or Run.reference/candidate/compare. Those construct or evaluate extra work.

Create one existing Run solely for unrank's identity/counter assertions; set its
construction phase limit120s (a new instance, not changed P2.5-A defaults).
A separate B1 elapsed guard covers the whole120s body; shared Run's300s outer
guard is not B1's control. Context/check/legality operations are outside timing.
pascal() once creates424 cells. Check table[52][7]=133784560.
Unrank caps364 coefficient inspections/input: **1,490,944 maximum** total.
Rank-back, strictly sorted IDs, range and seven-distinct-bit assertions remain.
A4,096-tuple ID copy, sorted once, requires4,095 adjacent pairs distinct.
The retained input vector keeps i order. This structured prefix is not a uniform
sample or a representativeness/rare-category guarantee for full generation.
No rejection sampling, system randomness,
64K corpus, canonical catalog or new evaluator call.

Corpus encoding for SHA256:
ASCII `TheStudy/PE6.4/P2.5-B1/corpus/v1\0` (literal terminating zero byte),
u32 LE count4096, then seven u8 Card IDs per input in original i order.
Payload IDs=28,672 bytes. Compute once after construction/legality/uniqueness,
outside measured intervals. Retain lowercase hex digest and specification/version.
No numeric expected digest is claimed in this design: exact construction/rank-back
checks establish the prescribed inputs; the digest identifies the actual retained
array. Do not claim independent regeneration merely from printing a digest.
Corpus order/shape and one digest do not require another evaluator pass.

## 4. Timing, output retention and finite accounting

One process, standard unchanged release profile/Rust1.100.1; no flags/profile/
target-CPU/environment changes. Two adapters have the same signature:
fn([Card;7])->Result<HandRank,EvalError>. Reference adapter calls evaluate_best
on a slice of that array; candidate adapter calls evaluate_seven directly.
Both retain their full checked boundaries.

Use one common non-inlined pass runner and a function pointer black_box'ed once
outside its interval. In each timed loop, black_box the input array, invoke that
adapter, black_box the actual result, and write the returned rank to its
preallocated output slot. Reference/candidate use identical loop/retention/error
structure. This includes common indirect dispatch, black_box, input copy,
light progress accounting, Result branch and output-store overhead. It is not
an isolated instruction-cost measurement; no subtraction of guessed overhead.

Preallocate **eight** Vec<Option<HandRank>> arrays of length4096, initially None.
On success store Some(actual rank); never synthesize a substitute. Record
attempted index immediately before the call and returned/completed progress after
it. A returned error stops that pass and the experiment immediately; record
error/index and available elapsed outside the hot loop. No clocks, hashing,
rank comparison, printing, corpus checks, vector growth or complex guard calls
inside each hand's timed loop. Minimal progress/error handling is shared overhead.

Exact fixed order:
- Warmup: R0, then C0; retain and validate both.
- Measured pair1: R1, then C1.
- Measured pair2: C2, then R2.
- Measured pair3: R3, then C3.

R-first twice/C-first once is the closest possible pair balance with3 pairs;
warmup is explicitly separate and not a measured sample. Sequential only.
Retain every duration, including slow passes; no calibration, adaptive passes,
extra warmup or automatic rerun. Warmup intervals are measured/reported but do
not enter measured medians. Check guards at stage/pass boundaries.

| Work | Reference | Candidate | Combined |
|---|---:|---:|---:|
| Warmup |4,096 |4,096 |8,192 |
| Three measured passes |12,288 |12,288 |24,576 |
| **Calls/complete success** |**16,384** |**16,384** |**32,768** |
| Five-card subset calls |344,064 |0 |344,064 |
| Genuine equity invocations /boards |0 |0 |0 |

No evaluation is used for setup, checksum, post-pass verification or failure
reproduction. Source-derived reference five-call charge is21 per successful
legal seven-card call, not hardware instrumentation. If a reference invocation
fails partway, its actual internal subset count may be unavailable: reserve/charge
21 conservatively for that attempt, distinguish it from completed subset work,
and retain the available attempted/returned counts without inventing progress.

## 5. Exact comparisons and rank checksum

Outside timing, after each complete warmup/measured pair:
1. Compare its reference and candidate ranks for all4096 hands.
2. For measured pairs only, compare each actual reference output with retained R0,
   and each actual candidate output with retained C0.
3. Require all slots populated before reading any rank; never treat None as a rank.

Successful full-run count:
- Cross-implementation:4*4096=**16,384 full-rank comparisons**.
- Repeat determinism:3*4096 for each implementation=**24,576**.
- Total **40,960 full HandRank comparisons**. At each edge also explicitly check
  category and each of five tiebreak components:40,960 category checks and
  204,800 component checks;286,720 explicit predicates including full equality.
  Do not count these as evaluator calls or as new independent expectations.

Require zero discrepancies; fail first with exact Card IDs/strings, pass, index,
both categories and all five keys. No tolerance or checksum-only acceptance.
Error detection stops at the failed call; cross-output mismatch is detected at
the first verification opportunity after its paired passes, not magically in the
timed loop. Preserve that bounded detection latency.

After verification, checksum each actual output array once, outside timing:
ASCII `TheStudy/PE6.4/P2.5-B1/ranks/v1\0`, u32 LE4096, corpus digest[32],
then category byte0..8 in accepted weakest-first order plus all five u8 tiebreak
values, in corpus order. Map categories explicitly; do not cast enum discriminants.
Use the same encoding for all8 arrays so all digests should agree; compare7
digests to R0 in addition to exact rank checks. This is a test-only identity
encoding, not a public serialization contract.

Runtime SHA operations:1 corpus +8 rank arrays=**9**, hash input<=256KiB total.
No extra corpus/hash-validation evaluator calls. Stream fixed encodings; no
per-hand allocation. On incomplete/error output, do not checksum absent values
or fabricate the missing digest.

## 6. Resource controls and failure record

**PROPOSED:** one benchmark invocation, at most32,768 attempted calls with
16,384 per implementation, no retry. Admit one pass only if its fixed4096 call
reservation fits. Exactly4096 success-path calls/pass; on failure retain actual
attempted/completed prefix and unexecuted reservation separately.
A single budget fixes loop bounds before timing; small index/counter updates
retain actual call attempts. Do not infer0 consumption from missing output.

Whole benchmark body<=120s cooperative elapsed, starting before construction and
covering warmup, measured loops, comparisons/hash and reporting. Check before/
after each stage/pass and periodically during untimed construction/verification.
A timed pass can exceed the deadline before the next check; the4096-call boundary
is finite but no hard-time guarantee. Record the actual triggering elapsed value,
120s limit and active phase. Compilation/process startup are excluded.
No OS supervisor, parent-death guarantee or policy/environment alteration.

Scoped data<=32MiB: charge actual capacities times size_of for input/identity
vectors and all8 output vectors, vector headers, Pascal table, fixed state and a
bounded report buffer; include inherited Run/test scratch conservatively.
Input and ID logical payload each28,672 bytes; outputs=
8*4096*size_of<Option<HandRank>>, not a guessed ABI size. Check capacities before
timing and budget buffer sizes before writing. No new table/cache. Allocator
metadata/runtime stacks/process RSS remain unmeasured/unavailable, not claimed
bounded by this scoped charge.

Benchmark diagnostics/evidence<=1MiB, using a bounded report writer with one
concise pass record and one failure/terminal summary, no per-hand successes.
Static assertions/early failures must also have bounded messages. Retain completed
observations progressively after each pass, before admitting the next; the final
document copies actual output. This is not a crash-durable journal. On abrupt
termination live counts may be unavailable; reserve the full one-invocation
allowance conservatively and seek new authority before any rerun.
A source-review/compile problem also does not grant another benchmark attempt.

No historical R2 obligation is retroactively resolved. Bad/slow results stay
evidence. Do not change candidate code, weaken2x, discard samples or run B2 to
debug an unexpected outcome.

## 7. Proposed preparation, build and execution allocation

Only after explicit approval. No commands in this section ran during design.

| Command / action | Maximum count | Purpose / stop gate |
|---|---:|---|
| rustc -Vv; cargo -V |1 each | Record actual working compiler/Cargo; require pinned1.100.1, no installation/investigation |
| cargo fmt --all -- --check |1 | Non-executing format verification |
| cargo clippy --all-targets --locked -- -D warnings |1 | Compile/lint test code, no evaluator execution |
| cargo check --all-targets --locked |1 | Compile check, no test execution |
| Release exact list command below |1 | Compile release test artifact and show exactly one selected ignored benchmark; no test execution |
| Release exact run command below |1 | Reuse unchanged source/profile/artifact build context; execute only that benchmark |
| Read-only Git/source identity preflight + postflight |1 each | Bound actual source/checkpoint/scope; no publication |
| Fresh implementation/evidence review |1 read-only review | Zero evaluator/build/test budget; actual results checked before owner report |

There are two release Cargo test commands, one list and one execution; no separate
--no-run, preliminary test, broad release suite or additional build invocation.
Cargo may check its build freshness in the run command; no code/config changes
between list/run. No retry or guarantee of caching/build duration is assumed.

Exact list:
`cargo test --release --locked --lib evaluator::direct_seven::tests::rank_performance::rank_only_release -- --ignored --exact --list`

Require exactly one listed test with this name. Exact one-shot execution:
`cargo test --release --locked --lib evaluator::direct_seven::tests::rank_performance::rank_only_release -- --ignored --exact --nocapture`

The owner-approved B1 execution sequence is implement, compile/check/list, then
one benchmark. No separate failing evaluator/benchmark RED invocation is proposed
or authorized; it would consume extra calls. This explicit one-shot experimental
workflow is part of the approval request, not an implicit TDD budget extension.

Identity pre/postflight binds current HEAD, exact dirty paths/diff (new untracked
benchmark expected), and SHA256 of these9 files: src/lib.rs, src/cards.rs,
src/evaluator.rs, src/evaluator/direct_seven.rs, src/evaluator/direct_seven/tests.rs,
src/evaluator/direct_seven/tests/rank_performance.rs, Cargo.toml, Cargo.lock,
rust-toolchain.toml. Up to18 file hashes and2MiB aggregate read/hash input
(<=1MiB/snapshot); no repeated hashing loop. Source manifest plus baseline/diff
identifies the uncommitted experiment honestly; HEAD alone does not identify it.
Document itself is updated with evidence and is not self-hashed. Record existing
release profile/flags and identical invocation context, no changes. This is not
a reproducible-build attestation or T01 artifact-binding framework.
Including runtime hashes:<=27 SHA operations, source+runtime inputs<=2.25MiB.

No local ordinary/P2.5-A/census execution allocation is requested. Future
owner-authorized publication may run ordinary CI, leaving the benchmark ignored;
that is separate from this execution authority. No dispatch/publication now.

## 8. Eventual evidence, arithmetic and acceptance

Retain source baseline+manifest/diff identity, compiler/Cargo, release/debug guard,
exact command/list selection, corpus spec/count/digest, all8 order-labelled
durations and counts, actual comparison totals, all8 rank checksums, scoped charge,
guards/failures and interpretation. No benchmark outcome exists yet.

Timing scopes: construction/identity/digest; each warmup; each of six measured
passes; post-pair comparisons/checksum; reporting; whole benchmark body.
The common pass runner's interval surrounds only its evaluation/retention loop.
Record nanosecond durations via Instant/Duration and finite positive seconds.
Measure the shared clock/dispatch/store cost inclusively, not through extra
empty-loop calibration. Whole-body observation includes prior report writes up
to final receipt creation; the receipt's own output I/O is excluded/disclosed.
Cargo/process wall time, if not reliably exposed by existing tooling, is explicitly
unavailable; do not add a controller to obtain it.

For each pass: eval/s=4096/t_seconds; ns/hand=t_nanoseconds/4096.
Report every R1..R3/C1..C3, min/max/median durations, median throughputs and
paired Rj/Cj. Main speedup=median(R)/median(C), not median(pair speedups).
Relative duration reduction=1-median(C)/median(R); retain negative values if any.
Report range/median as descriptive variation, no statistical significance,
sustained-load, universal throughput or hardware-cause claims. Short candidate
intervals may have material timing/loop overhead; no larger/repeated run by default.

Separate dispositions:
- **Mathematical agreement:** all required exact comparisons pass; complete slots.
- **Execution validity:** all32768 calls, guards/identities, positive finite measured
  durations and retained observations satisfy contract. Missing/skipped work fails.
- **Performance target:** proposed median speedup>=2.0, fixed on approval; achieved
  or missed from actual values. A valid sub2x result is a target miss, not concealed
  or redefined. Neither outcome authorizes adoption.

P2.4's selected reference mean9.7573328166667s, median9.66812775s and historical
separate A2.8878493s are different contexts. Do not divide them by rank speedup
and label candidate equity runtime verified. Enumeration, arrays, control checks,
counts, rank comparison and publication remain extra costs. No production
activation, full-generation budget or scaling inference follows from B1.

## 9. Next boundary, review and approval request

P2.5-B2 remains a separate future design/adapter/workload decision: proposed6
representatives*2 implementations=12 genuine invocations/20,547,648 boards,
no full-matchup warmup. No B2 adapter, catalog/input selection, equity CLI, complete
matchup, parallelism, generator or P2.6 work is authorized here. Existing algorithms,
reference/oracle/correctness behavior and all historical evidence are protected.

Approve/revise the3-file scope, private helper reuse without body changes,
one-shot ignored release architecture, exact4096 corpus and32768-call budget,
40960 full-rank comparisons, proposed>=2x criterion,120s/32MiB/1MiB guards,
build/list/non-executing/hash allocations and no ordinary rerun. Implementation
and execution remain blocked until the owner explicitly approves this concrete
design. Approval does not grant Git publication, benchmark repeats or B2.

One fresh independent read-only design/builder review completed on2026-12-11
(`/root/b1_benchmark_design_review`): **0 Critical /0 Important /0 Minor**;
builder check: **nothing important left**. It checked actual source/privacy,
helper reuse, timing fairness, complete output verification, finite counts/digests,
controls/commands/CI exclusion and interpretation/authorization limits.
No reviewer workload or file edit occurred. Existing R2 findings stay open separately.

Final documentation checks: strict UTF-8, relative file references, no replacement
characters/trailing whitespace and git diff --check. Tracked comparison against
accepted HEAD is empty, so protected source/tests/Cargo/CI/historical files remain
unchanged. Git's existing external user-ignore permission warning was observed;
no configuration/permissions changed. Final status is exactly one untracked file:
`?? docs/reviews/pe6-4-p2-5-b1-rank-performance.md` at the verified branch/HEAD.
Current turn: this document only; no build/test/hash/corpus/evaluator/benchmark,
genuine calculation or solver workload; no code/security/environment/CI/dependency
change, stage/commit/push/merge/deploy.

**PE6.4-P2.5-B1 — BENCHMARK DESIGN READY FOR OWNER APPROVAL**.
Stop before implementation and execution; no subsequent experiment by implication.

## 10. Owner approval and implementation/execution ledger — 2026-12-11

The owner replied **“Approve B1 design, implementation and one benchmark”** to
the concrete section9 scope/budget request, including the explicit one-shot
workflow without RED evaluator work or ordinary-suite repetition. Earlier
design-only labels are chronological; this record authorizes only that scope.
No genuine equity, B2, activation, benchmark repetition or Git publication.

### Focused rank benchmark implementation plan

For agentic workers: superpowers:executing-plans inline; one fresh read-only
source/evidence review at completion. Spec: sections1–9 above. Goal: one truthful
release rank-only comparison. Architecture: ignored descendant test, unchanged
private corpus helpers, preallocated outputs, common pass runner and exact retained
result verification. Tech stack: existing Rust1.100.1/std/sha2; no new dependency.
Global constraints: exact3-file scope,32768 calls,40960 full-rank comparisons,
120s/32MiB/1MiB guards,27 SHA operations maximum, no ordinary test or repeat.
Review focus: output completeness; error-prefix accounting; fair timed loops;
exact category/padding verification; benchmark exclusion from ordinary execution.
Each is covered by runtime assertions/guards or the exact list/source checks.

One task, interfaces: unchanged checked evaluators and pascal/unrank/Run inputs;
one ignored rank_only_release test, no production caller. No shared-task conflict.
Use the owner-designated directory/document; no additional worktree, workflow,
controller, plan file or baseline test. Explicit one-shot owner workflow controls
the TDD/default extra-run instructions.

- [x] Add only the child declaration and benchmark module specified in section2.
- [x] Format source; run the approved version/fmt/Clippy/check gates once each.
- [x] Bind the9-source preflight snapshot and exact dirty paths; release-list once,
  require exactly the selected ignored benchmark and no source change before run.
- [x] Execute the exact release benchmark once, retain all actual output and
  distinguish execution/math/performance dispositions without any extra calls.
- [x] Postflight source snapshot once; reconcile all calls/comparisons/hash use.
- [x] Obtain fresh read-only review, record findings/limitations and final checks;
  stop at owner review without publication or later workload.

Preflight: expected accepted HEAD remains3e74decd; only this design was untracked.
No implementation, compilation, corpus, hash or benchmark work had run at approval.

Preparation history: `cargo fmt --all` formatted the new module. The approved
version queries report rustc1.100.1(20ddd01716a87c0fcf06ae4752d85a4abc15bcdf),
host x86_64-pc-windows-msvc, LLVM23.1.5; Cargo1.100.1(3acc79c0c).
The one allocated fmt check passed. The one allocated Clippy call failed on
clippy::assertions_on_constants for assert!(!cfg!(debug_assertions)). No test,
corpus, evaluator, hash or benchmark ran in that call. Subsequent check command
in the batch was not reached. The root cause is the compile-time-constant
assertion, not the release-only policy. Corrected the guard to if cfg!(...) {
panic!(...) }, preserving debug rejection before any workload. No algorithm,
helper or benchmark workload changed. Clippy allocation is exhausted; a second
invocation requires explicit extension. Genuine benchmark allowance remains unused.

The unused approved `cargo check --all-targets --locked` then passed(exit0) after
the guard correction. A narrow request for one extra Clippy and one final fmt
check is pending; neither was retried. No benchmark/evaluator authorization is
consumed by compilation/listing. Source preflight performed exactly9 SHA256 file
hashes,60,157 bytes total, at unchanged HEAD3e74decd. Exact dirty set: this new
document, tests.rs child declaration, and the new rank_performance.rs only.

| File | Preflight SHA256 |
|---|---|
| src/lib.rs | ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 |
| src/cards.rs | 31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 |
| src/evaluator.rs | b80b351d16b94f1e1ae3a47384a3f93a70a4ac1ad7a4377e14a76bbd66544e52 |
| src/evaluator/direct_seven.rs | 8a1d004c409ff81834bfc209e653bac958d321129c55b5a076950f8ae2e06ed4 |
| src/evaluator/direct_seven/tests.rs | c8f9e12012346ceca62c0ffa9816a5b3ab65a9ed52b9fa146806bbb4ad75bd3a |
| src/evaluator/direct_seven/tests/rank_performance.rs | add6736f613eade0a5a476893125bc38894ada6ca6ba1d03321fb6f2c621e5b2 |
| Cargo.toml | 2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 |
| Cargo.lock | db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 |
| rust-toolchain.toml | db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d |

No source/profile/environment changes are permitted between listing and the
eventual one-shot execution. Documentation evidence may be appended.

Approved release listing completed(exit0), optimized release build19.16s. Output:
`evaluator::direct_seven::tests::rank_performance::rank_only_release: test`;
`1 test, 0 benchmarks`. The latter is libtest's unit-test classification of the
ignored experiment, not an executed workload. Exactly one selected test listed;
zero evaluator calls, corpus inputs or runtime SHA operations executed.
Benchmark execution remains unstarted pending the extra preparation-check approval.
Fresh source/evidence review is underway, read-only, with runtime evidence pending.

Initial independent static implementation review
(`/root/b1_implementation_evidence_review`) found0 Critical /0 Important /0 Minor.
Runtime evidence review remains pending because the benchmark has not run.
Reporting interpretation: verification_ns includes post-pair rank checks, hashes
and the two digest-progress report writes. reporting_ns measures report writes,
so those observations overlap and must not be added as disjoint phase costs.
The reviewer confirmed disclosure is sufficient; actual rank-timing intervals
exclude all those writes and are unaffected. No source change after listing.

Preparation disposition: awaiting the narrow extra Clippy/final-fmt approval.
One benchmark invocation remains unused; no4,096-hand corpus, evaluator call,
runtime hash, ordinary correctness/census rerun or genuine calculation executed.
Exactly9 source SHA operations consumed;18 total operations remain within the
approved27 for runtime9 and postflight9. No Git publication or later phase.

The owner explicitly approved **one extra Clippy and final fmt check** after the
preparation lint failure. Both approved extension commands passed(exit0):
`cargo clippy --all-targets --locked -- -D warnings` and
`cargo fmt --all -- --check`. No source edits, evaluator calls or hashes occurred
in this extension. HEAD and exact3-file dirty set remain unchanged.
The single approved benchmark invocation is now admitted/reserved for32768 calls;
this allowance is consumed on launch and is not available for automatic retry.

### One-shot execution evidence

The exact section7 release command ran **once** and completed(exit0):1 selected
test passed,75 filtered out. No correctness_pass, other ignored test or ordinary
suite executed. Cargo reported the optimized artifact current in0.18s; harness
observation0.10s, tool command wall observation0.7257223s (includes launch/output,
not substituted for rank intervals). Benchmark body observed97,024,900ns,
limit120,000,000,000ns; final receipt I/O excluded as designed.
No compiler/profile/CPU flags or environment were changed.

Actual corpus:4096, coefficient inspections190737 (<=1490944), first IDs
[0,1,2,4,5,7,8], last[4,10,12,20,25,29,42]; all legality/uniqueness checks passed.
Corpus SHA256 under section3 encoding:
`12c35ae6f7f1da17b1f3301d72dab42cea5054eeb1c8b999fd530f791d524c2f`.
Setup/construction/identity observation3,868,600ns. Rank size6 bytes,
Option<HandRank> slot size6 bytes in this build, not a public ABI promise.
Scoped capacity/data charge1,315,120 bytes (<32MiB), including conservative
scratch/report capacity; not measured allocator/RSS peak.

| Execution order | Pass | Type | Elapsed ns | Elapsed ms | Evaluations/s | ns/hand |
|---:|---|---|---:|---:|---:|---:|
|1|R0|Warmup|24488600|24.4886|167261.501269979|5978.662109375|
|2|C0|Warmup|925700|0.9257|4424759.641352490|226.000976563|
|3|R1|Measured|24525800|24.5258|167007.804026780|5987.744140625|
|4|C1|Measured|944500|0.9445|4336686.077289571|230.590820312|
|5|C2|Measured|994200|0.9942|4119895.393281030|242.724609375|
|6|R2|Measured|19352500|19.3525|211652.241312492|4724.731445312|
|7|R3|Measured|15553700|15.5537|263345.699094106|3797.290039062|
|8|C3|Measured|803700|0.8037|5096429.015801916|196.215820312|

Every row completed4096 attempted/returned/successful calls; no failed calls,
discarded samples, retries, calibration or additional warmups.
Measured reference min/median/max:15.5537 /19.3525 /24.5258ms.
Measured candidate min/median/max:0.8037 /0.9445 /0.9942ms.
Main median-duration ratio: **20.489677078x**; relative duration reduction
**0.951194936055** (~95.1195%). Median throughputs211652.241312492 reference
and4336686.077289571 candidate evaluations/s; median ns/hand4724.731445312
and230.590820312 respectively. Paired speedups R1/C1=25.966966649,
R2/C2=19.465399316, R3/C3=19.352619136. Main ratio is not the median of those
pair ratios. Descriptive range/median:reference0.463614520, candidate0.201694018.
No cause of variation is established.

All40,960 full-rank comparisons,40,960 explicit category checks and204,800
component checks passed, zero discrepancies. All8 actual output arrays produced
the identical section5 rank digest;7 digest comparisons passed:
`c8b700cad29c6396546377b37a9ce9bbbdd72ea6ae4be1713409ee04dd064204`.
The exact equality checks, not this digest alone, establish observed agreement.
Runtime SHA operations9, hash input225861 bytes (<256KiB).
Post-pair inclusive verification observation4,930,900ns; reporting observation
903600ns before its reporting-summary record. These overlap as disclosed above;
the latter excludes its own record/final receipt. Diagnostic count2816 bytes
before that summary. The retained ASCII summary adds216 bytes and receipt357
bytes including their newlines:derived complete report3389 bytes (<1MiB).
This is a scalar readback of retained text, not another benchmark or hash.
No process RSS or underlying clock-resolution measurement was obtained.
Nanosecond units do not establish nanosecond accuracy; sub-millisecond candidate
passes are sensitive to shared loop/clock/dispatch/scheduling overhead. No extra
iteration was added to compensate. Three passes do not establish statistical
significance, sustained throughput or representative full-inventory performance.

Disposition: **execution valid; exact mathematical agreement; approved2x target
achieved**. This measures checked rank calls plus shared harness costs only.
No candidate equity runtime, full-generation throughput, parallel efficiency or
production acceptance follows. P2.5-B2 remains a separate owner decision.

Postflight performed the remaining9 source hashes:all9 exactly match the
preflight table;60,157 bytes again. Source SHA operations18 /120314 bytes;
including runtime **27 total SHA operations /346175 total hash-input bytes**.
No source/profile edits occurred between listing, execution and postflight.
Actual evaluator consumption:reference16384, candidate16384, combined32768;
source-derived reference five-card charge344064, candidate subset calls0.
Genuine equity invocations0 and genuine boards0. The single benchmark allowance
is exhausted; no further local benchmark/correctness allocation remains.

Retained terminal receipt (actual benchmark output):

```text
B1 COMPLETE execution_valid=true exact_agreement=true reference_attempted/returned/completed=16384/16384/16384 candidate_attempted/returned/completed=16384/16384/16384 reference_five_charge=344064 genuine_invocations=0 genuine_boards=0 body_elapsed_ns=97024900 limit_ns=120000000000 final_receipt_IO_excluded=true; no rerun, no production activation, no B2
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 75 filtered out; finished in 0.10s
```

Final independent source/runtime-evidence review completed
(`/root/b1_implementation_evidence_review`): **0 Critical /0 Important /0 Minor**.
It independently read actual source/evidence and recomputed scalar counts/ratios;
no reviewer edits, hashes, builds/tests/evaluator/benchmark workload. It confirmed
the bounded rank-only result, one-shot consumption, source/guard evidence and
disclosed limitations. Existing historical R2 findings remain0/2/1 open separately.

Final checks: strict UTF-8/local references/whitespace and git diff --check pass.
Exact changes remain the3 approved paths: tests.rs only adds its child declaration;
new rank_performance.rs and this new design/evidence document. Accepted candidate,
reference, helpers/correctness, equity, Cargo/lock, CI and historical reports are
unchanged. Existing external user-ignore permission and LF/CRLF notices were
observed without changing configuration or permissions. HEAD3e74decd47034274b780fc2dbddf7c3d2bd214fd,
branch feature/pe6-independent-verification; one tracked modification/two untracked
files, no staging or publication. Latest remote CI remains accepted#83, not a new
B1 CI result. No ordinary suite, P2.5-A pass/census rerun, new CI dispatch,
candidate activation, B2 or generation task was initiated.

Next owner decision: accept/review this limited rank result and decide whether
to authorize a separate B2 design. Do not infer permission for its adapter,
canonical selection or genuine calculations.

**PE6.4-P2.5-B1 — READY FOR INDEPENDENT REVIEW**.

