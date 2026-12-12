# Independent audit remediation register — PE-AUD-01

Date: 2026-12-12. PE-AUD-01 supplied the owner-accepted planning baseline;
PE-AUD-02 explicitly authorizes the scoped AUD-01 correction recorded below.
The PE-AUD-03 owner request accepts that correction and authorizes AUD-04
independent Kuhn verification; its approved design and implementation are recorded below.
The PE-AUD-04 request accepts PE-AUD-03 and closes AUD-04 within Kuhn scope;
targeted AUD-05 direct/independent-oracle verification is authorized and implemented
under its explicitly owner-approved written corpus/design.
The P2.6-C request explicitly accepts PE-AUD-04 and closes scoped AUD-05;
it separately authorizes one bounded native calibration, now completed and
independently reviewed, pending owner acceptance.
Other technical tasks require their own authorization.
Current status belongs in [PROJECT_STATUS](../../PROJECT_STATUS.md).

## Evidence and interpretation

The [original audit](../reviews/independent-audit-2026-12-11.md) is preserved verbatim.
Every original finding below refers to audited revision
`752366b2f5c8f1ab654d55c546a4630e4c94d3af`; R identifiers refer to that audit's
immutable citations. The original PE-AUD-01 assessment used source at
`e2db6225577f35a72116f3ba79e4958d1d40f287`, accepted B2/C evidence and P2.6-B's
synthetic implementation evidence. Static inspection is not new runtime verification.
No full acceptance audit or mathematical workload was repeated for PE-AUD-01.
PE-AUD-02 starts at accepted R1 `2d73ab8439eb4dba52fc15076869d949d1cf88fe`;
its correction record supplies actual new tests and review evidence for AUD-01 only.

## Disposition summary

| ID | Original severity | Current disposition | Next milestone |
| --- | --- | --- | --- |
| AUD-01 | High for next genuine-verification milestone | Closed by explicit PE-AUD-03 owner acceptance of PE-AUD-02, within verified interoperability scope | Complete general verification remains separate |
| AUD-02 | High engineering-MVP/release blocker | Known incomplete milestone, not undisclosed defect | Genuine HU quality acceptance |
| AUD-03 | Medium | Open, intentional ceilings need separation | Consumer integration / solver feasibility |
| AUD-04 | Medium | Closed by explicit PE-AUD-04 owner acceptance of PE-AUD-03 within Kuhn research scope | Genuine Hold'em acceptance stays separate |
| AUD-05 | Medium before activation | Closed by explicit P2.6-C owner acceptance of PE-AUD-04; exact110-case independent comparison, ordinary330/0/6, focused review0/0/0 | Exhaustive seven-card/full-generation claims remain separate |
| AUD-06 | Medium | Addressed in owner-accepted PE-AUD-01 | Single status and active-document reconciliation |
| AUD-07 | Medium | Governance addressed in owner-accepted PE-AUD-01; historical operational findings remain | Native generator prospective verification |
| AUD-08 | Medium, potentially high delivery impact | Open; parallel discovery now explicit | Application-repository applicability study |
| AUD-09 | Informational now; material future modeling boundary | Preserve, no demonstrated current defect | Future model-specific review |

## AUD-01 — Probability interoperability

**Original evidence:** R01–R04; `BinaryStrategy::new`, `Profile::action_policy`,
general policy-value and BR callers. Valid 0.1/0.9 fails exact reverse-complement
equality. **Pre-correction assessment:** source still checked `fold != 1-primary`.
`chance::ActionPolicy` stores primary only and reconstructs fold; PE4 fixed-policy
and PE6 general verification consume that representation. Removing only the guard
would silently alter a component and would not settle the complete contract.

The owner explicitly authorizes [PE-AUD-02](../reviews/pe-aud-02-probability-interoperability.md):
an additive checked [Fold,Primary] ActionPolicy representation and downstream
use of retained components. The correction preserves scalar constructor semantics,
independent terminal algebra, numerical failures and runtime limits; no genuine
solver acceptance or dense general-response milestone follows. Original findings
remain unchanged; actual RED/GREEN and review evidence are in the correction record.
The PE-AUD-03 request explicitly accepts PE-AUD-02 at
`e19424f68b8dc732b30e3c6bc061163c9002a3d0` and closes AUD-01 within that scope.

