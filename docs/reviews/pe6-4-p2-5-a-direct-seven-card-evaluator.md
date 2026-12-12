# PE6.4-P2.5-A — Direct seven-card evaluator design

Date: 2026-12-11 (Asia/Yerevan). Decision owner: Arthur Harutyunyan.
**IMPLEMENTED under explicit design/correctness approval; ready for independent review.**
Design review and fresh implementation review:0 Critical /0 Important /0 Minor
remaining. Section15 records owner approval, the execution plan and actual results.
Pre-approval language in sections1–14 is retained as chronological design evidence;
it does not override that later approval. Performance/adoption remain separately gated.

## 1. Chronological owner acceptance and verified checkpoint

The P2.5-A request explicitly accepts [P2.5](pe6-4-p2-5-generation-feasibility.md)
after external review with no outstanding assessment findings and successful
CI #82. P2.5 is closed within its feasibility scope. The owner selects Option 3:
investigate and independently validate an isolated direct seven-card evaluator,
preserve the accepted reference, then separately assess bounded Rust generation.
Option 2 (existing evaluator plus workers) remains the fallback. Future complete
generation planning uses all **47,008 fresh** representatives; no pilot reuse.

This does not close original P2.4/R2 operational failures: **FAILED / INCOMPLETE**,
with **0 Critical /2 Important /1 Minor open**. Limited mathematical acceptance
and new evaluator work cannot resolve those operational findings.

