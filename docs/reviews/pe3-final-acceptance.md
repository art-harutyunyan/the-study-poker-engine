# PE3 final acceptance audit and gap assessment

Audit date: 2026-12-06 (client date, Asia/Yerevan).
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Reviewed source: `11e9eb4d42a46043257543c0fdd6f9973aa26937`.

## PE3-CLI owner acceptance and developer utility - 2026-12-07

Authority: Arthur Harutyunyan's **PE3-CLI — Developer Equity Calculator** request
explicitly records final PE3 acceptance after independent review and merger of
PR #5. Accepted merge: `3ada06252ce32dd4be0e7f9766e2e20d3fecd8a4`; local `main`
contains that commit and the clean starting CLI branch points to it. The requested
`feature/pe3-equity-cli` branch was already active at preflight; it was preserved,
not overwritten/reset, and no change was made on main.

| Requirement | Dated owner disposition |
|---|---|
| 58. Owner final acceptance/phase gate | SATISFIED for scoped PE3 by Arthur's explicit acceptance and PR #5 merger. This neither authorizes PE4 nor accepts the new CLI implementation. |

With only row 58 closed, the accepted PE3 disposition is **52 satisfied,
0 partial, 0 outstanding, 4 superseded and 5 not applicable (61 total)**.
The R5 **51 satisfied / 1 outstanding / 4 superseded / 5 not applicable** snapshot
below is preserved unchanged, alongside the older historical snapshots.
D01-D04 remain accepted within their recorded scope and limitations. Approved
v1.0 documents are unchanged; their historical phase-status text is superseded
by this explicit owner record, not silently rewritten.

The owner separately authorizes a thin developer CLI following PE3 and preceding
PE4. Its manual policy permits one valid fixed-combo exact preflop HU matchup per
release invocation, using `exact_equity`, a 115-second cooperative deadline and
the existing cancellation interface. No interactive cancellation handler, hard
kill, external memory/output caps, retry, batch, parallelism or range expansion.
Debug calculation is rejected; help/validation remain usable. The owner accepts
ordinary execution without custom external supervision. This exception applies
only to the CLI, not arbitrary ranges/solvers or historical execution paths.

Calculation time measures immediately before the exact API call through successful
return, excluding setup/parsing/formatting/printing/Cargo/build time; it is not a
historical D01 clock. JSON is developer presentation, not a production contract.
One genuine Candidate B smoke run is authorized for this implementation; no JSON
rerun, other matchup, PE3-R3/R4 repeat or ignored workload is authorized.
The new CLI remains subject to independent review and owner acceptance; PE4
remains the next mathematical phase and separately unauthorized.

### PE3-CLI implementation verification

Starting baseline: accepted merge above; branch `feature/pe3-equity-cli`, clean
before implementation. Only a new binary, its private tests, an integration target,
the CI target selection and directly relevant status/usage records are changed.
The accepted library algorithms, contracts, tests/oracles, tolerances, dependencies,
approved v1.0 documents and CI platform configuration are unchanged.

Smoke attempt accounting: attempt 1 was allocated in this record before launch;
**consumed, completed successfully, attempts 1, retries 0**. Exact command:

```text
cargo run --release --bin equity-calculator -- As Kh Qc Qd
```

Executed using the existing user Cargo executable; release compilation completed
separately and Cargo confirmed the optimized target was current. Exit status 0.
Actual terminal stdout (the calculation duration is displayed to 0.001 ms):

```text
The Study - Preflop Equity Calculator

Player 1: As Kh
Player 2: Qc Qd

                    Player 1      Player 2
Win                 42.6642%      56.9939%
Loss                56.9939%      42.6642%
Tie                  0.3419%       0.3419%
Equity              42.8352%      57.1648%

Exact outcome counts:
Player 1 wins: 730541
Player 2 wins: 975909
Ties: 5854
Total boards: 1712304

Method: Exact preflop heads-up enumeration
Calculation time: 4905.183 ms
```

Independent comparison: all returned integer counts exactly match the historical
5C2 Candidate B result. Count sum is 1712304; half-tie numerators are 1466936 and
1957672 over 3424608, summing exactly to one. An independent Python rational
calculation confirms the four-decimal win/loss/tie/equity presentation, including
Player 2 reversal. Displayed equities are 42.8352% / 57.1648%, distinct from win
probabilities. This smoke result is not a performance guarantee or new D01 trial.
No second calculation, JSON calculation, alternate matchup or ignored workload ran.

