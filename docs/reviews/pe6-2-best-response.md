# PE6.2 — Independent legal-information best response

## Status and baseline — 2026-12-10

**OWNER-APPROVED DESIGN — implementation authorized 2026-12-10.** The owner
approved the written design and explicitly instructed implementation. Statements
below about proposed fixtures and allocations remain plans until executed evidence
is recorded. No task acceptance or strategy-quality approval follows.

The owner explicitly accepted PE6.1 in the PE6.2 request: external review 0
Critical / 0 Important / 0 Minor; ordinary baseline 264 passed / 0 failed /
3 ignored. The working tree was clean at
`9d8be55148d3c38da1cf484ab6818b6ce159da49` on
`feature/pe6-independent-verification`. PR #9 is open and unmerged. CI #70,
run `48401123278`, completed successfully on both existing platforms, including
mathematical regressions, formatting, Clippy and compilation. Accepted PE3
`3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`, PE4
`3ef786a7ab49c22693c77d8664461686c64b1741`, PE5
`9396f6c24b6d585e67ab9621df281e592a85d0a5` and PE6.1 checkpoints
are ancestors of HEAD (each `merge-base --is-ancestor` exited 0).
Git reports an existing nonfatal inability to read the user ignore file; no
configuration change is needed. Continue on this feature branch.

## Intent, scope and approach

Calculate each player's complete legal unilateral response against a frozen
opponent, preserving the accepted exact-card game and independent verification.
All outputs remain research results. The original profile and solver are immutable.
No CFR Q/regret evaluator supplies response action values. No combined NashConv,
exploitability, quality threshold, genuine payoff generation or later phase is added.

The task already prefers the following narrow architecture, which is recommended:

1. Adapt accepted PE4 conditional evaluators for general supplied-payoff rows;
   assemble complete responses using the same row-selection and aggregation code.
2. Derive separate constant/card-partition response algebra only for actual,
   immutable synthetic `ReferenceModel` identities. Verify complete response
   profiles using PE6.1's independent direct terminal reference evaluator.

An entirely new general conditional evaluator would duplicate accepted stable
normalization and underflow handling. A CFR-Q-based response would violate
independence. Neither is recommended. The thin adapter leaves PE4 mathematical
behavior and existing uncounted APIs unchanged. There is no generic game framework.

## Proposed module and interfaces

Add `verification::best_response` and `tests/best_response.rs`. Names below are
proposed; equivalent focused names may be settled during implementation.

- `evaluate_information_set`: a selected legitimate own-hand observation,
  original `FrozenPolicy`, bounded supplied payoffs and cumulative response budget
  produce one immutable response row. This is explicitly not a complete response.
- `evaluate_supplied`: responding position, frozen profile, bounded source and
  cumulative budget produce all 1326 rows and a complete unilateral response.
- `evaluate_analytic`: the same complete result for a validated constant or
  card-partition model, after checking the fixed opponent's group uniformity.
- Response verification accepts an independently evaluated `PolicyValue` and
  validates its complete unilateral profile, configuration, responding position
  and actual model identity before comparing values.
- Gain comparison additionally validates the original baseline profile and common
  model. It returns the signed individual difference, never a sum across players.

Private result construction prevents forged row/profile associations. A complete
result retains the original frozen profile and relationship, configuration,
position, all legitimate information keys, selected pure strategies, conditional
values/reach/statuses, complete response profile, whole-game chip value, checked BB
readout, origin/model identity and per-operation workload. A selected row cannot
be passed off as a complete result. The opponent's two binary components are
copied unchanged; only the responding position is replaced. Profile validation
continues to reject incomplete or invalid representations.

Reuse `VerificationWorkload` and bounded payoff usage. A focused response budget
holds cumulative visits and analytic terms with PE6.2 ceilings; do not raise the
accepted PE6.1 `VerificationBudget` 38026-term ceiling. The provider retains its
own cumulative callback capacity. Record callbacks and successfully validated
reference answers even when a later operation fails. No capacity reset or retry.

## Equations and independence

For fixed BB components fold `g(v)` and call `c(v)`:

`Fold_SB(h)=-s`

`Shove_SB(h)=sum_compatible [g(v)*b+c(v)*U(h,v)]/1225`

`BR_SB=sum_h max(Fold_SB(h),Shove_SB(h))/1326`

SB supplied rows use PE4 `evaluate_sb` with no own-policy restriction. Required
payoffs depend on `c>0`, regardless of original SB shove probability.

For fixed SB components fold `f(h)` and shove `q(h)`:

`Z(v)=sum_compatible q(h)/1225`

`Call_BB(v)=sum_compatible [q(h)/sum_compatible q] * (-U(h,v))`

`BR_BB=s*sum_h f(h)/1326 + sum_v Z(v)*max(-b,Call_BB(v))/1326`

BB supplied rows use PE4 `evaluate_bb`; required payoffs depend on `q>0`,
regardless of original BB call probability. PE6.1 fixed-profile verification still
uses `q>0 AND c>0`. No board chance is multiplied into supplied expected payoffs.

The maximum is taken once per legitimate own-hand/public-history information set,
after aggregating all compatible hidden opponents. It never observes the actual
opponent hand to choose an action. All canonical 1326 own hands are represented.
Independent response verification evaluates the unilateral profile through
terminal branch algebra, not by reusing selected maxima as its expectation.

Faithful PE4 role-policy conversion must reject any loss of independently retained
binary components. The analytic path reads both components directly. It checks
only assumptions needed for the fixed opponent; the original responder need not
be group uniform. PE6.1 analytic baseline verification may separately reject an
unsupported nonuniform complete profile rather than silently factor it.

## Selection, uncertainty and provenance

Proposed deterministic conventions: Fold for exactly equal computed values; Fold
as a labeled fallback for unreachable BB decisions. Unreachable rows contain no
posterior or Call EV, contribute zero reached value and do not claim Fold is
superior. Positive representable reach is never treated as zero by a cutoff.

Separate computed ordering (strict / equal / unreachable) from certification
(fixture-budget resolved / unresolved / input accuracy unverified). A small
computed difference remains its signed difference; it is not converted into an
exact tie. The computed maximum still determines the candidate action when
ranking is numerically unresolved. Arbitrary supplied-payoff accuracy cannot be
certified by the comparison tolerance. Preserve PE4's comparison-resolution
reference and label its limits.

Controlled synthetic model construction can attest actual model identity;
arbitrary callback identity, labels and reference origins cannot. General supplied
results stay model-unverified. Comparing differing bound models fails explicitly.
Unknown-model gains are unverified or unavailable, never certified. Model-verified
gain comparison retains a small negative observed value with uncertainty; a
negative beyond a predeclared justified budget is a verification failure. Callback
internals remain unobserved and complete-showdown input does not attest hand
provenance. Engine-originated genuine equity calls are zero.

## Bounded general-path coverage

PE4 conditioning currently scans exactly 1225 compatible opponents for every
selected information set, even when only a few have positive action mass.
Callbacks then visit only the positive conditioned support. Callback counts are
therefore not a measure of compatibility work.

Before each validated row adapter starts PE4 conditioning, reserve 1225 compatible
visits atomically from the cumulative response budget. Insufficient capacity
rejects before starting the row. Charge the full scan on subsequent normalization
or provider failure: the chance iterator has already completed its scan. Validate
observation/configuration/conversion before reservation. Record source usage
deltas on both success and failure. The ledger distinguishes canonical candidate
checks (1326 per scan), compatible visits (1225), posterior entries and callbacks;
processing an already conditioned entry is not a second compatibility scan.
No accepted chance or PE4 arithmetic needs to change for this instrumentation.

A complete nonzero supplied response consequently costs 1624350 visits per player.
The new ordinary suite must not execute both such traversals. Instead it tests
both shared general row paths with independent selected-hand fixtures, complete
analytic profiles through the common assembler, and complete supplied structural-
zero cases. A validated globally zero opponent primary action can be recognized
before conditioning: SB has Shove=b for every hand when nobody calls; BB is
unreachable for every hand when nobody shoves. These exact zero proofs inspect
1326 policy entries, not private pairs, and must still validate source config and
policy conversion. Nonzero or merely tiny mass never takes this shortcut.

This deliberately does not claim runtime verification of a new complete nonzero
general dense response. The row evaluator, canonical assembly, aggregation,
opponent preservation and independent terminal checks are exercised separately.
A fresh design and implementation reviewer must assess whether this is meaningful
coverage of both paths under task section 35. If it is not, stop and request a
specific additional budget rather than executing extra traversals.

## Independent expected fixtures

All primary fixtures use S=1000, s=50, b=100. These are rational expectations,
not measured results.

