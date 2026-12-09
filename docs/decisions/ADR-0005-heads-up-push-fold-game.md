# ADR-0005 — Heads-Up Push/Fold Game and Utility Semantics

Status: ACCEPTED — explicit product-owner approval in PE4.2, 2026-12-08
Date: 2026-12-07 (Asia/Yerevan)
Decision owner: Arthur Harutyunyan
Authorization: PE4.1 contract accepted; PE4.2 accepted; PE4.3 accepted; PE4.4 accepted; PE4.5 accepted; PE4.6 and final scoped PE4 accepted; PE5.1 separately authorized for documentation

## Final scoped PE4 owner acceptance - 2026-12-09

Arthur Harutyunyan explicitly accepts PE4.6 and final scoped PE4 completion in
the PE5.1 task instruction, after independent ChatGPT review with 0 Critical and
0 Important findings. One minor precision observation remains: extreme nonzero
subnormal chip expectations can round to zero on conversion to BB units. It does
not change the accepted chip-domain mathematics. Future solver/export work must
retain chip arithmetic and detect/report such conversion loss or return a typed
error; no PE4 code is changed in this documentation-only task.

Accepted PE4.6 checkpoint: `df9708a2a034b99a3b4fd2815e0a9a8522543cbd`.
GitHub confirms CI 48150285526 (#62) completed successfully and PR #7 merged at
`3ef786a7ab49c22693c77d8664461686c64b1741`. Existing ordinary verification is
198 passed / 0 failed / 3 intentionally ignored workloads; it was not rerun here.
Accepted evidence remains bounded supplied-payoff verification. Dense real-poker
profile feasibility, solver-scale numerical accuracy and production strategy
quality are not established. No genuine equity or solver execution is authorized.

This dated owner record closes the historical PE4.6/final PE4 acceptance gates
below without rewriting those observations or the accepted mathematical body.
Only PE5.1 mathematical documentation is newly authorized. Proposed
[ADR-0006](ADR-0006-vanilla-cfr-mathematical-contract.md) requires independent
review and explicit owner acceptance; PE5.2 and subsequent tasks remain unauthorized.

## PE4.6 independent fixed-policy evaluation - 2026-12-08

Arthur Harutyunyan accepts PE4.5 after independent ChatGPT review (0 Critical,
0 Important, 0 Minor) and successful CI on both existing platforms, and authorizes
only PE4.6. Preflight: clean `feature/pe4-heads-up-game` at
`1bcda3089700245fa62046d999d2f5993e135544`. GitHub confirms PR #7 open/unmerged
with that head; CI 48046747535 (#61) completed successfully. Accepted PE3/CLI
commits remain ancestors. This dated implementation record supersedes historical
pending-acceptance/next-task restrictions below. Accepted mathematical sections
remain unchanged; final PE4 phase acceptance is not implied.

### Implemented boundary and formulas

`fixed_policy` is independent of any future solver traversal. `MatchupPayoff`
retains validated config, ordered compatible PrivateDeal, finite SB net chips
within [-S,S] and explicit origin. `reference` marks synthetic/historical reference
input, never a genuine EquityResult. `from_showdown` accepts the existing validated
ExpectedShowdownUtility and caller-supplied hands. The minimal metadata addition
replaces that result's stored big blind with its validated GameConfig and exposes
config(); numerical algorithms/accessors are unchanged. Result configuration is
verified; supplied hand identity is a binding, not independent hand provenance.

`BoundedPayoffs::new(config, limit, callback)` requires explicit finite capacity.
The callback returns a matching payoff, typed provider error or explicit absence.
Capacity is consumed before callback invocation, including failures. Exceeding
capacity never invokes another callback. Matchup/config mismatches, missing
positive-reach data and provider errors fail without retries or partial success.
Callbacks must themselves supply bounded data; request capacity is not a runtime
supervisor or permission to calculate equity. No persistent storage/cache.

`evaluate_sb(observation, bb_policy, optional_sb_policy, payoffs)` validates
initial SB context and roles before requests. Fold=-s; C=sum_compatible c/1225;
called utility=sum P(v|h,call)*U_SB and implied called equity=(U_called/S+1)/2.
Shove=(1-C)*b+C*U_called; optional mixture=(1-q)*fold+q*shove. No calls gives
explicit UndefinedNoCalls for called quantities, shove=b and no payoff request.
Explicit counterfactual action evaluation is not suppressed when own q=0.

`evaluate_bb(observation, sb_policy, optional_bb_policy, payoffs)` requires BB
response after public shove. Reuses the accepted q-conditioned posterior and
reach Z. Fold=-b; call=sum posterior*(-U_SB), preserving provider SB/BB orientation.
Optional mixture=(1-c)*fold+c*call. Structural zero yields explicit
UnreachableInformationSet without conditional EVs or comparisons. Own c=0 does
not suppress an explicitly requested counterfactual call value.

`evaluate_whole_game(config, sb_policy, bb_policy, payoffs)` implements the direct
form independently of conditional evaluation: SB fold mass=sum_h(1-q)/1326;
BB fold mass=sum_h q*(1-sum_compatible c/1225)/1326; called contribution=
sum_compatible q*c*U_SB/1624350. Analytic deterministic fold factoring avoids
unneeded BB traversal; only positive compatible called pairs request payoffs.
Three terminal branch masses normalize to one. Private chance is included once;
supplied called payoff already includes board chance. V_BB is derived as -V_SB.
No solver traversal, kernel call, board weighting or full matrix is introduced.

Private validated result fields expose ChipExpectation chips/BB units, signed
primary-minus-fold differences and optional mixtures. PayoffUsage records request
and reference-input counts per successful result. Differences within 2*tau_U
are explicitly unresolved, not graded or recommended actions. Compensated bounded
reductions, strict finite/bounds checks and nonzero-product/chance underflow
errors preserve exact structural zero versus numerical failure; no clamping,
probability floor or epsilon reach cutoff. Reference-derived called equities
remain implied reference quantities, not newly measured genuine poker equity.

### Independent bounded fixtures and execution

Primary 1000/50/100 fixtures:

| Fixture | Independent expected value / observed agreement | Actual payoff requests |
|---|---|---:|
| SB always folds, whole-game | SB -50 chips, BB +50 | 0 |
| SB always shoves / BB folds, whole-game | SB +100 chips, BB -100 | 0 |
| Called equity 1/2 | Called utility 0, distinct from shove value | 1225 conditional |
| E_called=.35, C=.4 | Fold -50, called -300, shove -60, difference -10 | 1225 conditional |
| E_called=.47, C=1 | Fold -50, shove -60, difference -10 | 1225 conditional |
| BB posterior equity .45 | Fold/call -100, difference 0 (unresolved) | 1 |
| Nonuniform BB posterior 2/3:1/3 | Call 1000/3, call-minus-fold 1300/3 | 2 |
| Sparse whole q(h)=1/2, c(v)=1/4, U=-200 | -50+(150-75/1225)/2652 = -49.94346200018469 chips | 1 |
| Same sparse profile, only caller blocked | -50+150/2652 | 0 |
| Two active SB / two BB hands, nonuniform | -50+112.5/1326-137.5/1624350 | 4 |
| Retained historical Candidate B, c(Qc Qd)=1 | Called -15335500/107019; shove 13083790100/131098275; compare fold -50 | 1 |

The q=1/3,c=1/4,U=-200 constant whole-profile example has terminal branch
masses 2/3,1/4,1/12 and analytic V_SB=-25 chips (-1/4 BB), V_BB=+25.
It was checked by explicit analytic terminal weighting and a bounded conditional
mixture (1225 reference requests), not dense whole-game traversal. Actual whole-
game execution used the sparse fixtures above. Independent direct rational,
terminal-branch and conditional-own-hand comparisons agree; reference expectations
do not reuse the production weighted-reduction helper.

Additional fixtures cover minimum 3/1/2, odd 101/3/7, max S=2^52, near-stack
blinds and S=2^52-7, both endpoints, fractional chips, ties/cancellation, tiny
positive reach, required weighted/chance underflow, invalid payoffs, role/context/
configuration/matchup mismatches, missing data, typed provider causes and exhausted
capacity. Exact zero branches make no requests. Hidden-hand variation preserves
observations, keys, conditionals, counterfactual/mixed EVs and ordered requests;
public states remain unchanged. All supplied successful payoffs in this task
were reference/private test fixtures, not newly executed genuine results.

### PE4.6 executed verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
```

All exited 0. Ordinary suite: **198 passed, 0 failed, 3 ignored**, retaining all
180 accepted regressions and the exhaustive evaluator census. Eighteen additions:
17 public fixed-policy tests and one private complete-utility configuration/binding
test. Initial 15 integration tests and the private binding test were written first
and observed RED (missing module/config API), then GREEN; endpoint coverage was
added and passed. New comparison helpers were subsequently tightened to independent
literal approved budgets rather than consulting production tolerance: tau_p=1e-12,
tau_U=(4*tau_p+64*EPSILON)*S, BB tolerance tau_U/b, with paired/difference budget
2*tau_U where needed. The 16-test target passed after that tightening.
Fresh review then identified one
Important numerical case: equal smallest-subnormal payoffs have a representable
conditional mean despite individual weighted products underflowing. A new BB
regression first failed on that case, then passed after a compensated maximum-
scaled mean fallback. The ordinary reduction remains when its products are
representable; scaling is used only to rescue loss/boundary rounding, avoiding
unnecessary scale loss in mixed tails. A bounded temporary vector retains at most
1225 conditional terms for this reduction; it is not a persistent payoff cache.
The regression also preserves the typed failure for a genuinely unrepresentable
half-minsubnormal mean. All 17 integration tests and the private binding passed
again, and the full ordinary/format/lint/check gates were repeated after the fix.
Numerical comparisons never replace exact chip-accounting checks.
CI changes only append --test fixed_policy, consistently in README/AGENTS. Remote
CI for this uncommitted diff is unverified; baseline CI above is checkpoint evidence.
No genuine equity, ignored workload, CLI smoke, solver or payoff matrix was run.
No new dependency, process framework, toolchain/environment or product-doc change.

### Concise PE4 exit-criteria preparation

| Approved exit criterion | Actual evidence and acceptance state |
|---|---|
| Mathematical game contract | Accepted ADR-0005, PE4.1; mathematical body preserved. |
| Configuration/state and legal action tree | Accepted PE4.2/PE4.3; production transition regressions retained. |
| Independent exact chip accounting and deterministic utilities | Accepted PE4.3 literals for all five paths, odd/min/max and invariant checks retained. |
| Expected showdown utilities | Accepted PE4.4 rational/terminal composition; config metadata only added here. |
| Chance law and blocker-conditioned distributions | Accepted PE4.5 combinatorics, normalization, C/Z, zero/numerical statuses retained. |
| Information boundaries | Accepted PE4.5 isolation; PE4.6 EV/request noninterference tests also pass. |
| Independent fixed-policy evaluator | Implemented with bounded reference verification; sparse actual direct-form tests, pending PE4.6 external review/owner acceptance. |
| Independent analytic reference fixtures | ADR section 11 and new rational/terminal/conditional agreements above; no genuine matchup generation. |
| Ordinary mathematical regressions | 198 passed / 0 failed / 3 ignored; format/Clippy/check pass. |
| Computational feasibility | Dense real-poker policy costs and solver-scale precision remain unverified; no full matrix or dense workload executed. |
| Scope exclusions | CFR/regrets/best response/solving, multiplayer and production strategy promotion intentionally outside PE4. |
| Outstanding acceptance | External ChatGPT review, explicit PE4.6 owner acceptance and final PE4 phase owner acceptance remain required; PE5 unauthorized. |

Fresh independent implementation review inspected the actual tracked diff and both
new untracked files against all 40 requested criteria, independently derived the
reference arithmetic and reran all 17 integration tests plus the private binding
test. One Important subnormal-mean finding was identified and resolved with its
observed RED/GREEN regression; final findings: **0 unresolved Critical, Important
or Minor**. The reviewer inspected and verified the fix. Full ordinary/lint/build
results above are implementer evidence, not a reviewer rerun. Remote CI remains
unverified for these uncommitted changes.
Final checks confirm the accepted mathematical body unchanged after line-ending
normalization, protected production/product/dependency/toolchain files unchanged,
and matching local/documented/CI target selections. Utility's reviewed metadata
change is the sole accepted-source extension. Final transcript read-back totals
198/0/3 over 16 test targets. `git diff --check` and new-file whitespace checks
pass. Git status contains only the seven intended modified files (CI, AGENTS,
README, ADR-0005, library exports, utility metadata and utility binding test) and
two new fixed-policy source/test files. Index is empty. Existing nonfatal Git
ignore-access/line-ending warnings required no configuration/environment change.
No staging, commit, push, merge or deployment. PE5 is unauthorized and unstarted.

## PE4.5 chance and information boundaries - 2026-12-08

Arthur Harutyunyan explicitly accepts PE4.4 after external ChatGPT review
(0 Critical, 0 Important, 0 Minor) and successful CI on both existing platforms,
and authorizes only PE4.5. Preflight found a clean `feature/pe4-heads-up-game`
at `b1f3ff2dbb4ffa1e4e0e30192cd7572c1820a448`. GitHub confirms PR #7 remains
open/unmerged at that head and CI run 48035738577 (#60) completed successfully.
Accepted PE3 and CLI commits remain ancestors. This dated implementation record
supersedes historical pending-acceptance and next-task restrictions below; the
accepted mathematical body remains unchanged.

Implementation follows the approved task/sections 8-10/12 design: two cohesive
modules, no duplicate Combo/Card functionality, random dealing, boards or payoff
matrix. All state/result fields are private with validated construction.

- `chance::PrivateDeal::new(sb, bb)` validates ordered compatible exact hands.
  `marginal_probability`, `joint_probability`, `conditional_probability` expose
  distinct probability laws. Integer denominators are retained as constants:
  1326 own hands, 1225 compatible opponents, 1624350 ordered deals. Joint law
  gives 1/1624350 to compatible pairs and zero to overlap; marginal 1/1326,
  conditional prior 1/1225. `compatible_opponents` lazily filters all_combos in
  canonical order; no joint matrix is materialized.
- `ActionPolicy::new(role, entries)` validates every one of 1326 unique exact
  identities and strict finite [0,1] action scalars before blockers. Private array
  addressing follows existing canonical Combo order. Roles distinguish SB shove
  from BB call after shove; Fold is derived as 1-p. Entries are independent
  decisions, not a chance distribution summing to one across hands. No schema
  or production strategy artifact is selected.
- `calling_distribution(h, &policy)` returns `CallDistribution::Calls` with
  C(h)=sum_compatible c/1225 and posterior c/sum(c), or explicit `NoCalls`.
  `conditional_shove_distribution(v, &policy)` is the mathematical helper for
  Z(v)=sum_compatible q/1225 and posterior q/sum(q), or explicit
  `UnreachableInformationSet`. A mathematical helper does not claim a shove
  occurred. `ConditionalDistribution` retains positive canonical entries and
  reach; blocked/zero-weight lookup returns zero. No posterior exists at
  structural zero, which means every compatible scalar is exactly zero.
- Maximum scaling, Neumaier compensated reductions and scaled-sum-first reach
  calculation avoid unnecessary underflow. Positive required reach/posterior
  that rounds to zero returns `NumericalDynamicRangeUnsupported`; nonfinite,
  out-of-bounds and non-normalized results fail explicitly. No tolerance cutoff,
  floor, clamping, uniform fallback or partial result. tau_p=1e-12 applies to
  normalization/complement consistency, never scalar bounds or structural zero.
- `information::InternalGameContext::new(state, deal)` composes validated public
  state with an internal private deal. `Observation::new(state, actor, own_hand)`
  validates applicability/actor and snapshots public config, monetary values,
  history, legal actions and only one's own Combo. The direct constructor cannot
  attest supplied own-hand provenance; context.observation binds it to the deal.
  No opponent hand, full deal, internal reference, future outcome or EV is stored
  in an observation. Initial SB and post-shove BB are the only allowed decisions.
- `Observation::information_set` returns a deterministic typed value identity
  of config, actor/position, own canonical Combo and exact public history. The
  dedicated key implicitly fixes supported rules and integer one-chip units.
  No addresses, hidden identities, production encoding or hash algorithm.
  `compatible_prior`, `action_probability` use legitimate own-hand inputs only.
  Observation.calling_distribution requires SB; Observation.shove_posterior
  requires BB after the observed public shove. Role misuse returns typed errors;
  invalid public-state and chance causes are preserved through Error::source.

Independent blocker fixtures for As Kh: AA=3, KK=3, QQ=6, AKs=2, AKo=7,
AQs=3, AQo=9. Unconditional class counts remain 6/4/12, never uniform 1/169.
Additional As Ks and As Ah blockers match independent remaining-rank/suit counts.
AA-only calls give 3/1225 reach for As Kh and 6/1225 for Qc Qd, with 1/3 or
1/6 called posterior. Never/always/mixed call and shove policies match zero,
one or their constant action scalar; compatible weights 1 and 1/2 give
3/(2*1225) reach and 2/3:1/3 posterior. Blocked positive weights contribute zero.

Numerical fixtures preserve sub-tolerance positive reach, multiple tiny weights,
smallest normal weights, uniform smallest-subnormal weights (reach exactly
f64::from_bits(1)), representable mixed tails and compensated small increments.
A lone smallest-subnormal weight underflows reach and fails numerically; a
smallest-subnormal tail divided among three unit weights underflows posterior
and fails numerically. These failures are not structural zero; no arbitrary
minimum probability is selected. Tests do not certify solver-scale accuracy.

Hidden-opponent variation at both decisions preserves observations, keys, legal
actions, own-policy lookup, compatible priors and relevant conditionals. Canonical
own-card reversal preserves identity; own-hand/stack/each blind/seat assignment
changes distinguish keys. CalledAllIn and every fold/showdown terminal reject
observation/key creation. Public fields/accessors contain only legitimate data;
this establishes the typed Rust boundary, not broader security isolation.

### PE4.5 executed verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
```

All exited 0. Ordinary suite: **180 passed, 0 failed, 3 ignored**. All prior
160 passing regressions and the exhaustive evaluator census remain covered.
Twenty new tests: 13 chance integration, six information integration and one
private corrupted-game-state regression. Before production code, both new test
targets containing the initial 17 tests failed to compile specifically because
chance/information modules were absent (RED). After implementation those 17
passed (GREEN); the three additional review/coverage checks and all existing
regressions passed in the full run. No test execution used ignored flags.
The only CI change appends the two actual integration targets, matching
README/AGENTS. Remote CI for this uncommitted diff is unverified; the accepted
baseline run above is historical checkpoint evidence. No genuine equity, CLI
smoke, solver or full matchup matrix was executed or generated. Game, PE3,
CLI and expected-utility production code, dependencies and product documents
are unchanged. No staging, commit, push, merge or deployment.

Fresh independent source/diff/test/documentation review addressed all 36 task
criteria: **0 Critical, 0 Important, 0 Minor findings**. The reviewer derived the
chance denominators, blocker counts and posterior formulas independently and
reran all 20 new bounded tests successfully. The full ordinary suite and
format/lint/compilation evidence above is implementer execution; the reviewer
did not independently repeat those broader gates or query remote CI.
Final scope checks confirm the accepted mathematical body is unchanged after
line-ending normalization, all protected game/card/combo/equity/utility/CLI,
product/dependency/toolchain files are unchanged, target selections match and
`git diff --check` passes. Final Git status has only six intended modified files
(CI, AGENTS, README, ADR-0005, library exports and game unit tests) and four new
chance/information source/test files. The index is empty. Existing nonfatal
Git global-ignore access/line-ending warnings required no configuration change.
PE4.5 awaits external ChatGPT review and explicit owner acceptance;
PE4.6 remains unauthorized and unstarted.

## PE4.4 showdown expected utility - 2026-12-08

Arthur Harutyunyan accepts PE4.3 after external ChatGPT review (0 Critical,
0 Important, 0 Minor) and owner-supplied successful CI run 48025831747 (#59),
and authorizes only PE4.4. Preflight: clean `feature/pe4-heads-up-game` at
`e315ce5b578d71f247187e380db840b9321d9fdb`. GitHub confirms PR #7 remains open,
unmerged, with that head. Accepted PE3/CLI checkpoints remain ancestors. This
record supersedes historical pending-acceptance restrictions below, without
changing the accepted mathematical body.

Public APIs in `utility`:

```text
expected_showdown_utility(&GameConfig, &EquityResult)
    -> Result<ExpectedShowdownUtility, UtilityError>
calculate_called_showdown_utility(&GameState, Combo, Combo, &EquityControl<'_>)
    -> Result<ExpectedShowdownUtility, UtilityError>
```

The pure conversion assumes SB/Hero and BB/Villain orientation; EquityResult
has no hand provenance. The direct path validates state, CalledAllIn and overlap
before calling actual `exact_equity` exactly once with the same caller control.
Original typed equity errors remain causes, including nested evaluator failures.
There is no retry, implicit control, fallback, partial publication or state mutation.
The unresolved state retains its pot/history/contributions, no settlement and
`terminal_utilities() == None`. Expected payoff is separate from strategic action
EV and from realized integer-chip accounting.

The private validated result retains unreduced signed i128 numerator S*(W-L),
u64 denominator N=1712304, the validated big blind and one SB f64 chip value.
BB is derived by negation; BB units divide by b. Checked count conservation,
complete count, signed arithmetic, finiteness and bounds fail explicitly.
Conversion separates integer quotient and remainder at the f64 boundary so
certain outcomes near S=2^52 do not round beyond S; no clamping is used.

Historical Candidate B counts 730541/975909/5854 over 1712304 give exact numerator
-245368000, reduced reference -15335500/107019 chips, approximately
-143.29698464758593 chips / -1.4329698464758593 BB for SB at 1000/50/100.
Reversing W/L reverses both signs without changing ties or magnitudes. These
are retained independently verified counts, not a newly produced EquityResult.
New bounded fixtures cover certain wins/losses, all ties, equal W/L with ties,
1/2/1 over 4 (-250/+250 chips), fractional 101/3 chips, malformed/overflowing
counts, incomplete results, minimum 3/1/2, odd 101/3/7, maximum 2^52 and near-stack
blinds, plus the S=2^52-7 floating endpoint regression. Independent deterministic
PE4.3 terminal utilities and probability weighting agree with signed count
conversion; equity-based equivalence is also checked. Integer/state assertions
are exact; comparisons retain tau_p=1e-12 and tau_U(S)=(4*tau_p+64*EPSILON)*S,
with tau_U/b for BB units and 2*tau_U for zero-sum pairs.

### PE4.4 executed verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
```

All exited 0. Ordinary suite: **160 passed, 0 failed, 3 ignored**. All 149
accepted regressions remain covered, including the exhaustive evaluator census.
Eleven additions: seven private utility tests, one private corrupted-game-state
test and three public utility integration tests. All eleven were observed RED
against stubs before implementation and passed in the complete ordinary run.
Public actual-kernel integration used only immediate cancellation/deadline or
preflight rejection (zero completed boards). Successful composition used private
count fixtures; no successful genuine end-to-end board enumeration is claimed.
No genuine equity, ignored workload or CLI smoke calculation occurred.
The only CI edit adds `--test utility` to the unchanged ordinary selection,
matching README/AGENTS. Remote CI for this uncommitted diff is unverified.
PE3 algorithms, EquityResult privacy, CLI and game production source are unchanged;
no dependency or accepted mathematical body changed.

Fresh independent implementation review examined the actual tracked diff and all
three new utility files against all 32 task criteria: **0 Critical, 0 Important,
0 Minor findings**. The reviewer independently derived Candidate B's fraction
(GCD 16), checked numerical conversion and reran all 11 new bounded tests, all
passing. The reviewer did not repeat the full ordinary suite, lint/check gates
or remote CI; those local full-suite observations above are implementer evidence.
Final scope checks confirm the accepted mathematical body is unchanged after
line-ending normalization, protected production/product/toolchain files are
unchanged, `git diff --check` passes and the index is empty. Final working tree
contains only the six intended modified files (CI, AGENTS, README, ADR-0005,
lib export and game unit tests) plus the three new utility files. No changes
are staged. Git emits existing nonfatal global-ignore access and line-ending
warnings; no environment/configuration changes were made.
PE4.4 awaits external ChatGPT review and explicit owner acceptance;
PE4.5 remains unauthorized and unstarted. No stage/commit/push/merge/deploy.

## PE4.3 betting and terminal accounting - 2026-12-08

Arthur Harutyunyan explicitly accepts PE4.2 after external ChatGPT review
(0 Critical, 0 Important, 0 Minor) and CI on both existing platforms, and
authorizes PE4.3. Reviewed checkpoint: `5abcd72e2c5cb6fd9a0099c2f5f02356c152b9e5`;
owner-supplied successful CI: run 48011575106 (#58). Preflight found a clean tree
on `feature/pe4-heads-up-game` at that exact checkpoint. GitHub confirms PR #7 is
open with the matching head; accepted PE3/CLI commits remain ancestors. This record
supersedes the historical PE4.2 pending-acceptance and PE4.3 restriction text below,
without changing the accepted mathematical body or numerical conventions.

Public successor APIs:

```text
GameState::apply_action(&self, actor: SeatId, action: Action)
    -> Result<GameState, TransitionError>
GameState::settle_showdown(&self, outcome: ShowdownOutcome)
    -> Result<GameState, TransitionError>
GameState::final_stacks(&self) -> Result<Option<[u64; 2]>, StateError>
GameState::terminal_utilities(&self) -> Result<Option<[i64; 2]>, StateError>
```

Transitions preserve the original state on success or failure, validating the
source, actor/action, checked candidate transfers and complete successor before
publication. Each successful strategic action adds exactly one actor-tagged record.
Showdown settlement adds none. `validate_action` remains read-only. Supplied
`ShowdownOutcome` has only SB win, BB win and tie, and is accepted only from a
valid CalledAllIn state; it is not an assertion that cards/boards were evaluated.
No repeated settlement, actions during chance or terminal reopening is possible.

Live pot includes unmatched contributions while a response is unresolved. On SB
fold, BB receives return `b-s` and award `2s`; on BB fold, SB receives return `S-b`
and award `2b`. Called winners receive `2S`; a tie receives `S` each. Settlement
clears live pot/contributions and retains immutable outcome, gross contributions,
returns and matched awards. Every positional array is `[SB, BB]`. Final stacks
are authoritative only in `GameState.remaining`; terminal utilities are checked
signed derivations `final-S`, not independently stored values. Before settlement
both terminal accessors return `None`; invalid states return typed errors.

Financial validation independently checks the accepted outcome table against
history, gross contributions, exact returns/recipients, awards/recipients,
historical pot exhaustion, reconstructed final stacks, signed utility bounds and
zero-sum conservation. Conserving total chips alone is insufficient. Original
live-state/structural checks are retained. No public unchecked constructor or
mutator exposes partial states or fabricated settlements.

All five paths are tested through production APIs with literal primary and
101/3/7 expectations, not solely synthetic fixtures. The primary terminal final
stacks/utilities are 950/1050 (-50/+50), 1100/900 (+100/-100), 2000/0 (+1000/-1000),
0/2000 (-1000/+1000), and 1000/1000 (0/0). Odd-chip finals are 98/104, 108/94,
202/0, 0/202 and 101/101; their utilities are -3/+3, +7/-7, +101/-101,
-101/+101 and 0/0. Minimum 3/1/2, maximum `S=2^52` with small and near-stack
blinds, and a bounded 35-configuration small-stack sweep cover every terminal.
Maximal called pot is exactly `2^53`. No smaller stack cap, floating-point
accounting, odd-chip rule or blind-ratio restriction is introduced.

### PE4.3 executed verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

Ordinary suite: **149 passed, 0 failed, 3 ignored**, exit 0. All accepted 139
tests remain covered. Ten additions comprise five public integration tests and
five private unit tests. Both new groups were observed RED: all five public
tests failed against transition stubs; all five private tests exposed missing
financial checks or accessors. After implementation both groups passed, followed
by the full ordinary selection. Existing test assertions/fixtures remain intact;
only the old private-fixture introductory comment was updated for current scope.
No ignored workload, genuine equity calculation or CLI smoke run occurred.
Formatting, Clippy and all-target check passed, exit 0. CI and the existing target
selection are unchanged. Remote CI for these uncommitted changes is unverified.

Fresh-context reviewer `pe4_3_final_review` independently inspected the actual
six-file diff, original contracts, public/private tests and all 30 requested
criteria. Findings: **0 Critical, 0 Important, 0 Minor**, no declined-to-judge
items. Their independent chip-transfer derivations confirm both fold returns/
awards, all called outcomes, pre-hand utility baseline and maximum-domain math.
They verified the immutable ownership convention, financial rejection of wrong
allocations and absence of PE4.4 work. Their review was static; they ran no
build/tests/calculation and did not independently verify remote CI.

Final scope checks: all 31 checked documentation paths/anchors resolve. Every
pre-existing game test/helper body is preserved; accepted ADR mathematical text
is unchanged. Protected PE3/CLI source/tests, dependencies, toolchain, approved
product documents, mathematical specification and CI remain untouched. Only
`src/game.rs`, `src/game/tests.rs`, `tests/game.rs`, README, AGENTS and this ADR
implementation record are modified. `git diff --check` passes and nothing is
staged; no commit/push/merge/deploy occurred.

**PE4.3 — READY FOR INDEPENDENT REVIEW.** Stop for external ChatGPT review and
explicit owner acceptance. PE4.4 remains unauthorized. No board evaluation,
equity/expected utility, private-card deal, chance probability, strategy, CFR or
solver functionality is implemented; PE3 and the developer CLI are unchanged.

## PE4.2 owner acceptance and implementation boundary - 2026-12-08

Arthur Harutyunyan explicitly accepts ADR-0005 in full, including its accounting,
information, chance and numerical conventions, following external ChatGPT review
with 0 Critical, 0 Important and 0 Minor findings. This approval supersedes the
historical PROPOSED/approval-pending statements preserved below; the reviewed
mathematical content and numerical conventions are unchanged.

PE4.2 starts at reviewed commit `aa3f2f416c0b0af746169fa1e0f22cb5471ecb7c`, clean
on `feature/pe4-heads-up-game`. GitHub confirms PR #7 remains open with this head;
the existing branch is retained. Accepted PE3/CLI merges remain ancestors.
The owner reports PE4.1 CI run 47897546673 passed both existing platforms; this is
not a CI claim about the new uncommitted PE4.2 changes.

The foundation implements restricted validated `GameConfig`, seat/position/action
types, phase/history descriptions, read-only action validation, structural state
invariants and checked post-blind `GameState::new`. Exactly two seats/equal stacks
and SB/Button assignment are enforced by the narrow constructor; negative/fractional
chips and unsupported game-feature fields are not representable. Distinct labels
and `S>b>s>0`, `S<=2^52` are validated. No abstract/general configuration parser,
serialization, unequal-stack feature or silently discarded option is introduced.

Starting stacks and historical posted blinds derive immutably from configuration.
Acting player/legal actions derive from phase, with phase/history consistency
validated. Public state contains only config, remaining chips, live contributions,
inclusive pot, public history, phase and optional sealed settlement record; no
private cards, board or solver state. No public raw-state or settlement constructor
exists. Only initial posting is performed. Phase/history validation does not apply
actions, transfer chips or settle results.

The settled-phase representation reserves an immutable outcome/contributions/
returns/awards record for PE4.3. PE4.2 validates its presence/history linkage, cleared
live funds and total final-stack conservation using private synthetic fixtures.
It does not compute or certify settlement-ledger amounts or utilities; PE4.3 must
provide their financial validation before introducing any production settled-state
construction. Pending showdown has no settlement record, actor or legal actions.

The 1000/50/100 initial fixture has remaining `(950,900)`, contributions `(50,100)`,
pot 150 and total 2000. The 101/3/7 fixture has `(98,94)`, `(3,7)`, pot 10, total
202. Minimum 3/1/2 and maximum `S=2^52`, including blinds `S-2,S-1`, are covered
with independently written integer expectations. Invalid config/history/actions,
phase-specific balances, checked overflow/underflow and unchanged state after
validation are covered by focused tests. No expected-value/rational, observation,
chance-enumeration, betting, terminal-accounting or solver implementation is added.

### PE4.2 verification and review

Executed the same ordinary selection locally as recorded in README/AGENTS/CI:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

Ordinary results: **139 passed, 0 failed, 3 ignored**, exit 0. All prior 123 tests
remain selected; additions are 9 `tests/game.rs` integration tests and 7 private
game unit tests. Configuration, state/history and invariant groups were first
observed failing against incomplete implementations, then passed after implementation.
No genuine equity calculation, ignored benchmark, PE3-R3/R4 workload or solver
experiment ran. Formatting, Clippy, all-target compilation and whitespace checks
passed (exit 0). CI changes only append `--test game`; remote CI for this
uncommitted diff has not run.

Fresh-context read-only reviewer `pe4_2_final_review` inspected the actual tracked
diff, all three new source/test files, task and accepted contract against all
24 requested implementation criteria. Findings: **0 Critical, 0 Important,
0 Minor**, no declined-to-judge items. The reviewer confirmed constructors,
accounting, invariants, history/action tables, private synthetic test seams and
the PE4.3 boundary; no builds/tests/calculations were rerun by that reviewer and
the reported execution history is distinguished from static verification.

All 37 checked local documentation paths/anchors resolved. Protected-file checks
confirm the reviewed ADR mathematical body is unchanged, as are existing PE3/CLI
source/tests, dependencies/toolchain, earlier accepted ADRs, approved product
documents and mathematical specification. The only library-root change exports
`game`. Nine changed/new files are confined to the module/tests, that export,
CI selection and four requested documentation files. Nothing is staged; no
commit, push, merge or deployment occurred.

**PE4.2 — READY FOR INDEPENDENT REVIEW.** Stop for external ChatGPT review and
explicit product-owner acceptance. This task does not accept its own implementation
or authorize PE4.3. Settlement financial validation, production noninitial states,
action application and all later functionality remain unimplemented.

## 1. Context, baseline and approval boundary

The approved product documents specify a restricted HU engineering game before
CFR, independent solver-quality verification and application integration. This
ADR makes that game's accounting, chance, information and utility contracts
precise. It is not a complete tournament model or a strategy recommendation.

Accepted PE3 merge: `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`.
Reviewed CLI commit: `0d705386f788bca1434d55395ffe60795ee53bf6`.
GitHub confirms PR #6 merged into main at actual merge commit
`102c5f06b7a0bfbf6a13d3693463c17a07382a0e`; local main and HEAD match.
Both required commits are ancestors of main. Initial working tree was clean.
The checkout was already on `feature/pe4-heads-up-game`, at that same merge,
rather than main. This existing task branch was preserved without overwrite,
reset or changes on main. The owner records CLI independent review/CI acceptance
and merge; no new CLI calculation or CI result is claimed here.

The user-specified game/utility constraints below are binding design inputs.
The ADR as a whole, including its representation and numerical recommendations,
remains PROPOSED. Approval of it will not itself authorize implementation or CFR.
Historical pending-acceptance text in unchanged product documents/ADRs is read in
light of the subsequent explicit PE3/CLI owner approvals, not silently rewritten.

## 2. Options considered

- **Inclusive pot with explicit unmatched returns (recommended):** every live
  committed chip is in the pot; settlement separately records returns and awards.
  Simple conservation at every state, and no double-counting of refunds.
- **Track matched and unmatched funds separately throughout:** equivalent final
  balances, but more live fields/invariants for this two-decision game. Deferred.
- **Award the entire live pot on folds:** final stacks can be identical, but
  reporting the whole transfer as winnings obscures returned own chips. Rejected
  as the settlement record convention; equivalence is shown in section 5.

Keep the current Card/Combo/equity components and a small game/utility boundary.
A general betting engine or new module framework is unnecessary. Arbitrary-size
chip arithmetic and a large unchecked machine-integer domain add complexity;
the proposed bounded machine-integer/f64 domain is explained in section 12.

## 3. Supported configuration and rejection boundary

Exactly two distinct occupied seats, identified for the hand as SB/Button and
BB. SB is Button and acts first; the BB is the other player. No extra seats,
duplicate identities or alternative position assignments. Positions are fixed
within one hand; multi-hand button rotation is outside this contract.

Both pre-hand stacks equal the positive integer `S`, with integer blinds `s,b`:

`S > b > s > 0`.

Each chip is one indivisible unit. The effective starting depth is `S/b` BB,
which may be fractional. No requirement that `b=2s` or that `S` is a multiple of
either blind. Both posts come from the original stacks, never from extra funds.
No ante, rake, bounty, ICM, external payouts or postflop betting.

Reject unsupported fields/features rather than dropping them. Conceptual failure
classes (names are not a public API commitment): `InvalidConfiguration` for bad
integer/sign/order/seat assignments, `UnsupportedConfiguration` for unequal
stacks, extra players, ante/rake/payout features; `ArithmeticOverflow` or
`ChipDomainUnsupported` for unsafe representation. Missing values, fractional
chips, zero/negative amounts, `S<=b`, `b<=s`, repeated seats, SB not Button or BB
not the other seat must fail before blind posting. No partial initial state.
The proposed machine domain in section 12 adds an explicit upper bound, not a
new poker rule.

## 4. State, legal actions and invariants

Minimal semantic fields, without prescribing serialization or a class hierarchy:

| Field | Meaning |
|---|---|
| Configuration/identity | Validated rule version, chip unit, ordered seats/positions and `(S,s,b)`; value identity, not a Rust hash or pointer. |
| Starting stacks | Immutable `(S,S)` before posts. |
| Posted blinds | Immutable historical `(s,b)`, included in contributions, not extra live money. |
| Remaining stacks `r` | Uncommitted chips owned by each player; final stacks after settlement. |
| Live contributions `k` | Chips currently committed by each player, including posts and unmatched chips. |
| Live pot `P` | Inclusive total `k_SB+k_BB`; not additional money on top of those contributions. |
| Public history | Exact actor-tagged sequence of legal actions; blind posting is fixed setup, not a player action. |
| Phase | SB decision, BB response, called-all-in chance pending, or settled terminal. |
| Acting player/legal actions | Derived from phase/history; never independently mutable inconsistent fields. |
| Terminal outcome/settlement | Only after settlement: fold/winner/tie, historical gross contributions, unmatched returns, pot awards, final stacks and signed net utilities. |

Additional action cost is a transfer from remaining stack to live contribution;
it is not the player's total contribution. A return refunds uncalled committed
chips; an award distributes the matched pot. Neither is itself net utility.

Complete tree (the fold labels are actor-specific):

```text
SB decision: []                       legal {SB Fold, SB Shove}
  SB Fold                            -> settle; no actions
  SB Shove
    BB response: [SB Shove]          legal {BB Fold, BB Call}
      BB Fold                        -> settle; no actions
      BB Call                        -> called-all-in chance -> win/loss/tie settlement
```

Only these prefixes and terminal histories are legal. Reject wrong actor,
unknown action, repeated shove/call, wrong history, any terminal action and any
attempt to reopen betting. There is no check, limp, partial raise, re-raise or
extra street. Rejection leaves the prior state unchanged. Posting, transfers and
settlement must be atomic after all validation/checked arithmetic succeeds.

The called-all-in phase has no acting player or legal strategic actions. Its pot
remains escrowed until a showdown outcome is settled; it is a chance/settlement
boundary, not an extra betting state. A complete expectation may integrate that
chance node for value evaluation, but does not fabricate fractional final chip
stacks or mark an unresolved deterministic settlement as paid.

For every live state: `r_i>=0`, `k_i>=0`, `r_i+k_i=S`,
`P=k_SB+k_BB`, and `r_SB+r_BB+P=2S`. Do not add `P` and `k` a second time.
At settled states, `P=0` and both live `k_i=0`; final `r_SB+r_BB=2S`.
Preserve gross contributions, returns and awards in the immutable settlement
record, not as live chips. Posted-blind/history records persist but are not added
to conservation. The table in section 5 exhausts legal live monetary states.

## 5. Chip transfers and terminal settlement

| Live phase | Remaining `(SB,BB)` | Live contributions `(SB,BB)` | Inclusive pot | Next actor |
|---|---|---|---|---|
| After blind posting | `(S-s,S-b)` | `(s,b)` | `s+b` | SB |
| After SB shove | `(0,S-b)` | `(S,b)` | `S+b` | BB |
| After BB call, chance pending | `(0,0)` | `(S,S)` | `2S` | None |

SB shove adds `S-s`, not `S`; BB call adds `S-b`, not `S` or `S-s`.
All unresolved contributions, including unmatched ones, remain in the pot until
the response determines settlement. No refund is performed twice.

| Terminal event | Unmatched returns `(SB,BB)` | Matched-pot awards `(SB,BB)` | Final stacks `(SB,BB)` | Net utilities `(SB,BB)` |
|---|---|---|---|---|
| SB folds | `(0,b-s)` | `(0,2s)` | `(S-s,S+s)` | `(-s,+s)` |
| SB shoves, BB folds | `(S-b,0)` | `(2b,0)` | `(S+b,S-b)` | `(+b,-b)` |
| SB wins called showdown | `(0,0)` | `(2S,0)` | `(2S,0)` | `(+S,-S)` |
| BB wins called showdown | `(0,0)` | `(0,2S)` | `(0,2S)` | `(-S,+S)` |
| Called showdown ties | `(0,0)` | `(S,S)` | `(S,S)` | `(0,0)` |

For each seat, `final = remaining_before_settlement + return + award` and
`utility = final - S`. Utility is signed net profit from the **pre-hand** stack,
not final balance and not a result relative to the post-blind remaining stack.
No additional blind/call-cost penalty is subtracted from this utility.

On SB fold, BB receives `(b-s)+2s=b+s`, the entire initial pot: gross pot award
`s+b` would have the same final balance `S-b+s+b=S+s`. The chosen ledger identifies
`b-s` as returned money and `2s` as matched award. On BB fold, SB receives
`(S-b)+2b=S+b`, equal to the entire shove-state pot. This proves the alternative
gross-transfer representation gives identical final stacks without adding both
versions. In each case returns plus awards exhaust the pre-settlement pot.

All five final-stack pairs sum to `2S`; subtracting `(S,S)` proves zero-sum utility.
Called pot `2S` is even even when `S` is odd, so a tie pays exactly `S` each.
No odd-chip priority rule or side-pot model is needed.

## 6. Independent integer-chip fixtures

Primary `(S,s,b)=(1000,50,100)`, effective pre-hand depth `10 BB`:

| Live phase | Remaining | Contributions | Pot | Additional cost just paid |
|---|---|---|---:|---|
| Posted | `(950,900)` | `(50,100)` | 150 | Posts `(50,100)` |
| Shoved | `(0,900)` | `(1000,100)` | 1100 | SB 950 |
| Called, before settlement | `(0,0)` | `(1000,1000)` | 2000 | BB 900 |

| Terminal | Returns | Awards | Final stacks | Net utilities |
|---|---|---|---|---|
| SB fold | `(0,50)` | `(0,100)` | `(950,1050)` | `(-50,+50)` |
| BB fold | `(900,0)` | `(200,0)` | `(1100,900)` | `(+100,-100)` |
| SB win | `(0,0)` | `(2000,0)` | `(2000,0)` | `(+1000,-1000)` |
| BB win | `(0,0)` | `(0,2000)` | `(0,2000)` | `(-1000,+1000)` |
| Tie | `(0,0)` | `(1000,1000)` | `(1000,1000)` | `(0,0)` |

Second fixture `(101,3,7)` uses odd amounts and nonstandard blind ratio `7/3`;
effective starting depth is `101/7 BB`. Its legal live states are:

| Live phase | Remaining | Contributions | Pot | Additional cost just paid |
|---|---|---|---:|---|
| Posted | `(98,94)` | `(3,7)` | 10 | Posts `(3,7)` |
| Shoved | `(0,94)` | `(101,7)` | 108 | SB 98 |
| Called, before settlement | `(0,0)` | `(101,101)` | 202 | BB 94 |

| Terminal | Returns | Awards | Final stacks | Net utilities |
|---|---|---|---|---|
| SB fold | `(0,4)` | `(0,6)` | `(98,104)` | `(-3,+3)` |
| BB fold | `(94,0)` | `(14,0)` | `(108,94)` | `(+7,-7)` |
| SB win | `(0,0)` | `(202,0)` | `(202,0)` | `(+101,-101)` |
| BB win | `(0,0)` | `(0,202)` | `(0,202)` | `(-101,+101)` |
| Tie | `(0,0)` | `(101,101)` | `(101,101)` | `(0,0)` |

All terminal live pots/contributions are zero. Check the above using simple chip
transfers, independently of a future transition function. Invalid fixtures:
`(100,50,100)` rejects `S<=b`; `(1000,100,50)` rejects reversed blinds;
`(1000,0,100)` and negative/fractional inputs reject invalid chip amounts;
per-seat stacks `(1000,900)` reject unequal stacks; extra seat,
duplicate seat, wrong Button, ante/rake/ICM fields and unsafe-size input reject
under section 3/12. No invalid fixture may post blinds or silently coerce values.

## 7. Called showdown expectation and PE3 compatibility

For compatible exact hands `h=H_SB`, `v=H_BB`, use SB as PE3 Hero and BB as
Villain. The existing `exact_equity(hero, villain, &EquityControl)` returns a
private complete `EquityResult` or typed `EquityError`. Its read-only W/L/T/N and
equity/numerator accessors remain unchanged. Existing Card/Combo identities and
compatibility checks are authoritative; no second evaluator or board iterator.

`W+L+T=N=C(48,5)=1712304`, so `p_win=W/N`, `p_loss=L/N`, `p_tie=T/N`
sum to one. Then:

`E_SB=(2W+T)/(2N)=p_win+p_tie/2`;

`U_SB=S*p_win-S*p_loss=S*(W-L)/N`;

`2E_SB-1=(2W+T-N)/N=(W-L)/N`, hence
`U_SB=S*(2E_SB-1)` and `U_BB=-U_SB`.

This is an expected **net** called-showdown utility, not the gross `2S*E_SB`
expected award; subtract `S` to pass from award to net utility. Keep counts and
rational numerators exact through the reference derivation, then convert once at
the declared numeric boundary. Signed subtraction must precede multiplication;
never subtract unsigned `W-L` when `W<L`.

Overlap, evaluator/invariant/count failure, cancellation or deadline must propagate
with the original typed equity cause and private evaluation context to the caller
of future utility evaluation. Do not forge a game result, zero equity, zero utility,
partial expectation or settled stacks. Already settled fold outcomes do not need
equity. Zero-probability called branches may be skipped without an equity request;
every required positive-weight payoff must be present and valid or fail explicitly.
No default unlimited control, automatic retry or new execution authorization is
introduced. Hidden hands in failure context must not enter a strategy observation.

### Historical Candidate B, not a new calculation

Independent [full-reference evidence](../reviews/pe3-task5c2-full-oracle-result.md)
provides `h=As Kh`, `v=Qc Qd`, `W=730541,L=975909,T=5854,N=1712304`.
For `S=1000,b=100`:

`W-L=-245368`;
`U_SB=-245368000/1712304=-15335500/107019` chips
`= -143.29698464758593` chips `= -153355/107019 BB`
`= -1.4329698464758593 BB`.

`U_BB=+15335500/107019` chips `=+143.29698464758593` chips
`=+1.4329698464758593 BB`. Exact `H2=1466936`, `D2=3424608` gives
`1000*(2H2/D2-1)` equal to the same rational. These are fixed-pair called
showdown values; shove optimality requires fold EV and a compatible calling
strategy, not this fixed-pair equity alone. No matchup was rerun.

## 8. Private-card chance law

Two unordered distinct cards per player, with ordered player identities. Deal
SB uniformly from 1326 combinations, then BB uniformly from 1225 compatible
combinations. Internal Card IDs and sorted Combo pairs follow ADR-0002.

`D=C(52,2)*C(50,2)=1326*1225=1624350`.

`P(h,v)=1/D` if compatible, otherwise `0`.
There are D legal ordered pairs, so the joint sum is `D/D=1`.
For any fixed h, summing 1225 compatible v gives `P(h)=1225/D=1/1326`;
symmetrically `P(v)=1/1326`. Thus each player's marginal sums to one.
Conditioning on own hand gives `P(v|h)=1/1225` for compatible v (zero otherwise),
and `P(h|v)=1/1225` for compatible h. Each conditional sum is `1225/1225=1`.
This conditioning is separate from the uniform N-board law conditional on both
hands; do not multiply the private-deal prior into a fixed-pair equity twice.

169-category probabilities are not uniform: an individual pair class has `6/1326`,
suited nonpair `4/1326`, offsuit nonpair `12/1326` marginal mass.
`13*6+78*4+78*12=1326`. Conditional class masses require counting compatible
exact combos after blockers; category counts cannot replace that computation.
No full private-hand/payoff matrix is enumerated by this contract task.

## 9. Full state, observations and information sets

- **Full internal state:** validated public state, both exact hands and, when
  resolving chance, the legal board/outcome. Before showdown, future board state
  is unavailable to players, whether internally deferred or held by chance.
- **Public state:** section 4 configuration, monetary state and action history;
  no private hands or future board. This initial game has no public flop decision.
- **Acting-player observation:** public configuration/history, own canonical
  Combo, actor/position and applicable legal actions. Public monetary fields are
  deterministic from validated configuration/history, not independent hidden keys.
- **Strategy information-set identity (proposed):** `(rule/config value identity,
  acting seat/position, canonical own Combo, exact public action history)`.
  SB uses `[]`; BB uses `[SB Shove]`. Include stack/blind/unit/seat assignment
  identity; changing them must not alias another game. No production key encoding,
  strategy-file schema or hash algorithm is selected here.
- **Terminal payoff evaluator:** may use both hands and the board/outcome or
  complete conditional equity. It does not choose a player's strategy/action.

Two histories with the same legitimate observation must map to the same info set
despite differing hidden opponent cards. No opponent Combo, future cards/action,
equity against the actual hidden hand, terminal outcome, payoff-cache identity,
hidden-state pointer or hidden error context may influence observation, key,
available actions or policy lookup. Own-card argument order canonicalizes to the
same Combo/key. No 169-class merging or suit-isomorphic information compression.
BB may use the public shove as evidence via a policy-conditioned posterior, but
must not read the actual SB hand to choose its action.

Later tests must vary hidden hands/boards while holding legitimate observations
fixed and assert identical keys/actions/policy outputs; vary own hand, public
history or configuration and check that distinct legitimate states do not alias.
No acting-player view exists after termination; no terminal result is retroactively
available to the decision that preceded it. Public showdown revelation, if ever
represented, occurs only after the last strategy decision.

## 10. Fixed policies and conditional action values

`q(h)` is SB shove probability, `1-q(h)` its fold probability.
`c(v)` is BB call probability **after observing a shove**, `1-c(v)` its fold
probability then. For a fixed configuration these are functions only of their
own legitimate info sets. Require every needed exact-hand entry, unique canonical
identity, finite probability in `[0,1]`, legal action names and normalization.
Missing entries do not default to zero/uniform, including at unreachable sets.
Invalid policies fail explicitly; validate the whole supplied policy before
filtering to compatible hands. A storage format is not selected.

A policy may assign the same probability to several exact hands (including all
members of a class), but keys, compatibility and chance weights remain exact-combo.
No implicit class expansion or uniform 169-class chance law is introduced.

The primary mathematical parameter is one scalar q/c with the complement derived
as `1-p`. If a later boundary accepts both action probabilities, validate both and
their sum using the approved numerical rule before deriving the complement; do
not silently repair negative/NaN/out-of-range or materially non-normalized data.

### 10.1 SB holding h

`EV_SB_fold(h)=-s`.

`EV_SB_shove(h)=sum_compatible_v P(v|h)*[(1-c(v))*b+c(v)*U_SB(h,v)]`.

Let `C(h)=sum P(v|h)*c(v)`. If `C(h)>0`,

`E_called(h)=[sum P(v|h)*c(v)*E_SB(h,v)]/C(h)`.

Expanding the sum, using `sum P(v|h)=1`, gives:

`EV_SB_shove(h)=(1-C(h))*b+C(h)*S*(2E_called(h)-1)`.

If `C(h)=0`, every compatible nonnegative call mass is zero. Shove EV is `b`
and called equity is explicitly `UndefinedNoCalls`, not zero, NaN or a division.
The SB mixed-policy value at h is `(1-q(h))*(-s)+q(h)*EV_SB_shove(h)`.
Equity against all opponent hands differs from the call-conditioned equity
because calling reweights/selects hands; C itself varies with h because blockers
remove different v. A player's known cards change effective calling frequency
without revealing the opponent's actual hand.

### 10.2 BB holding v after observing a shove

Prior `P(h|v)=1/1225` on compatible hands. Let
`Z(v)=sum_compatible_h P(h|v)*q(h)`.
For `Z(v)>0`, Bayes gives

`P(h|v,shove)=P(h|v)*q(h)/Z(v)`;

its sum is `Z/Z=1`. Equivalently it is `q(h)/sum_compatible q`, using the
uniform prior. The actual hidden h is never a conditioning input to policy lookup.

`EV_BB_fold(v)=-b`;
`EV_BB_call(v)=sum P(h|v,shove)*U_BB(h,v)` with `U_BB=-U_SB`.
Reachable mixed BB value is `(1-c(v))*(-b)+c(v)*EV_BB_call(v)`.

If `Z(v)=0`, report an explicit `UnreachableInformationSet` value status:
posterior, conditional call value and mixed conditional value are undefined.
The fold terminal payoff is still mathematically `-b`, but do not present a
reachable action comparison/recommendation. Neither uniform posterior nor zero
call EV is an acceptable fallback. This contributes exactly zero reached value
to the whole-game expression, without computing an undefined posterior. Invalid
policy and numerical failure are errors, distinct from valid zero reach. No
CFR-specific regret/average convention at unreachable sets is decided in PE4.

### 10.3 Whole-game independent direct form

`V_SB=sum_compatible_(h,v) P(h,v)*[(1-q(h))*(-s)
       +q(h)*((1-c(v))*b+c(v)*U_SB(h,v))]`.

Per pair, branch masses are `1-q`, `q*(1-c)` and `q*c`; their sum is
`1-q+q-q*c+q*c=1`. The called branch splits into W/N, L/N and T/N, also summing
to one. Every terminal is zero-sum, hence `V_BB=-V_SB` exactly. Weight once by
private-deal chance; expected fixed-pair U already includes community-card chance.

This direct algebra is a future verification path independent of CFR traversal,
regret updates and strategy averaging. It must accept fixed policies and bounded
independent payoff fixtures. Correct values alone do not verify future regret
timing or equilibrium quality. No full sum, solver or best response is executed.

## 11. Independently hand-derived analytic fixtures

Primary game units: `S=10 BB`, `s=0.5 BB`, `b=1 BB`; multiply BB values by 100
to get chips. These are conditional assumptions/analytic tests, not generated GTO.

| Fixture | Direct derivation | SB value | BB value / conclusion |
|---|---|---|---|
| A. SB always folds | Keeps original 1000 minus 50, so loses 50 | `-0.5 BB` | `+0.5 BB`; independent of c/equities. |
| B. SB always shoves, BB always folds | Wins only BB's committed 100 net | `+1 BB` | `-1 BB`. |
| C. Called equity 1/2 | Expected gross award is `20*(1/2)=10`, subtract own 10 | `0 BB` | `0 BB`; not a shove EV unless fold/call frequencies specified. |
| D. Called equity 35%, call frequency 40% | Called award `20*0.35=7`, net `-3`; shove `0.6*1+0.4*(-3)=-0.6` | Fold `-0.5`; shove `-0.6 BB` | Fold higher by `0.1 BB=10 chips`; shove minus fold `-0.1`. |
| E. Called equity 47%, call frequency 100% | Called award `20*0.47=9.4`, net `-0.6` | Fold `-0.5`; shove `-0.6 BB` | Fold higher by exactly `1/10 BB=10 chips`; absolute pre-hand loss differs from incremental comparison. |

F. Let `e_B` be BB's posterior-conditioned equity when facing a shove.
BB call absolute utility is `S*(2e_B-1)`; folding gives `-b`.
Incremental call over fold is `S*(2e_B-1)+b`.
Thus break-even `e_B=(S-b)/(2S)=(1-b/S)/2` (call weakly preferred above it).
Alternatively, from remaining `S-b` after the post, a call pays `S-b` for an
expected gross award `2S*e_B`: the same incremental value is
`2S*e_B-(S-b)`. Do not confuse it with absolute pre-hand call utility.
For 1000/50/100: threshold `900/2000=9/20=45%`; call utility is `-100` chips,
fold utility `-100`, incremental advantage zero. This is a conditional comparison,
not an unconditioned always-call strategy recommendation.

G. Boundary fixtures:

- No opponent calls: `C=0`, shove value `+b`, called equity undefined.
- All opponents call: `C=1`, shove value is mean called utility; no fold reward.
- Called E=0: utility `-S`; general shove value `(1-C)*b-C*S`.
- Called E=1: utility `+S`; general shove value `(1-C)*b+C*S`.
- Tie-only W=L=0,T=N: E=1/2, called utility 0, realized final stacks `(S,S)`;
  shove value `(1-C)*b` if mixed with folds. E=1/2 alone need not mean every board ties.
- No compatible SB shove mass for v: `Z=0`, posterior/call comparison unreachable;
  whole-game contribution of shove branches at v is zero, not fabricated call EV.

Additional posterior fixture: within the uniform 1225-hand compatible prior,
let only three hands have q values `1,1/2,0`, all others zero. Then
`Z=3/(2*1225)` and posterior on them is `2/3,1/3,0` (not uniform). With bounded
synthetic BB called payoffs `+S,-S,0`, BB call EV is `S/3`; fold EV is `-b`.
This is synthetic payoff arithmetic, not a claimed real three-hand equity run.

A whole-profile synthetic fixture uses constant `q=1/3`, `c=1/4` and supplied
called SB payoff `-2 BB` (not an asserted real-poker payoff matrix). Direct terminal
branch masses are `2/3,1/4,1/12`; multiplying by `-0.5,+1,-2 BB` gives
`-1/3+1/4-1/6=-1/4 BB` for SB, `+1/4 BB` for BB. Since the supplied terms are
constant, summing the normalized private-deal law changes nothing; no pairwise
matrix calculation is needed. This supplies a mixed-policy whole-game check
independent of an implementation's traversal or regrets.

## 12. Proposed numerical representation and safeguards

All recommendations in this section require owner approval before implementation.

1. **Exact chips:** propose `u64` for nonnegative live stacks/contributions/pot
   and `i64` for signed deterministic utilities, with `S<=2^52` chips, in addition
   to `S>b>s>0`. Then `2S<=2^53`, every possible final stack/pot and starting
   integer converts exactly to f64; signed utilities lie in `[-S,S]` and fit i64.
   This is a numerical support bound, not a claimed poker constraint. A wider
   integer-only domain is possible later but needs a separate f64 error contract.
   Checked adds/subtractions/multiplications remain mandatory even under the bound:
   `2S`, `s+b`, `S+b`, `2s`, `2b`, `S-s`, `S-b`, `b-s`, all transfers,
   settlement awards, conservation and final-minus-starting signed conversion.
   Reject overflow/underflow before mutation; do not wrap, saturate or clamp.
2. **Reference rationals:** use literal fractions/independent hand arithmetic.
   For fixed-pair `S*(W-L)/N`, propose checked i128 intermediate numerator and
   signed conversion before subtraction. Here magnitude is below `2^73`, safely
   below signed i128, even at the proposed maximum S. No arbitrary-precision
   dependency is needed. Do not claim arbitrary whole-policy sums have a bounded
   exact common denominator or implement a rational library for them.
3. **Expected values:** propose finite f64 probabilities/expected chips, canonical
   exact-combo iteration and compensated weighted reductions. Deterministic chip
   accounting/conservation uses exact integer equality, never float tolerances.
   Convert chip EV to BB EV by dividing by b; label units. Compute paired BB
   utility as the negative of SB at this boundary. Do not mutate PE3 calculations.
4. **Probability validation:** reject NaN/infinity and any scalar outside `[0,1]`
   strictly. Mathematical action probabilities sum to one. Propose absolute
   `tau_p=1e-12` for normalization/complement-consistency tests only, not for
   declaring reach zero or accepting out-of-range scalars. If a dual-action input
   passes consistency, use its validated primary q/c and derive the complement;
   do not repeatedly renormalize policy data. A full supplied policy must cover
   all own exact-hand info sets without missing/duplicate entries.
   For scale, 1225 nonnegative conditional weights summed naively have a standard
   first-order rounding bound `gamma_1224=1224*u/(1-1224*u)<1.36e-13`, where
   `u=2^-53`, assuming representable inputs and no underflow. `1e-12` conservatively
   exceeds that local sum budget; compensated sums improve the ordinary case.
   This motivates a proposed local normalization test, not a guarantee for
   arbitrary posterior products, large traversals or ill-conditioned utility differences.
5. **Reach and tiny probabilities:** structural no-calls/unreachable means every
   compatible relevant scalar is exactly zero. Never treat positive mass smaller
   than a tolerance as zero. Avoid first forming q/1225 when deriving the BB
   posterior: cancel the uniform factor, maximum-scale positive q and compensate
   its sum. Equivalent stable treatment is needed for C/called-equity weights.
   If any required positive reach, normalized probability or weighted product
   is lost to underflow, or a finite result cannot be represented, return an
   explicit `NumericalDynamicRangeUnsupported`; do not report unreachable or
   silently erase it. Exact/representable cancellation to zero utility is valid,
   and differs from losing positive probability mass. Undefined conditionals are
   explicit statuses, never numeric sentinels. No CFR reach cutoff is chosen.
6. **Bounds and error tests:** exact terminal and conditional/whole expected
   utilities lie in `[-S,S]` chips, action differences in `[-2S,2S]`; BB units
   divide these limits by b. Do not clamp a violating computation into range.
   For future bounded reference comparisons propose an absolute chip tolerance
   `tau_U(S)=(4*tau_p+64*f64::EPSILON)*S`, about `4.0143e-9` chips at S=1000;
   use `tau_U/b` in BB units and `2*tau_U` for differences or independently
   computed zero-sum pairs. This scales probability error into chips, allows the
   few local conversions/products and compensated sum rounding, and remains
   dimensionally distinct from PE3's equity tolerances. It is a proposed test
   budget, not a proof of accuracy for every large policy computation. Reject
   nonfinite results and failures of this budget; do not widen it to obtain a pass.
   At very large S the absolute tolerance may exceed a chip; future tests must
   disclose scale. Accuracy for action ranking closer than its error budget is
   unresolved, not a justified strict action preference.

Before an implementation accepts any broader numerical workload, it must justify
error accumulation for its actual operation count, conditioning and reductions
with independent fixtures. PE4.6 bounded tests do not certify solver-scale
rounding or near-zero-reach accuracy. PE3's accepted `4*EPSILON` fixed-pair and
`1e-12` range-equity policies are unchanged; no unscaled reuse for chip utility.

## 13. Subsequent responsibilities and acceptance boundaries

The [approved roadmap](../plans/implementation-roadmap.md#8-pe4--heads-up-game-and-utilities)
already defines PE4.2-PE4.6; no duplicate standalone plan is needed. Subject to
contract approval and separate task authorization, use the smallest cohesive
game/configuration/state and utility responsibilities, reusing existing types:

| Task | Minimum responsibility | Independent acceptance tests |
|---|---|---|
| PE4.2 | Validated config, public state, phases, derived actor/legal actions, invariant checks. | Valid/invalid configs including odd amounts, all legal history prefixes, rejected illegal/repeated/terminal actions and unchanged state on rejection. |
| PE4.3 | Posting, transfers, unmatched returns, settlement ledger and signed net chips. | Both section 6 tables from independent chip transfers; every legal intermediate and five terminals; conservation and checked arithmetic boundary failures. |
| PE4.4 | Narrow expected utility conversion from accepted PE3 results; original typed errors/controls retained. | Rational section 7 fixtures, tie-only/zero/full equity synthetic counts at a private seam without weakening EquityResult, Player orientation, failure/no partial publication. No newly authorized full calculation. |
| PE4.5 | Compatible private-deal law, own-card observations/info keys, conditional distributions and unreachable statuses. | Combinatorial identities, small independent deal fixtures, hidden-state variation, blocker-dependent C/Z, posterior 2/3:1/3, tiny positive vs structural zero. Cheap card/compatibility counts need task-specific scope; no payoff matrix. |
| PE4.6 | Independent fixed-policy direct-form evaluator/test oracle, separate from any future solver traversal. | Section 11 rational values, q/c endpoints and mixtures, normalization, unit scaling, error propagation and agreement between independently derived bounded formulas. |

Each subsequent task follows TDD, ordinary regressions, independent review and
its owner gate. Do not select a production strategy format, instantiate a general
game-engine hierarchy or implement CFR/regret matching, best response or solving.

## 14. Limitations, approval decisions and validation record

Fixed-pair PE3 equity exhaustively evaluates 1712304 boards and representative
requests take several seconds. Its public range ceiling remains one compatible
positive opponent. D and the full-game sums above define mathematics, not practical
or authorized full-matrix/CFR execution. Future repeated work may justify validated
precomputation/optimization only under separate measured product/solver requirements.
Use hand-derived, analytic or bounded synthetic payoff providers for PE4 tests;
do not weaken production EquityResult or compute a full payoff matrix for fixtures.

Unsupported: unequal stacks, extra players, antes/rake/bounties/ICM/payouts,
side pots, postflop/general betting, implicit category expansion, suit reduction,
caching/tables, sampling, parallelism, solver/GTO claims and application integration.
This two-seat game does not stand for an eight-handed MTT decision without later
validated applicability. Showdown equity, conditional action EV and whole-game
strategy value are distinct quantities.

Explicit owner decisions required after independent review:

- Accept this proposed game, inclusive-pot/refund convention, chance-pending vs
  settled distinction and immutable historical contribution record.
- Accept the observation/information-key boundaries and explicit undefined/no-calls/
  unreachable/error distinctions, with no PE5 regret convention implied.
- Accept or revise the proposed chip widths/domain cap, i128 intermediate, f64
  reductions, probability/complement rules, dynamic-range rejection and scale-aware
  utility test budgets. They are not accepted by placement in this ADR.
- Separately authorize PE4.2 after approval. PE4.3-PE4.6 and PE5 still require
  their own task/phase approvals; no new equity workload is authorized here.

Verification: main's two ancestry checks returned exit 0; GitHub PR metadata
confirms the actual PR #6 merge SHA above. Bounded ad hoc rational arithmetic
checked Candidate B, the chance counts, examples D/E/F and both chip configurations.
This was arithmetic on retained constants, not poker enumeration or new executable
verification infrastructure. Final documentation links, scope, whitespace and
independent mathematical review outcomes are recorded before handoff below.
No production source, accepted ADR, tests/oracles, CLI, dependency, approved product
document or CI configuration is changed. Ordinary Cargo checks are not needed for
this documentation-only contract; no test/build/calculation/solver workload ran.

Independent review: fresh-context `pe4_1_math_review` read the actual new ADR,
tracked diff, task and governing contracts, then independently derived transfers,
counts, normalized posteriors, all analytic examples and numerical bounds.
All 25 requested criteria passed at contract scope: **0 Critical, 0 Important,
0 Minor findings**. The reviewer made no edits and ran no builds, tests, equity
or matrix workloads. External ChatGPT review and owner acceptance remain pending;
status remains **PROPOSED**, and PE4.2 is not authorized.

Final verification: `git diff --check` passed; all 36 local Markdown file/anchor
references checked in the four changed documents resolve. New-file whitespace
was checked separately because it is untracked. Protected-file diff is empty:
production source/CLI, tests/oracles, dependencies/toolchain, accepted ADR-0001
through ADR-0004, approved PRD/architecture/roadmap, mathematical specification
and CI remain unchanged. Git status contains only modified `README.md`,
`AGENTS.md`, `docs/decisions/README.md` and this untracked proposed ADR; nothing
is staged. No commit/push/merge/deploy or production game implementation occurred.

## References

- [Approved PRD](../PRD/poker-engine-prd.md)
- [Approved Technical Architecture](../architecture/technical-architecture.md)
- [Approved roadmap, PE4](../plans/implementation-roadmap.md#8-pe4--heads-up-game-and-utilities)
- [Mathematical specification, initial payoffs](../specifications/mathematical-specification.md#5-initial-hu-terminal-chip-payoffs)
- [Mathematical specification, direct-form contract](../specifications/mathematical-specification.md#12-v02-formal-chance-and-independent-normal-form-verification-contract)
- [ADR-0002, canonical cards and combos](ADR-0002-card-representation.md)
- [ADR-0003, evaluator](ADR-0003-hand-evaluator.md)
- [ADR-0004, accepted exact equity](ADR-0004-equity-semantics.md)
- [Historical independent Candidate B counts](../reviews/pe3-task5c2-full-oracle-result.md)
- [PE3/CLI acceptance and smoke evidence](../reviews/pe3-final-acceptance.md)
