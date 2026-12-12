# ADR-0006 — Vanilla CFR Mathematical Contract

Status: ACCEPTED — explicit product-owner approval, 2026-12-09
Date: 2026-12-09 (Asia/Yerevan)
Decision owner: Arthur Harutyunyan
Authorization: PE6.1 independent policy-value verification only; PE6.2 remains unauthorized

## Owner acceptance and PE5.2 record — 2026-12-09

Arthur Harutyunyan explicitly accepts ADR-0006 after independent ChatGPT review
(0 Critical, 0 Important, 0 Minor) and successful GitHub CI #64, run 48156362501.
The clean PE5.1 checkpoint is `a33ca26df03005c14365032425b1d34dc19757ac` on
`feature/pe5-vanilla-cfr`; PR #8 is open at that head. Accepted PE4, PE3 and CLI
ancestry is verified. This acceptance is recorded before PE5.2 implementation.
It supersedes historical PROPOSED/pending-approval statements in the preserved
mathematical body below. Only PE5.2 is authorized; PE5.3 requires separate approval.

Implementation sequence: independent binary-strategy/value fixtures RED then
GREEN; signed compensated regret/own-reach average and local candidate fixtures
RED then GREEN; ordinary regression/lint/build verification and fresh-context
implementation review. Use `src/cfr/mod.rs` and `tests/cfr.rs`, append only the
new test target to CI, and update this record, README, AGENTS and ADR index.
No dependencies, traversal, global iteration coordinator or workload execution.
Public state remains private/validated with read-only snapshots. The local count
is distinct from future global iteration count. Required increments must remain
in a checked two-component expansion or fail explicitly; no accuracy guarantee
for arbitrary solver workloads follows from bounded primitive fixtures.

### PE5.2 implementation and bounded verification

`cfr` exposes private validated `BinaryStrategy`, `CounterfactualEvaluation`,
`CumulativeRegrets`, `AverageAccumulator`, `AverageStrategy`, `LocalCfrState` and
`LocalUpdate`, plus `regret_match`, `CfrError` and `MAX_LOCAL_UPDATES`.
Action indices are the caller game's canonical order; no poker actions are
hard-coded. External pairs validate both strict finite [0,1] scalars and sum
within tau_p, then retain action 0 and derive action 1 as complement. Computed
ratios use independent validated components to retain tiny representable mass.

`CounterfactualEvaluation::new(strategy,Q)` computes V=sum(p*Q), r=Q-V without
any additional reach factor. Magnitude-ordered error-free TwoSum compensates
the two weighted terms; max-|Q| scaling rescues representable subnormal means
and exact cancellation when individual products underflow. Unsupported products,
ratios, nonfinite intermediates and normalization fail explicitly. The runtime
weighted-zero diagnostic scales by max-|Q|, allowing normalization error tau_p
and 16*EPS for the few rounded products/sum/subtractions; it is not a regret
accuracy or solver convergence budget. A RED near-equal-Q regression established
that scaling this diagnostic by the cancelling regrets incorrectly rejects valid
normal arithmetic. The value-scale correction passed GREEN without widening
approved fixture tolerances.

Signed R, raw A and D use private two-component expansions. Each addition is
decomposed with magnitude-ordered TwoSum; any nonzero third component returns
`LostRequiredIncrement`. Readouts round hi+lo and matching uses those readouts;
they do not expose the complete retained residual. Tests inspect the actual
residual: adding 1 to 2^100 retains lo=1, then cancelling 2^100 recovers 1.
Adding 2^-100 to the expansion 2^100+1 is explicitly rejected. Intermediate
overflow also fails conservatively rather than saturating. This representation
can reject updates before the structural count ceiling; it is not arbitrary
precision or a solver-wide accuracy guarantee. Negative regrets remain stored;
only matching takes positive parts, maximum-scales them and uses uniform fallback
when all positive parts are exactly zero. No floors or tolerance-based zeros.

`AverageAccumulator::accumulated` builds raw A+=own_reach*p and D+=own_reach,
validating the normalized candidate without replacing the raw numerator. D=0
returns `UndefinedAverage`. Zero own reach contributes no A/D but does not
suppress Q/regrets; zero Q retains signed R/current policy and still permits
positive-own-reach averaging. `LocalCfrState::candidate_update` returns a fully
validated immutable successor and used-policy/evaluation report. `try_update`
publishes only that successor after next-policy validation. Failures preserve
all R/A/D/current/count fields. Local count is checked at 2^53-1, not a global
solver T. Global frozen two-player traversal/publication is not implemented.

Observed TDD record: five primitive tests first failed at explicit unimplemented
operations, then passed. Six state/average integration fixtures and three private
representation/count tests first failed at their unimplemented operations, then
passed. The near-equal-Q regression separately failed with a typed range error,
then passed after the diagnosed scale correction. Additional boundary coverage
brings the final new coverage to 13 integration plus four private tests.

| Independent reference | Verified result |
|---|---|
| Fixed Q [-50,30], own reach 1 | t1: V=-10, r=R=[-40,40], next=[0,1], A=[.5,.5], D=1; t2: V=30, r=[-80,0], R=[-120,40], A=[.5,1.5], D=2, average=[.25,.75]. |
| Asymmetric [.25,.75], Q=[-4,8] | V=5, r=[-9,3], weighted sum=0; unweighted sum=-6 is valid. |
| Supplied section 8.2 HU snapshots | Both local steps' V/r/R/next/current average and exact counts agree with the literal k=1/1326 references; no deals/payoff matrix/traversal evaluated. |
| Own reaches .25/.75, policies [.8,.2]/[.2,.8] | A=[.35,.65], D=1, average=[.35,.65], not [.5,.5]. |
| Large/tiny matching | MAX:MAX/2 gives 2/3:1/3 in both orientations; equal MAX gives uniform. Normal/subnormal and below-tau positive regrets remain meaningful; [1,min-subnormal] retains both probabilities; [MAX,min-subnormal] fails explicitly. |
| Numerical failures | Invalid scalar/sum/reach/Q/R, subtraction/cumulative overflow, product/ratio underflow, lost residual increment and count ceiling reject without local publication. Private overflow/count seams avoid giant loops or unchecked public constructors. |

Probability/average comparisons retain tau_p=1e-12; exactly representable fixtures
use exact assertions. HU tests independently calculate section 9's B_Q, B_V and
B_r from rho=1/1326 (SB) or 1/(2*1326) (BB), S=1000 and gamma_n. Short cumulative
checks use sum(B_r)+gamma_(T-1)*sum(abs(reference r)); raw A/D checks use at most
eight-operation/conversion budgets, not a reused fixed chip tolerance.

Ordinary verification, with `--test cfr` appended to the unchanged approved
selection: **215 passed / 0 failed / 3 intentionally ignored, 17 targets**,
including the mandatory exhaustive evaluator census and all prior 198 passing
tests. `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D
warnings` and `cargo check --all-targets --locked` passed. Initial Clippy found
two test-style issues (default-field reassignment and an indexed comparison
loop); both were corrected and the strict checks rerun successfully. README,
AGENTS and CI selections are identical; CI changes only append the new target.
CI #64 success certifies the committed PE5.1 baseline, not these uncommitted
PE5.2 changes. Remote CI for PE5.2 remains unverified.

Fresh-context implementation review checked the actual diff/new source/tests
against all 34 requested criteria and independently rederived the reference
arithmetic: **0 Critical, 0 Important, 0 Minor findings**. The reviewer separately
ran the 13 integration and four private tests, all passing. Full ordinary and
lint/build results are primary-agent evidence, not a reviewer rerun. Historical
RED execution is primary-agent evidence. Bounded primitives establish neither
global atomic orchestration nor real-poker solver feasibility/accuracy.

PE5.2 is ready for external independent ChatGPT review and explicit owner
acceptance, not finally accepted. PE5.3 remains unauthorized and unstarted.
Accepted PE3/PE4 algorithms, CLI, dependencies, toolchain, product documents and
mathematical specification are unchanged. No genuine equity, Kuhn/HU solver,
ignored workload or payoff matrix ran. No staging, commit, push, merge or deploy.
Final diff/whitespace checks pass, including the new files; the accepted body
from section 1 onward is unchanged after line-ending normalization. Final Git
status contains six modified files (CI, AGENTS, README, this ADR, ADR index and
library exports) plus new `src/cfr/mod.rs` and `tests/cfr.rs`; the index is empty.
Existing nonfatal Git ignore-access and line-ending warnings required no
configuration change. PR #8 and HEAD remain at the accepted PE5.1 checkpoint.

## PE5.2 owner acceptance / PE5.3 preparation — 2026-12-09

Arthur Harutyunyan explicitly accepts PE5.2 after external ChatGPT review
(0 Critical, 0 Important, 0 Minor) and successful CI #65, run 48163254713.
Preflight verified clean `feature/pe5-vanilla-cfr` at
`1eb1d99ff8ac66e259f1051493c6da1ed67ef1ba`, matching open PR #8 and the CI head.
Accepted PE4, PE3 and CLI ancestry remains intact. This records acceptance before
implementation. PE5.3 only is authorized; PE5.4 remains unauthorized.
This dated record supersedes historical PE5.2 pending-acceptance and PE5.3
unauthorized statements above and in the preserved mathematical body below.

The approved design uses the finite Kuhn model in section 10, separate complete
profiles and direct terminal algebra, recursive frozen-profile traversal and
all-12-candidate publication through accepted LocalCfrState. No generic game
framework, new dependencies, or changes to the accepted CFR primitives.
Implementation sequence / verification ledger:

1. A: exact game/deal/accounting/observation fixtures RED, implement, GREEN.
2. B: complete-profile/direct-evaluator/equilibrium-family fixtures RED/GREEN.
3. C: full counterfactual aggregation and independently derived uniform table
   RED/GREEN; verify own/opponent reach and zero branches.
4. D: simultaneous global candidate publication, independent second iteration
   and late-failure atomicity fixtures RED/GREEN.
5. E: bounded cumulative checkpoints, numerical diagnostics, ordinary checks and
   fresh-context review. An accepted-accumulator failure blocks completion and
   requires a focused owner decision, not a representation change here.

Predeclared PE5.3 toy criteria, before any iterative experiment: exact tree and
accounting, independent first/second references, reach and atomicity fixtures;
one deterministic trajectory capped at 10,000 with cumulative checkpoints
1/2/10/100/1000/10000; finite normalized legal current/defined averages; identical
results from identical bounded starts in the same runtime; fully defined final
average and direct P1 value within 0.01 chips/hand of -1/18. One additional
equivalent focused independent trajectory and ordinary regression runs are
authorized. No unbounded loop, increased count or widened threshold. The 0.01
criterion is neither exploitability nor equilibrium/production acceptance.

### PE5.3 implementation / recurrence / atomicity

Stages A-D observed sequential RED/GREEN: three game/accounting/privacy tests;
complete-profile validation then direct evaluator; two traversal/reference/reach
tests; first/second global iteration and two private publication/count tests.
Stage E's incremental execution initially failed at the unimplemented advance
operation, then passed after implementing bounded calls to step. Further coverage
checks incomplete averages, typed underflow, and earlier-success/later-failure
publication. Final coverage is ten public integration plus four private tests.

`kuhn::{Rank,Player,Action,History,Deal,State,InformationSet,Observation,Profile}`
implements exactly the one-chip ante, one-chip bet J<Q<K model. Six ordered
distinct deals have conceptual chance 1/6. Legal decision histories are empty,
k,b,kb; terminals kk,bf,bc,kbf,kbc. All 30 terminal cases use exact i8 contribution,
pot, award and net-chip accounting. Observation/key contains actor, own rank and
exact public history only; the type itself fixes the single Kuhn rules identity.
Canonical key order is history empty/k/b/kb, then J/Q/K. Profile construction
requires all twelve unique validated BinaryStrategy values; no missing-key defaults.