Ordinary verification command (the same selection is in CI, README and AGENTS):

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
cargo build --release --locked --bin equity-calculator
git diff --check
git status --short
```

Ordinary regressions: **123 passed, 0 failed, 3 ignored**, including 12 CLI binary
unit tests and 3 actual CLI process tests; existing 108 passed remain covered.
The new parser/presentation/process behavior was verified RED then GREEN before
completion. Tests use private analytic presentation fixtures and injected failures,
not fabricated production `EquityResult` values or genuine full calculations.
Actual process checks verify help success, invalid-input stderr/nonzero/empty
stdout and debug-mode refusal. Formatting, Clippy, all-target check and optimized
binary build passed (exit 0). CI changes only add the two CLI test targets; no
platform/matrix/shell/compiler changes. Remote CI for this uncommitted diff is
not yet available. Final whitespace/scope/status checks accompany the final diff.

Additional actual release process checks (no kernel calls):

| Command suffix after `cargo run --release --bin equity-calculator --` | Exit | Observed behavior |
|---|---:|---|
| `--help` | 0 | Help, exact-card notation and cooperative-control limitations displayed. |
| `--json As Kh As Qd` | 1 | Shared-card error on stderr; no result stdout. |
| `87o Kh Qc Qd` | 1 | Card 1 malformed/abstract-notation error on stderr; no result stdout. |

All 94 local file/anchor links checked in changed Markdown resolved. R5 and earlier
assessment content remains unchanged after normalizing line endings. The working
tree contains no changes to protected source/contracts/tests/approved documents.

Bounded JSON fixture example below is **not an actual matchup result**: 1 win,
2 losses and 1 tie over 4 synthetic boards, equities 3/8 and 5/8, duration 12.345 ms.
The test asserts exact formatter bytes against this golden; Python's standard JSON
parser independently accepts it. Tests cover all 52 canonical card spellings and
unrounded numeric precision, with no genuine JSON calculation:

```json
{"method":"exact_preflop_heads_up_enumeration","player1":{"cards":["As","Kh"],"wins":1,"losses":2,"ties":1,"win_percent":25,"loss_percent":50,"tie_percent":25,"equity_percent":37.5},"player2":{"cards":["Qc","Qd"],"wins":2,"losses":1,"ties":1,"win_percent":50,"loss_percent":25,"tie_percent":25,"equity_percent":62.5},"total_boards":4,"calculation_ms":12.345}
```

Focused independent review (`pe3_cli_final_review`, fresh context, read-only)
checked the exact task, all seven tracked changes and three new files against
the production contracts and all 20 review criteria. Findings: **0 Critical,
0 Important, 0 Minor**; no declined-to-judge behaviors or required corrections.
The reviewer ran no tests/builds/calculations, independently passed `git diff --check`
and assessed the supplied execution evidence without claiming to reconstruct
process history. Final status: **PE3-CLI — READY FOR INDEPENDENT REVIEW**.
Stop for external ChatGPT review and product-owner CLI acceptance. Remote CI is
unverified for these uncommitted changes. No staging/commit/push/merge/deploy or PE4.

## PE3-R5 current-checkpoint assessment - 2026-12-07

Reviewed branch `feature/pe3-heads-up-equity`, committed baseline
`6029c26fc43b913aaf45c345587068b0aa4c3881`; clean before documentation edits.
Implementation and verification are complete **within the approved PE3 scope**:
exact preflop HU fixed-combo showdown equity and fixed-Hero blocker-conditioned
weighted ranges, public execution at most one compatible positive-weight opponent.
This is a scoped acceptance recommendation, not final owner acceptance, a solver,
strategic EV, multi-player capability, unrestricted range execution or integration.

GitHub confirmed [CI run 47861015791](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47861015791)
completed/success for this commit; jobs 146774816853 (Ubuntu) and 146774817432
(Windows) both succeeded. PR #5 is open/unmerged with matching head. These are
baseline results, not a CI pass for the final documentation edits.

### Scope, evidence types and operational decisions

Mathematical support combines accepted derivations and unchanged source, current
ordinary regressions, authored independent historical full execution, synthetic
multi-opponent aggregation, and genuine **one-opponent** public integration.
These are distinct evidence types. Independent references share Card conventions;
samples do not prove all matchups and synthetic weights do not expand real scope.

[Acceptance preparation](pe3-acceptance-preparation.md) retains the actual R3
record: Hero As Kh, Qc Qd:3.0 / As Ac:10.0 / 2c 3d:0.0; conditioning leaves
Qc Qd with probability 1.0; compatible/completed=1/1; Hero
0.42835150767620706, opponent 0.57164849232379300, differences from independent
f64 expectations 0.0, tolerance 1e-12, exit 0, one attempt/no retry. Independent
5C2 source `759cb6850b6fa20ac5fe195feca5b3236f7417f5` supplies historical
W/L/T=730541/975909/5854, N=1712304, H2/V2=1466936/1957672. They are reference
counts, not public range-result fields. No execution was repeated in R5.

[Final owner-approved D01-D04 dispositions](pe3-operational-acceptance-decisions.md#pe3-r5-final-scoped-operational-dispositions---2026-12-07)
accept D01 representative observations on their distinct clocks, D02 bounded
components with stated limitations, D03 uncached operation within ceiling one,
and revise D04 explicitly. R3 direct duration 4.669882800 s is below 20 s; the
five historical supervised durations 10.587/5.431/6.869/6.259/6.217 s are also
below 20 s on their original definition. They are not equivalent clocks or
predeclared historical performance trials. No universal latency/solver claim.

R4 actual averages: 117.400 ns per eight-parse/four-combo batch, 524.800 ns per
three-row source construction, 427.000 ns conditioning, 336.600 ns per two-call
early-return preflight batch (1000 each); 158.185 ns/board (32768 boards),
1228.824 ns/evaluation (54000 calls, nine hands). Raw output, release conditions,
20-second cooperative budgets and all counts are committed. Measured and final
source SHA-256 identities and the sole release-guard lint correction are retained;
no timing or mathematical operation changed and no measurement rerun occurred.
Small/hot inputs, prefix enumeration and check/assertion overhead prevent whole-
request attribution; no percentages or cost summation are inferred.

### D04 committed evidence read-back

One bounded read-back/content-verification exercise used `git show <ref>:<path>`
at the exact baseline, independently of working-tree edits: **37 files, 485178
bytes**. It covered five ADR/index files, the mathematical specification, all six
source modules, the eight ordinary integration-test targets, two independent
reference modules, the three acceptance records, and twelve historical reports
(Task 1, 2A, successful 2C, 3A/3B, A1/A2/B1/C1, 5C2, 5E1 and 5E3).
Git blob IDs from `git rev-parse <ref>:<path>` matched the SHA-1 of each retrieved
Git blob header plus bytes. Primary-record relative file links resolved at that
committed tree. No current working-tree edit supplied baseline evidence.

Four GitHub `fetch_file` reads at the same explicit commit returned matching local
Git blob identities:

| Committed record | Matching Git blob |
|---|---|
| pe3-final-acceptance.md | `f3b3ff999c030b90709fdaa3bf4ed9c952fbb6fc` |
| pe3-acceptance-preparation.md | `bde3af87a72bfb3ab9ff160dc590e92ee0a0824d` |
| pe3-operational-acceptance-decisions.md | `24bf3ff3b04bb94ff8fa34953a42f654c1b71117` |
| pe3-task5c2-full-oracle-result.md | `e6e5cf88a9fe487c70c83724d4393f484b6c4b69` |

Read-back confirmed actual R3/R4 output and counts, source/timing/control
identities, full B reference transcript and comparison, actual BR transcript,
repeat evidence and prior verification/review outcomes, not merely summary labels.
Relevant historical source files were retrieved at `759cb6850b6fa20ac5fe195feca5b3236f7417f5`
(reference full), `8e4d04a8cf2a6dcb92828abc442460ae3806804f` (BR),
`5b84251819c7a3f35ff49174fe6fdce45d9ad108` (public test), and
`890f8fe3c6bbfe0d946d3b5bee68fc5c44583dce` (pre-R4 equity source).
Current committed equity SHA-256 matches the retained final R4 source hash
`4A20A2A8D6980D4502C99B12A336C20E6FD27688A77849ADC03444881F6CBE1F`.
Reversing only the documented lint guard in memory reconstructs measured hash
`6FB62C4CEBE0CF43505B46A3D35C92B4213501F2B4E427EE4D582E20C4974A80`.
No program or calculation was executed for that reconstruction.

The retained committed transcripts plus source/derivations sufficiently support
scoped material acceptance claims; no such claim requires an unavailable external
file. External permits, raw logs and markers remain referenced supplemental
artifacts, with accessibility/integrity/recoverability **unverified**. D04 is
recommended satisfied under the revised repository/lifetime-retention policy,
not under the superseded mandatory external-backup policy. This exercise is not
disaster recovery or a backup restoration; no archive/backup/storage/access change
occurred. The new R5 edits remain local until a separately authorized commit.

### Current requirement-by-requirement assessment

Original IDs and meanings are preserved. The historical **48 satisfied / 6 partial /
2 outstanding / 5 not applicable**, and reconciled **50 / 5 / 1 / 5**, remain
unchanged below. Current classifications are derived per row, not copied from
those totals. SUPERSEDED means an owner-retired operational gate, **not passed**.
T01 and wrapper supplemental gates outside these 61 rows are likewise superseded,
not added as successes. Accepted future capabilities remain outside PE3.

| ID and original requirement | Current status | Evidence and classification explanation |
|---|---|---|
| 01. Accepted model and architecture/approval boundary | SATISFIED | ADR-0004 accepted semantics; approved v1.0 scope; source and explicit R3/R4 exceptions. Unchanged bounded HU model. |
| 02. Existing Card/Combo/evaluator; stdlib, streaming state | SATISFIED | Committed cards/combos/evaluator/equity source and ordinary tests; standard library and streaming boards retained. |
| 03. Exclude exactly four hole cards | SATISFIED | LegalBoards excludes the four hole cards; ordinary exclusion fixtures and historical complete runs support it. |
| 04. Independent C(48,5) derivation | SATISFIED | ADR-0004 binomial derivation plus independent choose/unranking tests: C(48,5)=1712304. |
| 05. Unique ascending legal board traversal and complete count | SATISFIED | Ordinary full board-inventory tests, deterministic production iterator and historical complete count evidence; no outcome archive. |
| 06. Seven-card ranking and ties | SATISFIED | PE2 census/differential evidence and authored full B reference; ordinary evaluator suite unchanged. |
| 07. Checked W/L/T and no integer half-tie truncation | SATISFIED | Checked private counters and half-tie fixtures; historical complete W/L/T, with no integer T/2 truncation. |
| 08. Doubled numerators and exact conservation | SATISFIED | Private result validation, ordinary synthetic counter tests and B/full-reference integers conserve H2+V2=2N. |
| 09. Boundary f64 and fixed 4EPS absolute bound | SATISFIED | ADR fixed-pair 4*EPSILON policy unchanged; counts primary, f64 division at boundary. Range tolerance remains 1e-12. |
| 10. Private complete-only result and accessors | SATISFIED | Private complete EquityResult construction and publication; ordinary incomplete/count/error tests reject false success. |
| 11. Typed overlap and deterministic validation precedence | SATISFIED | Public overlap rejection before controls; lowest shared Card regression tests and unchanged source. |
| 12. Board/count/evaluator failures retain context and causes | SATISFIED | Typed duplicate/board/evaluator/count causes preserved in source and ordinary failure fixtures. |
| 13. Explicit cancellation/absolute deadline, no unbounded default | SATISFIED | Atomic cancellation and explicit absolute Instant deadline, no Default/unbounded control; ordinary rejection tests. |
| 14. Mid-work and prepublication stop, no partial exact result | SATISFIED | Ordinary bounded mid-traversal and prepublication stop tests; cooperative checks do not guarantee forced termination. |
| 15. Approved release full-pair completion | SATISFIED | Historical approved 2C/A1/A2/B1/C1 full completions retained; no new full execution in R5. |
| 16. Actual completed asymmetric player-swap counts | SATISFIED | Changed from original OUTSTANDING; reconciled SATISFIED retained: Task 5E3 actual BR W=975909,L=730541,T=5854 exchanges B counts. |
| 17. Repeated-run count determinism | SATISFIED | A1/A2 actual repeated counts with documentation-only source delta; this establishes count repeatability, not stable timings. |
| 18. AA suit-bijection golden proof and actual counts | SATISFIED | Suit-bijection proof and actual AA counts W=L=37210,T=1637884; no prediction of T from symmetry alone. |
| 19. Independent explicit winners/ties | SATISFIED | Hand-reasoned winner/tie fixtures and PE2 goldens in ordinary tests, distinct from whole-matchup claims. |
| 20. Bounded differential outcomes, swap and suit maps | SATISFIED | Independent reference outcomes on 768 selected boards and explicit suit/swap fixtures; bounded samples only. |
| 21. Independent ranking and distinct full traversal | SATISFIED | Committed authored reference evaluator and distinct traversal/unranking; shared Card conventions disclosed, not a third-party oracle. |
| 22. At least one complete independent W/L/T comparison | SATISFIED | 5C2 retained full transcript W=730541,L=975909,T=5854,N=1712304 matches B production exactly; independent source retrievable. |
| 23. Full reference source/permit/result attestation | SATISFIED | 5C2 committed source/attempt/READY/complete result and comparison records support historical attestation. No claim of a current runtime byte-binding gate; external permit files supplemental under revised D04. |
| 24. External third-party oracle alternative | NOT APPLICABLE | Authored full-reference alternative used; no external third-party oracle certification is required or claimed. |
| 25. Validate weights before blocking | SATISFIED | WeightedRange validates source before conditioning; blocked invalid-weight regressions remain active. |
| 26. Canonical ordering, duplicate/zero/blocked rejection rules | SATISFIED | Canonical Combo ordering and duplicate identity rules; zero weights allowed in source but excluded from conditioning; ordinary tests. |
| 27. Empty/all-blocked/all-zero typed errors | SATISFIED | Empty/all-zero/all-blocked inputs return typed failures rather than fabricated zero equity; ordinary tests. |
| 28. Maximum inventory and positive-compatible counts | SATISFIED | Ordinary 1326-inventory and 1225-compatible count fixtures; not an authorization to evaluate those ranges. |
| 29. Block before max scaling and renormalize | SATISFIED | Blockers/zero weights removed before maximum scaling and normalization; rational and blocked-large-weight fixtures. |
| 30. Compensated denominator, finite checks and underflow rejection | SATISFIED | Neumaier compensation, finite checks and dynamic-range/underflow rejection; ordinary extreme-value tests; no universal relative-error claim. |
| 31. Analytic fixtures and 1e-12 numerical argument | SATISFIED | Retained analytic range fixtures and fixed 1e-12 absolute policy; no tolerance relaxation. |
| 32. Permutation/repeat/common-scale determinism | SATISFIED | Ordinary permutation, repeat-conditioning and common-rescaling tests within supported f64 dynamic range. |
| 33. Correct unequal-weight aggregation and blocking | SATISFIED | Private synthetic unequal-weight/provider fixtures establish arithmetic and blockers; not genuine multi-opponent execution. |
| 34. Finite compensated weighted products/complement | SATISFIED | Compensated weighted products and complement; finite/bounds/underflow fixtures remain active. |
| 35. Public budget ceiling one and reject before exact work | SATISFIED | Public maximum one and whole-workload rejection before exact evaluation; zero budget supported and >1 rejected. |
| 36. Whole-request deadline/cancellation, complete-only aggregate | SATISFIED | Shared absolute deadline/cancellation, before/after provider and final publication checks; bounded synthetic interruption tests. |
| 37. Preserve exact error source and opponent context | SATISFIED | Typed source chains and opponent context retained; ordinary provider/error tests; range result is not an integer census. |
| 38. Successful public real range integration | SATISFIED | Changed from PARTIALLY SATISFIED: R3 actual public range call, compatible=1/completed=1, correct conditioned fixture, independent-equity differences 0 within 1e-12. |
| 39. Multi-opponent real range execution | NOT APPLICABLE | Public ceiling one excludes genuine multi-opponent execution; synthetic aggregation remains covered by row 33. |
| 40. Supervised smoke/control failure checks before costly runs | SUPERSEDED | Owner discontinued native supervisor smoke gate; historical outcomes retained. Current cooperative mathematical controls are assessed in rows 13,14,36. |
| 41. Windows one-child Job, nonce, heartbeat, watchdog and cleanup | SUPERSEDED | Windows Job/nonce/heartbeat/watchdog/cleanup infrastructure is retired by owner directive, not passed at this checkpoint. No restoration. |
| 42. Strict production READY framing | SUPERSEDED | Historical gap was closed in 5E1, explaining reconciled 50-count; the retired READY gate is now superseded, not a current successful verification. |
| 43. Reviewed clean source identity and fail-closed metadata | SATISFIED | Current clean preflight, committed source identities, read-back and CI verified. Historical fail-closed metadata evidence retained; no current executable-byte binding or native attestation claim. |
| 44. Consumed attempts; no retry/automatic budget expansion | SATISFIED | R3 one consumed attempt/zero retries; R4 one component entry/zero measurement retries; earlier NOT STARTED stays zero; R5 invokes neither. |
| 45. Time/memory/log/monitor metrics and abort policy | SUPERSEDED | Historical external hard-time/memory/log/monitor gate superseded for the scoped owner-approved R3/R4 executions; not enforced or satisfied. No waiver for arbitrary future workloads. |
| 46. Compilation separate from experiment accounting | SATISFIED | R3/R4 records distinguish compilation, direct/kernel/supervised, test-harness and tool clocks; no compile time in component timings. |
| 47. Durable identified output/ledgers and tracked evidence | SATISFIED | Actual required transcripts, commands, identities, hashes and accounting are committed at reviewed baseline and independently read back; external ledgers supplemental under R5 D04. |
| 48. Long-term recoverable evidence ownership | SATISFIED | Changed from PARTIALLY SATISFIED: R5 owner names custody, lifetime repository retention/access and revised retrieval scope; 37 committed files and four matching GitHub blob reads verified. No backup/disaster/external recovery claim. |
| 49. Representative bounded release matchup timings | SATISFIED | Reused A1/A2/B1/C1/BR release measurements with original sources, scopes and clocks; not universal throughput. |
| 50. Measured full authored-reference feasibility | SATISFIED | Historical calibration/full authored B reference completed within its separately approved 600/660-second envelope (full 181.0299638 s kernel); not subject to the 20-second production-request criterion. |
| 51. Separate validation/board/evaluator component costs | SATISFIED | Changed from PARTIALLY SATISFIED: actual R4 four validation phases, 32768 boards, 54000 evaluator calls; source hashes and guard-only reconstruction checked. Overhead/prefix/hot-input limits disclosed. |
| 52. Real request costs versus owner latency budgets | SATISFIED | Changed from PARTIALLY SATISFIED: R3 genuine direct request 4.669882800 s and historical S observations below 20 s on distinct approved definitions; R5 owner accepts bounded D01 evidence. |
| 53. Reviewed post-measurement cache/performance decision | SATISFIED | Changed from PARTIALLY SATISFIED: R5 owner accepts uncached implementation only within existing PE3 ceiling using correctness, R3, representative durations and R4 components; no solver-scale claim. |
| 54. No unapproved cache/precompute/MC/parallelism/limit increase | SATISFIED | Source/tests/config unchanged in R5; no cache/table/Monte Carlo/parallelism/dependency or limit increase. |
| 55. Ordinary regression, fmt, lint and check gate | SATISFIED | Current ordinary regression and fmt/Clippy/check results recorded below; all three ignored entries remain unexecuted. |
| 56. Current Windows/Linux CI and PR evidence | SATISFIED | Commit-matched CI 47861015791 completed successfully on both existing platforms; PR #5 metadata confirms open, unmerged, matching head. New final-doc edits need later applicable CI. |
| 57. Separate final read-only review and disposition | SATISFIED | Fresh independent R5 review of the actual six-file diff and supporting records completed with 0 Critical, 0 Important and 0 Minor findings. External ChatGPT review of committed final changes remains a separate pending gate. |
| 58. Owner final acceptance/phase gate | OUTSTANDING | Final owner PE3 acceptance remains outstanding, alongside external ChatGPT review of committed final acceptance edits and applicable successful CI. PE4/merge not authorized. |
| 59. All ordered pairs/full matrix verification | NOT APPLICABLE | All-pairs/full matrix excluded by approved bounded roadmap; no exhaustive pairwise claim or execution. |
| 60. Partial board/dead cards/multiway/range-v-range models | NOT APPLICABLE | Partial boards, dead cards, multiway and range-v-range are explicitly outside current preflop fixed-Hero HU scope. |
| 61. CFR/pot utilities/BR/GTOpen/strategy publication | NOT APPLICABLE | Game/pot utilities, strategic EV, CFR, best response, GTOpen and strategy publication belong to later separately authorized phases. |

Final current totals after the focused independent R5 review:
**51 SATISFIED, 0 PARTIALLY SATISFIED, 1 OUTSTANDING (58),
4 SUPERSEDED (40,41,42,45), 5 NOT APPLICABLE (24,39,59,60,61)**; total 61.
No substantive mathematical/implementation blocker was identified. Row 57 closes
from the actual independent review; row 58 is not closed by documentation, tests
or this recommendation.

### Independent final review

A fresh-context reviewer (`pe3_r5_final_review`) independently read the R5 request,
applicable instructions, actual six-file diff, original/current requirement rows,
R3/R4 retained output and full-reference evidence. It checked the scoped claims,
D01-D04 dispositions, historical classifications, unchanged protected files and
final approval boundaries. Findings: **0 Critical, 0 Important, 0 Minor**; scoped
readiness supported. The reviewer ran no workload and changed no files. This is
the focused local review, not the still-required external ChatGPT review of the
committed final acceptance changes. Final administrative edits record this actual
disposition and checklist totals without changing the reviewed acceptance scope.

### Current ordinary verification

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine diff --check
git -c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine status --short
```

