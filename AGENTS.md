# The Study Poker Engine — Project Instructions

## Sources of truth

- [PROJECT_STATUS.md](PROJECT_STATUS.md) is the authoritative current checkpoint,
  capability/acceptance index. Update it instead of duplicating status timelines.
- [PRD](docs/PRD/poker-engine-prd.md), [architecture](docs/architecture/technical-architecture.md)
  and [roadmap](docs/plans/implementation-roadmap.md) govern product scope/sequence.
- [Mathematical specification](docs/specifications/mathematical-specification.md)
  and [accepted ADRs](docs/decisions/README.md) govern mathematical contracts within
  explicit approval scopes. Dated authorization passages are historical.
- Read applicable task plans/evidence. Historical execution allowances, passing
  CI and prior zero-finding reviews are not fresh authorization or universal proof.
  Report contradictions for owner review; never silently alter accepted mathematics.
  Follow applicable global instructions, skills, approval gates and TDD.

## Product and architecture

Preserve **The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine**, the modular
single-root library and post-session NLHE MTT coaching purpose. Rust owns poker
mathematics, counterfactual game/utility models and future validated strategic
analysis. Equity is distinct from strategic EV; research is distinct from production.
Never fabricate unsupported analytical results.

PokerCoachApp retains users, upload/parsing, observed reconstruction/HandLedger,
decision extraction, jobs, persistence, grading/presentation and training workflows.
Do not duplicate its parser/ledger or modify that repository without authorization.
Inspect actual application contracts when integration is authorized.

Engineering MVP means restricted HU plus independently accepted genuine solver
quality. Product MVP means useful validated coaching for real tournament decision
families selected from actual applicability evidence. Application discovery/context
design is a separate parallel workstream. Full multiplayer GTO is not automatically
required; restricted HU does not transfer to unsupported tournament contexts.
Preserve validated precomputed strategies alongside feasible on-demand capabilities;
every upload need not trigger a solve.

## Task-level authorization and review

Approval of a concrete implementation task includes implementation in scope,
routine debugging, formatting, linting, compilation, focused unit/integration
tests, proportionate regressions, narrow defect corrections, source identity and
evidence verification, and documentation. Routine correction/rechecking needs no
individual approvals or permission ledgers for each fmt invocation, Clippy retry
or small hash operation. Remain resource-conscious and report meaningful failures
with truthful consumed-work accounting.

Separate concrete authorization is required for complete genuine equity experiments
outside ordinary accepted coverage, complete dataset generation, large structural
experiments outside established coverage, expensive solver trajectories, materially
expanded benchmarks and unplanned genuine retries/resumption. Specify useful
workload, meaningful resource limits, acceptance criteria and evidence. Failed or
unknown work remains conservatively consumed. Routine-check permission cannot
reopen genuine allowances, silently expand finite workload limits or weaken safety.
Explicit narrower task restrictions still apply; accepted ordinary coverage stays intact.

Significant architecture changes, accepted mathematical contract changes, new
models/dependencies, material scope expansion, production promotion and established
quality-criterion changes require explicit owner approval. Do not start subsequent
phases automatically. Do not stage, commit, push, merge, publish or deploy without
owner authorization.

Use proportionate independent review: focused implementation review and broader
architectural review at meaningful milestones. Preserve mathematical independence;
inspect actual code, test definitions and execution evidence. Resolve substantive
findings. A previous zero-finding review is not universal correctness proof.

## Development discipline

- One approved task at a time; preserve contracts and unrelated user changes.
- Cohesive modules, explicit dependencies, private validated values, typed errors
  and smallest coherent changes; avoid speculative abstractions/refactors/frameworks.
- Preserve Rust 1.100.1, edition 2024, tracked Cargo.lock and /target/ ignore.
  Use the existing working environment; do not investigate OS/Ubuntu/WSL,
  alternative Rust installations, Microsoft infrastructure, hosting or deployment.
  Do not change environment, CI platforms/matrix/shell/toolchain or permissions.
- Retired T01/native artifact infrastructure and wrapper-specific gates are
  superseded, not passed. Keep the 12 removed files absent and legacy paths disabled;
  do not restore/extract them or introduce replacement process supervisors.
- Keep historical evidence unchanged. Integrity is not count correctness, genuine
  provenance, numerical certification or production approval.

## Ordinary mathematical verification

Inspect targets before execution; preserve independent expectations, assertions,
tolerances, complete results and applicable workload budgets. Include new
mathematical targets in the same applicable CI/local selection:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

The exhaustive five-card census is mandatory ordinary coverage. No ignored tests,
retired supervisors, removed/blocked scripts, benchmarks or genuine equity/solver
experiments without separate authorization. Documentation-only tasks run no Rust
workloads. Report actual checks, CI and limitations; an environment blocker is
reported without alternative-environment investigation or software installation.
Tests never establish owner/phase acceptance.

## Enduring mathematical safeguards

These summarize contracts; accepted specifications/ADRs remain binding. This
governance change does not change algorithms, thresholds or ordinary workloads.
Historical per-task allocations remain in their dated review records.

