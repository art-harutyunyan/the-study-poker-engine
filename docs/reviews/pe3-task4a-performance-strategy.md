# PE3 Task 4A — performance strategy and cache decision plan

Date: 2026-12-04. Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Reviewed/observed HEAD: `49fe1d1c6d7f07d165c6daecd306c6135921ae8d`.
Initially clean working tree. Active Rust: `1.100.1-x86_64-pc-windows-msvc`,
rustc `1.100.1 (20ddd0171 2026-11-25)`.

**Status: proposal for review, not execution authorization or an accepted cache
decision.** This task creates only this report. No source, tests, configuration,
accepted ADR or historical evidence changes. No new benchmark, complete equity
calculation, warmup, supervisor smoke or performance workload is executed.

## 1. Evidence and source basis

Read the [roadmap](../plans/implementation-roadmap.md),
[PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[PE2 acceptance](pe2-final-acceptance.md),
[successful Task 2C attempt](pe3-task2c-second-attempt.md),
[Task 3A](pe3-task3a-evidence.md), and [Task 3B](pe3-task3b-evidence.md).
Inspected evaluator, exact equity, ranges, child protocol and Windows supervisor.
Existing phase approvals are supplied by the owner; historical reports retain
their original time-specific pending gates and are not rewritten here.

The exact kernel streams C(48,5) boards with fixed-size arrays and counters.
Each board calls `evaluate_best` twice on seven cards; each call checks all
C(7,5)=21 five-card subsets. There is no memoization or category-based reduction
of the subset count. Rank/group sorting and category branches can have different
costs on different inputs. Controls are polled every board and before publication.
Ranges condition weights and enforce a hard maximum of one exact call per public
request. A library deadline does not enforce process memory or hard termination.

### Authentic existing measurement, not rerun

Source of measured run: `f11781d0fb81a085ab4253e572725aee903b6116`.
Windows ARTHUR-PC; Rust 1.100.1 MSVC, release. Hero Ac Ad, Villain Ah As.

| Observation | Recorded value |
| --- | ---: |
| Completed legal boards | 1,712,304 |
| Seven-card evaluator calls, derived as 2 per board | 3,424,608 |
| Supervised elapsed including startup/exit observation | 3,568 ms |
| Child test-harness duration, rounded | 3.52 s |
| Parent test-harness duration | 3.70 s |
| Peak measured child working set | 5,718,016 bytes = 5.453125 MiB |
| Combined raw child output / retained bytes | 316 / 316 |
| Maximum monitor gap, rounded upward | 22 ms |
| Child exit / reaped / active job members | 0 / true / 0 |

The run emitted PE3_VERIFIED with W=L=37,210, T=1,637,884, N=1,712,304,
H2=V2=1,712,304 and equities 0.5/0.5. No violation or forced termination was
reported. Counts are genuine observations; evaluator-call count follows source
structure and is not an instrumented call counter.

Descriptive rates using the **total supervised clock**, N/3.568 and 2N/3.568:

- **479,905.830 board visits per supervised second**.
- **959,811.659 seven-card calls per supervised second**, equivalent workload.
- Source-implied five-card subset evaluations: 21*2N=71,916,768 per matchup;
  not a separately measured five-card timing.

These are one-run end-to-end workload rates, not general evaluator throughput.
No kernel-only, evaluator-only, board-generation, control-polling, IPC, startup,
exit-observation or allocation timing was collected. Subtracting rounded child
test duration from supervised elapsed would not isolate protocol overhead.
The working-set observation covers the child, including its runtime/threads,
not just algorithm state; it is not total machine RAM or parent/Cargo memory.
Fixed-size kernel source is not an instrumented allocation measurement.

PE2 separately measured 681,997.051 seven-card calls/s in a 0.146628 s release
loop over nine repeated hot golden hands. That fixture microbenchmark and this
complete-board workload have different input mixes, compiler optimization
opportunities, clocks and sampling noise. The higher PE3 derived rate does not
establish an evaluator speedup. PE2's approximate 5.02 s arithmetic illustration
cannot be subtracted from PE3's 3.568 s to estimate overhead. Neither supports
a confidence interval, worst-case time or performance guarantee.

## 2. Workload arithmetic and illustrative projections

One compatible pair excludes four cards: N=C(48,5)=1,712,304. For k distinct
compatible positive opponents, independent exact traversal costs k*N boards
and 2*k*N seven-card calls. Conditioning itself does not visit these boards.

| Opponents k | Board visits | Seven-card calls | k*3.568 s illustration |
| ---: | ---: | ---: | ---: |
| 1 | 1,712,304 | 3,424,608 | 3.568 s |
| 2 | 3,424,608 | 6,849,216 | 7.136 s |
| 10 | 17,123,040 | 34,246,080 | 35.680 s |
| 100 | 171,230,400 | 342,460,800 | 356.800 s (5.947 min) |
| 1,225 | 2,097,572,400 | 4,195,144,800 | 4,370.800 s (72.847 min) |

The last column is linear extrapolation from one pair with repeated startup
implicitly charged each time. It excludes compilation and unmeasured request,
conditioning, scheduling, thermal and long-run effects; it is neither a benchmark
nor an approved runtime budget. A persistent-process batch could change both
overhead and resources. There is no measured range-execution rate.

Current public policy stays max=1, including requests that might someday hit a
cache. Maxima above 1 fail construction; workloads above the permitted count
fail before any exact call. Projected feasibility cannot authorize changing that
policy. Cache hits must not silently grant a larger request or hidden miss batch.

For scale only: C(52,2)=1,326 possible hole Combos; each leaves C(50,2)=1,225
compatible opponents. Ordered legal pairs=1,326*1,225=1,624,350; unordered
player-pair identities=812,175. Naive ordered full precomputation visits
2,781,381,002,400 boards and makes 5,562,762,004,800 seven-card calls.
Using the same unsupported linear rate would mean 5,795,680.8 s (~67.08 days),
before failures, validation or storage. Reversal sharing halves compute only if
explicitly adopted; no suit-symmetry compression is assumed. All-pairs generation
remains unapproved regardless of storage size.

## 3. Proposed Task 4B protocol — owner approval required

**Recommendation: measure uncached single pairs first; defer cache development
until realistic request identities and reuse distributions are established.**
No evidence of expected hit rate, reuse distance, interactive latency target,
concurrency or persistent working set currently justifies a cache implementation.

### Minimal candidate set and fixed execution order

| Proposed run | Hero / Villain | Purpose |
| --- | --- | --- |
| A1 | Ac Ad / Ah As | Historical anchor, same-rank pairs and suit-symmetry golden |
| A2 | Ac Ad / Ah As | One deterministic repeat under the same candidate source |
| B1 | As Kh / Qc Qd | Mixed broadway ranks against a pocket pair |
| C1 | 7c 6c / Ad Kh | Suited connected ranks against distinct offsuit high cards |

All are valid disjoint pairs, each still exactly N boards and 2N seven-card
calls. They explore different suit/rank/category branch mixes, not different
enumeration sizes or proven worst cases. Three identities and four sequential
attempts are a small characterization set, not statistical coverage. No reversed
orientation or fifth run is implicit. Historical A is not an extra run allowance.
Every listed new run and repeat remains **unapproved**.

Proposed workflow (not runnable authorization):

- [ ] Owner approves exact input allowlist, four attempts, limits, retention and
  narrowly scoped harness/instrumentation implementation; no cache or range batch.
- [ ] Implement only approved measurement changes under TDD; independently review
  source identity, selection, stop paths and reporting. Run newly authorized bounded
  safety fixtures before full execution. None of this is implemented in Task 4A.
- [ ] Obtain a new reviewed source SHA and completely clean checkout. Build release
  with locked dependencies and Rust 1.100.1 outside the experiment clock; ordinary
  gate first. Record build/profile/target/environment identity and elapsed build time
  separately. Preserve the executable/source snapshot check.
- [ ] Obtain fresh explicit execution authorization naming each ordered attempt and
  its reviewed entry command. Deduct its attempt allowance before invocation, even
  if preflight fails; no automatic retry. Do not reuse earlier PE3 authorization.
- [ ] Launch one supervised fresh child per attempt, sequentially. No full-matchup
  warmup is discarded or added: A1 is the first measured process run and A2 the
  repeated one. Record OS/background load, power mode and compiler/CPU identity;
  fresh process does not mean cold CPU/OS caches. Do not silently tune system state.
- [ ] Record N, exact W/L/T, doubled numerators and equities, child/parent/Cargo
  exit, readiness, reaping and final job membership. Require integer conservation
  and conversion checks; compare A1/A2 counts bit-for-bit and historical A counts.
  Non-A cases need generic correctness checks, not a fabricated 0.5 golden.
- [ ] Preserve every success/failure record in a bounded versioned evidence packet
  with hashes, source/input identity, attempt order and verification status. Temporary
  OS files alone are not durable evidence. Summarize only successful comparable
  complete runs; retain all failed attempts and give their cause/progress, no rates
  from partial traversal represented as complete throughput.

### Measurement definitions and proposed instrumentation

Keep the existing supervised clock from before spawn to observed child exit as
the primary resource measure. Add, only after source review, a child monotonic
timer immediately around the exact-equity call, emitting one bounded duration
field with its result. This is **kernel-call time** including validation, traversal,
both evaluations, counters and cooperative checks, not evaluator-only time.
Report N/t and 2N/t separately for supervised and complete kernel-call clocks.
Do not derive separate component costs by subtracting incomparable runs.

Evaluator-only and enumeration-only profiling remain unmeasured. If later needed,
propose separate bounded component probes or sampled instrumentation with explicit
call/board counts and budgets, and quantify instrumentation overhead. They are
not implied additions to the four-run plan. Never time every evaluator call with
heavy clocks and label that overhead-free throughput.

Continue handle-based peak child working-set measurement and report memory API
failures, maximum unrounded sampling Duration (rounded upward for display), raw
combined stdout/stderr bytes, retained bytes, disk/temporary bytes, termination
cause and acknowledgement time. Peak working set is resident process memory,
not heap-only, algorithm-only or parent/whole-machine memory. Parent/Cargo memory
is separately unmeasured unless additional instrumentation is approved.

### Proposed resource envelope, not approved budgets

| Limit | Per attempt | Four-attempt aggregate proposal |
| --- | --- | --- |
| Complete pair computations | At most 1 | At most 4 attempts, including failures |
| Legal board visits | At most 1,712,304 | At most 6,849,216 |
| Seven-card calls | At most 3,424,608 | At most 13,698,432 |
| Cooperative / hard child window | 115 s / 120 s | 460 s / 480 s maximum allocated windows |
| Peak child working-set stop trigger | 512 MiB | One child at a time; not a cumulative-memory claim |
| Target / maximum monitor gap | 20 ms / 250 ms | Every attempt must comply |
| Child output + parent diagnostic reserve | 1 MiB, including 64 KiB reserve | 4 MiB total experiment evidence/output cap |
| Temporary/evidence storage | Included in the 1 MiB, no board dumps | Included in 4 MiB, not another 4 MiB allowance |
| Parallelism / automatic retry | None / none | None / none |

Compilation artifacts and ordinary Cargo gate logs stay outside the experiment
window/output accounting and must be reported separately. Experiment stdout
retained on disk counts against the same storage budget; avoid duplicated full
logs. Preflight free space and reserve the entire proposed budget before launch.

Existing enforcement is a Job Object with one active process and kill-on-close,
nonce-bound START/PING/CANCEL IPC, explicit child cancellation flag, two bounded
stream readers and handle-based memory sampling. A separate watchdog terminates
the job at hard-limit-minus-50-ms headroom; report actual exit acknowledgement and
reject late/ambiguous outcomes. Thresholds are monitored stop triggers, not
instantaneous physical caps. A library deadline alone cannot replace these.

Aggregate enforcement needs reviewed preflight bookkeeping that persists consumed
attempt count and reserved runtime/output allowance outside the clean source
checkout. Reserve a whole remaining per-run window before starting, abort before
launch if cumulative allocation would exceed the cap, and reconcile actual output
after each reaped child. If collector writes a file, enforce its byte cap on write,
not retrospectively. Account ledger/manifest bytes inside the output cap. No such
extension exists yet. Any abnormal stop, resource/monitor/control violation,
missing result/cleanup, mathematical mismatch or lost output halts the sequence;
remaining runs require owner disposition, not an automatic retry or budget increase.

### Existing Windows supervisor extension assessment

Reusable mechanisms exist for isolation, process measurement, IPC, watchdog,
output caps, exact selection, clean source, snapshots and cleanup. However full
mode currently fixes `PAIR`, the Ac/Ad/Ah/As child construction and the specific
suit-symmetry golden; it does not dispatch arbitrary pairs or range requests.
It cannot safely run B/C just by changing an environment string or test filter.

A separately approved extension could use a small fixed reviewed pair allowlist
and exact named entry selection, cross-check authorization/input/child identity,
retain generic complete-count validation for every pair and apply the A-specific
golden only to A. Bind metadata and executable snapshot to all changed inputs.
Require negative tests for unknown/reversed pairs, broad test selection, stale
source, old authorization, nonempty tree, extra attempts, full-budget refusal,
lost output, cancellation and cleanup. Independently review before authorizing
any full run. Preserve all current limits; do not weaken the golden to admit B/C.
The public range one-matchup policy remains unchanged, and this is not a proposed
multi-matchup child or general batch engine.

## 4. Cache architecture comparison — no option approved

| Option | Possible benefit | Cost, safety and testing consequences |
| --- | --- | --- |
| No cache | Smallest design; direct counts/provenance per authorized call | Repeated pairs recompute; no measured request reuse yet. Keep as baseline. |
| Small bounded in-memory exact-pair cache | Reuse repeated identical pairs within a process | Explicit entry/byte cap, deterministic eviction and memory accounting; no benefit across fresh children. Test hit/miss, orientation, eviction, invalidation and control handling with synthetic data. |
| Explicit bounded on-disk results | Reuse curated results across sessions with inspectable provenance | Versioned manifest/reader, byte/entry caps, atomic publication, validation, corruption and interrupted-write tests; generator workload separately authorized. No hidden compute on a miss. |
| Full precomputed matrix | Lookup for covered model/identities | Expensive generation/validation, compatibility lifecycle and storage; no demonstrated demand. Neither generation nor deployment is approved. |

### Identity, orientation, provenance and invalidation

Any future key must identify standard 52-card exact preflop heads-up, no known
board/additional dead cards/rake, current tie-half-credit semantics, exact method
(not sampled/approximate), canonical two Card IDs per player, explicit Hero/Villain
orientation, card-encoding version, evaluator/equity semantics version and artifact
schema. IDs follow the accepted rank-major convention; Rust enum discriminants or
in-memory layouts are not a file format. Record generating source SHA, relevant
source-content hashes, Rust/profile/target, oriented inputs, controls, date and
verification status in a recoverable provenance manifest.

Conservative invalidation rejects unknown schema/encoding/method/semantics/source
compatibility. A later reviewed compatibility policy may allow unchanged relevant
source hashes across documentation-only commits; it must not silently assume any
new evaluator is interchangeable. Approximate results require different identities
and explicit adoption, never an exact cache entry.

Store exact u64 W/L/T/N, not just rounded equity. Derive/check H2=2W+T, V2=2L+T,
W+L+T=N=C(48,5), H2+V2=2N, using checked arithmetic, and derive floats at the
boundary. Reversed player orientation maps (W,L,T) to (L,W,T), preserving N and
swapping doubled numerators. An internal canonical unordered player pair could
store one record plus an explicit orientation transform, subject to approved
tests for asymmetric fixtures. Sorting cards within a Combo does not itself sort
players. Suit relabeling compression needs a separate proof/versioned transform;
no such reduction is assumed here.

An entry may be admitted only after complete supervised success and applicable
mathematical verification. Retain whether independent oracle validation is pending;
cache presence does not certify correctness. Reject malformed/duplicate/truncated
or incompatible records, verify content hashes and bounded parse sizes, then
validate counters and identities. Checksums detect accidental corruption, not
authenticity or mathematical truth. A failed parse/miss must not silently launch
unauthorized computation. Cancellation/deadline, whole-request budget and memory
checks still apply to hits and loading. Do not publish partial/cancelled results.

### Explicit storage assumptions (payload estimates only)

Hypothetical compact record: four u8 Card IDs + four schema/flags bytes + three
u64 W/L/T = **32 bytes**, with N/model/source provenance in a shared manifest.
A more generous **128-byte record** is only a comparison allowance, not proof
that every provenance field fits per record. Both omit indexes, map overhead,
allocation/padding, checksums, manifests and filesystem overhead.

| Inventory | Records | 32-byte payload | 128-byte payload |
| --- | ---: | ---: | ---: |
| Illustrative small memory cap | 1,024 | 32,768 B (0.03125 MiB) | 131,072 B (0.125 MiB) |
| Ordered compatible pairs | 1,624,350 | 51,979,200 B (49.571 MiB) | 207,916,800 B (198.285 MiB) |
| Reversal-shared pairs | 812,175 | 25,989,600 B (24.786 MiB) | 103,958,400 B (99.142 MiB) |
| Dense 1,326² cells, including invalid pairs | 1,758,276 | 56,264,832 B (53.658 MiB) | 225,059,328 B (214.633 MiB) |

Dense invalid cells require explicit invalid markers, never zero equity. Storage
figures do not justify precomputation. At most a future separately approved memory
prototype might start with 1,024 entries and a **1 MiB total cache byte cap**,
including overhead, debited from the unchanged 512 MiB process trigger. Actual
overhead must be measured before adopting that cap; item count alone is inadequate.
A separate curated-disk prototype might cap 16 records at 1 KiB each plus a
16 KiB manifest (32 KiB total), without authorizing 16 calculations. Neither
prototype nor cap is an approved engineering action in Task 4A.

Benefit depends on request repetition, hit rate, reuse distance, orientation mix,
startup pattern, lookup/validation cost and artifact lifecycle. These are unknown.
An illustrative saved-call count times 3.568 s is not measured cache savings.
Measure or collect approved representative request identities first; do not add
a cache merely because integer payloads appear small.

## 5. Recommendation, ADR proposal and approval gates

Proposed next action: **Task 4B measure first without caching**, using the bounded
plan above only after owner approval. Defer cache prototypes until actual use
cases/request distributions and latency requirements justify one. No optimization
or engine architecture change is supported by the single historical timing.

If a later cache decision is justified, propose an ADR-0004 follow-up recording
measured uncached evidence, representative reuse distribution, chosen bounded
option/caps, exact key/orientation/schema, integer provenance, invalidation and
corruption/miss policy, resource accounting, tests and explicit execution approval.
Do not edit the accepted ADR now. No all-pairs matrix, symmetry compression,
sampling, new provider, range policy expansion or external service is adopted.

Required gates: owner approval of measurement implementation and exact inputs;
reviewed/tested supervisor extension and timing schema; fresh clean source SHA;
separate explicit ordered-attempt authorization and aggregate envelope; durable
evidence/review. Task 5's independent full-pair oracle plus separately authorized
swap/repeat/final PE3 gates remain outstanding. No Task 4B, Task 5 or PE4 begins
from this planning report, and no commit/push/merge/deploy occurs.

## 6. Verification and independent review

| Check | Actual result |
| --- | --- |
| Documentation links | All 7 relative links resolve |
| Arithmetic | Independent C(48,5), all five workload rows and all-pairs count checked; rates/storage recomputed |
| `cargo test --locked` | PASS: 121 passed, 0 failed, 5 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-report whitespace check | PASS |
| `git status --short` | Only this new untracked report; no staged/modified tracked files |

Gate used ordinary tests only: all four ignored supervisor/child entries and the
ignored evaluator timing test remained unselected. Census 5.76 s and differential
group 2.30 s are ordinary regression durations, not new benchmark observations.
Full gate log: `C:\Users\Lenovo\AppData\Local\Temp\pe3-task4a-cargo-gate.log`.
Git global-ignore access and LF/CRLF warnings were nonfatal. No Git configuration
or authorization variable was changed.

Separate read-only reviewer `performance_strategy_review` reported **Critical 0,
Important 0, Minor 0**. The reviewer checked historical measurement attribution,
workload/rate/time/storage arithmetic, method and proposed limits, fixed supervisor
inputs/golden, cache identity/orientation/provenance, safety boundaries and ADR
consistency. No findings remain open or deferred. The reviewer ran no tests or
performance workloads and did not attest the final author-executed documentation
and Cargo checks above.

The reviewer declined to treat the proposed envelope as a proven worst-case
guarantee or approval, or one run as general throughput/cache-benefit evidence;
those limitations stand explicitly. Independent full-pair oracle verification is
still a separate gate, not supplied by this arithmetic/source review.

Arithmetic is derived from the historical observation, not a new performance
run. Final HEAD remains `49fe1d1c6d7f07d165c6daecd306c6135921ae8d` on the
requested branch. Final working-tree state is only:

```text
?? docs/reviews/pe3-task4a-performance-strategy.md
```

Source and historical evidence remain untouched; no staged changes exist.
Recommendation: accept Task 4A planning scope for owner review. Owner approval
of this planning report would not itself authorize the proposed measurement
implementation, listed runs or cache prototypes. No next phase was started.
