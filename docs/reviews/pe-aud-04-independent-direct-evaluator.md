# PE-AUD-04 — Independent direct seven-card evaluator verification

Date: 2026-12-12. **READY FOR INDEPENDENT REVIEW; owner acceptance pending.**
The owner explicitly approved this written design and bounded implementation.

## Authority and verified baseline

The owner accepts PE-AUD-03 and closes AUD-04 within independently verified Kuhn
research scope. Accepted NashConv/exploitability are 0.004635572629949125 /
0.0023177863149745626 at T=10000, with the 0.01 toy exploitability threshold.
Genuine Hold'em solver acceptance remains outstanding. PE-AUD-04 authorizes only
the targeted test-only AUD-05 verification described here.

Starting HEAD `ddf2d00e9e72c438831cdada9938006f68031d9e`, branch
`feature/pe6-independent-verification`, initial tree clean. PR #9 is open/unmerged
at that head. CI #91, run48894891693, succeeded: retrieved jobs150370704211 and
150370704639 each contain 27 result blocks, **329/0/6**, and successful formatting,
Clippy and compilation. Their PR checkout is merge
`907307256776190c7217d3915041ae610ece09f2`. At initial preflight, no new Rust
workload had run; actual subsequent local verification is recorded below.

## Existing coverage and exact remaining gap

Preserve A's 256 goldens, 65,536 direct/subset comparisons, 28,672 metamorphic
cases and 2,002 restricted-subspace cases; mandatory 2,598,960-hand five-card
census; B1's historical rank-only speedup20.489677078x; B2's six complete paired
W/L/T matches and14.123631122x aggregate speedup; and C's accepted adoption.
These historical experiments will not be repeated. The ordinary unchanged
correctness tests remain mandatory.

Source inspection confirms A compares full private ranks against `evaluate_best`.
`tests/evaluator_differential.rs` connects the structurally independent oracle to
the public subset path; `tests/equity_differential.rs` likewise uses that path for
its bounded showdown helper. Neither directly checks the adopted evaluator against
the independent oracle. This task joins those boundaries without changing either.

Production `exact_equity` selects `evaluate_seven_direct`, a crate-private alias
of `evaluator::direct_seven::evaluate_seven`. The added unit test calls that SAME
alias; no copied evaluator or public endpoint. Starting Git blob identities:

| Source | Git blob at accepted HEAD |
| --- | --- |
| src/evaluator/direct_seven.rs | 5f078ca147b55178fc1bdadad8af75a8ba35d0c1 |
| src/evaluator.rs | e9c7ca042f64e121d1998a627a31c97a250bc3b1 |
| src/equity.rs | bf9705ec68a973149cdc5b1f1a1a7ea67f3e75f8 |
| tests/support/reference_evaluator.rs | af98a2e9cd36bad22fc7082c9e6b9ce08d4b267e |

## Proposed narrow arrangement and assertions

Add one child module, `src/evaluator/direct_seven/tests/independent.rs`, declared
from existing `tests.rs`. Import the unchanged oracle using a relative `#[path]`.
Because its shared import names `study_poker_engine::cards::Card`, add only
`#[cfg(test)] extern crate self as study_poker_engine;` at the library root.
That test-only alias supports the original oracle source without import rewrites,
ranking changes, a duplicate oracle or a production API. Descendant unit tests can
already inspect private ancestor HandRank fields; visibility remains unchanged.

Use a mechanical adapter from OracleRank(category0..8,variable significance ranks)
to private HandRank: explicit category mapping, expected lengths
`[5,4,3,3,1,5,2,2,1]`, copy the ranks into a zeroed five-element key. The adapter
does no card inspection/ranking. Nine literal adapter checks precede evaluations.

For every hand, validate exactly seven distinct Cards; count the direct attempt
before calling the production alias and count the oracle attempt before calling
unchanged `oracle_best`. Charge21 independent five-card evaluations per returned
seven-card oracle result (the unchanged oracle asserts its subset count).
Assert exact full HandRank equality, including category, all five key positions
and unused zero padding. Also compare the translated oracle rank against the
predeclared literal below. Save results for comparisons; do not rerank saved hands.
On failure, report the input, fixture/transform/category, expected/actual complete
rank and consumed counts. Investigate the boundary; a confirmed production ranking
defect stops this task before any algorithm correction.

An integration-only approach cannot inspect the private key or direct function
without widening production interfaces. Copying either evaluator would weaken
identity/independence. The private child with a test-only crate alias is preferred.

## Declared base corpus — no result-based selection

