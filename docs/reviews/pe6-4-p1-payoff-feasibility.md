# PE6.4-P1 — Genuine Hold'em payoff-generation feasibility

Date: 2026-12-10. Status: **PROPOSED architecture; feasibility preparation only.**

## 1. Baseline and authority

Branch `feature/pe6-independent-verification`, HEAD
`504590aa653fde7f7ad2d6454eda510851724d25`; working tree initially clean.
PR #9 is open/unmerged and has this head, against main
`9396f6c24b6d585e67ab9621df281e592a85d0a5`. GitHub CI #72,
run `48521847068`, is completed/success on both existing platform jobs, including
ordinary mathematics, formatting, Clippy and compilation. These are remote
checkpoint results, not a new local regression run. Accepted ordinary evidence is
280 passed / 0 failed / 3 intentionally ignored.

Read-only `git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine
merge-base --is-ancestor <checkpoint> HEAD` exited 0 separately for PE3
`3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`, PE4
`3ef786a7ab49c22693c77d8664461686c64b1741`, PE5
`9396f6c24b6d585e67ab9621df281e592a85d0a5`, PE6.1
`9d8be55148d3c38da1cf484ab6818b6ce159da49`, and PE6.2
`91f44be73e39af188f1227402a74d4e3c7b6fa6e`.

The owner's PE6.4-P1 request explicitly accepts PE6.3 following external review
(0 Critical / 0 Important / 0 Minor), CI #72 and the above regression baseline.
It approves ADR-0007 metric conventions, quality thresholds, uncertainty allocations,
representative configurations, planning checkpoints and reproducibility/acceptance
requirements. It does not approve computational budgets or candidate execution.
Primary exploitability is 0.01 BB/initial hand, stretch 0.001; corresponding total
uncertainty ceilings are 0.001 and 0.0001 BB/hand. Required stacks are 500, 1000,
1500 with blinds 50/100; cumulative checkpoints 100, 1000, 10000 are planning only.

Applicable AGENTS, approved PRD/technical architecture/roadmap, mathematical
specification, ADRs 0005–0007, accepted PE3 performance/acceptance and PE4–PE6
implementation definitions were inspected. Product documents and mathematical
contracts are unchanged. Only P1 is authorized. The owner-approved execution
sequence is P1 feasibility → P2 approved implementation → P3 complete general
verification → specifically authorized PE6.4 candidates → PE6.5 comparisons →
PE6.6 engineering acceptance. No later task is started here.

## 2. Inspected implementation and cost model

| Actual source | Inspected behavior and implications |
|---|---|
| `src/cards.rs`, `src/combos.rs` | CardId = 4*rank + suit; ranks `23456789TJQKA`, suits `cdhs`. Combo stores two ascending distinct IDs. `all_combos` uses increasing low/high nested order. Masks determine compatibility. |
| `src/equity.rs` | `LegalBoards` streams increasing five-card subsets of the remaining 48 cards. Each `board_outcome` evaluates both seven-card hands. `run_boards` checks caller control and counts outcomes with checked arithmetic; only a complete validated result is published. |
| `src/evaluator.rs` | `evaluate_best` validates 5/6/7 cards and examines all five-card subsets: 1/6/21 evaluations respectively. Categories and rank kickers determine strength; suits are never a tiebreaker. |
| `src/equity.rs` | `EquityResult` retains private u64 W/L/T/N and exact equity numerators. `EquityControl` cancellation/deadline is cooperative. No implicit batching, retry or universal memory/hard-time guarantee. |
| `src/ranges.rs` | Validated unique weights, blocker conditioning and complete aggregation. Public execution allows at most one compatible positive-weight opponent. A future lookup design does not change that cap. |
| `src/utility.rs` | Retains exact i128 S*(W-L)/N and configuration. Floating chips use integer quotient plus remainder/denominator. Complete-count conversion cannot establish the hands that generated an EquityResult. |
| `src/fixed_policy.rs` | `MatchupPayoff` validates config/orientation binding; a caller binding is not source provenance. `BoundedPayoffs` accounts callbacks, preserves typed errors and does not invoke equity implicitly. |
| `src/hu_cfr/{evaluation,solver}.rs` | General CFR needs supplied payoffs on q-OR-c branches, counts joint chance once and visits compatible pairs. Current completion ceiling is 100; pair/request budgets remain narrower than future planned trajectories. |
| `src/verification/{policy_value,best_response,quality}.rs` | Independent direct terminal baseline uses called q-AND-c branches. Responses use PE4 conditional evaluation and own-hand information. Pure quality composition checks actual associations but does not certify callback accuracy. Actual immutable synthetic model identities do not attest future genuine data. |

One fixed matchup examines N boards, two seven-card ranks per board, hence
42*N = 71,916,768 five-card ranks in the current algorithm. This is a source-derived
cost center, not a new measured component profile. Accepted D02 component evidence
remains scoped to its original experiments. Generation multiplies this cost by
the number of distinct matchups; repeated solver lookup must not repeat enumeration.

Historical Candidate B direct public-request duration is 4.669882800 s in
[PE3 preparation](pe3-acceptance-preparation.md), with approved clock interpretation
in [PE3 decisions](pe3-operational-acceptance-decisions.md). It includes the scoped
public request, not an isolated new generation kernel benchmark. Other historical
supervised clocks are different. Owner-observed release CLI times of 3–4 s are
also individual observations. None guarantees performance for every representative,
hardware configuration, sustained workload or future generator.

## 3. Exact workload derivation

Choose an unordered own hand and then an unordered disjoint opponent hand:

`H=C(52,2)=1326; K=C(50,2)=1225; D=H*K=1624350`.

Exchange has no fixed deal because compatible hands cannot be identical. Thus
unordered matchups = D/2 = 812175. Four private cards leave 48 distinct cards:
`N=C(48,5)=48*47*46*45*44/120=1712304` boards per matchup.

For complete outcomes, W+L+T=N, E=(2W+T)/(2N), and called utility
`U_SB=S*(W-L)/N`, `U_BB=-U_SB`. These are net chips, not pot equity or a strategy.

