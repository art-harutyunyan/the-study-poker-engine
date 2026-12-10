# PE6.3 — Independent quality metrics: implementation design

Date: 2026-12-10

**OWNER-APPROVED IMPLEMENTATION DESIGN — 2026-12-10.**
The owner explicitly instructed “Approve design and implement PE6.3.” The design
gate is satisfied and inline implementation is authorized on the existing branch.
Approval of implementation does **not** approve the proposed quality thresholds,
uncertainty allocations or future experiments in ADR-0007.

## Verified baseline and authority

- Branch: `feature/pe6-independent-verification`.
- HEAD: `91f44be73e39af188f1227402a74d4e3c7b6fa6e`; initially clean working tree.
- PR #9 is open and unmerged, with this same head. Continue on this branch.
- Accepted PE6.2 evidence: external review 0 Critical / 0 Important / 0 Minor;
  ordinary 276 passed / 0 failed / 3 ignored.
- CI #71, run `48414603365`, is completed/success for this commit; both existing
  platform jobs passed regressions, formatting, Clippy and compilation.
- Accepted PE3 `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`, PE4
  `3ef786a7ab49c22693c77d8664461686c64b1741`, PE5
  `9396f6c24b6d585e67ab9621df281e592a85d0a5`, PE6.1
  `9d8be55148d3c38da1cf484ab6818b6ce159da49` and PE6.2 checkpoints
  are ancestors of HEAD (`merge-base --is-ancestor` each exited 0).

Applicable AGENTS, approved product documents, roadmap PE6.3–PE6.6, accepted
ADRs 0005/0006, mathematical specification sections 8/9/12, PE6.1/PE6.2 records
and relevant current verification/CFR source were inspected. Historical future
authorization statements do not override the current owner's scoped request.
No tests, builds, training, supplied-response workload or genuine calculation
has run for new PE6.3 work at this design stage.

## Intent and approach

Implement a small `verification::quality` module composing already evaluated
independent results. It will not evaluate a policy, calculate a best response,
invoke providers, inspect regrets or advance a solver. Preserve the accepted
game, numerical safeguards and root crate. No dependencies or generic metric
framework are needed.

Two approaches were considered:

1. **Recommended: baseline plus both response/verification pairs.** The actual
   `BestResponse` retains its FrozenPolicy relationship and immutable model
   identity. `individual_gain` already validates each response-check/baseline
   association. Reuse it during pure composition and retain its signed output.
   All evidence needed to validate common identity remains available.
2. Consume only two `IndividualGain` values. This would require extending the
   accepted type to retain model identity, candidate timing and sufficient
   independent-response association. Its current provenance enum alone is
   insufficient. Avoid this metadata expansion when the existing records already
   carry the required evidence.

The recommended composition performs only checked scalar arithmetic and complete
identity comparisons. It does not change accepted response mathematics or make
an unaudited classification enum serve as a model identity.

## Proposed API and immutable result

Names may be settled during implementation without changing these boundaries:

`compose_diagnostic(baseline, sb_response, sb_check, bb_response, bb_check,
optional_engineering_gain_bounds) -> QualityMetric`

`compose_average_candidate(...) -> QualityMetric` uses the same validated core
but additionally requires the original FrozenPolicy relationship to be
`AverageThroughCompleted(T)` with positive T. Current, last-used and untimed
profiles remain explicitly labeled diagnostics; they are never candidate-average
substitutes. Undefined average extraction already fails in FrozenPolicy and must
not be replaced by a uniform/current profile.

QualityMetric has private construction and read-only accessors for original
complete profile/config, exact candidate timing, input kind, actual common model
identity when established, both baseline values, both independent response values,
both signed IndividualGain results, NashConv, exploitability, checked BB readouts,
arithmetic consistency diagnostics, input-uncertainty status and research-only
classification. Composition workload is zero; external callback activity remains
unobserved. The metric does not attest historical training-payoff consistency.

Before arithmetic, validate:

- Exactly SB then BB roles; reject repeated/swapped roles.
- Full original Profile equality, including both binary probability components,
  configuration, exact information keys and canonical ordering.