Ordinary regression passed, exit 0: **108 passed, 0 failed, 3 ignored**. The genuine
R3 integration, R4 component entry and historical evaluator benchmark stayed
ignored. The census and independent ordinary differential fixtures passed.
Formatting, Clippy and all-target compilation passed, exit 0. The whitespace and
scope/link checks are recorded with the final diff. No test implementation,
production source, public API, tolerance, dependency, CI configuration, approved
product document, mathematical specification or accepted ADR changed. No ignored
entry or retired execution path was invoked. New changes are confined to six
existing documentation files, all unstaged; new acceptance text is not yet committed.

### Accepted limitations and final gate

No genuine larger-range, range-v-range, partial-board/dead-card or multi-player
execution is established; no strategic action EV, decision grading, solver,
application integration, cache/table, solver-scale throughput or production SLO.
Cancellation/deadlines are cooperative; scoped R3/R4 exceptions do not enforce
external hard time/memory/output caps or authorize future experiments. Retained
native harness code is disabled historical coupling, not active infrastructure.

The focused independent review supports recommending scoped PE3 acceptance through
external ChatGPT review of the **committed final acceptance changes**, successful
applicable CI and explicit owner approval. PR #5 may then be recommended for merge;
this task does not authorize staging, commit, push, merge or PE4. Final phase
acceptance and subsequent implementation authorization remain separate decisions.