| Generation scheme | Genuine calls R | Pair-board comparisons R*N | Five-card ranks 42*R*N | D/R |
|---|---:|---:|---:|---:|
| Ordered | 1,624,350 | 2,781,381,002,400 | 116,818,002,100,800 | 1 |
| Orientation only | 812,175 | 1,390,690,501,200 | 58,409,001,050,400 | 2 |
| Global suits only | 93,769 | 160,561,033,776 | 6,743,563,418,592 | 17.322889 |
| Global suits + orientation | 47,008 | 80,491,986,432 | 3,380,663,430,144 | 34.554757 |

All R calls in this table are required for complete W/L/T evidence, including
self-reversing classes. An exact-utility-only witness could omit their 247 calls,
leaving 46,761, but would not be a complete outcome census and is not the primary
recommendation.

### Sequential projections, not measured generation performance

Formula: seconds = R * assumed seconds/representative. No parallelism is assumed.

| Scheme | At 3 s | At 4 s | At 4.6698828 s |
|---|---:|---:|---:|
| Ordered | 4,873,050 s / 56.401 d | 6,497,400 s / 75.201 d | 7,585,524.126 s / 87.795 d |
| Orientation | 2,436,525 s / 28.200 d | 3,248,700 s / 37.601 d | 3,792,762.063 s / 43.898 d |
| Suits only | 281,307 s / 3.256 d | 375,076 s / 4.341 d | 437,890.240 s / 5.068 d |
| Combined | 141,024 s / 39.173 h | 188,032 s / 52.231 h | 219,521.851 s / 60.978 h |

These exclude generator setup, mapping, validation, checkpoint I/O, digesting and
sustained-load variability. Even the reduced method suggests days, not an ordinary
test. A pilot and an explicitly approved finite complete-generation budget are
required before practical feasibility can be claimed.

## 4. Symmetry proofs and strategic boundary

**Orientation.** Reversing h,v leaves their four-card union and legal board set
unchanged. On each identical board, win becomes loss, loss becomes win, tie stays
tie. Therefore W(v,h)=L(h,v), L(v,h)=W(h,v), T(v,h)=T(h,v), E reverses to 1-E,
and U changes sign. Requested SB/BB orientation must be retained even when the
stored canonical pair puts the other hand first.

**Global suits.** Any p in S4 bijectively maps the deck, both hands and legal
boards; its inverse gives the reverse bijection. Ranks, rank multiplicities,
straights and equality of suits within flushes are preserved. The accepted
evaluator compares only poker categories/rank kickers. Thus the result of every
board comparison, and consequently W,L,T,E, is preserved. Independent renaming
of each private hand is invalid: cross-hand suit equality and blocker structure
could change. Two 169 starting-hand labels do not identify a four-card matchup.

The two commuting actions form S4 × C2, with 48 transformations. Orbit sizes
divide 48 and may be smaller through stabilizers. Generation reuses outcomes;
it does not merge strategy states. The solver retains all 2652 exact-hand
information sets, arbitrary exact-hand policies and each original deal's 1/D
chance weight. Multiply a representative payoff into each requested deal with
its own actions/reaches; do not replace a traversal by representative multiplicity
unless an independently proved policy restriction is separately authorized.

**Self reversal.** If p(h,v)=(v,h), suit invariance and reversal imply W=L,
E=1/2 and U=0. T remains unknown; W=L=(N-T)/2 is a constraint, not a census.
Do not fill unknown T with zero or fabricate counts.

## 5. Independent Burnside derivation and orbit multiplicities

A fresh-context mathematical reviewer derived these counts without executing
the census, code or boards. For a permutation with f fixed suits and t two-cycles,
let F=13f fixed cards and J=13t two-card cycles. A fixed two-card hand consists
of two fixed cards or one complete two-cycle. Ordered disjoint fixed pairs total
`6*C(F,4)+2*C(F,2)*J+J*(J-1)`.

For exchange composed with p, v=p(h), h=p²(h) and h disjoint p(h).
Transposition gives C(26,2)-13=312; double transposition gives C(52,2)-26=1300;
four-cycle permits two opposite-suit pairs per rank =26. Identity and three-cycle
give none.

| Suit cycle type | Elements | Fixed without exchange | Fixed with exchange |
|---|---:|---:|---:|
| 1⁴ | 1 | 1,624,350 | 0 |
| 2·1² | 6 | 98,306 | 312 |
| 2² | 3 | 650 | 1,300 |
| 3·1 | 8 | 4,290 | 0 |
| 4 | 6 | 0 | 26 |

Sum without exchange = 2,250,456, /24 = **93,769** suit-only classes.
Sum with exchange = 5,928; total /48 = **47,008** combined classes.
Exchange acts as an involution on suit classes, so its fixed classes number
2*47008-93769 = **247**.

Independent histogram derivation: suit stabilizer orders are 1,2,4,6. One-suit
deals contribute 4*C(13,2)*C(11,2)=17160 deals with stabilizer order6. The three
partitions into two suit blocks yield 3*650=1950 deals with order4; every deal
fixed by a double transposition is in this case. Six transpositions contribute
589836 fixed incidences; subtract 3*17160+2*1950 to get 534456 deals with order2.
The remaining 1070784 have order1. Divide each deal count by 24/stabilizer order.

| Suit orbit size | Classes | Ordered deal coverage |
|---:|---:|---:|
| 4 | 4,290 | 17,160 |
| 6 | 325 | 1,950 |
| 12 | 44,538 | 534,456 |
| 24 | 44,616 | 1,070,784 |
| Total | 93,769 | 1,624,350 |

Self reversal requires equal private rank multisets. Same pocket-pair rank gives
13 classes of orbit6. Each of 78 distinct rank pairs gives two orbit12 patterns
(two suited hands in different suits; two offsuit hands reversing the same suits)
and one orbit24 pattern (all four suits). Three-suit offsuit patterns reverse
into distinct suit classes. Thus self-reversing suit classes by size are
6:13, 12:156, 24:78. Each other pair of reverse suit classes combines and doubles
orbit size, yielding:

