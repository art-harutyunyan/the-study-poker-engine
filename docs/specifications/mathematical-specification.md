# The Study Poker Engine — Mathematical Specification

**Version:** 0.2 — review revisions  
**Status:** DRAFT — equations/contracts for review; not an implementation authorization  
**Initial game:** heads-up NLHE tournament chip-EV, SB fold/shove, BB fold/call, no rake or ante.

> Status clarification (PE-AUD-01, 2026-12-12): draft/pending/authorization labels
> below describe this document's historical preparation. Later accepted ADRs
> govern their explicitly approved conventions. See [ADR index](../decisions/README.md)
> and [PROJECT_STATUS](../../PROJECT_STATUS.md) for acceptance/current status.
> The mathematical body is unchanged; this note grants no execution authority.

## 1. Formal game contract

The initial modeled game is a finite imperfect-information two-player zero-sum extensive-form game. SB and BB start with known equal integer stacks `S`, post blinds `b_s` and `b_b` (integers in the chosen chip unit), and receive two distinct private cards each from a uniformly shuffled 52-card deck. SB chooses `FOLD` or `SHOVE`; conditional on `SHOVE`, BB chooses `FOLD` or `CALL`. The game ends upon fold or a five-community-card all-in showdown. No other betting actions exist in this model.

**Preconditions:** `S > b_b > b_s > 0`; blinds represent available chip contributions and each seat can fund its mandatory post. For first implementation, use equal stacks only; do not silently generalize to unequal stacks or antes. The exact stack/blind values are supplied by the validated config.

The active player sees their own two cards, the public position/blinds/stack/action information, and no opponent private cards. The card deal is a chance node with compatible unordered exact two-card combos.

## 2. Cards and canonical combos

- Stable set of 52 cards = 13 ranks × 4 suits.
- An unordered hole-card combo is `{c1,c2}`, `c1 != c2`, with canonical sorted encoding.
- `C(52,2) = 1326` distinct exact combos.
- Starting-hand class inventory: 13 pairs, 78 suited non-pairs, 78 offsuit non-pairs = 169.
- Class multiplicities: pairs 6, suited 4, offsuit 12, satisfying `13×6 + 78×4 + 78×12 = 1326`.
- Two combos can co-occur if and only if their card masks are disjoint.
- At fixed disjoint HU combos, exactly `C(48,5) = 1,712,304` distinct unordered boards exist.

**PE0-D proposed convention (approval pending):** card ID `4*rank_index+suit_index`, with ranks `2..A` indexed `0..12` and suits `c,d,h,s` indexed `0..3`; bit `id` in a `u64` is its mask. Serialize cards as rank character `23456789TJQKA` followed by lowercase suit. Enumerate exact combos by ascending `(low_id,high_id)`. Enumerate classes as pairs `AA..22`, then for each descending high rank `A..3` and descending lower rank below it, suited then offsuit (`AKs,AKo,AQs,AQo,...,32s,32o`). This order is a versioned export convention, not an incidental enum order; reject unknown labels and duplicate cards.

## 3. Showdown evaluator

For five to seven known cards, compute the highest ranking valid five-card poker hand, with complete tiebreaker ordering, including A-2-3-4-5 wheel straights. Compare results by a canonical strength key; exact equal keys are ties.

Evaluator invariant: the seven-card result is the maximum over all `C(7,5)=21` five-card subsets. A direct fast evaluator can replace enumeration only after proving equivalence on independent fixtures.

Category totals for exhaustive **5-card hands** (2,598,960 total):

| Category | Count |
|---|---:|
| Straight flush (including royal) | 40 |
| Four of a kind | 624 |
| Full house | 3,744 |
| Flush excluding straight flush | 5,108 |
| Straight excluding straight flush | 10,200 |
| Three of a kind | 54,912 |
| Two pair | 123,552 |
| One pair | 1,098,240 |
| High card | 1,302,540 |

All category counts must sum to 2,598,960.

## 4. Heads-up all-in equity

For disjoint exact combos `h_s` and `h_b`, let `B(h_s,h_b)` be the legal five-card boards selected from the remaining 48 cards. Define:

- `W_s`: number of boards SB wins.
- `T`: number of boards where SB and BB tie.
- `L_s`: number of boards BB wins.
- `N = W_s + T + L_s = C(48,5)`.

`P(SB win)=W_s/N`, `P(tie)=T/N`, and **SB showdown equity** `e_s=(W_s + T/2)/N`; `e_b=1-e_s` in the two-player no-side-pot equal-stack model.

For weighted ranges and Hero combo `h`, conditional opponent weights must be normalized **after** removing all opponent combos sharing a card with `h`:

