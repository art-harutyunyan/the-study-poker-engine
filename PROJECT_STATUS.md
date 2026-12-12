# The Study Poker Engine — Current Project Status

Updated: 2026-12-12, PE6.4-P2.6-C. This is the authoritative current-status index.
Specifications define requirements; dated reviews retain historical evidence.
Update this file for subsequent checkpoints instead of adding competing timelines.

## Checkpoint and active work

- Verified branch: `feature/pe6-independent-verification`.
- Reviewed/accepted starting revision: `eccbf6f931c90ae0e01aa11f383034c9c660ce4a`;
  generator implementation checkpoint: `e2db6225577f35a72116f3ba79e4958d1d40f287`.
- Latest explicitly owner-accepted implementation: PE-AUD-04 at
  `eccbf6f931c90ae0e01aa11f383034c9c660ce4a`, CI #92,
  ordinary baseline **330 passed / 0 failed / 6 ignored**. The P2.6-C owner
  request accepts the targeted independent evaluator verification and closes
  scoped AUD-05. PE-AUD-03/AUD-04 Kuhn acceptance remains intact.
  PE-AUD-02/AUD-01 acceptance remains intact; complete general verification and
  genuine Hold'em solver certification remain open.
- The PE-AUD-02 owner request accepts PE-AUD-01 at
  `a551e09cbec98c81d5832a379d3597821936a598`, P2.6-B at
  `e2db6225577f35a72116f3ba79e4958d1d40f287` and R1 after independent correction
  review/CI #89, within implemented and synthetically verified scope only.
- Active task: **PE6.4-P2.6-C**, one explicitly authorized native calibration.
  [Actual evidence](docs/reviews/pe6-4-p2-6-c-native-generator-validation.md):
  exactly six fresh genuine admissions and complete canonical commits, two workers,
  10273824 boards, exact B2 agreement, zero failed/cancelled/unknown/outstanding.
  Start exit0;1.6070258s external wall,1.2003444s calculation makespan,
  1.1641323s observed worker overlap. Source unchanged. Focused read-only review
  completed:0 Critical /0 Important /1 Minor, stale acceptance wording corrected;
  final owner acceptance is separate. All execution allowance is consumed.
  No further genuine calculation, scaling, full generation or solver experiment
  is authorized.
