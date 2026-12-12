# PE6.1 — Independent Policy-Value Verification

Date: 2026-12-09 (Asia/Yerevan)
Status: READY FOR INDEPENDENT REVIEW — external review and owner acceptance pending
Scope: PE6.1 only; PE6.2 and solver-quality experiments remain unauthorized

The owner explicitly approved this written design and implementation in chat on
2026-12-09 after a fresh builder review found no material unanswered questions.
The staged plan below is executed inline with TDD; this record is the execution
ledger. The already verified requested feature checkout is retained.

## Baseline and authority

The owner explicitly accepts PE5.5 and final scoped PE5 after external review
(0/0/0), CI #68 run48299861873 and ordinary evidence255/0/3. GitHub confirms PR #8
merged with head fe232a9c124d682bbbc1ef9632e9752bd6bee0a6 at actual merge
9396f6c24b6d585e67ab9621df281e592a85d0a5. Local main, origin/main and the existing
feature/pe6-independent-verification all match the merge; preflight tree is clean.
Both CI platform jobs succeeded. Accepted PE3, CLI, PE4 and all PE5 checkpoint
ancestry checks exit0. Accepted ADR-0005/0006 mathematics is preserved. The dated
ADR-0006 acceptance addendum records the transition before implementation.

No merge, fetch, checkout, reset, staging or commit was performed. The existing
requested feature branch needs no recreation. The255/0/3 baseline is accepted
historical evidence, not a newly executed preflight test run.

## Intent and independence boundary

Independently evaluate a complete frozen HU behavioral policy in net chips and
compare it only to a matching CFR evaluation with truthful payoff-model metadata.
Policy-value agreement is not equilibrium quality, exploitability or production
certification. The two-seat equal-stack push/fold game and exact private chance
remain unchanged. There is no best response, NashConv or PE6.3 threshold here.

PE4 evaluate_whole_game already implements the independent whole-profile formula:

```text
p = 1/1624350 for a compatible ordered pair (h,v)
P_SB_fold = sum p*f(h)
P_BB_fold = sum p*q(h)*g(v)
P_called  = sum p*q(h)*c(v)
W_SB = -s*P_SB_fold + b*P_BB_fold + sum p*q(h)*c(v)*U(h,v)
W_BB = -W_SB
```

It factors SB fold mass over1326 hands, combines compatible BB fold mass per
shoving SB hand, and requests only reached positive-q AND positive-c payoffs.
It does not call the equity engine, conditional evaluators, CFR traversal,
CounterfactualEvaluation, regret matching or solver publication. Existing strict
products/divisions and compensated sums are suitable for reuse. Nonfaithful
Profile::action_policy conversion must still fail; no probabilities are repaired.

The analytic synthetic oracle uses direct terminal branch algebra and independently
derived group multiplicities. It must not call CFR reference evaluation to obtain
its own expected value. CFR evaluation may occur separately for the comparison,
with its work explicitly charged. Existing Kuhn direct terminal algebra is useful
as an independence precedent, not a source of Hold'em expected values.

## Approaches and recommendation

1. **Recommended: thin verification adapter plus narrow PE4 observability.** Reuse
   PE4 whole evaluation, expose its already-computed branch masses and add an
   opt-in counted/bounded entry point. Add a small independent analytic reference
   path for repeated constant/group-uniform fixtures and retain explicit comparison
   model binding. This preserves accepted public behavior and avoids another dense
   whole-game mathematical implementation.
2. A new dense verifier over independent binary components could support profiles
   PE4 cannot faithfully represent, but duplicates accepted evaluator functionality
   and expands numerical work. This task can explicitly reject nonfaithful PE4
   conversion as requested; broad policy refactoring is unnecessary.
3. Test-only formulas and existing PE4 calls require less production code, but
   omit reusable profile/comparison identity, checked result metadata and cumulative
   traversal controls required by the task.

The following are proposed implementation calls, not claims that code exists.
Exact helper/type names may be settled proportionately during implementation.

## Proposed components and interfaces

- Add src/verification/mod.rs and policy_value.rs, root library export and one
  tests/policy_value.rs integration target. Reuse validated Profile/ResearchResult,
  GameConfig, MatchupPayoff/BoundedPayoffs and PE5.5 ChipValue conversions.