## Historical cleanup scope update - 2026-12-07

The owner discontinued T01 and Windows-specific security investigation,
executable-byte binding, artifact/directory leases and wrapper supplemental gates.
Those requirements are **superseded, not passed**. They are no longer prerequisites
to PE3 development or acceptance. Historical failures and not-started executions
remain in their original classifications; discontinued workloads are not authorized
for execution, restoration, regeneration or replacement by this cleanup.

Use the existing working Rust toolchain and development environment. Ubuntu is
only a potential future production deployment target, not a current implementation
or verification requirement. No OS/toolchain/deployment investigation, environment
changes or CI platform changes are in cleanup scope. The engine
is intended to support a future callable analysis backend alongside validated
precomputed references. This cleanup implements no interface or poker capability.
Actual bounded public-range verification remains pending. PE3 is incomplete;
current-checkpoint certification and CI results are not established by this record.
PR #5 merge and PE4 remain unauthorized.

## 1. Historical recommendation and scope

**B. CONDITIONAL — SPECIFIC ACCEPTANCE GAPS REMAIN.**

The exact kernel, blocker conditioning and bounded range aggregation have source
and regression evidence. A complete authored independent calculation agrees
exactly with production Candidate B. This is substantial evidence for the
implemented model, not universal validation of every input or owner acceptance.

The mandatory actual reversed asymmetric matchup is not recorded. Successful
execution through the public real range API is also not demonstrated. Request
latency targets, representative reuse and the final performance/cache decision
remain undecided. These gaps are not waived by this audit. No numerical mismatch
or demonstrated execution escape was found. The legacy production READY parser
also needs a documented follow-up, discussed in section 7.

This task creates only this report. It changes no source, tests, ADR, roadmap,
configuration or CI. No experiment, ignored entry, permit, authorization variable,
commit, push, merge, deployment or PE4 work was performed. All earlier individual
execution authorizations are consumed, including the first failed attempt. None
is available for reuse. Historical unchecked plan boxes describe staged approvals;
this report provided the acceptance assessment at its historical checkpoint.

## 2. Preflight and evidence inventory

