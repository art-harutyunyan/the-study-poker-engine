# PE6.4-P2.1 — Production canonical matchup mapping design

Date: 2026-12-10. **OWNER-APPROVED DESIGN — implementation authorized.**
The owner explicitly replied “Approve design and implement P2.1.” The design
gate is satisfied. Preparation statements below remain chronological evidence;
actual implementation and verification are recorded at the end.

## Authority and verified baseline

The owner's P2.1 request explicitly accepts P1 following external review
0 Critical / 0 Important / 0 Minor and CI #73, run48527017720. It approves scoped
ADR-0008 architecture: combined global suits/orientation,47008 representatives,
complete integer W/L/T evidence, preferred future W,T payload, explicit orientation,
immutable genuine source identity, stack-independent reuse,2652 strategic information
sets and initial retention of the accepted evaluator. Only P2.1 implementation is
authorized. Payoff records, schemas, providers, genuine generation and solver work
remain separately gated; P2.2 has not started.

Verified clean branch `feature/pe6-independent-verification`, HEAD
`537ee1245e6dc2b7e9b220c1bacd5e02c9c56c3c`. PR #9 open/unmerged, same head,
base main9396f6c24b6d585e67ab9621df281e592a85d0a5. GitHub API confirms CI #73
completed/success, including mathematical regressions, fmt, Clippy and check on
both existing platform jobs. This is remote baseline evidence, not new execution.
Accepted ordinary baseline280 passed /0 failed /3 intentionally ignored.

Separate `merge-base --is-ancestor` checks exited0 for accepted PE3, PE4, PE5,
PE6.1, PE6.2, PE6.3 and P1 checkpoints. No branch reset, worktree creation or main
change is needed: the owner explicitly requires continuing this existing branch.

Applicable AGENTS, approved product direction/architecture/PE6 roadmap, accepted
ADRs0005–0007, scoped ADR0008 and P1 including Appendix A were inspected, along
with actual Card, Combo, PrivateDeal, equity/evaluator boundaries and card/combo/
chance tests. No encoding or mathematical contradiction was found.

## Intent, approach and boundaries

Add a focused `matchup_symmetry` module for immutable structural identities and
bounded catalog construction. It serves future exact payoff generation without
generating payoffs or changing strategies now.

The owner already selected global24 suit maps ×2 orientations and orbit fill.
Alternatives considered within that decision:

- **Recommended:** fixed48-member scratch storage plus temporary rectangular
  coverage and deterministic representative vector. Matches accepted ordering,
  avoids48 transformations for every original deal and needs no hash ordering.
- Recanonicalize every compatible deal independently: approximately78 million
  applications/pass, exceeding this task's8-million allowance.
- Persistent ordered lookup/cache or generic group framework: unnecessary scope
  and explicitly excluded. A temporary coverage array is sufficient.

Implementation choices below are Codex recommendations for approval. No second
card/deck model, dependencies, serialization, payoff record, provider, cache,
new solver traversal or evaluator change. All2652 information identities and
original deal/chance semantics remain untouched.

## Proposed cohesive API

Final names may be settled without changing these contracts:

- `SuitPermutation`: private validated four-index map; `all()` exposes exactly24
  immutable maps in deterministic lex order, `inverse()` returns another valid
  member. No external arbitrary-map constructor. Read-only suit-index inspection
  supports independent tests. Card/Combo/PrivateDeal transforms use accepted
  constructors, preserve ranks, and apply one common map to all cards.
- `CanonicalMatchup`: private canonical first/second Combo; read-only tuple,
  compatible canonical PrivateDeal and numeric key. No public unchecked or
  arbitrary-key constructor. No dense catalog ordinal API is needed.
- `MatchupOrientation::{Preserved, Exchanged}`: structural reconstruction only.
- `CanonicalMapping`: retains original validated PrivateDeal, canonical identity,
  requested-to-canonical orientation, self-reversing flag and orbit size.