| Model/profile | Baseline SB | SB response | BB response | Individual gains SB; BB |
|---|---:|---:|---:|---:|
| U=0, uniform | 0 | 50 | 25 | 50; 25 |
| U=-200, uniform | -50 | -50 (computed tie → Fold) | 125 | 0; 75 |
| U=-200, SB Fold / BB Call | -50 | -50 | 50 (all BB rows unreachable) | 0; 0 |
| U=-200, actual T1 average | -50 | -50 | 125 | 0; 75 |
| U=-200, actual T2 average | -175/2 | -50 | 125 | 75/2; 75/2 |
| U=-200, actual T3 average | -250/3 | -50 | 100 | 100/3; 50/3 |

Run one cumulative three-step trajectory, freeze each actual average and use the
same baseline profile for both deviations. Do not impose monotonic individual
gain improvement. Verify all exact response hands, including tie/unreachable
status, unchanged opponent and legitimate public histories.

For anchor As, independent counts are 1275/51 own hands and compatible counts
[[1176,49],[1225,0]]. With q=[1/4,3/4], c=[1/2,1/8] and
U=[[50,-200],[300,0]]:

- SB Shove values: [149/2,200], both above Fold=-50; respond Shove throughout.
- BB reach: [27/100,1/4]; posterior for own without As is [8/9,1/9],
  and for own with As is [1,0]. Call values [-700/9,200] both exceed -100.
- Baseline SB=-2675/208; baseline BB is its negative.
- BR_SB=4125/52; BR_BB=475/26, including SB-fold contribution 475/13.
- Individual gains: SB=1475/16 and BB=1125/208.

These are explicit synthetic conditional-count identities, not genuine poker
abstraction. Every exact hand must match its group-specific values and action.

Selected general fixtures additionally cover:

- SB clairvoyance trap: two compatible calling hands with U=+1000/-1000,
  all others folding. Legal Shove=122300/1225, while per-hidden-hand maximization
  incorrectly adds 950/1225. One fixed selected own-hand action must survive
  changes in the actual hidden hand. Include the analogous BB opposite-payoff
  posterior example: equal positive shove weights give Call=0, whereas seeing
  the losing hidden hand would permit a spurious Fold improvement.
- BB nonuniform posterior: q=[1,1/2,0] on selected compatible hands and zero
  elsewhere, BB payoffs [+1000,-1000]; posterior [2/3,1/3], reach=1.5/1225,
  Call=1000/3. Blocked-only positive mass makes the selected BB row unreachable.
- Historical As Kh / Qc Qd reference U_SB=-15335500/107019; verify selected
  SB shove contribution, BB Call orientation and sparse reach without recomputing
  equity or manufacturing EquityResult. This is not a complete genuine response.
- Explicit q-AND-c versus c-only versus q-only required-payoff distinctions,
  missing/wrong/invalid payoffs, original responding probabilities zero, provider
  errors, exhausted capacities, preserved original state and consumed side effects.
- Config/profile/model/response association failures, unverified arbitrary source,
  nonfaithful conversion, tiny positive and structural-zero reach, unsupported
  normalization/product/division dynamic range and BB precision loss.

## Numerical budgets and proposed workload allocation

Derive fixture budgets before executing tests. Let u=EPSILON/2 and
gamma(n)=n*u/(1-n*u). Use exact rational constants independently converted to f64.
For bounded ordinary conditional fixtures use a conservative bound
`8*tau_U(S)+gamma(16*1225+128)*S`, accounting for probability normalization,
weighted products and conditional reductions. Whole-response checks add
`gamma(8*1326+128)*S` to the maximum conditional bound; terminal comparison adds
the separately derived direct-terminal bound; gain subtraction adds baseline
and response bounds plus `2*u*S`. Analytic group checks use their actual bounded
operation count, no larger than the conservative general bound. Posterior sums
retain tau_p=1e-12; normalization tolerances do not certify input accuracy.
Endpoint/exact identities get exact checks where their operations are exact.
Near-tie fixtures choose differences relative to these predeclared bounds and
assert unresolved status rather than widen tolerance. Extreme/subnormal fixtures
assert explicit unsupported/precision-loss semantics where relative-error bounds
do not apply. Test S/b/s = 3/2/1, 1000/100/50, 101/7/3 and S=2^52.

Allocate the new ordinary test workload as ceilings, not claims of execution:

| Work category | Compatible visits | Callback attempts | Analytic terms |
|---|---:|---:|---:|
| Both supplied row paths, selected and error fixtures, including independent PE4 checks (at most 200 row scans) | 245000 | <=245000 | 0 |
| Sparse PE6.1 terminal/association verification, including failures | <=100000 | <=100000 | <=1000 |
| Complete analytic response rows, numerical configs and profile verification | 0 | 0 | <=55000 |
| One actual three-step constant-reference CFR trajectory | 0 | 0 | 7956 |
| Reserved bounded additions, declared before execution | <=100000 | <=100000 | <=5000 |
| Proposed aggregate ceiling | <=445000 | <=445000 | <=68956 |