`P(v | h, legal) = w(v)·1[disjoint(h,v)] / Σ_u w(u)·1[disjoint(h,u)]`.

An empty denominator is a typed unsupported/invalid-range result, never equity 0. A 169-class average without correct combo compatibility is not an exact conditional equity calculation.

**Performance:** exact evaluation for one fixed combo pair entails 1,712,304 runouts. A full pairwise cache is costly; PE3 must benchmark before selecting full precomputation, selective caching or documented seeded sampling. Do not claim an exact equity engine is automatically cheap for all range-versus-range queries.

## 5. Initial HU terminal chip payoffs

Let starting stacks be `S` each. Utility is `u_i = finalStack_i − S`. Betting costs are already included in the final stacks; there is no additional penalty for having posted a blind. With no rake or external payouts, `u_SB + u_BB = 0` at every deterministic terminal and in expectation.

Assuming `b_s < b_b` and equal stacks:

**SB folds:** BB receives the posted blinds. Final stacks are `S−b_s` and `S+b_s`; utilities `(−b_s,+b_s)`.

**SB shoves, BB folds:** BB forfeits posted `b_b`; SB receives it. Final stacks are `S+b_b` and `S−b_b`; utilities `(+b_b,−b_b)`.

**SB shoves, BB calls:** both contribute full `S`; pot is `2S`. For specific hole cards, expected utilities are:

`u_SB = (2e_s − 1) × S`;
`u_BB = −u_SB`.

For a deterministic board, winner gets `+S`, loser `−S`; tie produces `(0,0)` in this symmetric initial model. All terminal paths must conserve chips. In later unequal-stack/side-pot models, return uncalled chips first and compute eligible pot layers before utility; do not reuse these equal-stack formulas unchanged.

**Example regression fixture (not strategy guidance):** `S=1000`, `b_s=50`, `b_b=100`; SB fold `(-50,+50)` and SB shove/BB fold `(+100,-100)`.

**PE0-D initial rules and accounting (proposed for approval):** `S`, `b_s`, and `b_b` are positive integer multiples of one chip, measured before the hand. Blinds are mandatory committed contributions: after posting, stacks are `(S-b_s,S-b_b)` and the pot is `b_s+b_b`. A shove adds `S-b_s`, making SB's total contribution `S`; a call adds `S-b_b`, making BB's total `S`. If SB folds, BB is awarded the initial pot. If BB folds to a shove, first return the uncalled `S-b_b` from SB's contribution, then award the contestable `2*b_b` pot to SB. Thus the final stacks above include the return. On a call, award `2S` to the winner; on a tie award `S` to each. The called pot is always even, so this game has no odd chip. Future odd pots require a separately approved seat-priority rule. Fold and call utilities are net chips relative to both original `S` stacks. For the example, posting yields `(950,900)` and pot `150`; a shove adds `950`; a BB fold returns `900` and awards `200`, yielding `(1100,900)`. A call adds `900`, yielding pot `2000` and deterministic utilities `(+1000,-1000)`, `(-1000,+1000)`, or `(0,0)`.

## 6. Strategy and information sets

An information set key minimally includes: acting seat (`SB` or `BB`), own exact two-card combo, public action history, and **validated game-config identity**. It must **not** include opponent's exact combo or future board.

At SB information sets legal actions are `{FOLD,SHOVE}`; at BB information sets reached after SB shove legal actions are `{FOLD,CALL}`. Strategy `σ_i(a|I)` must be finite and nonnegative, and sum to 1 (within approved numerical tolerance).

Use explicit opportunity-conditioning when exporting BB call frequencies: they are conditional on facing an SB shove, **not** unconditional probabilities that BB calls in all dealt hands.

## 7. Vanilla CFR — reference equations

Let `π_i^σ(h)` be player `i`'s reach probability along history `h`; `π_{−i}^σ(h)` is the opponent (and chance as appropriate) reach probability. At player `i`'s information set `I`, counterfactual action values are:

`v_i(σ, I, a) = Σ_{h∈I} π_{−i}^σ(h) · Σ_{z ⊒ ha} π^σ(ha,z) · u_i(z)`

where reach components are counted exactly once according to the chosen normalized traversal convention; the technical design must expand the conditional/chance weighting and test it against an independent enumerated toy game.

`v_i(σ,I) = Σ_a σ_i(a|I) v_i(σ,I,a)`.

Cumulative regret update:

`R_i^{t+1}(I,a) = R_i^t(I,a) + (v_i(σ^t,I,a) − v_i(σ^t,I))`.

Regret matching for the next policy:

`σ_i^{t+1}(a|I) = max(R_i^{t+1}(I,a),0) / Σ_b max(R_i^{t+1}(I,b),0)`

if denominator is positive, otherwise uniform on legal actions.

