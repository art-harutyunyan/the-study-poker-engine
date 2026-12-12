# ADR-0007 — Restricted HU solver-quality metrics and acceptance

> PE-AUD-01 status clarification: dated task-only authorization and pending labels below are historical. Accepted mathematical decisions remain unchanged. [PROJECT_STATUS](../../PROJECT_STATUS.md) records current implementation and acceptance; no execution is authorized by this note.

Status: **ACCEPTED within scope — explicit product-owner approval, 2026-12-10**

Date: 2026-12-10

Decision owner: Arthur Harutyunyan. See the current approval record below.

## Owner approval — 2026-12-10

The PE6.4-P1 request explicitly accepts PE6.3 at
`504590aa653fde7f7ad2d6454eda510851724d25` after external review (0/0/0),
CI #72 (`48521847068`) and ordinary evidence280/0/3. The owner approves this ADR's
metric conventions, primary/stretch quality thresholds, numerical uncertainty
ceilings and allocations, representative configurations, planning iteration
checkpoints, and reproducibility/acceptance requirements. Specifically, primary
exploitability0.01 BB/initial hand, stretch0.001, total uncertainty0.001/0.0001,
stacks500/1000/1500 and blinds50/100, checkpoints100/1000/10000.

The mathematical body below is retained unchanged from its proposal. Historical
"proposed" labels describe its preparation state; the listed criteria are now
accepted. Computational budgets, genuine payoff architecture, actual candidate
experiments, capacity changes and execution are **not approved** by this status.
Only PE6.4-P1 feasibility and its explicitly bounded structural census are
currently authorized. P2 and later remain gated. See
[the feasibility record](../reviews/pe6-4-p1-payoff-feasibility.md).

## Context and supported scope

Accepted PE6.1/PE6.2 provide independent terminal policy values and legal-information
unilateral responses. Their bounded synthetic success does not establish complete
genuine payoff feasibility, general dense traversal execution or production strategy
quality. This ADR proposes predeclared acceptance criteria before candidate results.
It does not change ADR-0005/0006 mathematical conventions.

Scope is exactly two occupied seats, SB/Button and BB, equal integer pre-hand stacks,
S>b>s>0, S<=2^52, SB Fold/Shove, BB Fold/Call, uniform compatible exact private
deals, expected net chip utility, zero sum. No ante, rake, ICM, bounty, postflop,
additional seats or bet sizes. Restricted chip-EV quality is not unrestricted NLHE,
MTT applicability, coaching reliability or profitable-play certification.

## Metric conventions and evidence

For one complete average profile after T completed iterations:

`W_i=v_i(profile)`, `B_i=v_i(BR_i,fixed_opponent)`, `g_i=B_i-W_i`

`NashConv=g_SB+g_BB=B_SB+B_BB` (the second equality uses zero sum).

`Exploitability=NashConv/2`.

All are chips per initial hand; BB/hand divides by b. BB/100 multiplies BB/hand
by100 and must be labeled separately. The equivalent NashConv expressions are
an arithmetic consistency check, not two independent equilibrium proofs.

Required evidence: full2652-key average policy, exact config/chance/utility model,
original profile and average timing, independent baseline, complete legal SB/BB
responses, independent unilateral terminal checks and actual common payoff-model
identity. Comparing two provenance labels is insufficient. Current/last-used
profiles are explicitly labeled diagnostics and cannot replace the average.
Undefined average profiles fail; never substitute a uniform/current profile.

Preserve both action components and signed observed gain/metric values. Mathematically
nonnegative quantities can have small negative numerical estimates; retain their
uncertainty and fail typed material inconsistencies under justified bounds. Do not
turn a small or zero estimate into an exact-equilibrium claim.

## Uncertainty requirements and maximization

Let both action estimates at an information set have absolute error <=epsilon.
If the computed maximizer selects action a_hat and the true optimum is a_star:

`u(a_star)-u(a_hat) <= |u(a_star)-uhat(a_star)|
 + [uhat(a_star)-uhat(a_hat)] + |uhat(a_hat)-u(a_hat)| <=2*epsilon`.

The maximum operator itself is epsilon-Lipschitz in the infinity norm, but an
independently evaluated selected policy may be up to2epsilon below the true best
response. Agreement of two policy-value evaluations alone does not establish
optimality. No rare-reach cutoff is permitted.

For SB selection loss, weight local2epsilon_h by1/1326. For BB weight local
2epsilon_v by Z(v)/1326, and additionally bound reach/posterior and SB-fold mass
errors. With |utility|<=S, reach error contributes at most
`S*sum_v |delta_Z(v)|/1326`; SB-fold mass error contributes `s*|delta_F_SB|`.
Include product/reduction error and avoid double-counting the same uncertainty
component when deriving a tighter certified bound. Exact structural-zero reach
has no reached contribution; uncertain positive mass is not a structural zero.