All keys below have five entries; category is the ID prefix: H=HighCard,
P=OnePair, T=TwoPair, R=Trips, S=Straight, F=Flush, B=FullHouse, Q=Quads,
Z=StraightFlush. These are independently reasoned literal expectations, not
measured oracle/direct results. Six unique base hands per category except eight
flush hands: **56 unique base hands**. No random selection or agreement filtering.

| ID | Seven cards | Expected key |
| --- | --- | --- |
| H0 | As Kd 9c 6s 4h 3d 2c | [14,13,9,6,4] |
| H1 | Ks Qd 9c 6s 4h 3d 2c | [13,12,9,6,4] |
| H2 | As Qd 9c 6s 4h 3d 2c | [14,12,9,6,4] |
| H3 | As Kd Tc 6s 4h 3d 2c | [14,13,10,6,4] |
| H4 | As Kd 9c 7s 4h 3d 2c | [14,13,9,7,4] |
| H5 | As Kd 9c 6s 5h 3d 2c | [14,13,9,6,5] |
| P0 | Qc Qd As 9h 6c 3d 2s | [12,14,9,6,0] |
| P1 | Jc Jd As 9h 6c 3d 2s | [11,14,9,6,0] |
| P2 | Qc Qd Ks 9h 6c 3d 2s | [12,13,9,6,0] |
| P3 | Qc Qd As Th 6c 3d 2s | [12,14,10,6,0] |
| P4 | Qc Qd As 9h 7c 3d 2s | [12,14,9,7,0] |
| P5 | 2h 4c 6s 9d Ah Qs Qh | [12,14,9,6,0] |
| T0 | Ac Ad Kc Kd Qs 3h 2c | [14,13,12,0,0] |
| T1 | Kc Kd Qc Qd As 3h 2c | [13,12,14,0,0] |
| T2 | Ac Ad Qc Qd Ks 3h 2c | [14,12,13,0,0] |
| T3 | Ac Ad Kc Kd Js 3h 2c | [14,13,11,0,0] |
| T4 | Ac Ad Kc Kd Qc Qd 2s | [14,13,12,0,0] |
| T5 | Qc Qd 4c 4d 2s 2h 3c | [12,4,3,0,0] |
| R0 | Qc Qd Qh As 9c 3d 2s | [12,14,9,0,0] |
| R1 | Jc Jd Jh As 9c 3d 2s | [11,14,9,0,0] |
| R2 | Qc Qd Qh Ks 9c 3d 2s | [12,13,9,0,0] |
| R3 | Qc Qd Qh As Tc 3d 2s | [12,14,10,0,0] |
| R4 | 2c 2d 2h As Ks 9d 4s | [2,14,13,0,0] |
| R5 | 2s 3d 9h Ac Qs Qc Qd | [12,14,9,0,0] |
| S0 | As 2d 3c 4h 5s 9d Jh | [5,0,0,0,0] |
| S1 | As 2d 3c 4h 5s 6d Jh | [6,0,0,0,0] |
| S2 | 2s 3d 4c 5h 6s 7d 8c | [8,0,0,0,0] |
| S3 | 8s 9d Tc Jh Qs Kd Ac | [14,0,0,0,0] |
| S4 | Ts Jd Qc Kh As 2d 3c | [14,0,0,0,0] |
| S5 | 3s 4d 5c 6h 7s 9d Ah | [7,0,0,0,0] |
| F0 | Ah Kh 9h 6h 4h 3h 2h | [14,13,9,6,4] |
| F1 | Kh Qh 9h 6h 4h 3h 2h | [13,12,9,6,4] |
| F2 | Ah Qh 9h 6h 4h 3h 2h | [14,12,9,6,4] |
| F3 | Ah Kh Th 6h 4h 3h 2h | [14,13,10,6,4] |
| F4 | Ah Kh 9h 7h 4h 3h 2h | [14,13,9,7,4] |
| F5 | Ah Kh 9h 6h 5h 2c 3d | [14,13,9,6,5] |
| F6 | Ah Kh 9h 6h 4h 3h 2c | [14,13,9,6,4] |
| F7 | Ah 2h 3h 4h 9h 5c Ks | [14,9,4,3,2] |
| B0 | Ac Ad Ah Kc Kd 2s 3h | [14,13,0,0,0] |
| B1 | Kc Kd Kh Ac Ad 2s 3h | [13,14,0,0,0] |
| B2 | Ac Ad Ah Qc Qd 2s 3h | [14,12,0,0,0] |
| B3 | Ac Ad Ah Kc Kd Kh 2s | [14,13,0,0,0] |
| B4 | Qc Qd Qh 9c 9d 4s 4h | [12,9,0,0,0] |
| B5 | 2c 2d 2h Ac Ad Kh Ks | [2,14,0,0,0] |
| Q0 | 9c 9d 9h 9s As Kd Qc | [9,14,0,0,0] |
| Q1 | 8c 8d 8h 8s As Kd Qc | [8,14,0,0,0] |
| Q2 | 9c 9d 9h 9s Ks Qd Jc | [9,13,0,0,0] |
| Q3 | Ac Ad Ah As 2s 3d 4c | [14,4,0,0,0] |
| Q4 | 2c 2d 2h 2s Ac Kd Qh | [2,14,0,0,0] |
| Q5 | 3c 4d Kh Ac Ad Ah As | [14,13,0,0,0] |
| Z0 | As 2s 3s 4s 5s 9d Jh | [5,0,0,0,0] |
| Z1 | As 2s 3s 4s 5s 6s Jh | [6,0,0,0,0] |
| Z2 | 2h 3h 4h 5h 6h 7h 8h | [8,0,0,0,0] |
| Z3 | 8c 9c Tc Jc Qc Kc Ac | [14,0,0,0,0] |
| Z4 | Th Jh Qh Kh Ah 2c 3d | [14,0,0,0,0] |
| Z5 | 2c 3d 4h 5h 6h 7h 8h | [8,0,0,0,0] |