- Original FrozenPolicy relationships agree between the two responses and the
  baseline's retained relationship. Equal probability vectors do not equate
  Current/Average/LastUsed timing.
- Accepted `individual_gain` validation succeeds for each supplied baseline and
  response verification. Both checks are mandatory inputs; there is no unchecked
  constructor or missing-verification fallback. Wrong response associations fail.
- Actual ReferenceIdentity values from the baseline and both responses agree
  whenever present. Different known models fail even if both gains would be
  classified VerifiedSyntheticModel. Missing/unattested consistency remains
  explicitly unverified and cannot support quality acceptance.
- Baseline values are zero-sum and all values/arithmetic are finite. Preserve
  original typed response errors where applicable.

The independent response-check record does not attest *when* it was evaluated;
matching mathematical profile/model values are required. Candidate timing comes
from the original FrozenPolicy, not a claim about verification execution time.

## Arithmetic and numerical semantics

`g_SB=B_SB-W_SB`, `g_BB=B_BB-W_BB`

`NashConv=g_SB+g_BB`, `Exploitability=NashConv/2`

Both are expected net chips per initial hand. Divide by the actual validated
big blind b for BB/hand. Do not confuse BB/hand with 100*BB/hand.

Independently check the zero-sum identity `NashConv=B_SB+B_BB` within a derived
normal-range roundoff envelope for the short scalar expression, not a supplied
solver-quality tolerance. For example gamma(8) times the summed input magnitude
is a conservative arithmetic-only envelope; document actual operation assumptions
and explicitly handle subnormal/unsupported arithmetic rather than extend a
relative-error proof to underflow. No metric is silently clamped to zero.
Nonzero exploitability division rounding to zero fails explicitly; checked BB
conversion retains the chip value and PrecisionLoss status as already accepted.

Optional finite nonnegative per-role engineering gain bounds reuse PE6.2's
comparison behavior: a material negative outside the stated bound produces a
typed engineering inconsistency; small signed values remain observable. These
numbers are recorded assumptions, **not certified input-error bounds**. No public
constructor promotes them to justified candidate uncertainty.

Current accepted inputs do not establish complete action-value, payoff or
maximization error bounds. Therefore ordinary public results explicitly retain
**uncertified input accuracy**, even with a verified synthetic model identity or
successful terminal response comparison. Internally derived combination roundoff
does not certify overall exploitability accuracy. Fixture-specific engineering
comparisons and provenance classification remain separate.

No public threshold-pass or strategy-promotion helper is proposed in this task.
The pass/fail/inconclusive interval contract is documented in ADR-0007 and reviewed
mathematically; implementation of a certified acceptance consumer waits for actual
justified uncertainty and approved criteria. Task section 36 explicitly allows
documenting these semantics. Unknown uncertainty means no verified quality pass.

## Tests, independent expectations and execution allocation

Use one new `tests/quality.rs` target. Construct each actual reference evidence
bundle once and reuse it for both metric results and association regressions.

| Actual independent evidence bundle | Response terms | Baseline + two terminal checks | Total |
|---|---:|---:|---:|
| Uniform U=0 | 2652 | 3 | 2655 |
| Uniform U=-200 | 2652 | 3 | 2655 |
| U=-200, SB Fold / BB Call | 2652 | 3 | 2655 |
| Accepted anchor-card model | 5202 | 9 | 5211 |
| **Planned actual analytic work** | **13158** | **18** | **13176** |

Reserve at most 1824 additional terms, declared before execution; absolute new
ordinary-suite ceiling is15000. Prefer zero additional terms. Zero new pair
visits, general supplied-response work, callbacks, genuine equity, matrices or
training trajectories. Prior regression workloads retain their separate caps.
Independent verification is included, not hidden behind metric composition.

Expected actual composition: constant profiles give NashConv75 / exploitability
37.5 (0.375BB/hand); synthetic equilibrium gives0/0; partition gives5075/52 and
5075/104 chips, exploitability5075/10400BB/hand. Check both NashConv formulas.
Historical T1/T2/T3 metric anchors75/75/50 and37.5/37.5/25 are literal bounded
arithmetic fixtures, not a new solver trajectory.