Let beta_i bound independent evaluation of the selected response profile, L_i its
selection-loss bound and r_i remaining justified arithmetic/reach error. A
conservative true-response bound is `E_Bi<=beta_i+L_i+r_i`. With independent
baseline bounds E_Wi and subtraction rounding e_sub_i:

`E_gi<=E_Bi+E_Wi+e_sub_i`

`E_NashConv<=E_gSB+E_gBB+e_add`

`E_Exploitability<=E_NashConv/2+e_half`.

For exact integer b represented in f64 (here b<S<=2^52), BB conversion adds
`E_BB<=E_Exploitability/b+e_convert`. Derive actual error bounds for the chosen
normal-range operations, including products and normalization. Gamma(n)=nu/(1-nu),
u=EPSILON/2, applies under stated rounding/no-overflow/no-underflow assumptions;
it is not a subnormal proof. Retain explicit unsupported/PrecisionLoss results.

Payoff uncertainty must be included: `U=S*(2*equity-1)` gives a conservative
`delta_U<=2*S*delta_equity+representation_arithmetic`. Exact enumeration still
requires justified rational-to-f64 representation error. tau_p=1e-12 remains a
normalization tolerance, not a bound on exploitability or arbitrary payoff error.

Caller-supplied engineering tolerances, stable observed values, matching model
labels and terminal agreement alone are not certified input-error bounds. Existing
PE6.3 public metrics must remain numerically uncertified where those bounds are
not established. No currently achieved genuine dense error budget is claimed.

## Proposed thresholds and numerical allocations

**All numbers in this section are PROPOSED, not owner-approved.**

- Primary exploitability upper bound:0.01BB per initial hand.
- Stretch research target:0.001BB per initial hand; does not automatically block
  initial engineering MVP acceptance.
- Maximum combined justified uncertainty:0.001BB/hand primary,0.0001 stretch,
  respectively10% of the threshold. These are upper allocations, not achieved bounds.

At b=100 the primary threshold is1chip/hand exploitability and2chips/hand NashConv;
the stretch target is0.1 and0.2chips/hand. In BB/100 the thresholds are1 and0.1.
These are transparent initial engineering loss budgets, not universal industry
standards. They must be judged against verified precision and feasible work,
without tuning them after new candidate outcomes. Global quality does not resolve
every hand's ranking or rarely reached decision and does not promise profits.

Proposed allocation as contributions to the **final exploitability BB/hand error**
after reach weighting, factor-of-two and unit conversion (not raw local errors):

| Error source | Primary allocation | Stretch allocation |
|---|---:|---:|
| Genuine payoff representation/uncertainty | 0.00030 | 0.000030 |
| Independent baseline policy-value reductions | 0.00005 | 0.000005 |
| Best-response conditional values | 0.00015 | 0.000015 |
| Posterior/reach normalization | 0.00010 | 0.000010 |
| Action-selection loss | 0.00020 | 0.000020 |
| Whole-response aggregation | 0.00010 | 0.000010 |
| Gain/combined scalar arithmetic | 0.00005 | 0.000005 |
| Unit conversion | 0.00005 | 0.000005 |
| **Total ceiling** | **0.00100** | **0.000100** |

Most allowance goes to payoff/conditional/selection uncertainty, where genuine
input precision and action maximization must be justified. Baseline/aggregation
and scalar allowances remain nonzero. A future experiment must supply actual
derivations mapping its input/local errors to these global contributions; simply
assigning these numbers to callbacks does not meet this contract. Revised allocations
require independent review and owner approval before the corresponding experiment.

## Proposed representative configurations and decisions

| Mandatory genuine candidate | Stack S | SB s | BB b |
|---|---:|---:|---:|
| 5BB | 500 | 50 | 100 |
| 10BB | 1000 | 50 | 100 |
| 15BB | 1500 | 50 | 100 |

These probe restricted push/fold depths; they do not establish push/fold as optimal
among unrestricted betting choices. Minimum stack3/1/2, odd101/3/7 and maximum
supported stack remain numerical fixtures, not mandatory genuine quality experiments.
Fixed-pair equity is stack-independent in this game and U scales with S. Future
validated reuse may be possible; no cache/data-reuse implementation is selected.

For an exploitability estimate E and **justified** absolute uncertainty delta:

`upper=E+delta`, `lower=max(0,E-delta)`.