`counterfactual_snapshot(&Profile)` returns all twelve aggregated Q/own/CF reaches
and whole-profile values. For each fixed deal the recursive P1 return is
`g(x)=sum_a sigma(a|I)*g(xa)`, with exact terminal chips converted to f64. At each
decision it records `(1/6)*reach_opponent(x)*g_i(xa)` for both forced actions,
negating P1 return for P2. Recursive returns contain continuation probabilities
only, not prefix/chance reach. Both branches recurse even when current probability
is zero. Exactly two hidden histories contribute to each information set. Their
Q terms and CF reach are compensated before one local update; common own reach
is checked equal and retained once, never summed over hidden ranks. Own reach is
one except P1/kb, whose prefix is that rank's opening Check probability.

`KuhnSolver::step` freezes all twelve current policies, traverses all deals, builds
all immutable LocalCfrState candidates and checks local/global counts. Only after
all succeed does it publish the state array and count under exclusive mutable
access. No new policy influences another candidate's traversal. Late injected
failure after eleven candidates, both at T=0 and after successful steps, preserves
all published state. Traversal underflow and inconsistent-count rejection are
also atomic. A private test-only seam verifies `advance_to(3)` publishes steps
1/2 and preserves them when step 3 fails; no whole-batch atomicity is claimed.
Failure diagnostics retain the original CfrError, information key and operation;
pure probes of accepted primitives locate a local failure without retrying a step.
`local`, `current_profile`, `average_profile`, `completed_iterations` and the
IterationReport provide compact read-only diagnostics. Incomplete average profile
is None; individual zero-denominator status remains UndefinedAverage.

`evaluate_profile` is independent of recursion, transitions and regret machinery:
five explicit terminal branch products per deal implement
`(1-x)*[(1-y)*d+y*((1-z)*(-1)+z*2d)] + x*[(1-w)+w*2d]`.
It reads both validated stored probability components, preserving internal tiny
mass rather than recomputing their complements. Whole P1 value sums per-deal/6;
P2 is its negative. All alpha=0,1/6,1/3 reference-family per-deal formulas and
P1/P2=-1/18,+1/18 pass. Check-only and opening-bet/fold literal profiles also pass.
This evaluator does not compute regrets or attest equilibrium of generated output.

### Independently derived complete first iteration

These rational entries were authored from the terminal tree before traversal
implementation; tests contain the literal tables, not saved production output.
Q,V,r below are in **units of 1/24 chip**. Each row's R equals r after this first
update. All frozen policies are [1/2,1/2]. Next/A pairs use canonical Check/Bet or
Fold/Call order. rho is total opponent-and-chance mass, not own reach.

| Actor/rank/history | rho | own | Q * 24 | V * 24 | r=R * 24 | next | A | D |
|---|---|---|---|---|---|---|---|---|
| P1/J/empty | 1/3 | 1 | [-10,-4] | -7 | [-3,3] | [0,1] | [1/2,1/2] | 1 |
| P1/Q/empty | 1/3 | 1 | [-2,4] | 1 | [-3,3] | [0,1] | [1/2,1/2] | 1 |
| P1/K/empty | 1/3 | 1 | [6,12] | 9 | [-3,3] | [0,1] | [1/2,1/2] | 1 |
| P2/J/k | 1/6 | 1 | [-4,-2] | -3 | [-1,1] | [0,1] | [1/2,1/2] | 1 |
| P2/Q/k | 1/6 | 1 | [0,2] | 1 | [-1,1] | [0,1] | [1/2,1/2] | 1 |
| P2/K/k | 1/6 | 1 | [4,6] | 5 | [-1,1] | [0,1] | [1/2,1/2] | 1 |
| P2/J/b | 1/6 | 1 | [-4,-8] | -6 | [2,-2] | [1,0] | [1/2,1/2] | 1 |
| P2/Q/b | 1/6 | 1 | [-4,0] | -2 | [-2,2] | [0,1] | [1/2,1/2] | 1 |
| P2/K/b | 1/6 | 1 | [-4,8] | 2 | [-6,6] | [0,1] | [1/2,1/2] | 1 |
| P1/J/kb | 1/6 | 1/2 | [-4,-8] | -6 | [2,-2] | [1,0] | [1/4,1/4] | 1/2 |
| P1/Q/kb | 1/6 | 1/2 | [-4,0] | -2 | [-2,2] | [0,1] | [1/4,1/4] | 1/2 |
| P1/K/kb | 1/6 | 1/2 | [-4,8] | 2 | [-6,6] | [0,1] | [1/4,1/4] | 1/2 |

Whole frozen-profile value is P1=1/8, P2=-1/8. All first averages are uniform.
The explicit anchors are P1/J/empty Q=[-5/12,-1/6], V=-7/24, r=[-1/8,1/8];
P1/J/kb Q=[-1/6,-1/3], V=-1/4, r=[1/12,-1/12], A=[1/4,1/4], D=1/2.
Their different own reaches do not reweight Q.

### Independently derived complete second iteration

Freeze first-iteration next policies from the table above. Q,r,R are again in
units of 1/24. Own reach is one for the first nine keys, zero for all P1/kb keys.
P2/k has zero CF reach; other rows have rho=1/3. V equals the Q entry chosen by
the frozen pure policy: [-16,-4,12,0,0,0,-8,0,16,-8,0,16]/24 in canonical order.

| Actor/rank/history | Q * 24 | r * 24 | cumulative R * 24 | next | cumulative A | D |
|---|---|---|---|---|---|---|
| P1/J/empty | [-8,-16] | [8,0] | [5,3] | [5/8,3/8] | [1/2,3/2] | 2 |
| P1/Q/empty | [0,-4] | [4,0] | [1,3] | [1/4,3/4] | [1/2,3/2] | 2 |
| P1/K/empty | [16,12] | [4,0] | [1,3] | [1/4,3/4] | [1/2,3/2] | 2 |
| P2/J/k | [0,0] | [0,0] | [-1,1] | [0,1] | [1/2,3/2] | 2 |
| P2/Q/k | [0,0] | [0,0] | [-1,1] | [0,1] | [1/2,3/2] | 2 |
| P2/K/k | [0,0] | [0,0] | [-1,1] | [0,1] | [1/2,3/2] | 2 |
| P2/J/b | [-8,-16] | [0,-8] | [2,-10] | [1,0] | [3/2,1/2] | 2 |
| P2/Q/b | [-8,0] | [-8,0] | [-10,2] | [0,1] | [1/2,3/2] | 2 |
| P2/K/b | [-8,16] | [-24,0] | [-30,6] | [0,1] | [1/2,3/2] | 2 |
| P1/J/kb | [-8,-16] | [0,-8] | [2,-10] | [1,0] | [1/4,1/4] | 1/2 |
| P1/Q/kb | [-8,0] | [-8,0] | [-10,2] | [0,1] | [1/4,1/4] | 1/2 |
| P1/K/kb | [-8,16] | [-24,0] | [-30,6] | [0,1] | [1/4,1/4] | 1/2 |

Every defined average is A/D, including still-uniform P1/kb; none is undefined
after the positive first step. The second frozen whole-profile per-deal values
are [-2,-2,1,-2,1,2], hence P1=-1/3 and P2=1/3. Tests verify this through both
independent direct algebra and recursive traversal. Reading a newly updated P1
or P2 policy instead would fail these literal Q/R/policy/average expectations.

### Applied numerical budgets and authorized checkpoint results

Terminal accounting and counters are exact integer assertions. For short fixtures
write u=EPSILON/2, gamma_n=n*u/(1-n*u). A Q path has at most three behavioral
factors, one 1/6 conversion and |utility|<=2; two hidden histories and continuation
reductions fit a conservative 32-rounding-operation absolute bound. Tests use
B_Q=2*gamma_32, B_V=B_Q+2*gamma_4, B_r=B_Q+B_V+4*u. Two-step cumulative R
uses 2*B_r+u*sum(abs(reference r)); A/D in the first two steps are binary-exact.
Direct five-terminal-branch evaluation uses 2*gamma_64 for products, input
conversion and short summation; normalization remains tau_p=1e-12. These apply
only to these short well-scaled fixtures, not arbitrary reaches, 10,000-step
cumulative accuracy or equilibrium quality. No HU budget is blindly reused.
Temporary short reductions compensate their few terms and reject detected lost
residual increments/nonfinite results; long-lived R/A/D use unchanged PE5.2
two-component accumulators. Tiny required weighted products are explicitly
rejected when unrepresentable. Both direct and traversal failure paths are tested.

The first authorized trajectory and ordinary regression trajectory both completed
the same six cumulative checkpoints with no numerical/accumulator failures.
All twelve current/average distributions were finite, legal and normalized at
each checkpoint; all local/global counts agreed, all averages were defined.
P2 values below are the exact floating-point negation of P1.

| Completed T | Independent average-profile P1 chips/hand | P2 | Absolute P1 error from -1/18 |
|---|---|---|---|
| 1 | 0.12500000000000006 | -0.12500000000000006 | 0.1805555555555556 |
| 2 | -0.03125 | 0.03125 | 0.024305555555555552 |
| 10 | -0.03519276118701564 | 0.03519276118701564 | 0.02036279436853991 |
| 100 | -0.05598721160991624 | 0.05598721160991624 | 0.0004316560543606851 |
| 1000 | -0.05555721950490655 | 0.05555721950490655 | 0.0000016639493509995607 |
| 10000 | -0.05554639582927179 | 0.05554639582927179 | 0.000009159726283763936 |

Checkpoint policy table: each cell is **current / average action-1 probability**
(Bet or Call); rounded display to ~9 decimals where needed. Complete pairs remain
available in validated API snapshots and test diagnostics. T=0 current is uniform
and average UndefinedAverage at all twelve keys. All checkpoint averages below
are Defined; the final full pairs are retained in the following table.

| Actor/rank/history | T=1 | T=2 | T=10 | T=100 | T=1000 | T=10000 |
|---|---|---|---|---|---|---|
| P1/J/empty | 1/.5 | .375/.75 | 0/.1875 | 0/.194222659 | 0/.201008671 | 0/.207754693 |
| P1/Q/empty | 1/.5 | .75/.75 | .125/.333333333 | 0/.034583333 | 0/.003458333 | 0/.000345833 |
| P1/K/empty | 1/.5 | .75/.75 | 1/.681541944 | 1/.550968831 | 1/.598472944 | 1/.612592836 |
| P2/J/k | 1/.5 | 1/.75 | 0/.3 | 0/.306497739 | 0/.327688834 | 0/.334544728 |
| P2/Q/k | 1/.5 | 1/.75 | 0/.377272727 | 0/.037727273 | 0/.003772727 | 0/.000377273 |
| P2/K/k | 1/.5 | 1/.75 | 1/.95 | 1/.995 | 1/.9995 | 1/.99995 |
| P2/J/b | 0/.5 | 0/.25 | 0/.05 | 0/.005 | 0/.0005 | 0/.00005 |
| P2/Q/b | 1/.5 | 1/.75 | 0/.892002002 | .739646775/.436273680 | .580597131/.368790307 | 1/.339284630 |
| P2/K/b | 1/.5 | 1/.75 | 1/.95 | 1/.995 | 1/.9995 | 1/.99995 |
| P1/J/kb | 0/.5 | 0/.5 | 0/.030769231 | 0/.003102594 | 0/.000312895 | 0/.000031556 |
| P1/Q/kb | 1/.5 | 1/.5 | .333333333/.9625 | 0/.626940499 | 0/.568028338 | .794001863/.550787175 |
| P1/K/kb | 1/.5 | 1/.5 | 1/.921496726 | 1/.994432458 | 1/.999377377 | 1/.999935468 |