Initial and resumed preflight confirmed the exact branch/source, expected origin
and clean tracked/untracked tree. Rust was `rustc 1.100.1
(20ddd0171 2026-11-25)`, Cargo 1.100.1, host `x86_64-pc-windows-msvc`;
the compiler commit is `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.
The user Cargo bin directory was added to the shell PATH. No PE3 execution
authorization variables or active equity experiment were found at preflight.
Git diagnostics used command-local
`-c safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`;
no persistent Git setting or permissions changed. Global-ignore access warnings
were nonfatal. Final status is given in section 10.

Requirements inspected: [roadmap](../plans/implementation-roadmap.md),
[PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[mathematical specification](../specifications/mathematical-specification.md)
sections 4, 9, 10 and 12, and [PE2 acceptance](pe2-final-acceptance.md).
ADR sections 1–2 accept semantics/architecture; its later sections remain the
historical proposals, with subsequent task approvals recorded in the reports.

All PE3 reports were inspected in their historical scope:

| Stage | Evidence |
|---|---|
| Architecture | [Task 1](pe3-task1-evidence.md) |
| Kernel and supervisor | [2A](pe3-task2a-evidence.md), [2B](pe3-task2b-evidence.md) |
| Initial failure, correction, successful second attempt | [2C failure](pe3-task2c-first-full-equity.md), [Git correction](pe3-task2c-git-preflight-correction.md), [2C success](pe3-task2c-second-attempt.md) |
| Range validation and aggregation | [3A](pe3-task3a-evidence.md), [3B](pe3-task3b-evidence.md) |
| Performance strategy and harness | [4A](pe3-task4a-performance-strategy.md), [4B1](pe3-task4b1-harness-evidence.md) |
| Production measurements | [A1](pe3-task4b2-a1-evidence.md), [A2](pe3-task4b2-a2-evidence.md), [B1](pe3-task4b2-b1-evidence.md), [C1](pe3-task4b2-c1-evidence.md) |
| Independent preparation/calibration | [5A](pe3-task5a-oracle-preparation.md), [5B1](pe3-task5b1-harness-evidence.md), [5B2](pe3-task5b2-reference-calibration.md) |
| Full independent harness/result | [5C1](pe3-task5c1-full-oracle-harness.md), [5C2](pe3-task5c2-full-oracle-result.md) |

Source inspected includes [equity](../../src/equity.rs),
[ranges](../../src/ranges.rs), [exports](../../src/lib.rs),
[equity tests](../../tests/equity.rs),
[range tests](../../tests/range_equity.rs),
[differential tests](../../tests/equity_differential.rs),
[production child](../../tests/equity_supervised.rs),
[production supervisor](../../tests/support/pe3_supervisor.rs),
[reference ranking](../../tests/support/reference_evaluator.rs),
[reference traversal](../../tests/support/reference_equity.rs),
[calibration](../../tests/reference_supervised.rs) and
[full reference](../../tests/reference_full_supervised.rs),
[calibration supervisor](../../tests/support/pe3_reference_supervisor.rs) and
[full supervisor](../../tests/support/pe3_reference_full_supervisor.rs).
No production dependency on the authored test oracle
was introduced. The PE2 evaluator evidence remains applicable; this phase does
not replace its census, differential checks or ranking contract.

## 3. Mathematical and API assessment

The model is preflop, two exact disjoint two-card combos, a uniform standard
52-card Hold'em deck, no other dead cards or known board. Equity is showdown
share, not chip EV, a strategy or a tournament recommendation. Removing exactly
four hole cards leaves 48, and
`48*47*46*45*44/120 = C(48,5) = 1,712,304` equally likely boards.
The hole-deal probability `1/(1326*1225)` in mathematical section 12 is a
different conditional layer and is not multiplied into fixed-pair equity.

Production `LegalBoards` uses ascending remaining-card IDs and an iterative
lexicographic index successor. Source plus board-only enumeration tests establish
legality, strict order, first/last boundaries and full count for selected
exclusions without retaining a giant set. The plan's illustrative reference to
production nested loops is not the actual implementation. Reference traversal
uses independent binomial prefix-block unranking at each ordinal, not that
successor. Mathematical coverage and executed count evidence are distinct.

Both production hands use unchanged `evaluate_best` on seven cards. Each outcome
increments one checked `u64` counter. Result construction is private and validates
`W+L+T=N`, `H2=2W+T`, `V2=2L+T`, and `H2+V2=2N=3,424,608` before publication.
Half ties are never integer-truncated. Integers are below `2^53`, so their f64
conversions are exact; division need not be. Fixed-pair floating conservation
uses the predeclared absolute bound `4*f64::EPSILON`, not an adjusted tolerance.
Synthetic all-win/loss/tie, odd-tie and invalid/overflow fixtures check arithmetic
separately from expensive execution.

`EquityControl` requires a cancellation flag and absolute deadline; there is no
default unbounded mode. Lowest-ID shared-card rejection precedes control checks.
Checks occur before each board and immediately before complete publication.
One production interval may contain both seven-card evaluations. Cancellation
and deadline errors retain completed-board context, not a partial exact result.
Board mismatch, counter invariant and contextual evaluator errors preserve typed
causes. Tests cover cheap error/control paths; successful full runs do not
independently prove every possible error path.

Swapping players proves the same legal domain and tie count with exchanged W/L
and doubled numerators. Per-board swapped fixtures and deterministic differential
samples support this. They are not a completed reversed full matchup. In
particular the production candidate allowlist has no reversed Candidate B entry.

For `Ac Ad | Ah As`, the suit permutation c↔h, d↔s exchanges players and bijects
boards. Therefore W=L and equity=1/2. It does not predict T. The completed AA
runs below provide counts as a separate evidence type. A1/A2 repeat the same
orientation; their source differences add documentation only, leaving engine and
harness unchanged. This demonstrates count repeatability, not stable timing.

## 4. Recorded executions and provenance

Every successful production/full-reference row below has N=1,712,304 and
D2=3,424,608. B/256 is explicitly a sample, not a full-equity result.

| Record | Source SHA | Hero / Villain | W / L / T | H2 / V2 | Hero / Villain equity |
|---|---|---|---|---|---|
| 2C failed | `d75cefcff2799bae32811256d327965ddb75b72b` | intended Ac Ad / Ah As | unavailable | unavailable | unavailable |
| 2C successful | `f11781d0fb81a085ab4253e572725aee903b6116` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| A1 | `a9ad0a6f6b9e68f19a7a87265e7e9a1a68fcd863` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| A2 | `1d7f85be2a4162a77dc541baf4c06a551d92e2c1` | Ac Ad / Ah As | 37,210 / 37,210 / 1,637,884 | 1,712,304 / 1,712,304 | 0.5 / 0.5 |
| B1 | `1b9b0f5f055acbe3d4d749badaf840d560c19b95` | As Kh / Qc Qd | 730,541 / 975,909 / 5,854 | 1,466,936 / 1,957,672 | 0.42835150767620706 / 0.571648492323793 |
| C1 | `941a91d06f6452c919f728fb587bb8b04e895194` | 7c 6c / Ad Kh | 720,259 / 985,515 / 6,530 | 1,447,048 / 1,977,560 | 0.4225441276782627 / 0.5774558723217372 |
| B/256 reference | `31c9f425376154de0bf3a98e14e6de99e9ebace0` | As Kh / Qc Qd | 114 / 142 / 0 (N=256) | 228 / 284 | 0.4453125 / 0.5546875 (sample only) |
| B full reference | `759cb6850b6fa20ac5fe195feca5b3236f7417f5` | As Kh / Qc Qd | 730,541 / 975,909 / 5,854 | 1,466,936 / 1,957,672 | 0.42835150767620706 / 0.571648492323793 |

The first 2C failure was `git metadata unavailable`, before the calculation
child launch according to the captured output and control flow. No equity was
produced. The initial report explicitly limits executable/source attestation;
it is not retroactively promoted to a successful run. The separately approved
Git correction normalized the native path, added command-local safe-directory
handling and bounded command diagnostics. The second attempt was separately
authorized. Modern atomic reference permits were not present in the legacy
production attempts; their consumed-attempt accounting is the historical reports
and external ledgers, not a claim that a reusable static token prevents replay.

External ledgers/output were inspected read-only. Roots are
`C:\Arthur\Repos\Poker\pe3-experiment-evidence`,
`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence` and
`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence`.
The individual reports supply directory identities, complete transcripts and
artifact manifests. Selected independently checked SHA-256 anchors:

| Record | Supervised output file SHA-256 | Attempt ledger SHA-256 |
|---|---|---|
| A1 | `e31d1f3ee98550a0ac070e628f5f2bb2d478ba2b349d3b4e31fa4c1d4acd1f54` | `a24216ec49044c5064655542145cdf2401d0a25eb6d53fca561f7928a0ca4ad2` |
| A2 | `fd9bdbac4c5d686405844d5de0e68e63b758a7ea1c978188271b216f2312d6fa` | `292ba4a9598384c0abd85bf51b1abbddfcf51f6055958204db82bec9d75de293` |
| B1 | `87c0fd608e92bcaf172c2f471b626f192756f9b8db72a6648f61c483243dc352` | `c0be4f7574c52209f2c7d67df0f39c6d5f209bb0207d1e6409e7840fc21c16e6` |
| C1 | `5926d8573c6e68e52d40a4cda709cbfed995b4399472306096905dd80dfb9832` | `950f3f1eefe7156ace199ace9601fd6c473e40ae419197c9e691d8f0c491df56` |
| B/256 | `42c898db20308547d88373290305bc42c8c8288cbcb293b7a34f3f215ea72fed` | `11b62c0a7063886ed3582504cb7b759ddb0d5fdd026da2938d6bf0336a8a0795` |
| B full | `389a33695bf27241e35ad3fa9086963a5924401fc095ff63916884b2ddd0a423` | `b1c528e504d5516a70bff6fc97c598b34913e6ee28c33377f7f9a45920055c49` |

These local artifacts and tracked reports support this audit. A hash identifies
bytes; it does not independently prove poker correctness, timestamp authenticity
or off-machine recoverability. Long-term backup/retention ownership is not
established here. The tracked 2C success report retains its earlier transcript;
it has no equivalent modern external ledger manifest.

### Independent complete-count comparison

PE2's authored reference ranks five cards with BTreeMap multiplicities, rank
bitsets/straight logic and suit checks, compares lexicographic `OracleRank`
vectors, and selects the best five-card subset by bitmask. It does not call
production `evaluate_best` or compare production `HandRank` values. Card/deck
conventions are shared deliberately. This is algorithmic independence, not a
third-party implementation or proof that no common conceptual bug is possible.

The calibration selector `lex-spread-v1` remains capped at 256. Full reference
uses `lex-full-v1`, independently unranking every ordinal `0..1,712,304` of the
48-card deck. It computes both player outcomes, checked W/L/T, completion and
canonical integer/rational fields. Historical B1 values are compared by the
parent only after validating the independently computed complete child result;
they are not used as the reference computation.

Task 5C2 attempt `c83e3eca68ca52432911624b1bd92d4f` has one exact READY record,
27 sparse progress records ending at 1,712,304, one child result and a parent
validated re-emission. It reports complete, matched=true, and exactly B1's
W/L/T/N/H2/V2. Source implies 3,424,608 reference seven-card calls and 71,916,768
five-card subset evaluations, not separately instrumented call counts.
The permit SHA-256 is
`2aa55766dfb08a7bcf8fb50104e094a16556676bf14d39a7cf4840cb0cc67668`;
the consumed marker is
`be4dd8b27f5d38a7fadf982781d890c72b830f2067563a405deeda35e51ea3f2`.
The full attempt's four retained files total 13,958 bytes. Earlier retained
production/calibration artifacts were unchanged. The audit HEAD differed from the
5C2 execution source only by adding its result report; executable source is
unchanged.

The ordinary differential suite also checks 17 independently specified boards
and 256 boards for each A/B/C, with player swaps and two suit maps. Primary
sample counts A=6/3/247, B=114/142/0, C=113/143/0 are subset observations.
Neither those tests nor the single full B comparison validate every one of
`1326*1225=1,624,350` ordered compatible pairs. There is no established external
third-party poker oracle; the approved authored full-reference alternative meets
the one-complete-comparison requirement without claiming that additional source.

## 5. Weighted ranges and numerical coverage

Source validation precedes blocking. Canonical duplicate identities fail even
when blocked, zero-weight or constructed with reversed cards. Empty input,
negative/NaN/infinite weights, all-blocked and all-zero mass have typed errors;
zero and negative zero contribute no positive mass. Entries are sorted by
canonical Combo identity and source weights are preserved. Tests cover the
1,326-combo inventory and 1,225 compatible positive combos for selected Heroes.

Conditioning excludes blocked/zero rows before selecting the maximum. Compatible
positive weights are divided by that maximum and accumulated with Neumaier
compensation. The scaled denominator lies in [1,1225]. Scaling or normalization
that erases positive mass underflows with `WeightDynamicRangeUnsupported`;
unsupported ratios are not silently discarded. Normalized probabilities must
be finite, positive and sum to one within absolute `1e-12`. No tolerance widening
or clamping is used. Subnormal relative accuracy is not promised.

Independent analytic fixtures include 2/5,3/5 and 1/5,3/10,1/2 after blocking,
permutation and repeat determinism, power-of-two scaling, extreme equal finite
weights, surviving tiny positive weights and rejected unsupported ratios. The
1,224-tiny-weight fixture checks compensation. The normal-value naive summation
bound `gamma(1224) ≈ 1.36e-13` is below `1e-12`; compensation and explicit runtime
invariant checks add protection. This is a bounded numerical argument plus
analytic fixtures, not a formal relative-error guarantee for all subnormals.
ADR's high-precision/analytic alternative is met by analytic evidence; a missing
third-party multiprecision dependency is not itself an acceptance gap.

The public range control accepts only budgets 0 or 1. Conditioning and required
positive-compatible count are checked before any exact call. Budget >1 is
rejected, as is a request needing more calls than its budget. The shared absolute
deadline and flag are not reset between calls. Results have private construction,
are complete-only normalized f64 shares, and do not invent aggregate integer
W/L/T. Exact evaluator failures retain the villain identity and nested cause.
Controls are checked before/after providers and before publication. Positive
weighted-contribution underflow and numerical invariant failures fail closed.

The private provider seam verifies unequal-weight arithmetic: 2/5 and 3/5 with
equities 4/5 and 3/10 gives 1/2 (observed 0.50000000000000011); 1/4 and 3/4 with
1 and 0 gives 1/4; a blocked positive row with surviving weights 2 and 3 and
equities 1/2 and 4/5 gives 17/25 (observed 0.68000000000000016). Synthetic failure,
deadline and late cancellation tests cover transactional aggregation.

**No recorded successful public `range_equity` execution using the real exact
provider was found.** Public tests exercise preflight rejection; successful
aggregation uses the private synthetic provider. The production delegation is
visible in source but is not an end-to-end execution result. Under the current
ceiling a successful real range has one compatible positive opponent, probability
one. Unequal multi-opponent real execution is outside the approved ceiling.

## 6. Performance and resource feasibility

Kernel time encloses the calculation. Supervised time measures child launch to
observed exit and excludes compilation/metadata preparation. It is frozen before
output-thread joins, followed by explicit reaping/cleanup. Outer Cargo duration
and rounded test-harness time are not kernel measurements.

| Record | Kernel ns (seconds) | Supervised ms | Peak child bytes | Max monitor gap ms | Raw / retained child bytes |
|---|---:|---:|---:|---:|---:|
| 2C success | unmeasured (harness rounded 3.52 s) | 3,568 | 5,718,016 | 22 | 316 / 316 |
| A1 | 10,476,974,000 (10.476974) | 10,587 | 5,259,264 | 38 | 400 / 400 |
| A2 | 5,375,362,300 (5.3753623) | 5,431 | 5,791,744 | 23 | 398 / 398 |
| B1 | 6,807,972,400 (6.8079724) | 6,869 | 5,828,608 | 22 | 427 / 427 |
| C1 | 6,194,730,300 (6.1947303) | 6,259 | 5,799,936 | 26 | 427 / 427 |
| B/256 reference | 23,940,900 (0.0239409) | 114 | 5,898,240 | 21 | 534 / 534 |
| B full reference | 181,029,963,800 (181.0299638) | 181,099 | 5,857,280 | 82 | 1,643 / 1,643 |

All successful rows record child exit 0, reaped=true, final Job active processes
0, no forced termination and no resource trigger. Production and calibration
used cooperative/hard limits 115,000/120,000 ms; full reference used
600,000/660,000 ms. All used a 512 MiB child-memory trigger, 1 MiB output limit
with 64 KiB parent diagnostic reserve, and maximum monitor gap 250 ms. Observed
values are below their envelopes. Raw/retained child bytes differ conceptually
from full external transcript files and total retained ledgers. Build artifacts
are excluded, not claimed to fit the experiment disk cap.

Full reference kernel throughput is about 9,458.68 boards/s (supervised 9,455.07).
Extrapolating its B/256 kernel linearly gives 160.13319856875 s; actual full time
is 20.89676523125 s, about 13.05%, higher. Calibration was feasibility evidence,
not a promised bound. The full run itself establishes feasibility for this one
input/environment under its separately approved budget.

Production timings vary substantially: identical A counts took roughly 1.95
times as long in A1 as A2. Machine/load snapshots do not isolate causes. The
reported Windows i7-1165G7 environment, background workload, power and scheduling
are uncontrolled; no causal attribution or general throughput SLO follows.
Only three distinct production pair identities were measured. PE2 hot evaluator
benchmarks are not full-equity or request latency measurements.

Task 4A's measure-first/defer-cache strategy remains appropriate as a
historical recommendation. D03 has since approved conditional uncached eligibility,
without supplying the missing public-path and component measurements.
Validation/enumeration/evaluator component costs, real range request latency,
representative reuse/hit rates, service latency targets, cache lookup/validation
cost, actual cache storage overhead and invalidation lifecycle are unmeasured
or undecided. No cache, global precomputation, parallelism, approximation,
batch range or limit increase is adopted. All-pairs work would visit
2,781,381,002,400 boards naively; payload arithmetic in Task 4A is not permission
or measured storage for such a computation.

## 7. Historical operational safety assessment

The Windows test supervisors provide Job membership, kill-on-close, one child,
nonce-bound IPC/heartbeat, cooperative stop, separate hard watchdog, bounded
output readers, sampled memory/log limits and final reaping/zero-active checks.
Controlled smoke/failure regression evidence is in 2B/4B1/5B1/5C1, separate from
the successful calculations. Production library controls alone are cooperative;
they do not constitute an OS memory cap or hard process deadline. Sampled stop
triggers allow detection latency and are not instantaneous physical ceilings.
Linux CI runs portable regressions, not the Windows operational implementation.

Reference calibration/full supervision adds stable external atomic consumed
markers, source/permit/attempt attestation, exact single-record READY framing,
bounded canonical result parsing, full completion/conservation validation and
rejection of malformed/duplicate protocol records. Source snapshots require the
reviewed clean checkout; the modern result reports retain source identity and
permit consumption. This audit does not generate or replay a permit.

**Legacy production parser limitation (source finding):**
`pe3_supervisor.rs` detects READY using
`text.contains(format!("PE3_READY={pid}:{nonce}"))`. It does not require a complete
unique exact line; later reference supervisors do. The trusted production child
prints the exact record only after verifying its current nonce and Job membership,
then requires a nonce-bound valid START; the parent launches its own reviewed
test executable and retains hard/resource controls. Source does not establish
that an untrusted process can supply stdout or bypass these checks. Consequently
this audit treats the discrepancy as protocol hardening/verification debt, not
an observed breach or a disproved historical count. No malformed transcript was
executed to probe it in this documentation task.

The historical parser finding was subsequently closed by Task 5E1, as recorded
in [acceptance preparation](pe3-acceptance-preparation.md). Its earlier wording
and Windows operational assessment describe the audited checkpoint only.

## 8. Historical requirement traceability matrix

Every status and action in this matrix describes the original audit checkpoint,
not a current instruction or certification. Rows 16 and 42 were later closed in
[acceptance preparation](pe3-acceptance-preparation.md); Windows supplemental
requirements are now superseded. The original 48/6/2/5 totals below and later
50/5/1/5 reconciliation are historical counts, not cleaned-checkpoint certification.

Evidence types: D=mathematical derivation; S=source inspection;
T=ordinary tests/recorded regression evidence; R=recorded supervised execution;
I=authored independent reference calculation; M=measurement;
G=live GitHub metadata/logs. A satisfied bounded requirement does not imply
universal input coverage. Status totals are mechanically checked in section 10.

| Requirement | Evidence source | Verification type | Status | Missing evidence / action |
|---|---|---|---|---|
| 01. Accepted model and architecture/approval boundary | ADR §§1–2; Task 1 | D/S | SATISFIED | Exact preflop HU only; subsequent approvals remain task-specific |
| 02. Existing Card/Combo/evaluator; stdlib, streaming state | equity.rs; PE2; Task 2A | S/T | SATISFIED | No alternate encoding, result archive or dependency |
| 03. Exclude exactly four hole cards | LegalBoards; equity tests | D/S/T | SATISFIED | Selected exclusion sets tested |
| 04. Independent C(48,5) derivation | ADR; reference choose/unranking | D/S/T | SATISFIED | N=1,712,304 |
| 05. Unique ascending legal board traversal and complete count | LegalBoards; board-only censuses | D/S/T/R | SATISFIED | Executions corroborate total; tests do not archive all boards |
| 06. Seven-card ranking and ties | PE2 acceptance; differential tests; full B | T/I/R | SATISFIED | Shared card conventions acknowledged |
| 07. Checked W/L/T and no integer half-tie truncation | equity counters; arithmetic fixtures | D/S/T/R | SATISFIED | None for bounded contract |
| 08. Doubled numerators and exact conservation | result validation; B1/full B | D/T/R/I | SATISFIED | H2+V2=3,424,608 |
| 09. Boundary f64 and fixed 4EPS absolute bound | ADR; equity tests; recorded results | D/S/T/R | SATISFIED | Rational values remain primary |
| 10. Private complete-only result and accessors | equity.rs; tests | S/T | SATISFIED | No partial success constructor |
| 11. Typed overlap and deterministic validation precedence | equity.rs; equity tests | S/T | SATISFIED | Lowest shared ID before controls |
| 12. Board/count/evaluator failures retain context and causes | equity.rs; tests | S/T | SATISFIED | Error fixtures distinct from full successful run |
| 13. Explicit cancellation/absolute deadline, no unbounded default | control; Task 2A tests | S/T | SATISFIED | Cooperative library contract |
| 14. Mid-work and prepublication stop, no partial exact result | checkpoints; controlled fixtures | S/T | SATISFIED | Two production evaluations can occur between polls |
| 15. Approved release full-pair completion | 2C success; A/B/C reports | R | SATISFIED | Three distinct identities only |
| 16. Actual completed asymmetric player-swap counts | Plan Tasks 2/5; ADR §6 | D/T (no full reverse R) | OUTSTANDING | Separately authorize reviewed reverse harness then one run |
| 17. Repeated-run count determinism | A1/A2; documentation-only source delta | R/S | SATISFIED | Timing reproducibility not asserted |
| 18. AA suit-bijection golden proof and actual counts | ADR; 2C/A1/A2 | D/R | SATISFIED | Proof does not predict T |
| 19. Independent explicit winners/ties | 17 fixtures; PE2 goldens | T | SATISFIED | None for fixture requirement |
| 20. Bounded differential outcomes, swap and suit maps | Task 5A; 768 primary boards | T | SATISFIED | Samples are not whole-matchup counts |
| 21. Independent ranking and distinct full traversal | reference_evaluator/equity; 5C1 | S/T | SATISFIED | Authored reference, not third party |
| 22. At least one complete independent W/L/T comparison | B1; 5C2 full B | I/R | SATISFIED | Exact seven-integer agreement |
| 23. Full reference source/permit/result attestation | 5C1/5C2; external ledger/marker | S/T/R | SATISFIED | Permit consumed; code unchanged at audit HEAD |
| 24. External third-party oracle alternative | ADR §6 alternative; 5A | S | NOT APPLICABLE | Authored full-reference alternative used; no external oracle claim |
| 25. Validate weights before blocking | ranges.rs; 3A tests | S/T | SATISFIED | Includes blocked invalid rows |
| 26. Canonical ordering, duplicate/zero/blocked rejection rules | 3A; ranges.rs | S/T | SATISFIED | Zero is allowed; duplicate identity is not |
| 27. Empty/all-blocked/all-zero typed errors | 3A tests | T | SATISFIED | No false zero equity |
| 28. Maximum inventory and positive-compatible counts | 1326/1225 fixtures | D/T | SATISFIED | Selected Heroes; source preserves weights |
| 29. Block before max scaling and renormalize | 3A analytic blocked fixtures | D/S/T | SATISFIED | None for conditioning contract |
| 30. Compensated denominator, finite checks and underflow rejection | ranges.rs; extreme fixtures | S/T | SATISFIED | No all-subnormal relative-error guarantee |
| 31. Analytic fixtures and 1e-12 numerical argument | 3A/3B; section 5 | D/T | SATISFIED | Absolute policy, no silent tolerance changes |
| 32. Permutation/repeat/common-scale determinism | 3A tests | T | SATISFIED | Supported f64 dynamic range only |
| 33. Correct unequal-weight aggregation and blocking | 3B rational synthetic fixtures | D/T | SATISFIED | Provider is synthetic; separate real-path row below |
| 34. Finite compensated weighted products/complement | 3B tests; ranges.rs | S/T | SATISFIED | Positive-product underflow rejects |
| 35. Public budget ceiling one and reject before exact work | range tests; RangeEquityControl | S/T | SATISFIED | Zero budget supported; >1 rejected |
| 36. Whole-request deadline/cancellation, complete-only aggregate | 3B private provider fixtures | S/T | SATISFIED | Absolute deadline retained |
| 37. Preserve exact error source and opponent context | ranges.rs; 3B failure fixtures | S/T | SATISFIED | No sampled or synthetic integer totals |
| 38. Successful public real range integration | public delegation; synthetic success tests | S/T | PARTIALLY SATISFIED | No successful real execution; reviewed one-opponent bridge then separate authorization |
| 39. Multi-opponent real range execution | current approved ceiling; 3B | S | NOT APPLICABLE | Budget one excludes multi-opponent execution; private arithmetic still tested |
| 40. Supervised smoke/control failure checks before costly runs | 2B/4B1/5B1/5C1 | T | SATISFIED | Historical controlled workloads, not new audit experiments |
| 41. Windows one-child Job, nonce, heartbeat, watchdog and cleanup | supervisor sources; reports | S/T/R | SATISFIED | Sampled limits; not Linux runtime certification |
| 42. Strict production READY framing | legacy contains check versus reference parser | S | PARTIALLY SATISFIED | Separate implementation-only parser correction before next production experiment |
| 43. Reviewed clean source identity and fail-closed metadata | Git correction; source snapshots | S/T/R | SATISFIED | Initial failed attempt has explicitly limited attestation |
| 44. Consumed attempts; no retry/automatic budget expansion | attempt reports; reference atomic markers | S/R | SATISFIED | Legacy accounting is procedural; no authorization remains |
| 45. Time/memory/log/monitor metrics and abort policy | execution table; supervisor tests | M/T/R | SATISFIED | Peaks/detection gaps are observations, not physical ceilings |
| 46. Compilation separate from experiment accounting | harness clocks; reports | S/M | SATISFIED | Cargo artifacts not within child disk budget |
| 47. Durable identified output/ledgers and tracked evidence | report manifests; inspected hashes | R/S | SATISFIED | Local evidence present and hashes match |
| 48. Long-term recoverable evidence ownership | local external roots | S | PARTIALLY SATISFIED | Off-machine backup/recovery policy not established |
| 49. Representative bounded release matchup timings | A1/A2/B1/C1 | M/R | SATISFIED | Not universal throughput or worst-case bounds |
| 50. Measured full authored-reference feasibility | B/256 and full B | M/I/R | SATISFIED | Only Candidate B; extrapolation limitation quantified |
| 51. Separate validation/board/evaluator component costs | Task 4 plan; current measurements | S/M | PARTIALLY SATISFIED | Full kernel measured; component attribution unmeasured |
| 52. Real request costs versus owner latency budgets | Task 4A; no real range success | M/S | PARTIALLY SATISFIED | Define workload/latency targets; measure only under later approval |
| 53. Reviewed post-measurement cache/performance decision | Task 4A; section 6 recommendation | S/M | PARTIALLY SATISFIED | Owner disposition/reuse evidence pending; retain uncached recommendation |
| 54. No unapproved cache/precompute/MC/parallelism/limit increase | source/status; task records | S | SATISFIED | No architecture or budget adoption by this audit |
| 55. Ordinary regression, fmt, lint and check gate | section 10 actual commands | T | SATISFIED | Ignored experiments unselected |
| 56. Current Windows/Linux CI and PR evidence | CI run 47439542716; PR #5 | G | SATISFIED | CI tested PR merge ref; no experiments or owner approval implied |
| 57. Separate final read-only review and disposition | section 9 | S | SATISFIED | Critical 0, Important 0, Minor 1 documented source follow-up |
| 58. Owner final acceptance/phase gate | this recommendation; plan | S | OUTSTANDING | Owner must decide; no automatic PE4 |
| 59. All ordered pairs/full matrix verification | ADR prohibition; bounded roadmap gate | D/S | NOT APPLICABLE | Not authorized/required as exhaustive acceptance evidence; no such claim |
| 60. Partial board/dead cards/multiway/range-v-range models | ADR model boundary | S | NOT APPLICABLE | Outside fixed-Hero preflop HU scope |
| 61. CFR/pot utilities/BR/GTOpen/strategy publication | mathematical spec later-phase contracts | S | NOT APPLICABLE | PE4 and later require separate authorization |

## 9. Independent final review

Separate read-only reviewer `pe3_final_independent_review` inspected the draft,
requirements and relevant source/evidence for completeness, math, provenance,
full B equality, swap/repeat, range coverage, resources/performance, READY framing
and recommendation. Findings: **Critical 0, Important 0, Minor 1**. The Minor
finding is the legacy production READY framing limitation already documented in
section 7, retained for a separately authorized source-hardening task. No
unaddressed documentation finding remains. The reviewer independently supports B,
does not find a demonstrated material safety bypass, and confirms the missing
actual reverse and public real-range success evidence. No new numerical blocker
was identified. The reviewer checked relative links and made no edits or test,
experiment or Git mutations. Earlier task-specific reviews, including the
full-result review, do not replace this separate final review. No source
correction is within this task's scope.

## 10. Historical verification and delivery state

| Command/evidence | Actual result |
|---|---|
| `cargo test --locked` | PASS, exit 0: 174 passed, 15 ignored, 0 failed; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| Report arithmetic, links, SHA formats and matrix totals | PASS: relative links resolve; counts, equity fractions, rates, extrapolation and status totals independently recomputed; all 14 retained-file hash anchors match |
| `git diff --check` / new-file whitespace | PASS; new report separately checked because untracked files are not covered by ordinary diff |
| `git status --short` | Only `?? docs/reviews/pe3-final-acceptance.md`; no staged or modified tracked files |

Ordinary test log: `target/pe3-task5d-ordinary-test.log` (ignored build directory).
No ignored real-equity, reference, calibration, smoke or timing entry was selected.

Live [PR #5](https://github.com/art-harutyunyan/the-study-poker-engine/pull/5)
is open, non-draft, unmerged, mergeable=true at the reviewed head. These are
observations, not merge authorization or a review approval. Current successful
[CI run 47439542716](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716)
is associated with this head. The
[Windows job](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716/job/145413331880)
ran 174 passed/15 ignored/0 failed; the
[Ubuntu job](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/47439542716/job/145413332513)
ran 148 passed/15 ignored/0 failed. Both also passed fmt/clippy/check with
Rust 1.100.1. Different totals reflect Windows-only supervisor tests.
Job logs show checkout of synthetic PR merge commit
`2fbd4574d2af81df2490c3e9aad12531ea169b10`, merging reviewed head into base
`6d4466ab27738b05179fc333ba650d1750028343`, rather than a direct head checkout.
CI is not evidence of ignored experiment execution or independent full counts.

Matrix totals, mechanically counted across **61 requirements**:

| Status | Count |
|---|---:|
| SATISFIED | 48 |
| PARTIALLY SATISFIED | 6 |
| OUTSTANDING | 2 |
| NOT APPLICABLE | 5 |

Outstanding rows are actual full player-swap evidence and the owner acceptance
decision. Partial rows are real range integration, production READY framing,
long-term evidence recovery, component profiling, request latency versus budgets,
and the final performance/cache disposition. Numerical fixtures themselves are
not marked missing. File hashes were recomputed against retained bytes; historical
repository commit IDs resolve locally, with the CI synthetic merge identity
verified from job logs and the compiler identity from `rustc -Vv`, rather than
misclassifying either as an engine commit. HEAD remains the reviewed baseline.

## Historical pre-R5 completion checklist

- Preserve exact heads-up showdown mathematics, complete-only publication,
  blocker-conditioned range weighting and the existing explicit workload budgets.
- Retain independent oracle comparisons and the completed asymmetric swap evidence;
  preserve their source identities, limitations and consumed-attempt accounting.
- Obtain actual bounded public `range_equity` verification under a separately
  reviewed, authorized scope; source delegation and historical fixed-pair counts
  cannot substitute for a successful public request. Preserve ceiling one.
- Complete D01's host-qualified 20-second representative request comparison and
  D02's targeted validation, enumeration and seven-card evaluator measurements.
- Apply D03's conditional uncached eligibility and complete proportionate D04
  custody, retention and recoverability evidence with unresolved storage explicit.
- Verify the cleaned checkpoint with applicable bounded regressions and ordinary
  static gates, identify actual current CI evidence, then obtain independent review
  and explicit final owner acceptance. Historical CI is not a current pass.

Removing Windows/T01 supplemental requirements materially changes the operational
acceptance approach; independent review and final owner acceptance must assess
that change explicitly. It does not waive mathematical verification, resource
safeguards, complete results, durable evidence or performance requirements.

The smallest next verification task is to scope the portable, bounded public-range
verification and retained component measurements using preserved mathematical
fixtures, with exact inputs, budgets, host and evidence custody reviewed before
execution. This record authorizes no genuine calculation or harness rewrite.