The authorization ceiling remains 1624350 visits / 1630000 callbacks / 75000
terms, one cumulative three-step trajectory, zero genuine equity. Count analytic
row/opponent-group contributions even if repeated or zero; no dense work is hidden
behind a reference label. PE6.1 verification and independent PE4 oracle work count
in this new ledger. Existing accepted test workloads retain their separate caps.
Use aggregate test assertions plus per-operation consumed diagnostics; record
manual fixture/oracle work explicitly. No new workload is executed before approval.

## Implementation and review gates

After design approval invoke the required writing-plans skill and execute task
stages A–E with actual RED/GREEN evidence. Resolve representation, conditional
fixtures, complete policies/terminal verification, gains/numerics, then ordinary
regressions and fresh independent implementation review. Builder details such as
helper names and test grouping may be settled without expanding this architecture.

Append `--test best_response` to the existing ordinary selection in README,
AGENTS and CI, preserving platforms/matrix/shell/toolchain/permissions. Retain
all 264 prior passing tests and the exhaustive census. Run formatting, locked
all-target Clippy with -D warnings, locked all-target check, diff whitespace and
Git status. No ignored tests, genuine calculation, CLI smoke or unbounded work.
Minimal documentation records actual APIs/evidence and task acceptance criteria;
accepted mathematical/product documents remain unchanged.

Practical genuine response verification still needs an approved consistent,
sufficiently complete genuine payoff source and a PE6.4 feasibility decision.
Synthetic coverage does not establish that prerequisite or solver-scale accuracy.
PE6.2 implementation will await external ChatGPT review and owner acceptance;
PE6.3 remains unauthorized. Nothing is staged, committed, pushed or merged.

## Fresh builder check and design handoff

A fresh-context Rust/poker-math builder reviewed this design, the task and
relevant existing source read-only. Outcome: **nothing important left**. The
reviewer independently confirmed every listed nonconstant rational expectation,
the 1225-visit reservation boundary and the meaningful bounded coverage of both
general paths. This is a design feasibility check, not implementation review or
executed mathematical evidence. It found no owner-only unresolved decision.

Proposed calls for owner approval are the thin PE4 adapter plus independent
synthetic algebra, Fold tie/unreachable conventions, separate computed ordering
and uncertainty, complete analytic/structural-zero plus selected general coverage,
and the declared workload allocation. Implementation has not started.

Final design-preparation Git status: modified
`docs/reviews/pe6-1-independent-policy-value.md`; untracked
`docs/reviews/pe6-2-best-response.md`. No other files changed. Tracked diff
whitespace and new design trailing-whitespace checks pass. No tests/builds ran.

## PE6.2 implementation plan and execution ledger

> For agentic workers: use superpowers:executing-plans, inline implementation
> with TDD and one fresh independent implementation review at the end.

**Goal:** independent complete legal-information SB/BB responses and separately
verified individual gains within the approved synthetic workload allocation.
**Architecture:** PE4 conditional row adapter, common pure-response assembler,
independent explicit-model conditional algebra and PE6.1 terminal verification.
**Tech stack:** existing Rust 1.100.1 / edition 2024 / standard library only.
**Spec:** this owner-approved design and PE6.2 task sections 1–44.

Global constraints: existing feature branch; preserve accepted math and toolchain;
no dependencies, equity, dense new experiments, staging, commits or later phases.
Use this focused record as the plan/ledger instead of duplicate roadmap or shell
workflow infrastructure. The owner's implementation approval covers inline
execution. Existing branch isolation is explicitly required by task section 2.

Review focus: nonfaithful binary conversions; original responder zero-probability
deviations; blocked-only posterior support; failed-provider accounting; complete
profile/model association. Each is pinned in the staged tests below.

### A — Constant response rows and common complete assembly

Files: new `src/verification/best_response.rs`, export in `src/verification/mod.rs`,
new `tests/best_response.rs`.
Interfaces: `ResponseBudget::new/used`, `evaluate_analytic(policy,position,model,
budget) -> BestResponse`; immutable response/row accessors, complete profile.

- [ ] RED: constant reference test asserts all 1326 keys, Fold/Shove/Call values,
  U=0 responses 50/25, U=-200 responses -50/125 and unreachable 50.
- [ ] Run `cargo test --locked --test best_response constants` (expected missing
  new interface / failing fixture before production implementation).