**Original proposed corrective task:** inspect constructors, internally independent ratios,
learned averages, role conversion, conditioning, PE4 terminal mixtures and both
general BR/terminal-check paths. Prefer carrying both validated components through
independent algebra; alternatively justify explicit bounded conversion error and
propagate it into quality uncertainty. Select the design before implementation;
changes to accepted representation contracts require owner approval. Preserve
strict finite/scalar/normalization checks, positive subnormals, dynamic-range
errors, no floors/clamping, typed failure and provenance distinctions.

**Dependencies / milestone:** first technical remediation; no genuine source needed.
**Closure:** TDD regressions for ordinary non-dyadic decimals and actual final learned
average profiles, both positions, tiny positive components, endpoints and invalid
inputs; downstream policy value/BR/terminal re-evaluation agree with independently
derived expectations under documented uncertainty. Applicable ordinary regressions
and focused independent review pass. No new training trajectory merely to obtain
a profile when an existing authorized trajectory can supply it.

## AUD-02 — Genuine HU solver acceptance

**Original evidence:** R05/R06/R37/R39; synthetic all-ties integrity fixture,
unattested counts, ResearchOnly/UncertifiedInputAccuracy and incomplete dense BR.
**Current assessment:** immutable source integrity and native generator preparation
exist, but no complete genuine source, integrated immutable consumer or accepted
genuine HU average-policy quality result exists. CI does not fill these gaps.
**Disposition:** known incomplete engineering milestone; no hidden wrong strategy
is inferred. [ADR-0007](../decisions/ADR-0007-solver-quality-acceptance.md) remains unchanged.

**Action / dependencies:** after AUD-01, complete nonconstant synthetic general
baseline, both complete legal BRs and independent terminal checks. This can run
before full generation under a separately approved structural workload. Then bind
one complete genuine source to consumer, training snapshots and all verification.
Measure consumer/solver feasibility and justify numerical uncertainty before
approving genuine average-policy trajectories at the accepted configurations.

**Milestone / closure:** PE6 genuine solver acceptance: reproducible complete source,
selected independent count checks, immutable actual model identity, complete
2652-key retained average, independent baseline/both unilateral responses and
terminal checks, signed gains/NashConv/exploitability, justified uncertainty and
honest pass/fail/inconclusive against existing criteria. Complete required
configurations, scoped independent review and explicit owner acceptance; production
promotion remains separate. Never substitute synthetic success or current policy.

## AUD-03 — Research ceilings in public APIs

**Original evidence:** R07–R09/R39; range maximum one, HuSolver 100 steps and
Budget at most four complete deal inventories. **Current assessment:** intentional
limits remain; planning 100/1000/10000 checkpoints does not authorize increasing them.
**Disposition:** open capability/runtime design issue, no arbitrary constant change.

**Action:** classify each restriction as permanent mathematics (legal cards,
game invariants, complete results), supported configurable runtime bounds, or
experiment-specific ceilings. Design explicit finite admission/cumulative usage
and failure behavior using measured immutable lookup costs. Preserve existing
ordinary test budgets independently from future supported runtime policy.
Broader range execution needs its own economical lookup/validated method and
scope approval; solver capacity work does not automatically expand public ranges.

**Dependencies / milestone:** consumer integration and solver feasibility, after
AUD-01; design may start earlier. **Closure:** owner-approved policy, documented
supported limits, measured representative costs, boundary/failure tests and
truthful accounting, no unbounded work or changed mathematical model. Acceptance
of larger workload requires a concrete separate execution plan.

## AUD-04 — Learned Kuhn best-response quality

