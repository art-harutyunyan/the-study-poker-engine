# TheStudy Poker Engine — Independent Technical and Architectural Audit

**Audit date:** 11 December 2026, Asia/Yerevan  
**Primary revision:** `752366b2f5c8f1ab654d55c546a4630e4c94d3af`  
**Repository:** [art-harutyunyan/the-study-poker-engine](https://github.com/art-harutyunyan/the-study-poker-engine)  
**Development review:** [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)  
**Verdict:** **Continue with targeted architectural corrections.**  
**Method:** Read-only source and evidence audit, independent mathematical calculations, and inspection of existing CI logs. No local Rust execution, new benchmark, genuine equity experiment, experimental activation, or repository change.

## A. Executive summary

The project has a credible computational foundation for a precisely restricted heads-up poker game. Its card identities, legal-combination handling, exact equity counts, terminal chip accounting, hidden-information boundaries, and basic CFR structure are coherent. Rust is an appropriate language, and the single-library architecture remains a sensible choice. A rewrite would discard useful work without resolving the principal risks.

The project is nevertheless **an engineering research implementation, not yet a validated tournament decision-analysis service**. The currently supported game has exactly two occupied seats, equal pre-hand stacks, no ante, no rake, no bounty, no ICM, and only SB Fold/Shove followed by BB Fold/Call. Public range-equity execution accepts at most one surviving positive-weight opponent combination. The general solver and verification infrastructure exist, but a complete genuine-payoff source, its solver integration, and an accepted real-poker quality result are still outstanding. These restrictions are largely disclosed correctly in the implementation. [Game scope][R25] · [Range execution][R09] · [Acceptance contract][R39]

The most concrete newly identified implementation issue is a probability-representation mismatch. A valid `BinaryStrategy` containing 0.1 and 0.9 is rejected by the adapter used by general independent verification, because it requires `0.1 == 1.0 - 0.9` exactly. Binary floating-point arithmetic does not satisfy that identity. The failure is explicit, so it does not silently publish a wrong value, but it prevents important valid profiles from reaching the independent verifier. Synthetic analytic paths can bypass this adapter. This is a practical integration blocker that deserves attention before a genuine strategy-quality experiment. [Constructor][R01] · [Adapter][R02] · [Verifier caller][R03]

The 20.49× rank benchmark is credible evidence for continuing the direct seven-card evaluator experiment. It targets real work: the public engine currently performs 42 five-card evaluations per board. However, the new evaluator remains test-only; the recorded result is neither a 20.49× equity speedup nor a solver speedup. Complete-matchup validation and measurement are the appropriate next performance gate. The repository itself makes this distinction. [Evaluator boundary][R13] · [Public equity][R14] · [Benchmark evidence][R16]

The central 47,008-canonical-matchup count is mathematically well supported. This audit independently reproduced it using Burnside's lemma, along with 93,769 suit-only classes and 247 self-reversing classes. The compact exact source is approximately 0.54 MiB. Memory is therefore not the primary difficulty. Generation requires 80,491,986,432 boards, and a 10,000-iteration dense solver trajectory with three planned verification checkpoints involves approximately 16.27 billion compatible-pair visits per configuration. Generation and solver consumption need separate feasibility evidence.

The development process has become disproportionate in places. It records failures honestly, but routine lint retries and small hashing operations have acquired individual approval ledgers. A six-case pilot completed its mathematical calculations and then failed an auxiliary evidence-processing deadline. Meanwhile, authoritative current-status sections still describe PE3 as incomplete and PE4–PE6 as pending. These are tangible delivery and maintenance costs, not reasons to weaken mathematical verification. [Pilot controls][R20] · [Pilot reconciliation][R23] · [Routine-check approval history][R58] · [Roadmap status][R17]

**Recommended direction:** repair probability interoperability; close the complete general-verifier and genuine-data gaps; measure the actual evaluator-to-equity-to-payoff-to-solver path; simplify routine development governance; and bring forward a read-only study of real imported decision coverage. Preserve the mathematical core, independent reference implementations, explicit unsupported outcomes, and research/production distinction.

No Critical finding or demonstrated fundamental poker-arithmetic error was identified. That conclusion is limited by static Rust review and the absence of a fresh local execution environment; it is not a formal correctness certification.

## B. Audit baseline

### B.1 Revision and PR identity

| Item | Successfully retrieved identity or state |
|---|---|
| Default branch | `main` |
| Default-branch commit | `9396f6c24b6d585e67ab9621df281e592a85d0a5` |
| Latest relevant development branch | `feature/pe6-independent-verification` |
| Primary audited commit | `752366b2f5c8f1ab654d55c546a4630e4c94d3af` |
| Commit subject | `PE6.4-P2.5-B1 — READY FOR INDEPENDENT REVIEW` |
| Commit time | 11 December 2026, 16:44:50 +04:00 |
| Primary source-tree object | `71e1a6be036297c0bf5f5f3dd06b005d5dd51549` |
| PR #9 | Open, unmerged, not draft; base `main`; head matches the audited commit |
| PR title | `PE6.1 — READY FOR INDEPENDENT REVIEW`; older than the actual accumulated scope |
| Difference from main | 15 commits ahead, 0 behind; 54 changed files; 22,602 insertions and 21 deletions |
| Latest retrieved CI | [CI #84, run 48785297669](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48785297669), successful |
| CI checkout | Synthetic PR merge `e5ca42a1f19d22f23b2976b3a62f52be45eda3cb` |
| CI/source equivalence | The merge commit's tree is also `71e1a6be036297c0bf5f5f3dd06b005d5dd51549`; CI tested the same file contents as the audited head |
| GitHub review/discussion records | The connector returned no submitted PR reviews and no comments. This does not disprove the off-platform reviews described in repository reports. |

The default branch already contains the scoped PE5 implementation. PR #9 adds PE6 verification, canonical payoff-source components, pilot tooling/evidence, and the test-only direct evaluator/benchmark. The audit used the development head rather than incorrectly treating `main` as the latest implementation.

### B.2 Accessible branch inventory

All ten branch tips below were obtained through remote-ref discovery and the local clone. Historical branch tips were inventoried; they were not each subjected to a separate full audit.

| Branch | Retrieved SHA |
|---|---|
| `main` | `9396f6c24b6d585e67ab9621df281e592a85d0a5` |
| `feature/pe0-b-bootstrap` | `bf8acc9fe8490a5930c9e8634b2ef71e392727b3` |
| `feature/pe0-d-design` | `3757be960da0bbcc55227e48341191d635d24a2e` |
| `feature/pe1-cards-combinations` | `0c0b52983b9e50e56ffa2e63f49916798822ea01` |
| `feature/pe2-hand-evaluator` | `5449f4b96d42c135cc94f7743bb4fbb858898b3f` |
| `feature/pe3-heads-up-equity` | `351fb520a5838d8f0200d992c3346f270c46bdf5` |
| `feature/pe3-equity-cli` | `0d705386f788bca1434d55395ffe60795ee53bf6` |
| `feature/pe4-heads-up-game` | `df9708a2a034b99a3b4fd2815e0a9a8522543cbd` |
| `feature/pe5-vanilla-cfr` | `fe232a9c124d682bbbc1ef9632e9752bd6bee0a6` |
| `feature/pe6-independent-verification` | `752366b2f5c8f1ab654d55c546a4630e4c94d3af` |

### B.3 Repository coverage

All 155 tracked files at the primary revision were retrieved, including dot-prefixed repository configuration. Source coverage was divided into independent mathematical, solver, and performance/governance review passes, followed by cross-checking of major findings.

| Area | Substantively reviewed files or scope |
|---|---|
| Product and architecture | `docs/PRD/poker-engine-prd.md`, `docs/architecture/technical-architecture.md`, `docs/plans/implementation-roadmap.md` |
| Mathematical conventions | `docs/specifications/mathematical-specification.md`; ADRs 0001–0008, with emphasis on 0002–0008 |
| Development baseline | `README.md`, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.github/workflows/ci.yml`, `src/lib.rs` |
| Core mathematics | `src/cards.rs`, `combos.rs`, `evaluator.rs`, `equity.rs`, `ranges.rs`, `utility.rs`, `game.rs`, `chance.rs`, `information.rs`, `fixed_policy.rs` |
| Solver and verification | `src/cfr/mod.rs`; `src/kuhn/{mod,arithmetic,direct,traversal,solver}.rs`; `src/hu_cfr/{mod,arithmetic,evaluation,reference,results,solver}.rs`; `src/verification/{mod,policy_value,best_response,quality}.rs` |
| Canonical source | `src/matchup_symmetry.rs`, `matchup_outcomes.rs`, `matchup_source.rs` |
| Experimental evaluator | `src/evaluator/direct_seven.rs`, `src/evaluator/direct_seven/tests.rs`, `src/evaluator/direct_seven/tests/rank_performance.rs` |
| Developer interface | `src/bin/equity-calculator.rs` and relevant CLI tests |
| Tests/oracles | Relevant unit and integration tests for the above modules; evaluator census/differential tests; `tests/support/reference_evaluator.rs` and `reference_equity.rs` |
| Current evidence | PE6.1–PE6.3 reports; PE6.4 P1 and P2.1–P2.5/B1 reports; selected PE2/PE3 final acceptance, performance, and full independent-oracle reports |
| Pilot tooling | `examples/pe6_4_p2_4_validate.rs`, five PE6 pilot/controller scripts, retained fixture boundaries and recorded failure behavior |

Mechanical inventory: 37 files/14,099 lines under `src`, 34 files/19,431 lines under `tests`, 71 documents/29,156 lines under `docs`, and five scripts/1,863 lines. These are physical line counts, including tests, comments, fixtures and historical scaffolding; they are not measurements of production complexity or engineering effort.

**Coverage limits:** not every historical evidence transcript or retired supervisor was line-by-line re-audited. The obsolete Windows supervisor entry points were checked for their disabled status, not executed or subjected to an OS investigation. Off-repository raw pilot files, historical binaries, private review transcripts, and the separate PokerCoachApp repository were not obtained. Existing committed transcripts were treated as historical evidence, not independently witnessed execution. No production deployment or uploaded 300-hand corpus was inspected. No dependency vulnerability or licensing audit was attempted.

### B.4 Actual execution and CI evidence

The environment is Linux x86-64. `rustc --version --verbose` failed with exit 127 because `rustc` is unavailable; `command -v` also found no Cargo, rustfmt or Clippy. No alternative toolchain was installed or investigated. Therefore **no local Cargo test, build, Clippy, formatting check, solver trajectory, full board enumeration, or benchmark was run**.

Actually executed local work comprised read-only Git discovery/checkout/diff inspection, source reads/searches, `git diff --check`, clean-working-tree checks, and standalone Python arithmetic. The Python work independently checked combinatorial counts, the suit-group quotient, exact rational examples, floating-point counterexamples, memory sizes, and clearly labelled performance extrapolations. It did not import or execute repository algorithms.

Existing CI logs were retrieved for both jobs:

| Job | Job ID | Retrieved result |
|---|---:|---|
| Windows | 149983983876 | 307 passed, 0 failed, 4 ignored across 26 selected test targets; formatting, Clippy and all-target compilation succeeded |
| Ubuntu | 149983984333 | 307 passed, 0 failed, 4 ignored across the same 26 targets; formatting, Clippy and all-target compilation succeeded |

Both logs report Rust/Cargo 1.100.1. The four ignored tests were not executed. CI includes the mandatory five-card census and the ordinary direct-seven correctness test, but its success must not be described as a newly completed genuine equity pilot or genuine solver acceptance. The workflow deliberately selects targets rather than running every historical integration entry point. [CI workflow][R45]

## C. Product and architecture reconstruction

### C.1 Intended product and consumers

The intended end product is post-session NLHE MTT coaching: a player uploads completed hand histories, reviews decisions rather than outcomes, sees supported alternatives and estimated EV loss, and uses aggregated results for study. The immediate technical consumer is the separate application backend. Human users should receive clear recommendations and limitations; they should not need to understand source manifests or solver internals. [PRD, sections 2–7][R49]

The application backend owns authentication, uploads, GG parsing, observed-hand reconstruction/HandLedger, decision extraction, job orchestration, persistence and product workflows. Rust owns mathematical support checks, counterfactual poker models, equity, utility, action analysis and solving/validated lookup. These are logical responsibilities; the architecture does not require a fleet of microservices. Preserving that boundary avoids duplicating the existing parser. [Architecture, sections 2–4][R50]

### C.2 Capability matrix at the audited commit

| Capability | Actual status | Important limit |
|---|---|---|
| Cards, masks, exact combos, 169 classes | Implemented | Exact-combination identities remain authoritative |
| Five-/six-/seven-card ranking | Implemented | Public seven-card path enumerates best-five subsets |
| Direct seven-card ranking | Experimental, test-only | No public equity activation |
| Fixed-hand HU preflop equity | Implemented | Four exact private cards, complete enumeration, cooperative controls |
| Weighted range validation/conditioning | Implemented | Public execution permits only one surviving positive-weight opponent combo |
| Range-versus-range, board-specific or multiway equity | Future | Not available through the current public equity API |
| Restricted HU game and chip utility | Implemented | Equal stacks; no ante/rake/bounty/ICM; binary push/fold tree |
| Fixed-policy action/whole-game values | Implemented | Supplied, bounded payoff data; provenance limitations remain |
| CFR primitives and Kuhn solver | Implemented research | Meaningful toy quality verification can be strengthened |
| HU CFR | Implemented bounded research | General traversal plus factored synthetic references; small runtime ceilings |
| Policy value, legal best response, NashConv | Implemented diagnostics | Adapter limitation; complete nonzero general evidence and certified numerical inputs outstanding |
| Canonical mapping and exact W/T reconstruction | Implemented | Unconditional HU preflop payoff symmetry only |
| Complete-source decoding/integrity | Implemented | Does not prove genuine poker generation |
| Complete genuine canonical dataset/provider | Not completed/integrated | Selected pilot results do not constitute the whole source |
| Accepted genuine HU strategy | Not established | No passing real-poker engineering-MVP result retrieved |
| Versioned production analysis API/strategy lookup | Planned | CLI JSON is a developer interface |
| ICM, bounties, postflop, 6/8/9-handed decision analysis | Future research/product directions | Require new models and evidence, not configuration switches |

This matrix follows implementation boundaries, not the stale status tables in older documents. [Library exports][R52] · [CLI][R63] · [Research result types][R53]

### C.3 Dependency structure and architectural quality

The core dependency direction is sensible: cards and combinations underpin evaluation/equity; game and information models underpin fixed-policy analysis and CFR; verification uses separate terminal algebra and response logic. The payoff-source work supplies reusable exact data without placing a transport framework inside mathematics. There is no need to split the current single crate merely to make the diagram look more elaborate.

The following diagram describes the intended connection of implemented and missing components; dashed edges indicate unfinished integration:

```mermaid
flowchart TD
    A["Application backend: parser and jobs"] --> B["Versioned analysis interface — planned"]
    B --> C["Applicability and decision analysis — planned"]
    C --> D["Approved strategy lookup — planned"]
    C --> E["HU CFR and verification — research"]
    E -.-> F["Immutable genuine payoff provider — missing"]
    F -.-> G["Canonical W/T integrity and reconstruction"]
    G --> H["Cards, evaluator, equity and utility"]
    D -.-> E
```

The important architectural correction is to complete and test these interfaces, especially probability representation and genuine payoff identity. A new generic solver framework, event bus, plugin system or database abstraction would not solve the current problems.

Rust is being used well in several concrete ways: private validated domain values, enums for supported states, checked integer arithmetic, explicit error propagation, fixed-size evaluator scratch, shared immutable layout through `Arc`, and atomic publication of complete solver steps. Public research modules and numerous result/status types are acceptable at this stage, but they should not accidentally become a long-term wire protocol. The current only direct external dependency is pinned `sha2`; neither Tokio nor Rayon is currently part of the implementation. [Cargo manifest][R46]

Error handling generally fails explicitly and preserves unavailable/unsupported distinctions. This is valuable for a coaching product: a stopped computation must not become zero EV loss. Conversely, representation failures for normal valid profiles indicate that some strict contracts are not yet composable. Exactness policies must serve the mathematical result rather than unnecessarily shrinking the supported input domain.

## D. Findings register

Severity describes technical or delivery impact in the present scope. A declared missing capability can be a release blocker without being a hidden implementation defect. Confidence concerns the evidence for the finding, not a prediction of future performance.

### AUD-01 — Valid ordinary mixed strategies are rejected by the general verifier adapter

**Severity:** High for the next genuine-verification milestone.  
**Category:** Numerical interface correctness.  
**Confidence:** High.  
**Verification status:** Confirmed source logic and independent binary64 scalar reproduction; Rust API execution unavailable.

**Description and evidence:** `BinaryStrategy::new` validates both components and stores `[p0, 1-p0]` (`src/cfr/mod.rs:61–85`). `Profile::action_policy` then insists that `p0 == 1-p1` exactly (`src/hu_cfr/mod.rs:163–183`). For valid input `[0.1, 0.9]`, the first construction succeeds, but the reverse subtraction yields `0.09999999999999998`. General independent policy-value evaluation calls this adapter for both players (`src/verification/policy_value.rs:146–153`), as do general best-response entry points (`src/verification/best_response.rs:244–247,296–299`). [R01] [R02] [R03] [R04]

**Impact:** Some normal supplied and learned mixed profiles cannot be independently checked through the general path. Tests focused on 0.5/0.5 and deliberate tiny-mass rejection miss this ordinary case. The failure is explicit rather than a silent wrong answer. Independently rounded averages such as `[1/6,5/6]` also illustrate the issue; this audit does not claim to have executed the existing Rust trajectory and observed its adapter fail.

**Recommended action:** Carry both validated probability components through independent terminal algebra. Alternatively, specify and account for a bounded conversion error. Do not silently clamp probabilities or weaken checks without preserving their meaning. Add ordinary decimal and actual solver-average adapter regressions, then exercise complete general verification.

### AUD-02 — A genuine, independently accepted HU solver result is still missing

**Severity:** High as an engineering-MVP/release blocker.  
**Category:** Solver integration and verification completeness.  
**Confidence:** High.  
**Verification status:** Confirmed declared limitation; no claim that an incorrect genuine strategy has been published.

**Description and evidence:** `IntegrityValidatedSource` explicitly validates arithmetic and dataset integrity while leaving generation unattested (`src/matchup_source.rs:767–862`). Its full-coverage test correctly accepts a synthetic all-ties source (`tests/matchup_source.rs:99–131`). General solver snapshots have no immutable genuine-model attestation, and quality metrics report `ResearchOnly`/`UncertifiedInputAccuracy` (`src/verification/quality.rs:51–54,118–122`). ADR-0007:229–234 explicitly says complete nonzero general SB/BB response execution remains outstanding. [R05] [R06] [R37] [R39]

**Impact:** Correct source hashes, arithmetic consistency and synthetic trajectory results cannot establish real-poker strategy quality. There is also no measured complete dense solve showing the runtime needed to meet the accepted exploitability criterion.

**Recommended action:** After AUD-01, complete a nonconstant synthetic general baseline/BR/terminal-check test. Then integrate one immutable, genuinely generated source, use the same identity throughout training and verification, and obtain a bounded real-poker average-policy result with justified numerical uncertainty. The useful provenance requirement is reproducible data and consistent model binding; a broad security-attestation framework is unnecessary.

### AUD-03 — Public computational APIs still encode historical research ceilings

**Severity:** Medium.  
**Category:** Capability and runtime architecture.  
**Confidence:** High.  
**Verification status:** Confirmed intentional implementation limits.

**Description and evidence:** `RangeEquityControl::new` rejects a limit above one, and range execution rejects more than one surviving opponent combination (`src/ranges.rs:193–205,316–351`). `HuSolver` stops after 100 completed steps (`src/hu_cfr/solver.rs:64–67`), while one `Budget` permits at most four full compatible-deal inventories (`src/hu_cfr/mod.rs:212–224`). Planned quality checkpoints are 100/1,000/10,000; ADR-0007 explicitly acknowledges the mismatch. [R09] [R07] [R08] [R39]

**Impact:** A normal poker range cannot yet be evaluated publicly, and one maximal general budget supports at most four full dense evaluations. A 100-step factored synthetic run is not evidence of a 100-step genuine dense solve. Merely increasing constants could expose impractical workloads.

**Recommended action:** Separate permanent model constraints, configurable supported runtime limits, and test/experiment ceilings when the measured provider path is introduced. Preserve finite budgets and complete-only results. Expand supported ranges through economical exact lookup or an explicitly validated approximation, not thousands of uncontrolled brute-force calls.

### AUD-04 — The learned Kuhn trajectory is checked for game value rather than exploitability

**Severity:** Medium.  
**Category:** Independent solver-quality verification.  
**Confidence:** High.  
**Verification status:** Static test inspection plus an independent mathematical counterexample.

**Description and evidence:** The 10,000-iteration test checks counters, finite normalized strategies, and value within 0.01 of `-1/18` (`tests/kuhn.rs:534–599`). The independent direct evaluator exists (`src/kuhn/direct.rs:18–57`), but the final learned policy is not checked against both unilateral best responses. [R11] [R12]

**Impact:** Matching the game value does not imply an equilibrium. For example, let P1 always check/fold and P2, after P1 checks, bet with probability `1/18` independent of its card. P1's value is exactly `-1/18`, yet P2 improves by `17/18` by always betting. This disproves the sufficiency of the criterion; it does not show that the actual learned policy is bad.

**Recommended action:** Reuse the existing final average profile and enumerate each player's 64 pure policies against the fixed opponent, or implement a small independent legal-information best response. Check both gains under a predeclared bound. No second training trajectory is necessary.

### AUD-05 — Fast-evaluator activation and end-to-end speed remain unverified

**Severity:** Medium before activation.  
**Category:** Performance evidence and oracle independence.  
**Confidence:** High.  
**Verification status:** Confirmed experimental boundary and benchmark scope; no new timing performed.

**Description and evidence:** `direct_seven` is under `cfg(test)` (`src/evaluator.rs:4–5`). The public board loop still uses `evaluate_best`. Most candidate differential checks use the existing production evaluator, supplemented by manual goldens, metamorphic cases and a small exhaustive subspace. B1 records only three measured passes over a deterministic 4,096-hand corpus; candidate passes are below 1 ms. [R13] [R14] [R15] [R16]

**Impact:** The candidate is promising, but its speed cannot be applied directly to equity, complete-table generation or CFR. Agreement against the existing evaluator is not fully independent correctness evidence, although that reference itself has substantial validation.

**Recommended action:** Preserve the slow reference; add a bounded stratified comparison with the existing independent oracle; compare complete W/L/T results and timings for representative paired full matchups; then measure generation. Exhaustive enumeration of all 133,784,560 seven-card hands is an option, not an automatic prerequisite regardless of cost.

### AUD-06 — Current-status documents disagree with the implemented revision

**Severity:** Medium.  
**Category:** Governance and maintainability.  
**Confidence:** High.  
**Verification status:** Confirmed document/source inconsistency.

**Description and evidence:** The roadmap's “Current Project Status” still lists PE3 acceptance incomplete, PE4 unauthorized and PE5/PE6 pending (`docs/plans/implementation-roadmap.md:83–102`). The architecture retains incomplete PE3 acceptance language at 261–265. README and AGENTS mix later acceptances with older “only P2.2”/“P2.3 unauthorized” instructions. [R17] [R18] [R19] [R50]

**Impact:** A new contributor must reconstruct chronology across many reports to know what exists and what the current next task is. This can lead to repeated work, incorrect capability claims or unnecessary pauses.

**Recommended action:** Maintain one concise current checkpoint and capability matrix. Mark dated design-baseline status sections as historical or update them. Keep detailed approval and experiment history in linked immutable records; avoid contradictory active instructions scattered across files.

### AUD-07 — Auxiliary control machinery adds friction and loses useful failure diagnostics

**Severity:** Medium.  
**Category:** Operational tooling and development methodology.  
**Confidence:** High for observed behavior; medium for unmeasured delivery cost.  
**Verification status:** Source/evidence agreement; the failed experiment was not rerun.

**Description and evidence:** The R2 `ProcessingGate` throws when time outside observed CLI/helper intervals exceeds 18 seconds (`scripts/pe6-4-p2-4-r2-pilot.ps1:70–76`). It can throw after a completed result is saved (288–299). Its final failure path omits counters included in the success response (312–316). The failed summary projects raw attempts using a key attached only to enriched completed records (`controller.psm1:210–214,298–312`), producing zero reported canonical classes despite retained evidence for four. R3 correctly records the original operational failure. Separately, B1 required another owner approval for a corrected Clippy retry and formatting check. [R20] [R21] [R22] [R23] [R58]

**Impact:** Six completed calculations became an operational failure under a secondary gate, with missing final live counters. The record does not isolate hashing, serialization, scheduling or approval delay as the cause of the elapsed time. The control system is itself a substantial source of maintenance work.

**Recommended action:** Keep the historical failure truthful. Use meaningful bounded experiment envelopes and ordinary task-level permission for routine checks. Persist the triggering value and counters on every failure path. Do not turn the PowerShell six-case harness into the full generator; use a narrow computational worker/writer implementation. Preserve mathematical invariants, reproducible inputs and expensive-work boundaries.

### AUD-08 — Real tournament applicability is validated too late

**Severity:** Medium, with potentially high delivery impact.  
**Category:** Product and roadmap risk.  
**Confidence:** High about sequencing; actual coverage remains unknown.  
**Verification status:** Static scope/roadmap comparison; no hand-history corpus assessed.

**Description and evidence:** The engine first solves an equal-stack, no-ante, two-occupied-seat game. Inspection of real imported decisions, family frequency, stack profiles, antes and context is placed in PE7.1 after PE6 (`roadmap:564–582`). [R24] [R25]

**Impact:** The research milestone can succeed while covering few actual MTT decisions. A hand played at an eight-seat table and folded to the blinds is not automatically the same probabilistic/action model as a two-occupied-seat game. Current data does not establish a coverage percentage.

**Recommended action:** Bring the read-only applicability study and a thin normalized-context contract forward. Choose one useful decision family from observed data. Keep unsupported decisions visible. An explicitly labelled restricted range-based EV comparison can be valuable before universal tournament solving exists.

### AUD-09 — Payoff symmetry must remain separate from strategy and tournament symmetry

**Severity:** Informational now; material future modeling boundary.  
**Category:** Mathematical applicability.  
**Confidence:** High.  
**Verification status:** Source reasoning and independent group-count calculation.

**Description and evidence:** Current canonicalization preserves the requested ordered deal and an explicit reversal; outcomes exchange W/L while preserving ties (`matchup_symmetry.rs:44–132`, `matchup_outcomes.rs:143–166`). The fixed denominator is for preflop HU without other known cards. [R26] [R27]

**Impact:** The quotient is valid for per-deal equity even when caller ranges are asymmetric, provided original weights are retained. It does not justify assigning equal strategic weights to suit-equivalent hands, merging information sets without proof, reusing the table unchanged on a known board, or negating ICM/bounty utility after swapping players.

**Recommended action:** Preserve the current separation. Future board/dead-card canonicalization must transform the full known-card context. Tournament and multiway utility require the appropriate outcome distribution and player context. No current symmetry defect was found.

## E. Mathematical correctness assessment

### E.1 Cards, combinations and hand ranking

`Card` has a private byte representation with checked IDs and rank-major identity `4r+s`. `Combo` sorts two distinct cards into a canonical order, and compatibility is a mask intersection. This prevents card-order aliases and makes blocker checks straightforward. The starting-hand inventory is consistent with:

\[
13+78+78=169,\qquad 13\cdot6+78\cdot4+78\cdot12=1,326.
\]

The production evaluator uses a category plus a five-component tie-break key. Descending ranks/multiplicities, zero padding, and the special five-high ace-low straight are consistent with standard Hold'em ordering. Best-five evaluation visits increasing index subsets exactly once. Static review found no missing kicker, double-trip full-house, three-pair or wheel case in either reference or candidate evaluator. [Card representation][R29] · [Combos][R30] · [Evaluator][R31]

This is source-supported reasoning, not a machine-checked proof. The independent five-card census covers all 2,598,960 hands and checks category totals. Golden ordering cases and a structurally different evaluator oracle address the separate question of rank ordering within categories. A category census alone would not detect every possible kicker-order mistake. [Census][R42] · [Independent evaluator][R43]

### E.2 Legal-board enumeration and equity

For two disjoint two-card holdings, exactly 48 cards remain:

\[
N=\binom{48}{5}=1,712,304.
\]

`LegalBoards` maintains an increasing five-index tuple, advances the rightmost index that can advance, and resets the suffix. This is the standard one-to-one enumeration of five-element subsets; no board order permutations are counted separately. Complete results enforce:

\[
W+L+T=N,
\qquad
e_H=\frac{2W+T}{2N},
\qquad
e_V=\frac{2L+T}{2N},
\qquad e_H+e_V=1.
\]

Checked integer arithmetic and private result construction prevent publishing a stopped prefix as exact equity. All numerator/denominator integers here are well below `2^53`, so their conversion to binary64 is exact; the final division is approximate. Tie shares are retained through doubled integer numerators rather than truncated. [Enumeration and complete-result implementation][R32] [R64]

The historical independent full matchup `As Kh` versus `Qc Qd` records:

| Quantity | Historical recorded value |
|---|---:|
| Wins | 730,541 |
| Losses | 975,909 |
| Ties | 5,854 |
| Total | 1,712,304 |
| Hero equity | `1,466,936 / 3,424,608` ≈ 0.428351507676207 |

This audit verified the arithmetic relationship of those counts. It did not re-enumerate the boards. The independently implemented historical oracle and the production computation are stronger evidence than merely comparing two accessors of one result. [Retained full-oracle result][R41]

### E.3 Weighted ranges, blockers and chance

The correct conditional distribution is:

\[
p(v\mid h,\mathrm{legal})=
\frac{w(v)\,\mathbf 1[h\cap v=\varnothing]}
{\sum_u w(u)\,\mathbf 1[h\cap u=\varnothing]}.
\]

The range implementation validates weights, removes incompatible/zero-mass combinations, scales by the largest positive weight, and uses compensated summation. It does not normalize before blockers or replace exact combos with 169-class averages. Positive mass that cannot survive the supported numerical range produces an explicit error. These are good semantics. The practical execution limit remains one opponent combination; correct conditioning primitives do not yet constitute a general range-equity product. [Ranges][R33] [R09]

The uniform private-deal model contains:

\[
D=\binom{52}{2}\binom{50}{2}=1,326\cdot1,225=1,624,350
\]

ordered compatible pairs. Posterior conditioning on an observed shove correctly uses the shover's action probability and blockers. Zero reach is distinct from a small positive reach. [Chance and posterior implementation][R34]

### E.4 Game accounting and expected utilities

For the current equal-stack game, with starting stack `S`, small blind `s`, and big blind `b`, the implementation requires `S > b > s > 0` and `S <= 2^52`. Terminal SB net-chip values are:

| Terminal branch | SB utility | BB utility |
|---|---:|---:|
| SB folds | `-s` | `+s` |
| SB shoves, BB folds | `+b` | `-b` |
| Called shove, SB wins | `+S` | `-S` |
| Called shove, SB loses | `-S` | `+S` |
| Called shove, tie | `0` | `0` |

Unmatched chips are returned before matched-pot awards, and utilities are final stack minus pre-hand starting stack. State transitions validate unpublished candidates before returning them. These conventions are consistent; no inspected path double-counts blind contributions. [Game implementation][R65]

Called-showdown expectation is therefore:

\[
U_{SB}=S\frac{W-L}{N}=S(2e_{SB}-1),\qquad U_{BB}=-U_{SB}.
\]

The utility implementation retains a signed `i128` numerator. Under the stack and board-count limits the product is comfortably within `i128`. Quotient/remainder conversion avoids an unnecessarily large integer-to-floating intermediate. For the historical matchup at `S=1000`, the exact utility is `-15,335,500 / 107,019` chips. [Utility implementation][R28]

This quantity is expected terminal net chips conditional on a called all-in. To choose an action, the engine also needs the chance of folds/calls, the posterior range, available alternatives, and the appropriate utility model. The repository correctly recognizes this distinction.

### E.5 Suit symmetry and requested-order reconstruction

Suit relabeling is a bijection of legal boards and preserves rank ordering. Swapping the private hands exchanges wins/losses and preserves ties. The implementation searches the orbit under 24 global suit permutations and optional player exchange, retains the original ordered deal, and reconstructs its requested orientation. A self-reversing orbit requires `W=L`; it does not imply every board ties. [Canonicalization][R26] · [Exact outcome records][R27]

This audit independently computed the following fixed-point counts without importing the repository catalog:

| Suit-cycle type | Number of permutations | Fixed ordered deals under suit relabeling | Fixed ordered deals under suit relabeling plus player exchange |
|---|---:|---:|---:|
| Identity | 1 | 1,624,350 | 0 |
| One transposition | 6 | 98,306 | 312 |
| Two transpositions | 3 | 650 | 1,300 |
| Three-cycle | 8 | 4,290 | 0 |
| Four-cycle | 6 | 0 | 26 |

Burnside's lemma then gives:

\[
\frac{2,250,456}{24}=93,769\text{ suit-only classes},
\]

\[
\frac{2,250,456+5,928}{48}=47,008\text{ combined classes},
\]

\[
\frac{5,928}{24}=247\text{ self-reversing suit classes}.
\]

These calculations establish the structural class counts independently. They do not verify every mapping entry or any generated W/T count. The distinction matters: a complete source can be structurally valid and still contain wrong poker values.

### E.6 CFR, action values and best responses

Let `q_h` be SB's shove probability, `c_v` BB's call probability and `U_hv` SB's expected called utility. The inspected HU counterfactual values match:

\[
Q_{SB}(h,F)=-\frac{s}{1326},
\]

\[
Q_{SB}(h,S)=\frac1D\sum_{v\sim h}\big((1-c_v)b+c_vU_{hv}\big),
\]

\[
Q_{BB}(v,F)=-\frac bD\sum_{h\sim v}q_h,
\qquad
Q_{BB}(v,C)=-\frac1D\sum_{h\sim v}q_hU_{hv}.
\]

Joint chance enters once. SB counterfactual reach is `1/1326`; BB reach is `P(SB shoves | BB's exact hand) / 1326`. Conditional action EV is obtained by dividing by the corresponding counterfactual reach, not by SB's future call mass. The general traversal requires a payoff when `q > 0 OR c > 0`, preserving counterfactual alternatives even when the currently played called branch has zero probability. [HU evaluation][R36]

Signed cumulative regrets, positive-part regret matching, frozen simultaneous updates and own-reach average accumulation are consistent with vanilla CFR. HU own reach is one at each player's sole decision; Kuhn tracks genuine prior own reach. Failed steps preserve published solver state. The original CFR paper supplies the theoretical context for average-policy convergence in the applicable two-player zero-sum setting; it does not by itself certify this implementation or any particular finite run. [CFR implementation][R55] · [Kuhn traversal][R56] · [Zinkevich et al.][X01]

Best-response selection correctly aggregates hidden opponent hands before choosing one action for an information set. It preserves the fixed opponent profile and includes BB's value from hands where SB folds. The quality convention is:

\[
g_i=v_i(BR_i,\sigma_{-i})-v_i(\sigma),\quad
\mathrm{NashConv}=g_{SB}+g_{BB},\quad
\mathrm{exploitability}=\mathrm{NashConv}/2.
\]

The code keeps signed numerical observations, role/profile identity, average-policy timing and explicit uncertified input accuracy. These are sound conventions. Remaining concerns are AUD-01, full-path coverage, and the missing genuine numerical/quality evidence. [Best responses][R04] · [Quality metrics][R37]

### E.7 What has and has not been established

| Evidence level | Assessment |
|---|---|
| Independently derived mathematical identities | Combination counts, Burnside class counts, W/L/T conservation, utility formulas and the probability-adapter counterexample |
| Source-supported algorithm reasoning | Enumeration uniqueness, current ranking case splits, orientation reconstruction, hidden-information boundaries, chance/reach factors and simultaneous updates |
| Empirical evidence retrieved | Current CI regressions/census; historical full independent equity result; bounded candidate correctness and rank benchmark |
| Not established | Formal proof of all code; exhaustive independent seven-card equivalence; complete genuine table; complete accepted real-poker solver; numerical certification at planned larger workloads; tournament decision coverage |

Exact integer outcomes do not make the entire solver exact arithmetic. Weighted probabilities, regret sums, normalized policies, value reductions and best-response selection use floating point. Existing explicit underflow/precision errors are preferable to hidden clamping, but representative normal-profile interoperability and a justified error budget remain necessary. No observed evidence supports treating the strict accumulator's rejection of a third residual component as a current bottleneck; that remains a larger-run feasibility question.

## F. Performance and scalability assessment

### F.1 The current cost structure

For each preflop fixed matchup, the public engine evaluates 1,712,304 boards, two seven-card hands per board, and 21 five-card subsets per seven-card hand:

\[
42\binom{48}{5}=71,916,768
\]

five-card evaluations. The production loop streams boards and uses fixed-size scratch rather than storing millions of boards. There is no per-board heap allocation evident in the hot evaluator path. Repeated rank scans, small-array sorting and validation are therefore more obvious targets than allocator redesign. [Public equity][R14] · [Evaluator][R13]

The board loop also performs cancellation/deadline checks, including an atomic read and clock access, on every board. Enumeration, those checks, and counting remain after a rank improvement. Any future batching of control checks would need an explicit responsiveness bound; it should follow profiling, not remove cooperative controls casually.

### F.2 What the 20.49× benchmark actually measured

The retained B1 experiment used a deterministic 4,096-hand corpus, one warmup and three measured passes for each implementation, retained rank outputs and exact comparisons. Both paths used checked inputs and the same timed loop. Setup, result comparisons and digest work were outside rank intervals. [Harness][R61] [Evidence][R16]

| Measured pass | Reference | Candidate |
|---|---:|---:|
| 1 | 24.5258 ms | 0.9445 ms |
| 2 | 19.3525 ms | 0.9942 ms |
| 3 | 15.5537 ms | 0.8037 ms |
| Median | **19.3525 ms** | **0.9445 ms** |

The independently recomputed median ratio is **20.4896770778×**. Recorded totals are 32,768 evaluator calls and 40,960 full-rank comparisons with zero mismatches. The comparison count includes repeated/determinism checks; it is not the number of distinct golden hands.

The result convincingly clears its predeclared 2× rank target for this experiment. It does not establish statistical confidence, sustained throughput, rare-category representativeness or full generator throughput. Three sub-millisecond candidate samples and substantial reference variability justify careful interpretation, not dismissal of the result.

For illustration, if the rank operation consumed fraction `f` of a future complete calculation and retained the measured speedup `s`, Amdahl's law would give:

\[
S_{overall}=\frac1{(1-f)+f/s}.
\]

| Assumed rank share | Hypothetical overall speedup |
|---|---:|
| 90% | 6.95× |
| 95% | 10.38× |
| 99% | 17.15× |

These are mathematical scenarios, not measurements of the engine. The actual rank share and complete-equity candidate speed are unknown.

### F.3 Complete payoff generation

| Workload | Independently calculated count |
|---|---:|
| Ordered compatible HU private deals | 1,624,350 |
| Canonical representatives | 47,008 |
| Boards for all ordered pairs without symmetry | 2,781,381,002,400 |
| Boards for all canonical representatives | 80,491,986,432 |
| Seven-card evaluations for canonical generation | 160,983,972,864 |
| Five-card calls with the current public evaluator | 3,380,663,430,144 |

Symmetry materially reduces work, but it does not make full generation trivial. Nonuniform orbit sizes explain why the reduction is about 34.6× rather than exactly 48×.

The six selected R2 internal calculation times were 8.9367596, 9.4158186, 9.1657447, 10.6274078, 9.9204369 and 10.4778293 seconds. Their mean is 9.7573328167 seconds. They were deliberately chosen cases, not a representative population sample. [Generation feasibility evidence, 132–196][R47]

Applying those selected minimum/mean/maximum times to all 47,008 representatives gives **116.69 / 127.41 / 138.77 serial calculation hours**. These are extrapolations, not confidence intervals or upper bounds, and omit generation coordination, persistence, independent verification and recovery. Earlier PE3 clocks differ in workload boundary and execution context and should not be pooled into that average.

A useful planning equation is:

\[
T_{wall}=\frac{R\,t_{pair}}{P\eta}+T_{setup}+T_{write}+T_{validate}+T_{independent}+T_{recovery}.
\]

With the selected mean, eight workers and an **assumed**, unmeasured 75% parallel efficiency, the calculation portion is approximately 21.23 hours. Candidate-evaluator adoption could change this greatly, but no concrete full-generation completion time is currently established. A one-time offline dataset is plausible on ordinary hardware if measurement confirms the estimates; repeated online generation is not a reasonable request path.

### F.4 Storage and data layout

The exact source encoding is `52 + manifest length + 12R` bytes. [Source format][R57]

| Representation | Calculated size | Interpretation |
|---|---:|---|
| W/T integers only | 376,064 bytes | 8 bytes per canonical representative |
| Four-card key plus W/T records | 564,096 bytes | 12 bytes per record |
| Complete encoded source | 564,324–564,504 bytes | About 0.54 MiB including the bounded manifest |
| Derived f64 value per legal ordered pair | 12,994,800 bytes | About 12.39 MiB |
| Rectangular 1326×1326 f64 array | 14,066,208 bytes | About 13.41 MiB; includes invalid slots |
| Rectangular u32 mapping array | 7,033,104 bytes | About 6.71 MiB, before associated data |

These are payload/layout calculations, not measured peak RSS. Owned records, catalog structures, queues, allocator capacity and temporary validation buffers add memory. Even so, the payoff dataset is small enough that a database or distributed cache is not justified merely by its size.

A practical consumer can decode and validate once, then build an immutable ordered mapping or derived dense value array. Retain the exact canonical counts as the authoritative source and include configuration/scaling in any derived-view identity. Avoid performing 48 transformations, sorting, hashing or rational conversion for every callback in every iteration. This is a prospective design risk already recognized by the repository; no current provider was found making that mistake. [P1 consumer analysis, 417–454][R48]

### F.5 Solver consumption is a separate feasibility problem

At `D=1,624,350` compatible deals, a full general iteration is already substantial. The planned checkpoints at 100, 1,000 and 10,000 require a cumulative envelope of:

\[
(10,000+15)D=16,267,865,250
\]

compatible visits per configuration, allowing five traversals per verification checkpoint. Three representative stack configurations imply approximately **48.80 billion** compatible visits. Actual scanning also examines incompatible pairs in the rectangular loops. These are operation counts, not measured durations or proof that 10,000 iterations will meet the quality threshold. [ADR-0007:187–206][R39]

A fast equity table removes board enumeration from training; it does not remove callback validation, products, reductions or regret updates. The next useful measurements are one complete supplied-source iteration, complete independent responses, and numerical behavior on representative average profiles. Only then should the project choose larger budgets, data-layout changes or a different CFR variant.

### F.6 Consumer/server practicality

One-off canonical generation and offline restricted strategy generation can be reasonable on a consumer workstation or modest server. The data footprint is favorable; total CPU cost and convergence remain the uncertainties. A server should normally serve validated strategy lookups or bounded conditional evaluations, reserving expensive solves for shared offline jobs.

As an intentionally narrow illustration, 300 independent fixed-card matchups at the selected R2 mean would take about **48.79 minutes serially**. If every one used all 1,225 compatible opponent combinations with independent brute-force work, the arithmetic would reach about **41.50 serial days**. The current public API rejects that range workload, and real hand analysis is not equivalent to either scenario. The examples explain why caching/precomputation and capability triage matter more than merely launching 300 threads.

No cloud price or latency SLA is asserted. For future budgeting, multiply measured CPU-hours by the actual infrastructure rate and add storage/operational cost. The present evidence supports measuring a modest deployment, not prescribing paid infrastructure.

## G. Future architecture assessment

### G.1 The transition from equity to decisions

| Problem | Required output | What is additionally needed |
|---|---|---|
| Hand evaluation | Rank ordering of a realized holding | Correct card/rank semantics |
| Equity | Expected showdown share | Legal future cards and opponent holding distribution |
| Expected utility | Value of terminal outcomes | Stack accounting and a chosen utility function |
| Action evaluation | Values of available choices | Opponent policy, action tree, continuations and decision-time information |
| Strategy solving | Mutually dependent policies | An imperfect-information game, algorithm and quality evidence |
| GTO approximation | A scoped approximation to equilibrium | Explicit game abstraction and applicable error/quality criteria |
| Tournament analysis | Decision value under tournament objectives | Payouts, stack distribution, bounties and other relevant context |

The repository does not generally confuse these problems. Its documentation explicitly warns against treating equity as strategic EV and restricted HU research as full tournament GTO. The difficult transition is constructing and validating the behavioral/game model around the equity calculation, not merely improving the evaluator. [PRD principles][R49]

### G.2 Which future capabilities reuse the foundation?

| Direction | Reusable foundation | Necessary new work |
|---|---|---|
| Accepted HU push/fold | Nearly all current core | Genuine source/provider, general-path verification, numerical bounds, accepted average strategy |
| Unequal-stack/ante HU | Cards, equity, blocker logic, verification principles | Explicit effective-stack/accounting model, dead money, changed terminals and applicability |
| Broader preflop choices | Evaluator, equity, ranges, parts of CFR | Limp/raise/fold/call histories, sizing choices and continuation model |
| Multiway equity | Ranking and card identities | Joint compatible ranges, split-pot winners, potentially side pots and approximation choices |
| 6/8/9-handed MTT | Lower mathematical layers | New information/action models, range assumptions, computational abstraction and quality criteria |
| Stage-aware analysis | Domain validation and result provenance | Numeric tournament context and explicit utility selection |
| ICM | W/L/T probabilities for a suitable two-player fixed matchup | Full relevant stack/payout context and utility for each resulting stack vector |
| Bounty-aware decisions | Outcome probabilities and accounting concepts | Elimination/covering conditions, bounty rules, current/future reward model and utility units |
| Postflop | Ranking and legal-card primitives | Known-board equity, posterior ranges, streets, bet sizing, future branching and solving strategy |
| Range-based decision comparison | Conditioning and fixed-policy algebra | Practical multi-combo support, declared range assumptions and applicable action model |
| Whole-tournament review | Immutable results and support-status principles | Backend contracts, triage, scheduling, persistence and usable product coverage |

Many two-player unequal-stack chip-EV spots can be reduced using effective stacks, but that reduction needs explicit accounting and applicability tests. It is not a claim that the current equal-stack `GameConfig` already supports them.

Known-board equity can be much cheaper than preflop: with two exact hands and a known flop, there are `C(45,2)=990` turn/river completions; on a known turn, 44 river cards remain. Nevertheless, full postflop decision solving is harder because ranges and action continuations branch. A cheap equity query does not make a full postflop solver cheap.

For three known private hands, a fixed all-in equity calculation has `C(46,5)=1,370,754` boards. In contrast, the complete ordered three-hand distribution has `C(52,2)C(50,2)C(48,2)=1,832,266,800` private deals, and enumerating every board for every such deal would exceed `2.51×10^15` combinations before strategic branching. This derived comparison illustrates where combinatorial growth occurs.

### G.3 Multiplayer and tournament utility change the mathematical problem

Adding seats to the existing two-component arrays is insufficient. More players create additional action histories, conditional ranges, pot eligibility and multiway ties. The familiar two-player zero-sum convergence guarantees do not transfer automatically. Pluribus is useful primary evidence that strong multiplayer play is achievable using substantially different computational techniques and empirical evaluation; its paper explicitly distinguishes that achievement from a general multiplayer equilibrium guarantee. [Brown and Sandholm][X02]

ICM is a model of monetary tournament equity from stack shares and payouts. Its nonlinearity matters: evaluate the possible resulting stack vectors, not merely the expected stack. An illustrative decision utility is:

\[
EV_i(a)=\sum_o P(o\mid a)\,V_i(\mathbf{s}^{\,o},\mathbf{payouts})
-V_i(\mathbf{s}^{\,before},\mathbf{payouts}).
\]

This generally differs from applying `V` to the expected stack vector. Two active players can change the tournament equity of inactive players, so the active two-player monetary-utility problem need not be zero-sum even if total prize money is fixed. Primary ICM analysis explicitly studies such effects. [Gilbert][X03]

For a fixed two-player all-in with known full context, the existing exact W/L/T probabilities may be reused to weight the appropriate three outcome stack vectors, provided the legal-card distribution remains the same. Additional known dead cards, a known board or a materially changed conditioned card distribution require corresponding probabilities. The current scalar `S(W-L)/N` cannot simply be relabelled as money EV. Multiway side pots and bounty outcomes require richer outcome accounting. This is a targeted model extension, not a reason to discard the evaluator or exact-count foundation.

An early/middle/bubble/ITM/final-table label alone is inadequate. Needed facts may include players remaining, payout structure, stack distribution, blind/ante rules, bounty amounts and elimination conditions. Hand histories may not contain the whole-field information. The engine should either request it, disclose a documented approximation, or return insufficient context. It should not manufacture ICM precision from a stage name.

### G.4 Batch analysis of approximately 300 hands

**Ownership:** the backend should parse/reconstruct and prepare decision-time snapshots; Rust should classify mathematical support, required context, likely work and applicable reusable models. The backend should own job admission, user quotas, durable status, cancellation requests and persistence. This separates domain triage from application scheduling without duplicating poker logic in the web layer.

**Independence:** decisions can usually be computed concurrently after their inputs, range assumptions and tournament snapshots are frozen. They are not automatically independent if an opponent model is being updated chronologically, if the analysis consumes the outcome of an earlier simulation, or if an optimizer intentionally shares mutable learning state. For retrospective coaching, later cards/actions must not leak into the earlier decision model. A frozen tournament-context reference can be shared read-only.

**Execution units:** schedule decisions or substantial independent calculations, not one OS thread for every hand and not a new full solve for every imported decision. First reject unsupported/missing-context cases and deduplicate identical model requests. A lookup-based case may need almost no CPU; a range calculation or offline solve can be expensive.

**Caching:** distinguish exact payoff reuse from strategic-result reuse. Payoff keys need card/board/dead-card identity and algorithm/source version. Strategy keys additionally need game/action tree, stack and blind/ante configuration, utility model, range/model identity and relevant tournament context. Exact normalized keys are preferable to unvalidated nearest-stack interpolation. Preserve original range weights when canonicalizing individual payoff lookups.

**Resources:** one explicitly sized CPU pool should serve bounded queues. Cap active jobs globally and per user, limit per-job memory/work, and expose backpressure when the queue is full. Avoid one full-size pool per request and avoid nested hand/board/solver parallelism until measurement justifies it. Share immutable payoff data instead of rebuilding or copying it for each task.

**Cancellation and progress:** the existing equity cancellation flag is a useful primitive. Extend cancellation/deadline checks to job admission, decision boundaries and meaningful solver checkpoints. A timed-out request must not be marked complete; partial results may be retained only with explicit per-decision completion states. Report progress as completed/unsupported/failed decisions and work stages, since “50% of hands” is not necessarily “50% of CPU work.” Store stable input indices so output order is deterministic even when completion order is not.

**Floating-point determinism:** parallel integer board counts are straightforward if partitions are disjoint and merges are checked. Parallel CFR/reduction order can change floating-point rounding and the subsequent trajectory. Start with fixed partitions and deterministic merges, record the algorithm/configuration, and choose whether reproducibility means identical bits or a validated numerical tolerance. Do not claim a seed alone establishes accuracy.

### G.5 Rayon, standard threads and Tokio

| Technology | Appropriate role | Constraint |
|---|---|---|
| Standard scoped threads | A small fixed generator or stable worker pool | More explicit scheduling/error aggregation code |
| Rayon | CPU-bound independent matchups or decision batches | Use an explicitly sized shared pool and bounded application admission |
| Tokio | Network, queue and storage coordination if an async service is introduced | Do not perform long CPU loops directly on async worker tasks |

Rayon provides configurable thread pools and a fixed maximum thread count. Tokio's documentation warns that `spawn_blocking` has a large default thread ceiling and that running tasks cannot be aborted by calling `abort`; CPU work still needs admission limits and cooperative cancellation. These support a bounded CPU executor alongside, rather than inside, the I/O execution path. [Rayon documentation][X04] · [Tokio documentation][X05]

For the present repository, neither dependency needs to be added merely because parallel execution is possible. First measure the sequential consumer path. When full generation is justified, representative-level parallelism is a natural coarse unit. For the future 300-hand service, one common pool and explicit job controls are more useful than multiple independent concurrency mechanisms.

## H. Testing and engineering maturity assessment

### H.1 Strengths

The testing strategy is stronger than a typical early prototype in several material ways:

1. The mandatory five-card census uses independent combinatorial totals across the full five-card domain.
2. The reference evaluator uses a different implementation structure, and the independent equity helper uses combinatorial unranking rather than the production board iterator.
3. Literal CFR step fixtures check signs, reach factors, timing and averages; they can detect errors that broad normalization tests miss.
4. Game-state and solver publication are tested for atomicity: a failed operation does not expose a half-updated result.
5. Blockers, tiny positive mass, unreachable observations, malformed counts, source corruption, orientation reversal and invalid identities receive explicit attention.
6. Research results, synthetic provenance, exact counts, runtime budgets and unsupported outcomes are not collapsed into a single “success” flag.
7. CI pins the compiler and checkout action, runs on two existing platforms, and includes mathematical coverage alongside lint/format/compilation checks. [R42] [R43] [R44] [R45]

These choices should be preserved. Deterministic property-style and metamorphic tests already provide value; installing a property-testing framework is not necessary merely to use that label.

### H.2 Highest-value remaining verification

The immediate test gaps are specific:

| Gap | Proportionate next verification |
|---|---|
| AUD-01 valid profile interoperability | Ordinary non-dyadic probabilities and actual retained average profiles through the general verifier |
| AUD-02 complete general path | One nonconstant synthetic model, complete SB/BB responses, independent terminal re-evaluation and shared identity |
| AUD-04 learned Kuhn quality | Independent unilateral improvements on the already produced final average |
| AUD-05 candidate activation | Existing independent oracle on a stratified sample, then paired complete-matchup W/L/T agreement and measured runtime |
| Genuine data/solver acceptance | Reproducible source generation, independent selected full outcomes, immutable source binding, quality/error report at predefined checkpoints |
| Product applicability | Cross-repository normalized-context fixtures, explicit unsupported cases and information-leakage tests |

The two general verification implementations reuse legitimate low-level mathematics; that reuse is not inherently a flaw. Independence needs to be strongest at the part being checked. Comparing a CFR traversal to separately derived terminal algebra is useful. Comparing two wrappers around the same traversal is not. Hash equality verifies identity, not the truth of the underlying counts. The current source explicitly documents the latter boundary.

### H.3 What current CI proves

CI #84 provides fresh evidence that the same source tree passes its selected ordinary suite and tooling gates on Windows and Ubuntu. It does not prove all future inputs work, that an ignored benchmark ran, or that a real poker equilibrium was generated. The archived full oracle and pilot evidence remain historical computations on identified revisions. Changes to the evaluator/equity/provider path should receive renewed targeted evidence at that boundary.

The exact ordinary command executed by the retrieved workflow was:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source
```

The workflow also executed `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo check --all-targets --locked`. These commands are reported as **retrieved CI execution**, not local audit execution. The local environment lacked the Rust toolchain.

### H.4 Governance proportionality

The phase sequence—foundation, exact mathematics, game accounting, toy solver, HU solver, independent verification—is coherent. Predeclared quality criteria are valuable. The accepted primary criterion is exploitability at most 0.01 BB per initial hand with a justified total uncertainty ceiling of 0.001 BB; the stretch values are 0.001 and 0.0001. These are engineering acceptance targets for the declared model, not universal standards or achieved measurements. [ADR-0007 approval record, 9–23][R39]

The process should now distinguish three practical categories:

| Work category | Recommended governance |
|---|---|
| Ordinary reversible development checks | Permit routine lint, formatting, focused tests and narrow correction/recheck within the authorized task |
| Costly mathematical experiments | Approve a concrete finite workload, practical CPU/time/storage limits, acceptance criteria and evidence fields |
| Wider product scope or production promotion | Require explicit model/applicability approval and independent quality evidence |

Maintain one source revision, model identity, input manifest and compact machine-readable result record for an experiment. Retain failure counters and causes. Avoid making every hash start or formatting invocation a separate approval event. The 14 PE6 review reports span 11,141 lines, including 5,278 lines in four P2.4 pilot reports; this is an observed documentation volume, not a measured labor cost. It strengthens the case for a concise current-state index and reusable evidence format, particularly given the concrete controller failures.

The absence of formal GitHub reviews/comments in the retrieved PR metadata does not negate recorded off-platform reviews. It does mean that their full reasoning and independence cannot be assessed from GitHub alone. Labels such as “0/0/0 findings” should be interpreted as scoped historical review results, not proof that later integration cannot reveal a defect.

## I. Prioritized recommendations

### Must address before the next genuine solver-acceptance attempt

1. **Resolve AUD-01.** Preserve both action probabilities or account explicitly for conversion error. Verify ordinary learned profiles through the general path.
2. **Close general-path coverage.** Execute a complete nonconstant synthetic baseline, both legal best responses and their independent terminal checks before spending real-equity generation effort on an acceptance run.
3. **Bind one immutable genuine source.** Establish what was generated, how counts were independently checked, and which exact source all training/verification phases consumed.
4. **Measure the full consumer path and derive numerical uncertainty.** A dataset and a fast ranker do not establish feasible CFR or certified exploitability.
5. **Reconcile the current checkpoint.** Keep the source of truth usable without reconstructing historical approvals from many contradictory documents.

These recommendations do not imply stopping unrelated safe work. They are prerequisites for claiming genuine solver acceptance; evaluator experiments and read-only product-coverage discovery can proceed in parallel within their existing scope.

### Address during upcoming phases

- Extend the existing learned-Kuhn trajectory test with a best-response check, avoiding a second training trajectory.
- Complete the independently checked, paired full-equity candidate experiment before production activation.
- Replace test-specific ceilings with explicit supported runtime limits when broader execution becomes feasible.
- Generate the small canonical source through a bounded, resumable worker/writer path, retaining exact counts and orientation checks.
- Measure imported decision families now; define the first useful supported family and versioned context/result contract.
- Keep CPU scheduling bounded, share immutable data, and expose cancellation and meaningful per-decision progress before multi-user batch operation.
- Persist machine-readable failure counters, triggering values, source/model identity and completion status.

### Defer until justified

- General 6/8/9-handed equilibrium solving, unrestricted postflop trees and universal tournament coverage.
- Broad generic game/solver frameworks before a second concrete model needs them.
- Databases, distributed caches, microservices or GPU work merely to hold a sub-megabyte canonical source.
- Nested parallelism, relaxed deterministic reductions or automatic high worker counts.
- Adding Tokio to the mathematical core, replacing vanilla CFR before measuring its actual bottleneck, or insisting on exhaustive seven-card testing regardless of the chosen verification evidence.
- More elaborate execution-attestation infrastructure when a clear source manifest and reproducible generation already meet the practical requirement.

### Preserve without architectural change

- The transport-independent single Rust library and frontend/backend/engine ownership boundary.
- Exact card identities, blocker semantics, integer W/L/T counts and complete-only publication.
- The slow evaluator and structurally independent oracle, including the mandatory five-card census.
- Public/private information separation and simultaneous CFR publication.
- Explicit unsupported/insufficient-context outcomes and meaningful typed errors.
- The distinction between source integrity, genuine provenance, numerical accuracy and production approval.
- Honest retention of failed historical experiments and predeclared quality criteria.

## J. Proposed next three major milestones

### Milestone 1 — Make verification composable and establish end-to-end computation costs

**Objective:** ensure the existing components accept realistic profiles and establish the actual benefit of the fast evaluator.

**Work:** repair the probability representation boundary; add a Kuhn best-response quality check; complete a nonconstant synthetic general verification case; perform independent candidate ranking checks and the separately approved paired complete-matchup experiment; refresh the current capability/checkpoint index. In parallel, inspect a representative set of normalized imported decisions without changing the application.

**Acceptance:** ordinary valid profiles can be independently evaluated without silently dropping probability; both general best responses agree with independent terminal values; the learned Kuhn average has a measured unilateral-improvement bound; candidate full W/L/T counts agree on the declared cases; actual end-to-end timing and error behavior are reported. If the candidate fails, retain the existing evaluator and revise the optimization rather than weakening correctness.

**Dependencies:** existing code and independent oracle. No complete genuine table, service framework or multiway solver is required.

### Milestone 2 — Produce one accepted genuine restricted HU result

**Objective:** close the engineering-MVP gap with real payoff data and meaningful strategy-quality evidence.

**Work:** generate and validate the complete canonical source under a practical bounded plan; retain exact data and build a measured immutable lookup/derived payoff view; measure full traversal and verification; configure supported run limits; compute a cumulative average-policy trajectory at the predeclared checkpoints; evaluate both best responses with justified numerical uncertainty.

**Acceptance:** complete coverage and consistent source identity; selected independent full-outcome comparisons; no activation of a malformed/synthetic source as genuine; a reproducible real-poker average-policy result; separately reported generation and training costs; an honest pass/fail/inconclusive classification against the accepted quality contract. Start with one approved representative configuration to de-risk the pipeline, then complete the remaining configurations required for formal engineering-MVP acceptance. The audit does not replace those accepted requirements.

**Dependencies:** Milestone 1's interoperable verifier and complete-path evidence. Practical generator concurrency follows measured need; a new deployment topology does not.

### Milestone 3 — Deliver one useful supported tournament decision workflow

**Objective:** connect the foundation to player value without claiming universal MTT solving.

**Work:** select the family identified by actual coverage analysis; define its game/range/utility assumptions and required context; extend the model only as necessary; return versioned action values, supported recommendations, limitations and provenance; integrate with normalized application snapshots and the Hand Replayer. Use validated strategy lookup or bounded evaluation where appropriate. Add bounded batch scheduling and stable result ordering.

**Acceptance:** real imported examples work through the application boundary; unsupported and insufficient-context cases remain explicit; actual decision-time information is respected; results are reproducible; performance is measured on a declared workload; no unvalidated mapping from equal-stack no-ante HU to different tournament rules. Report observed coverage rather than inventing a target percentage in advance.

**Dependencies:** a validated analytical method applicable to the selected family. This might use the accepted HU foundation, a targeted extension, or a separately validated reference approach. A full three-player solver should not become a prerequisite unless the selected product family requires it.

## K. Final verdict and direct assessment

**Verdict: Continue with targeted architectural corrections.**

The evidence does not justify abandoning Rust, rewriting the core, or treating the current product as mathematically unsound. It does justify correcting a concrete probability interface, closing missing full-path verification, measuring generation and solver consumption separately, simplifying development controls, and validating product applicability earlier.

| Requested question | Independent answer |
|---|---|
| 1. Is the technical direction fundamentally sound? | **Yes, within the declared restricted model.** Exact outcomes, legal information, independent value/BR checks and offline reuse are sound foundations. Genuine solver acceptance is incomplete. |
| 2. Is the architecture appropriate for the intended product? | **The logical boundaries are appropriate.** The implemented game/solver is intentionally narrower than the final product and should remain a reusable component rather than a forced universal model. |
| 3. Reusable foundation or overinvestment in infrastructure? | **Both are present.** The mathematical foundation is reusable; parts of the execution/approval/evidence machinery are disproportionate and have concrete operational failures. |
| 4. Fundamental mathematical/computational mistakes? | **No fundamental card/equity/CFR-sign/reach mistake was demonstrated.** The probability adapter has a concrete composability defect; value-only Kuhn acceptance is insufficient. General tournament guarantees remain unestablished. |
| 5. Decisions to reconsider now? | Probability representation across modules; research constants inside public runtime APIs; late product-coverage discovery; per-command approval accounting. Preserve exact payoff representation and module boundaries. |
| 6. Is the roadmap realistic? | **As a staged research roadmap, broadly yes. As a predictable path to broad MTT coverage, not yet.** Scope, data availability, runtime and useful coverage still need measurement. |
| 7. Is optimization targeting irrelevant work? | **The direct evaluator targets a real bottleneck.** Broad infrastructure expansion and microscopic process accounting are less clearly valuable. After rank optimization, measure solver traversal and product request costs. |
| 8. Three greatest risks? | **(i)** genuine solver feasibility/quality remains unproved; **(ii)** realistic profile/data interfaces fail or lack end-to-end evidence; **(iii)** restricted research succeeds while useful tournament applicability remains too narrow. |
| 9. Three strongest decisions? | **(i)** exact identities/counts and complete-only publication; **(ii)** strict legal-information and utility separation; **(iii)** modular mathematics with independent oracles/response checks and truthful research labels. |
| 10. CTO changes and preservation? | Change the integration/verification priority, simplify routine governance, measure actual coverage and end-to-end costs. Preserve the core mathematics, ownership boundaries, slow reference, census and explicit limitations. |
| 11. Simpler architecture for the same goals? | Keep one modular Rust library, one compact immutable payoff source, a simple derived lookup, a thin versioned analysis boundary and a bounded CPU execution path. Backend retains parsing/jobs/users/storage. No general framework or service proliferation is presently needed. |
| 12. Next three milestones? | **Composable verification and end-to-end costs → accepted genuine restricted HU result → one useful integrated tournament decision family.** Run applicability discovery alongside the first milestone. |

The decision is to continue building on the foundation while changing what the next evidence demonstrates: fewer isolated component claims, more complete calculations and verifications on inputs resembling the profiles and decisions the product will actually use.

## Appendix 1 — Independent-check method and limits

The audit used small standalone Python calculations, with no import of repository code. A second independent pass counted invariant two-card holdings directly. The primary pass used truncated generating functions over the cycle structure of each suit permutation:

- For suit relabeling alone, each card cycle of length `l` can be unused, assigned wholly to SB, or assigned wholly to BB. The coefficient of `x²y²` in the product of `(1+x^l+y^l)` counts fixed disjoint ordered hands.
- For relabeling plus player exchange, only even cycles can be occupied, with two alternating assignments. The coefficient of `z²` in the product of `(1+2z^(l/2))` over even cycles counts fixed deals.
- Suit cycles repeat independently over 13 ranks. Sum fixed-point counts over all 24 permutations and divide by the relevant group size.

Actual independently reproduced totals were 2,250,456 suit fixed points, 5,928 suit-plus-exchange fixed points, 93,769 suit classes, 47,008 combined classes and 247 self-reversing suit classes. This method verifies counts; it neither constructs nor checks every repository canonical mapping.

Other independently recomputed results include the 20.4896770778 benchmark ratio, the six-case 9.7573328167-second mean, 127.4090836 serial extrapolated hours, exact `-15335500/107019` sample utility, and the binary64 counterexample `0.1 != 1-(1-0.1)`. The actual standalone operations completed successfully. They are mathematical checks, not Rust unit-test results or performance measurements.

## Appendix 2 — Source citations

Repository references below are pinned to the audited commit. Where a reference covers a whole file, the relevant line ranges are stated next to the claim or finding. External sources are primary research or official library documentation. They provide theoretical/API context and are not evidence that this repository has implemented or achieved those capabilities.

| Reference | Immutable repository source |
|---|---|
| R01 | [src/cfr/mod.rs#L61-L85](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cfr/mod.rs#L61-L85) |
| R02 | [src/hu_cfr/mod.rs#L163-L183](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/mod.rs#L163-L183) |
| R03 | [src/verification/policy_value.rs#L137-L187](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/policy_value.rs#L137-L187) |
| R04 | [src/verification/best_response.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/best_response.rs) |
| R05 | [src/matchup_source.rs#L767-L862](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_source.rs#L767-L862) |
| R06 | [tests/matchup_source.rs#L99-L131](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/matchup_source.rs#L99-L131) |
| R07 | [src/hu_cfr/mod.rs#L212-L224](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/mod.rs#L212-L224) |
| R08 | [src/hu_cfr/solver.rs#L64-L132](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/solver.rs#L64-L132) |
| R09 | [src/ranges.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/ranges.rs) |
| R11 | [tests/kuhn.rs#L534-L599](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/kuhn.rs#L534-L599) |
| R12 | [src/kuhn/direct.rs#L18-L57](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/kuhn/direct.rs#L18-L57) |
| R13 | [src/evaluator.rs#L1-L86](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator.rs#L1-L86) |
| R14 | [src/equity.rs#L278-L336](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L278-L336) |
| R15 | [src/evaluator/direct_seven/tests.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator/direct_seven/tests.rs) |
| R16 | [docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L490-L543](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L490-L543) |
| R17 | [docs/plans/implementation-roadmap.md#L83-L102](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/plans/implementation-roadmap.md#L83-L102) |
| R18 | [AGENTS.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/AGENTS.md) |
| R19 | [README.md#L3-L84](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/README.md#L3-L84) |
| R20 | [scripts/pe6-4-p2-4-r2-pilot.ps1#L70-L76](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-r2-pilot.ps1#L70-L76) |
| R21 | [scripts/pe6-4-p2-4-r2-pilot.ps1#L288-L317](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-r2-pilot.ps1#L288-L317) |
| R22 | [scripts/pe6-4-p2-4-controller.psm1](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-controller.psm1) |
| R23 | [docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md) |
| R24 | [docs/plans/implementation-roadmap.md#L564-L582](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/plans/implementation-roadmap.md#L564-L582) |
| R25 | [docs/architecture/technical-architecture.md#L279-L337](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/architecture/technical-architecture.md#L279-L337) |
| R26 | [src/matchup_symmetry.rs#L44-L132](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_symmetry.rs#L44-L132) |
| R27 | [src/matchup_outcomes.rs#L64-L166](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_outcomes.rs#L64-L166) |
| R28 | [src/utility.rs#L124-L225](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/utility.rs#L124-L225) |
| R29 | [src/cards.rs#L22-L157](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cards.rs#L22-L157) |
| R30 | [src/combos.rs#L14-L53](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/combos.rs#L14-L53) |
| R31 | [src/evaluator.rs#L90-L150](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator.rs#L90-L150) |
| R32 | [src/equity.rs#L231-L275](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L231-L275) |
| R33 | [src/ranges.rs#L41-L103](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/ranges.rs#L41-L103) |
| R34 | [src/chance.rs#L226-L278](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/chance.rs#L226-L278) |
| R36 | [src/hu_cfr/evaluation.rs#L102-L163](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/evaluation.rs#L102-L163) |
| R37 | [src/verification/quality.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/quality.rs) |
| R39 | [docs/decisions/ADR-0007-solver-quality-acceptance.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/decisions/ADR-0007-solver-quality-acceptance.md) |
| R41 | [docs/reviews/pe3-task5c2-full-oracle-result.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe3-task5c2-full-oracle-result.md) |
| R42 | [tests/evaluator_census.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/evaluator_census.rs) |
| R43 | [tests/support/reference_evaluator.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/support/reference_evaluator.rs) |
| R44 | [tests/support/reference_equity.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/support/reference_equity.rs) |
| R45 | [.github/workflows/ci.yml](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/.github/workflows/ci.yml) |
| R46 | [Cargo.toml](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/Cargo.toml) |
| R47 | [docs/reviews/pe6-4-p2-5-generation-feasibility.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-generation-feasibility.md) |
| R48 | [docs/reviews/pe6-4-p1-payoff-feasibility.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p1-payoff-feasibility.md) |
| R49 | [docs/PRD/poker-engine-prd.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/PRD/poker-engine-prd.md) |
| R50 | [docs/architecture/technical-architecture.md](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/architecture/technical-architecture.md) |
| R52 | [src/lib.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/lib.rs) |
| R53 | [src/hu_cfr/results.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/results.rs) |
| R55 | [src/cfr/mod.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cfr/mod.rs) |
| R56 | [src/kuhn/traversal.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/kuhn/traversal.rs) |
| R57 | [src/matchup_source.rs#L419-L502](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_source.rs#L419-L502) |
| R58 | [docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L406-L469](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L406-L469) |
| R61 | [src/evaluator/direct_seven/tests/rank_performance.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator/direct_seven/tests/rank_performance.rs) |
| R63 | [src/bin/equity-calculator.rs#L9-L25](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/bin/equity-calculator.rs#L9-L25) |
| R64 | [src/equity.rs#L41-L150](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L41-L150) |
| R65 | [src/game.rs](https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/game.rs) |

### External technical sources

- **X01:** [Zinkevich, Johanson, Bowling and Piccione (2007), Regret Minimization in Games with Incomplete Information](https://papers.nips.cc/paper_files/paper/2007/file/08d98638c6fcd194a4b1e6992063e944-Paper.pdf). Accessed 11 December 2026.
- **X02:** [Brown and Sandholm (2019), Superhuman AI for multiplayer poker](https://noambrown.com/papers/19-Science-Superhuman.pdf). Accessed 11 December 2026.
- **X03:** [Gilbert (2009), The Independent Chip Model and Risk Aversion](https://arxiv.org/abs/0911.3100). Accessed 11 December 2026.
- **X04:** [Rayon official API documentation, ThreadPoolBuilder](https://docs.rs/rayon/latest/rayon/struct.ThreadPoolBuilder.html). Accessed 11 December 2026.
- **X05:** [Tokio official API documentation, spawn_blocking](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html). Accessed 11 December 2026.

[R01]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cfr/mod.rs#L61-L85
[R02]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/mod.rs#L163-L183
[R03]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/policy_value.rs#L137-L187
[R04]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/best_response.rs
[R05]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_source.rs#L767-L862
[R06]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/matchup_source.rs#L99-L131
[R07]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/mod.rs#L212-L224
[R08]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/solver.rs#L64-L132
[R09]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/ranges.rs
[R11]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/kuhn.rs#L534-L599
[R12]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/kuhn/direct.rs#L18-L57
[R13]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator.rs#L1-L86
[R14]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L278-L336
[R15]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator/direct_seven/tests.rs
[R16]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L490-L543
[R17]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/plans/implementation-roadmap.md#L83-L102
[R18]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/AGENTS.md
[R19]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/README.md#L3-L84
[R20]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-r2-pilot.ps1#L70-L76
[R21]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-r2-pilot.ps1#L288-L317
[R22]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/scripts/pe6-4-p2-4-controller.psm1
[R23]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md
[R24]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/plans/implementation-roadmap.md#L564-L582
[R25]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/architecture/technical-architecture.md#L279-L337
[R26]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_symmetry.rs#L44-L132
[R27]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_outcomes.rs#L64-L166
[R28]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/utility.rs#L124-L225
[R29]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cards.rs#L22-L157
[R30]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/combos.rs#L14-L53
[R31]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator.rs#L90-L150
[R32]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L231-L275
[R33]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/ranges.rs#L41-L103
[R34]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/chance.rs#L226-L278
[R36]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/evaluation.rs#L102-L163
[R37]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/verification/quality.rs
[R39]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/decisions/ADR-0007-solver-quality-acceptance.md
[R41]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe3-task5c2-full-oracle-result.md
[R42]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/evaluator_census.rs
[R43]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/support/reference_evaluator.rs
[R44]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/tests/support/reference_equity.rs
[R45]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/.github/workflows/ci.yml
[R46]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/Cargo.toml
[R47]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-generation-feasibility.md
[R48]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p1-payoff-feasibility.md
[R49]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/PRD/poker-engine-prd.md
[R50]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/architecture/technical-architecture.md
[R52]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/lib.rs
[R53]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/hu_cfr/results.rs
[R55]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/cfr/mod.rs
[R56]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/kuhn/traversal.rs
[R57]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/matchup_source.rs#L419-L502
[R58]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/docs/reviews/pe6-4-p2-5-b1-rank-performance.md#L406-L469
[R61]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/evaluator/direct_seven/tests/rank_performance.rs
[R63]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/bin/equity-calculator.rs#L9-L25
[R64]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/equity.rs#L41-L150
[R65]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/752366b2f5c8f1ab654d55c546a4630e4c94d3af/src/game.rs
[X01]: https://papers.nips.cc/paper_files/paper/2007/file/08d98638c6fcd194a4b1e6992063e944-Paper.pdf
[X02]: https://noambrown.com/papers/19-Science-Superhuman.pdf
[X03]: https://arxiv.org/abs/0911.3100
[X04]: https://docs.rs/rayon/latest/rayon/struct.ThreadPoolBuilder.html
[X05]: https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html

## Appendix 3 — Retrieved file inventory

The following is the complete tracked inventory obtained at the audited revision. Inclusion means the file was retrieved, not that every historical transcript or retired supervisor received the same depth of review. Substantive review coverage and limitations are described in section B.3.

```text
.github/workflows/ci.yml
.gitignore
AGENTS.md
Cargo.lock
Cargo.toml
README.md
docs/PRD/poker-engine-prd.md
docs/architecture/technical-architecture.md
docs/decisions/ADR-0001-rust-foundation.md
docs/decisions/ADR-0002-card-representation.md
docs/decisions/ADR-0003-hand-evaluator.md
docs/decisions/ADR-0004-equity-semantics.md
docs/decisions/ADR-0005-heads-up-push-fold-game.md
docs/decisions/ADR-0006-vanilla-cfr-mathematical-contract.md
docs/decisions/ADR-0007-solver-quality-acceptance.md
docs/decisions/ADR-0008-genuine-payoff-source.md
docs/decisions/README.md
docs/plans/implementation-roadmap.md
docs/plans/pe0-b-bootstrap-plan.md
docs/plans/pe1-cards-combinations-plan.md
docs/plans/pe2-evaluator-plan.md
docs/plans/pe3-equity-plan.md
docs/reviews/2026-12-03-architecture-audit.md
docs/reviews/pe0-b-task1-evidence.md
docs/reviews/pe0-b-task2-evidence.md
docs/reviews/pe0-d-design-validation.md
docs/reviews/pe1-task1-evidence.md
docs/reviews/pe1-task2-evidence.md
docs/reviews/pe1-task3-evidence.md
docs/reviews/pe1-task4-evidence.md
docs/reviews/pe2-final-acceptance.md
docs/reviews/pe2-task1-evidence.md
docs/reviews/pe2-task2-evidence.md
docs/reviews/pe2-task3-evidence.md
docs/reviews/pe3-acceptance-preparation.md
docs/reviews/pe3-final-acceptance.md
docs/reviews/pe3-operational-acceptance-decisions.md
docs/reviews/pe3-owner-decisions-and-security-update.md
docs/reviews/pe3-task1-evidence.md
docs/reviews/pe3-task2a-evidence.md
docs/reviews/pe3-task2b-evidence.md
docs/reviews/pe3-task2c-first-full-equity.md
docs/reviews/pe3-task2c-git-preflight-correction.md
docs/reviews/pe3-task2c-second-attempt.md
docs/reviews/pe3-task3a-evidence.md
docs/reviews/pe3-task3b-evidence.md
docs/reviews/pe3-task4a-performance-strategy.md
docs/reviews/pe3-task4b1-harness-evidence.md
docs/reviews/pe3-task4b2-a1-evidence.md
docs/reviews/pe3-task4b2-a2-evidence.md
docs/reviews/pe3-task4b2-b1-evidence.md
docs/reviews/pe3-task4b2-c1-evidence.md
docs/reviews/pe3-task5a-oracle-preparation.md
docs/reviews/pe3-task5b1-harness-evidence.md
docs/reviews/pe3-task5b2-reference-calibration.md
docs/reviews/pe3-task5c1-full-oracle-harness.md
docs/reviews/pe3-task5c2-full-oracle-result.md
docs/reviews/pe3-task5e1-ready-hardening.md
docs/reviews/pe3-task5e2-reversed-b-preparation.md
docs/reviews/pe3-task5e3-reversed-b-result.md
docs/reviews/pe3-task5f1-public-range-harness.md
docs/reviews/pe3-task5f2-public-range-result.md
docs/reviews/pe6-1-independent-policy-value.md
docs/reviews/pe6-2-best-response.md
docs/reviews/pe6-3-quality-metrics.md
docs/reviews/pe6-4-p1-payoff-feasibility.md
docs/reviews/pe6-4-p2-1-canonical-matchup-mapping.md
docs/reviews/pe6-4-p2-2-exact-outcome-representation.md
docs/reviews/pe6-4-p2-3-source-integrity.md
docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md
docs/reviews/pe6-4-p2-4-r1-controller-correction.md
docs/reviews/pe6-4-p2-4-r2-fresh-genuine-pilot.md
docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md
docs/reviews/pe6-4-p2-5-a-direct-seven-card-evaluator.md
docs/reviews/pe6-4-p2-5-b1-rank-performance.md
docs/reviews/pe6-4-p2-5-generation-feasibility.md
docs/specifications/mathematical-specification.md
examples/pe6_4_p2_4_validate.rs
rust-toolchain.toml
scripts/pe6-4-p2-4-controller-tests.ps1
scripts/pe6-4-p2-4-controller.psm1
scripts/pe6-4-p2-4-pilot.ps1
scripts/pe6-4-p2-4-r2-controller-tests.ps1
scripts/pe6-4-p2-4-r2-pilot.ps1
src/bin/equity-calculator.rs
src/bin/equity-calculator/tests.rs
src/cards.rs
src/cfr/mod.rs
src/chance.rs
src/combos.rs
src/equity.rs
src/evaluator.rs
src/evaluator/direct_seven.rs
src/evaluator/direct_seven/tests.rs
src/evaluator/direct_seven/tests/rank_performance.rs
src/fixed_policy.rs
src/game.rs
src/game/tests.rs
src/hu_cfr/arithmetic.rs
src/hu_cfr/evaluation.rs
src/hu_cfr/mod.rs
src/hu_cfr/reference.rs
src/hu_cfr/results.rs
src/hu_cfr/solver.rs
src/information.rs
src/kuhn/arithmetic.rs
src/kuhn/direct.rs
src/kuhn/mod.rs
src/kuhn/solver.rs
src/kuhn/traversal.rs
src/lib.rs
src/matchup_outcomes.rs
src/matchup_source.rs
src/matchup_symmetry.rs
src/ranges.rs
src/utility.rs
src/utility/tests.rs
src/verification/best_response.rs
src/verification/mod.rs
src/verification/policy_value.rs
src/verification/quality.rs
tests/best_response.rs
tests/cards.rs
tests/cfr.rs
tests/chance.rs
tests/combos.rs
tests/equity.rs
tests/equity_cli.rs
tests/equity_differential.rs
tests/equity_supervised.rs
tests/evaluator.rs
tests/evaluator_census.rs
tests/evaluator_differential.rs
tests/fixed_policy.rs
tests/fixtures/pe6-4-p2-4/retained-a.json
tests/fixtures/pe6-4-p2-4/retained-helper-a.json
tests/game.rs
tests/hu_cfr.rs
tests/hu_cfr_results.rs
tests/information.rs
tests/kuhn.rs
tests/matchup_outcomes.rs
tests/matchup_source.rs
tests/matchup_symmetry.rs
tests/policy_value.rs
tests/quality.rs
tests/range_equity.rs
tests/reference_full_supervised.rs
tests/reference_supervised.rs
tests/support/pe3_reference_full_supervisor.rs
tests/support/pe3_reference_supervisor.rs
tests/support/pe3_supervisor.rs
tests/support/reference_equity.rs
tests/support/reference_evaluator.rs
tests/utility.rs
```