- A frozen-policy association records CurrentAfterCompleted(T), AverageThrough(T)
  or LastUsedIteration(T) only when extracted from the corresponding existing
  ResearchResult profile. Missing average/last-used is a typed error. Arbitrary
  complete profiles can be evaluated with explicitly unspecified iteration timing.
  Copy complete profiles; verification never mutates/advances the solver.
- The supplied-payoff adapter converts each role faithfully to ActionPolicy, then
  calls the PE4 counted entry point. Return configuration/profile identity, net
  zero-sum chip values, checked BB values, three branch masses, actual usage and
  explicitly scoped work/numerical limitations. Missing results are not zero.
- Narrow PE4 addition: retain the existing evaluate_whole_game entry point and
  its formula/error behavior. A shared private implementation serves it and a new
  opt-in traversal-budget entry point. Increment compatible-visit usage before
  numerical products/callbacks; capacity exhaustion is a distinct typed workload
  failure. Failed work stays consumed; no retry. Branch readouts retain the SB fold
  and BB fold masses already computed plus a compensated accumulated called mass.
  This instrumentation cannot call CFR or change accepted utility formulas.
- A small cumulative verification budget separately tracks compatible visits,
  supplied callback usage and analytic terms where applicable. Existing provider
  capacity remains authoritative for callbacks. Failed evaluations expose consumed
  counters rather than partial successful value results. Counts do not attest
  callback internals. No execution-monitoring framework is introduced.
- Add a minimal immutable reference-model description (validated constant value or
  anchor-card matrix) and bind snapshots produced by evaluate_reference to that
  actual description. This is one-snapshot model metadata, not run-history tracking.
  General callback snapshots have no verified model description. Accepted CFR
  evaluation mathematics and snapshot timing remain unchanged.
- The independent analytic function consumes the same validated model description,
  verifies group-uniform complete role profiles and computes its own direct terminal
  expectation with independently derived pair counts. It never imports/invokes
  CFR Q/value aggregation. Unsupported factoring profiles fail explicitly; no
  silent dense fallback or inference that an arbitrary callback is constant.
- Comparison requires complete profile equality, configuration, chip units and
  matching engine-bound reference descriptions for verified same-synthetic-model
  status. A label, common Reference origin or equal iteration count is insufficient.
  Different bound models are rejected as model mismatch; missing model binding
  gives explicitly unverified consistency, even when numeric values agree.
- Report independent-minus-CFR signed/absolute deltas with checked BB conversion.
  Only predeclared bounded fixture budgets may label a discrepancy within budget.
  No generic solver-wide accuracy or production-quality status. All output is
  typed research-only; complete-showdown hand provenance remains unverified.

## Verification fixtures and predeclared budgets

Analytic fixtures: all SB fold gives masses[1,0,0], W_SB=-50; SB shove/BB fold
gives[0,1,0], W_SB=100. Uniform policies give[.5,.25,.25], with W_SB=0,-50,+50
for U=0,-200,+200. Asymmetric q=1/3,c=1/4,U=-200 gives[2/3,1/4,1/12], W_SB=-25.
These are rational expectations, not outputs obtained from the CFR oracle.

Run exactly one new three-step constant-negative trajectory. At T1/T2/T3 extract
the actual generated complete average, independently evaluate it, separately
evaluate its CFR reference snapshot under the identical explicit model, and
compare against -50,-87.5,-250/3. Never substitute last-used/current values or
extend/rerun that trajectory to force agreement. Validate extraction/read-only
behavior and undefined averages before any iteration.

For the actual PE4 nonconstant general path, use anchor As and independent pair
counts [[1275*1176,1275*49],[51*1225,0]], summing to1624350. Use the accepted
synthetic matrix [[50,-200],[300,0]], BB calls[.5,.125] and SB shoves[.25,0].
The zero-shove group deliberately leaves room for other mandatory actual-path
fixtures. Reached utility still genuinely varies between50 and-200. Prederive
all three masses and whole utility from those exact counts before executing.
Actual compatible visits/callbacks are1275*1225=1561875. A separate CFR reference
evaluation requires5202terms, not a new dense scan. No real hand abstraction.