**Original evidence:** R11/R12; existing final average checks value within 0.01
of -1/18, not both unilateral gains. **Pre-PE-AUD-03 assessment:** `tests/kuhn.rs`
used only this quality criterion; independent five-terminal evaluator was available.
**Disposition:** closed within Kuhn research scope by explicit PE-AUD-04 owner acceptance.
The owner authorizes [PE-AUD-03](../reviews/pe-aud-03-kuhn-best-response.md), using
64 legal pure responses per player and the existing final average. The design
predeclares numerical uncertainty and the owner-approved toy quality criteria
before response measurements. Implemented enumeration passes all three independent
fixtures and the actual final average: exploitability0.0023177863149745626 with
absolute allowance4e-10, both gains below0.02 using conservative upper bounds.
Ordinary329/0/6 and static checks passed. Fresh focused review has0 Critical /
0 Important /0 Minor unresolved findings. The PE-AUD-04 request accepts
`ddf2d00e9e72c438831cdada9938006f68031d9e`, CI #91 and the independent
mathematical cross-check, closing AUD-04. This is no Hold'em acceptance or change
to ADR-0007.

**Action:** reuse final average from the existing cumulative 10,000-step trajectory.
Independently enumerate each player's 64 legal pure policies against the fixed
opponent, or justify equivalent own-information BR algebra. Retain baseline,
both BR values and signed improvement bounds; predeclare the numerical bound
before inspecting the result. Do not weaken or relabel the original value check.

**Dependencies / milestone:** independent of genuine generation; can move earlier.
**Closure:** best-response oracle checked on independently derived exploitable
counterexamples and known cases, both gains on the same final average within
owner-approved bounds, actual finite work reported and focused review. No second
training trajectory is required. This toy evidence is not HU quality acceptance.

## AUD-05 — Direct evaluator evidence

**Original evidence:** R13–R16, test-only candidate, public subset path, B1 rank
benchmark and mostly subset-reference differential coverage. **Current assessment:**
[B2](../reviews/pe6-4-p2-5-b2-equity-performance.md) subsequently completed six
full candidate/reference pairs with exact W/L/T equality and 14.123631122× aggregate
speedup; [C](../reviews/pe6-4-p2-5-c-evaluator-adoption.md) adopted the unchanged
direct algorithm in production equity while preserving explicit subset reference.
Owner's P2.6-A acceptance closed A/B1/B2/C. Those parts of the original finding
are resolved. They do not make subset comparison a wholly independent oracle.
The owner authorizes [PE-AUD-04](../reviews/pe-aud-04-independent-direct-evaluator.md).
Its approved design specifies 56 fixed base hands, 54 transformations and exact
private full-rank comparison against unchanged `oracle_best`, 110 evaluations of
each implementation per pass. Actual focused and ordinary passes agree exactly:
220 direct/220 oracle evaluations,4,620 independent five-card subsets, zero
mismatches; ordinary330/0/6 and static checks passed. Fresh focused source/evidence
review has0 Critical /0 Important /0 Minor unresolved findings. P2.6-C explicitly
owner-accepts this evidence and closes scoped AUD-05 at
`eccbf6f931c90ae0e01aa11f383034c9c660ce4a`, successful CI #92/330/0/6.
No exhaustive seven-card/generation claim.

**Original corrective scope:** propose a finite stratified rank corpus against the existing structurally
independent `tests/support/reference_evaluator.rs`, covering every category and
full tie-break key, wheels, flush/straight-flush interactions, quads, double trips,
three pairs, close kickers and suit/card-order transforms. Inspect existing
independent differential coverage to avoid duplication; add only missing direct-path
coverage. Fix corpus/bounds and expected independence before execution.

**Dependencies / milestone:** before complete genuine generation; may move earlier
independently of probability/Kuhn work. **Closure:** exact full-rank agreement on
the declared stratified independent corpus, preserved mandatory census and slow
reference, reviewed coverage limitations and evidence bound to actual adopted
source. Exhaustive seven-card enumeration, repeated B1/B2 and new benchmarks are
not automatic prerequisites. Full-generation costs remain unmeasured.

## AUD-06 — Documentation inconsistency

**Original evidence:** R17–R19/R50; PE3 incomplete/PE4 unauthorized/PE6 pending
status conflicts. **Current assessment / action:** PE-AUD-01 replaces competing
timelines with PROJECT_STATUS, corrects roadmap/status passages and links dated
records as history. PRD/architecture mathematical bodies and ADR decisions remain
intact. Original audit is moved byte-for-byte, never updated to erase its findings.