Private arithmetic/identity seams exercise gains30+105 ->135/67.5,25+25 ->50/25,
zero, signed small negatives, materially inconsistent negatives under explicit
fixture budgets, invalid/nonfinite scalars, unsupported half/subnormal conversion,
odd/minimum/maximum config and unit conversions. No unchecked public constructor
is added merely for tests. Candidate timing fixtures may use sealed test-only
metadata composition, clearly labeled as identity tests, not training evidence.

Reuse actual evidence bundles for same-role, profile, model and verification
mismatch cases; private metadata seams cover equal vectors/different timing or
probability components without new response work. Undefined averages use an
unadvanced solver's existing extraction path, with zero training work. A general
unverified classification seam must not execute a new supplied-response workload.

## Proposed contract and implementation sequence

ADR-0007 is available and remains **PROPOSED**. It records the exact game, average
candidate, metric convention, error/maximization derivation, proposed0.01BB/hand
primary and0.001 stretch target, uncertainty ceilings0.001/0.0001, representative
5/10/15BB configs, future100/1000/10000 checkpoints, resource/capability gates,
complete genuine-payoff and nonzero general-response prerequisites, reproducibility
and mandatory per-configuration interval acceptance. No proposal is an approval.

After design approval: invoke writing-plans, implement task stages A–E inline with
observed RED/GREEN checks, add only the new ordinary test target to README/AGENTS/CI,
record actual work, run all required ordinary/lint/build/whitespace checks, and
conduct fresh-context independent source/test/math review. Retain all276 prior
passing tests and3ignored workloads; exhaustive evaluator census remains mandatory.
No platform/toolchain/permissions changes, genuine workloads or later phases.

The owner acceptance addendum for PE6.2 is recorded before implementation. Fresh
builder feasibility review of this design will precede the approval request.

## Fresh builder check and approval handoff

A fresh-context Rust/poker-math builder reviewed this design, proposed ADR-0007,
the task and relevant existing source read-only. Result: **nothing important
left**. No owner-only unanswered design question was identified. This is design
feasibility review, not implementation or mathematical execution evidence.

Calls proposed for implementation approval: compose existing baseline plus both
response/verification pairs; validate actual profile/model/timing associations;
retain signed metrics and explicitly uncertified input accuracy; keep the
acceptance interval as a documented contract without a public verified-pass
helper; use 13176 planned new analytic terms and no new dense/supplied/training
work. ADR thresholds/allocations/experiments remain PROPOSED independently of
approval to implement these metrics.

Final design-preparation Git status: modified PE6.2 acceptance record; untracked
this design and proposed ADR-0007. No source, tests or CI changed. Tracked diff
whitespace and new-file trailing-whitespace checks passed. No tests/builds or
calculation workloads ran. Nothing staged, committed, pushed or merged.

## Implementation plan and execution ledger

> For agentic workers: use superpowers:executing-plans, inline TDD and one fresh
> independent implementation/math review. No staging or commits are authorized.

**Goal:** checked, associated independent NashConv/exploitability composition and
an explicitly proposed acceptance contract.
**Architecture:** compose baseline and both sealed response/check pairs; reuse
individual_gain, actual identities and checked ChipValue conversion. No evaluator
or solver invocation in the metric module.
**Tech stack:** existing Rust 1.100.1, edition2024, standard library only.
**Spec:** approved design above, task sections1–41, proposed ADR-0007.

Global constraints: preserve accepted math; no new supplied/training/equity work;
new analytic terms<=15000, planned13176; existing regression caps remain separate;
existing feature branch; no environment/toolchain/dependency/platform changes.
The existing branch is the task-required isolated feature workspace. This record
is the focused plan/ledger instead of a duplicate roadmap or workflow framework.

Review focus: model-label versus actual identity; complete binary components;
equal profiles with different timing; bound assumptions versus certified error;
signed subnormal half/conversion. Stages below pin each through real/private tests.

### A/B — Metric composition and complete association

Files: new src/verification/quality.rs, export in verification/mod.rs, new
tests/quality.rs. Interfaces: compose_diagnostic / compose_average_candidate take
baseline, SB response/check, BB response/check and optional two engineering bounds.
QualityMetric exposes original identity/timing, values/gains, chip/BB metrics,
model/provenance, numerical status and short-arithmetic consistency diagnostics.