Independent rational expectations for that chosen fixture are:
P_SB_fold=79/104, P_BB_fold=103/832, P_called=97/832 (sum1).
The reached called contribution is575/104chips, since per group0 SB hand
(1176*(1/2)*50+49*(1/8)*(-200))/1225=23 and average shove mass is25/104.
Therefore W_SB=-50*(79/104)+100*(103/832)+575/104=-4175/208chips;
W_BB=+4175/208. These references are derived before runtime verification.

Sparse actual PE4 fixtures use one positive shoving SB hand and one positive
calling BB hand, including a blocked variant. Verify exactly one or zero payoff
requests, ordered identity, terminal branches and Candidate B historical utility
-15335500/107019 with reached contribution p*q*c*U. No equity is recomputed and
no EquityResult is fabricated. Distinguish q AND c from counterfactual q OR c.

Predeclared aggregate limits per new ordinary suite:

- Compatible visits <=1624350. The nonconstant case reserves1561875; all sparse,
  error and boundary actual-path cases combined must use <=62475 more. Counts
  include compatible terminal evaluation before failed products/callbacks, not
  merely successful callback count. Do not run a separate full dense constant case.
- Callback attempts <=1630000, with all failed attempts charged. New controlled
  providers supply only explicitly synthetic/historical data, never equity calls.
- One trajectory, at most3 completed steps. At most12 constant CFR reference
  evaluations (31824terms, including the3 step snapshots and3 average evaluations)
  plus one card-model CFR evaluation (5202terms). Independent analytic branch-cell
  contributions <=1000 additional terms. Total <=38026, below50000. Pure complete-
  profile identity/group-uniform checks are reported as validation scans rather
  than hidden compatible-pair traversals or payoff reductions.
- Zero genuine equity, real payoff generation, matrices, caches, approximations,
  symmetry optimization, parallelism or ignored workloads.

Before tests, derive short analytic comparison budgets using tau_p=1e-12,
tau_U=(4*tau_p+64*EPS)*S, product/conversion counts and gamma_n. For the actual
nonconstant PE4 reduction include its reached pair count and compensated reduction
rounding, plus the separate CFR oracle's bounded error. These are fixture-specific
engineering budgets, never a PE6.3 quality threshold. No post-result widening.

Numerical/error tests include minimum/odd/max stacks, +/-S and zero, tiny positive
mass, required joint product/chance underflow, nonfaithful conversion, nonfinite/
invalid normalization seams and inherited BB precision loss. Test missing/wrong
payoffs, config/policy/model mismatches, provider failure and request/traversal
limits. Use private typed fixtures where invalid production state is unconstructible;
do not weaken accepted constructors or numerical checks.

## Implementation sequence after owner design approval

A: profile association/research result and analytic branch fixtures RED/GREEN.
B: narrow PE4 reuse/counting and sparse/blocker/error fixtures RED/GREEN.
C: independent analytic model comparison, one generated trajectory and nonconstant
actual-path fixture RED/GREEN, with common-model and unverified provenance cases.
D: remaining numerical/work accounting; ordinary255-test baseline plus new target,
mandatory census, fmt, strict Clippy, locked all-target check and diff/status checks;
minimal README/AGENTS/ADR/index updates and fresh implementation review against
all35 requested criteria. No automatic phase acceptance or PE6.2 work.

Update this record with actual evidence, all20 acceptance criteria and final
review findings. Existing accepted PE5 workloads keep their own separate limits.
Final genuine-payoff feasibility remains unresolved:1624350deals times1712304boards
is2781381002400 pair-board evaluations. No implementation or workload has begun
at design preparation; no checks beyond read-only baseline/inspection and document
whitespace/preservation checks are claimed. No staging, commit, push, merge or deploy.

## Implementation ledger and actual evidence

Stages A-C and the numerical part of D are implemented. Observed focused TDD:
A failed compilation at the missing verification module/types, then analytic
branch/frozen-policy fixtures passed; B failed at the missing supplied evaluator
and traversal error, then actual sparse/blocker/error paths passed; C failed at
missing comparison/control-provider interfaces, then generated averages and
nonconstant verification passed; D failed at missing numerical/activity metadata,
then boundary fixtures passed. Additional already-correct validation coverage is
not represented as having failed first. All expectations and comparison envelopes
were written before observing the new evaluations.