### Final T=10000 current and average profiles

Pairs use canonical action order; these are research diagnostics, not production
strategy artifacts or observed-action recommendations.

| Actor/rank/history | Current pair | Average pair |
|---|---|---|
| P1/J/empty | [1,0] | [0.7922453071465055,0.2077546928534945] |
| P1/Q/empty | [1,0] | [0.9996541666666666,0.0003458333333333334] |
| P1/K/empty | [0,1] | [0.3874071644185106,0.6125928355814894] |
| P2/J/k | [1,0] | [0.6654552724682039,0.3345447275317961] |
| P2/Q/k | [1,0] | [0.9996227272727272,0.0003772727272727273] |
| P2/K/k | [0,1] | [0.00005,0.99995] |
| P2/J/b | [1,0] | [0.99995,0.00005] |
| P2/Q/b | [0,1] | [0.660715369632746,0.339284630367254] |
| P2/K/b | [0,1] | [0.00005,0.99995] |
| P1/J/kb | [1,0] | [0.9999684441172773,0.000031555882722795214] |
| P1/Q/kb | [0.205998137039235,0.7940018629607651] | [0.44921282501350646,0.5507871749864937] |
| P1/K/kb | [0,1] | [0.0000645315892325441,0.9999354684107674] |

Descriptively, J response calls and Q opening/post-check bets are small, K calls
are near one, P2/J post-check betting and P2/Q calling are near 1/3. P1 opening
K/J betting is about 2.95, and Q calling is near alpha+1/3 for alpha about .208.
No unique equilibrium-family member or monotonic checkpoint value error is
required. No best response or exploitability was implemented or measured.

All nine predeclared toy criteria passed: tree/accounts, independent first/second
tables, reach, atomicity, 10,000-step completion, legal distributions, deterministic
identical two-step starts and full independently reproduced checkpoints, defined
final average and final value error <=0.01.
The accepted two-component accumulator supported this trajectory unchanged;
no lost-required-increment, unsupported-range or overflow failure occurred in it.
Its finite-precision limitations remain; this is not a global accuracy proof.

Ordinary verification: **229 passed / 0 failed / 3 intentionally ignored**, 18
targets including evaluator census and all previous 215 passing tests. Formatting,
strict Clippy and all-target check passed. Initial Clippy requested derived Default
and iterator-based test comparisons; these style fixes passed the strict rerun.
CI adds only `--test kuhn`; platforms, matrix, shell, permissions, toolchain and
compiler checks are unchanged. README/AGENTS/CI selections remain identical.
Baseline CI #65 succeeded; remote CI for uncommitted PE5.3 changes is unverified.

Fresh-context implementation review inspected the actual source, tests, diff and
evidence against all forty requested criteria: **0 Critical, 0 Important, 0 Minor
implementation findings**. The reviewer independently rederived both complete
iteration tables using exact rational arithmetic and explicit terminal equations,
and separately ran all ten public Kuhn and four private tests. Its one additional
authorized cumulative trajectory reproduced all **78 checkpoint/strategy records
exactly** in the same build/runtime, including final value/error. The reviewer
also inspected and summed the primary ordinary transcript (229/0/3), but did not
independently rerun full regression/lint/build or refetch remote GitHub metadata.
Two stale ADR-index status statements were corrected to reflect PE5.2 acceptance
and PE5.3 authorization; no mathematical convention changed.

PE5.3 awaits external ChatGPT review and explicit owner acceptance. PE5.4 remains
unauthorized and unstarted. No accepted
PE3/PE4/CFR primitive, CLI, dependency, product document or mathematical body was
changed. No genuine equity, Hold'em solve, payoff matrix, ignored workload,
staging, commit, push, merge or deployment occurred.
Final checks confirm the accepted body from section 1 onward is unchanged after
line-ending normalization, all three ordinary selections agree, and diff/new-file
whitespace checks pass. Git status has six modified files (CI, AGENTS, README,
ADR-0006, ADR index and library exports), five new `src/kuhn` source files and
new `tests/kuhn.rs`; the index is empty. Existing nonfatal Git ignore-access and
line-ending warnings required no configuration change. No unrelated source files
or approved product documents changed.

## PE5.3 owner acceptance / PE5.4 implementation ledger — 2026-12-09

Arthur Harutyunyan accepts PE5.3 following external review (0/0/0), successful
CI #66 (48175928634) and the approved 10,000-step Kuhn trajectory. Preflight
verified clean feature/pe5-vanilla-cfr at
49be1983a1d2b8f80f27215121f657c94c774f2e, matching open PR #8 and CI; accepted
PE3/CLI/PE4/PE5.1/PE5.2 ancestry is intact. Acceptance is recorded before code.
Only PE5.4 is authorized; PE5.5 remains unauthorized. This supersedes historical
pending-acceptance/unauthorized statements, preserving the mathematical body.

Implementation plan: A validated canonical 2652-key layout, complete profiles
and cumulative budgets; B general supplied-payoff traversal with q-or-c request
requirements and bounded selected-hand comparisons; C explicit constant/card-group
reference models with exact blocker multiplicities and no dense scans; D all-local
candidate publication with the complete two/three-step fixtures; E one analytic
100-step trajectory, ordinary regressions and fresh-context review. Each stage
uses independent fixtures RED then GREEN before proceeding.

Design boundaries: reuse PE4 MatchupPayoff/BoundedPayoffs through crate-only access
to existing validated request/config/usage operations (no changed behavior).
Keep independently computed BinaryStrategy components internally; ActionPolicy
conversion must reject nonfaithful complement reconstruction. Reference factoring
is explicit and only accepts group-uniform profiles: constant U has one group;
card-membership U has groups of 1275/51 hands, with compatible counts [1176,49]
or [1225,0]. Arbitrary callbacks always use exact-combo general traversal.
No cache, matrix, new dependency, genuine equity or production strategy output.

Predeclared workload: at most four full compatible-pair equivalents per ordinary
suite (6497400 pairs), cumulative caller budgets for pairs/requests/reference
terms and <=100 HU completions. Planned dense verification uses constant and
nonconstant complete callbacks plus a zero-coefficient scan (3 equivalents),
leaving the fourth for bounded selected-hand/failure fixtures. Analytic repeated
iterations must record group terms and zero actual pair/provider/equity counts.
All twenty task acceptance criteria remain required; passing tests are not owner
acceptance or real-poker solver feasibility.

### PE5.4 implementation and executed evidence

The implemented public `hu_cfr` boundary comprises `InformationSets`, `Profile`,
`Limits`, `Budget`, `Workload`, `HuSolver`, `ReferenceModel`, `Snapshot`,
`HandValues`, `InputOrigin`, `InputError` and `HuError`, plus `evaluate_general`,
`evaluate_selected` and `evaluate_reference`. Solver operations expose current
and optional average profiles, keyed local readouts, completion count and
`step_general`/`step_reference`. No unchecked public state constructor exists.
The exact canonical combo ordinal is `a*(103-a)/2+b-a-1`, for card IDs `a<b`;
position selects the SB/BB block of 1326 accepted logical keys. Every external
profile supplies each of the 2652 configuration/history/actor/own-hand keys once.
Missing, duplicate and foreign keys fail; no opponent hand enters the identity.

Existing PE4 `MatchupPayoff` and `BoundedPayoffs` validate configuration, ordered
deal, origin, complete showdown counts and finite bounded utility. Their three
existing `usage`, `check_config` and `request` methods become `pub(crate)` only;
no accepted algorithm or method body changes. Provider errors retain their typed
source. Missing data is not a zero payoff. Callback side effects and consumed
request/pair/reference budgets survive failure. The engine initiates no equity
calculation; arbitrary external callback behavior is not attested or contained
by this mathematical interface and must be independently bounded by its caller.

Let `D=1326*1225=1624350`, `q_h` be SB shove probability, `c_v` BB call
probability and `U_hv` supplied SB called utility. Sums include only disjoint
hands. The general evaluator independently accumulates:

```text
Q_SB(Fold|h)  = -s/1326
Q_SB(Shove|h) = sum_v [(1-c_v)*b + c_v*U_hv] / D
Q_BB(Fold|v)  = sum_h [-q_h*b] / D
Q_BB(Call|v)  = sum_h [-q_h*U_hv] / D
whole_SB     = sum_hv [-(1-q_h)*s
                       + q_h*((1-c_v)*b+c_v*U_hv)] / D
```

Each pair is visited once per complete general evaluation. A called payoff is
required when `q_h>0 OR c_v>0`, even when reached showdown probability `q_h*c_v`
is zero. Only the structurally irrelevant `q_h=c_v=0` pair omits the callback.
Selected-hand evaluation requests only its own forced-action coefficient.
Snapshots retain frozen policies, Q and distinct diagnostics: conditional action
mass `C_h=sum(c_v)/1225` or `Z_v=sum(q_h)/1225`, and actual counterfactual reach
`rho_SB=1/1326`, `rho_BB=Z_v/1326`. Checked rho is computed before publication.
Neither C nor Z alone is the unnormalized counterfactual reach.

Both players evaluate the same frozen profile. Each of 2652 locals produces one
accepted `candidate_update(Q,1)` successor; all successors and the global count
publish together only after complete validation. Local/global counts must agree.
Own reach is one at both decisions, including BB with zero opponent shove reach.
Zero BB Q therefore leaves signed regrets/current matching unchanged while
continuing average accumulation. Average profiles are undefined before step one
and average the policies used, not newly matched policies. Failure after many
candidates, accepted-accumulator lost increments, invalid next matching and count
inconsistency leave all solver state unchanged; consumed work is not rolled back.

The explicit reference capability is restricted to constant or one-card-membership
synthetic models with group-uniform role profiles. Unsupported profiles fail before
work. No callback is inspected or inferred constant; no dense fallback occurs.
Constant evaluation uses 2652 group terms; card-group evaluation uses 5202.
The nonconstant fixture uses SB shove [.25,.75], BB call [.5,.125] and SB utility
matrix `[[50,-200],[300,0]]` (groups without/with As). Independent conditional
counts [1176,49] or [1225,0], group weights 1275/1326 and 51/1326, and terminal
algebra determine all forced values and whole value. Actual complete general
traversal and analytic factoring agree with these independent expectations for
every set. Hidden opponent changes cannot change identity or policy lookup.

Independent PE4 `evaluate_sb`/`evaluate_bb` calls also ran on two selected own
hands (4900 supplied synthetic callbacks): `Q_SB=conditional_EV/1326` and
`Q_BB=Z*conditional_EV/1326`. Whole SB agrees with summed SB values; separately,
`whole_BB=sum_v V_BB(v)+sum_h (1-q_h)*s/1326` and `whole_SB=-whole_BB`.
These are actual PE4
path comparisons, distinct from reference-factor equivalence.

Historical Candidate B is supplied as retained utility `-15335500/107019` for
SB AsKh versus BB QcQd, not recomputed equity. With selected shove .25 and call
.75, selected SB shove value is `(1224*100+.25*100+.75*U)/D`; selected BB call
value is `-.25*U/D`. Two callbacks and 2450 compatible visits verify composition,
orientation and chance scaling without constructing a matrix.

### Literal global fixtures and bounded trajectory

Configuration is S=1000, s=50, b=100 and `k=1/1326`. The zero-utility model
starts with SB Q=[-50,50]k and BB Q=[-50,0]k: next SB shove/BB call, first
average uniform. Complete zero-model checks run through actual global publication.
For constant U=-200, all 1326 hands per player share the following independent
literal state; every set is checked, including Q, V, r, R, next and average:

| Step | Player | Q/k | V/k | r/k | R/k | Next | Average |
|---|---|---|---|---|---|---|---|
| 1 | SB | [-50,-50] | -50 | [0,0] | [0,0] | [.5,.5] | [.5,.5] |
| 1 | BB | [-50,100] | 25 | [-75,75] | [-75,75] | [0,1] | [.5,.5] |
| 2 | SB | [-50,-200] | -125 | [75,-75] | [75,-75] | [1,0] | [.5,.5] |
| 2 | BB | [-50,100] | 100 | [-150,0] | [-225,75] | [0,1] | [.25,.75] |
| 3 | SB | [-50,-200] | -50 | [0,-150] | [75,-225] | [1,0] | [2/3,1/3] |
| 3 | BB | [0,0] | 0 | [0,0] | [-225,75] | [0,1] | [1/6,5/6] |

Step-three BB rho is zero, but its own-reach denominator becomes three. SB's
currently unused shove counterfactual remains evaluated. The authorized analytic
trajectory completes exactly 100 updates, without pair scans or callbacks:

| Completed T | Frozen whole SB chips | Average-profile whole SB chips |
|---|---|---|
| 1 | -50.00000000000001 | -50.00000000000001 |
| 2 | -125.00000000000001 | -87.5 |
| 3 | -50.00000000000001 | -83.33333333333333 |
| 10 | -50.00000000000001 | -63.50000000000001 |
| 100 | -50.00000000000001 | -51.48500000000001 |

Independent average-value formula for T>=2 is `-50-150/T+150/T^2`.
At 100, current SB folds and BB calls; averages are SB [.99,.01], BB [.005,.995],
raw A are [99,1] and [.5,99.5], both D=100. R are [75,-14775]k and [-225,75]k.
The trajectory plus five average checkpoints uses 278460 reference terms,
zero compatible-pair visits, zero callbacks and zero engine equity calculations.
These are synthetic mathematical fixtures, not real-poker equilibrium evidence.

### Workload, numerical and feasibility evidence

Per ordinary new suite: three complete pair scans plus bounded selected/error
prefixes total **4876741 pair visits**, below the declared **6497400** cap.
Actual HU callback attempts total **3249941**, including failed attempts;
the separate PE4 consistency paths add 4900 supplied callbacks. The third full
scan has q=c=0 and therefore no callbacks. No repeated dense 100-step traversal
is hidden in the reference trajectory. Counters are asserted in tests.

Finite checks, required-product underflow rejection, compensated short reductions
and unchanged accepted long-lived expansions fail conservatively on unsupported
range/lost increments. Model endpoints include +/-S and S=2^52; tiny positive
probabilities are retained internally. PE4 ActionPolicy conversion rejects any
nonfaithful complement reconstruction, possibly including a one-ULP discrepancy.
Numerical comparison uses tau_p=1e-12 and section 9's independently derived
B_Q/B_V/B_r with the actual rho. Cumulative bounds sum per-step B_r and add
gamma_(T-1)*sum(abs(reference increments)). General well-scaled fixtures use
`(chip_budget+S*tau_p+gamma_16384*S)/1326`, where
`chip_budget=(4e-12+64*EPS)*1000`; 16384 conservatively covers the 1225-term
short reduction and conversions. This is a fixture error budget, not a proof
of accuracy across arbitrary dynamic range. No tolerance-based pruning is used.

Measured LocalCfrState size is 104 bytes, or 275808 bytes for 2652 local states;
this excludes keys, profiles, snapshots, allocation overhead and provider memory.
The final debug HU integration target took 6.94 seconds including assertions;
the final mandatory evaluator census took 5.25 seconds. These are test observations,
not kernel benchmarks or latency guarantees. General work remains O(1326*1225)
per iteration with up to 1624350 required supplied utilities; a real utility
source and longer-run feasibility remain unverified. No process-RSS claim,
real matrix, production strategy, best response or exploitability result follows.

### TDD, acceptance checklist and review

Stages A-D were observed RED at missing/unimplemented boundaries and GREEN after
their focused implementation; complete global fixtures preceded the stage-E
trajectory. Additional RED/GREEN regressions caught an unnecessary selected-path
own-probability product (required Q was representable but unrelated product
underflowed) and the missing actual-rho diagnostic. Selected evaluation now
computes only relevant forced values; no numerical safeguard was relaxed.

All twenty predeclared engineering criteria are satisfied by scoped evidence:

| Criteria | Evidence |
|---|---|
| 1: accepted functionality intact | All previous 229 tests pass; accepted CFR/Kuhn and PE3 algorithms unchanged; PE4 visibility-only adapter. |
| 2-3: indexing/chance | 2652-key bijection, 1225 compatible opponents, ordered joint mass 1/1624350. |
| 4-5: input/general Q | Typed identity/origin/completeness/provider/capacity failures; independent complete nonconstant formulas. |
| 6-7: constant/nonconstant reference | Independent all-set expectations and actual general traversal comparisons. |
| 8: both forced actions | q0/c1 and q1/c0 require inputs; q0/c0 omits only irrelevant utility. |
| 9-10: frozen/once | All-local candidate publication and local/global count assertions. |
| 11: zero opponent reach | Third-step BB rho/Q zero, signed R retained, A/D still updated. |
| 12: atomicity | Late candidate, provider, numerical and count failures preserve full solver state. |
| 13-14: literal fixtures | All2652 sets checked through actual first/second/third global steps. |
| 15-16: trajectory/budgets | 100 analytic updates; checkpoint values and exact counters above. |
| 17-18: missing/numerical safeguards | Explicit missing errors, overflow/underflow/lost-increment/normalization cases; accepted primitives unchanged. |
| 19-20: scope/claims | No genuine equity or real matrix; no real-poker quality/convergence assertion. |

New automated coverage is 14 public integration tests plus three private global
failure/count tests. Final ordinary selection covers 19 targets: **246 passed,
0 failed, 3 existing intentionally ignored**, including the mandatory census.
The exact documented selection passed before the rho diagnostic correction;
the final post-correction invocation redundantly repeated several target flags,
which Cargo deduplicated to the same 19 targets and totals. README, AGENTS and
CI use the identical canonical selection, with only `--test hu_cfr` appended.
Formatting, strict all-target Clippy and locked all-target check passed after
the source correction. CI #66 certifies the accepted committed baseline only;
remote CI has not run for these uncommitted changes.

Fresh-context review checked all 40 requested criteria against actual source,
tests, diff and independent derivations, and separately ran 14 public plus
three private tests. It found **one Important** missing diagnostic distinction
between conditional action mass and actual counterfactual reach. The added
checked rho readout and all-set regression resolved it; static re-review confirms
the correction. **Zero unresolved Critical, Important or Minor findings** remain.
Historical RED/full-suite/lint evidence is primary-agent evidence, not a reviewer
rerun. External independent ChatGPT review and explicit owner acceptance remain
required. PE5.4 is ready for that review, not finally accepted; PE5.5 is unstarted.
No staging, commit, push, merge, deploy, genuine equity or real matrix generation.
Final Git status: seven modified tracked files (CI, AGENTS, README, this ADR,
ADR index, fixed-policy crate visibility and library export) plus six new files
(five `src/hu_cfr` modules and `tests/hu_cfr.rs`); nothing is staged. HEAD and
branch remain the preflight checkpoint. Diff checks, new-file whitespace and
canonical selection equality pass; the accepted mathematical body is unchanged
after newline normalization. Existing Git ignore-access/CRLF warnings required
no environment or configuration changes.

## PE5.4 owner acceptance / PE5.5 design preparation — 2026-12-09

Arthur Harutyunyan explicitly accepts PE5.4 after external ChatGPT review
(0 Critical, 0 Important, 0 Minor), successful CI #67 (48290679507), accepted
ordinary evidence 246/0/3 and the bounded synthetic 100-step verification.
Only PE5.5 is now authorized; PE6 remains unauthorized. This supersedes historical
pending-acceptance and PE5.5-unauthorized statements above, preserving their dates
and the mathematical body below. No genuine equity generation is inferred.

Preflight verified clean `feature/pe5-vanilla-cfr` at
`43b1f6b7c7b6ed99e024b9a415f013fb2ed92f16`. PR #8 remains open, unmerged,
with that head; GitHub confirms CI #67 completed successfully. Local ancestry
checks for accepted PE3, CLI, PE4 and PE5.1 through PE5.4 all exit zero.
The existing feature checkout is retained as explicitly requested. No branch,
index, environment, dependency, compiler or security configuration changes.

### Implementation design — owner-approved before implementation

The owner explicitly approved this design and PE5.5 implementation in the chat
on 2026-12-09. A fresh builder check found no material unanswered questions.
Execution uses the staged plan below inline with TDD and a fresh final reviewer;
the existing requested feature checkout and this ADR serve as plan and ledger.

Purpose: expose a truthful, immutable internal Rust research representation of
the accepted HU solver, including all exact-hand policies and only the values
that were actually evaluated for the identified complete profile. No production
promotion, export protocol, API, CLI, strategy database or PE6 quality metric.
At approval, the types and tests described here did not yet exist.

Approaches considered:

1. **Recommended: read-only extraction with explicit unverified history.** Reuse
   solver/profile/snapshot types; retain only the latest successfully used profile
   to establish timing. Expose snapshot input origin and a declared source label
   separately from unverified lifetime payoff history. Report a supplied budget
   readout as that budget's counters only, with complete-run counters unavailable.
   This satisfies the task's expressly permitted unverified-history option and
   avoids adding a new execution coordinator.
2. A stable-reference run wrapper could certify one synthetic model and own one
   lifetime budget, but would add an execution API and duplicate solver workflow.
3. Full provider/history tracking would expand accepted iteration bookkeeping and
   still could not attest arbitrary callback internals. It is unnecessary here.

Implementation calls left to the builder: exact Rust field/type names and small
helper organization. The following behavioral boundaries are part of the design:

- Add `src/hu_cfr/results.rs`, export its public read-only types, and add
  `tests/hu_cfr_results.rs`. No new dependencies. Accepted evaluation, CFR, utility
  and Kuhn mathematics remain unchanged.
- Add a private optional last-used complete Profile to HuSolver. Set it only
  alongside successful all-local publication; failed steps retain it unchanged.
  This is timing metadata, not an assertion about payoff consistency. No old
  profile history, snapshots or payoff matrix need be retained.
- Result extraction borrows the solver and optional existing snapshots/budget,
  validates all local counts and denominators against completed T, and copies
  immutable readouts. It cannot advance, traverse, call a provider or consume
  budget. Current after T is the next matched policy; average is explicitly
  undefined at T=0 and contains the T used policies thereafter.
- Evaluation associations name last-used, current or average. Compare complete
  Profile value equality, including configuration and both independent action
  components, with the exact target. Reject mismatches and undefined targets.
  Last-used is the recorded profile of completed iteration T, not an arbitrary
  older profile. Equal complete policies may share an evaluation; retain each
  target's timing and avoid claiming the snapshot was computed at a known time.
  Equality establishes the evaluated mathematical profile, not model provenance.
- Preserve all 2652 canonical InformationSetKey rows, accepted legal action order,
  current/optional average probabilities, signed rounded R, A and D. Evaluations
  carry their own complete used profile and per-row Q, checked rho, C/Z, and V
  computed with accepted CounterfactualEvaluation. No missing number becomes zero.
- Stable typed model and algorithm identifiers specify restricted two-seat equal-
  stack chip-EV push/fold, ordered compatible exact-deal chance and accepted signed
  Vanilla CFR conventions. Config carries seats, stack and blinds. Every result
  has a research-only classification and structured applicability/quality limits.
- Conditional values have distinct Available, Unreachable, EvaluationUnavailable
  and UnsupportedNumericalConversion states. SB divides Q by 1/1326, never C.
  BB divides by Z/1326 only when strictly positive. Zero BB reach preserves Q=0,
  policies and averages but gives no conditional comparison. No low-reach cutoff.