- `MatchupOrbit`: immutable sorted/deduplicated fixed-size storage of at most48
  valid ordered PrivateDeals; canonical mapping and suit-only orbit size available
  from the same transformation work. No small-orbit heap allocation required.
- `StructuralBudget` with validated limits, consumed-work/read-only diagnostics,
  cooperative timing and explicitly scoped working-data checks.
- `CanonicalCatalog::build(&mut budget)`: complete-only ordered representative
  collection with computed histograms/coverage/usage. A failed build returns a
  typed error; it never returns a partial catalog.

Canonicalization/orbit construction take a shared mutable StructuralBudget.
Standalone exposed suit transforms also charge that budget (one application per
transformed Card, Combo or whole deal). Internal constituent-card operations do
not charge again when included in a charged whole-deal transformation. Inverse
construction and inspection do not transform a deal. This conservative definition
counts all newly exercised structural transformation entry points without hiding
work in convenience helpers.

Overlapping hands are rejected by existing `PrivateDeal::new`; production entry
points prefer validated PrivateDeal. Any convenience two-Combo boundary must
forward that validation and retain a typed overlap cause. No separate unchecked
ordered-deal type.

## Canonical algorithm and orientation

For each global suit map transform both hands together, normalize each using
Combo::new, and consider original and exchanged order. Compare the actual tuple
`[a,b,c,d]`, a<b,c<d. Keep all orientation flags reaching the minimum before
deduplicating ordered deals. Preserved-only → Preserved; exchanged-only → Exchanged;
both → self-reversing=true and deterministically Preserved. Original order remains
available in the mapping association. No W/L/T conversion is implemented.

Private numeric key uses accepted lex indices:
`i=a*(103-a)/2+b-a-1`, then `key=i_first*1326+i_second`.
Bounds follow validated IDs; use usize/u32 sized arithmetic with documented bounds.
Key order equals tuple order. It is not a persistence/wire format. A canonical
identity is published only from checked orbit minimization, not arbitrary integers.

Deduplicate combined images and suit-only images from the same24 maps. Verify
compatible members, canonical membership, original/reversed membership, orbit size
divides48 and combined size equals suit size for self reversal or twice it otherwise.
These consistency failures are typed internal-invariant errors, not unchecked
catalog publication. Small module-private helpers may be tested with deliberately
inconsistent synthetic associations without exposing invalid public constructors.

## Complete catalog algorithm

Use actual `all_combos()` order, optionally precollecting1326 validated Combos and
masks. One nested rectangular scan checks compatibility. For each compatible pair,
consume one traversal visit; if covered, skip it. For the first uncovered pair,
enumerate its48 charged transforms, confirm the minimum is the discovered pair,
verify sorted unique representative order, and mark each distinct compatible orbit
member. A previously covered member signals inconsistent orbit overlap.

Compute combined, suit-only and self-reversing histograms from actual orbit sizes
and orientation ambiguity. A non-self-reversing combined orbit represents two
suit-only classes; a self-reversing orbit represents one. Track address checks,
compatible traversal visits and orbit coverage writes separately. Coverage writes
are not a second full traversal pass. No final D-deal rescan is necessary:
visited count, covered count, disjoint marks and weighted histograms prove coverage.

Before returning, require D=1624350 scanned/covered compatible deals,47008 unique
representatives, histograms matching the accepted independent expectations and
consistent self-reversal relationships. Expected constants validate actual results;
they do not replace enumeration. Timing/control is rechecked before publication.

## Structural capacity, errors and memory

Caller limits cannot exceed2D compatible traversal visits,8000000 applications,
120 seconds cooperative elapsed allowance and256MiB explicitly scoped live data.
Smaller limits, including zero work limits, support failure tests. A shared budget
retains consumed visits/applications and elapsed/peak-scoped-byte diagnostics on
failure. Check before an additional unit of work and before publication; a failed
attempt never resets the budget or retries. A later explicit call using the same
budget consumes its remaining capacity; no unrelated API rebuilds a catalog.