Verified branch `feature/pe6-independent-verification`, initially clean including
untracked files, at **`ccf0904bb53f9882b9d618cfa46a0376a18c19ef`**.
The commit adds only the P2.5 assessment (625 lines); the comparison against
accepted R3 `a27900f76190443ec0c53bc331ea23e37d529ae0` names only that document.
R3 ancestry passed. All production/controller/fixture/historical paths were
unchanged in P2.5.
[PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
is open/unmerged with the expected head;
[CI #82](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48770298665)
is completed/success, verified through the GitHub connector. Accepted ordinary
306/0/3 remains historical; no local Rust execution occurred in this design turn.

Applicable AGENTS/README, approved [PRD](../PRD/poker-engine-prd.md),
[architecture](../architecture/technical-architecture.md),
[roadmap](../plans/implementation-roadmap.md), [math §3](../specifications/mathematical-specification.md#3-showdown-evaluator),
[ADR-0003](../decisions/ADR-0003-hand-evaluator.md), ADRs
[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md),
[0008](../decisions/ADR-0008-genuine-payoff-source.md),
[PE2 acceptance](pe2-final-acceptance.md), PE3 evidence referenced by P2.5,
[P2.1](pe6-4-p2-1-canonical-matchup-mapping.md),
[P2.2](pe6-4-p2-2-exact-outcome-representation.md),
[P2.3](pe6-4-p2-3-source-integrity.md) and
[R3](pe6-4-p2-4-r3-acceptance-assessment.md) govern this design.
Previously inspected unchanged mathematics/evidence remain applicable; no historical
approval is extended into new workloads. The current owner request supersedes
older pending/unauthorized status text only for preparation of this design.

## 2. Intent and actual accepted implementation

Remove the candidate's 21 five-card subset decomposition, with exact rank equality
taking precedence over speed. Current complete-board evaluation calls two
seven-card evaluations, hence 42 five-card evaluations. Default future generation
has 80,491,986,432 boards, 160,983,972,864 seven-card calls and
3,380,663,430,144 current five-card calls. These are call counts, not timing evidence;
neither 21x speedup nor any benchmark result is claimed.

Source inspection:

- [Card](../../src/cards.rs) privately holds valid ID0..51, with rank
  `id/4+2` and suit `id%4` (c,d,h,s). Checked constructors seal card validity.
  [Combo](../../src/combos.rs) preserves distinct sorted private cards.
- [evaluate_best](../../src/evaluator.rs) first rejects counts outside5..7, then
  rejects the first repeated Card in input order using a u64 mask. It enumerates
  every increasing five-index tuple (1/6/21) and returns the maximum HandRank.
- evaluate_five repeats duplicate validation, counts ranks in [u8;15], sorts
  five ranks and five (count,rank) groups descending, checks straight/wheel/flush,
  and constructs a private category/key. These accepted function bodies stay intact.
- The [secondary oracle](../../tests/support/reference_evaluator.rs) uses BTreeMap,
  rank-bit patterns and index-bitmask subsets with independent variable-length keys.
  [Existing differential tests](../../tests/evaluator_differential.rs) retain that
  separate oracle, goldens, ordering/error and suit/permutation checks.
- The mandatory [census](../../tests/evaluator_census.rs) enumerates all2,598,960
  five-card hands, with fixed independent category totals and endpoint/inclusive
  checks. It stays ordinary, non-ignored and unchanged.
- [Exact equity](../../src/equity.rs) validates compatibility, streams legal boards,
  ranks both players, uses checked integer W/L/T/N, checks control every board and
  before publication, and publishes only complete results. It stays unchanged.
- Cargo/lock contain the existing sha2 dependency only; no evaluator dependency
  is needed. Existing Rust1.100.1/edition2024/environment and CI commands stay intact.

## 3. Approaches and selected proposed boundary

The owner already chose a direct evaluator investigation rather than a lookup
table/external library or immediate parallel generation. Within that choice:

| Boundary | Advantage | Disadvantage / disposition |
|---|---|---|
| Child module compiled only under cfg(test) | Accesses private HandRank; ordinary --lib discovers correctness test; no production activation, public API, dead-code allowance or CI edit | Future benchmark/equity adapter must explicitly approve exposing/compiling it outside test configuration. **Recommended** |
| Always-compiled crate-private child | Easier later adapter | Unused candidate needs a real authorized caller or lint accommodation; exposes premature internal integration. Defer |
| New public evaluator API / external integration test | External callers could use candidate | Expands supported API and requires private-key exposure/test adapter. Unnecessary now |

Proposed files after explicit approval:

1. This design/evidence document (approval, plan, actual counters/results added later).
2. `src/evaluator.rs`: add only `#[cfg(test)] mod direct_seven;` at module scope.
   Preserve all existing function/type bodies verbatim.
3. `src/evaluator/direct_seven.rs`: isolated algorithm; checked
   `pub(super) fn evaluate_seven(cards: [Card; 7]) -> Result<HandRank, EvalError>`.
4. `src/evaluator/direct_seven/tests.rs`: one ordinary unit correctness-pass test,
   literal fixtures and bounded corpus helpers; no general fixture tooling.

No new integration target, public constructor, Cargo/CI/AGENTS change, benchmark,
cache, global lookup, unsafe code or production switch. The child may construct
private ancestor HandRank fields under Rust module privacy. Tests in its child
can compare every private field without adding an accessor or serializable rank.

The array boundary represents exactly seven Cards: invalid count is impossible
there. Duplicate inputs return the same `EvalError::DuplicateCard` identifying the
first repeated Card in input order. Existing evaluate_best slice count/errors and
its Display remain unchanged. In particular the existing InvalidCardCount message
mentions5/6/7 and is not repurposed to misleadingly describe a seven-only slice API.
No unchecked public/trusted entry is added. Classification follows complete
duplicate validation in the checked function; a private classification helper,
if useful, accepts only that locally validated state and is not exposed.

## 4. State, recognition and exact HandRank contract

Use fixed local state: counts[u8;15], rank mask u16 (bits0..12 for ranks2..14),
four u16 suit masks, four u8 suit counts, seen u64, and bounded scalar/selection
scratch. Count each card once after checking its bit. At most seven cards means
histogram counts<=4, suit counts<=7; valid Card IDs bound every index/shift.
Use explicit u16 mask operations and zero initialization. No heap, sorting,
subset traversal, recursion, global state or fallback inside candidate evaluation.

Straight selection: for high ranks14 down through6, test whether all bits of
`0b11111 << (high-6)` are present (subset, not equality: extra ranks are allowed).
Return the first high. Otherwise test wheel bits `0x100f` (A,2,3,4,5), returning5.
No other ace wrap exists. Use this independent candidate helper for overall and
per-suit masks, never the reference's classification code.

HandCategory increases H < P < 2P < 3K < S < F < FH < 4K < SF.
Return the first recognized category in the following descending table.
Every key below has **exactly five** u8 components; zeros are mandatory.

| Category | Recognition / strongest selection | Exact tiebreak | Completeness / precedence |
|---|---|---|---|
| SF StraightFlush | For any suit count>=5, find highest straight in that suit mask | [high,0,0,0,0] | Every suited run lies in its suit mask; never combine a global straight with an unrelated flush |
| 4K FourOfAKind | Highest rank q with count4; highest distinct rank k!=q present | [q,k,0,0,0] | At most one quad in7; highest remaining card maximizes sole kicker; outranks any full house |
| FH FullHouse | Highest trip t with count>=3; highest rank p!=t with count>=2 | [t,p,0,0,0] | Another trip can supply pair. Highest trip dominates all lower trip choices, then highest pair; quads handled first |
| F Flush | Suit count>=5; highest five ranks present in its mask | [r1,r2,r3,r4,r5] descending | At most one suit qualifies in7 (two need10); SF already excluded; off-suit cards never enter key |
| S Straight | Highest straight in overall presence mask | [high,0,0,0,0] | Presence suffices despite multiplicities; highest run wins; wheel only after higher runs fail |
| 3K ThreeOfAKind | Highest trip t; highest two distinct ranks k1>k2 !=t | [t,k1,k2,0,0] | FH excluded, so two-trip or trip-plus-pair cannot reach here; maximize remaining single-card ranks |
| 2P TwoPair | Highest two ranks p1>p2 with count>=2; highest remaining rank k not either | [p1,p2,k,0,0] | With three pairs, third pair can supply one kicker; its multiplicity does not duplicate kicker |
| P OnePair | Highest pair p; highest three distinct ranks k1>k2>k3 !=p | [p,k1,k2,k3,0] | Trips/two-pair excluded; remaining ranks are singletons; top three maximize lexicographic key |
| H HighCard | Five highest ranks in presence mask | [r1,r2,r3,r4,r5] descending | All repeated-rank and higher-category possibilities excluded |

Scan ranks descending2..14 with explicit exclusions for all selections; never
sort by suit or use suit strength. Preserve zero padding even if a discarded
sixth/seventh card has a high rank. The same category/key comparison as the old
maximum-of-subsets is authoritative, not a new ordinal strength score.

**Correctness argument.** Every five-card subset belongs to one of the nine
exhaustive standard categories. Histograms/suit masks are sufficient to recognize
whether a seven-card set contains a realization of each category. Each table rule
constructs an actual available five-card realization, and chooses its lexicographic
maximum within that category. Testing categories descending therefore returns the
maximum over the same set of five-card subsets, without enumerating them. The
seven-card bound rules out two flush suits/two quads; full house and three-pair
selection explicitly handle the otherwise ambiguous multiplicities. Finite
fixtures/differential tests challenge this reasoning; they are not exhaustive proof
over C(52,7).

## 5. Reference independence and expectations

The candidate must not call evaluate_five/evaluate_best, share group-sorting or
tiebreak-selection helpers, enumerate subsets, or silently fall back. Share only
accepted Card/HandCategory/HandRank semantics. The primary differential reference
remains the unchanged subset algorithm. The existing secondary oracle's rank-mask
straight idea resembles one candidate technique; no source/helper is shared, and
it is not claimed as fully disjoint evidence for that technique. Its unchanged
ordinary tests, hand-reasoned literals and the different primary algorithm together
reduce common-mode errors. None is assumed infallible.

Goldens below are **manual poker expectations**, fixed before implementation.
Construct expected HandRank inside private tests from the literal category and
full key, not from either evaluator. Evaluate each input once per applicable
boundary, store results, assert exact expected equality, and use stored ranks for
ordering/tie assertions. Differential expectations in sections7–9 are explicitly
reference-derived instead. No scalar tolerance, expected-value rewriting or
candidate-derived goldens.

## 6. Exact 256 golden/boundary cases

Card spelling is normative input order. Category abbreviations are defined in
section4. For five/six-card bases, apply suit rotation `s -> (s+shift)%4` for
shift0,1,2,3; each16-base table yields64 valid cases. For the32 seven-card bases,
use shift0,1 only:64 valid cases. Each transformation is global, preserves literal
expected key, and preserves input order. Ordering is Y0..Y31 (each shifts0,1),
then F0..F15 (shifts0..3), then X0..X15 (shifts0..3). This makes Y0/shift0 the first
RED sentinel. Do not run extra baseline evaluations for suit rotation.

### Five-card bases — existing public reference only

| ID | Exact cards in input order | Category | Exact five-component key |
|---|---|---|---|
| F0 | As Ks Qs Js Ts | SF | [14,0,0,0,0] |
| F1 | As 2s 3s 4s 5s | SF | [5,0,0,0,0] |
| F2 | 9h Th Jh Qh Kh | SF | [13,0,0,0,0] |
| F3 | Ac Ad Ah As Kd | 4K | [14,13,0,0,0] |
| F4 | 2c 2d 2h 2s Ac | 4K | [2,14,0,0,0] |
| F5 | Ac Ad Ah Kc Kd | FH | [14,13,0,0,0] |
| F6 | 2c 2d 2h Ac Ad | FH | [2,14,0,0,0] |
| F7 | Ah Jh 9h 5h 2h | F | [14,11,9,5,2] |
| F8 | As 2c 3d 4h 5s | S | [5,0,0,0,0] |
| F9 | Ts Jc Qd Kh As | S | [14,0,0,0,0] |
| F10 | Qc Qd Qh As Kd | 3K | [12,14,13,0,0] |
| F11 | Ac Ad Kc Kd 2s | 2P | [14,13,2,0,0] |
| F12 | 2c 2d 3c 3d As | 2P | [3,2,14,0,0] |
| F13 | Ac Ad Kc Qd 2s | P | [14,13,12,2,0] |
| F14 | 2c 2d As Kh Qc | P | [2,14,13,12,0] |
| F15 | Ac Kd 9h 6s 2c | H | [14,13,9,6,2] |

### Six-card bases — existing public reference only

| ID | Exact cards in input order | Category | Exact five-component key |
|---|---|---|---|
| X0 | As Ks Qs Js Ts 2c | SF | [14,0,0,0,0] |
| X1 | As 2s 3s 4s 5s 6s | SF | [6,0,0,0,0] |
| X2 | Ac Ad Ah As Qc Kd | 4K | [14,13,0,0,0] |
| X3 | Kc Kd Kh Ks 2c Ac | 4K | [13,14,0,0,0] |
| X4 | Ac Ad Ah Kc Kd Kh | FH | [14,13,0,0,0] |
| X5 | Qc Qd Qh 2c 2d As | FH | [12,2,0,0,0] |
| X6 | Ah Kh Jh 9h 5h 2h | F | [14,13,11,9,5] |
| X7 | 9c Tc Jc Qc Kc Ac | SF | [14,0,0,0,0] |
| X8 | As 2c 3d 4h 5s 6c | S | [6,0,0,0,0] |
| X9 | 9c Td Jh Qs Kc Ad | S | [14,0,0,0,0] |
| X10 | Qc Qd Qh As Kd 2c | 3K | [12,14,13,0,0] |
| X11 | Ac Ad Kc Kd Qc Qd | 2P | [14,13,12,0,0] |
| X12 | Ac Ad Kc Kd Qs 2c | 2P | [14,13,12,0,0] |
| X13 | 2c 2d As Kh Qc 9s | P | [2,14,13,12,0] |
| X14 | Ac Kd Qh 9s 6c 2d | H | [14,13,12,9,6] |
| X15 | Ah 2h 3h 4h 9h 5c | F | [14,9,4,3,2] |

### Seven-card bases — both checked candidate and accepted reference

| ID | Exact cards in input order | Category | Exact five-component key |
|---|---|---|---|
| Y0 | As Ks Qs Js Ts 2c 3d | SF | [14,0,0,0,0] |
| Y1 | As 2s 3s 4s 5s 6s 7s | SF | [7,0,0,0,0] |
| Y2 | Ac Ad Ah As 2c Qc Kd | 4K | [14,13,0,0,0] |
| Y3 | 2c 2d 2h 2s Ac Ad Kh | 4K | [2,14,0,0,0] |
| Y4 | Ac Ad Ah Kc Kd Kh 2s | FH | [14,13,0,0,0] |
| Y5 | Qc Qd Qh Ac Ad Kc Kd | FH | [12,14,0,0,0] |
| Y6 | Ah Kh Jh 9h 5h 3h 2h | F | [14,13,11,9,5] |
| Y7 | Ah 2h 3h 4h 9h 5c Kd | F | [14,9,4,3,2] |
| Y8 | 2c 3d 4h 5s 6c 7d 8h | S | [8,0,0,0,0] |
| Y9 | As 2c 3d 4h 5s Kd Qc | S | [5,0,0,0,0] |
| Y10 | Qc Qd Qh As Kd 9c 2s | 3K | [12,14,13,0,0] |
| Y11 | Ac Ad Kc Kd Qc Qd 2s | 2P | [14,13,12,0,0] |
| Y12 | 2c 2d 3c 3d Ac Kh 9s | 2P | [3,2,14,0,0] |
| Y13 | Ac Ad Kc Qd 9h 4s 2c | P | [14,13,12,9,0] |
| Y14 | Ac Kd Qh 9s 6c 3d 2h | H | [14,13,12,9,6] |
| Y15 | 9h Th Jh Qh Kh Ac 2d | SF | [13,0,0,0,0] |
| Y16 | Kc Qd Jh 9s 6c 4d 2h | H | [13,12,11,9,6] |
| Y17 | Ac Qd Jh 9s 6c 4d 2h | H | [14,12,11,9,6] |
| Y18 | Ac Kd Jh 9s 6c 4d 2h | H | [14,13,11,9,6] |
| Y19 | Ac Kd Qh 8s 6c 4d 2h | H | [14,13,12,8,6] |
| Y20 | Ac Kd Qh 9s 5c 4d 2h | H | [14,13,12,9,5] |
| Y21 | Kh Qh Jh 9h 5h 3c 2d | F | [13,12,11,9,5] |
| Y22 | Ah Qh Jh 9h 5h 3c 2d | F | [14,12,11,9,5] |
| Y23 | Ah Kh Th 9h 5h 3c 2d | F | [14,13,10,9,5] |
| Y24 | Ah Kh Jh 8h 5h 3c 2d | F | [14,13,11,8,5] |
| Y25 | Ah Kh Jh 9h 4h 3c 2d | F | [14,13,11,9,4] |
| Y26 | Ac Ad Qc Jd 9h 4s 2c | P | [14,12,11,9,0] |
| Y27 | Ac Ad Kc Jd 9h 4s 2c | P | [14,13,11,9,0] |
| Y28 | Ac Ad Kc Qd 8h 4s 2c | P | [14,13,12,8,0] |
| Y29 | Qc Qd Qh As Jd 9c 2s | 3K | [12,14,11,0,0] |
| Y30 | Ac Ad Qc Qd Kc Jd 2s | 2P | [14,12,13,0,0] |
| Y31 | Ac Ad Kc Kd Jc Td 2s | 2P | [14,13,11,0,0] |

Y4/Y5 cover two trips versus a trip plus competing pairs; Y11 covers three pairs
with the third supplying kicker; Y7 has a flush and a separate wheel without a
straight flush. Y8 chooses among overlapping runs, Y9 selects wheel despite high
discards, Y14 rejects K-Q-A-2-3 wraparound. Y0/Y15 have a strongest first-five
community board unaffected by either remaining card; they exercise board-only
rank semantics without executing board/equity enumeration. Y6/Y21–25 and Y14/
Y16–20 exercise each high-card/flush key position; Y13/Y26–28 and Y10/Y29 expose
late pair/trip kickers. Global suit variants give exact ties. Physical ID0/51
are present. Remaining rare selection cases are also tested by section9.

**32 invalid-count cases:** evaluate_best only. Counts are0,1,2,3,4 then8..34
(inclusive), exactly32. For each count n use Card IDs0..n-1 in that order.
Expected `InvalidCardCount(n)`; no candidate call, no five-card evaluation.

**32 duplicate-input cases:** both checked candidate and evaluate_best, once each.
First21 inputs: base Card IDs[0,1,2,3,4,5,6], for every lexicographic pair
0<=i<j<7 replace element j by base[i]. Next11: base
[As,2c,3d,4h,5s,Kd,Qc], first11 such lexicographic position pairs, same replacement.
Expected first repeated Card is base[i] at j, with no other duplicates.
This covers early/late and adjacent/separated repeats; no count-rejection claim
is made for the array API. Existing ordinary regressions retain count-before-
duplicate precedence and additional invalid lengths.

Accounting per complete pass:

- Valid192: reference64 calls at each width5/6/7, candidate64 at width7.
- Invalid64: reference64 early-error calls, candidate32 duplicate-error calls.
- Golden/boundary total: **reference256 calls, candidate96 calls**.
- Reference five-card calls:64*(1+6+21)=**1,792**; invalid inputs evaluate no subsets.
- Ordering/tie assertions reuse stored results and make **zero extra evaluations**.

## 7. Deterministic 65,536-hand corpus — definition, not generated now

Use accepted rank-major IDs. M=C(52,7)=133,784,560. For indices i=0..65535:
`x_i = (17 + 104729*i) mod M`, calculated in u64 without wrap.
Scalar Euclid gives gcd(104729,M)=1. Thus distinct indices below M have distinct
ranks; no rejection sampling, system randomness, hash-order dependency or seed
search. This is a reproducible structured sample, **not a uniform sampling claim**.

Unrank x in the combinatorial number system (colex order): find
0<=c1<...<c7<=51 with `x=sum(C(cj,j), j=1..7)`.
Starting j=7, remainder=x, upper=51, choose the largest c<=upper with
C(c,j)<=remainder; subtract it and, only if j>1, set upper=c-1 before the next
selection. At j=1 stop without decrementing c1, which may validly be0.
Use C(n,0)=1, C(n,k)=0 for n<k. At each step search only the bounded interval
[j-1,upper], never an open rejection loop. Retain cards in ascending ID order.

Build a fixed53-by8 u64 Pascal table (424 cells), checked additions; no seven-card
hands/evaluations are used to construct it. A deliberately loose construction cap
is7*52=364 coefficient inspections per hand, **23,855,104** for65,536 hands.
Rank back each hand with the same combinadic definition and assert x equality.
Independently check sorted IDs, range and seven distinct bits. Copy exactly65,536
canonical ID tuples into a bounded Vec<[u8;7]>, sort the copy once outside candidate
evaluation, and check all65,535 adjacent pairs differ. Account for the vector's
actual capacity times size_of<[u8;7]> (logical payload458,752 bytes). The retained
input corpus stays in index order; sorting the copy never defines corpus order.
This finite standard-library sort adds no evaluator calls; it falls inside the
construction phase/time/data bounds. Both the algebraic injectivity argument and runtime
identity checks are required. No digest is required to establish identity:
retain this versioned specification and actual endpoint/size/validation results.

For each hand evaluate reference once and candidate once; exact full HandRank
equality is mandatory. Retain the first1,024 inputs **and both actual ranks**
for metamorphic checks, not merely a regenerated expected rank.
Counts: **65,536 reference +65,536 candidate calls**, reference five-card calls
**1,376,256**. Construction/identity checks are separate non-evaluator work.
No category-distribution guarantee; rare cases rely on section6 and section9.

## 8. Metamorphic verification — no hidden baseline calls

Use indices0..1023 and stored original reference/candidate ranks from section7.
Original pair equality must already have passed. Do not recompute originals.

- Global suit maps: all24 permutations of [0,1,2,3] in lexicographic order, including
  identity. Apply one common map to every Card ID's suit.1,024*24=24,576 cases.
- Input permutations: exactly [6,5,4,3,2,1,0], [1,2,3,4,5,6,0],
  [1,0,2,3,4,5,6] and [0,2,4,6,1,3,5].1,024*4=4,096 cases.

For each of28,672 transformed inputs, validate physical identities/distinctness,
evaluate reference and candidate once, compare them and each stored original
rank. Input permutations must preserve the original Card multiset; suit maps
must match the exact prescribed transformed IDs. Identity maps still consume
their listed calls. Fail on any mismatch; no fallback.
Counts: **28,672 reference +28,672 candidate calls**, reference five-card calls
**602,112**. No original-rank calls or additional evaluator deduplication pass.
These are metamorphic cases, not28,672 necessarily distinct unordered hands.

## 9. Bounded exhaustive subspace — exact frozen cards

Fixed two Cards: **As Ah**.
Disjoint14-card pool, in this fixed order:
**Ac Ad Kc Kd Kh Qc Qd Qh Jc Tc 5c 4c 3c 2c**.
Enumerate all increasing five-index tuples from this pool: C(14,5)=**2,002**.
For each, concatenate fixed cards then selected pool cards, validate seven unique
IDs, evaluate reference and candidate once, assert exact full HandRank equality.
Check increasing tuple order, first(0,1,2,3,4), last(9,10,11,12,13), total2,002.
No additional hand/rank evaluations for endpoint checks.

This targets ace quads/trips, two possible trip ranks, competing pairs/three pairs,
club flush/straight flush and wheel selection around a fixed ace pair. Because
every input already contains an ace pair, it cannot demonstrate unrestricted
high-card hands or every rank/suit distribution. It is not an equity matchup,
uniform52-card coverage, a catalog, or a complete seven-card proof.
Counts: **2,002 reference +2,002 candidate calls**, reference five-card calls
**42,042**. All133,784,560 seven-card combinations would cost2,809,475,760
reference five-card calls plus candidate work; no such exhaustive run is proposed.

## 10. Finite correctness accounting and proposed controls

One ordinary unit test `evaluator::direct_seven::tests::correctness_pass` runs
sections6–9 **once**, in order, with Y0/shift0 first. One shared fixture/corpus
construction per pass; no separate tests rebuilding the same corpus. Counters are
incremented before attempted evaluation so failures remain consumed, and summarize
expected versus actual calls/cases. No automatic retry loop.

| Per full pass | Cases/comparisons | Reference calls | Candidate calls | Reference five-card calls |
|---|---:|---:|---:|---:|
| Golden/boundary |256 |256 |96 |1,792 |
| Differential |65,536 |65,536 |65,536 |1,376,256 |
| Metamorphic |28,672 |28,672 |28,672 |602,112 |
| Exhaustive subspace |2,002 |2,002 |2,002 |42,042 |
| **Total** |**96,466** |**96,466** |**96,306** |**2,022,202** |

The last three rows are96,210 differential/metamorphic comparisons and2,020,410
reference five-card calls. Adding fixture calls, not extra baseline calls, yields
the complete totals. Error calls are included but do not evaluate five-card hands.

| Proposed invocation | New correctness allocation | Existing ordinary allocation |
|---|---|---|
| Local RED, once | Only Y0/shift0, stop on unimplemented candidate:1 reference seven-card call (21 five calls) and1 attempted candidate call | Filtered unit test, no census or other ordinary targets |
| Local GREEN, once | One full pass | Same filtered test only |
| Local final, once | One full pass via ordinary --lib selection | One complete existing ordinary suite, including census |
| Future owner-published CI, one workflow attempt | One full pass in each of the two existing verification jobs:2 passes total | Two complete ordinary suites/censuses, existing configuration unchanged |

Maximum **2 complete local passes +2 complete existing-CI passes +1 RED prefix**.
Cumulative new work: **385,865 reference calls, 385,225 candidate attempts,
8,088,829 reference five-card calls**. Full-pass corpus constructions<=4,
differential inputs constructed<=262,144; bounded coefficient inspections
<=95,420,416 plus four424-cell tables. No separate corpus-generation executable.

Existing census: one local final plus two CI jobs = **3 invocations /
7,796,880 five-card hands**. Other unchanged ordinary tests retain their existing
per-suite counts/budgets; they run exactly these3 ordinary selections, not an
extra baseline/focused/full repetition. This proposal does not relabel those
existing catalog, CFR, reference or utility workloads as new candidate evidence.
CI publication/runs require owner-controlled Git authorization; design approval
does not authorize push/dispatch or additional reruns. Only one workflow attempt
(two existing jobs) is allocated. A failed/extra CI/local invocation consumes work
and requires a revised remaining-work calculation before any new permission.

### Scope and stop rules

Propose32MiB **scoped new-test data** per pass (not process RSS): Pascal table,
corpus tuples/set,1,024 saved inputs/ranks, fixtures and bounded counters. Track
actual capacities with sizeof/capacity in the future implementation; reject excess.
Candidate state is constant stack data; compiler stack/runtime/test-harness costs
are not included or claimed measured. No global lookup allocation.

Cooperative test-phase allowances, excluding compilation:
goldens30s; corpus construction30s; differential120s; metamorphic60s; subspace60s;
whole correctness pass300s. RED prefix<=30s.
Checking elapsed time before cases/within bounded construction provides useful
failure disposition, not hard termination. These are proposed generous stop gates,
not performance acceptance criteria or observed durations. At most1,230s of
new-test allowance across4 passes+RED, not an additional computation allowance.
Do not increase loops when a test finishes early.

Bound new-test diagnostics to1MiB per invocation (normally a compact summary and
one mismatch); four full passes+RED<=5MiB. Seven exact Card strings, indices,
keys and counters fit a bounded failure record. Standard compiler/ordinary-test
logs are separate existing evidence, not claimed hard-capped here. No OS process
supervision, policy change, special shell, or persistence framework.

Stop first mismatch, bad corpus identity, unexpected error or exceeded new-test
guard. A planned RED unimplemented-candidate failure alone permits the approved
GREEN implementation step. Unexpected compile/test/environment failures are
recorded; no automatic rerun, corpus resizing, relaxed key, hidden warmup, or
substitute genuine calculation. Record actual consumed work before requesting
any material extension. Proposed limits are not already approved.

## 11. RED/GREEN/final implementation plan outline — approval still required

After explicit approval, invoke the required writing-plans workflow and record
the actual approval plus the focused plan in this document; do not create extra
design/framework tracks.

1. Add the test-only module declaration, checked candidate signature/stub and
   correctness test's first hand-reasoned sentinel. Call accepted reference first,
   compare to literal SF [14,0,0,0,0], then call candidate; unimplemented stub
   must fail. Only this single RED invocation is allocated. No bulk corpus runs.
2. Implement the direct algorithm and remaining fixed cases/helpers. Keep
   candidate classification independent; use checked input, exact fields and
   allocation-free local state. Do not edit reference bodies or production equity.
3. Run filtered GREEN correctness test once. Retain actual counters and summary;
   stop on any mismatch rather than rerunning.
4. Run existing ordinary selection once with --lib, as already present in
   .github/workflows/ci.yml and AGENTS. This includes the new unit test, mandatory
   census and all currently selected integration/binary targets, unchanged.
5. Run required formatting/Clippy/check commands; these compile but do not execute
   the evaluator corpora. No baseline test, release benchmark, ignored flag or
   extra --lib pass. Obtain fresh independent source/evidence review read-only;
   no reviewer-executed corpus unless separately approved and charged.
6. Stop at independent/owner review. Owner controls publication; if later
   authorized, exactly the existing two-job CI allocation above is proposed.

Future filtered RED/GREEN command (not executed):
`cargo test --locked --lib evaluator::direct_seven::tests::correctness_pass -- --exact --nocapture`.

Ordinary selection remains the complete current command in AGENTS/CI, including
evaluator/evaluator_census/evaluator_differential, equity and the later accepted
mathematical targets. Preserve all fixed census expectations:
H1,302,540; P1,098,240;2P123,552;3K54,912; S10,200; F5,108; FH3,744;
4K624; SF40; sum2,598,960. Do not mark ignored, alter guards/expected values or
substitute candidate-generated counts. Formatting, Clippy all-targets with
-D warnings, cargo check all-targets --locked and Git checks remain required after
implementation approval. No tests/builds are run during design preparation.

## 12. Failure evidence and review requirements

Mismatch record: corpus/version, case index, exact input cards, transformation/
subspace indices, reference and candidate category plus all five key components,
literal expected key where applicable, attempted/completed counters, elapsed
phase and actual disposition. Emit at most one bounded record then fail. Include
a reproduction **instruction**, not an automatic command launch. Reproduction
consumes remaining scope or needs explicit new approval. Keep successes concise.

The counters describe test work, not genuine equity boards or generation
provenance. Error outcomes retain actual first-duplicate identities. Test source,
fixed specification, command selection and retained summaries make corpus/results
reproducible without dumping65,536 successful hands. Do not claim absent runtime
results, guaranteed heap/RSS bounds or numerical tolerances.

Fresh design review must inspect algorithm/keys, rare cases, corpus definitions,
counts/limits, reference independence and scope. A later fresh implementation
review must inspect actual source and actual results before owner acceptance.
A clean design review cannot establish correctness or performance of unwritten code.

## 13. Future performance and exact-equity integration boundaries

P2.5-A implements/checks an isolated candidate only after design approval.
No rank benchmark, profiler, complete matchup, parallel scaling or sustained
load is included. The reviewed >=2x rank-throughput go/no-go and subsequent
full-matchup benefit are still **PROPOSED performance gates**, not approved
criteria or measured facts. P2.5-B must separately freeze/approve its inputs,
build mode, benchmark adapter, invocation counts and genuine-work boundaries.

The cfg(test) boundary deliberately supplies no external candidate entry now.
A future adapter would need approval to compile a checked internal candidate
outside tests and select an evaluator explicitly in a separate experimental
equity path. Preserve exact_equity's public signature/default reference, legal
board iterator, integer counters, typed errors, every-board controls and
complete-only publication. No silent fallback/retry or global/default switch.
Any injection/refactoring in equity, even small, is outside this task and needs
separate source/design/workload permission.

Future complete generation remains all47,008 fresh records. No P2.6 generator,
journal, catalog, outcome/source/provider/solver integration, strategic symmetry,
game/chance/CFR/quality changes or genuine work. No old PowerShell controller
patch, OS/security/hardware/deployment investigation, dependency or CI/toolchain
configuration change. Existing operational findings stay open.

## 14. Decisions requested, risks and design verification

Owner approval requested for the exact four-file future scope in section3;
test-only array boundary and direct algorithm; literal256 cases, corpus/slice/
subspace specifications; one RED prefix, two complete local passes and at most
one separately owner-published two-job CI attempt; proposed phase/memory/output
limits; existing ordinary coverage and later read-only implementation review.
All choices here are proposals pending explicit written approval.

Risks: rare-category or padding/kicker mistakes; shared accepted encoding defects;
structured corpus coverage limitations; reference/oracle common assumptions;
debug-build timing and test-harness memory variability; later adapter/default
activation scope. The proof outline, literal cases, complementary corpora,
unchanged ordinary oracle/census and separate activation/performance gates address
them without claiming exhaustive seven-card proof or speedup.

One fresh independent read-only design/builder review completed on2026-12-11
(`/root/p25a_design_review`). Initial findings:0 Critical /1 Important /1 Minor.
The Important finding replaced an unaccountable BTreeSet with a bounded sortable
ID vector; the Minor finding made the last unranking step avoid unsigned
underflow. The same reviewer verified both narrow corrections: **0 Critical /
0 Important /0 Minor remaining; builder check: nothing important left**.
Manual review covered actual source, every literal fixture/key, category rules,
input/privacy boundaries, corpus/invariance/subspace definitions, exact cumulative
counts and scope. This is design evidence only. Existing P2.4/R2 operational
0 Critical /2 Important /1 Minor findings remain open separately.

Documentation/Git checks passed: strict UTF-8,22 relative file references, no
replacement characters/trailing whitespace, git diff --check, and empty tracked
comparison against accepted HEAD. Protected source, tests, CI, Cargo and historical
records are unchanged. The existing external user-ignore permission warning was
observed without changing Git configuration or permissions.
Final status: branch feature/pe6-independent-verification at the accepted ccf0904
checkpoint, exactly one untracked file:
`?? docs/reviews/pe6-4-p2-5-a-direct-seven-card-evaluator.md`.
This turn creates only this design document. No evaluator/corpus/catalog/helper/
engine/solver workload, build/test/benchmark/profile or genuine calculation was
executed. Only read-only source/Git/GitHub inspection, literal documentation and
ordinary scalar workload reasoning; no stage/commit/push/merge/deploy.

**PE6.4-P2.5-A — DESIGN READY FOR OWNER APPROVAL**.
No implementation begins automatically.

## 15. Explicit implementation approval and execution ledger — 2026-12-11

The owner replied **“Approve design and bounded P2.5-A implementation”** to the
concrete approval request for this document, four-file scope and finite limits.
That approval authorizes the design's implementation/correctness steps; it does
not activate the evaluator, authorize benchmarks/genuine work or Git publication.
Earlier design-only status above is chronological evidence, superseded only
within this explicit approval.

### Direct seven-card evaluator implementation plan

For agentic workers: use superpowers:executing-plans inline; TDD and a fresh
read-only source/evidence review are required. Goal: exact isolated seven-card
ranking with unchanged production/reference behavior. Architecture: test-only
child, checked array boundary, independent histogram/mask algorithm and one
bounded correctness-pass unit test. Tech stack: existing Rust1.100.1/edition2024,
std only. Spec: sections1–14 of this document and the P2.5-A owner request.

Global constraints: only the four files in section3; no reference-body/equity,
dependency/CI/environment change; no extra evaluator invocation, implicit retry,
benchmark, genuine calculation, stage/commit/push/merge/deploy.
Review focus: every padding component; competing trips/pairs/flush runs; first
duplicate identity; combinadic zero endpoint and uniqueness; failed-work counters.
The approved fixed fixtures/corpus checks pin these to the single task below.

Task1 interfaces: evaluate_seven([Card;7])->Result<HandRank,EvalError>, private
ancestor fields and unchanged evaluate_best reference. Files: this document,
src/evaluator.rs declaration only, direct_seven.rs algorithm, its tests.rs.

- [x] Add one Y0/shift0 exact-key RED sentinel and unimplemented signature; run
  the approved exact filtered command once. Expected: unimplemented panic after
  one reference call/21 five-card calls and one candidate attempt.
- [x] Implement section4's allocation-free algorithm and sections6–10's literal
  fixtures/bounded corpus, controls, counters and concise failure reporting.
- [x] Run the same filtered command once for GREEN. Expected: one complete pass,
  exact stated counts and zero mismatches. Record output before advancing.
- [x] Run the existing complete ordinary selection once; expected all tests pass,
  new correctness pass once, mandatory census once, unchanged ignored tests.
- [x] Run formatting/Clippy/check and Git scope checks; obtain fresh independent
  read-only source/evidence review and resolve material findings within authority.
- [x] Record actual consumed/remaining scope and stop at independent/owner review.

Pre-flight: one cohesive task; no inter-task interface conflict. Existing branch
and approved working directory are preserved. Ruling: use this owner-designated
document as plan/ledger and execute in place, rather than adding a worktree,
scratch workflow or baseline suite — exact four-file scope and fixed invocation
budget control those choices. No skill-default commit or additional workload.
Initial source HEAD unchanged; only the approved design was untracked.

RED actual: approved filtered command exited with reported status1 at the intended
unimplemented candidate panic;1 selected test failed as expected,74 filtered
out. Before panic: reference_calls1, reference_five_calls21, candidate_attempts1,
Y0/shift0; reference exactly matched literal SF[14,0,0,0,0]. No corpus construction
or other test executed. Build completed normally; an existing build-directory
lock wait was observed without environment changes. Continue to approved GREEN.

Implementation: test-only candidate and approved fixture/corpus harness added.
Ruling: execute the required Clippy compilation gate before GREEN, to catch
compile/lint errors without spending a corpus invocation; no extra gate is added.
`cargo fmt --all` and `cargo clippy --all-targets --locked -- -D warnings` passed.

GREEN actual: approved exact filtered command passed1/0/0 (74 filtered out).
goldens256; differential65536; metamorphic28672; subspace2002;
reference attempts/returns96466/96466; candidate attempts/returns96306/96306;
reference five-card charge2022202; coefficient inspections3038327;
scoped capacity/data peak947392 bytes; verification duration6.5623621s;
zero exact-rank mismatches. Duration is a correctness-test observation, not a
rank/equity benchmark or speedup claim. No other evaluator tests ran in this call.
Local consumption so far: RED prefix +1 full pass; one final ordinary pass remains.

Final ordinary actual: the exact existing target selection from CI/AGENTS ran
once, with only `-- --show-output` added to retain successful test evidence.
No target, workload or ignore behavior changed. Output was filtered for concise
test summaries/census/new-test evidence; exit0. Aggregate **307 passed /0 failed /
3 ignored**, including the new ordinary unit test once. The three ignored tests
remain the pre-existing separately gated workloads; none was invoked.

Second/new final pass: goldens256; differential65536; metamorphic28672;
subspace2002; reference attempts/returns96466/96466; candidate attempts/returns
96306/96306; reference five-card charge2022202; coefficient inspections3038327;
scoped data/capacity charge947392 bytes; duration7.1871664s; zero rank mismatches.
The charge includes conservatively reserved saved-rank capacity during construction;
it is not measured allocator peak/RSS. Actual test durations are verification
observations only. No candidate rank-throughput/equity performance was measured.

The mandatory census ran exactly once locally:2,598,960 inputs, first
[0,1,2,3,4], last[47,48,49,50,51]; all nine fixed observed counts equal section11
expectations (including40 straight flushes). Debug census observation4.886540s,
not a new benchmark claim. Existing independent differential tests passed unchanged.

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`
and `cargo check --all-targets --locked` passed (exit0). No compiler/toolchain,
Cargo/lock, CI, environment or security setting was changed.

Local new-work consumption, including RED: **192933 reference calls,192613
candidate attempts,4044425 reference five-card charges**,2 full constructions /
6076654 coefficient inspections. All returned evaluator calls in both complete
passes finished; the sole non-returning candidate attempt is the intentional RED
stub. One local census=2598960 existing five-card inputs, separate from new work.
No further local corpus invocation remains. Reserved but unexecuted CI allocation:
2 full passes,192932 reference calls,192612 candidate attempts,4044404 reference
five-card charges,2 ordinary suites/censuses, only after separate owner publication
authority. The approved cumulative ceilings are unchanged. No new remote CI run
or dispatch is claimed; latest verified remote evidence remains accepted CI#82
at ccf0904, which predates this implementation.

Fresh independent implementation/source/evidence review completed
(`/root/p25a_implementation_review`): **0 Critical /0 Important /0 Minor**.
The reviewer checked actual candidate/reference source, all frozen fixtures,
corpus/transformations/subspace, guards/counts, final evidence and scope; no
reviewer evaluator/build/test/hash/benchmark workload ran. Existing P2.4/R2
operational findings remain0 Critical /2 Important /1 Minor open, separately.

Final documentation/Git checks: strict UTF-8 and all22 relative file references,
no replacement characters/trailing whitespace, git diff --check. The accepted
evaluator file differs only by its test-only module declaration; reference bodies
are unchanged. Every other tracked source/test/controller/Cargo/CI/historical
path is unchanged. Exact final file set:

- Modified: src/evaluator.rs (three-line test-only declaration).
- New: src/evaluator/direct_seven.rs.
- New: src/evaluator/direct_seven/tests.rs.
- New: docs/reviews/pe6-4-p2-5-a-direct-seven-card-evaluator.md.

HEAD remainsccf0904bb53f9882b9d618cfa46a0376a18c19ef on
feature/pe6-independent-verification. The design was already untracked at
implementation start and is preserved with appended evidence. No stage, commit,
push, merge, deploy, new CI dispatch, genuine equity, benchmark, production
activation, P2.5-B or P2.6 work. Ordinary fixed/synthetic regression work retains
its approved scope; it is not a genuine calculation experiment.

**PE6.4-P2.5-A — READY FOR INDEPENDENT REVIEW**.
Performance remains unverified and candidate adoption unauthorized.

