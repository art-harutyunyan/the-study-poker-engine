# PE3 Heads-Up Equity Implementation Plan

> **For agentic workers:** Use applicable Superpowers planning, execution and
> test-first workflows, one bounded separately authorized task at a time.
> No task authorizes a commit, push or subsequent phase.

**Goal:** Independently verifiable exact fixed-combo showdown equity, then
blocker-conditioned fixed-Hero range equity with explicit resource controls.
**Architecture:** One root Rust library using existing Card/Combo/evaluate_best;
stream legal boards into exact counters, normalize only at the result boundary.
**Tech stack:** Rust 1.100.1, edition 2024, standard library only.
**Spec:** [ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[mathematical §§4,9,10,12](../specifications/mathematical-specification.md).

## Global constraints and review focus

**Current authority (2026-12-07 PE3 owner acceptance / PE3-CLI):** Approved
[PRD v1.0](../PRD/poker-engine-prd.md),
[Technical Architecture v1.0](../architecture/technical-architecture.md) and
[Implementation Roadmap v1.0](implementation-roadmap.md) govern product scope,
architecture and sequencing. PE0–PE2 are implemented. PE3 is implemented within
bounded scope and finally accepted by Arthur Harutyunyan following independent
review; PR #5 was merged at `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`.
The accepted mathematical baseline remains intact. PE4 is pending authorization and
PE5–PE9 remain future phases under their approval and feasibility gates.
PE3-R2 preparation, PE3-R3 genuine integration and PE3-R4 bounded component evidence
are retained in [acceptance preparation](../reviews/pe3-acceptance-preparation.md).
The owner accepts D01-D03 and revises D04 in the
[R5 operational decisions](../reviews/pe3-operational-acceptance-decisions.md#pe3-r5-final-scoped-operational-dispositions---2026-12-07).
See the [current requirement assessment](../reviews/pe3-final-acceptance.md#pe3-r5-current-checkpoint-assessment---2026-12-07).
The [dated owner record](../reviews/pe3-final-acceptance.md#pe3-cli-owner-acceptance-and-developer-utility---2026-12-07)
closes row 58 without rewriting historical totals. The separately authorized
developer CLI precedes PE4 and awaits its own review/acceptance. Its scoped manual
policy does not authorize PE3-R3/R4 repeats, unrestricted agent calculations,
range expansion, merge or PE4 implementation. The active
completion checklist below supersedes operational requirements from the
discontinued Windows-specific direction. The original task descriptions that
follow retain design and historical acceptance context; their original
"current authorization", "blocked" and unchecked task labels are not a fresh
implementation authorization or an assertion that existing code is absent.
Accepted ADR mathematical decisions and production contracts remain unchanged.

Use the existing working Rust toolchain and standard development environment.
Ubuntu is only a potential future production deployment target, not a current
implementation or verification requirement. OS/toolchain/deployment investigation,
environment changes and CI platform changes are outside cleanup scope.
T01, executable-byte binding, Windows-native
artifact leases, directory namespace protection, Microsoft investigation tasks
and wrapper-specific supplemental acceptance gates are **DISCONTINUED /
SUPERSEDED, not passed**. They must not be developed or executed as PE3 gates.
Do not replace them with equivalent process-supervision workloads in this cleanup.

## Active product completion checklist

- [x] Confirm bounded exact showdown mathematics: legal complete board enumeration,
  win/loss/tie counts, half-credit ties, conservation and typed input/control errors.
- [x] Retain independent mathematical oracle comparisons, including complete
  fixed-pair evidence and honest distinction from partial-board comparisons.
- [x] Verify blocker-conditioned range weighting, validation before filtering,
  normalization, numerical boundaries and independent expected probabilities.
- [x] Obtain actual bounded public `range_equity` verification: PE3-R3 completed
  the approved one-opponent fixture; no larger execution scope is established.
- [x] Publish successful results only after complete calculation; cancellation,
  deadlines, budget failures and partial counts remain errors/incomplete outcomes.
- [x] Retain meaningful performance/resource measurements and owner-accepted D01–D03:
  **D01** representative bounded-request latency criterion of 20 seconds in its
  applicable host/measurement context. The approved direct boundary applies only
  to the scoped PE3-R3 public request; its observed 4.669882800 seconds met that
  criterion. Preserve historical child-spawn-to-observed-exit clocks separately;
  **D02** targeted input-validation, board-enumeration and seven-card evaluator
  costs measured in PE3-R4, with documented overhead and input limitations;
  **D03** uncached implementation accepted within the approved PE3 scope.
  Do not infer eligibility from removal
  of Windows-specific infrastructure or reinterpret historical timings as new measurements.
- [x] Preserve reproducibility, source/config/input identities, measurements,
  failures and required tracked evidence under owner-revised **D04**. Committed
  read-back supports satisfaction; external artifacts/backup recovery are not claimed.
- [x] Complete the final PE3 acceptance gate: owner records independent review,
  final approval and PR #5 merger in the dated PE3-CLI request. No PE4 authorization follows.

The historical **50 satisfied / 5 partial / 1 outstanding / 5 not applicable**
assessment remains evidence of its original reviewed snapshot, not certification
of the cleaned implementation. Historical failed or not-started runs retain
those classifications. Removing discontinued operational gates did not provide
an actual public range result; the separate scoped PE3-R3 execution did. No new
calculation or blocked workload is authorized by this plan.
See [final acceptance](../reviews/pe3-final-acceptance.md) and
[operational decisions](../reviews/pe3-operational-acceptance-decisions.md)
for evidence and decision provenance.

The long-term callable backend direction permits a separately authorized optional
analysis interface after PE3 for already verified capabilities. It must not replace
or delay PE4–PE6 without a separate product decision. This cleanup authorizes no
API, PE4, cache, solver or new calculation workload.

D01 is met for the single PE3-R3 request under its explicitly approved mapping,
not automatically for other representative workloads or all PE3 performance
requirements. The owner accepts D01 representative evidence, D02 targeted
components with limitations and D03 scoped uncached operation. D04 is recommended
satisfied under the explicitly revised tracked-evidence policy/read-back, not
under superseded mandatory external-backup requirements. Final PE3 acceptance is
now recorded; separate CLI acceptance and PE4 authorization remain outstanding.

## Original task scope and mathematical review focus

Only equity semantics and exact-first architecture are accepted. API/control,
range numerical details and resource proposals in ADR-0004 require their stated
approvals. No new card encoding, evaluator rewrite, dependencies, CLI, cloud,
parallelism, matrix, cache, approximation, game or solver. No PE4 automatically.
Review overlap exclusion (four hole cards only), tie half-credit without integer
truncation, oriented counts on swap, invalid blocked weights, duplicate range rows,
denominator underflow/overflow, cancellation and budget errors before publication.
No partial count prefix may be represented as a complete exact EquityResult.

## Historical Task 1 — Architecture and ADR-0004

Files: create `docs/decisions/ADR-0004-equity-semantics.md`, this plan,
`docs/reviews/pe3-task1-evidence.md`; modify `docs/decisions/README.md` only.
Deliver accepted semantics and separate reviewable API, range and resource proposals.

- [x] Inspect preflight, existing contracts and PE2 measurements.
- [x] Record equations, exact counts, errors, control/result proposal and budget gate.
- [x] Validate links/consistency; run available existing regression checks.
- [x] Independent mathematical/source review; evidence and stop.

Acceptance: documentation is consistent, proposals are visibly unapproved, no
Rust/test changes or equity execution. Task 2 readiness stays NO until the owner
approves its initial envelope/API and separately authorizes implementation.

## Task 2 — Exact fixed-combo equity (blocked; separate authorization)

Planned files: create `src/equity.rs`, `tests/equity.rs`,
`tests/support/equity_experiment_control.rs`, `docs/reviews/pe3-task2-evidence.md`;
modify `src/lib.rs`. No existing evaluator/card changes.
Consumes `Combo::cards/mask/compatible`, Card IDs, `evaluate_best(&[Card])` and
HandRank ordering. Proposed outputs: `exact_equity(hero, villain, &EquityControl)`,
private checked `EquityResult` and typed errors exactly as ADR-0004 §3.

- [ ] Before code/execution, obtain owner approval of proposed API/control,
  precise numeric envelope, measurement/termination mechanism, oriented pair and
  run count, plus separate Task 2 authorization. Missing approval is a stop.
- [ ] Test-first cheap tests: shared-card rejection (both/one overlap), error
  precedence, completed-result invariants, synthetic all-win/all-loss/all-tie and
  odd-tie half-credit arithmetic, expired deadline, preset cancellation. Internal
  test fixtures must not introduce public unchecked result constructors.
- [ ] Add failing legal-board enumeration tests: exactly `C(48,5)`, no hole cards,
  distinct ascending IDs, first/last board for selected exclusions, strict
  monotonicity and independent total. No giant board set or result table.
- [ ] Implement streaming ordered boards, unchanged evaluator calls on both
  seven-card hands, checked `u64` counters and complete-only result publication.
  Test small explicit boards whose winner/tie is hand-specified; these helpers
  remain internal/test-only and do not widen the public preflop API.
- [ ] Verify approved resource controls before a separately authorized full
  matchup: deadline, cancellation and bounded time/memory/evidence. Preserve
  useful historical control evidence. Windows-specific watchdog/wrapper gates
  are superseded; no replacement workload is authorized by this cleanup.
- [ ] Under the approved release envelope, run one explicitly selected exact
  pair. Check 1,712,304 boards, W+L+T, H2+V2 and predeclared floating bound.
  Inspect evidence before using any approved remaining swap/repeat runs; if the
  three-run proposal is approved, check actual swapped W/L/T and repeated counts.
- [ ] Required Cargo gate, independent source review, measured time/memory,
  oriented pair/source/build/control metadata, evidence and stop.

Acceptance: exact full-pair invariants and permitted swap/repeat evidence pass;
partial/cancelled/error runs are never exact successes. Expensive experiments
must be explicitly invocable and supervised, with cheap correctness tests in
ordinary CI; this must not disable the existing census/differential suite.
Here supervision means the separately approved bounded resource policy; it does
not reactivate discontinued Windows process-supervision requirements.
Stop on production-evaluator discrepancy, budget breach, count mismatch or missing
review/approval. No range computation or extra matchups automatically follow.

## Task 3 — Blocker-conditioned range equity (separate authorization)

Planned files: create `src/ranges.rs`, `tests/range_equity.rs`,
`docs/reviews/pe3-task3-evidence.md`; modify `src/lib.rs` and, only as needed, the
equity module to consume its checked exact-pair contract. No class-level engine.
Consumes checked fixed-pair results. Proposed interfaces for Task 3 review:
`WeightedRange::try_from_entries(&[(Combo,f64)]) -> Result<WeightedRange,RangeEquityError>`
and `range_equity(hero: Combo, villain: &WeightedRange, control: &RangeEquityControl<'_>)
-> Result<RangeEquityResult,RangeEquityError>`. The private range stores canonical
sorted entries. RangeEquityControl combines the parent deadline/cancellation
control with an explicit approved maximum exact-call count; preflight counts
compatible positive entries before starting. Private RangeEquityResult exposes
`hero_equity()`, `villain_equity()` and `compatible_positive_count()`, with
conditioning metadata in evidence, not synthetic integer win/loss totals.
These names and representations require Task 3 approval; no Range is authorized now.

- [ ] Approve range API, duplicate rejection, deterministic accumulation,
  dynamic-range/tolerance policy and explicit maximum exact calls per request.
- [ ] Test-first source validation before filtering: negative/NaN/infinite
  weights even if blocked, zero weights, duplicates (including zero/blocked),
  empty input and all-blocked/all-zero typed errors.
- [ ] Independent weighting fixtures: unequal unnormalized weights; block a
  positive row then renormalize remaining rows; fully blocked denominator;
  deterministic row permutations; common scaling; large finite source weights;
  underflow/dynamic-range and normalized-sum checks. Use analytic pair-equity
  fixtures for weighting-unit tests rather than thousands of exact jobs.
- [ ] Implement only the approved fixed-Hero/weighted-Villain design in ADR-0004
  §4, reject requests exceeding their exact-call budget before any costly call,
  and preserve exact pair evidence versus normalized `f64` aggregate semantics.
- [ ] Full gate, independent weighting/source review and evidence; stop on any
  numerical invariant, execution-plan or resource-policy failure. No large range
  run without a separate approved execution strategy and budget.

Acceptance: conditioning and errors match independent expected probabilities;
no duplicate contribution, false zero equity, class averaging or unapproved job.

## Task 4 — Performance and caching decisions (separate authorization)

Planned files: `tests/equity_performance.rs`,
`docs/reviews/pe3-task4-performance.md`; an ADR-0004 follow-up only if explicitly
approved. No cache implementation is implied by this task.
Consumes the exact-pair/range APIs and approved experiment-control mechanism.
Expected test entry: explicitly invoked `local_equity_performance`; no new public
production API or benchmark dependency. It must accept only the approved workload
through controlled equity calls under the separately approved resource policy.
Discontinued Windows-specific supervisors are not an active acceptance dependency.

- [ ] Approve bounded representative pair/request set and resource envelope.
- [ ] Use Instant/black_box where appropriate to measure actual release matchup
  throughput, validation/board costs, time, process memory and storage; label
  debug results separately and retain source/config/input identities.
- [ ] Compare realistic request costs with budgets. Propose cache key/version,
  provenance, orientation, reproducibility and storage/invalidation requirements
  only if justified. No global precompute, sampling, symmetry reduction or
  approximation without evidence and separate explicit adoption approval.
- [ ] Review measurement limits and stopping behavior, full regression gate,
  decision/evidence and stop. Resource breach means abort/report, not bigger runs.

Acceptance: reproducible bounded workload data and reviewed decisions; no claim
that hot evaluator kernels measure end-to-end equity or solver runtime.

## Task 5 — Independent equity verification (separate authorization)

Planned files: `tests/equity_differential.rs`,
`tests/support/reference_evaluator.rs`, `docs/reviews/pe3-final-acceptance.md`;
refactor imports in `tests/evaluator_differential.rs` only if approved. Keep its
golden/oracle behavior intact; no production dependency on test support.
Consumes checked equity APIs; independent reference uses the PE2 OracleRank and
bitmask-based best-five evaluation, with a distinct board traversal (for example,
iterative lexicographic successor rather than production nested loops).
Expected test-only operation: `oracle_outcome(hero: Combo, villain: Combo,
board: [Card;5]) -> Ordering` for prevalidated distinct cards, followed by separate
reference counts over its declared traversal/domain. No new public runtime API.

- [ ] Independently derive board totals/exclusions, counters and doubled
  numerator identities. Recheck explicit hand-specified board winners and ties.
- [ ] Check actual player-swap counts and repeated-run determinism under an
  approved experiment envelope, with exact and floating conservation separately.
- [ ] Differential-check controlled board fixtures and a bounded deterministic
  sample of board outcomes with the separate traversal/reference evaluator.
  Any full reference matchup needs a separately measured/approved budget; do not
  pretend a partial-board check proves the entire preflop result.
- [ ] Verify the independent suit-bijection golden Ac/Ad versus Ah/As (W=L,
  equity 1/2), and compare at least one complete fixed-pair W/L/T result with a
  full separate reference calculation or approved external exact oracle. Missing
  budget/provenance leaves the final gate incomplete, not automatically waived.
- [ ] Independently verify range blocking/normalization and numerical tolerances;
  an external exact oracle, if available, requires model/license/provenance review
  and matched input conventions. Distinguish it from an authored test reference.
- [ ] Full gate, independent review, numerical/resource evidence and limitations,
  final PE3 acceptance recommendation and owner gate. Stop on unresolved mismatch.

Acceptance: independent controlled/reference outcomes, all invariants, bounded
reproducibility and honest evidence of remaining gaps; no PE4 work automatically.

## Per-task verification and stop rules

Run focused RED/GREEN for separately authorized Rust changes. The applicable
ordinary mathematical regression and static checks are:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

The exhaustive evaluator census is required ordinary mathematical coverage.
Include newly implemented mathematical test targets in the ordinary regression
workflow when introduced; preserve independent expectations and assertions.
Documentation tasks validate Markdown links/consistency and available unchanged
regressions; passing them is not evidence that equity exists. Independent reviewer
findings, actual execution, derivations and external oracle evidence are separate.
New resource use, scope, approximation/cache choice or phase requires its approval.

Inspect selected targets before execution. This explicit selection does not run
retired supervision fixtures or ignored benchmarks. Do not use ignored-test flags,
removed scripts, previously blocked or equivalent workloads, genuine full
preflop equity experiments or solver experiments. Preserve the existing working
development environment and toolchain; report blockers without investigating
alternative environments or installing software.