Catalog execution checks deadline regularly during address scans, orbit generation
and final validation. Timing is cooperative, not process supervision. Typed errors
cover invalid limits, visit/application/time/memory exhaustion, allocation failure
and internal invariant failure. No panic-driven external input validation.

Preflight memory using checked size arithmetic; reserve fallibly and account actual
capacities. Record representative payload, coverage bytes, Combo/mask inventory,
fixed permutation/orbit arrays, histogram buffers and known container bookkeeping.
Ensure nested orbit scratch is included in catalog live-data scope. Catalog storage
may reserve a fixed47008 capacity and reject unexpected excess; no hidden growth.
The temporary coverage uses at most1326² byte slots (1758276 bytes) unless a simpler
explicit bitset is chosen. No persistent ordered-to-payoff lookup survives the build.
Results report peak scoped working data and retained catalog payload separately;
neither is OS resident memory or a whole-process cap. Structural arithmetic is
integer-only; no payoff precision assertion is introduced.

## TDD and independently specified tests

After design approval, invoke writing-plans, then required TDD implementation:

1. RED/GREEN permutation validity/uniqueness/inverse and all52 cards, accepted
   Combo normalization and index ordering, overlap rejection.
2. RED/GREEN six P1 fixtures, all24 Candidate-B global images, reversal/idempotence,
   original-role association and explicit self-reversal convention. Separately
   compare As Ks/Qs Js with As Ks/Qh Jh: same AKs/QJs labels, different cross-hand
   suit equality, therefore distinct identities.
3. RED/GREEN fixed orbit deduplication/membership, invariants and typed early/partial
   visit/application/time/memory failures. Use tiny prefixes, not full catalogs.
4. RED/GREEN exactly one full-catalog test in integration target `matchup_symmetry`;
   expectations come from P1 Burnside fixed counts and independent histogram
   formulas. Inspect all representatives without hidden catalog reconstruction.
5. Ordinary suite including new target; fmt/Clippy/check; independent implementation
   review of all36 task§42 criteria. Reviewer receives actual evidence and must
   not duplicate full workloads automatically.

Independent fixtures: B tuple[40,41,46,51], key1672075, orbit24, Exchanged;
global equivalent Ac Kd/Qh Qs same; reversed B Preserved/non-self-reversing;
pair-pair[44,45,50,51],1722473,12; suited-suited[36,40,45,49],1604442,24;
self reverse[44,49,45,48],1727759,12,Preserved/self=true.

Independent full expectations: combined6:13,8:2145,12:312,24:22269,48:22269;
suit-only4:4290,6:325,12:44538,24:44616; self6:13,12:156,24:78.
Burnside sums2250456 and5928 imply93769,47008 and247, independent of production.
Index tests enumerate1326 actual combos and compare against independently nested
ID order, including boundaries/collisions and tuple-key monotonicity. No new full
deal traversal hides in those small tests.

### Proposed workload allocation

All new structural tests in one invocation share a suite-level budget/ledger and
timing scope, protected against test-thread races. One target cannot silently
construct another catalog for each test. Pure inspection/assertions do not
transform deals; all exposed transformations use the shared accounting.

| Work | Complete passes | Applications ceiling |
|---|---:|---:|
| One full catalog | 1 | 47008*48=2256384 |
| All permutations, concrete orbit/image/inverse fixtures and early failures | 0 | 100000 |
| One ordinary invocation total | 1 | 2356384 |

The full-catalog GREEN run and final ordinary suite are the only planned complete
catalog executions during implementation (at most2 passes). No full representative
recanonicalization sweep is planned: task-level planning total<=4712768
applications (two catalogs and two100000 fixture allowances),
below8000000. Test-build elapsed is measured, not assumed; no release benchmark.
Use fresh per-invocation120-second shared scope and256MiB scoped-memory ceiling;
also report cumulative new execution consumption. RED runs should fail before full
enumeration; any partial RED/failure work is additionally charged to the task
ledger. If it would exceed the conservative task plan or authorization, stop with
actual usage and a specific additional-work request. No automatic retries or
extra complete runs for review. Existing ordinary regression workloads remain
separately authorized; no ignored tests or genuine CLI matchup.