- Checked conversion validates finite inputs, positive reach, nonzero-to-zero
  division loss, finite output and chip-domain bounds without clipping. Chip to
  BB conversion uses actual validated b and preserves chips when precision is
  lost. Boundaries are tested directly with independently specified numeric input;
  no fabricated EquityResult or unchecked snapshot is exposed publicly.
- Available action differences are primary-minus-fold using the same evaluation.
  Input uncertainty and its division by reach are not certified for arbitrary
  snapshots; mark ranking unresolved without a reliable bound, even if a finite
  difference exists. Record the accepted PE4 2*tau_U convention and additional
  reach-conversion uncertainty as limitations, not a new global error guarantee.
- Whole-profile values come from Snapshot.whole_chips with exact opposite signs;
  never sum BB decision values alone. Missing evaluations leave them unavailable.
- Declared payoff model/provider identity is caller-supplied metadata only, with
  no attestation. Actual snapshot InputOrigin remains distinct. Complete solver
  payoff history is explicitly unverified, including after changing models or a
  no-showdown-input evaluation. Synthetic consumed inputs remain typed reference.
- Workload reports an optional explicitly scoped budget readout. It cannot claim
  operation deltas or solver lifetime counts without established association.
  Lifetime totals remain unavailable; engine-originated equity count zero is
  separate from unknown internal callback activity. Rounded accumulator readouts,
  floating-point, synthetic, production-quality and dense-feasibility limits are
  structured independently. No promotion function or resolved strategy ranking.

### Approved staged TDD and verification plan

Each stage observes a focused RED test before its minimal implementation and
GREEN before proceeding. Follow the five user-specified stages:

1. A: initial extraction, all2652 exact keys/actions, typed research/model/solver
   identity, uniform current, undefined average, zero counters, no state mutation.
2. B: actual-profile association, zero/negative reference results, Q versus
   conditional EV and whole values; reject config/earlier/current/average mismatch.
3. C: third-step BB zero reach versus meaningful SB values; tiny positive reach,
   finite/domain failures, odd blinds, maximum stack and subnormal BB precision
   loss. Available numeric differences do not imply a certified action ranking.
4. D: changed synthetic model history stays unverified; snapshot origin does not
   certify the run; budget counters explicitly remain per-budget; extraction
   leaves both solver and supplied budget unchanged, including failure cases.
5. E: complete ordinary regression, docs/CI selection synchronization, independent
   source/tests/diff review against all40 criteria and the PE5 exit mapping.

Predeclare **no more than 30 constant-model evaluations at 2652 terms each**
(79560 new reference terms per ordinary suite); each trajectory completes at
most ten steps. Share snapshots within tests, prefer combined fixture trajectories
and assert exact counter totals. New tests have zero dense pair visits, zero
callbacks and zero genuine equity generation. Existing PE5.4 tests keep their
separate existing limits. Stop rather than expand this budget without approval.

Append only the actual new test target to the existing ordinary CI/local command,
preserving all246 prior passing tests and mandatory census. Run fmt, strict locked
Clippy, locked all-target check, diff and status checks. Do not execute the three
ignored workloads or CLI genuine smoke matchups. Record actual terms, tests,
review findings, unknowns and remote CI state; passing tests do not approve PE5.

Documentation after implementation is limited to README, AGENTS, this dated ADR
record and the ADR index where needed. Preserve all approved product documents
and accepted mathematical body. PE5 exit mapping will distinguish implemented
conventions, analytic/toy and bounded HU correctness, exact normalized/private
policies, numerical limitations, pending independent review/owner acceptance,
unresolved genuine-payoff feasibility and future PE6 quality verification.
No staging, commit, push, merge, deployment or subsequent phase is authorized.

### PE5.5 implementation ledger and bounded evidence

Stages A-D are implemented. Actual focused RED/GREEN evidence: A failed to compile
because the result module did not exist, then its complete initial extraction
fixture passed; B failed on missing evaluation/conditional types and operations,
then both complete zero/negative snapshot fixtures passed; C failed on missing
checked unit/uncertainty interfaces, then conversion boundaries passed; D failed
on missing external-activity/engine-call metadata methods, then changed-model and
separate-budget fixtures passed. Additional identity/origin/private-state fixtures
were added as coverage; no RED claim is made for already-correct behavior.
An ordinary Rust API integration error (the accepted key had no public accessors)
was corrected during A; it is not claimed as a mathematical regression.

Ruling: add five immutable InformationSetKey accessors (config, actor, position,
own_hand, history) because exact result identity must be inspectable without
duplicating key construction. No private data is exposed beyond the accepted
acting-player information boundary; no validation or game mathematics changes.
Ruling: test exact current=average profile sharing with a private typed local
zero-Q fixture, because the real constant-reference fixtures do not produce that
equality. This tests association semantics, not a HU iteration or its Q values.
No public unchecked state constructor or new traversal is introduced.

`hu_cfr::results` exposes `ResearchResult::extract`, `StrategyRow`, `EvaluationInput`,
`ProfileTarget`, `ProfileRelationship`, `ProfileEvaluation`, `EvaluatedRow`,
`ConditionalValues`, `ConditionalActionValues`, `ChipValue`, `BbConversion`,
`ConversionError`, `ConditionalUncertainty`, `DifferenceResolution`, typed model/
algorithm/chance/utility/classification identities, `DeclaredSource`, `RunHistory`,
`CompleteRunCounters`, `ExternalCallbackActivity`, `Limitation` and `ResultError`.
All result fields are private with read-only accessors. Constructors accept existing
validated profiles/snapshots/state; numeric conversion helpers do not attest
payoff provenance. A declared source label is explicitly caller supplied.

HuSolver retains only the last successfully used complete Profile, exposed
immutably. It changes after all local candidates validate; existing late-failure
equality tests cover it alongside the rest of solver state. No evaluation/CFR/
payoff algorithm or accepted PE3/PE4/Kuhn convention changes. Exact identity is
configuration, position, actor, canonical own Combo and legitimate public history.
All2652 initial rows match accepted canonical keys: 1326 SB and 1326 BB, each
with correct seat, hand, history and legal action order. There is no hidden
opponent key or 169-class projection. Current and average keep independent
BinaryStrategy components. Counts and D must equal global completed T.

Evaluation matching compares full Profile values, not addresses or iteration
numbers. Target timing is explicit; it does not attest when a snapshot was
calculated or a consistent historical model. Current/average/last-used values
remain unavailable unless explicitly matched. Whole values are the accepted
snapshot values with exact opposite signs. Local V reuses CounterfactualEvaluation
with that evaluated strategy. Conditional Q/rho, action1-minus-fold differences,
R, whole-profile value and quality metrics remain distinct.

Actual fixture outcomes (S=1000,s=50,b=100):

| Fixture | Verified result |
|---|---|
| Initial, no evaluation | T=0, all current uniform, all averages undefined, R/A/D zero; no Q, reach, conditional or whole values fabricated. Extraction and counters unchanged. |
| U=0, step1 | Current SB shove/BB call; average and used uniform. Used conditional SB [-50,50], BB [-100,0], both differences +100; whole [0,0] within derived fixture precision. Post-update current cannot claim that snapshot. |
| U=-200, step1 | Used SB [-50,-50], difference0; BB [-100,200], difference300; Z=.5, rho_BB=.5/1326; whole [-50,+50]. |
| U=-200, step2 | Current SB fold/BB call; averages SB [.5,.5], BB [.25,.75]. Second used whole SB -125; separately evaluated average -87.5. Misassociation is rejected. |
| U=-200, step3 | All BB Z/rho/Q zero, conditional unreachable, current [0,1], average [1/6,5/6], R=[-225,75]/1326. SB remains reachable with conditional [-50,-200] despite zero current shove probability. |
| Snapshot mismatch | Foreign config/seat identity (even same probabilities), unrelated post-update current, last-used mislabeled average, older differing profile and duplicate targets reject. Missing evaluation is unavailable, undefined average/last-used targets reject. |
| Equal profiles | Matching used/average, matching used/current and private exactly equal current/average can share values, preserving distinct timing relationships. |
| Changed model/budget | Two actual reference steps use U=-200 then U=0 with separate budgets. Completed T=2, supplied budget has1 iteration; lifetime counters remain unavailable and payoff history unverified. |

The private origin fixture clones one evaluated uniform snapshot and tags each
InputOrigin solely to test propagation: Reference, CompleteShowdown, Mixed and
NoShowdownInput. It neither executes those provider scenarios nor fabricates a
production EquityResult; actual new evaluations all use synthetic constant models.
NoShowdownInput does not certify or erase solver history. Existing complete-result
input validation remains covered by accepted PE4/PE5.4 tests, not reimplemented.

Numeric boundary evidence includes positive/negative/zero chip values with b=100,
odd b=7 (-14chips=-2BB), maximum S=2^52 and b=2^51, and +/-minimum subnormal
chips retained with explicit BbConversion::PrecisionLoss. Nonfinite chips reject.
Conditional conversion rejects nonfinite/invalid reach, nonzero Q with zero reach,
overflow and values outside [-S,S], without clipping. Minimum-positive rho and Q
can yield finite [0,1] conditional values; zero Q at positive rho remains valid.
No low-reach cutoff. Available numeric differences are always explicitly unresolved
because a certified bound for Q and rho is absent. Metadata reuses PE4's 2*tau_U
only as reference resolution, documenting error amplification approximately
delta_Q/rho + |Q|*delta_rho/rho^2 plus division rounding. It is not an asserted
error bound or production action ranking. Public accumulator readouts remain rounded.

Fixture assertions use independently specified expected values and gamma64 times
the appropriate chip/Q/reach/probability scale for the short well-scaled operations,
with exact assertions for representable zeros and deterministic policy identities.
No accepted tolerance, probability component or numerical safeguard was relaxed.

New tests consume exactly **31824 analytic reference terms** per ordinary suite:
10 public constant evaluations (26520), one private origin evaluation (2652) and
one private current=average association evaluation (2652). This is below both the
approved 79560 plan ceiling and the task100000 ceiling. Maximum new actual
trajectory is3 completed iterations, below10. **Zero new compatible-pair visits,
callback attempts, reference callbacks or genuine equity generation.** Extraction
itself consumes zero work. Existing PE5.4 dense coverage retains its own limits.
Result budget metadata is a supplied budget readout, not an operation delta or
certified lifetime counter. External callback internal work remains unobserved;
the HU engine/extractor initiates no equity calculation.

### PE5 exit preparation (not final acceptance)

| Approved roadmap exit criterion | Scoped disposition |
|---|---|
| Approved CFR conventions implemented | Satisfied within approved scope by accepted PE5.1-PE5.4; signed Vanilla CFR, frozen simultaneous updates and own-reach average retained. |
| Analytic and toy-game tests pass | Accepted earlier bounded evidence; ordinary regression must continue to pass. No new Kuhn experiment or quality criterion. |
| HU integration correct within scope | Accepted supplied-payoff integration; result metadata does not certify genuine dense-payoff feasibility. |
| Strategies normalized and legal | Complete accepted exact-combo BinaryStrategy profiles and action identities preserved, current/average timing explicit. |
| No hidden-information leakage | Keys remain config/actor/own-hand/public-history only; result rows never use actual opponent deals as policy keys. |
| Numerical limitations understood | Checked conversions and explicit unsupported/uncertain statuses implemented; global solver accuracy and conditional-input error bounds remain unverified. |
| Independent review and owner acceptance | PE5.5 fresh implementation review, external independent ChatGPT review and explicit owner acceptance remain gates; no final PE5 acceptance implied. |

PE6 remains responsible, after separate approval, for independent policy values,
best response, exploitability/NashConv conventions and quality thresholds. None
is implemented here. All results are research-only; genuine complete-payoff
sourcing/feasibility remains unresolved (1624350 ordered compatible deals and
1712304 boards per fixed-pair request). No production tables, cache, symmetry,
approximation, parallel generation or production-promotion function is introduced.