- [ ] Write one integration fixture constructing each of the four planned evidence
  bundles once; assert75/37.5,0/0 and5075/52,5075/104 plus BB units.
- [ ] RED: cargo test --locked --test quality; require missing metric interface.
- [ ] Implement the cohesive module, profile/timing/role/model checks and reuse
  existing individual_gain validation; no accepted mathematical code changes.
- [ ] GREEN: same target; assert exact planned13176terms and zero other new work.
- [ ] Add reused-bundle wrong role/profile/model/baseline/check regressions; no
  additional analytic construction. Preserve unchanged input results.

### C — Signed numerics and uncertainty boundaries

- [ ] Add private actual-arithmetic tests for30+105,25+25 and literal T1/T2/T3
  anchors, signed negative estimates, typed material inconsistency, NaN/infinity,
  invalid engineering bounds, half underflow and BB PrecisionLoss.
- [ ] Observe negative-budget RED before implementing the additional check; GREEN
  must retain small negative estimates and never certify a supplied tolerance.
- [ ] Private identity/timing seams cover both components and current/average/
  last-used mismatch without training or additional analytic evidence. Undefined
  average extraction uses an unadvanced solver, with no new trajectory.
- [ ] Keep acceptance intervals documented; no verified-pass helper is added.

### D/E — Proposed contract, ordinary checks and review

- [ ] Independently check ADR conversions,2epsilon selection proof, final-unit
  allocation sums, configs and hypothetical capacity requirements. Keep PROPOSED.
- [ ] Update ADR index, README/AGENTS and append only --test quality to canonical
  ordinary selections; record PE6.2 accepted and PE6.3 pending acceptance.
- [ ] Run ordinary selection with new target; preserve276prior passes and census;
  fmt, strict locked all-target Clippy, locked check, whitespace and Git status.
- [ ] Fresh source/test/math review against all36criteria, substantive fixes with
  focused regression evidence, final actual results and external review handoff.

Pre-flight: A/B provides sealed associated metrics for C's scalar/metadata seams;
D/E documents those exact interfaces and verified work. Shared FrozenPolicy,
ReferenceIdentity and ResponseVerification types already exist; no conflicting
interfaces found. Required TDD/execution/verification skills remain applicable.

## Actual implementation and focused evidence — 2026-12-10

Implemented `verification::quality` with exactly the planned composition APIs:
`compose_diagnostic` and `compose_average_candidate`, each taking the baseline,
SB response/check, BB response/check and optional two engineering gain bounds.
It reuses `individual_gain`; no accepted evaluator, best-response or solver
mathematics changed. There is no new unchecked public constructor. Both response
checks are required by the function signatures; wrong associations reject through
the accepted sealed validation path.

QualityMetric retains the original FrozenPolicy and relationship, MetricInputKind,
configuration, both baseline/response values and IndividualGain records, actual
common ReferenceIdentity, ResponseProvenance, signed chip NashConv/exploitability,
checked BB conversions, scalar consistency difference/roundoff allowance, supplied
engineering assumptions and research-only classification. It reports zero
composition workload/equity calls and unobserved external callback activity.

Actual consistency arithmetic uses gamma(16) times the absolute input/gain
magnitude plus16minimum-subnormal units. There are at most8short-expression
rounding operations; the extra slack covers evaluating the bound itself and an
absolute gradual-underflow allowance. This was chosen before numerical fixtures,
not widened after a failed comparison. It is an arithmetic-identity bound only,
never overall exploitability uncertainty. Nonzero halving to zero rejects typed;
BB conversion retains the established PrecisionLoss semantics.

Optional engineering gain bounds reuse PE6.2 checks and additionally check the
combined diagnostic inputs consistently even for unverified provenance. A failure
is named NegativeGainOutsideEngineeringBound, retaining role, signed observed
value and assumption. It does not assert a proven mathematical negative gain.
All public metric results retain UncertifiedInputAccuracy; there is no acceptance
pass helper or automatic promotion of caller numbers to certified error.

### Observed RED/GREEN