- [ ] Implement independent conditional group algebra and common assembler with
  exact tie/unreachable distinctions, compensated checked reductions.
- [ ] Run the same selection; require independent expected values to pass.

### B — General PE4 row adapter and complete structural-zero paths

Interfaces: `evaluate_information_set(policy,observation,source,budget)` and
`evaluate_supplied(policy,position,source,budget)`. Complete and selected results
have distinct types; errors retain typed provider failures and consumed usage.

- [ ] RED: clairvoyance, posterior, historical and required-payoff fixtures,
  bounded row capacity/failure usage, nonfaithful conversion and zero-support
  complete response tests. Run only this new filtered test group.
- [ ] Implement validated PE4 adapter, atomic 1225-visit reservation, usage capture
  on failure and common complete assembly. Pure-zero support bypasses pair scans.
- [ ] GREEN: both supplied paths produce independent selected expectations and
  whole structural-zero profiles with unchanged opponents.

### C — Independent response verification and gains

Interfaces: `verify_response(response,PolicyValue,bound)` and
`individual_gain(response,baseline,verified_response,bound)`; signed checked chip
readouts, complete identity checks, actual-model or unverified provenance.

- [ ] RED: separate PE6.1 response/baseline evaluation, partition expectations
  -2675/208, 4125/52, 475/26, gains1475/16 and1125/208, wrong profile/model errors.
- [ ] Implement immutable comparison results, no false callback attestation,
  negative-beyond-budget failure and exact unilateral association validation.
- [ ] GREEN: complete terminal expectations agree with selected-action assembly.

### D — Average profiles, numeric boundaries and ledger

- [ ] RED: one cumulative actual three-step U=-200 average trajectory asserts
  all task values/gains; numeric configs/endpoints/near-tie/tiny reach, unsupported
  dynamic range, BB precision loss and preservation of original state.
- [ ] Implement remaining numerical/status details; do not alter tolerances or
  accepted game/CFR math. Count every fixture's actual new work cumulatively.
- [ ] GREEN: new test target within445000 visits/callbacks and68956 total terms,
  including7956 trajectory terms and PE6.1/oracle fixture work; zero equity.

### E — Ordinary verification, docs and independent review

- [ ] Append only new target to README/AGENTS/CI ordinary selection. Update phase
  status to PE6.1 accepted / PE6.2 implemented pending review / PE6.3 unauthorized.
- [ ] Run established 21-target ordinary command plus `--test best_response`;
  preserve264 passing tests,3ignored,census; fmt,strictClippy,check,diff/status.
- [ ] Fresh reviewer checks task's40criteria against actual source/tests/diff and
  independent math. Fix substantive findings with RED/GREEN evidence and final
  applicable regression verification. Report external review/owner gate pending.

Pre-flight: A supplies immutable rows/profile assembly to B and C; C comparisons
feed D trajectory checks. All consume the same FrozenPolicy/config/model identity
and VerificationWorkload; no conflicting interfaces. No source changes to accepted
PE4/CFR algorithms are planned. All initial task steps are pending execution.

## Implementation execution evidence — 2026-12-10

Owner approval: “Approve design and implement PE6.2.” Inline execution retained
the existing task-required feature branch. No further permission was needed for
the authorized implementation. The plan/ledger above is retained as the original
checklist; the evidence below records actual progress rather than rewriting it.

### RED/GREEN and rulings

| Stage | Actual RED | Actual GREEN |
|---|---|---|
| A | `cargo test --locked --test best_response constants` exited1: missing `verification::best_response`. | Same selection passed1test after independent constant/group algebra and common complete assembly. |
| B | `cargo test --locked --test best_response supplied` exited1: missing `evaluate_information_set` and `evaluate_supplied`. | Same selection passed3tests after the PE4 adapter, retained accounting and structural-zero complete paths. Additional selected numeric and complete failure-prefix checks passed. |
| C | `cargo test --locked --test best_response partition` exited1: missing verification/gain APIs. | Same selection passed after implementation and correction of the test model setup described below. |
| D | `cargo test --locked --test best_response numerical` exited1: missing explicit numerical-status accessor. | Same selection passed. Actual generated-average selection passed separately: one cumulative three-step trajectory,7956 training terms. Two private invariant/reporting tests passed. |

Initial RED checks were compiler-level absence of the planned interfaces, not
numerical failures. Remaining boundary tests exercised already implemented
behavior; no artificial source regression was introduced to make them fail.