Idempotence and suit invariance receive complete small-orbit fixture checks;
the full catalog also validates first-discovery minima, coverage and independent
counts without recanonicalizing every representative or every covered deal.
Every claimed test result must state actual usage. If implementation timing cannot
meet the cooperative budget, report the blocker without investigating environments.

## Planned changes and approval gate

After approval: add `src/matchup_symmetry.rs`, export it from `src/lib.rs`, add
`tests/matchup_symmetry.rs`; append only this target to existing local/CI selection.
Keep CI platforms/matrix/shell/toolchain/permissions unchanged. README/AGENTS/ADR
index and acceptance records receive minimal current-state updates. No Cargo or
accepted algorithm changes.

This design record is the requested concrete output before the §39 design gate.
Fresh-context builder check (`p21_design_builder_check`) read this design, task
and relevant source and reported **nothing important left**. It executed no
workload and changed no files. Explicit owner design approval remains pending.
No stage/commit/push/merge/deploy.
P2.1 implementation has not begun; P2.2 remains unauthorized.

## P2.1 implementation plan

> For agentic workers: use superpowers:executing-plans inline, task by task.

**Goal:** validated structural mappings and a bounded complete representative catalog.
**Architecture:** one module using accepted Card/Combo/PrivateDeal, fixed orbit
buffers, temporary coverage and complete-only catalog publication.
**Tech stack:** existing Rust1.100.1/edition2024; standard library only.
**Spec:** this approved design and the owner's P2.1 request.

### Global constraints and review focus

No changes to accepted algorithms, capacities, deck/chance/strategy semantics,
dependencies or environment. Only the structural test target is added to CI.
No genuine calculation, payoff records, provider/schema or P2.2. No staging/commit.
Review especially: exhausted budgets after partial work; aliasing of orientation
at a self-reversing minimum; coverage collisions; nested live-memory accounting;
and test-run duplication exceeding aggregate authorization.

### A — Suit maps and bounded scalar transforms

- [x] Add failing permutation/inverse/all-card and typed-budget tests in
  `tests/matchup_symmetry.rs`; observe missing behavior.
- [x] Implement private-map SuitPermutation and shared StructuralBudget/error
  diagnostics in `src/matchup_symmetry.rs`; export module in `src/lib.rs`.
- [x] GREEN focused permutation tests, with recorded charged applications.

### B — Canonical identity and orbit

- [x] Add failing concrete fixtures, full Candidate-B images, reversed/self
  orientation, idempotence, membership/dedup, same169-label distinct-suit tests.
- [x] Implement CanonicalMatchup/CanonicalMapping/MatchupOrbit and orientation;
  use fixed arrays and checked accepted constructors,48 charges/orbit.
- [x] GREEN focused tests; add tiny application/time/memory failure assertions
  retaining usage, plus private invariant-helper unit regression where needed.

### C — Complete-only catalog

- [x] Add failing full-catalog test with independent Burnside/histogram expectations
  and partial visit/application failures; RED must stop before full traversal.
- [x] Implement deterministic orbit fill, computed coverage/histograms, typed
  failures, fallible allocation and scoped live-memory accounting.
- [x] One complete GREEN run; record actual counts/time/bytes and usage. No
  reconstructed catalog in any other test. Inspect all records without transforms.

### D — Final verification and review

- [x] Append `--test matchup_symmetry` to established README/AGENTS/CI selection.
- [x] Run the exact ordinary selection once (second complete catalog), fmt,
  Clippy, all-target check and diff/status. Preserve280 previous passing tests.
- [x] Fresh independent source/mathematical review of36 task criteria, no repeated
  full workloads; resolve substantive findings with remaining authorized budget.
