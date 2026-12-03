# PE0-D — Architecture and Design Validation

**Date:** 2026-12-03. **Status:** READY FOR REVIEW — proposed design, not owner approval or implementation authorization. **Scope:** documentation and read-only PokerCoachApp inspection; no Rust code or new GTOpen experiment.

## 1. Evidence and repository state

Repository root: `C:/Arthur/Repos/Poker/the-study-poker-engine`; branch `main`; HEAD `bc2ab8e8b16edca73a65a892a7ade5a7a1a87950`. Preflight `git status --short` showed no changes. Git required a per-command `safe.directory` value because the sandbox account differs from the owner; no global setting was changed. All six expected engine documents exist and were read in full: `docs/PRD/poker-engine-prd.md`, `docs/architecture/technical-architecture.md`, `docs/specifications/mathematical-specification.md`, `docs/plans/implementation-roadmap.md`, `docs/decisions/README.md`, and `docs/reviews/2026-12-03-architecture-audit.md`. `docs/README.md` is absent, although the prior audit describes it as present; that review was based partly on a zip/conversation copy, so its file-state claim is outdated. No missing linked document is being fabricated. The current PRD and other engine docs remain **drafts**.

Sibling `../PokerCoachApp` is accessible. Read `AGENTS.md`; `src/domain/heroDecisionTypes.ts`, `extractHeroDecisions.ts`, `handLedger.ts`, `strategyContract.ts`, `strategyEngine.ts`, `validateStrategyResult.ts`; and A3 applicability, preflop strategy, and reference-approval design specs. This is an interface inventory, not an approved cross-repo adapter. No PokerCoachApp files were changed.

## 2. Architecture recommendation

Start PE0-B with **one root Rust library crate** (`study-poker-engine`) and `std` only. Keep seven logical boundaries as modules, adding them only when their phase begins: `cards`/`combos` (PE1), `evaluator` (PE2), `equity` (PE3), `game`/`accounting` (PE4), `solver` (PE5), `verification` (PE4–6), and `export` (PE6/8). The `verification` module must own direct normal-form value/BR calculations independently of CFR recursion. A CLI binary can be added when reproducible experiments need one. This avoids premature crate APIs while allowing a later split if compile time, dependency separation or reuse demonstrates need. No service, database or runtime API is required.

The flow is **offline engine → research artifact → independently reviewed and approved strategy artifact → PokerCoachApp A3 → A4 → A5**. The engine never parses GG histories or runs in the app. PokerCoachApp owns observed HandLedger/A1 facts, A2 validation and A3 source approval; conceptual chip-rule overlap is checked through fixtures, not a shared runtime dependency.

## 3. Initial game and mathematical corrections

Proposed game ID `hu-nlhe-sb-pushfold-chip-ev-v1`: exactly two occupied seats, SB is button, equal pre-hand integer-chip stacks `S>b_b>b_s>0`, mandatory SB/BB posts, zero ante/rake, chip-EV, only `SB FOLD|SHOVE` followed on shove by `BB FOLD|CALL`. No postflop betting. Rules and accounting are now explicit in mathematical §5; stack/blind values are validated parameters. The worked `S=1000,b_s=50,b_b=100` fixture gives fold `(-50,+50)`, shove/fold `(+100,-100)`, called winner `(+1000,-1000)` and tied `(0,0)` chips. Shove is to **total pre-hand stack S**, including posted SB chips; the uncalled `S-b_b` is returned before awarding the contestable `2b_b` pot. The called pot is `2S`, so no odd chip occurs. This is a proposed convention, not an approved ADR.

The chance law is `p(s,b)=1/(1326*1225)` over ordered compatible exact combos; a fixed disjoint showdown has `C(48,5)=1,712,304` boards. At BB after a shove, `P(s|b,shove)=x_s/Σ_{s' compatible b}x_s'` for compatible `s`; zero denominator means unreachable, not equity zero. Mathematical §12 now expands counterfactual action values with chance included once, legal-information best responses, simultaneous snapshot regret updates, own-reach average weights and `f64` determinism. This corrects the ambiguous generic §7 notation for the specific tree. **PE5 must still independently approve and test this convention before implementation.** The exact-combo normal-form payoff formula in §12 is the independent reference for policy EV; reusing CFR traversal would not be independent.

The proposed card encoding and 169 order in mathematical §2 close PE1 ambiguity, pending owner review. Five-card category counts, exact-board count and the existing called-payoff equation were arithmetically checked against the stated game; no claim of implemented evaluator/equity verification is made. The category total is 2,598,960; 13 pair classes ×6 + 78 suited ×4 + 78 offsuit ×12 =1,326. Independent executable verification belongs to PE1–PE6.

## 4. Requirement → design → phase traceability

The acceptance criteria below are gates for the named phase, not claims of completed tests. Owners: engine implementer `E`, independent math reviewer `M`, PokerCoachApp A3 source owner `A`, product/poker reviewer `P`.