**Dependencies / milestone:** this documentation task. **Closure:** links/UTF-8/
whitespace/diff checks; accurate accepted versus implemented/reviewed/experimental
states; no conflicting active next-task instruction; historical/math preservation;
one focused independent read-only review and owner disposition. Later checkpoints
update PROJECT_STATUS. No passing CI is represented as solver acceptance.

## AUD-07 — Proportionate governance and operational accounting

**Original evidence:** R20–R23/R58; R2 auxiliary 18-second processing gate,
incomplete failure counters/class summary and individual lint-retry approval.
**Current assessment:** historical R2 remains FAILED/INCOMPLETE with 0 Critical /
2 Important / 1 Minor open. No causal claim that hashing alone caused its delay.
The new [native generator](../reviews/pe6-4-p2-6-generator-design.md) supplies
journal/admission/recovery and synthetic fault cases prospectively; that does not
retroactively certify R2. P2.6-C subsequently supplies the six-case genuine
success evidence with its distinct limits and acceptance boundary below.

The subsequent [independent P2.6-B review](../reviews/independent-p2-6-b-acceptance-2026-12-12.md)
found P26-01 (Important), P26-02–04 (Minor) and P26-05 (Informational).
[P2.6-B-R1](../reviews/pe6-4-p2-6-b-r1-corrections.md) is the separately authorized
focused correction, with synthetic regression/ordinary verification and fresh
review. P2.6-B/R1 are explicitly owner-accepted within implemented and synthetically
verified scope. [P2.6-C](../reviews/pe6-4-p2-6-c-native-generator-validation.md)
completed its separately authorized six-case native calibration with focused
evidence review; final owner disposition remains pending. This prospective work
does not close historical R2 findings or authorize further genuine work, scaling
or complete generation.

**Action / disposition:** adopt task-level routine-development permission in AGENTS
now. Keep expensive mathematical work concretely approved. Preserve failures,
trigger values, attempted/consumed/unknown counts and durable recoverable state
on genuine execution failures. Review native failure reporting against the old
obligations before scaling/generation; do not revive the old controller framework.

**Dependencies / milestone / closure:** governance portion closes after this focused
review/owner disposition. Operational portion stays separately open until native
bounded verification demonstrates conservative failure/recovery counters, journal
read-back, duplicate/unknown/incomplete handling and complete-only publication
under an approved plan. Synthetic, genuine, observed/cooperative and crash-durability
claims must remain distinct. Historical R2 evidence is never rewritten as passed.

## AUD-08 — Tournament applicability

**Original evidence:** R24/R25; discovery postponed behind PE6 despite narrow
two-occupied-seat equal-stack no-ante model. **Current assessment:** actual imported
decision coverage is still unknown. Roadmap now permits an independent parallel
product-discovery workstream; no product feature or application edit occurs here.

**Action:** separately scope a read-only study in The Study application repository,
using actual imported decisions/HandLedger and normalized decision-time snapshots.
Inventory seat counts, positions, stacks/effective stacks, blinds/antes, prior
actions, payouts/bounties/context availability and candidate decision families.
Report sampling limits, actual frequencies, supported/unsupported/insufficient
context and required model extensions without leaking later cards/actions.
Prepare normalized context design against actual application contracts.

**Dependencies / milestone:** application data/access and owner-approved study;
can run alongside engine remediation, without waiting for complete generation or
multiplayer GTO. **Closure:** reproducible applicability report/fixtures, evidence-
based family recommendation and explicit owner selection; validated method and
separate integration approval before coaching. No invented coverage percentage;
full-table folded-to-blinds is not automatically the restricted HU game.

## AUD-09 — Payoff versus strategy symmetry

**Original evidence:** R26/R27; explicit ordered-deal orientation and W/L exchange,
unchanged ties, unconditional preflop denominator. **Current assessment:** preserved
in mapping/outcomes/source; no demonstrated current defect. **Disposition:** retain
boundary, no corrective implementation planned.