**Average strategy:** accumulate **player's own reach-weighted** strategy contributions under the specified chance normalization; normalize accumulated weights at each information set. A plain unweighted mean over iterations at every information set is generally not equivalent to the required average policy.

**Implementation requirements:** specify alternating vs simultaneous updates, chance normalization, per-information-set traversal convention, regret timing, strategy-sum weighting and numeric precision **before coding**. Different conventions can be equivalent only under proven mappings; otherwise output is not comparable.

## 8. Independent best response and exploitability

Against a fixed **average strategy** `\barσ`, independently compute `BR_SB(\barσ_BB)` and `BR_BB(\barσ_SB)` in the same HU chance/game model. Counterfactual choices must depend only on the responding player's own information sets; a verifier that reads hidden opposing cards when selecting actions is invalid.

Let `v_i(σ)` denote expected **net chip utility** from initial states. Unilateral gain:

`g_i = v_i(BR_i(\barσ_{−i}), \barσ_{−i}) − v_i(\barσ)`.

Both gains should be nonnegative up to numeric tolerance. A common two-player zero-sum exploitability convention is `exploitability = (g_SB + g_BB)/2`; alternatively report the summed NashConv-like gain explicitly. **Document the chosen convention and units** (chips, bb or pot fraction); never mix metrics without conversion.

For HU zero-sum, average-policy exploitability should trend downward as quality improves, subject to implementation/estimation noise. Define the acceptance threshold independently before benchmarking; it is deliberately **TBD** rather than fabricated in this draft.

For multiway, do not carry this HU equilibrium guarantee or scalar exploitability claim over unchanged.

## 9. Reproducibility and tolerances

- Fixed source SHA, configuration hash, evaluator version and solver version.
- Explicit algorithm/update conventions, iteration budget, numerical precision and RNG seed if sampling.
- Same action ordering and deterministic reduction where possible.
- Tested equality or bounded numerical error across repeated runs.
- A result must state whether equity was exact enumeration, cached exact computation, or sampled estimation.
- Floating point tolerances must be specified for each invariant and justified by arithmetic scale, not enlarged until tests pass.

## 10. Mandatory independent test families

1. Card mask, combo count, class multiplicity, no-overlap assertions.
2. Exhaustive 5-card category counts and independently selected 7-card results.
3. Symmetric HU equity (`e(h1,h2) + e(h2,h1) = 1`), ties and blocker restrictions.
4. Pot conservation and SB fold / shove-fold / called shove fixtures.
5. Perfect-recall / hidden-card visibility and own-action history.
6. CFR toy-game known values and strategy-sum validation.
7. Independent BR/exploitability oracle; no hidden-card peeking.
8. Repeated run equivalence and intentionally invalid-configuration rejection.
9. External GTOpen HU shove/fold result comparison **only with identical game model**.
10. Research artifact schema validation and source/provenance round-trip.

## 11. Unresolved gates

This document is a **specification draft**, not a claim that all algorithms are fully instantiated. PE0-D has defined and proposed the card IDs and class ordering in §2 and specified and reviewed the initial HU game/accounting convention in §§1 and 5; product-owner approval remains pending. The remaining phase gates cover chance-tree implementation and normalization checks, evaluator source, equity precomputation resource budget, future odd-chip rules when needed, approval and verification of regret/update and averaging conventions, independent BR architecture, numerical thresholds and reference schema. No A3 production promotion follows automatically from passing these tests.


## 12. v0.2 formal chance and independent normal-form verification contract

The game deals SB's unordered hole-card combo uniformly from `C(52,2)=1326` choices and then BB's unordered combo uniformly from `C(50,2)=1225` compatible choices. Therefore for each **ordered, disjoint** `(h_s,h_b)`, `P(h_s,h_b)=1/(1326*1225)`. A different symmetric enumeration is allowed only if probability-weight equivalence is tested. Private cards are not observable to the opponent.

Let `p(h_s,h_b)` denote this probability; `x(h_s)=σ_SB(SHOVE|h_s)` and `y(h_b)=σ_BB(CALL|h_b, SB shoved)`. Let `c(h_s,h_b)=S*(2e_s(h_s,h_b)-1)` be SB net chip utility at called shove, after correct showdown conditioning. Then the expected SB utility of an entire strategy profile is:

`V_SB(x,y)= Σ_disjoint(h_s,h_b) p(h_s,h_b) * [(1-x(h_s))*(-b_s) + x(h_s)*((1-y(h_b))*b_b + y(h_b)*c(h_s,h_b))]`.

`V_BB=-V_SB`. This is a **separate analytic payoff oracle** for the initial binary game, not a CFR traversal implementation. It can evaluate fixed policies and derive independent legal-information best responses.