- [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
  is open, unmerged, at the reviewed revision. Its older PE6.1 title understates scope.

## Capabilities and acceptance

| Area | State | Scope / evidence |
| --- | --- | --- |
| PE0–PE3 and developer CLI | Implemented; scoped PE3/CLI accepted and merged | Cards, blockers, 169 classes, exact ranking, fixed-hand preflop HU equity, weighted range validation/conditioning; public range execution allows at most one compatible positive-weight opponent combo. [PE3 acceptance](docs/reviews/pe3-final-acceptance.md) |
| PE4 | Implemented, independently reviewed, accepted and merged | Two occupied seats, equal stacks, no ante/rake/bounty/ICM, SB Fold/Shove and BB Fold/Call; chip utility, chance, legal information and independent fixed-policy algebra. [ADR-0005](docs/decisions/ADR-0005-heads-up-push-fold-game.md) |
| PE5 | Implemented, independently reviewed, scoped acceptance; merged in PR #8 | Vanilla CFR primitives, bounded Kuhn/HU supplied-payoff research and structured research results. Genuine HU equilibrium is not established. [ADR-0006](docs/decisions/ADR-0006-vanilla-cfr-mathematical-contract.md) |
| PE6.1–PE6.3 | Implemented, independently reviewed and owner-accepted | Independent policy value, legal-information BR and signed quality metrics; general-path and input-accuracy limitations remain. [Quality evidence](docs/reviews/pe6-3-quality-metrics.md) |
| PE6.4 P1 / P2.1–P2.3 | Implemented and accepted within scope | Canonical mapping, exact supplied W/T and immutable complete-source integrity. Integrity does not attest genuine generation. [ADR-0008](docs/decisions/ADR-0008-genuine-payoff-source.md) |
| P2.4 pilot / R2 / R3 | Historical experimental evidence; operational attempt FAILED/INCOMPLETE | Six complete mathematical calculations do not close operational acceptance; **0 Critical / 2 Important / 1 Minor** remain separately tracked. [R3 reconciliation](docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md) |
| P2.5 A/B1/B2/C | Independently reviewed and owner-accepted, scoped optimization closed | Direct seven-card evaluator adopted in production `exact_equity`; public subset reference retained. [C evidence](docs/reviews/pe6-4-p2-5-c-evaluator-adoption.md) |
| P2.6-B / R1 | Implemented, independently reviewed and owner-accepted within synthetic scope | Native bounded generator, journal/recovery and complete-only assembly; corrected receive paths, finalization/status and assertions. [R1 evidence](docs/reviews/pe6-4-p2-6-b-r1-corrections.md) |
| P2.6-C | One genuine calibration completed and independently reviewed; owner acceptance pending | Six exact B2 matches, native durable accounting and operational closure; no complete source, sustained scaling or crash-durability claim. [Calibration](docs/reviews/pe6-4-p2-6-c-native-generator-validation.md) |
| Complete genuine source/provider, accepted genuine HU strategy | Planned; not completed | Requires generation, independent checks, immutable consumer binding, complete general verification and justified quality/uncertainty evidence. |
| Production strategy / tournament coaching / API integration | Unsupported at present; future approval required | No production promotion follows from research or CI. |

## Verification and performance evidence

Latest retrieved/owner-accepted [CI #92, run 48901925782](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48901925782)
passed both existing jobs (150394878337 and 150394878740), including formatting,
Clippy and all-target compilation. Retrieved logs each contain 27 result blocks,
**330 passed / 0 failed / 6 ignored**, including the mandatory five-card census
and generator synthetic fixtures. Checkout was PR merge
`e35147c0a329b7ce0fb8dc34bdcefe5fb94a77de`, merging the reviewed revision into
`9396f6c24b6d585e67ab9621df281e592a85d0a5`. This is current CI evidence,
for the accepted baseline above. Earlier CI #90 passed325/0/6 before PE-AUD-03.
No retrieved CI run covers these uncommitted calibration artifacts/documentation.

PE-AUD-02 local ordinary verification passed **325/0/6** across 27 targets,
including the mandatory census. Formatting, Clippy, all-target compilation and
Git whitespace checks passed. Fresh focused source/evidence review found
**0 Critical / 0 Important / 0 Minor unresolved findings**. The owner has accepted
the correction and closed AUD-01; see the historical correction record and the
current PE-AUD-03 acceptance above.

PE-AUD-03 local ordinary verification passed **329/0/6**,27 targets including
the mandatory census. Formatting, Clippy, compilation and Git whitespace checks
passed. The existing10,000-step Kuhn average passed both original value and new
legal-response quality checks; see its exact profile, signed metrics, numerical
allowances and actual workload in the linked record. Fresh focused source/evidence
review found **0 Critical /0 Important /0 Minor unresolved findings**; scoped
AUD-04 is now closed by the PE-AUD-04 request's explicit owner acceptance. Its
learned exploitability 0.0023177863149745626 (NashConv 0.004635572629949125)
passes the predeclared 0.01 toy threshold; the owner also accepts the independent
mathematical cross-check. This does not establish genuine Hold'em solver quality.

PE-AUD-04 local ordinary verification passed **330/0/6** across27 targets including
the mandatory census. Formatting, Clippy, compilation and Git whitespace checks
passed. The new independent corpus ran once focused and once ordinary:220 direct /
220 oracle seven-card evaluations,4,620 independent subsets, zero mismatches.
Fresh focused source/evidence review has0 Critical /0 Important /0 Minor unresolved
findings. This is targeted, not exhaustive
seven-card verification or genuine generation certification.

Historical B1 rank speedup: **20.489677078×**. Historical B2 complete-equity
aggregate speedup: **14.123631122×**, six paired complete matchups with exact
W/L/T agreement. These are selected experiments, not new post-adoption timings,
full-generation measurements or solver speedups. See [B2](docs/reviews/pe6-4-p2-5-b2-equity-performance.md).
No Rust workload was executed for PE-AUD-01. R1 and PE-AUD-02 bounded regression
evidence is recorded separately; it grants no genuine work.

## Open findings and next dependencies

The [unchanged independent audit](docs/reviews/independent-audit-2026-12-11.md)
examined `752366b2f5c8f1ab654d55c546a4630e4c94d3af`, before B2/C.
The [remediation register](docs/plans/audit-remediation.md) owns finding dispositions,
task scopes and closure criteria. Owner-accepted PE-AUD-02 closes AUD-01 by retaining
both validated components through independent verification and terminal algebra.
Owner-accepted PE-AUD-03 closes AUD-04 within Kuhn scope; PE-AUD-04 implements the
remaining independently reviewed AUD-05 direct/oracle comparison, explicitly
owner-accepted in P2.6-C. Scoped AUD-05 is closed.
AUD-02 genuine acceptance, AUD-03 runtime ceilings,
and AUD-08 applicability remain open.
AUD-06 documentation and AUD-07 governance were addressed by owner-accepted
PE-AUD-01; historical operational failures remain
separate. AUD-09 is a retained boundary.

Sequence: P2.6-C review/owner disposition → separately authorized sustained native
verification/full-generation decision → complete genuine source → efficient immutable consumer
→ complete general-path verification → genuine solver experiments and acceptance.
Nonconstant synthetic general-path verification can precede genuine generation.
See the [roadmap](docs/plans/implementation-roadmap.md).

## Engineering and Product MVP

**Engineering MVP:** the accepted restricted HU game plus independently accepted
genuine solver quality; the solver-quality milestone is still incomplete. Preserve
[ADR-0007](docs/decisions/ADR-0007-solver-quality-acceptance.md): primary exploitability
≤0.01 BB/initial hand with justified total uncertainty ≤0.001 BB; stretch
0.001/0.0001, configurations S=500/1000/1500 and blinds 50/100. Criteria and
planning checkpoints are requirements, not execution authorization or achieved results.

**Product MVP:** a useful validated coaching workflow for selected real tournament
decision families. A parallel, separately scoped application-repository study of
actual imported decisions and normalized decision-time contexts must select that
family. No coverage percentage or multiplayer-GTO prerequisite is invented.
Earlier folds at a full table do not establish equivalence to two occupied seats.
Unequal stacks, antes, multiway, known-board/postflop strategy, ICM/bounties and
general MTT GTO remain unsupported by the accepted restricted model.

## Governing documents

- [PRD](docs/PRD/poker-engine-prd.md), [architecture](docs/architecture/technical-architecture.md)
  and [mathematical specification](docs/specifications/mathematical-specification.md).
- [Accepted ADRs](docs/decisions/README.md): mathematical bodies remain authoritative
  within their explicit approval scopes; dated authorization passages are historical.
- [AGENTS.md](AGENTS.md): task-level routine development, expensive-work approvals,
  independent verification and owner-controlled Git publication.