Wheel/higher and overlapping sequences: S0–S3, Z0–Z3. Six/seven suited cards:
F6/F0, Z1/Z2. Off-suit straight versus flush: F7. Flush top-five choice: F0/F6.
Double trips and trips/two-pairs: B3–B5. Three pairs with discarded-pair kicker:
T4; single kicker outranking discarded pair: T5. Competing quad kickers: Q0/Q3.
Noninitial strongest five: P5, R5, Q5, Z5. H/P/T/R/F comparisons below distinguish
close kickers, and ties arise from distinct valid arrangements.

## Transformations, comparisons and proposed workload

Select H0,H5,P0,P5,T4,T5,R0,R5,S0,S2,F0,F7,B3,B4,Q0,Q3,Z0,Z2.
For EACH selected base, separately reverse card order, rotate left by two and
apply bijection c→d→h→s→c to the original. All54 transformed inputs must again
validate seven distinct Cards and match both their own oracle and saved base rank.
Reversal/rotation repeat physical hands: count those evaluations explicitly.

Cached within-category comparisons (47 pair cases; `>` or `=` is literal):

```text
H0>H1 H0>H2 H3>H0 H4>H0 H5>H0
P0>P1 P0>P2 P3>P0 P4>P0 P0=P5
T0>T1 T0>T2 T0>T3 T0=T4 T0>T5
R0>R1 R0>R2 R3>R0 R0>R4 R0=R5
S1>S0 S2>S1 S3>S2 S3=S4 S2>S5
F0>F1 F0>F2 F3>F0 F4>F0 F5>F0 F0=F6 F0>F7
B0>B1 B0>B2 B0=B3 B4>B5 B0>B4
Q0>Q1 Q0>Q2 Q3>Q0 Q0>Q4 Q5>Q3
Z1>Z0 Z2>Z1 Z3>Z2 Z3=Z4 Z2=Z5
```

Add eight category-order pairs H0<P0<T0<R0<S0<F0<B0<Q0<Z0, total55 pair cases.
Compare direct and OracleRank ordering independently with each literal relation:
110 ordering/equality judgments, no extra evaluator calls.

Per complete added-test pass: **110 direct attempts,110 oracle_best attempts,
2,310 independent five-card subsets,110 direct/oracle full-rank comparisons,
110 oracle/literal rank comparisons and108 transformed/base rank equalities**.
Predicted category counts from literals:12 each except Flush14 (total110).
Read-only parsing of this manifest confirms56 distinct base card sets,54 valid
seven-distinct-card transformations and74 distinct physical card sets overall;
36 order transformations repeat physical sets. This validates documentation
structure only, not a poker rank or an actual oracle/category result.
Report actual oracle-established counts, unique physical-hand counts, attempts,
returns and mismatches separately. Enforce the owner's4096/4096 per-pass ceiling;
this plan uses only110 of each. The existing suite's other work is not charged
as newly added corpus work, and no old evidence allowance is reopened.

## Proposed execution and change scope