| Combined orbit size | Classes | Stabilizer order 48/size | Ordered deal coverage |
|---:|---:|---:|---:|
| 6 | 13 | 8 | 78 |
| 8 | 2,145 | 6 | 17,160 |
| 12 | 312 | 4 | 3,744 |
| 24 | 22,269 | 2 | 534,456 |
| 48 | 22,269 | 1 | 1,068,912 |
| Total | 47,008 | — | 1,624,350 |

Minimum combined orbit6, maximum48. Group size48 is neither the uniform orbit
size nor the measured reduction factor.

## 6. Authorized structural census evidence

One temporary standard-library Rust analysis program was compiled with the existing
pinned toolchain, outside the library under ignored `target/pe6-4-p1/`. It imports
no engine code and contains no board/evaluator/payoff path. Exact source is retained
in Appendix A for reproducibility, not as a production API.

Commands from repository root:

```powershell
& "$env:USERPROFILE\.cargo\bin\rustc.exe" --edition=2024 -O target/pe6-4-p1/structural-census.rs -o target/pe6-4-p1/structural-census.exe
& target/pe6-4-p1/structural-census.exe > target/pe6-4-p1/structural-census-output.txt
```

Compilation exit0; execution exit0; executed once, no retry. It visits the full
1326² address space once, skipping incompatible pairs. On first unvisited deal,
it applies all 24 suit maps and both orientations, deduplicates the orbit and
marks coverage. Assertions check canonical first discovery, compatibility,
nonoverlap of orbits, divisibility and two weighted histogram coverage sums.
This is **one full compatible-deal pass**, not 48 full enumeration passes.
An application conservatively counts each mapped orientation separately.
Six pilot identities add 576 applications; total 47008*48+576=2256960.

```text
complete=true passes=1 deals=1624350 covered=1624350 representatives=47008 suit_classes=93769 self_reversing=247
combined [(6, 13), (8, 2145), (12, 312), (24, 22269), (48, 22269)]
suit_only [(4, 4290), (6, 325), (12, 44538), (24, 44616)]
self_reversing [(6, 13), (12, 156), (24, 78)]
historical_B key=1672075 canonical_cards=[40, 41]/[46, 51] orientations=2 orbit=24
equivalent_B key=1672075 canonical_cards=[40, 41]/[46, 51] orientations=2 orbit=24
reversed_B key=1672075 canonical_cards=[40, 41]/[46, 51] orientations=1 orbit=24
pair_pair key=1722473 canonical_cards=[44, 45]/[50, 51] orientations=2 orbit=12
suited_suited key=1604442 canonical_cards=[36, 40]/[45, 49] orientations=2 orbit=24
self_reverse key=1727759 canonical_cards=[44, 49]/[45, 48] orientations=3 orbit=12
applications=2256960 elapsed_seconds=0.051647800 scoped_working_bytes_upper=1784040 boards=0 evaluators=0 equity=0 payoff=0
```

Limits respected: 1/2 complete passes; 2256960/160000000 applications;
0.0516478/120 seconds measured inside executable; 1784040/268435456 scoped
working bytes. Working-data upper bound uses actual Vec capacities, fixed arrays,
orbit buffers, histograms and 4096-byte margin. It is not an allocator, stack,
resident-set or whole-process peak measurement. Elapsed checks are cooperative,
not an external hard-time enforcement claim. No incomplete census result.

SHA256 (original temporary files, including source line endings):

- Source: `E837643AC6C1274B55F32147DE1B96C3B79A5502C3B7685BA402E4155B98FB06`.
- Executable: `FBAFB95BE3ADD89B21FA97E5F12B3EF149061974DB21569B1D6F6AB7547C1375`.

The mathematical proof and executable enumeration agree on every histogram.
The spike does not establish production canonicalizer behavior, full runtime
memory, genuine outcome agreement or solver feasibility.

## 7. PROPOSED canonical identity and invariants

Represent a pair by ascending card IDs (a,b),(c,d). For each global suit map,
sort within each hand, consider both orientations, choose lexicographically least
four-card tuple. Existing lex Combo indices make key i*1326+j order equivalent.
That key is an analysis identity, not a finalized serialization contract.

Retain a reconstruction orientation bit and a self-reversing flag. If both
orientations produce the same minimum, record ambiguity/self reversal and select
unswapped deterministically. Counts can reverse safely because a validated
self-reversing record must have W=L. Always retain requested original SB/BB hands.

Required future tests: deterministic mapping; valid/disjoint canonical cards;
idempotence; all global suit images share identity; reversal shares identity
and reverses reconstruction unless self-reversing; no duplicate representatives;
all D deals map exactly once; histogram multiplicities sum to D; W/L reverse
and T remains identical. Independently check concrete suit maps and distinct
keys; distinct structural classes may coincidentally have equal equities.

## 8. Alternatives and external research

All choices remain PROPOSED. Raw storage below is quantified in section9.

| Approach | Accuracy, calls and time | Memory/storage; integration and validation | Provenance, reproducibility and extensibility |
|---|---|---|---|
| A Ordered | Exact; D calls; 56–88 projected days | Largest payload; simplest indexing, duplicate reverse/suit evidence; bounded streaming generation possible | Existing evaluator/source rights; deterministic audit, wasteful extension |
| B Orientation | Exact; 812175 calls; 28–44 d | Half payload; one reverse bit, count reversal tests | Same provenance; fewer structural obligations, still costly |
| C Global suits + orientation, recommended | Exact; 47008 complete censuses; 39–61 h | Small canonical payload plus ordered index; nonuniform orbits, orientation and integrity validation required | Proven deck bijection, deterministic complete manifest; suits reduction is specific to supported no-board preflop model |
| D Faster exact evaluator, potentially combined with C | Exact only after independent validation; C still needs47008 calls, unknown new runtime | Table/memory and integration cost depend on algorithm; preserve outcome/control contracts; differential and exhaustive validation needed | Version, license/attribution, generated-table provenance, semantic equivalence and maintenance review; no speedup assumed |
| E External complete exact data | Potentially exact, zero local generation calls only if complete trustworthy data exists; conversion/validation cost unknown | Need exact-card identity/orientation/WLT, rights and completeness; not just 169 labels or rounded equity | No suitable complete corpus established by this research. Generator license alone does not grant dataset rights; provenance and independent checks mandatory |
| F Approximation, unapproved fallback | Sampling/bias uncertainty; sample budget and final exploitability allocation needed; no current estimate | Potentially less generation work, confidence metadata and uncertainty propagation add complexity | Reproducibility requires fixed procedure/seeds plus valid error guarantees; not justified before exact pilot/assessment |

