# The Study Poker Engine

## Current checkpoint — 2026-12-10

P2.2 is explicitly owner-accepted at `b9c47e1daf8df4c93b17381ee4d83ac3338a91c6`
after external review and successful CI #75 (`48546095113`), baseline298/0/3.
The owner approved the [P2.3 design and implementation](docs/reviews/pe6-4-p2-3-source-integrity.md).
This chronological update supersedes earlier pending-P2.2/P2.3-unauthorized status
text below. P2.3 validates immutable complete dataset integrity, not genuine
generation provenance. P2.4, genuine generation and solver/provider integration
remain separately gated. Local implementation verification is recorded in the
focused review; no new remote CI is claimed before owner commit/push.

The Rust analytical backend of **The Study**, a poker analysis, coaching and
player-development platform focused primarily on NLHE multi-table tournaments.

## Product boundary

```text
The Study Frontend ↔ The Study Backend ↔ Rust Poker Engine
```

The application backend sends normalized poker decision contexts to the engine;
the engine returns structured analytical results with explicit limitations.
The application owns authentication, upload/parsing, observed-hand reconstruction,
HandLedger, context extraction, job orchestration, persistence, grading workflows
and presentation. Do not duplicate its parser or ledger in Rust.

The engine's future capabilities include counterfactual games and utilities,
strategic EV, solving, validated strategy lookup, recommended actions/frequencies,
poker-specific decision evaluation, mistake identification and estimated EV loss.
These are future capabilities, not claims about today's implementation. Equity
is distinct from strategic EV. Unsupported and insufficient-context outcomes
must be explicit; analytical results must not be fabricated. Approved precomputed
strategies remain valid alongside feasible on-demand calculations and solving.

## Current implementation and milestones

PE0–PE2 are implemented: Rust foundation, cards/combinations/blockers, and exact
five-, six- and seven-card evaluation. PE3 implements exact heads-up fixed-combo
showdown equity and blocker-conditioned weighted opponent ranges, with typed
errors, cancellation/deadlines, explicit budgets and complete-only results.
**Public range-equity execution remains bounded to at most one compatible
positive-weight opponent combination.** Larger range representations do not
establish verified larger execution capability.