- [x] Record exact APIs, RED/GREEN, cumulative work, caveats, changed files and
  final recommendation; stop for external review and owner acceptance.

Plan self-review: all requested structural/failure cases assigned; no subsequent
work included. Implementation is inline under the owner's explicit instruction.

## Executed P2.1 implementation and evidence

**Current disposition: PE6.4-P2.1 — READY FOR INDEPENDENT REVIEW.**
Implementation and internal review are complete; external ChatGPT review and
explicit owner acceptance remain required. P2.2 is unstarted and unauthorized.
Earlier preparation/design-future wording is historical, superseded by this record.

### Actual source and APIs

`src/matchup_symmetry.rs` implements the approved focused module, exported in
`src/lib.rs`. It reuses accepted Card, Combo and PrivateDeal constructors. There
is no second deck model, generic symmetry framework or new dependency.

| API | Actual semantics |
|---|---|
| `SuitPermutation::all`, `suit_indices`, `inverse` | Complete immutable24-map group, rank-major cdhs encoding; no arbitrary public constructor |
| `transform_card`, `transform_combo`, `transform_deal` | Apply one global map, normalize through accepted constructors, charge one application per exposed transformation; internal constituents are not double-charged |
| `CanonicalMapping::new(deal,&mut budget)` | Returns original SB/BB association, sealed canonical tuple/key, orientation, self-reversal and orbit size;48 charged applications |
| `CanonicalMatchup::{tuple,key,deal}` | Validated canonical identity, no arbitrary numeric constructor or dense ordinal/wire schema |
| `MatchupOrbit::{new,members,suit_only_size,mapping}` | Fixed48-deal storage, sorted/deduplicated valid orbit; same24 maps derive suit-only size and both orientation flags |
| `StructuralBudget::{new,usage,elapsed}` | Checked finite caller limits, cumulative consumed diagnostics and cooperative deadline; no retry/reset |
| `CanonicalCatalog::{build,representatives,statistics}` | Ascending orbit-fill enumeration, temporary coverage, computed histograms and complete-only publication |

Minimum uses normalized `[a,b,c,d]` and the accepted exact Combo lex index.
The original SB/BB deal remains available. Exchanged means future W/L would reverse,
but no outcome arithmetic is implemented. Both orientations at the minimum imply
self reversal; Preserved wins the deterministic ambiguity. This proves neither
T nor a complete outcome census. All2652 strategic information sets, chance
weights, existing equity/evaluator/solver/verification algorithms and capacities
are unchanged. There is no payoff record/provider/cache/storage schema.

### Concrete fixtures and invariants

| Requested SB / BB | Canonical tuple | Key | Combined size | Orientation / self reversal |
|---|---|---:|---:|---|
| As Kh / Qc Qd | [40,41,46,51] | 1672075 | 24 | Exchanged / false |
| Ac Kd / Qh Qs | [40,41,46,51] | 1672075 | 24 | Exchanged / false |
| Qc Qd / As Kh | [40,41,46,51] | 1672075 | 24 | Preserved / false |
| As Ah / Kc Kd | [44,45,50,51] | 1722473 | 12 | Exchanged / false |
| As Ks / Qh Jh | [36,40,45,49] | 1604442 | 24 | Exchanged / false |
| As Kh / Ah Ks | [44,49,45,48] | 1727759 | 12 | Preserved / true |

Every Candidate-B suit image agrees, every member of its complete orbit has the
same identity, repeated canonicalization is idempotent and reversed self-reversal
retains the ambiguity convention. Orbit membership includes requested/reversed
hands with no duplicates/overlap. As Ks/Qs Js and As Ks/Qh Jh have the same AKs/QJs
labels but distinct canonical identities: global bijections preserve cross-hand
suit equality; their combined orbit sizes are8 and24. No equity inequality is
inferred from distinct structural classes. Existing Combo normalization tests
remain ordinary coverage; all1326 indices independently match accepted enumeration
and boundary indices0/1325. Catalog tuple order and numeric key order agree for
all47008 representatives, without a second mapping sweep.