Primary-source technical research (read 2026-12-10; no third-party execution,
installation or full equity-table download):

- [PH Evaluator official documentation](https://henryrlee.github.io/PokerHandEvaluator/)
  describes direct perfect-hash hand ranking rather than enumerating five-card
  subsets, with about100KB seven-card tables. Its [official license](https://github.com/HenryRLee/PokerHandEvaluator/blob/develop/LICENSE)
  is Apache-2.0; notice/license and modification obligations require review for
  any adoption. This is a ranking technique, not evidence of a complete exact
  preflop W/L/T corpus or local performance.
- [OMPEval official README](https://github.com/zekyll/OMPEval/blob/master/README.md)
  describes partial-hand reuse, full enumeration and preflop suit/player
  isomorphism caching. Its published throughput is hardware/compiler-specific,
  not measured here. It also uses libdivide with separate licensing. Neither its
  default parallel calculator nor its simulation mode fits current authorization.
  No code adoption or license clearance is proposed on README evidence alone.
- [py-poker-equity's repository documentation](https://github.com/mitchtabian/py-poker-equity)
  describes a preflop lookup over169 starting-hand types, sourced from Poker2.
  Such a type lookup cannot preserve arbitrary exact four-card suit relationships;
  it is not a substitute for this model's47008 classes. [Poker2's own README](https://github.com/oscar6echo/Poker2/blob/master/README.md)
  advertises CSV tables and exhaustive calculations but does not, by itself,
  establish our coverage, exact integer denominators, orientation or reuse rights.
  No CSV/table was fetched and no dataset license clearance is claimed.

The bounded search established candidate algorithm documentation, not absence of
all possible external datasets. Availability, full census semantics and rights
remain unresolved for optionE. Prefer exact mathematical reduction before
introducing approximation or replacing the independently accepted evaluator.

## 9. PROPOSED records and storage

N<2²¹. All W,L,T fit u32; d=W-L fits i32. Records are immutable complete evidence.
Use checked arithmetic and N fixed by supported model, not a caller-supplied
arbitrary denominator. Orientation reverses W,L or negates d and preserves T.

| Candidate payload | Bytes/record | Exact reconstruction / integrity / limitation |
|---|---:|---|
| u32 W,T, recommended | 8 | Require W+T<=N, L=N-W-T; all WLT and exact equity recoverable; swap W,L; no redundant L check |
| u32 W,L,T | 12 | All outcomes explicit; require sum=N with checked addition; redundant count aids auditing but not provenance |
| i32 d only | 4 | E=(N+d)/(2N), U=S*d/N, reverse -d; cannot reconstruct individual WLT or audit T; not sufficient fundamental census evidence |
| i32 d + u32 T | 8 | W=(N-T+d)/2,L=(N-T-d)/2; parity/nonnegativity/bounds mandatory; more validation than W,T |
| f64 E or configuration utility | 8 | Explicitly rounded; complement/negation alone cannot recover census counts. Suitable derived lookup only, with source digest and numerical bound |

Packing two21-bit counts into six bytes could reduce payload, but complicates
decoding/integrity and is not selected. No production binary schema finalized.

| R | d-only 4R | W,T or f64 8R | W,L,T 12R |
|---:|---:|---:|---:|
| 1,624,350 | 6,497,400 | 12,994,800 | 19,492,200 |
| 812,175 | 3,248,700 | 6,497,400 | 9,746,100 |
| 93,769 | 375,076 | 750,152 | 1,125,228 |
| 47,008 | 188,032 | 376,064 | 564,096 |

All entries are raw bytes, not resident memory or complete files. A four-card
identity adds4R=188032 bytes for combined records; W,T+identity totals564096 bytes.
Header/version, coverage bitmap, validation evidence, digest and source metadata
are additional, format-dependent. Per-record heap/hash-map overhead is unmeasured.

47,008 IDs fit u16; ID plus orientation cannot generally fit u16 since
2*47008>65536. A legal ordered map could use u32 per deal =6497400 bytes,
or u16 IDs plus a bitset =3248700+ceil(D/8)=3451744 bytes. Self-reverse metadata
and validation are extra. A simple H² u32 address space, including invalid slots,
uses7033104 bytes; invalid slots must reject access. A materialized f64 utility
array is8D=12994800 bytes legal compact, or8H²=14066208 bytes rectangular.
Container headers, alignment, allocator, stack, executable and verifier buffers
are additional. None of these payload estimates is a measured process memory cap.

## 10. Historical reference, reuse and numerical bounds

Integer checks only, no equity recomputation: Candidate B As Kh / Qc Qd has
W730541,L975909,T5854,N1712304. Sum=1712304; 2W+T=1466936;
2L+T=1957672; 2N=3424608. E=1466936/3424608, reverse1957672/3424608.
d=-245368. At stacks500/1000/1500, net SB called utilities are respectively
`-7667750/107019`, `-15335500/107019`, `-23003250/107019` chips.
Counts are stack-independent; utility scales with S. Blind-fold payoffs and
strategic equilibria depend on config, so strategies need not remain identical.

For binary64 round-to-nearest, u=2^-53. Integer WLT,N,d are exact; checked i128
p=S*d satisfies |p|<=1500*N=2568456000<2^53 for all approved configs. A proposed
direct correctly rounded p/N conversion would have chip error<=u*S.
The **existing** utility implementation instead computes integer quotient q and
remainder r, then RN(q+RN(r/N)). q,r,N are exactly representable; |r/N|<1,
so a conservative absolute chip bound is `a=u*(S+1)+u²`. Subsequent /100 BB
conversion has bound `[a+u*(S+a)]/100`. Negation introduces no additional error.

| S | Existing conversion chip bound, rounded upward | BB bound, rounded upward | Conservative exploitability contribution 2*BB bound |
|---:|---:|---:|---:|
| 500 | 5.563e-14 | 1.112e-15 | 2.224e-15 |
| 1000 | 1.112e-13 | 2.222e-15 | 4.444e-15 |
| 1500 | 1.667e-13 | 3.332e-15 | 6.664e-15 |

Reason for the final factor2: perturb all terminal payoffs by at most epsilon.
Each fixed-profile value changes by<=epsilon (called mass<=1); each optimized
unilateral value also changes by<=epsilon by the uniform max bound. Each gain
changes by<=2epsilon, their sum by<=4epsilon and half-sum by<=2epsilon.
This bounds exact-model exploitability sensitivity, not the accuracy of a
numerically selected response; conditional action-selection/reduction errors
need separate allocations. Nonzero exact utilities here have magnitude at least
S/N and are far from underflow; zero difference gives exactly zero. No claim for
all allowed stacks up to2^52 is inferred from this three-config bound.

This is below the approved payoff contribution allocation0.00030 BB/hand by many
orders, conditional on correct integer counts, orientation and operation sequence.
Exact enumeration has no sampled-equity uncertainty. It does not eliminate CFR,
conditional BR, reach-weighting, selection or whole-game reduction errors. Those
remain separate ADR-0007 obligations; no current end-to-end accuracy certificate.

## 11. PROPOSED immutable source and integration

Recommend C: all47008 canonical **complete integer** outcome censuses using the
accepted exact engine initially, with W,T as candidate payload. Reconstruct
requested orientation explicitly; retain exact rational chip numerator before
floating conversion. Do not silently substitute a utility-zero witness for WLT.

A future source manifest must bind: deck/rules/card encoding, canonical algorithm
version and representative identities, full coverage and multiplicities, ordered
orientation semantics, fixed N, generation algorithm and evaluator versions,
generation source SHA, format version, content digest, generation parameters,
completeness state, validation evidence and independent review. Digest must cover
the actual canonical records and semantic manifest, with unambiguous encoding.
Partial/corrupt/missing/mismatched sources fail closed; a caller label is inadequate.
Store accepted source/evidence identity in repository review records; large external
artifacts require explicit retention/recoverability decisions before generation.

Future adapter supplies config/hand-bound `MatchupPayoff` through existing
`BoundedPayoffs`, preserving request accounting, typed errors, no retries and no
implicit equity. Solver and independent verifiers consume the same immutable
outcome semantics through separate mathematics, retaining source identity.
Current public constructors do not attest a genuine source: P2 must design/validate
that binding explicitly rather than relabel callbacks `VerifiedSyntheticModel`.
The exact provider/serialization/API contract remains unresolved and unimplemented.

Repeated access options:

| Lookup plan | Benefit | Cost/risk and required measurement |
|---|---|---|
| Recanonicalize each request | Minimal retained index | Up to48 transforms/request; T=10000 envelope779688000000 transformations; likely wasteful, unmeasured |
| Canonical records + ordered map | Small exact source; O(1) index/orientation | One structural precompute, index validation, compact legal-rank addressing versus rectangular holes; random access/cache behavior unmeasured |
| Direct immutable dense utility | Sequential traversal-friendly; no division per visit | ~13MB/config raw; derived data binds full config/source digest; rounding/identity validation needed |
| Exact counts plus conversion/request | One stack-independent source | Repeated integer conversion/division across billions of requests; throughput unmeasured |
| Per-config utility materialization | Pay conversion once/config, reuse all iterations | Extra memory/setup, compare derived values against exact source; not a production cache implemented here |

Recommend evaluating ordered indexing and optional immutable config materialization
after structural correctness, rather than selecting solely by payload size.
Precompute mapping by orbit fill, not48 transformations on every CFR iteration.
All options preserve exact strategic identities and chance weights.

## 12. Solver and verification feasibility

| Planning work | Compatible-pair upper envelope |
|---|---:|
| T100 training | 162,435,000 |
| T1000 training | 1,624,350,000 |
| T10000 training | 16,243,500,000 |
| One full verification checkpoint,5D | 8,121,750 |
| One cumulative100/1000/10000 trajectory plus three checks,(10000+15)D | 16,267,865,250 |

These are potential pair visits/lookup opportunities, not new equity calculations.
Actual callbacks depend on q-OR-c for CFR versus q-AND-c terminal paths, row
reach and provider usage; compatibility scans and conditional policy work add
cost beyond accepted-pair counts. Genuine generation remains47008 calls once.
Data availability does not establish traversal feasibility. Current100 completion
and narrower pair/request capacities are unchanged, and do not authorize T100
dense work merely because the completion number fits.

Future separately approved measurement proposal: first one deterministic D-entry
lookup sweep for each selected representation and one complete general traversal;
predeclare aggregate visits, callbacks, configs and no-retry finite controls.
Measure wall/setup/lookup/conversion/traversal time, requests/s, pair visits/s,
memory scope/peak where available, source/profile identity, checksums and errors.
Only after that evidence propose finite cumulative training budgets. No training,
lookup benchmark or capacity change occurred in P1; no worker count is recommended.

## 13. PROPOSED P3 complete nonzero general verification

Use the accepted independent card-group algebra, **through general supplied
callbacks**, not its analytic execution shortcut. Config S1000,s50,b100; group0
means own hand excludes As, group1 includes As. Group hand counts1275/51;
compatible opponent counts by row [[1176,49],[1225,0]]. Freeze a complete2652-key
profile: SB shove q=[1/4,3/4], BB call c=[1/2,1/8], complementary Fold components.
Common immutable synthetic source gives SB called U=[[50,-200],[300,0]], BB=-U.
Every requested deal validates compatibility, config, original identities and
the actual source definition. Source/profile encoding and digest must be retained;
a descriptive caller tag alone cannot certify consistency.

Independent expected algebra (no workload executed here): SB Shove values
[149/2,200], Fold=-50 → all Shove. BB reach[27/100,1/4], posteriors [8/9,1/9]
and[1,0]; Call[-700/9,200] beats Fold=-100 → all Call. Baseline SB=-2675/208,
BR_SB=4125/52, BR_BB=475/26 (including SB-fold475/13). Independent unilateral
terminal checks must agree with those response values, including unchanged
opponent strategy. Gains1475/16 and1125/208, NashConv5075/52,
exploitability5075/104 chips/hand. Derive baseline directly from
sum over group deals of `-50*(1-q)+q*((1-c)*100+c*U)`, divided by D.

Five complete paths: independent baseline D; SB response D; BB response D;
independent SB-deviation terminal D; independent BB-deviation terminal D.
All original/opponent q,c and resulting called branches are positive, so reserve
exactly5D=8121750 compatible visits **and callbacks**, with D per component and
one cumulative ledger. No callback capacity reset to evade aggregate budget.
Selected per-row APIs scan compatible alternatives; record all additional
compatibility scans separately. No CFR iteration or genuine payoff generation.

PROPOSED numerical gate: absolute error<=0.0001 chip for each complete value,
gain, NashConv and exploitability versus rational expectations; each conditional
value also agrees with its group expression within this bound. With
u=2^-53, gamma(n)=n*u/(1-n*u), a conservative planning allowance
5*gamma(16D+16384)*1000 <0.000015 chip covers a deliberately pessimistic linear
operation envelope for dense reduction; PE4 conditional row reductions add much
smaller accepted bounds. This is a predeclared **proposed test tolerance**, not
a proved general solver error certificate; P3 must review the actual operation
count/reduction paths before accepting this bound. Do not widen tolerance after
observing failures. Positive conditional action margins here are far larger.

PROPOSED one-attempt budget:300 s cooperative total wall target,256MiB explicitly
scoped working data,1MiB evidence output. Require per-path elapsed/counters,
memory measurement scope, complete profiles/actions/row statuses and rational
comparisons, cumulative consumption and failure evidence. Before authorization,
confirm available controls can enforce/observe these budgets; no implied external
hard-time/memory enforcement. Stop on incomplete, inconsistent or unmeasurable
results; no automatic retry. Existing general callback provenance remains
unverified unless actual immutable binding is established; analytic agreement
alone does not promote a callback into genuine-source certification.

P3 is separate from WLT generation correctness. It remains unexecuted and
unauthorized, even if source generation later succeeds.

## 14. PROPOSED staged P2 work and validation

Each row requires explicit owner approval before implementation/execution. No
budget in this table is currently authorized. P2.4 and P2.6 need separate genuine
execution approvals, not implied by architecture acceptance.

| Checkpoint / objective | Dependencies and deliverables | Required decisions / proposed workload | Acceptance / remaining risks |
|---|---|---|---|
| P2.1 Production mapping | Accepted architecture; canonical IDs/orientation and structural regressions | Owner approves mapping and finite structural pass/app/time/memory ceilings using P1 evidence | Proofs, coverage/histograms, deterministic/idempotent/suit/reverse tests; production implementation still unverified |
| P2.2 Exact counts | P2.1; validated outcome record/reconstruction | Approve W,T versus WLT, integer fixture-only tests, no equity | Count bounds/N, reversal/parity where applicable, historical rational utilities; invalid input fails |
| P2.3 Source integrity | P2.1–2; immutable manifest, loader/completeness/source identity design | Approve schema/digest/retention and bounded corruption fixtures; no genuine data generation | Missing/duplicate/overlap/invalid denominator/counts/wrong SHA/truncation/corruption/mapping rejected; review source attestation |
| P2.4 Six-call pilot | P2.1–3; fixed identities and retained complete evidence below | Separate finite execution approval including controls/memory/output evidence | Historical/equivalent/reverse/self-reverse checks; no claim of full coverage/performance |
| P2.5 Assess complete generation | Pilot results; revised measured cost/storage/resource proposal | Documentation only; approve revised plan before further work | Explicit finite47008-representative plan, interruption/accounting/retention; representative variation remains |
| P2.6 Complete source | Accepted P2.5 budgets and reviewed implementation | Separate approval of exactly listed remaining reps, total wall/data/output, resumptions and conservative consumption | Every47008 record complete, digest/coverage/orientation validated; independent review; no partial publication as complete |
| P2.7 Consumer integration | Complete validated source; provider/source binding and immutable lookup | Approve finite lookup/config/traversal measurements, required API changes, no implicit training | Solver and independent verifiers share genuine identity, errors/budgets retained, exact orientations/rounding checked; full iteration feasibility still needs measurements |

Validation order: production structural coverage → integer reconstruction →
negative source/record tests → narrow genuine subset → historical comparison →
independent equivalent/reversed outcomes → non-equivalent key distinction →
complete WLT counts → deterministic repeated serialization/validation without
implicit equity retries → full ordered coverage → independent consumer checks.
No second genuine generation run is implied by deterministic validation.

## 15. PROPOSED future pilot, not authorization

At most six independent genuine calculations; preserve requested orientation:

| ID | SB / BB | Predeclared purpose |
|---|---|---|
| A | As Kh / Qc Qd | Compare all historical WLT counts |
| B | Ac Kd / Qh Qs | Same canonical class; compare WLT to A; one global map sends s→c,h→d,c→h,d→s |
| C | Qc Qd / As Kh | Reversed A: W975909,L730541,T5854 |
| D | As Ah / Kc Kd | Distinct pair/pair representative, orbit12 |
| E | As Ks / Qh Jh | Distinct suited/suited representative, orbit24 |
| F | As Kh / Ah Ks | Self reversal, orbit12; W=L, no assumed T |

Canonical identities and orientation masks are in the census transcript. D/E/F
must not collapse into A's identity; distinct classes do not require unequal
equities. For all six, require W+L+T=N, exact integer equity/utility reconstruction,
recorded cards/canonical transformation/orientation/source/evaluator identities.

PROPOSED controls: maximum6 calls,115 s cooperative absolute deadline per matchup,
720 s total wall planning limit including at most690 s calculation and30 s
evidence work;256MiB scoped working data and1MiB retained transcript target.
Before owner authorization, specify how total wall, output and observed memory
are monitored in the existing environment without introducing a supervisor
framework. These are proposed acceptance limits, not existing hard enforcement.
If required resource evidence cannot be obtained, stop before launching.
Create durable attempt ledger and evidence identity before each invocation;
conservatively consume an attempted call even on failure. Retain complete/partial
status, exact command/config/SHA, WLT/N, elapsed and timing scope, memory scope,
control/error/consumption, source and output digests. Stop on first failure,
deadline, budget, unexpected identity or incomplete result. No automatic retry,
replacement matchup or reuse of old execution authorization.

Six samples can test invariance/orientation and inform cost variability; they
cannot certify every representative, full generation time or solver convergence.

## 16. Owner decisions and remaining gates

**Accepted now:** PE6.3 implementation/evidence and scoped ADR-0007 criteria.
**PROPOSED:** ADR-0008 exact canonical WLT source approach, candidate W,T payload,
ordered mapping/optional utility materialization, source integrity, staged work,
pilot and P3 budgets/tolerances. No final schema/API, evaluator replacement,
external data rights, full generation budget or training allowance is approved.

Required sequence: independent external feasibility review → explicit owner
architecture acceptance → scoped P2 implementation/design approvals → separately
authorized pilot → measured complete-generation decision/budget → reviewed complete
source/integration → separately authorized complete P3 general verification →
lookup/iteration evidence and predeclared candidate budget approval → genuine
candidate experiments → PE6.5 comparison → PE6.6 acceptance. Source correctness,
generation throughput, resource observability, genuine identity integration,
complete dense-response behavior, long-run arithmetic/convergence and production
applicability remain unresolved. No promising projection closes those gates.

## 17. Review and lightweight verification

Fresh-context mathematical/architectural review (`pe64p1_fresh_review`,2026-12-10)
completed with **0 Critical / 0 Important / 0 Minor** findings. The reviewer used
independent calculations and targeted source inspection, with no edits, additional
census or engine workloads. This internal review does not replace external
ChatGPT feasibility review or owner acceptance.

| Task§34 review criteria | Review result |
|---|---|
| 1–4 Baseline, decisions, counts, denominator | Confirmed local HEAD/branch and owner records; independently derived counts. Remote PR/CI assessed from retained evidence, not refetched by reviewer. |
| 5–9 Symmetries, group, multiplicities, self reversal | Board bijections valid; independent Burnside/histogram sums agree; no fabricated T. |
| 10–13 Identity, strategy boundary, census and independent proof | Actual encoding/order preserved;2652 identities unchanged; program/transcript and budget accounting inspected without rerun. |
| 14–19 Arithmetic, projections, storage, integrity, scaling, numerical bounds | Independently checked calculations and existing quotient/remainder conversion; payload/memory distinction and uncertainty limitations retained. |
| 20–23 Lookup/traversal, alternatives, missing evidence, decomposition | Correct distinctions; staged proposals remain gated. P3 rational values and5D accounting independently confirmed; gamma proposal approximately0.00001443622 chip. |
| 24–27 No genuine calculation, protected files, ADR status, no subsequent task | Structural source contains no forbidden workload; protected diff empty; ADR-0008 PROPOSED; P2 not started. |

Explicit remaining dependencies confirmed by review: P3's proposed operation
envelope needs implementation-specific review; genuine immutable source binding
is not implemented; future resource observability/control needs approval.

Only documentation changes are intended. Final checks: `git diff --check`, status,
protected-path diff, ADR-0007 mathematical-body preservation and documentation
links/approval consistency. No ordinary suite, ignored workload, board enumeration,
evaluator, equity/range calculation, solver trajectory or full response has run.
No production canonicalizer/provider/cache, schema or capacity change is implemented.
No stage/commit/push/merge/deploy. P2 has not started.

Executed lightweight checks: `git diff --check` exit0; protected diff for
`src`, `tests`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.github` and
`.gitignore` empty; ADR-0007 body from `## Context and supported scope` unchanged
after line-ending normalization; changed-document local Markdown links all resolve.
Git reported user-global ignore access and LF/CRLF warnings; no configuration,
permissions or environment changes were made and no alternative was investigated.

Final intended Git status (no staged files):

```text
 M AGENTS.md
 M README.md
 M docs/decisions/ADR-0007-solver-quality-acceptance.md
 M docs/decisions/README.md
 M docs/reviews/pe6-3-quality-metrics.md
?? docs/decisions/ADR-0008-genuine-payoff-source.md
?? docs/reviews/pe6-4-p1-payoff-feasibility.md
```

Temporary analysis source/binary/transcript remain only under ignored `target/`;
the report retains source and output for review. These are not engine artifacts
or a production implementation. No incomplete result is being hidden.

Recommendation: **PE6.4-P1 — READY FOR INDEPENDENT FEASIBILITY REVIEW**.
Stop for external review and explicit owner decisions; ADR-0008 remains PROPOSED.

## Appendix A — Exact temporary structural analysis source

The following source preserves the executed analysis, not a production component.
Re-execution is not authorized by this record. Hash above refers to original
file bytes; Markdown extraction may normalize line endings.

```rust
// PE6.4-P1 TEMPORARY STRUCTURAL ANALYSIS ONLY. No engine imports, boards or payoffs.
use std::time::Instant;
const H:usize=1326;
const D:u64=1_624_350;
const MAX_APPS:u64=160_000_000;
fn combo_id(a:u8,b:u8,ids:&[[u16;52];52])->usize {ids[a.min(b) as usize][a.max(b) as usize] as usize}
fn orbit(i:usize,j:usize,hands:&[[u8;2]],ids:&[[u16;52];52],maps:&[[u8;52];24],apps:&mut u64)->(Vec<usize>,Vec<usize>) {
    let mut suit=Vec::with_capacity(24);let mut both=Vec::with_capacity(48);
    for map in maps {
        let [a,b]=hands[i];let [c,d]=hands[j];
        let x=combo_id(map[a as usize],map[b as usize],ids);
        let y=combo_id(map[c as usize],map[d as usize],ids);
        *apps+=2;assert!(*apps<=MAX_APPS,"transformation limit");
        suit.push(x*H+y);both.push(x*H+y);both.push(y*H+x);
    }
    suit.sort_unstable();suit.dedup();both.sort_unstable();both.dedup();(suit,both)
}
fn card(s:&str)->u8 {let b=s.as_bytes();(b"23456789TJQKA".iter().position(|&x|x==b[0]).unwrap()*4+b"cdhs".iter().position(|&x|x==b[1]).unwrap()) as u8}
fn main() {
    let start=Instant::now();
    let mut hands=Vec::with_capacity(H);let mut masks=Vec::with_capacity(H);
    let mut ids=[[u16::MAX;52];52];
    for a in 0u8..51 {for b in a+1..52 {ids[a as usize][b as usize]=hands.len() as u16;hands.push([a,b]);masks.push((1u64<<a)|(1u64<<b));}}
    assert_eq!(hands.len(),H);
    let mut maps=[[0u8;52];24];let mut perm_count=0;
    for a in 0u8..4 {for b in 0u8..4 {for c in 0u8..4 {for d in 0u8..4 {
        let p=[a,b,c,d];if (0..4).any(|i|(i+1..4).any(|j|p[i]==p[j])) {continue;}
        for id in 0..52 {maps[perm_count][id]=(id/4*4) as u8+p[id%4];}
        perm_count+=1;
    }}}}
    assert_eq!(perm_count,24);
    let mut visited=vec![false;H*H];
    let scoped_bytes=visited.capacity()*std::mem::size_of::<bool>()+hands.capacity()*2+masks.capacity()*8
        +std::mem::size_of_val(&ids)+std::mem::size_of_val(&maps)+24*std::mem::size_of::<usize>()
        +48*std::mem::size_of::<usize>()+3*49*std::mem::size_of::<u64>()+4096;
    assert!(scoped_bytes<=256*1024*1024,"working-data cap");
    let mut hist=[0u64;49];let mut suit_hist=[0u64;49];let mut self_hist=[0u64;49];
    let mut deals=0u64;let mut reps=0u64;let mut covered=0u64;let mut apps=0u64;let mut suit_classes=0u64;let mut self_count=0u64;
    for i in 0..H {for j in 0..H {
        if j%256==0 {assert!(start.elapsed().as_secs_f64()<120.0,"wall-time cap; no retry");}
        if masks[i]&masks[j]!=0 {continue;}
        deals+=1;assert!(deals<=D,"deal-pass cap");
        if visited[i*H+j] {continue;}
        let (suit,both)=orbit(i,j,&hands,&ids,&maps,&mut apps);
        assert_eq!(both[0],i*H+j,"first discovery is canonical");
        assert_eq!(48%both.len(),0);assert_eq!(24%suit.len(),0);
        let self_reverse=suit.binary_search(&(j*H+i)).is_ok();
        assert_eq!(both.len(),suit.len()*if self_reverse {1} else {2});
        for &key in &both {
            let x=key/H;let y=key%H;assert!(masks[x]&masks[y]==0);
            assert!(!visited[key],"orbit overlap");visited[key]=true;covered+=1;
        }
        hist[both.len()]+=1;let count=if self_reverse {1} else {2};
        suit_hist[suit.len()]+=count;suit_classes+=count;reps+=1;
        if self_reverse {self_count+=1;self_hist[both.len()]+=1;}
    }}
    assert_eq!(deals,D);assert_eq!(covered,D);
    assert_eq!(hist.iter().enumerate().map(|(s,n)|s as u64*n).sum::<u64>(),D);
    assert_eq!(suit_hist.iter().enumerate().map(|(s,n)|s as u64*n).sum::<u64>(),D);
    println!("complete=true passes=1 deals={deals} covered={covered} representatives={reps} suit_classes={suit_classes} self_reversing={self_count}");
    for (name,h) in [("combined",hist),("suit_only",suit_hist),("self_reversing",self_hist)] {
        println!("{name} {:?}",h.iter().enumerate().filter(|(_,n)|**n>0).collect::<Vec<_>>());
    }
    for (name,a,b,c,d) in [
        ("historical_B","As","Kh","Qc","Qd"),("equivalent_B","Ac","Kd","Qh","Qs"),
        ("reversed_B","Qc","Qd","As","Kh"),("pair_pair","As","Ah","Kc","Kd"),
        ("suited_suited","As","Ks","Qh","Jh"),("self_reverse","As","Kh","Ah","Ks")
    ] {
        let i=combo_id(card(a),card(b),&ids);let j=combo_id(card(c),card(d),&ids);
        assert_eq!(masks[i]&masks[j],0);
        let (_,both)=orbit(i,j,&hands,&ids,&maps,&mut apps);let canonical=both[0];
        let mut orientation_mask=0u8;
        for map in &maps {
            let x=combo_id(map[card(a) as usize],map[card(b) as usize],&ids);
            let y=combo_id(map[card(c) as usize],map[card(d) as usize],&ids);
            apps+=2;assert!(apps<=MAX_APPS);
            if x*H+y==canonical {orientation_mask|=1;}if y*H+x==canonical {orientation_mask|=2;}
        }
        println!("{name} key={canonical} canonical_cards={:?}/{:?} orientations={orientation_mask} orbit={}",hands[canonical/H],hands[canonical%H],both.len());
    }
    assert!(start.elapsed().as_secs_f64()<120.0,"wall-time cap; no retry");
    println!("applications={apps} elapsed_seconds={:.9} scoped_working_bytes_upper={scoped_bytes} boards=0 evaluators=0 equity=0 payoff=0",start.elapsed().as_secs_f64());
}

```

## Explicit P1 owner acceptance and scoped ADR-0008 approval — 2026-12-10

The P2.1 request accepts P1 at537ee1245e6dc2b7e9b220c1bacd5e02c9c56c3c after
external ChatGPT review0 Critical /0 Important /0 Minor, successful CI #73
(run48527017720) on both existing platforms and ordinary baseline280/0/3.
It approves the scoped exact canonical payoff architecture listed in ADR-0008's
current approval addendum. Historical PROPOSED/pending labels above describe the
P1 preparation state. Only P2.1 structural mapping/catalog is newly authorized;
its focused design is approved by the explicit owner reply under task§39. No outcome records,
provider/storage contract, genuine calculation, solver workload or P2.2 execution
is authorized. See [P2.1 design](pe6-4-p2-1-canonical-matchup-mapping.md).