| Requirement | Mathematical assumption / design boundary | Owner | Validation / acceptance | Phase |
|---|---|---|---|---|
| FR-01 cards/masks | 52 IDs, one-bit `u64`, typed invalids | E/M | 52 unique, last/invalid ID, round trips, duplicate rejection | PE1 |
| FR-02 combos/classes | Exact unordered pairs, fixed 169 order, no class-level blocker approximation | E/M | 1326; 13/78/78; every 6/4/12 inverse mapping | PE1 |
| FR-03 evaluator | 5-card rank, best of 21 on seven, ties/wheel/kickers | E/M | 2,598,960 census plus independent 7-card vectors | PE2 |
| FR-04 equity | 1,712,304 boards per disjoint pair, tie half-share | E/M | independent exact cases, W+T+L=N, symmetry, overlap error | PE3 |
| FR-05 sampled error | Estimated payoff uncertainty bounds claimed quality | E/M | held-out exact/seed cases; error propagation to BR gap | PE3/6 |
| FR-06 game tree | Two seats, validated S/blinds, binary actions | E/M | illegal config/actions rejected, full terminal enumeration | PE4 |
| FR-07 chips | Net relative to pre-hand stacks, return unmatched chips | E/M | numeric fold/call/tie fixtures, zero-sum and conservation | PE4 |
| FR-08 deal | Uniform 1326×1225 compatible ordered pairs | E/M | independent normalization and no hidden-card observation | PE4 |
| FR-09 posterior | Shove-conditioned compatible SB hands | E/M | independently summed BB posterior/BR, unreachable case | PE4/6 |
| FR-10 actions | Stable history `SB:FOLD`, `SB:SHOVE/BB:FOLD|CALL` | E/M | exhaustive legal-node and action-identity tests | PE4 |
| FR-11 CFR | Snapshot vanilla updates, chance once, own-reach average | E/M | toy game, normal-form action values, deterministic rerun | PE5 |
| FR-12 oracle | Direct pair summation distinct from recursion | M | analytic 2×2 fixture and policy EV comparison | PE4–6 |
| FR-13 quality | Average-profile BR; NashConv and half-sum chips | M/P | predeclared tolerance, both gains nonnegative within error | PE6 |
| FR-14 reproducibility | pinned config/source/order/precision | E/M | repeated runs, finite policies and evidence packet | PE0-B/6 |
| FR-15 comparator | GTOpen only for matched model | M/P | assumptions checklist before qualitative comparison | PE6 |
| FR-16/17 research output | version/hash/rights/limitations, no approval flag promotion | E/M | schema/round trip and durable manifest | PE6/8 |
| FR-18 app bridge | exact A1 facts and A2 legal action/size contract | A/P | cross-repo goldens, supported/unsupported/insufficient | PE8/9 |
| FR-19 promotion | rights, fidelity, applicability and human signoff | A/P | explicit approved source version; no implicit promotion | PE8/9 |

## 5. PokerCoachApp compatibility evidence

`HeroDecisionContext` carries `handId/eventId/decisionIndex`, `street`, `heroPosition`, `playersDealt`, `playersInHand`, `playersRemaining`, remaining `heroStackBeforeChips`, remaining effective stack, contributions, legal actions, `preflopSequence`, and `sourceEnvironment` with tournament NLHE and `none`/uniform-per-player/unknown ante. A1 records `amountAddedChips` and `raiseToChips` separately. `HandLedger` starts at `startingStackChips`, handles `RETURN_UNCALLED`, and reconciles contributions minus returns with awards. This provides fixture comparison, not a promise that engine accounting can be copied into the app.

A2 `StrategyEngine` exposes `supports(context)` and `analyze(context)`; result schema is `a2-v1`. Legal actions are `FOLD|CHECK|CALL|BET|RAISE`, so engine SB `SHOVE` must eventually map to A2 `RAISE` plus `sizing:{kind:"all-in"}` and be checked against A1's legal actions. BB `CALL` may have `all-in` sizing only when A1's remaining Hero stack equals `amountToCallChips`; otherwise omit that sizing. A2 validates decision key, legality, size, mixes summing to 1 within `1e-6`, source/confidence and capability relations. A3's provisional 8-handed 40bb RFI reference is a **different, unapproved** source family. A3's chip-EV baseline requires explicit configuration, partial capability, limited confidence and `payout_context_not_evaluated` limitation; it does not waive game/ante/action/stack matching. No approved A3 strategy source currently exists.

The eventual adapter must pin the exact A1/A2 version and match: actual occupied seat count versus originally dealt count; `SB`/`BTN` mapping by table size; no ante versus uniform ante; pre-hand engine `S` versus A1 **remaining** decision stack plus prior contribution; effective stacks of every participant; full action path including earlier folds; raise-to total and incremental chip amounts; legal shove availability; chip-EV objective and payout limitation; exact-combo-to-169 conditional aggregation and low-reach state; source/model/version/hash, approximation and confidence. Unknown or mismatched core facts yield typed `insufficient-context` or `unsupported`, and illegal source action is validation failure. A HU artifact is never mapped to an eight-player decision by position name alone.

## 6. Equity performance and independent verification