| Selection | RED evidence | GREEN evidence |
|---|---|---|
| `cargo test --locked --test quality` | Exit1: quality module missing. | Passed1integration test after composition implementation. |
| `cargo test --locked --lib verification::quality` | Exit1: missing engineering-gain check, negative-discrepancy error and provenance helper. | Passed3private tests after implementation. |

Initial RED checks were interface-absence compilation failures. A subsequent
compiler diagnostic identified a missing space in a `< -bound` comparison; the
syntax was corrected before the successful private test run. No fixture value or
tolerance was changed to obtain GREEN. The normal scalar fixture comparison
tolerance is1e-12 and actual reference comparison tolerance1e-7, fixed before
execution. Historical trajectory anchors are literal scalar tests, not reruns.

The one integration test builds the four actual evidence bundles once and reuses
them for role, model, baseline, profile and verification mismatch regressions.
Constants produce75/37.5 and0/0; the partition produces5075/52 and5075/104, with
BB conversion5075/10400. Equal provenance labels with different actual model
identities reject. All actual profiles retain original identity, model and input
work; composition reports no extra work and no inputs/solver are mutated.

Private tests exercise30+105 ->135/67.5,25+25 ->50/25, zero, literal historical
T1/T2/T3 values, signed-1e-8 gain/metric behavior, material negative engineering
discrepancies, NaN/infinity/bounds, inconsistent gain/baseline arithmetic, finite
overflow, minimum/odd/maximum configs and BB units, half-underflow and BB precision
loss. Metadata tests cover same vectors/different current/average/last-used timing,
positive completed-average requirement, both probability components, configuration,
missing model association and unverified provenance. An unadvanced solver's
undefined average rejects; no training step is executed.

Only the integration evidence construction incurs new analytic terms:
response13158 + baseline/terminal18 = **13176** per ordinary-suite execution.
Private scalar/metadata tests incur zero terms, callbacks, pair visits or training.
Per-budget exact counts and the15000ceiling are asserted. Prior accepted suites
retain their separate authorization; their existing trajectories are not new
PE6.3 experiments. New genuine equity, matrices, supplied-response workloads and
training trajectories are all zero.

### Proposed contract and remaining gates

ADR-0007 stays PROPOSED. Its0.01BB/hand primary and0.001stretch thresholds,
uncertainty ceilings0.001/0.0001, final-unit allocation breakdown,5/10/15BB
configurations and100/1000/10000planning checkpoints await owner approval after
independent review. Numerical allocations are not achieved genuine dense bounds.
The interval contract is documented, including negative-inconsistency and exact
boundary semantics; no unapproved policy threshold is hard-coded in the module.

It explicitly derives2epsilon action-selection loss, reach-weighted propagation,
gain/combined/division/conversion uncertainty and distinguishes terminal agreement
from response optimality. Missing/unjustified uncertainty permits no verified
quality pass. Every mandatory configuration must pass; no averaging into acceptance.

Payoff feasibility, complete nonzero general SB/BB end-to-end verification,
actual complete source identity/integrity and computational evidence remain
preconditions for PE6.4. Current100-iteration and work-capacity ceilings remain
unchanged; proposed larger checkpoints are not runnable approval or evidence.
ADR documents hypothetical(T+5)D/whole-schedule costs and requires separately
approved finite request/time/memory/storage/output budgets after feasibility.
No final payoff architecture or runtime guarantee is invented.

README/AGENTS/ADR index now reflect PE6.2 acceptance, scoped PE6.3 implementation
and pending quality-contract approval. CI adds only `--test quality` to the existing
canonical selection. Final ordinary checks and fresh independent implementation/
mathematical review are in progress; no final passing totals are claimed yet.

## Final verification and independent review

The exact ordinary selection with `--test quality` appended exited0:
**280 passed / 0 failed / 3 existing intentionally ignored, 23 targets**. All276
accepted prior passing tests remain. Added coverage is one integration test
reusing four actual evidence bundles and three private scalar/metadata tests.
The exhaustive five-card census passed (16.27 seconds in this run); the quality
target passed in6.47seconds. These are test observations, not performance claims.
No ignored workload, CLI smoke or new candidate experiment was executed.