**Action / dependencies:** at any future weighted/board/tournament model review,
preserve original strategy weights and information sets; transform the entire known-
card context if applicable. Nonlinear tournament utility needs outcome/context
modeling, not automatic sign reversal. **Milestone / closure:** current no-change
disposition accepted after focused review; future extensions require their own
mathematical proof, fixtures and owner approval. A payoff quotient alone cannot
authorize strategy abstraction or reuse with known boards/dead cards/ICM/bounties.

## Recommended next action and decisions

P2.6-B/R1 and PE-AUD-02 are owner-accepted; AUD-01 is closed within scope.
PE-AUD-03 and PE-AUD-04 are owner-accepted; AUD-04 and AUD-05 are closed within scope.
The [P2.6-C native calibration](../reviews/pe6-4-p2-6-c-native-generator-validation.md)
completed exactly six fresh cases with two workers, six exact B2 matches and
durable native operational closure, no failed/cancelled/unknown/outstanding work.
This is independently reviewed prospective calibration evidence, pending owner acceptance;
old R2 remains FAILED/INCOMPLETE and its findings remain historical. No complete
generation, genuine interrupted recovery or sustained scaling is established;
complete synthetic general verification need not wait for genuine data. Native
scaling, full source, consumer and genuine solver acceptance each retain explicit
scope/workload gates. This register grants no additional task authorization.

Owner decisions still required: P2.6-C final acceptance after review;
native verification/scaling/generation plans;
consumer/runtime policy and numerical
uncertainty justification; genuine experiment plans and final Engineering MVP
acceptance; application study/family selection and eventual production promotion.
Existing ADR-0007 criteria are preserved, not reopened or silently weakened.

## PE-AUD-01 verification record

At intake, the only untracked path was the original root audit; no tracked edits.
PR #9 and current CI identities/results were retrieved read-only; see PROJECT_STATUS.
Documentation checks and the focused independent review are recorded at closeout
below. No Rust source, dependency, CI configuration or historical review is edited.

### Closeout — 2026-12-12

- Original audit moved unchanged: **105,677 bytes**, byte-for-byte comparison
  passed immediately after the move. Root copy is absent; all immutable citations
  and original conclusions remain intact.
- Strict UTF-8 decoding passed for all 12 touched Markdown files; **68 local
  links** resolve. New-document whitespace and `git diff --check` passed.
- Mathematical specification body from §1 onward is text-identical to HEAD;
  ADR-0007/0008 are text-identical after removing only the new historical-status
  notes. PRD changes are confined to current-status/priority and status-document
  ownership passages; architecture changes are the two stale status/task passages.
- Existing historical reviews were not edited. Source, tests, Cargo/dependencies,
  CI and toolchain files are unchanged; index is empty.
- One fresh focused independent read-only reviewer inspected requirements, all
  nine finding dispositions, documentation/governance diff and relevant evidence:
  **0 Critical / 0 Important / 0 Minor findings**. No reviewer workloads/hashes or
  edits; remote identities were reviewed from the retrieved evidence supplied to
  the reviewer. This is not owner acceptance or universal mathematical proof.
- No tests, builds, benchmarks, genuine equity, generator or solver workload ran.
  No security/environment changes or Git publication occurred. Existing Git
  external-ignore permission and LF/CRLF notices were observed; no configuration
  was changed. A documentation text-transformation mistake was caught by diff
  inspection and corrected before review; final preserved-body checks passed.

Final intended working-tree status (HEAD unchanged at the checkpoint above):

```text
 M AGENTS.md
 M README.md
 M docs/PRD/poker-engine-prd.md
 M docs/architecture/technical-architecture.md
 M docs/decisions/ADR-0007-solver-quality-acceptance.md
 M docs/decisions/ADR-0008-genuine-payoff-source.md
 M docs/decisions/README.md
 M docs/plans/implementation-roadmap.md
 M docs/specifications/mathematical-specification.md
?? PROJECT_STATUS.md
?? docs/plans/audit-remediation.md
?? docs/reviews/independent-audit-2026-12-11.md
```

**PE-AUD-01 — POST-AUDIT ALIGNMENT READY FOR REVIEW.** Technical remediation has
not begun; no later mathematical workload is authorized by this record.