### RED/GREEN and cumulative consumption

Tests preceded each implementation stage. Recorded failures were missing actual
behavior, not merely anticipated assertions:

| Stage / execution | Actual result | Applications | Compatible traversal visits |
|---|---|---:|---:|
| A initial and expanded RED | Missing group (0 versus24), unimplemented limits | 0 | 0 |
| A GREEN | 3 passed | 2,569 | 0 |
| B canonical/orbit RED selections | Missing canonicalization and missing capacity behavior | 0 | 0 |
| B first complete focused target | 5 passed/1 failed: incorrect test-only suit size expectation | 3,240 | 0 |
| B corrected orbit fixture | 1 passed | 2,520 | 0 |
| C catalog/invariant RED selections | Missing catalog/coverage behavior, no complete traversal | 0 | 0 |
| C private GREEN | 2 passed, index and inconsistent coverage helpers | 0 | 0 |
| C tiny failure GREEN | 1 passed | 287 | 8 |
| First full structural GREEN | 8 passed | 2,262,383 | 1,624,358 |
| Final ordinary structural target | 8 passed | 2,262,383 | 1,624,358 |
| **All new execution total** | **Two complete catalog traversals plus tiny prefixes** | **4,533,382** | **3,248,724** |

The failed B expectation was independently corrected: c↔d fixes Qc Qd and leaves
As/Kh fixed, so the suit stabilizer has order2 and suit orbit size12. Reversal
is a distinct suit orbit, giving combined size24. Production behavior was correct.
An expected RED panic initially poisoned the test serialization mutex and obscured
another RED; the test guard now recovers that lock while retaining assertions and
usage. The complete-catalog RED was then observed separately before implementation.
No complete census was repeated to diagnose either test issue.

A production-layout Clippy error (`items_after_test_module`) was corrected by
moving the private test module to the end, with no mathematical behavior change.

Per full target invocation, catalog plus all fixtures/failure tests consumed
2262383 applications and D+8 visits, below the ordinary-invocation ceilings2D/8M.
Cumulative task applications4533382 are below the approved plan4712768. The
3248724 visits are exactly2D plus24 explicitly recorded partial failure-prefix
visits, not a third complete pass. The authorized maximum two complete traversals
has been consumed; no additional full run is implied by this evidence.

Standalone smaller-budget failure tests feed a serialized invocation-level ledger;
all normal transformations are charged and totals printed on budget drop. This
retains aggregate accounting across test order/concurrency without extra catalogs.
No hidden full catalog per fixture, release benchmark or automatic retry occurred.

### Actual production census results

Both complete test-build executions independently enumerated actual production
orbits and returned the following same structural totals:

- Address checks1758276 (1326²), compatible scanned1624350, distinct covered1624350.
- Canonical representatives47008; applications2256384=47008*48 per catalog.
- Suit-only classes93769; self-reversing classes247.

| Combined orbit size | Actual classes | Weighted ordered coverage |
|---:|---:|---:|
| 6 | 13 | 78 |
| 8 | 2145 | 17160 |
| 12 | 312 | 3744 |
| 24 | 22269 | 534456 |
| 48 | 22269 | 1068912 |
| Total | 47008 | 1624350 |

Suit-only histogram:4→4290,6→325,12→44538,24→44616 (93769 classes).
Self-reversing histogram:6→13,12→156,24→78 (247 classes).
Independent Burnside fixed counts by suit cycle type are
[1624350,98306,650,4290,0], exchanged[0,312,1300,0,26], with multiplicities
[1,6,3,8,6]. Weighted sums2250456 and5928 imply93769 and47008, then
2*47008-93769=247. Histograms are calculated from mappings; independent constants
only validate their results and are not returned in place of a census.