Retain signed E separately. If E+delta<0, report inconsistent evidence rather than
an invalid interval or a pass. For an approved theta: Pass iff upper<=theta; Fail
iff lower>theta; otherwise Inconclusive. Unknown/unjustified bounds permit no
verified pass. Nonrepresentable conversions/arithmetic yield Unsupported or typed
invalid/inconsistent evidence as applicable. A point estimate below theta with a
crossing uncertainty interval is inconclusive. Test/review equality boundaries
and negative-within-bound cases independently of candidate outcomes.

Every mandatory configuration must pass; do not average good and poor configs.
Any missing, unsupported or inconclusive configuration keeps final acceptance
pending. Synthetic-only success is not genuine Hold'em acceptance.

## Proposed experiment schedule and computational gates

Planning checkpoints:100,1000,10000 cumulative iterations. Retain average policy,
baseline, both responses/gains, NashConv/exploitability/uncertainty, usage, elapsed
runtime, accurately scoped memory evidence and identities at each checkpoint.
An earlier approved passing checkpoint may stop the experiment; do not require
monotonic decrease or extend the budget automatically for a pass.

These checkpoints are **not execution authorization**. Current HU solver capacity
is100iterations, and supplied-work budget ceilings are also narrower than a
100-iteration dense run. Larger counts or capacities require separate reviewed
implementation/authorization, not an execution workaround in PE6.3.

For an unfactored supplied-payoff plan, D=1624350 ordered compatible deals. A
conservative checkpoint verification allowance is5D: one baseline, two best
responses and two independent terminal checks. Training through T checkpoints
requires at most T*D compatible visits/callbacks under that hypothetical complete
source. Thus one checkpoint envelope is(T+5)*D; three checkpoints through10000
would be(10000+15)*D, not three independent restarts. These are mathematical
planning ceilings, not measured runtime, storage or feasibility claims, and not
approved API capacity changes. Account for any implementation-specific extra
compatibility scans separately before authorization.

Before any genuine run, the owner must approve a specific finite request capacity,
iteration/verification schedule, wall-time stop rule, scoped memory/storage/output
limits, evidence method and permitted provider activity after bounded feasibility
evidence. No default runtime/memory guarantee is invented before that evidence.
Record consumption on failure; do not automatically retry or grow budgets. PE6.3
executes none of these workloads.

## Payoff feasibility and remaining prerequisites

The naive full genuine source entails D*1712304 approximately2.78trillion
pair-board evaluations; it is not authorized. PE6.4 needs a separate focused
decision establishing complete required coverage, exact ordered matchup identity,
integrity, utility scaling, generation method, reproducibility, justified uncertainty,
memory/storage and measured bounded costs. Choose no final payoff architecture here.

Future alternatives include validated exact precomputation, exact lookup-based
evaluation, proven suit-isomorphism, ordered-orientation/symmetry reuse, stack-scaled
payoff reuse and separately approved approximation. Each needs independent correctness,
measured bounded feasibility, uncertainty analysis and owner approval. None is
selected or implemented by this ADR.

Complete nonzero general supplied SB/BB responses have not been executed end to
end. Require a separately authorized bounded complete nonconstant synthetic-source
test of both general paths, matching terminal checks, consistent identity,
accounting and numerical agreement before genuine candidate acceptance. Future
genuine identity/data consistency must attest actual immutable ordered payoff
coverage and validated generation/precision, not arbitrary callback labels.

## Reproducibility, approval and later phases

Retain source SHA, algorithm, exact config/chance/utility identity, complete payoff
identity and validation/generation evidence, complete average policy and iteration,
both action components/order, numerical/reduction conventions, independent verifier
identity, approved and actual work, runtime/memory scope, signed metrics and
uncertainty. Any future approved sampling records seed/config; a seed is repeatability,
not accuracy. No randomness is introduced here.

PE6.4 requests specific experiments only after these feasibility/authorization
gates. PE6.5 performs independent matching-model comparisons; PE6.6 considers the
restricted engineering MVP. Low HU exploitability does not certify local EV
rankings, different rules, multiplayer/MTT utility, grading or production promotion.

Owner decisions still required: this ADR and its thresholds/allocations/configs;
the future payoff feasibility approach; complete general-response verification
workload; capacity/iteration changes and each candidate experiment; final scoped
acceptance and any later production applicability. PE6.4 remains unauthorized.

References: approved PRD FR-18/19; technical architecture sections10/11; approved
roadmap PE6.3–PE6.6; mathematical specification sections8/9/12; accepted ADR-0005
and ADR-0006; [implementation design](../reviews/pe6-3-quality-metrics.md).
