# The Study Poker Engine — Project Instructions

## Product source of truth

- [Approved PRD v1.0](docs/PRD/poker-engine-prd.md) establishes product objectives and scope.
- [Approved Technical Architecture v1.0](docs/architecture/technical-architecture.md) establishes architectural direction.
- [Approved Implementation Roadmap v1.0](docs/plans/implementation-roadmap.md) establishes development sequencing.
- The [mathematical specification](docs/specifications/mathematical-specification.md) and [accepted ADRs](docs/decisions/README.md) establish approved mathematical and implementation conventions.
- Read the applicable task/phase plan. Historical planning is not fresh authorization.
  Report material contradictions with accepted mathematics for owner review;
  do not silently change either approved document or mathematical convention.

Follow applicable global instructions and required skills. Explicit user
instructions take precedence; proposals and passing tests are not approvals.

## Product and ownership

The Study is an NLHE MTT analysis, coaching and player-development platform.
Its logical architecture is **The Study Frontend ↔ The Study Backend ↔ Rust Poker
Engine**. The backend sends normalized decision contexts; Rust returns structured
analytical results and explicit supported/unsupported/insufficient-context outcomes.

Rust owns poker mathematics, evaluation/equity/ranges, counterfactual game and
utility models, future solving/validated lookup, strategic EV, recommended actions
and frequencies, poker-specific decision evaluation, mistake identification and
estimated EV loss. Do not claim future capabilities are implemented or fabricate
unsupported analytical results. Equity is distinct from strategic EV.

`PokerCoachApp` retains authentication/users, upload/parsing, observed-hand
reconstruction and HandLedger, decision-context extraction, analysis-job
orchestration, persistence, grading workflows, presentation and training/development
workflows. Do not duplicate its parser or ledger or modify that repository without
authorization. Verify actual application contracts when integration is authorized.

The engineering MVP is the independently verified HU push/fold solver. The first
product MVP is reliable analysis of explicitly supported real tournament decisions;
long-term multi-player MTT preflop/postflop analysis is future scope. HU chip-EV
research is not complete tournament GTO. Research results require separate
production strategy approval. Preserve validated precomputed strategies alongside
feasible on-demand capabilities; every upload need not trigger a solve.

## Development discipline

- Implement one approved task at a time; preserve valid poker functionality and contracts.
- Follow established TDD and independent mathematical verification. Checks that
  reuse the implementation alone do not establish correctness.
- Keep changes proportionate; avoid unrelated refactoring, speculative abstractions,
  unapproved frameworks/dependencies and unapproved mathematical changes.
- Every implementation task must contribute directly to poker functionality,
  mathematical correctness, strategy quality, relevant performance, application
  integration or product maintainability. Do not initiate unrelated investigations
  or infrastructure-development tracks.
- Preserve the root library, pinned Rust 1.100.1, edition 2024, tracked `Cargo.lock`
  and `/target/` ignore rule. Use the existing working development environment.
- Do not investigate operating systems, Ubuntu, WSL, alternative Rust installations,
  Microsoft-specific infrastructure, hosting or deployment. Ubuntu is only a
  potential future deployment target. Do not change the development environment
  or CI platforms, matrix, shell, compiler/toolchain configuration or permissions.
- Do not start subsequent phases or treat tests as automatic phase acceptance.
- Do not stage, commit, push, merge or deploy without authorization.

## Ordinary mathematical verification

Inspect selected targets before execution; preserve independent expectations,
assertions, tolerances, complete-result requirements and workload budgets.
Include newly implemented mathematical test targets in the ordinary workflow
when introduced. Run the same applicable selection in CI and local verification:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

The exhaustive evaluator census is mandatory ordinary mathematical coverage.
Do not use ignored-test flags, retired supervisors, removed scripts, previously
blocked workloads, ignored benchmarks or genuine full-equity/solver experiments
without their separate authorization. Report actual checks and remote CI status;
if the existing environment blocks a check, report it without investigating
alternatives or installing software.