| Test-build observation | Catalog construction | Entire structural target |
|---|---:|---:|
| First GREEN | 3.5305774 s | 3.62 s; final ledger3.617631 s |
| Final ordinary suite | 5.7874449 s | 5.93 s; final ledger5.930642 s |

Catalog construction total across the two runs is9.3180223 s; full-target timing
sum is9.55 s at harness precision. Earlier small structural targets each reported
0.00–0.02 s at harness precision; compilation is excluded. No claim of exact
unrounded cumulative fixture time is made. Each shared target wall scope was below
120 seconds. These are debug/test-build structural observations, not release
benchmarks or genuine equity-generation throughput.

Both catalog executions reported identical explicitly scoped construction data:

| Component | Actual bytes |
|---|---:|
| Retained representative capacity/payload | 188032 |
| Temporary coverage capacity | 1758276 |
| Validated Combo/mask inventory | 21216 |
| Fixed orbit work/copy scratch allowance | 5120 |
| Known bookkeeping/static/scalar allowance | 3632 |
| **Scoped construction total** | **1976276** |

Allocations use fallible reservation. Checked requested bytes are preflighted;
actual allocator-reported capacities are rechecked before enumeration. An allocator
can reserve beyond a requested capacity, so this is scoped accounting and fail-closed
validation, not an allocator/process hard cap. Allocator headers, executable,
runtime/OS stacks, test-oracle containers and unrelated caller-owned returned
catalogs are outside the measurement. Each returned catalog retains188032 payload
bytes plus its known struct metadata; temporary coverage/inventory are dropped.
The budget accounts a call's nested working data, not ownership lifetimes of
previously returned results. No whole-process resident-memory claim is made.

### Failure and complete-publication checks

Typed errors cover invalid limit ceilings, visit/application/time/memory exhaustion,
fallible allocation and internal invariants. Existing PrivateDeal construction
rejects overlap; there are no arbitrary permutation or canonical-key constructors.
Tests verify a47-application incomplete orbit,7-visit incomplete catalog,47-application
incomplete catalog, zero-memory and expired-deadline rejection. After failure,
consumption remains; repeated explicit use of the same exhausted budget cannot
reset or expand it. No partial catalog/orbit is returned. Private tests reject
coverage collision/out-of-range associations without recounting. Complete result
publication rechecks deadline, coverage, representative order/count and histograms.
Timing is cooperative; allocation failure is an explicit path, not an artificially
forced OS failure in tests.

### Ordinary regression and compiler gates

Executed exactly the established selection with `--test matchup_symmetry` appended
and `-- --nocapture` solely for evidence capture. No ignored-test execution flag:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry -- --nocapture
```

Exit0 across24 targets: **290 passed /0 failed /3 intentionally ignored**.
All previous280 passing tests remain; new coverage is2 module unit tests plus8
structural integration tests. Existing evaluator census and other bounded ordinary
workloads ran under their separate accepted authorization. The new structural
module/tests performed zero community-board enumeration, evaluator calls, genuine
equity/range calculation, payoff generation or solver iterations. No ignored
workload, CLI genuine smoke or new solver/response workload was executed.

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`
and `cargo check --all-targets --locked` each exited0. Clippy's initial layout-only
failure is recorded above. No warning suppression was added. The same appended
structural target appears in README, AGENTS and CI; the workflow diff changes only
that test-selection line. Platforms, matrix, toolchain, checks, shell and permissions
are unchanged. CI #73 success is baseline evidence; no remote CI result exists for
these uncommitted P2.1 changes, and nothing has been pushed.

Raw ordinary transcript remains under ignored `target/pe6-4-p2-1-ordinary.txt`;
its original SHA256 is
`4D300C1CBAA2ADF8F7BF6A7F9A4B46DF351258E2BD4D114FC8F9AD5FED6EFA54`.
The tracked evidence here retains results/measurements independently of that
supplemental local transcript.

### Fresh independent review

