# PE6.4-P2.4-R3 — Evidence reconciliation and acceptance assessment

Date: 2026-12-11 (Asia/Yerevan). Decision owner: Arthur Harutyunyan.

**PE6.4-P2.4-R3 — ACCEPTANCE ASSESSMENT READY FOR OWNER REVIEW**
Recommend **Option B, PROPOSED**, subject to external review and explicit prospective
owner approval. Original P2.4 and R2 Gate C remain **FAILED / INCOMPLETE**.
This assessment does not accept P2.4, authorize P2.5, or authorize genuine generation.

## 1. Authorization, checkpoint and governing requirements

The R3 request authorizes one documentation-only assessment, bounded original-file
digest verification, scalar arithmetic and one fresh independent review.
Its later reply **“Allow one bounded continuation within the original R3 limits”**
permits the narrowly described unfinished-check continuation after a PowerShell
review-expression error. Neither message authorizes an engine/helper/evaluator,
mapping/catalog, solver, build, test, policy exception or source/controller change.

Verified HEAD `bd36a44583a6e3cf02815d21f2122510592fb442`, branch
`feature/pe6-independent-verification`, initially clean including untracked files.
Gate B `cd1129c21b9b9b445ef636470155cd648878c50b` is an ancestor.
The latest commit changed only the R2 evidence report; protected source/controller/
Cargo/fixture/helper comparisons against Gate B were unchanged.
[PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9) is open and
unmerged at this HEAD. [CI #80](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48757727990)
was read through the GitHub connector: completed/success. Accepted ordinary
306 passed /0 failed /3 ignored is historical; no local suite ran.

Read the applicable AGENTS/README and focused requirements in the approved
[PRD](../PRD/poker-engine-prd.md) (FR-04/18, NFR-01–07/15, acceptance distinctions),
[architecture](../architecture/technical-architecture.md) (equity, independent
verification and evidence), [roadmap](../plans/implementation-roadmap.md) (PE6
gates), and [mathematical specification](../specifications/mathematical-specification.md)
(exact counts, called chip utility and model boundaries).
ADR-[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md) and
[0008](../decisions/ADR-0008-genuine-payoff-source.md) preserve separate called
utility, solver quality, complete-source integrity and genuine-provenance gates.
Older authorization/status statements in these documents remain historical;
the explicit R3 owner request controls this bounded task.

Structural expectations use accepted [P2.1](pe6-4-p2-1-canonical-matchup-mapping.md#concrete-fixtures-and-invariants);
exact count/orientation semantics use [P2.2](pe6-4-p2-2-exact-outcome-representation.md);
[P2.3](pe6-4-p2-3-source-integrity.md) establishes content integrity, not genuine
generation attestation. No mapping, source construction or production math was run.

## 2. Separate acceptance dimensions

| Dimension | R3 conclusion | Boundary |
|---|---|---|
| A — Selected mathematical pilot objectives | Satisfied by reconciled retained evidence for these six cases | Not independent full-board oracle validation of D/E/F or all matchups |
| B — Generation provenance | Credible, internally consistent association to the approved controlled pilot | Not cryptographic execution attestation or complete genuine-source certification |
| C — Original R2 operational contract | FAILED / INCOMPLETE | Processing violation, missing live counters and absent success receipts remain |
| D — Input suitability for P2.5 | Sufficient for a separately approved documentation-only feasibility assessment | No P2.5 work or P2.6 genuine generation authorized here |

Mathematical correctness of completed selected results is separable from the failed
operational experiment. This does not relabel an incomplete execution as successful.
A prospective owner decision may accept their research usefulness without changing
the original execution's criteria or historical disposition.

## 3. Execution history and lifetime accounting

| Execution | Genuine attempts | Complete boards | Operational disposition |
|---|---:|---:|---|
| Original P2.4 | 1 | 1712304 | FAILED / INCOMPLETE |
| R1 | 0 | 0 | Arithmetic/controller correction only |
| R2 Gate B | 0 | 0 | Accepted preparation |
| R2 Gate C | 6 | 10273824 | FAILED / INCOMPLETE |
| R3 | 0 | 0 | Evidence review only |
| **Lifetime** | **7** | **11986128** | No global successful-pilot claim |

The [original report](pe6-4-p2-4-genuine-equity-pilot.md),
[R1 report](pe6-4-p2-4-r1-controller-correction.md) and
[committed R2 report](pe6-4-p2-4-r2-fresh-genuine-pilot.md#22-owner-acceptance-of-gate-ab-and-concrete-gate-c-binding---2026-12-11)
remain untouched. Six genuine requested matchups produced four distinct canonical
outcomes; four is not the number of actual invocations or boards. All previous
genuine authorizations are closed; no unused/refunded/reusable slots.

## 4. Custody, identity and bounded provenance

### 4.1 Actual identity verification

Before hashing, enumerated **54 original files /730585 bytes**. The one SHA pass
computed exactly those identities; no executable was hashed or invoked.
All 24 CLI/helper stdout/stderr digests agree with their corresponding result
snapshot claims, including empty stderr. Six consumed records and six result
snapshots are available. For 49 run/plan text artifacts, full original text matches
the verbatim copy in the committed R2 report. These are text-copy comparisons;
no Markdown fence/presentation digest is substituted for a raw-file digest.

| Bound identity | R3 original-file SHA-256 |
|---|---|
| Approved plan / run attempt-set | `7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5` |
| Approved caller | `7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be` |
| Source manifest | `b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b` |
| Build-input manifest | `b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748` |
| Build binding | `d49387cb022c16d8311e1b7330ef37e1b7b596366a050d25d34dae722ad9eb9f` |
| Authoritative failure override | `a5c91b363135dcd3e11c3d28ba55b7cfa8ce7e61aca971ac55ab9e39a025daba` |
| Failed summary | `dc540872b77d22f019849374c3359e9494fd8a76143bbfb90ec5fb5feaab09e2` |

R3 verified actual retained plan bytes against the owner's approved digest and
the byte-identical run attempt-set. It also verified caller/build/manifest digests
against the actual plan. R3 did **not** rehash all 45 source inputs, 38 build inputs
or the executables; it uses retained successful ValidatePlan evidence plus unchanged
Git source/controller trees for that association. The manifests' own integrity is
newly checked; their historical source/binary verification remains retained evidence.

### 4.2 Execution association and its limits

Execution revision: `cd1129c21b9b9b445ef636470155cd648878c50b`.
Build revision: `acb0917b415ebfd9c698d3280dfe3fccda4a5109`.
Run ID: `r2-gatec-cd1129c-20261211-01`.
Audit ID: `Arthur-Harutyunyan-GateC-r2-cd1129c-20261211-01`.

The actual owner reply in this session approved the concrete plan/caller digests,
six fixed cases and process-only exception. The retained approval JSON is an audit
copy, not self-authorization. The audit ID alone grants nothing.
Accepted source delegates the fixed-card release CLI to exact enumeration once,
with a 115-second cooperative deadline; the retained build/validation records bind:

- CLI: `2c1b25ee81e871d5a2cd7d4d76c1734d258e7c8b29ec0c3e7e40993dd5a1567e`.
- Arithmetic helper: `8e93da006a41260b59927506da633b3f4a029b2249d53b2cb29e012b23be969f`.

Per-case records agree on source/binary identities, exact arguments, consumed slots
1–6, reservations 115–690 seconds, PIDs, timestamps, output text and zero exit codes.
Twelve distinct CLI/helper PIDs and nonoverlapping A–F process-pair chronology
support six independent serial invocations. A/B/C were actually enumerated, not
reconstructed instead of launched. The single caller's failure transcript agrees
with the authoritative override and failed summary.

A digest proves matching content, not that the content was genuinely generated.
Custody is an auditable project/session chain using approved source, retained build
and validation evidence, owner authorization, actual caller/tool observations and
mutually consistent raw records. It is not an externally signed, tamper-proof
execution attestation. Present-day binary hashing would not supply that missing
historical attestation, so none was added. No selected raw artifact is unavailable;
the live counters/failed sample/success receipts in section 8 remain unavailable.
R3's later raw-file checks do not retroactively complete R2's final closure.

## 5. Six-case mathematical reconciliation

All rows use **N=1712304**, denominator **3424608**. W/L/T are nonnegative integers;
W+L+T=N, opponent counts reverse W/L and preserve T, numerators are 2W+T and 2L+T,
and their sum equals the denominator.

| Case | Requested SB / BB | W | L | T | N | SB /BB equity numerators | SB equity % | Reconciliation |
|---|---|---:|---:|---:|---:|---|---:|---|
| A | As Kh / Qc Qd | 730541 | 975909 | 5854 | 1712304 | 1466936 / 1957672 | 42.835150767621 | PASS |
| B | Ac Kd / Qh Qs | 730541 | 975909 | 5854 | 1712304 | 1466936 / 1957672 | 42.835150767621 | PASS |
| C | Qc Qd / As Kh | 975909 | 730541 | 5854 | 1712304 | 1957672 / 1466936 | 57.164849232379 | PASS |
| D | As Ah / Kc Kd | 1388072 | 317694 | 6538 | 1712304 | 2782682 / 641926 | 81.255489679403 | PASS |
| E | As Ks / Qh Jh | 1069685 | 634101 | 8518 | 1712304 | 2147888 / 1276720 | 62.719236771041 | PASS |
| F | As Kh / Ah Ks | 12666 | 12666 | 1686972 | 1712304 | 1712304 / 1712304 | 50.000000000000 | PASS |

All eight percentage readouts per case meet the unchanged absolute tolerance
`1e-12` percentage points. Maximum observed discrepancy:
**7.105427357601002e-15**. This is independent scalar reconciliation of raw counts,
not a second board enumeration. A matches the retained historical counts;
fresh B equals fresh A, and fresh C reverses A. F has W=L, exact equity 1/2 and
zero called utility. D/E/F have no new independent full-board oracle verification.
Agreement of arithmetic invariants cannot establish every enumerated board winner.

## 6. Canonical association and inverse reconstruction

Accepted P2.1 structural rows agree with all six retained helpers: A/B/C use
[40,41,46,51], key 1672075; A/B Exchanged, C Preserved. D/E are Exchanged; F Preserved.
No new suit permutation, mapping construction or catalog pass was performed.

| Canonical key | Tuple | Canonical W | Canonical L | T | Orbit | Self-reversing |
|---:|---|---:|---:|---:|---:|---|
| 1672075 | [40,41,46,51] | 975909 | 730541 | 5854 | 24 | No |
| 1722473 | [44,45,50,51] | 317694 | 1388072 | 6538 | 12 | No |
| 1604442 | [36,40,45,49] | 634101 | 1069685 | 8518 | 24 | No |
| 1727759 | [44,49,45,48] | 12666 | 12666 | 1686972 | 12 | Yes |

For Exchanged, requested (W,L,T) maps to (L,W,T); Preserved keeps (W,L,T).
Applying the same exchange back recovers every original requested record exactly.
The four keys and their complete canonical counts are directly inspectable in
the helper outputs. D and F have orbit 12; only F is self-reversing.

The failed summary's **canonical_count=0 remains unchanged**. On failure,
`New-P24SummaryCandidate` selects raw `Run.attempts`, whose canonical key is in
`helper.report.key`, but counts top-level `key`. On successful per-attempt
publication, `Complete-P24Attempt` enriches copied `Run.records` with top-level
keys. The failure diagnostic therefore loses the count; it is not a canonical
mapping algorithm error or proof of a broken success-path count. Source:
[summarization](../../scripts/pe6-4-p2-4-controller.psm1#L210) and
[record enrichment](../../scripts/pe6-4-p2-4-controller.psm1#L298).

## 7. All 18 exact called-utility checks

For each configuration S=500/1000/1500, SB=50, BB=100:
`U_SB = S*(W-L)/N`, `U_BB = -U_SB`; BB units divide chip utility by 100.
Signed integer numerators and denominator, Euclidean-gcd reduced fractions,
both players' chip readouts and BB conversions reconcile against retained helper
reports. For each floating readout, the unchanged tolerance is
`32*2.2204460492503131e-16*max(1,abs(expected))`. Maximum error/tolerance ratio
is **0.03125**. Display rounding below does not replace exact fractions.

| Case | S | Exact SB numerator /N | Fully reduced SB chips | SB chips (display) | SB BB (display) | Result |
|---|---:|---|---|---:|---:|---|
| A | 500 | -122684000 / 1712304 | -7667750 / 107019 | -71.648492323793 | -0.716484923238 | PASS |
| A | 1000 | -245368000 / 1712304 | -15335500 / 107019 | -143.296984647586 | -1.432969846476 | PASS |
| A | 1500 | -368052000 / 1712304 | -7667750 / 35673 | -214.945476971379 | -2.149454769714 | PASS |
| B | 500 | -122684000 / 1712304 | -7667750 / 107019 | -71.648492323793 | -0.716484923238 | PASS |
| B | 1000 | -245368000 / 1712304 | -15335500 / 107019 | -143.296984647586 | -1.432969846476 | PASS |
| B | 1500 | -368052000 / 1712304 | -7667750 / 35673 | -214.945476971379 | -2.149454769714 | PASS |
| C | 500 | 122684000 / 1712304 | 7667750 / 107019 | 71.648492323793 | 0.716484923238 | PASS |
| C | 1000 | 245368000 / 1712304 | 15335500 / 107019 | 143.296984647586 | 1.432969846476 | PASS |
| C | 1500 | 368052000 / 1712304 | 7667750 / 35673 | 214.945476971379 | 2.149454769714 | PASS |
| D | 500 | 535189000 / 1712304 | 1423375 / 4554 | 312.554896794027 | 3.125548967940 | PASS |
| D | 1000 | 1070378000 / 1712304 | 1423375 / 2277 | 625.109793588054 | 6.251097935881 | PASS |
| D | 1500 | 1605567000 / 1712304 | 1423375 / 1518 | 937.664690382082 | 9.376646903821 | PASS |
| E | 500 | 217792000 / 1712304 | 13612000 / 107019 | 127.192367710407 | 1.271923677104 | PASS |
| E | 1000 | 435584000 / 1712304 | 27224000 / 107019 | 254.384735420813 | 2.543847354208 | PASS |
| E | 1500 | 653376000 / 1712304 | 13612000 / 35673 | 381.577103131220 | 3.815771031312 | PASS |
| F | 500 | 0 / 1712304 | 0 / 1 | 0.000000000000 | 0.000000000000 | PASS |
| F | 1000 | 0 / 1712304 | 0 / 1 | 0.000000000000 | 0.000000000000 | PASS |
| F | 1500 | 0 / 1712304 | 0 / 1 | 0.000000000000 | 0.000000000000 | PASS |

BB exact numerator and floating readouts are the opposites in every row.
F's signed-zero text represents zero. This is called-all-in chip expectation;
it is not strategic action EV, regret, exploitability, solver quality, tournament
ICM, or a production recommendation. No Rust helper or production utility API ran.

## 8. Original R2 operational acceptance matrix

Dispositions apply individually. They are not combined into an operational pass.
The actual approved R2 limits, not P1's earlier proposals, control this history.

| Criterion / original limit | Disposition | Grounding and limit of conclusion |
|---|---|---|
| Genuine attempts <=6 | VERIFIED PASS | Six consumed slots, six distinct CLI launches; all authorizations closed |
| N=1712304; fresh boards <=10273824 | VERIFIED PASS | Six complete count-conserving outputs, exactly 10273824 reported complete boards |
| Cooperative deadline 115s/case | VERIFIED PASS | Accepted source config and all internal durations <115s; no hard-kill guarantee or cancellation stress test |
| Observed CLI invocation <=120s | VERIFIED PASS | External durations 9107.6699–10733.2440ms |
| Calculation reservations <=690s | VERIFIED PASS | Consumed records reserve 115,230,345,460,575,690s |
| Overall wall <=720s | VERIFIED PASS for the failed invocation | Final failed-caller observation 79492.4992ms; no successful-final-receipt claim |
| Admission >=129s remaining | PARTIALLY VERIFIED | Accepted guard reached before each launch; per-admission clock samples not retained |
| Sampled memory <=268435456 bytes | VERIFIED PASS within sampled scope | 60 CLI samples, maximum 3985408 bytes; no full-lifetime peak/hard-cap claim |
| Each CLI/helper stream <=8192 bytes | VERIFIED PASS | Actual retained outputs within limit, all stderr empty; sampled controls are not hard output caps |
| Retained run evidence <=1048576 bytes | VERIFIED PASS for retained inventory | 40 files /189632 bytes; distinct from cumulative generated-write usage |
| Helper calls <=6; <=2s each | VERIFIED PASS | Six recorded helper launches/exits; maximum 135.8670ms |
| Transformations <=288 | VERIFIED PASS as helper-reported accounting | 48 each, six helpers; R3 constructs none |
| Utilities <=18 | VERIFIED PASS | Three per helper, all 18 independently reconciled |
| No retry/replacement/concurrency | VERIFIED PASS in retained controlled execution | One approved caller, serial A–F records and distinct process identities |
| Separate processing <=18000ms | **VERIFIED FAIL** | Actual CumulativeProcessingTimeBudget failure; failed sample itself unavailable |
| Actual live hash operations <=160 | UNVERIFIED / UNAVAILABLE | Source trace 110 is inferred, not a measured counter |
| Actual live hashed bytes <=268435456 | UNVERIFIED / UNAVAILABLE | No final live byte counter |
| Actual scalar requests <=2048 | UNVERIFIED / UNAVAILABLE | No final live scalar counter |
| Actual state updates <=24000 | UNVERIFIED / UNAVAILABLE | No final live update counter |
| Actual polls <=720 | UNVERIFIED / UNAVAILABLE | 60 CLI samples do not equal all CLI/helper polls |
| Actual cumulative generated writes <=4194304 bytes | UNVERIFIED / UNAVAILABLE | Small final inventory cannot establish cumulative attempted writes |
| Complete final source/binary/artifact closure | NOT REACHED | Failure after F publication, before post-loop FrozenSourceGate/VerifyRunEvidence |
| Final 36-artifact closure manifest | NOT REACHED | failed summary evidence_manifest=null; later R3 digests are separate |
| Successful terminal receipt | NOT REACHED | terminal.json absent |
| Successful caller receipt/final success | NOT REACHED | caller-completion.json absent; caller script_returned=false, exit1 |
| Fail-closed publication/override precedence | VERIFIED PASS for observed failure handling | failure-override.json authoritative; no pending per-case result promoted to pilot success |

The helper's measured interval includes process creation/exit observation, not a
universal runtime guarantee. Memory/stream findings are deliberately limited to
retained observations. Successful terminal/receipt absence is expected on the
failed path; it still prevents the original execution's required successful closure.

## 9. Timing reconciliation and limits

| Case | Internal ms | External CLI ms | Helper ms | CLI samples | Max sampled bytes | CLI/helper stdout bytes |
|---|---:|---:|---:|---:|---:|---|
| A | 8936.7596 | 9107.6699 | 135.8670 | 9 | 3981312 | 512 / 1257 |
| B | 9415.8186 | 9522.5866 | 118.6103 | 10 | 3981312 | 512 / 1257 |
| C | 9165.7447 | 9279.6371 | 119.5916 | 9 | 3981312 | 512 / 1254 |
| D | 10627.4078 | 10733.2440 | 124.5562 | 11 | 3981312 | 519 / 1247 |
| E | 9920.4369 | 10032.0336 | 107.1004 | 10 | 3985408 | 518 / 1258 |
| F | 10477.8293 | 10576.5633 | 115.9359 | 11 | 3981312 | 485 / 971 |

| Derived observation | Reconciled value |
|---|---:|
| Minimum internal | 8936.7596ms |
| Maximum internal | 10627.4078ms |
| Mean internal | 9757.3328166667ms |
| Median internal | 9668.12775ms |
| Total internal | 58543.9969ms |
| Total external CLI | 59251.7345ms |
| Total helpers | 721.6614ms |
| Aggregate boards/s, using summed internal time | 175488.940694 |
| Aggregate boards/s, using summed external CLI time | 173392.797472 |
| Failed caller wall observation | 79492.4992ms |
| Residual through failure: wall minus CLI minus helpers | 19519.1033ms |
| Separate historical A internal observation | 2887.8493ms |

The residual includes subsequent failure handling/persistence; it is **not** the
unavailable clock sample which triggered the 18000ms processing gate. Conservative
690s reservations are not observed elapsed time. Historical A has a different
execution context; no cause for the timing variation is inferred. No profiling,
benchmark, alternative OS/environment investigation or complete-generation cost
projection was performed. Six selected cases can inform, not certify, a future
complete-generation rate.

## 10. P1 objectives versus the later R2 contract

[P1 sections 14–15](pe6-4-p1-payoff-feasibility.md#14-proposed-staged-p2-work-and-validation)
proposed a narrow six-call pilot followed by a separate documentation-only
complete-generation feasibility decision, before any full generation.

| P1 objective | Retained evidence / R3 assessment |
|---|---|
| Genuine selected-case outcomes | Six independent complete requested enumerations with historical/equivalent/reversed/self-reversed checks |
| Canonical association/reconstruction | Four expected keys, tuples/orbits/orientations and exact forward/inverse counts |
| Exact equity/utility | Integer conservation and all 18 configurations reconcile |
| Evidence custody | Approved identities, consumed records, raw outputs and committed verbatim copies; bounded provenance limitations remain |
| Resource control | Attempts/observations retained; later R2 processing/counter/receipt contract failed |
| Limited timing observations | Separate internal/external/helper/failure clocks available; no universal throughput guarantee |
| Future complete-generation planning | Credible limited inputs for a separately authorized P2.5 document; coverage and execution feasibility remain open |

P1 proposed **30s evidence work within 720s overall**; subsequently approved R2
specified **18s processing** plus stricter counter and terminal requirements.
The former proposal never overrides the actual R2 contract. Comparing the later
19519.1033ms residual to 30s cannot turn R2 into a pass. R3 changes no threshold.

The operational failure does not reveal a W/L/T, canonical or utility discrepancy
in the completed results, and does not erase their limited timing measurements.
It invalidates an unqualified claim that the originally approved execution
contract passed. Whether this mathematical evidence satisfies a revised research
milestone disposition is a **new prospective owner decision**, not retrospective
certification or an automatic roadmap advancement.

## 11. Open engineering obligations and future gates

Existing R2 findings remain **0 Critical /2 Important /1 Minor**.

| Finding / obligation | Evidence and impact | Proposed future checkpoint | P2.5 document blocker? | P2.6 genuine-generation blocker? |
|---|---|---|---|---|
| Important 1 — processing acceptance failed | Explicit unchanged-gate exception; mathematics not contradicted; timing includes handling after failure | P2.5 must justify realistic processing budgets and a reviewed generation strategy | No, if owner adopts scoped Option B | Yes: an approved prospective execution contract must address it |
| Important 2 — live counters/trigger sample missing | No final hash/byte/scalar/update/poll/write/processing snapshot; complete operational accounting uncertified | Approved future generation design must persist counters and triggering samples on both success/failure | No for a document that preserves the gap | Yes: cannot certify bounded long-run execution with this gap |
| Minor — failed summary reports zero canonical representatives | Raw-attempt versus enriched-record projection; helper keys remain intact; no canonical algorithm failure | Correct durable generation-summary accounting in its approved design | No | Must be corrected or explicitly addressed before generation acceptance |
| Long-running consumption/interruption/resumption | Six-call failure evidence does not establish resumable 47008-representative execution | Independently reviewed P2.5 proposal, then separately approved P2.6 implementation/execution | Subject to evaluation, not completion | Yes |
| Complete provenance/coverage/retention | Only four classes, no full immutable genuine source or full-source certification | Approved generation manifest, complete coverage, retained provenance and independent review | No for feasibility assessment | Yes |
| Full-generation architecture/resource evidence | Existing PowerShell six-call caller is not established as appropriate for 47008 representatives | Evaluate options in P2.5; no replacement controller subphase preselected | No | Yes: separate bounded reviewed strategy required |

A new realistic budget must be justified prospectively; the old 18s threshold and
failed history stay unchanged. No fixes, profiling or execution are implemented
here. Do not assume that patching or reusing the six-call controller is the full-
generation solution. Product/source correctness, source integrity, generation
feasibility, solver quality and production readiness remain separate decisions.

## 12. Alternatives and recommendation — all owner decisions pending

| Option | Value | Disadvantages / when appropriate |
|---|---|---|
| A — Require fully successful operational pilot | Closes the exact original operational gate after separately approved correction and fresh execution | Repeats genuine work; may primarily test a six-call controller rather than the future generation strategy; requires new finite authority |
| B — Accept retained mathematics as input to P2.5 only | Uses complete credible selected-case evidence and measured timing without repeating calculations; preserves all failures and obligations | Does not close original operational acceptance, certify missing counters or approve generation; requires explicit prospective milestone disposition |
| C — Keep progression blocked for undermining evidence | Appropriate for a material mathematical/provenance discrepancy or insufficient custody | No such discrepancy found in this reconciliation; if one emerges, investigate the smallest affected artifact/claim, not automatically all six calculations |

**Recommend Option B (PROPOSED).** All six outcomes, canonical counts and exact
utilities reconcile; actual-file identities, controlled invocation association
and committed text custody are consistent. No material discrepancy undermines
the selected mathematical pilot objectives. Available observations are sufficient
inputs to a documentation-only feasibility assessment with explicit uncertainty.

Suggested prospective owner record, **NOT APPROVED by this assessment**:

> I accept the retained selected-case P2.4 mathematical evidence and limited timing
> observations as inputs to a separately authorized P2.5 documentation-only feasibility
> assessment. Original P2.4 and R2 operational executions remain FAILED / INCOMPLETE.
> Missing counters, failed samples and success receipts remain unavailable. The two
> Important and one Minor findings remain open obligations. P2.6 requires a newly
> approved bounded execution/evidence strategy addressing these obligations before
> genuine full generation. This is not full-source certification, solver-quality
> acceptance or production readiness.

The owner may choose A or C instead. Parent P2.4 has not been unconditionally
accepted. External ChatGPT review and explicit prospective owner acceptance remain
required. No P2.5 work begins under R3; no P2.6 generation is authorized.

## 13. Actual R3 workload ledger and verification interruption

| Resource | Actual / conservative charged use | R3 ceiling |
|---|---:|---:|
| Genuine/boards/evaluator/helper/mapping/catalog/solver/build/regression work | 0 each | 0 each |
| Original-file SHA-256 | 54 operations /730585 bytes | 96 /33554432 bytes |
| Parent historical/code/spec/request artifacts | 77 distinct selected artifacts | 128 overall |
| Interrupted scalar command | Source trace 11 completed; conservatively charged 32 | Included below |
| Explicitly approved unfinished-check continuation | 378 assertions /680.4047ms, one call | 380 assertions /5000ms |
| Parent charged assertions | 410 (32+378) | 512 overall |
| Independent review actual | 96 assertions /310.2466ms; 29 inspected artifacts including task/skill | <=96 assertions /10s reserved machine work |
| Conservative combined accounting | 506 assertions; 106 artifact inspections including overlaps/task/skill | 512 assertions /128 artifacts |
| Tracked addition | This assessment only | 1 |

Before hashing, all 54 paths/lengths were enumerated. The hash pass took365.2540ms.
The initial scalar command stopped during A's percentage-expression construction
with a PowerShell array-grouping error; no evidence mismatch was reported.
Its tool-observed interval was563.6376ms. It was not automatically retried.
The owner explicitly permitted one corrected continuation inside the original
limits. A's first 11 assertions were skipped there; no hash was repeated.
Conservative32 charging preserves failed work rather than treating a lost live
counter as zero. Continuation syntax-only inspection took228.8394ms; it ran no
assertions. Combined measured hash/interrupted/parser/continuation work:
**1838.1357ms**. Parent read/metadata work is conservatively charged25s, independent
machine verification reserved10s and final document/Git checks reserved10s:
conservative total46.8381357s <60s before review. The reviewer then measured
310.2466ms verification (499.0539ms whole command). Conservatively adding its
stopwatch interval while retaining all original time reservations gives
**47.1483823s <60s**. This deliberately double-charges review work already covered
by its reservation; it is a bound, not the actual elapsed duration. This is a
conservative accounting bound, not a
claim that those reserved intervals were measured durations. Human/agent reasoning,
authoring and waiting are not a performance benchmark. No budget reset.

No execution-policy exception was used. The continuation checks scalar reviewed
evidence with elementary integer arithmetic; it is not a production utility
implementation or Rust workload. There is no remaining automatic retry authority.

## 14. Independent R3 assessment review

One fresh read-only assessment review completed: **0 Critical /0 Important /
0 Minor assessment-accuracy findings**. It checked actual evidence, six-case
arithmetic, canonical forward/inverse counts, all18 rational utility rows, timing,
provenance limits, the operational matrix and the proposed owner decision.
It inspected29 artifacts (conservatively including task and skill), ran96 scalar
assertions in one invocation, all passed; stopwatch310.2466ms, whole command
499.0539ms. No hashes, edits, imports, genuine calculations, helper/evaluator/
mapping/catalog, solver, build or test workload. No reviewer retry occurred.

**Existing R2 operational findings remain0 Critical /2 Important /1 Minor, open.**
The clean assessment review does not resolve those findings, certify missing
runtime counters/receipts, accept P2.4 or authorize P2.5.

## 15. Selected original-file digest inventory

`run/` = `target/pe6-4-p2-4-r2/runs/r2-gatec-cd1129c-20261211-01/`.
`plan/` = `target/pe6-4-p2-4-r2/plans/r2-gatec-cd1129c-20261211-01/`.

These are the actual original-file hashes computed once in R3. Full original
captures already exist in the committed R2 record; they are not recopied here.
Hashes of the original/R1/R2 reports provide present custody identity, not newly
measured historical runtime evidence.

| Artifact | Bytes | R3 SHA-256 |
|---|---:|---|
| run/A.consumed.json | 2620 | `ca5472f16277c3ca2a20aabcd2da2fab26e2d7357da2bf0efdea711393abf3a8` |
| run/A.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/A.helper.stdout.txt | 1257 | `9c5defef68bf72f3ea6220712c62ff531ac19cc62cead691d24b99bd65ecbb49` |
| run/A.result.json | 6827 | `68d855bab5f3ba94eb22293ab649a7aaa0855fdd70d4bcaec9b335557bfa18f6` |
| run/A.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/A.stdout.txt | 512 | `827f4814d59c4d8ebef30c37c504a505b9064e544ce2016802776c3c3502b88f` |
| run/attempt-set.json | 7684 | `7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5` |
| run/B.consumed.json | 2620 | `b1df115e509f839b013667aa1e6ae039c9df3c15e28dacff56b87fbec7dc18b5` |
| run/B.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/B.helper.stdout.txt | 1257 | `1d3ae355c6dbb96070edb5db5864722f7c0c245fa165ea2050c915d811a5cb08` |
| run/B.result.json | 6828 | `60c8513eb0d23cc41c046e627daed7d4b98ffca825dc41d01917341a0910fdcc` |
| run/B.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/B.stdout.txt | 512 | `7250acdb998970176efcb61ae3f205d6136c3d10095fbb7857e42da4e3c09663` |
| run/C.consumed.json | 2620 | `ee75a47ce09073dcd4f5472eff1c62265bfb04a343d4f6d90c0a4b63c65bc2fb` |
| run/C.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/C.helper.stdout.txt | 1254 | `e141e1c79c7a87d94461d81e80283f34b521d0bef751fc5b2c770e6553e0b4ff` |
| run/C.result.json | 6809 | `b64d5d56d1f27124dcd34722778ee45f701a7ed4d4739afe6f7b3a6592a7cd33` |
| run/C.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/C.stdout.txt | 512 | `efae0a631110104313825b91b590710b3388aa19e3f04b7d8827a0cfbe932f1f` |
| run/D.consumed.json | 2620 | `1f1fadc958b2cb2e3588ef80f9cb4d91367b2e11a44db073c40f8056f21e9e0d` |
| run/D.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/D.helper.stdout.txt | 1247 | `58f127eb1686e4dd9a2f7b258bc01f65195bbd22aeb5f0402271762c54b2b871` |
| run/D.result.json | 6822 | `89705e1c6a1171551fab7e6087eeb817320eda8cdda791fbe33c9a93cc038899` |
| run/D.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/D.stdout.txt | 519 | `d02c0a6a77e5283965c1ae8ab0a18e5e07f73292d5248799d92186fb4805b83b` |
| run/E.consumed.json | 2620 | `6a2e1bbd76376185fb86091e2e38614405f0eb08f0ac995b7026b5a0feab716f` |
| run/E.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/E.helper.stdout.txt | 1258 | `eda10f78cb27c41324740628e8bd09f5244aafa22d5267979c3ae13fdf98da74` |
| run/E.result.json | 6848 | `df01d010ee0cbdbc347cb602bf45c49f01ea046168aac33f1af98609038e3071` |
| run/E.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/E.stdout.txt | 518 | `d52a03e991e81b766787f49fe7ae20a1fee482baef01a16577655b3b8b3e0c93` |
| run/F.consumed.json | 2620 | `2cde2fbb4abbf212517cfc754992894b5ed27e654726bfc5eb0437497b8276b8` |
| run/F.helper.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/F.helper.stdout.txt | 971 | `88ff9336ea66979d46b6f7a76eeb2a1b01b8ab74e2960b54528de4f0df6c9c9b` |
| run/F.result.json | 6237 | `721e60f1141ace287c9513f01c4eccf2513644a2f653741fdda584c7d891bf53` |
| run/F.stderr.txt | 0 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| run/F.stdout.txt | 485 | `565503c30adf38a3d0dbec3e0eaa693144100d7749aad390246fbf33290f54f8` |
| run/failure-override.json | 6268 | `a5c91b363135dcd3e11c3d28ba55b7cfa8ce7e61aca971ac55ab9e39a025daba` |
| run/report.txt | 68694 | `7447e219b33ba4235538353f51845c6f8f240a9fe8ac0d92c6f54161f734314f` |
| run/summary.failed.json | 40593 | `dc540872b77d22f019849374c3359e9494fd8a76143bbfb90ec5fb5feaab09e2` |
| plan/plan.json | 7684 | `7b2ced1370c09e85e88973748bd0c23dead3e2515d30208c8eea8514730731e5` |
| plan/caller-command.txt | 9090 | `7060e3e0d0b5aca1bbc0c3e36edb6e12bfbf1a35ceac92ca0ba9b2a2e0acd3be` |
| plan/source-manifest.json | 5576 | `b1ce24ff6080fafee3ae551dc54e29692d428bc8ceeb68aae6ffebe2eb57615b` |
| plan/build-input-manifest.json | 4602 | `b0d9a7549ef338902bdce13c628b36a8e65579e9b23a07f6ef5ab1f6ae42e748` |
| plan/build-binding.json | 2143 | `d49387cb022c16d8311e1b7330ef37e1b7b596366a050d25d34dae722ad9eb9f` |
| plan/owner-execution-approval.json | 695 | `d7187ea51099cd0d74d42fa062ada434ce28c625fd82e29de6680f7e5ed1a6f5` |
| plan/validation-result.json | 1124 | `2212d8cb07b14eeb68c9db2d97e5f27479be5766714620ad5eeee054c377b856` |
| plan/manual-identity-accounting.json | 1703 | `e86de4379445f8bda1e4e130289c43f24cc68450519fcd7c056907fa552d79a1` |
| plan/actual-caller-output-transcript.txt | 803 | `320cd8c8f723065e1d4bcb20306ef8ea3536b0030ac6ca4dcfee3c895a381d42` |
| plan/post-execution-reconciliation.json | 25125 | `1f04bed0fb473ea98f4f113fb11a345f850e722201ff79dc6e6c0b842ac977c6` |
| tests/fixtures/pe6-4-p2-4/retained-a.json | 512 | `a573ef112651c10e89507b20351175d916bf07f77664c5ce9f9d02ddcd9a9e01` |
| docs/reviews/pe6-4-p2-4-genuine-equity-pilot.md | 99196 | `c20608f3b4e42a9dbf4966ded4c6f7b661e06fdb83ef1fa530f921dd7d4b73d4` |
| docs/reviews/pe6-4-p2-4-r1-controller-correction.md | 49780 | `06cc6b8262c3e5b28ffd172c0848c8e153e573a94a6fc93d117ff402c7d3a373` |
| docs/reviews/pe6-4-p2-4-r2-fresh-genuine-pilot.md | 332920 | `1b5ea0786d5739d4e31041c8dabcbd033964ec827820f59f0ee377d6a0476b25` |

## 16. Final verification and disposition

Independent assessment review is complete. Exact reference/encoding/whitespace
and final Git checks are recorded below. Only this new assessment changes. Existing source,
scripts, fixtures, tests, specifications, approved product/ADR bodies and historical
pilot reports remain unchanged. No stage/commit/push/merge/deploy.

An initial document-format check rejected one intentional Markdown two-space
line break. That formatting was removed only in this new document; the failed
check's515.6259ms is charged within the final10s check reservation. No historical
artifact, hash or scalar pass was repeated for this formatting correction.

Final checks passed: strict UTF-8; no trailing whitespace; all17 relative reference
file targets exist; protected-path comparison and git diff --check exited0.
The complete check pass measured241.4202ms with zero new hashes. With the earlier
515.6259ms formatting check, measured final checks so far use757.0461ms of the
reserved10s. Anchor labels identify reviewed sections; target existence checks
do not claim an additional remote rendering test.

Final Git status:

```text
?? docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md
```

This is the sole changed file; existing tracked material is unchanged. No staging,
commit, push, merge, deployment or P2.5 work. Git's existing warning about the
sandbox account's inaccessible external ignore file did not change the exit0
status checks; no configuration, permission or environment investigation followed.

Final status is R3 **ACCEPTANCE ASSESSMENT READY FOR OWNER REVIEW**;
it never means R2 passed or P2.4 is accepted.
External ChatGPT review and explicit prospective owner acceptance remain required.