Ruling: one partition identity test originally attempted PE6.1 constant-model
factoring of a still group-varying complete opponent profile. PE6.1 correctly
returned UnsupportedProfile before comparison. Use a *different card-partition*
model for the model-mismatch assertion, preserving supported group assumptions.
The corrected test's terminal term assertion is27. No accepted implementation,
fixture expectations or numerical tolerances changed to obtain that pass.

Ruling: augment the approved bounded general coverage with a one-row complete-
path failure prefix for each position. Both must fail before publishing a result
when cumulative traversal capacity ends, retaining one callback each. This adds
2450 visits/two callbacks and stays within the allocation; no dense completion.

### Actual implementation interfaces

`verification::best_response` publicly provides:

- `ResponseBudget::new(pair_limit,term_limit)` / `used()`; task ceiling checks,
  cumulative compatible visits, callbacks, validated reference answers and terms.
- `evaluate_information_set(original,observation,source,budget) -> ResponseRow`:
  exact selected legitimate key, conditional values/reach, candidate pure action,
  computed ordering, separate `ranking(optional_bound)`.
- `evaluate_supplied(original,position,source,budget) -> BestResponse`: complete
  1326-row candidate and unilateral profile; zero-support proof avoids pair work;
  nonzero general completion remains available under explicit cumulative capacity.
- `evaluate_analytic(original,position,model,budget) -> BestResponse`: actual
  controlled constant/card-partition identity and fixed-opponent group validation.
- `verify_response(response,PolicyValue,optional_bound) -> ResponseVerification`:
  complete unilateral profile equality, actual-model comparison, signed candidate
  minus independently evaluated value; known-model out-of-bound error.
- `individual_gain(response,baseline,verification,optional_bound) -> IndividualGain`:
  original complete profile/model/response association, signed response-minus-
  baseline chips, checked BB readout, unverified provenance or fixture-budget
  nonnegativity diagnostic. Material negative checked gains fail, not clamp.

All constructors of response rows, complete results and comparison records are
private. Accessors retain responding role, original FrozenPolicy relationship,
complete profile, legitimate information keys, conditional scalar values,
selected strategies, reach, provenance/model identity and per-operation work.
Response profiles are plain validated Profile values; the original solver timing
relationship is retained only on the original frozen profile, not falsely assigned
to the modified unilateral policy. Whole results expose explicit BB SB-fold
contribution, research-only classification, fixture-specific numerical limitations,
zero engine-originated equity calls and unobserved external callback activity.

### Actual test coverage and mathematical expectations

Ten integration tests plus two private library tests were added. All constants,
nonconstant expectations and historical rational payoffs in the design remain the
independent expectations. Constants verify complete1326 rows per responding role,
unchanged opponents, exact ordering/tie/unreachable behavior, terminal response
expectations and individual gains. The generated-average fixture uses the actual
three complete average profiles and independent baseline/response terminal
evaluations, preserving solver state and iteration count during verification.

The nonconstant test checks every hand's conditional values/reach/action, whole
response values4125/52 and475/26, SB-fold contribution475/13, baseline-2675/208
and gains1475/16 and1125/208. No group shortcut is applied to arbitrary callbacks.

Selected supplied tests distinguish legal maxima from clairvoyant values for both
roles, posterior2/3 versus1/3, blocked-only unreachable support, historical
U=-15335500/107019 orientation and required c-only/q-only inputs even at own-action
probability zero. Sparse fixed-profile PE6.1 verification retains its AND semantics.
The complete structural-zero supplied responses independently pass PE6.1 direct
terminal evaluation but retain *unverified payoff-model provenance*, not synthetic
certification inferred from callback reuse.

Errors cover incomplete profile construction, invalid/out-of-bounds payoff
construction, configuration and legitimate-key mismatch, nonfaithful role-policy
conversion, missing/wrong ordered payoff, original typed provider failure77,
callback/traversal/analytic capacity and complete-prefix failure without publication.
Actual positive subnormal BB reach survives uniform tiny shove components; sparse
positive reach that underflows conditioning fails explicitly. A second selected
case reaches validated callbacks then fails on unsupported positive weighted
payoff underflow. Baseline, model and unilateral-profile mismatches reject.

Numerical configs/endpoints use exact expected checks where operations are exact.
The primary ordinary rational fixture tolerance1e-7 was fixed before execution
and was never widened. It conservatively exceeds actual fixture operation bounds:
two-group conditional algebra has fewer than128 elementary operations and full
row reduction fewer than8*1326+128; gamma bounds plus PE4 resolution allowances
cover normal-range checks. The design's larger general envelopes are limitations,
not claims that any arbitrary reduction is certified by1e-7. Near-tie gap1e-10
keeps the computed Primary action while labeling its comparison unresolved at
the predeclared1e-7 bound. Nonzero chip values rounding to zero BB units report
PrecisionLoss. Private tests cover malformed row/assembly associations, nonfinite
or lost products/divisions and loss beyond a retained summation residual.