Actual public interfaces: FrozenPolicy::from_profile/from_research,
VerificationBudget::new/used, evaluate_analytic, evaluate_supplied,
evaluate_supplied_reference, compare, PolicyValue, PolicyComparison,
VerificationWorkload, VerificationError, NumericalStatus and ComparisonProvenance.
The controlled supplied-reference adapter constructs the actual PE4 provider from
the immutable model; it never accepts a caller label as evidence. PolicyValue
contains complete profile/timing, config, three branch masses, ChipValue pairs,
origin, optional actual model identity and per-operation work. Complete matching
profiles/config/units are required for comparison; model mismatch rejects, missing
binding remains UnverifiedPayoffModel with no within-budget certification.
PolicyComparison retains signed/absolute chip differences, checked BB values,
complete profile, specified comparison budget and research-only classification.

ReferenceModel now exposes immutable validated ReferenceIdentity/Description;
evaluate_reference binds that actual identity to its returned Snapshot. General
callback snapshots retain None. No CFR Q, reference aggregation, signed regret,
matching, averaging or publication formulas change. Snapshot binding attests one
synthetic evaluation, not full solver history or real-poker provenance.

PE4 additions are branch readouts and an opt-in TraversalBudget with
evaluate_whole_game_counted, sharing the original terminal formula implementation.
Compatible visits are charged before products and callbacks. Provider request
capacity remains independent. Failed calls preserve charged visits and actual
provider attempts; validated reference responses are counted separately from
failed callback attempts. Adapter-local remaining visit capacity is charged back
to the same cumulative VerificationBudget on both success and error. Counters
are per-budget/per-operation, not inferred solver lifetime. External callback
internals remain unobserved; this engine path initiates zero equity calls.

### Important compatibility defect found and corrected

Primary review found one Important omission in the initial new branch diagnostic:
using checked division for an extra called-mass readout could reject an expectation
the legacy PE4 evaluator accepted. A new runtime regression was observed RED with
NumericalDynamicRangeUnsupported("chance weighting"). With one sparse reached
pair, q is f64::from_bits(812176), c=1, U=0: q/1624350 rounds to the minimum
subnormal, but q/1225 rounds to663 minimum-subnormal units, and663/1326 rounds0.
The legacy called weighted expectation is supported; the extra aggregate readout
is not representable. This is a diagnostic issue, not authorization to change
accepted mathematical behavior.

Ruling: WholeGameEvaluation::branch_masses returns Option. Unsupported additional
metadata returns None without a new legacy error or fabricated zero. The new
verification adapter requires complete masses and returns its own typed numerical
unsupported failure after retaining work. The regression passed GREEN, verifying
both legacy acceptance and adapter failure. All original checked value arithmetic
is retained. One legacy visit is independently accounted from the fixture's single
positive compatible pair; a second counted visit tests the adapter. The independent
reviewer statically re-reviewed the correction and ran that exact test once;
it found no additional defect. Record1Important found/resolved,0unresolved rather
than erasing the initial omission.

### Independent fixture outcomes

| Fixture | Independent result |
|---|---|
| All SB fold, arbitrary BB | Masses[1,0,0], W=[-50,+50],0callbacks/visits through actual PE4 path. |
| SB shove, BB fold | Masses[0,1,0], W=[100,-100],0callbacks/visits; blinds are not subtracted twice. |
| Uniform, U=0/-200/+200 | Masses[.5,.25,.25], SB values0/-50/+50 by independent analytic terminal algebra. |
| q=1/3,c=1/4,U=-200 | Masses[2/3,1/4,1/12], W_SB=-25. |
| Sparse Candidate B | AsKh vs QcQd, q=.25,c=.75, U=-15335500/107019 historical reference only. Called mass3/(16*1624350); W_SB=-50+150*(.25/1326)+(U-100)*called_mass. Exactly1ordered request. |
| Sparse blockers/zero actions | Overlapping designated hands or q=0 or c=0 require0payoffs. No BB posterior is fabricated. |
| Nonconstant actual PE4 path | Counts/masses above; SB=-20.07211538461538, BB opposite; actual supplied/model-bound path and CFR snapshot agree, delta0. |