For SB holding `h_s`, the *conditional* shove value against the BB policy is a weighted mean over compatible `h_b`; fold has known utility `-b_s`. For BB holding `h_b` **when facing a shove**, the posterior distribution of SB's combo is proportional to `1[compatible(h_s,h_b)] * x(h_s)` under uniform private deals. BB's call EV must use that posterior; fold EV is BB's fold terminal utility and must be compared with the correct net-payoff convention. A best responder cannot choose according to a hidden `h_s` revealed only inside an equity computation.

**Important unresolved PE5 design gate:** freeze one exact CFR implementation convention for chance and counterfactual reach (`π_i`, `π_{-i}` including chance), own-reach average-strategy updates, simultaneous/alternating updates, strategy-read/write timing, and numeric precision. The high-level formula in §7 is not an executable definition until this is recorded and independently checked against the normal-form oracle and a toy extensive-form game.

**PE0-D proposed executable vanilla convention (PE5 approval pending):** Let `D=1326*1225`, `p=1/D` per ordered compatible private deal, `x_s=σ_SB(SHOVE|s)`, and `y_b=σ_BB(CALL|b,SHOVE)`. At iteration `t`, read both players' current policies from a snapshot and update both regret tables simultaneously after all action values are computed. For SB combo `s`, use unnormalized counterfactual values `q_S(FOLD,s)=Σ_{b compatible}p*(-b_s)` and `q_S(SHOVE,s)=Σ_b p*[(1-y_b)*b_b+y_b*c(s,b)]`. For BB combo `b`, use `q_B(FOLD,b)=Σ_{s compatible}p*x_s*(-b_b)` and `q_B(CALL,b)=Σ_s p*x_s*(-c(s,b))`. Update each action regret by `q_i(a)-Σ_a σ_i(a)q_i(a)`, including zero-reach BB sets (zero increment). The common `p` factor is included **once** and must not be divided out in only one player's update. Regret matching uses positive cumulative regrets and uniform policy when their sum is zero. Accumulate average-policy numerator and denominator with `p_i(I)σ_i(a|I)` and `p_i(I)` respectively: for SB `p_i=1` at own combo; for BB `p_i=1` at own combo because BB has taken no previous action. Chance's common own-combo probability may be included in both numerator and denominator, but never only one. BB's opponent shove reach belongs in counterfactual regrets, **not** its own-reach average weights. An unreachable BB information set has a defined average of its per-iteration current policies under this convention, while export must still label zero/low observed shove reach and must not claim confident observed-action advice. Use deterministic combo/action iteration, `f64` for probabilities, regrets and expected chips, finite-value checks, and no parallel reductions initially. Pin solver tolerances and stopping threshold before PE5/PE6 candidate runs. Verify the formulas against the direct `V_SB` oracle on fixed policies and a small independently solved toy game; equivalence of values alone does not establish regret timing correctness.

Every sum in these `q` expressions is over compatible exact combo pairs only; `c(s,b)` uses showdown equity with tie outcomes worth half the pot. If SB never shoves against a particular BB combo, that BB node has zero opponent reach and zero regret update, but its per-iteration policy still contributes to the CFR average because BB's own reach is one. Such a policy is an algorithmic value at an unreached node, not observed strategic evidence for an A3 recommendation.

For a legal-information BB best response, compare `Σ_s p*x_s*(-b_b)` with `Σ_s p*x_s*(-c(s,b))` at each `b`; when `Σ_s p*x_s=0`, either action has zero effect on profile value and must be marked unreachable. The posterior at a reached BB node is `x_s/Σ_{s' compatible b}x_{s'}` for compatible `s`, with no hidden-hand conditioning. For SB best response compare the two `q_S` values at each `s`. Compute `NashConv=g_SB+g_BB` in chips per hand and report HU exploitability as `NashConv/2` chips per hand; big-blind units divide by `b_b`. Both gains must be calculated against the **same average profile**.

**Accuracy-budget gate:** if `e_s` is sampled rather than enumerated exactly, report uncertainty and test how its error affects payoffs, regret trends, BR gains and reported exploitability. A numerical convergence gap below the payoff estimation error is not evidence of a reliable strategy. A pinned seed establishes repeatability, not accuracy.

**169-class projection:** record source-combo weights and the conditioned reach used at each node. SB predecision class frequencies and BB conditional-on-shove frequencies need not admit the same naïve averaging rule. Mark unreachable/low-reach nodes explicitly; do not generate confident recommendations from defaulted distributions.

**Future 8-max gate:** the two-occupied-seat model is neither an 8-handed BTN RFI solve nor proof of an 8-handed SB spot; its payouts, chance conditioning and earlier action histories are different. Promote no such mapping absent explicit validated scenario equivalence.
