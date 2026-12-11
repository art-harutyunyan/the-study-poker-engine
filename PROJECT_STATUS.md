# The Study Poker Engine — Current Project Status

Updated: 2026-12-12, PE-AUD-01. This is the authoritative current-status index.
Specifications define requirements; dated reviews retain historical evidence.
Update this file for subsequent checkpoints instead of adding competing timelines.

## Checkpoint and active work

- Verified branch: `feature/pe6-independent-verification`.
- Current committed HEAD: `e2db6225577f35a72116f3ba79e4958d1d40f287` (P2.6-B).
- Latest explicitly owner-accepted implementation: P2.5-C,
  `1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3`; accepted CI #86,
  ordinary baseline **308 passed / 0 failed / 6 ignored**.
- P2.6-B is implemented and independently reviewed, **ready for owner review**;
  publication and successful CI do not by themselves establish owner acceptance.
- Active task: **PE-AUD-01**, documentation/governance/remediation planning only.
  No technical remediation, generation, scaling or solver execution is authorized here.
- [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9)
  is open, unmerged, with the same HEAD. Its older PE6.1 title understates scope.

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
| P2.6-B | Implemented, independently reviewed; owner acceptance pending | Native bounded generator, authoritative journal/recovery and complete-only assembly, verified with synthetic executors. **No genuine generation/scaling verification.** [Implementation evidence](docs/reviews/pe6-4-p2-6-generator-design.md) |
| Complete genuine source/provider, accepted genuine HU strategy | Planned; not completed | Requires generation, independent checks, immutable consumer binding, complete general verification and justified quality/uncertainty evidence. |
| Production strategy / tournament coaching / API integration | Unsupported at present; future approval required | No production promotion follows from research or CI. |

## Verification and performance evidence

Latest retrieved [CI #87, run 48863390725](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48863390725)
passed both existing jobs (150260085297 and 150260085978), including formatting,
Clippy and all-target compilation. Retrieved logs each contain 27 result blocks,
**309 passed / 0 failed / 6 ignored**, including the mandatory five-card census
and generator synthetic fixtures. Checkout was PR merge
`74c899b82032f385f6b7d132dd2157863bbfd8fe`, merging the HEAD above into
`9396f6c24b6d585e67ab9621df281e592a85d0a5`. This is current CI evidence,
distinct from the latest owner-accepted regression baseline above.

Historical B1 rank speedup: **20.489677078×**. Historical B2 complete-equity
aggregate speedup: **14.123631122×**, six paired complete matchups with exact
W/L/T agreement. These are selected experiments, not new post-adoption timings,
full-generation measurements or solver speedups. See [B2](docs/reviews/pe6-4-p2-5-b2-equity-performance.md).
No Rust workload was executed for PE-AUD-01.

## Open findings and next dependencies

The [unchanged independent audit](docs/reviews/independent-audit-2026-12-11.md)
examined `752366b2f5c8f1ab654d55c546a4630e4c94d3af`, before B2/C.
The [remediation register](docs/plans/audit-remediation.md) owns finding dispositions,
task scopes and closure criteria. AUD-01 is the next recommended technical task:
repair valid probability interoperability without erasing tiny positive mass.
AUD-02 genuine acceptance, AUD-03 runtime ceilings, AUD-04 Kuhn BR evidence,
AUD-05 targeted independent evaluator coverage and AUD-08 applicability remain open.
AUD-06 documentation and AUD-07 governance are addressed and independently reviewed
by this change, pending owner disposition; historical operational failures remain
separate. AUD-09 is a retained boundary.

Sequence: finish P2.6-B owner review → probability interoperability; independent
Kuhn/evaluator checks may proceed earlier under their own task approvals → bounded
native generation/scaling → complete genuine source → efficient immutable consumer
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