The second private test deliberately alters a sealed candidate scalar to exercise
otherwise unreachable reporting branches: small signed negative gains retained,
material negative errors, terminal disagreement and invalid response association.
It is metadata/error-path evidence, not an actual negative-gain poker response.

### Reconciled new ordinary workload

Per-operation asserted counts, including independent verification, reconcile to:

| New work | Compatible visits | Callback attempts | Validated references | Analytic terms | Iterations |
|---|---:|---:|---:|---:|---:|
| Hidden-hand/posterior selected rows | 4900 | 6 | 6 | 0 | 0 |
| Historical selected rows | 2450 | 2 | 2 | 0 | 0 |
| Supplied error/complete-zero verification | 4900 | 3 | 0 | 0 | 0 |
| Selected identity/subnormal/underflow | 3675 | 1227 | 1227 | 0 | 0 |
| Complete nonzero failure prefixes | 2450 | 2 | 2 | 0 | 0 |
| Complete constant responses + terminal checks | 0 | 0 | 0 | 7965 | 0 |
| Nonconstant responses + terminal/identity checks | 0 | 0 | 0 | 5229 | 0 |
| Actual average responses + terminal checks | 0 | 0 | 0 | 7965 | 0 |
| Actual three training steps | 0 | 0 | 0 | 7956 | 3 |
| Numeric configs/endpoints/near-tie/precision | 0 | 0 | 0 | 34476 | 0 |
| Private sealed-result reporting seam + terminal checks | 0 | 0 | 0 | 1328 | 0 |
| Review-added fixed-opponent factoring boundary | 0 | 0 | 0 | 2652 | 0 |
| **Total** | **18375** | **1240** | **1237** | **67571** | **3** |

Fifteen conditional scans inspect19890 canonical opponent candidates, including
1515 overlapping candidates that are excluded;18375 compatible visits are charged.
Provider callbacks and posterior reductions do not create another compatibility
scan; the raw scan and all positive callback work are separately described.
Failed missing/wrong/provider attempts explain three unvalidated references;
zero-capacity requests do not invoke the callback. Complete zero-support checks
scan1326 policy entries but no private deals. No independent PE4 duplicate row
oracle was additionally executed: independent selected expectations are the
derived rational calculations, with actual PE4 rows as the production adapter.

Integration atomics enforce aggregate visits/callbacks/terms/iterations even with
concurrent tests, allowing1328 separate library seam terms. Individual test
assertions reconcile exact totals; existing prior regression budgets remain
separate. Limits are ceilings per ordinary execution, not lifetime accounting.
There is no new full nonzero dense response completion, payoff matrix, genuine
equity, ignored workload or CLI smoke. Final verification is recorded below.

### Independent implementation review and final verification

Fresh-context review inspected actual production source, tests, the uncommitted
diff and all40task review criteria read-only. It independently confirmed constants,
trajectory values, every listed nonconstant rational expectation, source independence,
hidden-information boundaries, unilateral associations, provenance and accounting.
Initial findings: 0 Critical / 0 Important / 1 Minor. The Minor requested direct coverage
of the analytic path's fixed-opponent-only group-uniform assumption.

The added regression exercises both roles: a nonuniform original responder is
accepted against a uniform fixed opponent; swapping the responder rejects the
nonuniform fixed opponent before consuming terms. Model/config mismatch likewise
rejects without work. It passed the focused selection, adding2652terms from the
already allocated reserve, with no production source change. Reviewer read-back
confirmed the Minor resolved: **0 unresolved Critical / Important / Minor findings**
across all 40 criteria. No numerical bound
was widened. Full nonzero dense completion remains the approved coverage boundary.

Before that review addition, the exact ordinary22-target selection passed
275/0/3; all264prior passes and census retained. Formatting, strict all-target
locked Clippy, locked all-target check, diff whitespace, untracked-file whitespace
and README/AGENTS/CI command equality passed. CI changes append only
`--test best_response`; platform/matrix/shell/toolchain/permissions are unchanged.
Baseline CI #70 is successful; no remote CI for these uncommitted changes ran.