## Current phase and acceptance gate

### Current owner authorization — 2026-12-10

P2.2 is explicitly owner-accepted at `b9c47e1daf8df4c93b17381ee4d83ac3338a91c6`
after external review and successful CI #75 (`48546095113`), baseline298/0/3.
The owner approved [P2.3's focused design](docs/reviews/pe6-4-p2-3-source-integrity.md)
and implementation. This chronological record supersedes earlier P2.2-pending and
P2.3-unauthorized statements below only within that scope. P2.3 supplies immutable
complete-source integrity, not genuine generation attestation, providers or solver
integration. Preserve strict versioned decoding, exact sealed47008 coverage,
P2.2 constructors, SHA256 identity/claim distinction and private owned records.
One cumulative new catalog construction plus47008 associations is authorized:
4512768 transformations, plus4096 small-fixture allowance; at most96 validations,
320 SHA operations,128MiB input/hash bytes,64MiB output/scoped data and120s
cooperative duration. Count focused/final/failed work; do not repeat the full
fixture or expand budgets without explicit approval. P2.4 and genuine work remain
unauthorized. See the focused record for exact limits, allocations and evidence.

PE0–PE2 are implemented. Arthur Harutyunyan finally accepted scoped PE3; PR #5
was merged at `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`. Its accepted mathematical
baseline remains intact. The PE3-CLI developer utility was independently reviewed,
accepted and merged in PR #6 at `102c5f06b7a0bfbf6a13d3693463c17a07382a0e`.
Public range-equity execution permits at most one compatible positive-
weight opponent combination. PE4.1 and ADR-0005 are explicitly owner-accepted.
PE4.2 configuration/state is independently reviewed and owner-accepted.
PE4.3 betting/terminal accounting and PE4.4 showdown expected utility are
owner-accepted, as are PE4.5 chance/information boundaries. PE4.6 and final scoped
PE4 are owner-accepted and merged in PR #7 at
`3ef786a7ab49c22693c77d8664461686c64b1741` (accepted implementation
`df9708a2a034b99a3b4fd2815e0a9a8522543cbd`, successful CI 48150285526 / #62).
Accepted PE4 ordinary evidence is 198 passed / 0 failed / 3 ignored. PE5.1 and
ADR-0006 are explicitly owner-accepted after external review (0/0/0) and CI #64
(48156362501). PE5.2 is explicitly owner-accepted after external review (0/0/0)
and CI #65 (48163254713), with accepted ordinary baseline 215/0/3. PE5.3 Kuhn
is owner-accepted after external review (0/0/0), CI #66 (48175928634), the approved
10,000-step trajectory and ordinary baseline 229/0/3. PE5.4 bounded HU integration
is owner-accepted after external review (0/0/0), CI #67 (48290679507), ordinary
baseline 246/0/3 and bounded synthetic verification. PE5.5 and final scoped PE5
are owner-accepted after external review (0/0/0), CI #68 (48299861873) and ordinary
baseline 255/0/3. PR #8 merged at `9396f6c24b6d585e67ab9621df281e592a85d0a5`.
PE6.1 independent policy-value verification is owner-accepted at
`9d8be55148d3c38da1cf484ab6818b6ce159da49` after external review (0/0/0),
CI #70 (48401123278) on both existing platforms and ordinary baseline264/0/3.
PE6.2 independent legal-information best response is owner-accepted at
`91f44be73e39af188f1227402a74d4e3c7b6fa6e` after external review (0/0/0),
CI #71 (48414603365) and ordinary baseline276/0/3. PE6.3 is owner-accepted at
`504590aa653fde7f7ad2d6454eda510851724d25` after external review (0/0/0),
CI #72 (48521847068) and ordinary baseline280/0/3. ADR-0007 criteria are
owner-approved; planning checkpoints are not execution authorization. Only
PE6.4-P1 is owner-accepted at537ee1245e6dc2b7e9b220c1bacd5e02c9c56c3c
after external review (0/0/0), CI #73 (48527017720) and ordinary baseline280/0/3.
ADR-0008 architecture is accepted within scope. P2.1 is owner-accepted at
`09955a679bf30f02c76f6148506a3188e664679b` after external review0/0/0,
CI #74 (48534593676) and ordinary baseline290/0/3. Only P2.2 exact outcome
representation is newly authorized; its focused written design is approved.
P2.3, providers/schemas/certification, genuine generation and candidate execution
remain unauthorized.
PE6.5–PE9 remain future
phases under their approval and feasibility gates. Preserve this sequencing.

`matchup_symmetry` is the owner-accepted P2.1 structural component.
Preserve all24 global suit maps, actual Card/Combo/PrivateDeal
identities, lexicographic canonical tuple/key, original requested order, explicit
orientation and deterministic Preserved self-reversal ambiguity. No outcome
arithmetic is implemented. The complete-only orbit-fill catalog computes47008
representatives,93769 suit-only classes,247 self reversals and full1624350-deal
coverage. Keep fixed orbit buffers, typed fail-closed errors, consumed accounting,
no retry/implicit rebuild and scoped memory/cooperative-time caveats. Budget limits
are at most2D visits,8M applications,120s and256MiB scoped data. New structural
tests share a serialized invocation ledger and construct the full catalog once.
Existing regression work remains separately authorized. Do not run an additional
catalog/benchmark without checking cumulative authorized consumption. No strategic
information-set changes or providers/schemas. Only scoped P2.2 outcome arithmetic
is newly authorized; source attestation remains P2.3 work.

`matchup_outcomes` is the scoped P2.2 supplied-count component, pending external
review and owner acceptance. Preserve private u32 W/T, fixed N1712304, checked
conservation/overflow rejection, sealed canonical mapping association, original
SB/BB order and explicit W/L reversal. Self-reversing records require W=L without
inventing T. Exact numerators remain authoritative; called utility forwards through
the crate-private bridge to unchanged quotient/remainder conversion, configured
blind division and signed i128 arithmetic. Do not fabricate EquityResult or promote
supplied counts into source attestation. New outcome tests have zero catalog visits
and a shared4096-application ceiling (authorized maximum10000 per new-target run).
Existing ordinary workloads remain separately authorized. No P2.3/provider/schema/
cache/genuine generation or solver integration is authorized.

PE4.2–PE4.6 and scoped PE4 are accepted under [accepted ADR-0005](docs/decisions/ADR-0005-heads-up-push-fold-game.md).
The `game` module contains validated two-seat equal-stack config, `u64` chips,
SB/Button and BB assignments, public phases/actions/history, derived actor/legal
actions, invariant validation and checked initial blind posting. Preserve
`S>b>s>0`, `S<=2^52`, private fields and typed errors. No hidden cards/board/solver
data belong in public state. Validation never applies an action. PE4.3's immutable
`apply_action` publishes validated strategic successors; `settle_showdown` consumes
a supplied SB-win/BB-win/tie label only from CalledAllIn, without evaluating cards
or adding a betting action. It leaves the original unresolved state unchanged;
each returned settled successor rejects further actions/settlement. Every legal
path is tested through production APIs. Sealed records retain `[SB, BB]` gross
contributions, returns and matched awards; state balances are authoritative and
checked `i64` terminal utilities derive from final minus pre-hand stack. No terminal
payoff exists before settlement. Retain complete financial validation, checked
arithmetic, private fields and atomic successor publication. No unchecked public
state/record constructors. Do not confuse deterministic outcome accounting with
actual board evaluation, showdown expectation or strategy value.
The `utility` module provides complete-result SB/Hero versus BB/Villain expected
net chips and BB units, with exact signed i128 S*(W-L)/N retained. The pure
conversion cannot verify hand provenance. Direct calculation validates CalledAllIn
and overlap, forwards unchanged caller control to exact_equity once, preserves
typed errors, and never mutates/settles state or retries. Preserve private result
construction and bounded fixture verification; expectation is not strategic EV.
`chance` implements exact compatible-deal priors and complete role-tagged
SB-shove/BB-call policies. Preserve strict scalar [0,1] validation before blockers,
canonical Combo identity, maximum-scaled compensated posterior/reach reductions,
explicit no-calls/unreachable statuses and typed dynamic-range failures. Positive
mass below tau_p remains positive where representable; no floors or clamping.
`information` keeps internal deals separate from own-hand-only observations and
restricted-game config/actor/own-combo/public-history value keys. Observations
exist only at legitimate SB initial or BB post-shove decisions. Preserve hidden
opponent noninterference and public GameState privacy. No random dealing or solver.
`fixed_policy` independently evaluates supplied SB/BB actions, optional mixtures
and the whole-game direct form, using legitimate observations and explicitly
budgeted supplied payoffs only. Preserve SB-oriented matchup/configuration binding,
reference/complete-result distinction, original typed provider errors, missing-data
failure, exact zero-branch skipping, no retries and no implicit equity calculation.
ExpectedShowdownUtility retains read-only configuration identity; caller-supplied
hand binding does not attest provenance. Retain compensated reductions, explicit
weighted-product/chance underflow errors, strict bounds, approved tolerances and
uncertain differences within 2*tau_U. Dense payoff workloads, solver-scale numerical
accuracy and real-poker profile feasibility are not established by bounded tests.
Carry forward the accepted extreme-subnormal BB conversion precision observation:
keep solver arithmetic in chips; future export must detect/label or error on
nonzero chip values rounded to zero in BB units. Do not change PE4 algorithms
in PE5.4. Dense real-poker feasibility remains unverified.
[Accepted ADR-0006](docs/decisions/ADR-0006-vanilla-cfr-mathematical-contract.md)
governs Vanilla CFR: signed regrets, joint chance once, frozen simultaneous
snapshots, own-reach averaging and separate unreachable/undefined semantics.
`cfr` supplies validated binary strategies, supplied-Q value/regret calculations,
checked signed two-component accumulators, maximum-scaled regret matching,
own-reach average accumulation and atomic local candidates. External dual-action
inputs validate both scalars/sum then derive action 1 as complement; internal
ratios retain tiny representable positive mass independently. Zero positive regret
gives uniform current strategy; zero accumulated own reach gives UndefinedAverage.
No probability/reach floor or negative-regret clipping. Lost required products,
positive ratios, third expansion components and nonfinite results fail explicitly.
Rounded readouts do not expose all retained residuals; bounded primitive tests do
not establish solver-scale accuracy. Local completed count <=2^53-1 is not a global
solver count. `kuhn` now supplies the separate fixed J/Q/K one-ante/one-bet game,
six deterministic distinct ordered deals, exact terminal accounting and twelve
own-card/public-history keys. Preserve complete validated profiles and perfect
recall. Frozen full traversal evaluates both branches even at zero current mass,
counts chance/opponent reach once in Q, aggregates hidden histories before local
updates, and uses common own reach once for each average update. KuhnSolver
prevalidates all twelve LocalCfrState candidates before global publication; counts
must agree. A failed step preserves all published state. Earlier successful steps
remain published if advance_to fails later; there is no automatic retry. Preserve
explicit undefined averages and the independent five-terminal-expression direct
evaluator. Kuhn step/advance_to enforce the task-specific 10,000-iteration ceiling.
The routine test runs one cumulative 1/2/10/100/1000/10000 trajectory; one additional
focused independent trajectory and ordinary regression runs are authorized. No
unbounded convergence loop, larger run or post-hoc criterion change. Its 0.01
chip/hand value criterion is a toy regression, not exploitability/equilibrium or
production acceptance; bounded success does not establish global numerical error
bounds. `hu_cfr` provides bounded supplied-payoff HU integration with 2652 accepted
exact information identities and independent binary components. Preserve q-OR-c
counterfactual payoff requirements, joint chance once, opponent reach in Q only,
one own-reach=1 average update per set, and all-candidate simultaneous publication.
General traversal must use validated MatchupPayoff/BoundedPayoffs; the three
crate-visible PE4 request/config/usage methods retain their original validation.
Missing/invalid inputs fail, with consumed callbacks/budget usage retained; no
solver-state publication or automatic retry. Never invoke equity from this path.
Explicit reference models only permit mathematically proven constant/card-group
factoring on compatible group-uniform profiles; reject unsupported profiles rather
than treating arbitrary payoffs as constant or silently switching to dense work.
Preserve tiny components internally; reject nonfaithful ActionPolicy conversion.
Caller budgets remain cumulative: <=100 HU completions, <=4*1624350 compatible
pair visits per ordinary suite, and explicit callback/reference-term capacities.
Routine complete general tests use three traversals plus bounded selected/failure
prefixes; analytic 100-step trajectories visit no pairs or callbacks. Do not exceed
these through reference labels. Callback capacity is not a runtime guarantee or
proof of supplied payoff provenance. No matrix, cache, abstraction, parallelism,
production strategy output or genuine solve is implemented. PE5.5 adds immutable
`hu_cfr::results` extraction only. Preserve complete current/average/last-used
profiles, typed research/model/solver identity and explicit undefined averages.
Last-used metadata changes only after successful publication. Existing snapshots
must match the complete claimed profile; target timing does not attest snapshot
evaluation time or historical payoff consistency. Expose Q/V, C/Z and rho only
when evaluated, and distinguish conditional available/unreachable/unavailable/
unsupported states. Divide by rho, never SB's future call mass. Keep chips;
detect nonzero-to-zero BB conversion loss and reject unsupported conditional
division/bounds without clipping. Conditional differences remain unresolved when
input accuracy is uncertified. Caller labels and snapshot origins cannot certify
run history; optional counters are explicitly per supplied budget, with complete-
run counters unavailable and callback internals unobserved. Extraction cannot
advance/evaluate/call providers. New PE5.5 tests use at most ten steps per
trajectory and 79560 analytic terms per ordinary suite, with no new dense visits,
callbacks or genuine equity. Preserve private typed association/origin fixtures
as metadata tests, not genuine showdown or real HU trajectory evidence.
PE6.1 adds `verification::policy_value`: frozen profile association, PE4 direct
terminal expectation reuse and independently derived explicit synthetic branch
algebra. Do not use CFR Q aggregation or regret mathematics as the independent
oracle. Faithful role-policy conversion must reject nonrepresentable components.
PE4's opt-in counted path retains actual compatible visits before products and
callbacks; keep the legacy uncounted value/error behavior. Extra branch metadata
is optional when subnormal conversion loses representability, never fabricated
zero. Independent comparison requires full profile/config equality; verified
synthetic comparison additionally requires actual immutable model identities.
Caller labels/origins alone do not prove same-model consistency. General callback
results stay unverified; preserve complete-showdown provenance limitations.
Keep research-only status, checked BB conversion, explicit unsupported states
and fixture-specific uncertainty. Verification cannot update the solver. New
PE6.1 ordinary coverage stays within 1624350 compatible visits,1630000 callbacks,
50000 total analytic terms (design ceiling38026),one three-step trajectory and
zero genuine equity. Record per-budget/per-operation scopes and manually account
for approved uninstrumented fixture work. Existing PE5 tests retain separate caps.
PE6.2 adds `verification::best_response`: reuse independent PE4 conditional rows,
aggregate hidden opponents before one action selection per exact information key,
and preserve original opponents in complete unilateral profiles. Explicit actual
synthetic models alone permit independently derived conditional-count factoring.
SB requires c>0 payoffs; BB requires q>0, independent of original responder action.
Keep BB's SB-fold whole-game contribution. Computed ties and unreachable fallback
choose Fold; unreachable has no posterior/Call EV and uncertainty stays separate
from computed maximum. PE6.1 terminal checks require the complete response profile;
gains require original profile/model association and retain signed differences.
Unknown callback consistency remains unverified. No combined NashConv/exploitability
or quality thresholds. New ordinary work stays within445000 compatible visits/
callback attempts,68956 analytic terms including the one three-step trajectory,
zero genuine equity. Count PE6.1/oracle verification and failed work. Complete
nonzero general dense responses are not newly executed; test shared selected rows,
complete synthetic/structural-zero assembly and bounded general failure prefixes.
See `docs/reviews/pe6-2-best-response.md`.
PE6.3 `verification::quality` composes baseline and mandatory SB/BB response/check
pairs without evaluations/callbacks/training. Preserve complete original profiles,
both probability components, roles, timing and actual model identity; provenance
labels alone cannot certify common inputs. NashConv sums signed individual gains;
exploitability is half, in chips/initial hand and checked BB/hand. Do not clip
negative observations. Retained average timing is mandatory for candidate inputs;
current/last-used/untimed profiles remain diagnostics. Input accuracy remains
uncertified, independently of synthetic model provenance, short scalar roundoff
and caller engineering tolerances. No public verified-pass helper is implemented.
New ordinary verification uses13176analytic terms (ceiling15000), zero new pair
visits, general supplied responses, callbacks, equity or training trajectories;
private identity/scalar fixtures are not genuine-run evidence. Existing accepted
regression budgets remain separate. ADR-0007 criteria are owner-approved;
thresholds/configurations/allocations/checkpoints do not authorize workloads.
See `docs/reviews/pe6-3-quality-metrics.md`. Only P2.2 exact outcome representation
is newly authorized, with focused design approval recorded; new genuine
equity and P2.3/later execution remain unauthorized.
API/integration,
measurements and genuine calculations
outside the explicit CLI policy still require separate authorization.

### PE3-CLI scoped execution policy

`equity-calculator` delegates one valid, non-overlapping exact-card matchup to
the existing `exact_equity` API per release invocation. Retain the 115-second
cooperative deadline and cancellation interface, complete-only publication and
no retries/batches/parallelism/range expansion. Help and validation may run in
debug; genuine calculation must be rejected there. The interface does not
install an interactive cancellation handler or externally enforce hard-time,
memory or output caps. Ordinary process termination remains available. Historical
20-second observations are informative, not a guarantee for arbitrary inputs.
This developer JSON is not a production API contract. The owner may manually
use the CLI; Codex's implementation authorization allows exactly one Candidate B
smoke calculation, not unrestricted runs. Do not repeat it for JSON or execute
the 8s 7h Kc 2c example during implementation. Test JSON and errors using bounded
fixtures and actual help/invalid-input process checks. Include CLI binary unit
and integration targets in the ordinary verification selection above.

PE3-R3 established one genuine conditioned public-range result. D01 representative
performance and its distinct historical/direct clocks, D02 targeted component
costs and D03 uncached acceptance are owner-approved within PE3 scope. D04 uses
the existing repository as primary evidence storage, project-lifetime retention
and tracked read-back; external artifacts are supplemental where committed
transcripts suffice. No independent backup or external-file recoverability is
claimed. Cooperative controls and narrow execution exceptions are not universal
hard-time/memory/output guarantees. See the [final assessment](docs/reviews/pe3-final-acceptance.md)
and [operational decisions](docs/reviews/pe3-operational-acceptance-decisions.md).
Historical counts remain historical; the dated owner record closes requirement
58 without rewriting them. Only P2.2 exact outcome representation is newly authorized;
P2.3/later and genuine PE6.4 experiments remain unauthorized.

T01, native artifact/namespace infrastructure, Microsoft investigations and retired
wrapper-specific gates are superseded, not passed. Keep the 12 removed files
absent and legacy launch paths disabled. Do not restore them, extract more legacy
harness code or introduce replacement process-supervision frameworks in alignment.