`cargo fmt --all -- --check`, strict locked all-target Clippy with `-D warnings`,
and locked all-target compilation check all exited0. Tracked diff/new-file
whitespace and README/AGENTS/CI command equality checks pass. CI changes append
only the quality target; platforms, matrix, shell, compiler checks, toolchain and
permissions are unchanged. Remote baseline CI #71 is verified successful;
there is no remote CI run for these uncommitted PE6.3 changes.

Fresh-context source/test/doc review covered all36requested criteria and
independently derived the constant, partition, historical and unit expectations,
scalar roundoff envelope,2epsilon proof, proposed allocations and interval boundary
inequalities. **Findings:0Critical / 0Important / 0Minor.** The reviewer ran no
workloads and changed no files; actual execution evidence above is primary-agent
evidence. No substantive review fixes or tolerance changes were needed.

| PE6.3 engineering acceptance criteria | Scoped evidence |
|---|---|
| 1–2: baseline/acceptance | Actual accepted HEAD/ancestry, clean preflight, successful CI #71 and dated PE6.2 owner record. All276prior passes retained. |
| 3–7: formulas/roles/profile/model | Actual independent result composition, complete equality/roles/timing checks, common immutable model identity and both zero-sum expressions. |
| 8–11: provenance/sign/numerics/units | Unverified provenance remains unverified; all input error remains uncertified; signed estimates preserved; typed engineering inconsistency, half-underflow and checked BB conversion. |
| 12–13: math/acceptance uncertainty | Four independently expected actual model bundles, bounded private numeric/identity seams; documented interval contract has no unjustified verified-pass API. |
| 14–18: proposed contract/gates | ADR-0007 thresholds, allocations, configurations, computational/reproducibility requirements, genuine source and complete nonzero general-response prerequisites explicitly remain proposals/gates. |
| 19–21: budgets/no experiments/no false approval | Actual13176terms, zero new pair/callback/supplied/training/equity/matrix work; no PE6.4 experiment or owner approval inferred from implementation/tests. |

The reviewer explicitly deferred only the approved absent certified threshold
helper, genuine payoff certification/feasibility, complete nonzero general-response
execution and PE6.4 experiments. These remain unresolved future prerequisites,
not passed tests. Existing average-candidate metadata is not historical-payoff
attestation or production strategy certification.

Stages A–E are complete within scope. Next owner decisions are external ChatGPT
review/acceptance of PE6.3 implementation and independent review/explicit approval
of proposed ADR-0007. Those are separate decisions. Later payoff architecture,
general end-to-end workload, larger capacities and candidate execution each need
their own authorization. No final PE6 acceptance or PE6.4 start is claimed.

### Final changed-file inventory and Git status

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M README.md
 M docs/decisions/README.md
 M docs/reviews/pe6-2-best-response.md
 M src/verification/mod.rs
?? docs/decisions/ADR-0007-solver-quality-acceptance.md
?? docs/reviews/pe6-3-quality-metrics.md
?? src/verification/quality.rs
?? tests/quality.rs
```

HEAD remains `91f44be73e39af188f1227402a74d4e3c7b6fa6e` on
`feature/pe6-independent-verification`. Nothing is staged. Product documents,
mathematical specification, accepted ADR mathematical sections, Cargo manifests/
lockfile, toolchain, and accepted PE3/PE4/CFR/Kuhn/response/value algorithms are
unchanged. No environment change, commit, push, merge or deployment occurred.

**PE6.3 — READY FOR INDEPENDENT REVIEW AND QUALITY-CRITERIA APPROVAL**

ADR-0007 remains **PROPOSED**; PE6.4 remains unauthorized.

## Explicit PE6.3 owner acceptance — 2026-12-10

The PE6.4-P1 request accepts PE6.3 at
`504590aa653fde7f7ad2d6454eda510851724d25`, following external review
0 Critical / 0 Important / 0 Minor, successful CI #72 (`48521847068`) on both
existing platforms, and ordinary baseline280 passed / 0 failed / 3 ignored.
It separately approves the scoped ADR-0007 quality contract. Earlier statements
in this chronological record that criteria remained proposed describe the prior
state. Planning checkpoints are not workload authorization. Only PE6.4-P1
feasibility is newly authorized; no P2 implementation or candidate execution.