### PE5.5 final verification and review disposition

All five implementation stages are complete within the approved research scope.
Predeclared acceptance criteria have the following evidence:

| Task criteria | Result / evidence |
|---|---|
| 1: accepted functionality preserved | All246 prior passing tests remain green; metadata/accessors only in accepted solver/information code. |
| 2-4: exact strategies/current/average/undefined | Complete2652-key extraction, independent components, counts/D=T and explicit T0 undefined average. |
| 5-6: values/profile identity | Complete Profile equality, mismatch/duplicate rejection and explicit target relationships; equal-policy associations tested. |
| 7-10: Q/conditional/mass/reach/unreachable | Independent zero/negative/third-step fixtures; SB rho=k regardless current shove, BB rho=Z*k with explicit unreachable zero. |
| 11-14: whole/research/source/history | Accepted zero-sum snapshot value; typed research-only identity; snapshot origin separate from declared label and unverified run history. |
| 15-16: precision/numerical limits | Positive/negative minimum subnormal BB loss, checked conversion boundaries, no clipping/cutoff or certified ranking. |
| 17-19: workload/read-only/bounds | Per-budget readout and unavailable lifetime counters; solver/budget preservation;31824terms,0newpairs/callbacks,3maxsteps. |
| 20: no certification | No best response, exploitability, NashConv, production promotion or PE6 implementation. |

Ordinary canonical selection with only `--test hu_cfr_results` appended completed
successfully: **255 passed / 0 failed / 3 existing intentionally ignored,20targets**.
This includes all246 prior tests, seven new public tests, two new private tests
and the mandatory exhaustive five-card evaluator census (8.28seconds in this run).
No ignored workload executed. The new public target took5.53seconds in the final
ordinary run, including assertions; this is not a kernel/production latency claim.
The existing Kuhn and bounded HU regressions retain their original execution limits.

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`
and `cargo check --all-targets --locked` all passed after final source changes.
`git diff --check`, new-file trailing-whitespace checks, equality of README/AGENTS/
CI canonical commands and accepted mathematical-body preservation after newline
normalization passed. CI changes append one test target only; platforms/matrix/
toolchain/shell/compiler checks/permissions remain unchanged. CI #67 certifies
the accepted committed baseline, not these uncommitted changes; remote CI for
PE5.5 has not run. No additional CI success is claimed.

Fresh-context independent implementation review checked all40 requested criteria
against actual source/tests/diff, independently derived fixture arithmetic and
the PE5 exit mapping: **0 Critical,0 Important,0 Minor findings**. It independently
ran the final seven public tests, the private origin fixture and exact private
current=average fixture, all passing. Its cumulative focused executions used58344
terms because it reran the public suite after assertions were strengthened;
each individual ordinary selection remains31824terms. It ran no existing dense
HU target or full ordinary suite. Full ordinary/lint/build and historical RED
evidence are primary-agent evidence. Baseline GitHub/ancestry facts were not
independently refetched by that reviewer. External independent ChatGPT review
and explicit owner acceptance remain required; PE5 is not finally accepted.

Final Git status: eight modified tracked files (CI, AGENTS, README, this ADR,
ADR index, HU module export, solver metadata/private fixture, information-key
readouts), plus new `src/hu_cfr/results.rs` and `tests/hu_cfr_results.rs`.
Nothing is staged; branch and HEAD remain at the accepted preflight checkpoint.
No genuine equity/matrix, CLI smoke calculation, subsequent phase, staging,
commit, push, merge or deployment. Existing Git ignore-access/CRLF warnings
required no configuration or environment change.

**PE5.5 — READY FOR INDEPENDENT REVIEW AND PE5 EXIT ASSESSMENT.**
PE6 remains unauthorized and unstarted.

## Final scoped PE5 owner acceptance / PE6.1 preparation — 2026-12-09

Arthur Harutyunyan explicitly accepts PE5.5 and final scoped PE5 completion
following external ChatGPT review (0 Critical,0 Important,0 Minor), successful
CI #68 (48299861873, both existing platform jobs successful) and ordinary evidence
255 passed/0 failed/3 intentionally ignored. Accepted implementation checkpoint:
`fe232a9c124d682bbbc1ef9632e9752bd6bee0a6`.
GitHub confirms PR #8 merged at
`9396f6c24b6d585e67ab9621df281e592a85d0a5`; this is the actual merge identity,
not an assumed feature checkpoint. Local main, origin/main and the already-created
clean `feature/pe6-independent-verification` all point to that merge. All accepted
PE3/CLI/PE4/PE5.1-PE5.5 checkpoints are verified ancestors. No branch was reset,
overwritten or recreated. Existing feature branch is reused as requested.

This acceptance supersedes historical pending PE5 review/acceptance and PE6
unauthorized statements above without changing their evidence or the accepted
mathematical body below. Research-only classification, genuine-payoff feasibility
and numerical limitations remain; acceptance does not establish equilibrium or
production strategy quality. Only PE6.1 is authorized; PE6.2-PE6.6 remain gated.
The focused [PE6.1 verification record](../reviews/pe6-1-independent-policy-value.md)
contains the separately owner-approved design and implementation evidence.
PE6.1 is implemented pending external review/owner acceptance; PE6.2 is unstarted.
No new source, tests, builds or workloads were executed during design preparation;
subsequent authorized execution is documented in that focused record.

## 1. Context, baseline and proposed decisions

The owner accepts PE4.6 and final scoped PE4 completion after external ChatGPT
review (0 Critical, 0 Important; minor observation about extreme subnormal chip
values rounding to zero in BB units). GitHub confirms PR #7 merged at
`3ef786a7ab49c22693c77d8664461686c64b1741`, accepted implementation
`df9708a2a034b99a3b4fd2815e0a9a8522543cbd`, successful CI run 48150285526
(#62). The accepted ordinary baseline is 198 passed / 0 failed / 3 intentionally
ignored workloads. This task does not rerun or extend that execution evidence.
Preflight found the existing `feature/pe5-vanilla-cfr` clean at the merge commit,
matching local main; reuse it without reset. PE4, PE3 and CLI ancestry is verified.

The primary basis is the executable proposal in mathematical specification
section 12. Every new algorithm/numerical/toy-game convention below is
**PROPOSED for owner approval**, not accepted through this document or review.
The accepted PE4 mathematics and independent `fixed_policy` oracle are preserved.

Recommended decisions: original full-traversal Vanilla CFR; signed cumulative
regrets; standard regret matching; frozen simultaneous updates; unweighted
iteration averaging with own-player reach; deterministic f64 chip arithmetic;
standard Kuhn poker before bounded HU integration. This document resolves
definitions/timing/support boundaries; it is not a duplicate implementation plan.

Meaningful alternatives and their disposition:

| Choice | Recommendation and reason | Alternative requiring separate approval |
|---|---|---|
| Update schedule | Simultaneous frozen profiles make each iteration unambiguous. | Alternating updates change which opponent profile each player sees. |
| Regret variant | Keep signed cumulative regrets; take positive parts only for matching. | CFR+/RM+, clipping, discounting, linear weighting and sampling change the algorithm. |
| CF scale | Retain unnormalized joint-chance values for both players. | Conditional EV alone drops BB's iteration-dependent opponent reach; not equivalent. |
| Averaging | Own reach, unit iteration weights. | Opponent/full reach or post-update policy averaging gives a different object. |
| HU payoffs | Separately supplied validated bounded inputs initially. | Tables, caching, symmetries or approximations need their own measured design. |

## 2. Supported game and information identity

Exactly two occupied seats, SB/Button and BB; equal integer pre-hand stack S,
`S>b>s>0`, `S<=2^52`. No ante, rake, bounty, ICM, external payout, additional
player or postflop betting. SB actions are `[Fold, Shove]`; BB after shove uses
`[Fold, Call]`. Preserve that canonical array order everywhere.
SB terminal net chips are `-s` on SB fold, `+b` on BB fold, `+S/-S/0` on
SB-win/BB-win/tie. BB is the opposite. Called expected payoff
`U(h,v)=S*(W-L)/N`, `N=1712304`, already integrates community-card chance.
Do not equate deterministic terminal chips, expected called utility, normalized
conditional action EV, counterfactual value or whole-profile value.

Reuse the logical key `(restricted rule/config value identity, actor/position,
own canonical Combo, exact public action history)`. This fixes chip units and
all supported rules. There are 1326 SB plus 1326 BB decision information sets
per validated configuration: 2652 sets, two actions each. No opponent cards,
future board/outcome, hidden matchup/payoff or allocation identity enters a key
or policy lookup. CalledAllIn/terminal states have no decision information set.
Existing `Observation` and `InformationSetKey` remain the strategy boundary.

Future compact table slots may use `(configuration identity, position, index in
all_combos(), action index)`, with a verified bijection to the logical key and
no cross-configuration aliasing. This is internal addressing, not a wire format,
new Combo representation, 169-class projection or suit abstraction.

## 3. Histories, perfect recall and general reach

Use x for a history, I for a decision information set, and z for a terminal
history; h/v below denote SB/BB private hands, not histories. A history records
the root chance outcome and public/own actions relevant to the model. Histories
in I are indistinguishable to its player and have identical legal actions.
Perfect recall requires the same sequence of that player's earlier information
sets and chosen actions across every x in I. Own behavioral reach is therefore
the same at all x in I, even if it is zero. Do not sum it over hidden histories.

For frozen profile sigma, all products stop BEFORE the current decision:

- `pi_c(x)`: product of chance probabilities along the prefix.
- `pi_i(x)`: product of player i's earlier action probabilities only.
- `pi_opp(x)`: product of the other player's earlier action probabilities only.
- `pi_-i(x)=pi_c(x)*pi_opp(x)`: opponent-and-chance counterfactual reach.
- `pi(x)=pi_i(x)*pi_-i(x)`: full reach.
- `rho_i(I)=sum_(x in I) pi_-i(x)`: unnormalized CF reach mass.

Own reach `pi_i(I)` is the common prefix product, not full reach and not a
posterior. For forced action a, define continuation
`g_i(x,a)=sum_(z extends xa) pi_sigma(xa,z)*u_i(z)`. The suffix probability
contains subsequent players' actions and any remaining chance, all from the
same snapshot; it omits the forced current action probability. Then:

```text
Q_i(I,a) = sum_(x in I) pi_-i(x) * g_i(x,a)
V_i(I)   = sum_a sigma_i(I,a) * Q_i(I,a)
```

Q and V have net-chip units weighted by CF reach; neither is automatically a
conditional EV. When rho>0, Q/rho is the normalized CF-weighted action value.
At rho=0 that quotient is undefined, while the unnormalized sum is zero.
An integrated expected-showdown leaf replaces its board-chance subtree; do
not include that chance again in either prefix or continuation.

## 4. Executable HU specialization and independent oracle identities

Hands are unordered exact Combo values, players ordered. For compatible pairs,
`p=1/D`, `D=1326*1225=1624350`; otherwise p=0. Marginal hand probability is
1/1326; compatible opponent prior is 1/1225. No uniform 1/169 class law.
Let `q(h)=sigma_SB(Shove|h)`, `c(v)=sigma_BB(Call|v,Shove)` and U be SB payoff.
Every sum here excludes overlapping cards:

```text
Q_SB(Fold,h)  = sum_v p*(-s)
Q_SB(Shove,h) = sum_v p*((1-c(v))*b + c(v)*U(h,v))
V_SB(h)      = (1-q(h))*Q_SB(Fold,h) + q(h)*Q_SB(Shove,h)