| Task acceptance criteria | Evidence/disposition |
|---|---|
| 1–3: baseline, both responses, legal information | Accepted PE6.1 preserved; PE4 supplied rows and independent declared-model algebra; all1326 legitimate keys; no CFR Q oracle. |
| 4–7: clairvoyance, complete profiles, SB/BB conditioning | Both selected hidden-hand traps, complete exact-hand analytic checks, posterior2/3–1/3 and blockers, unchanged opponent strategies. |
| 8–10: unreachable, BB fold terminal, unrestricted deviations | No conditional EV for zero reach; BB whole-game includes SB-fold contribution; required inputs tested even at original own-action zero. |
| 11–14: required payoffs, opponent, terminal checks, gains | Typed missing/provider/identity/capacity errors; separate PE6.1 terminal paths; matching original/model/response association and signed individual improvements. |
| 15–17: constant/nonconstant/average/numerics | Independent rational tables, actual three-step average profiles, exact configs/endpoints, separate uncertainty and explicit numerical limitations. |
| 18–20: bounded work, no equity, no combined metric | Atomic aggregate assertions and reconciled ledger67571terms/18375visits/1240callbacks; zero genuine data generation; no NashConv/exploitability/quality threshold. |

The reviewer set aside only explicitly gated dense completion, genuine payoff
feasibility/provenance, solver-scale numerical certification, combined metrics,
production/later-phase approval and remote CI for an uncommitted checkout. These
remain documented limitations, not silently passed gates. External ChatGPT review
and explicit owner acceptance are still required. PE6.3 has not started.

### Final ordinary verification and handoff

The final exact ordinary selection (existing command plus `--test best_response`)
exited 0: **276 passed / 0 failed / 3 existing ignored, 22 targets**. All 264
accepted prior passing tests remain; ten new integration tests and two private
library tests pass. The mandatory exhaustive five-card census passed (9.99 seconds
in this run). The new target passed in 21.89 seconds including its assertions;
these are test observations, not performance acceptance claims. The three ignored
workloads were not executed. No genuine calculation or CLI smoke was run.

After the review test addition, `cargo fmt --all -- --check`,
`cargo clippy --all-targets --locked -- -D warnings`, and
`cargo check --all-targets --locked` all exited 0. Final diff/new-file whitespace
and canonical README/AGENTS/CI selection checks pass. The CI diff adds only the
new test target. No existing platform, matrix, shell, toolchain or permissions
changed. Remote CI remains the verified historical accepted checkpoint #70;
this uncommitted implementation has not run remote CI.

Stages A–E are complete, including TDD evidence, the reviewed coverage addition,
all ordinary verification, independent mathematical review and scoped docs. This
is implementation readiness, not owner acceptance of PE6.2.

Complete changed-file inventory and final Git status:

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M README.md
 M docs/reviews/pe6-1-independent-policy-value.md
 M src/verification/mod.rs
?? docs/reviews/pe6-2-best-response.md
?? src/verification/best_response.rs
?? tests/best_response.rs
```

HEAD remains `9d8be55148d3c38da1cf484ab6818b6ce159da49` on
`feature/pe6-independent-verification`. Nothing is staged. Approved product
documents, mathematical specification, accepted ADRs, Cargo manifests/lockfile,
toolchain and accepted chance/PE4/CFR/Kuhn/equity mathematics are unchanged.
No stage, commit, push, merge, deploy or environment change was performed.

Remaining limits: no newly executed complete nonzero general dense response;
no attested arbitrary callback consistency, complete genuine payoff source,
solver-scale numerical accuracy or production strategy certification. Those
limitations are explicit in the results and accepted design scope. Genuine
payoff feasibility remains a separate PE6.4 prerequisite; no later task is
authorized. Combined NashConv, exploitability and final solver-quality thresholds
are not implemented. External independent ChatGPT review and explicit project-
owner acceptance remain the next gates.

**PE6.2 — READY FOR INDEPENDENT REVIEW**

## Owner acceptance — 2026-12-10

The product owner's PE6.3 request explicitly accepts PE6.2 at
`91f44be73e39af188f1227402a74d4e3c7b6fa6e`, after external ChatGPT
review with 0 Critical / 0 Important / 0 Minor findings and successful CI #71
(run `48414603365`) on both existing platforms. Accepted ordinary evidence is
276 passed / 0 failed / 3 intentionally ignored. Read-only preflight confirmed
that HEAD, the clean feature branch, open/unmerged PR #9, accepted PE3–PE6.2
ancestry and successful baseline CI. Historical execution records above are
preserved. PE6.3 alone is authorized under its written-design and verification
gates. Proposed quality criteria still require explicit approval; PE6.4 remains
unauthorized. This record does not authorize candidate experiments.