Generated average verification uses exactly one three-step trajectory in the new
suite, preserving solver state during extraction/evaluation/comparison:

| T | Independent SB | CFR average-profile SB | Independent-minus-CFR |
|---|---|---|---|
| 1 | -50 | -50.00000000000001 | 7.105427357601002e-15 |
| 2 | -87.5 | -87.5 | 0 |
| 3 | -83.33333333333333 | -83.33333333333333 | 0 |

Each comparison uses the actual generated average Profile, not the last-used
iteration profile. Stale/different used policies reject. Same profile with
U=0 versus U=-200 rejects ModelMismatch despite common Reference origin.
A no-showdown callback result compared with the matching bound third-used
snapshot remains unverified even at zero discrepancy. Undefined averages/last-used
profiles before iteration1 reject instead of substituting current. No rerun or
extended trajectory was used to repair disagreement; focused and mandatory
ordinary regression invocations each retain the same bounded test definition.

### Numerical and workload disposition

Minimum3/1/2, primary1000/50/100, odd101/3/7 and S=2^52 configs preserve +/-S and
zero endpoint expectations. Positive/negative minimum subnormal chip values
remain available through analytic pure-call evaluation and explicitly yield
BbConversion::PrecisionLoss at b=100. No PE4 utility conversion is changed.
Positive-product and chance underflow fail explicitly before callback; nonfaithful
role conversion fails before work. No clipping/floors. Private fixtures reject
nonfinite/out-of-bound values, invalid terminal masses/normalization and unsupported
short reductions without exposing unchecked production constructors. Missing data,
wrong ordered hand/config, provider error77 and callback/traversal capacity failures
retain original typed causes and consumed activity. Solver state is read-only.

Literal short fixture checks use gamma128 times chip/probability scale. Comparison
budgets are predeclared as gamma_(16*N+16384)*1000+2*tau_U(1000), where N is actual
reached dense pair count (0 for analytic repeated reference comparisons). Up to16
rounded operations per reached pair plus16384 for reference/profile reductions
conservatively cover normal fixture products, chance and reductions, and both
evaluators' discrepancy. The dense envelope is conservative; literal mass checks
remain much tighter. Runtime mass normalization keeps tau_p=1e-12. No tolerance
was widened after results. These budgets are engineering consistency checks,
not error guarantees for arbitrary dynamic range or PE6.3 strategy thresholds.

Actual new ordinary-suite work:

- 1,561,885 compatible visits: 1,561,875 nonconstant + 1 historical + 5 error-prefix
  + 2 underflow + 2 compatibility regression (one counted, one manually established).
- 1,561,882 callback attempts; 1,561,878 validated reference responses. Failed attempts
  stay consumed; underflow/zero/traversal-cap rejection can have visits but no callback.
- 21,114 CFR analytic terms (6 constant evaluations * 2,652 + 1 card evaluation * 5,202)
  plus 27 independent branch-cell terms (6 analytic base + 14 boundary + 4 trajectory/
  model-mismatch + 3 card cells) = **21,141 total**, below 38,026/50,000 ceilings.
- 3 completed solver steps; 0 genuine equity, real payoff generation or matrices.

All new visits stay below1624350 and callbacks below1630000. Identity/group
validation scans are not hidden compatible-deal traversals. Existing accepted
PE5 workloads retain separate budgets. No complete genuine payoff source or
its practical generation cost is established by these synthetic checks.

## Acceptance checklist and final verification

| Predeclared task criteria | Scoped disposition |
|---|---|
| 1-2: baseline and final PE5 acceptance | Verified actual merged checkpoint/ancestry and explicit owner record; all 255 prior passing tests preserved. |
| 3-4: independence | Supplied path calls PE4 terminal algebra; analytic path uses separate terminal branch cells. Neither obtains its own value from CFR traversal/Q/regret calculations. |
| 5-7: complete profile/chance/net orientation | Frozen complete value identity, exact compatible law, normalized terminal masses and opposite net-chip values. |
| 8-10: generated averages/common semantics/provenance | One three-step average trajectory; bound actual model identity matches, different models reject and arbitrary callbacks stay unverified. |
| 11-12: q AND c/missing data | Actual sparse/zero/blocker/underflow fixtures; required missing inputs fail typed without retries. CFR q OR c semantics remain unchanged. |
| 13-15: sparse/historical/nonconstant | Actual PE4 paths and independent rational expectations above; no genuine equity recomputation. |
| 16-17: numerical/read-only | Config/endpoints/subnormals/invalid-state seams; unsupported states explicit, no clipping, solver state unchanged. Legacy error/value behavior preserved after corrected diagnostic omission. |
| 18-20: workload/no genuine data/no quality claim | All counters within separate approved caps, research-only outputs; no best response, exploitability, NashConv or equilibrium certification. |