- Cards/combos: checked private rank-major identity, canonical unordered combos,
  strict text, no duplicates, blockers before normalization. Exact weights and
  169-class multiplicities/order remain authoritative.
- Evaluation/equity: complete rank/tie-break ordering including wheels; retain
  subset reference and independent oracle. Production direct selection preserves
  checked inputs, legal boards, every-board cooperative controls, checked W/L/T
  and complete-only publication. Never publish a prefix as exact.
- Ranges/chance: strict finite/scalar/normalization validation before blockers,
  maximum-scaled compensated reductions, explicit empty/unreachable/dynamic-range
  failures. Positive representable tiny mass stays positive; no floors/clamping.
- Game: two equal-stack occupied seats, SB/Button/BB, S>b>s>0, S<=2^52, u64 chips.
  No hidden cards/solver data in public state. Immutable validated successors,
  matched contributions/returns/awards, chip conservation, checked final-minus-
  pre-hand utilities. Settlement only from CalledAllIn, never an action; no
  unchecked public state/record constructors.
- Utility: signed exact i128 S*(W-L)/N. Supplied hand binding is not provenance.
  Direct conversion validates state/overlap, forwards caller controls once,
  preserves typed errors and never mutates state or retries.
- Information/fixed policy: own-hand/public-history/config keys and hidden-opponent
  noninterference. Independent terminal algebra, bounded supplied payoffs, zero-
  branch skipping, missing-data/weighted-product-underflow failures. Keep chips;
  detect nonzero-to-zero BB conversion loss. No implicit equity or fabricated
  unavailable values. Conditional values divide by rho, not future call mass;
  uncertain differences within 2*tau_U remain unresolved.
- CFR: signed regrets, joint chance once, frozen simultaneous snapshots, opponent
  reach in Q, own-reach averaging, atomic all-candidate publication. Zero positive
  regret gives uniform current; zero accumulated own reach gives UndefinedAverage.
  Preserve independently retained tiny components, strict scalar/normalization
  checks, explicit product/ratio/third-residual/nonfinite failures; no clipping.
  Preserve actual pairs across the owner-authorized verification boundary;
  never replace a learned component by reverse-complement reconstruction.
- Kuhn: six ordered J/Q/K deals, twelve own-information keys, all branches even
  at zero current mass, independent five-terminal evaluator. Preserve the existing
  cumulative 1/2/10/100/1000/10000 ordinary trajectory/ceiling. Its 0.01 value test
  is not exploitability acceptance. Failed steps preserve publication; earlier
  completed steps persist without automatic retry.
- HU CFR: 2652 identities, q-OR-c supplied-payoff requirement, chance once,
  one own-reach=1 average update per set, simultaneous publication. Only proven
  group-uniform synthetic factoring; reject unsupported profiles, never silently
  switch to dense work. Preserve finite current limits, original typed provider
  errors and consumed callback budgets; never invoke equity implicitly.
- Results/verification: last-used/current/average timing, complete profile/config
  and actual immutable model association. Independent baseline and legal-information
  BR aggregate hidden opponents before selection, retaining the original opponent.
  Fold on computed ties/unreachable fallback, with uncertainty separate. Keep
  signed gains/NashConv, exploitability=NashConv/2, checked BB units and uncertified
  input accuracy/research labels. Labels do not certify run/model history.
  Complete nonzero general responses and genuine quality remain outstanding.
- Canonical source: all 24 suit maps, original order/orientation, self-reversal
  W=L, N=1712304, sealed 47008-key complete coverage. Checked W/T/conservation,
  private owned records, strict versioned format/SHA256 identity. No fabricated
  EquityResult or generation attestation from integrity. Payoff symmetry does not
  merge strategic weights/sets or transfer unchanged to known boards/dead cards
  or nonlinear tournament utility.
- Generator: authoritative admission/journal/recovery, conservative unknown-work
  consumption, bounded worker credits and complete-only publication. Synthetic
  verification is not genuine generation/scaling or crash-durability proof.
  Historical R2 failure/findings stay separate; native obligations are prospective.
- Quality: preserve ADR-0007 metrics/configurations/thresholds/uncertainty.
  No test/pilot substitutes for genuine Engineering MVP acceptance or production
  strategy approval. Existing test budgets remain binding; new expensive work
  requires its own meaningful task-level allocation.

## Developer CLI and evidence

equity-calculator permits one valid disjoint exact matchup per release invocation,
115-second cooperative deadline/cancellation interface. Debug rejects genuine work.
No retries/batches/parallelism/range expansion, interactive cancellation handler
or hard process limits. Manual owner use is separate from Codex authorization;
historical smoke allowances are consumed. JSON is not a production API contract.
Use bounded fixtures for presentation/error tests.

Retain repository evidence for project lifetime with source/model/configuration,
environment, commands/results, limitations and independent review. Tracked
read-back is primary storage; ignored supplemental artifacts are not independent
backup/recoverability proof. Cooperative controls are not hard resource guarantees.
See [PE3 operational decisions](docs/reviews/pe3-operational-acceptance-decisions.md).