1. After design approval, write the focused implementation plan here and execute
   inline. Add literal adapter assertions first; an unimplemented adapter RED
   stops before any ranking calls. Then add the mechanical adapter/test runner.
2. One focused complete comparison pass; report actual counts and mismatches.
   Any routine correction/recheck remains counted. Stop for a production defect.
3. One established ordinary suite including unchanged A correctness and mandatory
   census; fmt, Clippy, compilation and Git checks. New unit test is included by
   existing `--lib`; no CI edit or new test target needed.
4. One fresh focused independent implementation/evidence review; reconcile this
   record, status and AUD-05 disposition, then stop for owner review.

Expected six paths: `src/lib.rs` (test-only alias),
`src/evaluator/direct_seven/tests.rs` (child declaration), new
`src/evaluator/direct_seven/tests/independent.rs`, `PROJECT_STATUS.md`,
`docs/plans/audit-remediation.md` and this record. Approved production algorithms,
shared oracle source, interfaces, dependencies, toolchain and CI stay unchanged.
No full seven-card census, benchmarks, genuine equity, solver experiments,
generator validation/scaling/generation, security/environment work or Git
publication. A targeted corpus cannot establish exhaustive correctness or genuine
generation certification. At design preparation, results/review were pending;
the subsequent implementation and actual verification are recorded below.

Historical preparation verification: `git diff --check` passed; HEAD/branch unchanged, index
empty. Only PROJECT_STATUS and the remediation register are modified, plus this
new record. No tests, builds, benchmarks, evaluator calls or other Rust workloads
ran. Existing Git LF/CRLF and external-ignore permission notices require no
configuration change. Written-design approval was requested under the Superpowers
brainstorming gate and subsequently granted explicitly before implementation.

## Implementation plan and ledger

Using Superpowers writing-plans/executing-plans inline in the requested existing
feature checkout. This record contains the approved specification and plan.
Goal: exact independent full-rank verification of the adopted function, without
altering poker algorithms. Architecture/stack: private Rust unit-test child,
unchanged oracle imported by path, cfg(test) self-alias only at crate root.
Review focus: accidental subset-path selection, wrong category/arity mapping,
nonzero padding, omitted final kickers and hidden repeated evaluations.
Interfaces: `translate(&OracleRank)->HandRank`; a counted runner evaluates each
declared input once and retains base direct/oracle ranks for saved comparisons.

- [x] Add the test-only import arrangement and nine literal adapter assertions;
  run `cargo test --locked --lib aud04_independent_stratified_full_ranks -- --nocapture`
  for expected unimplemented-adapter RED with zero ranking calls.
- [x] Implement only the adapter and the declared56+54 runner; validate counters,
  literal category/key coverage and55 cached pair relations; focused GREEN.
- [x] Run the AGENTS ordinary selection once, preserving all existing coverage;
  fmt, Clippy, compilation and Git checks.
- [x] Obtain one fresh focused independent source/evidence review and reconcile
  actual results/status/AUD-05 recommendation. No Git publication.

### Actual focused evidence

Both focused invocations used the exact command in the plan. RED exited101,
0 passed/1 failed at the explicit unimplemented adapter, before any ranking call
(direct0/oracle0/subsets0). The shared oracle import compiled successfully; its
initial unused-function warnings disappeared once the runner used `oracle_best`.
After the mechanical adapter and declared runner were added, the first GREEN
invocation exited0,1 passed/0 failed, in0.03s. No mismatch or fixture correction.
Redirected PowerShell native-stderr annotations are not Cargo failures; actual
exit codes and test summaries are retained in `target/pe-aud-04-red.txt` and
`target/pe-aud-04-green.txt` (disposable ignored transcripts).

| Final category | Unique base hands | Evaluations including transformations |
| --- | ---: | ---: |
| High card | 6 | 12 |
| One pair | 6 | 12 |
| Two pair | 6 | 12 |
| Three of a kind | 6 | 12 |
| Straight | 6 | 12 |
| Flush | 8 | 14 |
| Full house | 6 | 12 |
| Four of a kind | 6 | 12 |
| Straight flush | 6 | 12 |
| **Total** | **56** | **110** |

These are actual independent-oracle categories, checked against the declared
literals. Actual transformed evaluations54, distinct physical sets74;36 card-order
transformations repeat physical sets and are counted. Each pass returned110 direct
and110 independent seven-card ranks, **2,310 completed independent five-card
evaluations**,110 complete direct/oracle rank matches,110 oracle/literal matches,
108 transformed/base equalities and110 cached ordering judgments over55 pairs
(8 less,8 equal,39 greater). **Mismatches:0.** The nine adapter-only literal
representation checks precede corpus work and make no evaluator calls.
Both meaningful tie-break entries and every unused zero slot are compared exactly.