Full ordered HU combo pairs total 1,624,350; each exact pair entails 1,712,304 boards, approximately 2.78 trillion pair-board evaluations before symmetry. PE3 first validates one fixed-pair exact enumerator and evaluator. Benchmark representative pair categories (pair/pair, dominated, suited, high-tie), measure evaluations/sec, peak RAM, cache hit rate and disk bytes on the Windows i7-1165G7/16 GB machine. Extrapolate with measured confidence/variance; cap each experiment by an owner-approved wall-clock/RAM/disk envelope before running. Start with on-demand exact computation and a bounded cache; use suit isomorphism only with a canonical transformation proof and differential tests. Full precomputation and sampled equity are optional later decisions. Sampling must identify seed, interval/error method, exact held-out cases and error impact on payoff/BR/exploitability; never silently label it exact. No runtime/memory promise is made before measurement.

Independent evidence means a derivation or implementation that does **not** call the component being checked: combinatorial identities versus enumeration, 5-card census and external 7-card comparator versus evaluator, separately written board enumerator on selected hands versus equity, hand-computed stack fixtures versus accounting, direct 2×2/private-hand value and BB posterior versus CFR, and independent direct compatible-combo BR versus solver traversal. Deterministic reruns show reproducibility, not mathematical correctness. GTOpen is a model-matched sanity comparator, never automatic source of truth. Multiway play lacks the two-player zero-sum CFR-to-Nash guarantee; 3-seat research requires joint blockers, side pots, per-seat deviation evidence and a separate product/quality gate before any 8-seat expansion.

## 7. Decisions and gates

| Category | Question / recommendation | Alternatives and consequence | Last responsible point |
|---|---|---|---|
| A | One root crate, pinned stable Rust patch, `std` only; proposed | Multiple crates add API/build overhead; one crate can split later | Before PE0-B |
| A | Initial HU pre-hand stack, blinds, return/tie rules and uniform deal as §§3 above; proposed | Post-blind stack semantics would change payoffs and all fixtures | Before PE0-B design approval; code PE4 |
| A | Card ID/class order as math §2; proposed | Different order is viable but changes stable artifact encoding | Before PE1 |
| A | Durable evidence manifest and no implicit production approval; proposed | Temp-only evidence loses reproducibility | Before PE0-B |
| B | Evaluator implementation/license | Custom or permissive pinned library; choose after license and differential test review | Before PE2 |
| B | Exact cache/symmetry/sampling and numeric error budget | On-demand exact first; benchmark before any full table or approximation | PE3-B |
| B | CFR convention and `f64` as math §12; proposed, independently test | Alternating updates change timing; snapshot simpler to audit | Before PE5 |
| B | Predeclared exploitability tolerance and resource caps | Set from measured numerical/performance evidence, before candidate run | PE6; caps before PE3 experiments |
| B | Versioned research schema and cross-repo golden adapter | Exact app contract may evolve; pin when reference target known | PE8 |
| C | Three-to-eight-player abstractions and postflop/40bb continuation | Defer until HU review plus corpus coverage and separate research design | Before PE7 or later |

No ADR is marked Accepted by this report. A proposed ADR is warranted for the initial game/accounting/chance law if the owner approves it; the decision index remains an inventory until then. The architecture diagram shows the proposed one-root-crate PE0-B baseline; later crate splits require measured justification. The PRD's product vision and conditional PE7–PE9 path remain unchanged. No numeric compute cap, solver quality threshold, evaluator license, or first 8-handed target is invented by this design.

## 8. Readiness, remaining blockers and files

**PE0-B readiness: YES for review, NO for execution until separate owner authorization and a concrete pinned toolchain release is checked.** The bootstrap plan contains exact files, commands, CI and acceptance criteria. **PE1 readiness: YES for review, NO for execution until PE0-B passes and the proposed card convention is approved.** Its four tasks are independently reviewable. PE2–PE6 remain phase-gated; no future research question blocks the bootstrap.

Remaining approval items: owner acceptance of game/card/workspace conventions; toolchain patch selection based on the actual development machine; owner resource cap before PE3; later evaluator/license and CFR/quality gates. Application source promotion still requires an approved eight-player or demonstrably equivalent target and A3 review; current HU output cannot fill it.

Files changed for PE0-D: this report, `docs/plans/pe0-b-bootstrap-plan.md`, `docs/plans/pe1-cards-combinations-plan.md`, `docs/specifications/mathematical-specification.md`, `docs/architecture/technical-architecture.md`, `docs/plans/implementation-roadmap.md`, and `docs/decisions/README.md`. Documentation checks: all relative Markdown links in the nine inspected engine documents resolved; `git diff --check` exited 0; final status and diff are inspected before handoff. Rust tests/build/lint were not run because PE0-D has no Rust code.

## 9. Independent critical review

A separate reviewer checked the supplied initial-game payoff, private-deal chance, counterfactual action-value and average-weight equations. **Critical: none found. Important: none found. Minor:** make compatibility of every `q` sum, tie-inclusive `c(s,b)`, and the status of an unreached BB average policy explicit. Mathematical §12 now says so. The reviewer could not access repository files, so it did **not** independently review the PE1 order, plans, cross-document consistency or PokerCoachApp interface inventory. Those remain owner/implementation review items; this is not a claim of independently validated software or complete independent document audit.