The canonical ordinary selection, appending only `--test policy_value`, passed:
**264 passed / 0 failed / 3 existing intentionally ignored, 21 targets**.
This retains all 255 prior passing tests and adds eight integration tests plus
one private validation/arithmetic test. Mandatory exhaustive five-card census
passed (10.31 seconds in this run). New integration target passed in 6.23 seconds,
including assertions; these timings are test observations, not performance claims.
No ignored workload or genuine CLI smoke calculation ran.

After the final source fix, formatting check, strict all-target locked Clippy
and locked all-target check all passed. README, AGENTS and CI canonical selections
are identical and append one target only. No platform, matrix, shell, compiler,
toolchain, permission or dependency change. Whitespace and preserved accepted-body
checks are recorded at finalization. CI #68 certifies the accepted PE5 checkpoint;
remote CI for these uncommitted PE6.1 changes has not run.

Fresh-context review checked all 35 requested implementation criteria against
actual source/tests/diff and independently derived mathematics. It initially
ran the seven-test integration suite and private test, then re-reviewed the
primary-discovered compatibility fix and ran the added eighth test exactly once.
Those reviewer tests all passed; it ran no full ordinary/old dense HU suite or
genuine equity. The final ordinary/lint/build and historical RED evidence are
primary-agent evidence, not reviewer reruns. The primary discovered **1 Important**
compatibility omission and resolved it; the independent reviewer found no additional
source defect and verified the fix. Final read-back confirmed all 35 review checks
and all 20 scoped acceptance criteria, with **0 unresolved Critical, Important or
Minor findings**. External ChatGPT review and explicit owner acceptance remain
separate required gates; implementation review is not owner acceptance.

Practical genuine HU policy verification still requires an approved consistent,
sufficiently complete genuine payoff source and its feasibility decision. The
approximately 2.78 trillion naive pair-board evaluations are not authorized or
performed. Conditional numerical limits, arbitrary callback provenance and general
solver accuracy remain unresolved beyond scoped fixtures. PE6.2 has not started;
no PE6 completion, strategy-quality threshold or production approval is claimed.

Final Git status: ten modified tracked files (CI, AGENTS, README, ADR-0006,
ADR index, PE4 direct evaluator instrumentation, HU evaluation/model/export
metadata and root library export), plus four new files (this record, verification
module root, policy_value implementation and policy_value integration tests).
Nothing is staged. Branch and HEAD remain the verified merged baseline. Diff
whitespace, new-file whitespace, canonical selection equality and accepted ADR
mathematical-body preservation checks pass. Protected product documents,
dependencies/toolchain, CFR/Kuhn/equity/utility/chance/game math and solver/results
implementations are unchanged. Existing Git ignore-access/CRLF warnings required
no configuration change. No stage, commit, push, merge or deploy.

**PE6.1 — READY FOR INDEPENDENT REVIEW.**

## Owner acceptance — 2026-12-10

The product owner's PE6.2 request explicitly accepts PE6.1 at
`9d8be55148d3c38da1cf484ab6818b6ce159da49`, after external ChatGPT
review with 0 Critical / 0 Important / 0 Minor findings and successful CI #70
(run `48401123278`) on both existing platforms. Accepted ordinary evidence is
264 passed / 0 failed / 3 ignored. Read-only baseline checks for PE6.2 confirmed
this HEAD, accepted PE3–PE5 ancestry and successful CI jobs. PR #9 remains open;
continue on `feature/pe6-independent-verification`. Historical implementation
evidence above is preserved. PE6.2 alone is now authorized, subject to its design
approval and bounded verification gates; PE6.3 remains unauthorized.