Q_BB(Fold,v)  = sum_h p*q(h)*(-b)
Q_BB(Call,v)  = sum_h p*q(h)*(-U(h,v))
V_BB(v)      = (1-c(v))*Q_BB(Fold,v) + c(v)*Q_BB(Call,v)
```

The current forced action's own probability is absent from Q. SB's q belongs
in BB's Q because SB is BB's opponent. Prefix reach at SB is own=1,
opponent=1, chance=p; at BB it is own=1, opponent=q(h), chance=p.
Sum these CF reaches to obtain `rho_SB=1/1326` and
`rho_BB=Z(v)/1326`, where `Z(v)=sum_compatible_h q(h)/1225`.
Thus `Q_SB(a,h)=EV_SB(a,h)/1326` and, if Z>0,
`Q_BB(a,v)=Z(v)*EV_BB(a,v)/1326`. Equal normalized BB EVs at different
Z produce different regret increments. Never remove reach from only one
player's updates. At Z=0, PE4 conditional BB EV/posterior remains undefined;
CFR's unnormalized Q,V,r are zero, not a fabricated conditional comparison.

Keep `fixed_policy` independent of future solver traversal. For a frozen
complete profile, with private chance once and no second board weighting:

```text
W_SB = sum_(h,v) p*((1-q(h))*(-s)
                   + q(h)*((1-c(v))*b+c(v)*U(h,v)))