**PE3 was finally accepted by Arthur Harutyunyan; PR #5 was merged at
`3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`.** The accepted mathematical baseline
remains intact. The developer CLI was independently reviewed, accepted and merged
in PR #6 at `102c5f06b7a0bfbf6a13d3693463c17a07382a0e`. See the
[active PE3 checklist](docs/plans/pe3-equity-plan.md#active-product-completion-checklist).

The engineering MVP remains an independently verified HU push/fold solver.
The first product-facing MVP is reliable analysis of explicitly supported real
tournament decisions. The long-term objective is comprehensive multi-player MTT
analysis, including broader preflop and postflop capabilities. Initial HU chip-EV
research does not establish complete tournament GTO advice or production strategies.

The approved progression is PE0 foundation → PE1 cards/combinations → PE2 evaluator
→ PE3 equity → PE4 game/utilities → PE5 vanilla CFR → PE6 independent solver
verification → PE7 conditional multi-player research → PE8 validated strategies
→ PE9 The Study integration. PE4.1, ADR-0005 and the PE4.2 configuration/state
foundation, PE4.3 betting/terminal accounting and PE4.4 showdown expectation are
owner-accepted, as are PE4.5 chance/information boundaries. PE4.6 and final scoped
PE4 are owner-accepted and merged in PR #7. PE5.1 and ADR-0006 are owner-accepted
after independent review and CI #64. PE5.2 is owner-accepted after external review
(0/0/0) and CI #65 (48163254713). PE5.3 Kuhn is owner-accepted after external
review (0/0/0) and CI #66 (48175928634). PE5.4 bounded supplied-payoff HU integration
is owner-accepted after external review (0/0/0), CI #67 (48290679507) and ordinary
baseline 246/0/3. PE5.5 and final scoped PE5 are owner-accepted after external
review (0/0/0), CI #68 (48299861873) and ordinary baseline 255/0/3. PR #8 merged
at `9396f6c24b6d585e67ab9621df281e592a85d0a5`. PE6.1 independent policy-value
verification is owner-accepted after external review (0/0/0), successful CI #70
(48401123278) and ordinary baseline264/0/3. PE6.2 independent legal-information
best response is owner-accepted after external review (0/0/0), CI #71
(48414603365) and ordinary baseline276/0/3. PE6.3 is owner-accepted at
`504590aa653fde7f7ad2d6454eda510851724d25` after external review (0/0/0), CI #72
(48521847068) and ordinary baseline280/0/3. ADR-0007 quality criteria are approved.
P1 is owner-accepted at537ee1245e6dc2b7e9b220c1bacd5e02c9c56c3c after review0/0/0
and CI #73 (48527017720), with ordinary baseline280/0/3. ADR-0008 is accepted
within scope. P2.1 is owner-accepted at09955a679bf30f02c76f6148506a3188e664679b
after external review0/0/0 and CI #74 (48534593676), baseline290/0/3. Only P2.2
exact outcome representation is newly authorized, with its focused design approved.
P2.3 and genuine execution are unauthorized. PE6.5–PE9 are future
phases under their applicable approval and feasibility gates. An optional early
interface after PE3 acceptance needs separate approval and must not displace
PE4–PE6 without a product decision.

## Development and mathematical verification

Use the existing working development environment and pinned **Rust 1.100.1**,
edition 2024, with Cargo, rustfmt and Clippy. Preserve `Cargo.lock` and `/target/`
ignore rules. Do not investigate operating systems, alternative Rust installations,
Microsoft infrastructure, hosting or deployment, or change the environment or CI
platform configuration. Ubuntu is only a potential future deployment target.

Run from the repository root:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
```

The ordinary suite includes the exhaustive **2,598,960-hand five-card census**
and independent differential checks. Add newly implemented mathematical test
targets to the ordinary regression workflow when introduced. Never weaken
assertions or tolerances. The selection excludes retired supervisor targets;
the ignored benchmark remains ignored. Do not use ignored-test flags or run
genuine full-equity/solver experiments without separate authorization.
The [CI workflow](.github/workflows/ci.yml) retains its existing platforms, matrix,
shell and compiler checks. Remote CI for this diff is not yet verified.

## Heads-up game foundation

The [accepted game contract](docs/decisions/ADR-0005-heads-up-push-fold-game.md)
governs the new `game` module. `GameConfig::new(sb_seat, bb_seat, S, s, b)` assigns
two distinct `SeatId` labels to SB/Button and BB with equal integer pre-hand stacks.
It validates `S>b>s>0` and `S<=2^52`; neither `b=2s` nor stack divisibility is
required. Extra players, unequal stacks, alternate positions, optional poker
features and negative/fractional chips are not representable in this narrow API.

`GameState::new(config)` constructs only the post-blind initial state, using
checked arithmetic. For 1000/50/100 it exposes remaining stacks 950/900,
contributions 50/100 and pot 150; SB acts with Fold/Shove and empty history.
Private fields and read-only accessors preserve immutable config/start/blind data;
the state contains no private cards. Validation checks chip conservation,
phase-specific amounts and actor-tagged history. `GamePhase` describes SB decision,
BB response, called-all-in pending and settled phases, with actor/legal actions
derived from the phase. History validation alone never constructs a game state.

`GameState::validate_action` checks a proposal without applying it.
`apply_action(actor, action)` returns a new validated successor, leaving the
original state unchanged. It implements SB Fold/Shove and then BB Fold/Call,
with exact checked transfers and actor-tagged history. A call produces CalledAllIn:
no actor, legal actions or settled payoff yet. `settle_showdown(ShowdownOutcome)`
accepts only supplied SB win, BB win or tie from that phase, without evaluating
cards or appending a strategic action. Terminal states cannot act or settle again.

Settlements distinguish unmatched returns from matched awards and clear live
funds. Immutable records retain outcome/gross contributions/returns/awards;
`final_stacks()` and `terminal_utilities()` expose `[SB, BB]` balances and signed
`i64` net chips relative to pre-hand S. They return `None` before settlement and
typed errors for invalid states. Final balances are authoritative in the state,
with utilities derived using checked signed conversion/subtraction. Financial
validation rejects wrong allocations even when total chips are conserved.
For 1000/50/100, the five terminal utility pairs are `(-50,+50)`, `(+100,-100)`,
`(+1000,-1000)`, `(-1000,+1000)` and `(0,0)`. Odd chips and the full accepted
stack domain remain supported. Public fields stay private; no raw-state or
settlement constructor allows callers to bypass validation.

The `utility` module converts a complete `EquityResult` using
`expected_showdown_utility(&GameConfig, &EquityResult)`, oriented SB/Hero and
BB/Villain. The result carries no hand provenance. `calculate_called_showdown_utility`
validates CalledAllIn and compatible exact hands, then delegates once to the real
`exact_equity` with the caller's unchanged control. It never settles or mutates
state, retries, or publishes incomplete expectations. Typed equity causes survive.
`ExpectedShowdownUtility` exposes net chips and BB units for both positions and
an unreduced exact signed `i128` numerator S*(W-L) over N=1712304. BB is derived by
negation. This is showdown expectation, not strategic action EV or realized payoff.
Historical Candidate B counts give SB -143.29698464758593 chips, BB the opposite;
new verification uses bounded count/composition fixtures and actual immediate
kernel rejection, not a newly executed genuine full-equity calculation.
The `chance` module exposes uniform exact-hand marginal/joint/conditional laws,
lazy compatible-opponent enumeration and validated ordered `PrivateDeal` values.
There are 1326 own hands, 1225 compatible opponents and 1624350 ordered deals.
`ActionPolicy` validates all 1326 unique exact-combo probabilities in strict finite
[0,1], with explicit SB-shove or BB-call role. Fold derives as 1-p; independent
own-hand action probabilities do not sum to one across the policy.
`calling_distribution` returns C(h) and the call-conditioned opponent posterior,
or `NoCalls`; `conditional_shove_distribution` provides mathematical Z(v) and
P(h|v,shove), or `UnreachableInformationSet`. Neither uses an actual hidden hand.
Maximum scaling and compensated sums preserve tiny positive weights where
representable; lost positive reach/posterior mass returns a typed dynamic-range
error. No epsilon cutoff, clamping, uniform fallback or equity evaluation is used.
The `information` module composes internal public state/private deals separately
from immutable `Observation` snapshots. Observations contain public values and
only the legitimate acting player's own hand. `InformationSetKey` uses restricted
rule/config values, actor/position, canonical own combo and exact public history.
Only initial SB and post-shove BB decisions admit observations; state-associated
shove posteriors require the BB response. Hidden-hand variation leaves keys,
actions, own-policy lookup and conditional distributions unchanged. These typed
boundaries do not claim broader security isolation. Random dealing and solving
remain unimplemented.

`fixed_policy` independently evaluates supplied policies using `evaluate_sb`,
`evaluate_bb` and a factored `evaluate_whole_game` direct form. Conditional APIs
accept only legitimate `Observation` values and distinguish counterfactual actions
from optional own-policy mixtures. Called quantities are `UndefinedNoCalls` when
nobody calls; zero shove reach returns `UnreachableInformationSet` without EVs.
Results expose net chips, BB units, signed action differences, numerical-resolution
status and payoff request/reference counts; they do not recommend GTO actions.
`BoundedPayoffs` requires explicit finite request capacity and a caller-supplied
callback, with no retries, fallback values or implicit equity calculations.
`MatchupPayoff::reference` labels synthetic/historical inputs. `from_showdown`
binds a complete utility result's retained configuration to caller-supplied exact
hands; it does not independently attest their provenance. Configuration/matchup
mismatches, missing data, typed provider failures and numerical losses fail closed.
Compensated reductions use private-card chance once; payoff values already include
board chance. Whole-game fold branches are factored analytically and exactly
zero-reach calls skipped. Verification uses bounded reference data: actual sparse
whole-game profiles request one, zero or four payoffs. The constant mixed-profile
-25-chip example is an analytic/conditional reference, not a dense full-game run.
Dense real-poker policy feasibility and solver-scale accuracy remain unverified.
PE3 mathematics and the CLI are unchanged.

## Developer equity calculator

A thin developer utility for manual exact-hand comparisons and demonstrations:

```text
cargo run --release --bin equity-calculator -- As Kh Qc Qd
cargo run --release --bin equity-calculator -- 8s 7h Kc 2c
cargo run --release --bin equity-calculator -- --json As Kh Qc Qd
cargo run --release --bin equity-calculator -- --help
```

Syntax: `[--json] P1_CARD1 P1_CARD2 P2_CARD1 P2_CARD2`, or `--help` alone.
Cards use uppercase ranks `2..9,T,J,Q,K,A` and lowercase suits `c,d,h,s`.
All four must be distinct. Invalid, missing/extra tokens, unknown/repeated or
conflicting options fail with a nonzero status and explanation on stderr.
Abstract categories (`87o`, `K2s`, `AA`, `AKs`) are unsupported. The `8s 7h Kc 2c`
example evaluates one exact matchup, not the aggregate equity of `87o` versus `K2s`.

Output includes both players' exact cards, win/loss/tie percentages, showdown
equities, exact outcome counts, total boards and actual calculation time.
Win percentage is wins/boards; equity additionally credits half of ties.
Human percentages use four decimal places; JSON uses numeric fields with full
floating-point display precision. `--json` emits one object, with no progress
messages on stdout. It is developer output, not a production integration contract.

The owner authorizes one fixed-combo matchup per valid **release** invocation,
using the existing engine and 115-second cooperative deadline/cancellation
interface. Debug builds permit help and validation but reject genuine calculation.
There is no retry, batch, parallelism, range expansion or interactive cancellation
handler. Ordinary process termination is available. No forced wall-clock kill,
external memory/output cap or universal 20-second latency guarantee is provided.
This policy is confined to the CLI; public range limits remain unchanged.

Calculation time covers only the exact-equity API invocation through successful
return, excluding compilation, Cargo startup, parsing, formatting and output. It
is distinct from historical D01 clocks. Failures publish no successful result.
For manual verification, compare count conservation and equities against an
independent reference; Candidate B's retained expectation is 730541/975909/5854
over 1712304 boards. The implementation task permits exactly one genuine smoke
run, documented in [the acceptance record](docs/reviews/pe3-final-acceptance.md#pe3-cli-owner-acceptance-and-developer-utility---2026-12-07).
Further exploratory manual runs are owner-controlled; Codex receives no unlimited
calculation authorization. JSON is tested using bounded presentation fixtures.

## Authoritative documents and next gate

- [Approved PRD v1.0](docs/PRD/poker-engine-prd.md): product objectives and scope.
- [Approved Technical Architecture v1.0](docs/architecture/technical-architecture.md): architecture and ownership.
- [Approved Implementation Roadmap v1.0](docs/plans/implementation-roadmap.md): sequencing and current phase status.
- [Mathematical specification](docs/specifications/mathematical-specification.md) and [accepted ADRs](docs/decisions/README.md): mathematical and implementation conventions.
- [AGENTS.md](AGENTS.md): development instructions.

PE4.1's [ADR-0005](docs/decisions/ADR-0005-heads-up-push-fold-game.md) is explicitly
accepted; PE4.2–PE4.6 and final scoped PE4 are owner-accepted, merged in PR #7 at
`3ef786a7ab49c22693c77d8664461686c64b1741`; accepted implementation
`df9708a2a034b99a3b4fd2815e0a9a8522543cbd`, successful CI 48150285526 (#62).
The accepted ordinary baseline is 198 passed / 0 failed / 3 intentionally ignored.
Dense real-poker feasibility remains unverified. Extreme subnormal chip values
may round to zero in BB conversion; solver arithmetic remains in chips and future
exports must make any such loss explicit. PE4 code is unchanged here.
[ADR-0006](docs/decisions/ADR-0006-vanilla-cfr-mathematical-contract.md) is explicitly
owner-accepted after independent ChatGPT review (0 Critical/Important/Minor) and
successful CI #64 (48156362501). PE5.2 implements a small binary `cfr` module:

- `BinaryStrategy::new` validates both finite strict [0,1] inputs and normalization
  (`tau_p=1e-12`), then derives action 1 as complement. Action order comes from
  the game. Internal matched probabilities independently retain tiny positive mass.
- `CounterfactualEvaluation::new` consumes already-counterfactual Q in chips:
  `V=sum(p*Q)`, `r=Q-V`, with weighted-zero consistency and stable arithmetic.
  It applies no additional own/opponent/chance factor.
- `CumulativeRegrets` retains signed history in checked two-component expansions;
  `regret_match` uses maximum-scaled positive parts and exactly-zero uniform fallback.
- `AverageAccumulator` accumulates `A+=own_reach*p`, `D+=own_reach` from frozen
  pre-update snapshots. `AverageStrategy::UndefinedAverage` distinguishes D=0
  from uniform current policy. Zero own reach never suppresses regret updates.
- `LocalCfrState::candidate_update` validates a complete immutable successor and
  next strategy; `try_update` publishes only on success. The local count ceiling
  is `2^53-1`, not a global solver iteration count or an accuracy/workload budget.

Overflow, unsupported products/positive ratios and lost required expansion
increments are typed errors. Rounded readouts may hide a retained residual;
a nonzero third expansion component is rejected. Compensation does not establish
arbitrary precision or solver-scale accuracy. These primitives do not implement
global simultaneous orchestration, game traversal, Kuhn or the complete solver.
PE5.2 is explicitly owner-accepted after independent review (0/0/0) and CI #65.
PE5.3's `kuhn` module implements the separate one-ante, one-bet J/Q/K game:
six ordered deals, twelve own-card/public-history information sets, exact integer
terminal accounting and validated complete `Profile` values. `counterfactual_snapshot`
recursively evaluates both forced actions from one frozen profile, aggregates
opponent-and-chance-weighted Q across hidden histories, and retains common own
reach once per information set. `KuhnSolver::step` validates all twelve accepted
local candidates before global publication. `advance_to` retains successful prior
steps on later failure; it does not retry or claim whole-batch atomicity. Both APIs
enforce a 10,000-iteration Kuhn ceiling. Read-only local snapshots expose regrets,
raw averages, current policies and counts; `average_profile` returns None until
all averages are defined. `evaluate_profile` independently uses five explicit
terminal branch expressions per deal, without CFR traversal or regret machinery.

The authorized cumulative trajectory completed 1/2/10/100/1000/10000 checkpoints
without numerical failure. Final average-profile P1 value was
`-0.05554639582927179`, absolute error `0.000009159726283763936` from `-1/18`,
within the predeclared 0.01 chip/hand toy criterion. That criterion is not
exploitability, equilibrium proof or production strategy acceptance. See the
[ADR implementation record](docs/decisions/ADR-0006-vanilla-cfr-mathematical-contract.md#pe52-owner-acceptance--pe53-preparation--2026-12-09)
for independent first/second tables, checkpoints, numerical budgets and limitations.
PE5.3 is owner-accepted after external independent review (0/0/0) and CI #66.
The `hu_cfr` module now integrates accepted local CFR states with all 2,652 exact
HU information sets. Complete profiles retain both binary components; ActionPolicy
conversion explicitly rejects nonfaithful complement reconstruction. General
evaluation consumes validated bounded MatchupPayoff inputs, requesting a compatible
pair when either the SB shove or BB call coefficient is positive. It never calls
equity or invents missing inputs. Caller budgets cumulatively track visited pairs,
actual callback attempts, reference terms and completed iterations. Provider side
effects/consumed capacity remain on solver failure; solver state publication is
atomic across every local candidate and the global count, with no retry.

Explicit constant/card-membership synthetic models support exact compatibility
factoring only for group-uniform profiles; arbitrary callbacks use general exact
traversal. This is a reference verification capability, not a real-poker abstraction
or payoff optimization. The bounded constant -200 trajectory reached 100 iterations
without numerical failure, with zero pair visits/callbacks and 278,460 reference
terms including checkpoint average evaluations. Final SB/BB average strategies
were [.99,.01] and [.005,.995]; their synthetic SB game value was approximately
-51.485 chips, not a real-poker equilibrium or strategy-quality result. A successful
general supplied-payoff iteration and nonconstant/blocker comparisons are verified
separately. See the ADR-0006 PE5.4 record for budgets, derivations and limitations.
PE5.4 is owner-accepted. `hu_cfr::results::ResearchResult::extract` now provides
read-only research results with all 2652 exact-hand policies, current/undefined-or-
defined average and last-used profiles, rounded R/A/D diagnostics and explicit
restricted model/Vanilla CFR identity. Optional existing snapshots must match the
complete claimed profile, including configuration and both probability components.
Last-used iteration, post-update current and accumulated average retain distinct
timing; extraction performs no evaluation, provider call or solver update.
Conditional EV is Q/rho (SB rho=1/1326, BB rho=Z/1326), with separate C/Z action
mass, unreachable, unavailable and unsupported-conversion states. Primary-minus-
fold differences are numerical research quantities with unresolved input-error
uncertainty, never recommendations. Chip-to-BB conversion preserves original chips
and explicitly reports nonzero-to-zero precision loss using the actual blind.
Snapshot input origin, caller-declared source labels and unverified complete-run
history are separate. Optional workload counters describe the supplied budget,
not certified lifetime totals or unobserved external callback activity. Synthetic
fixtures and restricted chip-EV results do not establish genuine poker strategy
quality or dense-payoff feasibility. See ADR-0006's PE5.5 evidence/exit mapping.
PE5.5 and final scoped PE5 are owner-accepted. `verification::policy_value` now
evaluates frozen research policies independently: its supplied-input path reuses
PE4 direct terminal expectation, while explicit synthetic group-uniform models use
separate terminal-branch algebra. Neither path uses CFR Q or regret calculations
as its value oracle. Faithful PE4 policy conversion is required; tiny components
are never silently discarded. Opt-in PE4 traversal counters retain consumed work
on errors, and new branch metadata may be unavailable rather than changing legacy
subnormal result behavior. Only actual immutable synthetic model bindings and
complete matching profiles establish same-model comparison; arbitrary callback
provenance remains unverified. Results expose research-only branch masses, chip/
checked-BB values and independent-minus-CFR discrepancies, not strategy quality.
See [PE6.1 evidence](docs/reviews/pe6-1-independent-policy-value.md) for workload
limits, independent expectations and genuine-payoff feasibility limitations.
PE6.1 is owner-accepted. `verification::best_response` adds complete SB/BB
unilateral research candidates, aggregating hidden opponent hands before choosing
one action per legitimate exact-hand key. General conditional rows reuse PE4;
explicit synthetic models use separate conditional-count algebra. BB whole-game
value includes SB-fold terminals. Computed ties choose Fold; unreachable BB rows
use labeled Fold fallback with no conditional EV. Numerical uncertainty remains
separate from computed action ordering. PE6.1 terminal expectations independently
check complete response profiles; individual signed gains require matching original
profiles and actual model identity. Arbitrary callback consistency stays unverified.
See [PE6.2 design and evidence](docs/reviews/pe6-2-best-response.md) for APIs,
bounded workloads and the unexecuted complete nonzero general-path limitation.
PE6.2 is owner-accepted. `verification::quality` composes independent baseline and
sealed SB/BB response/check pairs, validating complete original profiles, timing
and actual model identity. It reports signed NashConv=sum of gains and
exploitability=NashConv/2, in chips per initial hand with checked BB/hand readouts.
Average candidate inputs require retained positive completed-average timing;
current/last-used/untimed inputs remain diagnostics. Model provenance and supplied
engineering bounds do not certify input accuracy: quality uncertainty stays
explicitly uncertified and there is no verified acceptance-pass helper.
See [PE6.3 evidence](docs/reviews/pe6-3-quality-metrics.md) and
[accepted ADR-0007](docs/decisions/ADR-0007-solver-quality-acceptance.md).
PE6.3 is owner-accepted. See [P1 feasibility](docs/reviews/pe6-4-p1-payoff-feasibility.md)
and [scoped accepted ADR-0008](docs/decisions/ADR-0008-genuine-payoff-source.md).
P2.1 is owner-accepted. Only P2.2 exact outcome representation is newly authorized;
its [focused design](docs/reviews/pe6-4-p2-2-exact-outcome-representation.md) is approved.
**P2.3 and genuine candidate execution remain unauthorized**.

`matchup_symmetry` supplies bounded exact private-matchup structure only:
the24 global `SuitPermutation`s, `CanonicalMapping` with original SB/BB association,
canonical tuple/key, reconstruction orientation and self-reversal; fixed-buffer
`MatchupOrbit`; and a complete-only `CanonicalCatalog`. Shared `StructuralBudget`
retains consumed transformations/visits on failure, with cooperative timing and
scoped memory accounting. A complete catalog has47008 representatives covering
1624350 ordered deals, not a reduced strategy space. Numeric keys are derived
ordering, not a serialization contract. Self reversal does not determine tie counts.
No payoff records/provider, equity generation or persistent lookup cache is added.
P2.1 is independently reviewed and owner-accepted; see its focused record for
executed checks and resource scope. Supplied-count arithmetic in P2.2 will not
establish genuine generation provenance; attestation belongs to P2.3.

`matchup_outcomes` adds supplied arithmetic records: validated W,T counts and exact
unreduced equity fractions, canonical outcome association, original-requested
orientation reconstruction and called utility using the accepted checked converter.
Self-reversing records require W=L while preserving supplied ties. Canonical
identity mismatches fail explicitly. Counts/associations are arithmetic validation,
not authenticated genuine outcomes; no source certification, provider or schema.
P2.2 awaits external independent review and owner acceptance.

No new equity calculation is authorized. D01's representative
20-second criterion and request-specific timing mapping, D02 targeted component
measurements and D03 uncached operation are accepted within their bounded scope.
D04 is supported under the owner-approved repository evidence policy and tracked
read-back; no independent backup or external-file recoverability is claimed.
Cooperative controls do not guarantee forced termination or memory/output caps;
documented execution exceptions remain workload-specific. Discontinued T01 and
Windows-specific supplemental gates are superseded, not passed; their retained
legacy launch paths remain disabled. Calculations outside the CLI policy, API
work, implementation after PE6.3, staging, commits, pushes, merge and deployment require separate authorization.