Counters reserve21 subset operations before an oracle invocation, retaining a
conservative charge on an unexpected panic, and mark21 completed only after the
unchanged oracle returns with its own subset-count assertion. In this complete
pass reservations and actual completions are both2,310; no unknown work occurred.

No production algorithm or shared oracle edits: the root alias exists only under
cfg(test); the existing evaluator test file changes only by its new child module
declaration. `exact_equity` and this unit test select the same existing alias.
Formatting, Clippy (`--all-targets --locked -- -D warnings`), compilation
(`check --all-targets --locked`) and `git diff --check` passed, exit0.
### Ordinary verification and actual cumulative work

One complete ordinary invocation exited0: **330 passed /0 failed /6 intentionally
ignored**,27 successful target result blocks, including the mandatory2,598,960-hand
five-card census and unchanged A correctness coverage. One new unit test explains
the increase from329; no new target or CI selection change. Exact command:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator -- --nocapture
```

The ordinary new-corpus evidence line is identical to the focused GREEN line;
all counts/category coverage in the table were observed twice. Actual added work
across RED/focused/ordinary: **220 direct attempts/returns,220 oracle_best attempts/
returns,4,620 independent five-card evaluations,220 direct/oracle full-rank matches,
220 oracle/literal matches,216 metamorphic equalities,220 ordering judgments**
(110 pair cases across two passes), zero mismatches. Each pass also completed nine
adapter-only representation checks; RED failed at its first adapter assertion
before any rank evaluations. No rerun or hidden deduplication. These counts exclude
unchanged ordinary suite work, which retains its existing limits/coverage.

Actual environment: existing Rust1.100.1 (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`),
`x86_64-pc-windows-msvc`, LLVM23.1.5, debug tests. No configuration changes.
Static command evidence (implementer-observed tool output, source unchanged since):

```text
cargo fmt --all -- --check
[no output; exit 0]
cargo clippy --all-targets --locked -- -D warnings
Checking study-poker-engine v0.1.0 (C:\Arthur\Repos\Poker\the-study-poker-engine)
Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.43s
[exit 0]
cargo check --all-targets --locked
Checking study-poker-engine v0.1.0 (C:\Arthur\Repos\Poker\the-study-poker-engine)
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.62s
[exit 0]
git diff --check
[exit 0; existing LF/CRLF notices only]
```

Ordinary transcript: disposable ignored `target/pe-aud-04-ordinary.txt`. This
repository record retains the corpus, source identities, commands, counts and
substantive results; no external artifact backup/recoverability is claimed.
CI #91 remains accepted baseline evidence only; no new remote run was triggered.

### Review, limitations and disposition

One fresh focused independent source/evidence review completed with
**0 Critical /0 Important /0 Minor unresolved findings**. The reviewer inspected
actual production/test source, approved manifest, protected-file diffs and RED/
GREEN/ordinary transcripts, independently summing all27 ordinary result blocks.
Static exits were reviewed as implementer-observed evidence. The reviewer ran no
tests/builds/hashes/mathematical workloads, made no edits and did not delegate.
One minor current/historical wording inconsistency in this record was corrected
and read back; no source finding or deferred minor remains.
Retain the accepted independence limitation: both direct evaluator and oracle use
rank masks for straights, although there is no shared ranking helper and the
oracle's subset enumeration/multiplicity logic differs. Literal wheel/overlap
expectations and the retained subset reference mitigate this common-mode risk;
they do not prove exhaustive seven-card correctness. This is110 targeted input
evaluations per pass, not the133,784,560-hand census or complete rank-state proof.

The remaining AUD-05 direct/independent-oracle gap is addressed within this corpus;
recommend scoped closure after explicit owner acceptance; it is not yet owner-accepted.
No production algorithm change, genuine equity, benchmark, new solver experiment,
generator validation/scaling/generation, production promotion or subsequent task.
Final Git inspection confirms unchanged HEAD/branch from the starting checkpoint.

Git read-back confirms exactly four modified tracked files (`src/lib.rs`,
`src/evaluator/direct_seven/tests.rs`, `PROJECT_STATUS.md`,
`docs/plans/audit-remediation.md`) and two new untracked files (the child test and
this record), empty index. Protected evaluator/equity/oracle/census/differential
sources, Cargo/dependencies and CI have no diff. Existing external user-ignore
permission and LF/CRLF notices were observed without configuration changes.