Fresh-context `p21_implementation_review` inspected actual source/tests/diff and
independently derived mathematics: **0 Critical /0 Important /0 Minor** findings.
No reviewer workloads or edits. Coverage of all36 task§42 criteria:

- 1: baseline and scoped owner acceptance.
- 2–19: actual deck/Combo identities; complete suit group; global transformations;
  compatibility; tuple/key order, determinism/idempotence; suit/reverse equivalence;
  orientation/self-reversal; concrete/distinct-class fixtures; no169 conflation;
  orbit validity and deduplication.
- 20–25: complete catalog, disjoint ordered coverage, computed histograms and
  independent Burnside/rank-pattern expectations.
- 26–29: cumulative capacity consumption, typed bounded failures, no partial
  publication, and scoped memory/cooperative-time accuracy.
- 30–36: unchanged strategies/algorithms, no payoff records/providers/schemas,
  no dependencies/unauthorized new engine workload, regression and later-phase gates.

The first review preceded the reserved final suite and assessed then-pending
compiler/doc/selection gates separately. The same fresh reviewer then audited
final source/diff/documentation, ordinary transcript/hash, CI selection and
protected-file scope without further execution:0 Critical /0 Important /1 Minor.
The minor finding was a stale pending-design-approval sentence in the current P1
acceptance addendum; it now accurately records explicit approval. **No unresolved
findings.** Internal review is not external ChatGPT review or owner acceptance.

### Changed files and remaining limits

New: `src/matchup_symmetry.rs`, `tests/matchup_symmetry.rs`, this focused record.
Modified: `src/lib.rs`, `.github/workflows/ci.yml` (test selection only), README,
AGENTS, ADR-0008 approval addendum, ADR index and P1 acceptance addendum.
No Cargo manifest/lock/toolchain or existing card/combo/chance/equity/evaluator/
solver/verification source/test changes. ADR-0008 mathematical/architectural body
from `## Context` remains unchanged. Approved product documents/roadmap are untouched.

Canonical identity/key is not a storage schema; outcomes and source attestation
remain future. Source integrity, WLT generation, provider integration, repeated
lookup/training feasibility and genuine solver quality are not established here.
All2652 information sets remain unchanged. P2.2 is unauthorized. No staging,
commit, push, merge or deployment. Stop for independent external review and owner
acceptance of scoped P2.1.

### Final lightweight verification and Git status

`git diff --check` exited0; newly created files also contain no trailing whitespace.
README/AGENTS/CI have one identical ordinary selection. Changed-document local
Markdown links resolve. ADR-0008 original body from `## Context` is unchanged
after line-ending normalization. Protected accepted sources/config/product files
have empty diffs. CI diff is exactly one appended test target; library export is
the only change to an existing Rust source file.

Git reports its existing inaccessible user-global ignore and LF/CRLF warnings;
no settings, permissions or environment changes were made or investigated.
Final working tree, no staged files:

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M README.md
 M docs/decisions/ADR-0008-genuine-payoff-source.md
 M docs/decisions/README.md
 M docs/reviews/pe6-4-p1-payoff-feasibility.md
 M src/lib.rs
?? docs/reviews/pe6-4-p2-1-canonical-matchup-mapping.md
?? src/matchup_symmetry.rs
?? tests/matchup_symmetry.rs
```

## Explicit P2.1 owner acceptance — 2026-12-10

The P2.2 request accepts P2.1 at09955a679bf30f02c76f6148506a3188e664679b after
external ChatGPT review0 Critical /0 Important /0 Minor, CI #74 (48534593676)
on both existing platforms and ordinary baseline290/0/3. Historical pending-review
statements above describe the completed implementation's earlier state.
Only P2.2 exact outcome representation is newly authorized; its focused design
is approved under task§9 by the explicit implementation reply. P2.3, genuine source attestation/generation,
providers/schemas/caches and solver integration remain unauthorized. See
[the P2.2 design](pe6-4-p2-2-exact-outcome-representation.md).