W_BB = -W_SB
W_SB = sum_h V_SB(h)
W_BB = sum_h (1-q(h))*s/1326 + sum_v V_BB(v)
```

The last sum of BB information-set values covers only reached BB branches;
the extra term is BB's terminal gain when SB folds. Future bounded fixtures
must compare direct terminal algebra, PE4 conditional EVs, Q/rho, and these
whole-profile identities using independent expectations, not one shared reducer.

## 5. Regrets, stable matching and exact structural zero

For each iteration t and legal action:

```text
r_i^t(I,a) = Q_i^t(I,a) - V_i^t(I)
R_i^0(I,a) = 0
R_i^t(I,a) = R_i^(t-1)(I,a) + r_i^t(I,a)
```

Retain negative cumulative values. No reset, saturation, absolute values,
discount, cumulative clipping or replacement with normalized EV. The invariant
is `sum_a sigma_i^t(I,a)*r_i^t(I,a)=0`, not an unweighted sum of regrets.
Evaluate zero-current-probability actions when CF reach is positive; otherwise
regret matching cannot discover them. Signed cumulative sums are used without
an additional 1/t factor; scaling all of one set's cumulative regrets by the
same positive 1/t would not change regret-matching ratios, but is not storage
or update semantics selected here.

For matching only, let `Rplus(a)=max(R(a),0)`. If all positive parts are exactly
zero, choose the legal uniform distribution (binary `[1/2,1/2]`). Otherwise
let M=max Rplus, form `w(a)=Rplus(a)/M`, compensate `K=sum w(a)`, and choose
`sigma(a)=w(a)/K`. This avoids overflowing a sum of large finite regrets.
Reject nonfinite inputs, any lost required positive weight/probability or failed
normalization. A tiny positive regret is not zero because it is below tau_p.
No probability floor, RM+ or negative-regret truncation is introduced.

## 6. Simultaneous snapshot and publication convention

Initialize `R^0=A^0=Davg^0=0`, completed count T=0 and
`sigma^1=RegretMatch(R^0)` (uniform). For iteration t=T+1:

1. Freeze BOTH players' complete `sigma^t` snapshots.
2. Compute all required Q, V and instantaneous r using those snapshots only.
3. Compute own-reach average contributions using `sigma^t`, not sigma^(t+1).
4. Build candidate R^t, A^t, Davg^t and completed count t.
5. Validate candidates, including finite updates and the next policy obtained
   by matching candidate R^t. No next policy may affect step 2 or 3.
6. Publish both players' complete candidate tables/count together; expose
   `sigma^(t+1)=RegretMatch(R^t)` as the current policy after publication.

Prevalidating the next policy before the commit resolves potential failure
between updating regrets and deriving the next strategy. No partial iteration
is observable. Failure preserves previously published R,A,Davg,T and current
policy, with an explicit error; no completed-iteration or average contribution
is claimed for that attempt. Diagnostic failure reporting is not solver state.
Before any completed iteration current policy is sigma^1 and average is
undefined. After T>0 completions current policy is sigma^(T+1), whereas the
average contains exactly sigma^1 through sigma^T. Alternating updates and
using one player's new policy during the other's old-policy evaluation are excluded.

## 7. Own-reach averaging and zero-reach semantics

Under perfect recall, use the common own prefix reach at I:

```text
A_i^T(I,a)    = sum_(t=1..T) pi_i^(sigma^t)(I)*sigma_i^t(I,a)
Davg_i^T(I)   = sum_(t=1..T) pi_i^(sigma^t)(I)
average_i^T(I,a) = A_i^T(I,a)/Davg_i^T(I), if Davg>0
```

Choose NO chance factor in these accumulators. This is unit iteration weighting
with own player reach, not opponent/full/CF reach, t or regret weighting. In
this HU game both players have own reach 1 at their respective decisions, so
their averages are arithmetic means of the snapshots used. BB's Z must not
weight its average. General toy games with earlier own decisions differ.

| Condition | Regret behavior | Averaging / output behavior |
|---|---|---|
| CF reach exactly zero | Q,V,r=0; signed R unchanged. | Use actual own reach, which may be positive. |
| Own reach zero, CF reach positive | Still evaluate forced actions and update regrets. | A and Davg receive zero. |
| Davg=0 | Does not define an average. | Explicit UndefinedAverage; no observed-strategy claim or silent uniform average. |
| HU BB Z=0 | Q,V,r=0; existing R and its matched policy retained. | Own reach=1; current BB snapshot still accumulates; label conditional decision unreachable. |

Uniform matching at zero positive regret and UndefinedAverage at zero Davg are
different cases. No low-reach cutoff or default normalized posterior is chosen.
Algorithmic averages at unreached BB sets are not supported observed-action advice.

## 8. Independent hand-derived fixtures

All values here are rational reference calculations, not solver executions.

### 8.1 Regret matching and an illustrative fixed-Q update

| Signed cumulative regrets | Matched strategy |
|---|---|
| `[0,0]` | `[1/2,1/2]` |
| `[-2,-1]` | `[1/2,1/2]` |
| `[-2,3]` | `[0,1]` |
| `[1,3]` | `[1/4,3/4]` |
| `[M,M/2]`, M=largest finite f64 | `[2/3,1/3]` via `[1,1/2]`; naive sum overflows. |

Accumulating `[-2,3]+[1,0]` must retain `[-1,3]`, not `[0,3]`.
For already-counterfactual fixed Q=`[-50,+30]`, not asserted HU conditional
values: first policy `[1/2,1/2]` gives V=-10, r=R=`[-40,+40]`, next `[0,1]`;
first average contribution is `[1/2,1/2]`. Second policy `[0,1]` gives V=30,
r=`[-80,0]`, R=`[-120,+40]`, next `[0,1]`; two-snapshot average=`[1/4,3/4]`.
This unscaled example is not an HU Q fixture with missing chance factors.

### 8.2 Two simultaneous HU iterations

Synthetic constant U=-200 chips, S/s/b=1000/50/100; k=1/1326. Uniformity
over exact hands permits analytic constants, not a full deal/payoff matrix.
Every Q,V,r,R entry below is multiplied by k; policies are Fold/primary.

| Quantity | Iteration 1 | Iteration 2 |
|---|---|---|
| Frozen SB policy | `[1/2,1/2]` | `[1/2,1/2]` |
| Frozen BB policy | `[1/2,1/2]` | `[0,1]` |
| SB Q(Fold),Q(Shove) | `[-50,-50]*k` | `[-50,-200]*k` |
| SB V | `-50*k` | `-125*k` |
| SB instantaneous r | `[0,0]` | `[+75,-75]*k` |
| SB cumulative R | `[0,0]` | `[+75,-75]*k` |
| BB Q(Fold),Q(Call) | `[-50,+100]*k` | `[-50,+100]*k` |
| BB V | `+25*k` | `+100*k` |
| BB instantaneous r | `[-75,+75]*k` | `[-150,0]*k` |
| BB cumulative R | `[-75,+75]*k` | `[-225,+75]*k` |
| Next SB policy | `[1/2,1/2]` | `[1,0]` |
| Next BB policy | `[0,1]` | `[0,1]` |
| SB average after completion | `[1/2,1/2]` | `[1/2,1/2]` |
| BB average after completion | `[1/2,1/2]` | `[1/4,3/4]` |
| Whole frozen-profile SB / BB chips | `-50 / +50` | `-125 / +125` |

Derivation: SB shove at t1 is `(100-200)/2=-50`; at t2 it is -200.
BB's Z=1/2 in both snapshots, so its Q are `(-100,+200)/(2*1326)`.
At t1, summing BB information-set values gives +25; terminal SB folds add
another +25. At t2 the corresponding sums are +100 and +25. Weighted r
vanishes locally: SB's two opposite t2 regrets average to zero; BB's t2
policy puts all mass on its zero-increment Call action.

Exact table assertions detect missing k or replacing BB Q with normalized
EV. Updating BB first at t1 and immediately reusing c=1 wrongly changes SB's
t1 regrets. Updating SB first at t2 and reusing q=0 wrongly makes BB's t2
values zero. Averaging next policies instead of used snapshots also fails.

### 8.3 Own-reach and zero-reach fixtures

Two toy iterations: own reaches `1/4,3/4`; local policies `[4/5,1/5]`,
`[1/5,4/5]`. A=`[1/5+3/20,1/20+3/5]=[7/20,13/20]`, Davg=1;
average `[.35,.65]`, not arithmetic `[.5,.5]`.

- Own reach 0, opponent/chance reach 1/2, forced continuations `[2,-1]`:
  Q=`[1,-1/2]`, local policy `[1/4,3/4]`, V=-1/8, r=`[9/8,-3/8]`;
  nonzero regret update, but average contribution `[0,0]`, denominator 0.
- Own reach 3/4, opponent/chance reach 0: Q,V,r=0; R=`[-2,3]` stays signed,
  current policy `[0,1]` adds `[0,3/4]` to A and 3/4 to Davg.
- If all own reaches are 0, A=Davg=0 and average remains UndefinedAverage.
- HU BB with q=0 for all compatible SB hands and initial R=0 for two
  iterations retains uniform current policy, A=`[1,1]`, Davg=2, average
  `[1/2,1/2]`; normalized conditional action values remain unreachable.

## 9. Proposed numerical support and verification budgets

Use finite f64 probabilities, CF values, signed regrets and average accumulators
in net chip units; keep existing integer chip accounting unchanged. Iterate
canonical combos/actions deterministically, use compensated weighted reductions
and stable scaling when required, with no parallel reduction initially.
Reject NaN/infinity, scalars outside [0,1], failed normalization or incompatible
inputs. tau_p is not permission to accept an invalid scalar or declare tiny
positive reach/regret zero. No clipping, saturation or silent lost contribution.

Required safeguards for future implementation:

- Use a stable equivalent expression when naive products/means overflow or
  underflow; otherwise fail explicitly with numerical-range diagnostics.
  Preserve exact cancellation to zero; distinguish it from losing nonzero mass.
- Check cumulative and average updates before atomic publication. A nonzero
  increment may change a compensated residual even if the leading f64 is
  unchanged; it must remain retained. Detect unsupported lost increments in
  the actual accumulator representation rather than silently ignoring them.
- Check finite accumulator readouts, sign/normalization and error diagnostics.
  Compensation does not establish arbitrary precision or solver-wide accuracy.
- PROPOSED structural count ceiling `T<=2^53-1`, with checked integer counts:
  HU Davg adds exactly 1 and integer f64 counts cease distinguishing all adjacent
  integers beyond 2^53. This ceiling only bounds count representation, not
  regret/average accuracy or affordable execution. Lower per-run workload and
  operation/error budgets must be separately approved before experiments.
  Tiny increments can fail long before the ceiling; fail rather than saturate.

Use approved `tau_p=1e-12` for probability/complement and average normalization
checks, and `tau_U(S)=(4*tau_p+64*EPSILON)*S` for bounded PE4 chip comparisons;
BB-unit budget divides by b, and paired/difference checks may use 2*tau_U.
At S=1000 tau_U is approximately 4.014210854715202e-9 chips. These are not
arbitrary cumulative-regret tolerances, convergence thresholds or reach cutoffs.

PROPOSED initial fixture budgets, with exact rational expectations and no
underflow: write u=EPSILON/2, `gamma_n=n*u/(1-n*u)`. For the known exact
reach factors in section 8.2 (`rho=1/1326` for SB, `rho=1/(2*1326)` for BB),
allow `B_Q=rho*tau_U + gamma_4*rho*(S+tau_U)`. The first term propagates a
bounded PE4 EV comparison; the second covers the few scalar conversions/products.
Use `B_V=B_Q+gamma_4*rho*S` and
`B_r=B_Q+B_V+u*(2*rho*S)` for subtraction/regret fixtures. Local weighted-zero
checks allow B_r plus the bounded action-weighting rounding term.
These are regression budgets for these literal short fixtures, not proof for
an arbitrary traversal. When reach itself is computed rather than supplied
as a known rational, add a separately justified reach error (at least S times
its absolute error, plus cross terms); do not assume relative accuracy for
tiny Z or use the fixed probability-normalization tolerance as a reach floor.

For T<=2 reference accumulation fixtures, bound regret error by the sum of
one-step B_r plus `gamma_(T-1)*sum_t abs(r_reference_t)`; derive raw A,Davg
product/addition bounds from at most eight rounded operations and their input
conversion errors, then verify normalized averages within tau_p. Keep exact
counts and rational reference identities exact. Larger T/game workloads require
their own operation/conditioning/error analysis; do not multiply a fixed PE4
tolerance into an unreviewed global solver guarantee or widen failed budgets.

Carry forward the accepted minor limitation: nonzero subnormal chip values may
round to zero in chip/b conversion. Keep solver arithmetic in chips. Future
output conversion must detect such loss and preserve the chip value plus an
explicit BB precision-loss status or typed error, never imply exact zero EV
or indifference. Verify this separately before PE5.5 exports; PE4 code is not
changed here, and its accepted bounded scope is not retroactively expanded.

## 10. Proposed Kuhn verification game

Use ranks J<Q<K, two players P1/P2, one private card each, six equally likely
ordered distinct deals (probability 1/6), one-chip ante per player and a single
one-chip bet, with no raise. Ante is mandatory chance/game setup, not an own
strategic action. This is a separate test game; it adds no ante/actions to HU.
With k=Check, b=Bet, f=Fold, c=Call, the COMPLETE public tree is:

| Decision history | Actor | Legal actions / successors |
|---|---|---|
| empty | P1 | k -> P2; b -> P2 |
| k | P2 | k -> showdown; b -> P1 |
| b | P2 | f -> terminal; c -> showdown |
| kb | P1 | f -> terminal; c -> showdown |

Terminals are kk, bf, bc, kbf, kbc. P1 net utilities: kk is +1/-1 by higher
card; bf is +1; kbf is -1; called bc/kbc is +2/-2 by higher card. P2 is the
negative. Exact chip transfers and 30 terminal histories (five per deal)
must be independently checked; no ties. Key `(Kuhn rules, actor, own rank,
exact public history)` yields 12 decision information sets, not keys containing
the opponent rank. Perfect recall includes P1's earlier check at kb.

Independent uniform-snapshot one-step check: at P1 holding J initially, forced
check continuation is `-5/4`, forced bet is `-1/2`; two opponent cards each
have reach 1/6. Q=`[-5/12,-1/6]`, V=-7/24 and r=`[-1/8,+1/8]`.
At P1/J/kb, own reach is 1/2, CF reach is `2*(1/6)*(1/2)=1/6`;
Q(Fold,Call)=`[-1/6,-1/3]`, V=-1/4, r=`[1/12,-1/12]`, average numerator
increment `[1/4,1/4]`, denominator increment 1/2. These hand-derived local
fixtures require no Kuhn solver execution and detect accidental own-reach Q weighting.

### 10.1 Independent equilibrium-family value derivation

For alpha in [0,1/3], take this candidate family (each row ordered J,Q,K):

| Decision | Primary probability by own rank |
|---|---|
| P1 opening Bet | `[alpha,0,3*alpha]` |
| P1 Call after kb | `[0,alpha+1/3,1]` |
| P2 Bet after k | `[1/3,0,1]` |
| P2 Call after b | `[0,1/3,1]` |

Terminal weighting gives these P1 expected payoffs conditional on each deal:

| Ordered deal P1/P2 | Payoff |
|---|---|
| J/Q | `-1+alpha` |
| J/K | `-1-alpha` |
| Q/J | `2/3+alpha` |
| Q/K | `-4/3-alpha` |
| K/J | `4/3-alpha` |
| K/Q | `1+alpha` |

All alpha terms cancel; constants sum to -1/3, so uniform deal weighting
gives `(-1/3)/6=-1/18` chips to P1, +1/18 to P2.
Value alone is not an equilibrium proof: P1/J is indifferent between opening
actions at -1; P1/K at 7/6; P1/Q prefers Check (-1/3 versus Bet -1/2).
Facing a bet, J folds, K calls and Q's call/fold values tie at -1.
For P2 after k, J bluff/check tie at -1; Q's Check-minus-Bet is
`(1-3*alpha)/(2-4*alpha)>=0`; K's Bet is at least its Check value.
P2/Q facing b has J:K posterior 1:3 when alpha>0 and is indifferent;
other supported responses follow rank dominance. At alpha=0 the opening-bet
response is unreachable, so do not invent that posterior. These local
inequalities verify the family under perfect recall, including own-zero-reach
off-path decisions. Do not require convergence to one unique frequency table.

This independent derivation agrees with the standard Kuhn reference below.
PE5.3 must independently verify the entire legal tree, perfect recall, chance,
exact local regrets, own-reach accumulation, timing, average profile value and
appropriate equilibrium behavior; a scalar -1/18 alone is insufficient.

## 11. Feasibility, research limits and later quality gates

`1624350*1712304=2781381002400` pair-board evaluations (about 2.78 trillion)
would precede even repeated naive CFR iterations. Full traversal is the
mathematical variant, not authorization to enumerate boards per visited pair.
Do not call current exact/range equity inside every CFR iteration. Initially
integrate separately supplied, validated, budgeted payoffs and fail explicitly
on missing/invalid required positive-weight terms. Zero current action mass
does not justify pruning a required counterfactual alternative. Retain PE4
orientation/config binding, reference distinction and lack of hand attestation.

Validated precomputed exact data, reuse/caching, proven symmetry reductions and
separately validated approximations are conceptual future alternatives, each
requiring measured feasibility, its own design/review and owner approval. No
production payoff architecture is selected here. Toy correctness is not dense
real-poker feasibility, arbitrary eight-player MTT applicability or product GTO.

PE6 later defines independent policy values, legal-information best responses,
units/error budgets, representative configurations, execution budgets and
predeclared quality thresholds. Proposed reporting convention there is
`NashConv=g_SB+g_BB`, `Exploitability=NashConv/2`, both gains against the SAME
fixed average profile, in chips per hand (divide by b for BB units). No metric
implementation or threshold is approved here. Stable value, low observed
regret, one current snapshot or a toy pass alone does not establish equilibrium
or reliable real-poker strategy quality. Research output remains research-only.

## 12. Responsibilities and owner gates

| Later task | Responsibility after separate authorization | Boundary |
|---|---|---|
| PE5.2 | Signed regrets, stable matching, own-reach accumulators, numerical guards and section 8 fixtures. | No game traversal or solver run. |
| PE5.3 | Independently verified approved Kuhn traversal/CFR, timing and average strategies. | No HU solve, unique-frequency demand or quality inference from value alone. |
| PE5.4 | Connect verified components to accepted HU game and bounded payoff inputs; measure feasibility first. | No implicit equity matrix, optimization or production payoff design. |
| PE5.5 | Research current/average strategies, frequencies, available values, iteration/model/numerical/workload diagnostics. | BB precision loss and unreachable averages explicit; no production strategy promotion. |

Owner approval is required for the variant/reach/scale, simultaneous timing,
own-reach and undefined-average rules, numerical representation/support ceiling
and fixture budgets, precise Kuhn model and reference requirements. Accepting
this ADR would close only the convention gate; PE5.2–PE5.5 still need separate
authorization. PE6 quality thresholds and production promotion remain later gates.
No production/test source, dependency, CI, toolchain, accepted mathematical
specification or approved product document is changed by PE5.1. No solver,
Kuhn implementation, best response, strategy output, genuine equity, ignored
workload or matrix execution is authorized or claimed.

## 13. Review and verification record

Bounded literal rational checks independently verified the two HU rows, own-reach
7/20:13/20 fixture, six Kuhn payoff expressions at alpha=0,1/6,1/3 and the
pair-board count. These are arithmetic checks, not traversal/solver executions.
Fresh-context independent mathematical review inspected this actual proposed ADR
against all 40 requested criteria: **0 Critical, 0 Important, 0 Minor findings**.
The reviewer independently rederived general/HU reach scaling, both HU iterations,
zero-reach/own-reach fixtures, Kuhn local regrets, family value and local incentives,
and the numerical/count bounds. Review used only document/reference reads and
bounded literal arithmetic; it established no implementation or solver quality.
Baseline Git/GitHub and repository-wide scope facts were verified by the primary
agent, not independently refetched by the mathematical reviewer.

Final documentation checks verified 47 local file/anchor references in the five
changed documents, ADR index/status consistency and unchanged ADR-0005 mathematical
body after line-ending normalization. `git diff --check` and separate new-ADR
whitespace checks passed. Protected production/test source, dependencies,
toolchain, CI, approved PRD/architecture/roadmap and mathematical specification
are unchanged. Git status contains only modified README, AGENTS, ADR index,
ADR-0005 dated acceptance addendum and new ADR-0006; the index is empty.
Existing nonfatal Git ignore-access/line-ending warnings required no configuration
change. No Cargo regression/build, solver, Kuhn implementation, equity, ignored
workload or matrix execution ran. No staging/commit/push/merge/deployment.
Status remains PROPOSED pending external ChatGPT review and explicit owner
acceptance. PE5.2 has not started and remains unauthorized.

## References

- [Approved PRD](../PRD/poker-engine-prd.md)
- [Approved architecture, solver](../architecture/technical-architecture.md#10-strategy-solver)
- [Approved roadmap, PE5](../plans/implementation-roadmap.md#9-pe5--vanilla-cfr)
- [Approved roadmap, PE6](../plans/implementation-roadmap.md#10-pe6--independent-solver-verification)
- [Mathematical specification, existing executable proposal](../specifications/mathematical-specification.md#12-v02-formal-chance-and-independent-normal-form-verification-contract)
- [Accepted game/utility contract and PE4 acceptance](ADR-0005-heads-up-push-fold-game.md)
- [Original CFR paper, Zinkevich et al., 2007](https://papers.neurips.cc/paper_files/paper/2007/file/08d98638c6fcd194a4b1e6992063e944-Paper.pdf): primary reference for counterfactual regret and own-reach averaging; section 12 of our specification fixes the proposed executable convention above.
- [Hoehn et al., AAAI 2005, Kuhn analysis](https://poker.cs.ualberta.ca/publications/AAAI05.pdf): primary research reference for the equilibrium family and -1/18 value; section 10 independently derives the selected model's payoff identities.
