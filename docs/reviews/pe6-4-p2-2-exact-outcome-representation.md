# PE6.4-P2.2 — Exact outcome representation design

## Subsequent owner acceptance — 2026-12-10

The P2.3 request explicitly accepts this task at
`b9c47e1daf8df4c93b17381ee4d83ac3338a91c6` following external review and
successful CI #75 (`48546095113`) on both existing platforms, baseline298/0/3.
The owner separately approved [P2.3's focused design and implementation](pe6-4-p2-3-source-integrity.md).
Earlier pending-acceptance and P2.3-unauthorized statements below are historical.
Supplied arithmetic remains unattested; P2.4/genuine generation are not authorized.

Date: 2026-12-10. **OWNER-APPROVED DESIGN — implementation authorized.**
The owner explicitly replied “Approve design and implement P2.2.” Preparation
statements below describe the earlier design stage; executed evidence follows.

## Baseline and owner authority

The P2.2 request accepts P2.1 at
`09955a679bf30f02c76f6148506a3188e664679b` following external ChatGPT review
0 Critical /0 Important /0 Minor, CI #74 (`48534593676`) on both existing
platforms, and ordinary baseline290 passed /0 failed /3 ignored.
Local branch `feature/pe6-independent-verification` and HEAD match; working tree
was clean. GitHub confirms PR #9 open/unmerged with the same head and CI completed/
success. Accepted PE3/PE4/PE5/PE6.3/P1/P2.1 ancestry checks each exited0.
Only P2.2 is newly authorized. P2.3, source certification, providers, schemas,
caches, genuine generation, optimization and solver integration remain gated.

Applicable AGENTS, ADR-0005/0008, P1/P2.1 evidence and actual symmetry/equity/
utility/chance/game implementations were inspected. No mathematical conflict found.

## Recommended approach and alternatives

Implement `src/matchup_outcomes.rs` using sealed P2.1 mappings and accepted types.
Add a narrowly scoped crate-private bridge in `utility.rs` to call its existing
complete-count validation/conversion. Keep its current arithmetic and public APIs
unchanged. No EquityResult constructor or fabricated EquityResult.

Alternatives: duplicate the quotient/remainder conversion in the new module
(unnecessary mathematical maintenance risk); expose raw-count utility conversion
publicly (unnecessary boundary expansion). The recommended private bridge shares
the accepted implementation while keeping new supplied-count semantics explicit.
The owner has already selected the W,T payload and orientation architecture;
names and this bridge are Codex implementation recommendations for approval.

## Proposed sealed arithmetic types and APIs

Final names may vary without changing these contracts:

- `ExactOutcomeCounts::new(wins:u32,ties:u32) -> Result<...,OutcomeError>`:
  two private u32 fields, W,T. Fixed N=1712304, checked W+T<=N and L=N-W-T.
  Reject invalid/overflowing input before publication. Read-only W/L/T/N and
  exact signed difference. Eight-byte payload is not a wire/storage schema.
- `CanonicalOutcomeRecord::new(&CanonicalMapping, counts_in_canonical_orientation)`:
  retain sealed canonical identity and validated canonical counts. Use sealed
  mapping self-reversal metadata to require W=L for self-reversing classes,
  preserving the supplied T. Counts are explicitly in canonical orientation,
  regardless of the mapping's original requested order.
- `record.for_mapping(&CanonicalMapping) -> Result<RequestedOutcomes,...>`:
  reject a different canonical identity or inconsistent association, exchange W/L
  only when mapping.orientation is Exchanged, preserve T/N and original requested
  SB/BB PrivateDeal. Never mutate the canonical record. Self-reversing mappings
  use P2.1's deterministic Preserved convention and symmetric validated counts.
- `ExactEquity`: sealed exact unreduced SB numerator2W+T, BB numerator2L+T,
  denominator2N; read-only fractions. Numerators sum to denominator. Counts remain
  authoritative; optional explicitly rounded f64 views only at an output boundary.
- `RequestedOutcomes::equity()` returns ExactEquity; `called_utility(&GameConfig)`
  delegates its oriented complete counts to the private utility bridge, returning
  the existing ExpectedShowdownUtility with exact i128 S*(W-L), fixed N and actual
  config identity. BB value derives by negation and BB units use configured b.

All result fields are private/read-only; typed errors preserve count overflow,
invalid counts, wrong canonical association, asymmetric self reversal and utility
causes. No arbitrary-key/mapping constructors. Original overlap is rejected by
PrivateDeal/P2.1 rather than a duplicate card model. Repeated reconstruction and
different stack conversions are pure. No real all-in state is settled or mutated.

These are **supplied, unattested counts**: validation establishes arithmetic and
association consistency, not the correctness or origin of generated outcomes.
Historical values are references; synthetic values remain arithmetic fixtures.
No authenticated/genuine-source classification, manifest, loader or promotion API.
Existing ExpectedShowdownUtility already explicitly does not attest hand provenance;
the new wrapper/bridge documentation preserves that limitation. P2.3 owns attestation.

## Arithmetic and numerical boundaries

N<2^21, 2N<2^22. Valid u32 counts and exact equity intermediates fit comfortably;
use checked arithmetic and signed i128 before subtraction/multiplication.
For all accepted S<=2^52, |S*(W-L)|<2^73 fits i128. Reuse integer quotient/remainder
conversion, finiteness/bounds validation, negation and actual-blind division.
Do not clamp, manufacture ties or silently change accepted rounding behavior.

For representative S500/1000/1500,b100 and u=2^-53, quotient q, remainder r and
N are exactly representable. With a=u*(S+1)+u², chip error<=a; BB error is
`[a+u*(S+a)]/100`. Upward-rounded chip bounds are5.563e-14,1.112e-13,1.667e-13;
BB bounds1.112e-15,2.222e-15,3.332e-15. No sampled-equity uncertainty is introduced.
These bound conversion only, not downstream solver/response/reduction accuracy.
Maximum-stack tests must exercise the actual quotient/remainder path rather than
assuming the full numerator is exactly representable as f64.

## TDD, independent fixtures and workload allocation

After design approval: write the implementation plan, then RED/GREEN counts,
association/orientation, rational equity and utility stages. Create integration
target `matchup_outcomes`; use one shared structural-work ledger, no catalog builds.
Proposed new-target allocation<=4096 applications/invocation, below authorized10000.
Reuse sealed fixture mappings across arithmetic checks; all mapping/transform work
is charged through P2.1 budget. Zero new boards/evaluator/equity/solver work.
Existing ordinary `matchup_symmetry` catalog and evaluator/solver regressions retain
their separate authorization; do not add a catalog traversal for P2.2.

Historical B: construct canonical W975909,T5854,L730541 at key1672075. Original
As Kh/Qc Qd and global-equivalent Ac Kd/Qh Qs reconstruct W730541,L975909;
reverse reconstructs W975909,L730541. T5854,N1712304 unchanged. Expected exact
fractions1466936/3424608 and1957672/3424608; S1000 numerator-245368000/N equals
-15335500/107019 chips. S500/1500 reduced references-7667750/107019 and
-23003250/107019; test exact unreduced integer identities by cross multiplication.
Do not recompute equity.

Additional independently specified fixtures:

- All wins/losses/ties; balanced W=L with nonzero supplied T (synthetic only).
- Self-reversing As Kh/Ah Ks with W=L=856000,T304; asymmetric records rejected.
- W+T>N, u32::MAX combinations and checked-sum overflow; no partial publication.
- Wrong canonical class, repeated orientation reconstruction and exact numerator
  conservation; all24 Candidate-B suit images if included within the ledger.
- Minimum3/1/2, odd101/3/7, representative stacks, maximum2^52 and near-stack
  blinds; all-win/loss/tie and near-endpoint outcomes. Exact sign symmetry,
  actual-config BB conversion, finite outputs and |U|<=S. No genuine provenance
  inferred from agreement or valid counts.

Run the exact established ordinary suite with `--test matchup_outcomes` appended,
preserving all290 prior passes and three ignored workloads. Update only its test
selection in README/AGENTS/CI; retain platform/matrix/shell/toolchain/permissions.
Run fmt, Clippy, all-target check and diff/status. Fresh independent source and
mathematical review follows implementation; reviewers do not duplicate workloads.

## Planned changes and approval boundary

New: `src/matchup_outcomes.rs`, `tests/matchup_outcomes.rs`, this record.
Modify `src/lib.rs` for export; `src/utility.rs` only for the narrow private bridge
to unchanged conversion; minimal README/AGENTS/ADR-0008/index and P2.1 acceptance
records; CI ordinary selection only. No Cargo/dependency or accepted algorithm/
capacity changes, no source registry/serialization/provider/cache.

Fresh-context builder check (`p22_design_builder_check`) read this design and
relevant task/source and reported **nothing important left**, with no edits or
workload execution. The explicit owner implementation reply approves this concrete
design under Superpowers brainstorming and P2.2§9. No stage, commit, push, merge,
deployment or P2.3. Preparation checks above describe the preimplementation stage.

## P2.2 implementation plan

> For agentic workers: use superpowers:executing-plans inline with TDD.

**Goal:** validated supplied-count records, canonical/requested identity binding,
exact equity and unchanged accepted showdown utility conversion.
**Architecture:** one outcome module and a narrow crate-private utility bridge.
**Tech stack:** existing Rust1.100.1/edition2024, standard library only.
**Spec:** the approved design above and the owner's P2.2 request.

### Constraints and review focus

No EquityResult construction, provenance promotion, schema/provider/cache,
dependencies, accepted algorithm/capacity changes, genuine calculations or P2.3.
Continue the owner-specified existing feature branch; preserve preparation docs.
Review: u32 addition overflow before conservation checks; swapped historical
storage orientation; self-reversing unknown ties; mismatched sealed identities;
maximum-stack conversion endpoints and actual big-blind units. Tests below pin
each risk to independently specified arithmetic, without genuine workloads.

### A — Exact counts/equity

- [x] Add failing valid/invalid W,T, overflow, conservation and exact-equity tests
  in `tests/matchup_outcomes.rs` and observe RED.
- [x] Implement sealed ExactOutcomeCounts/ExactEquity and OutcomeError in new
  `src/matchup_outcomes.rs`; export only the module through `src/lib.rs`.
- [x] GREEN count boundary and rational numerator tests, no structural transforms.

### B — Canonical association and requested orientation

- [x] Add failing historical B/equivalent/reverse, repeated reconstruction,
  mismatched identity, synthetic symmetric/asymmetric self-reversal tests.
- [x] Implement CanonicalOutcomeRecord::new and for_mapping, RequestedOutcomes
  retaining original sealed mapping and oriented counts; no schema/provenance API.
- [x] GREEN small mapping fixtures/all24 suit images using one shared4096-app
  integration-target budget; record actual applications and zero catalog visits.

### C — Utility boundary

- [x] Add failing exact historical scaling, synthetic endpoints, minimum/odd/
  maximum/near-stack GameConfig and sign/actual-blind tests.
- [x] Add crate-private utility helper accepting u32 complete W/L/T and delegating
  to existing from_complete_counts/from_counts unchanged; RequestedOutcomes forwards
  oriented counts and preserves UtilityError as its cause.
- [x] GREEN exact i128/rational and independently expected f64 boundary assertions.

### D — Verification and independent review

- [x] Append matchup_outcomes to the identical README/AGENTS/CI ordinary selection;
  update current approval/API status minimally.
- [x] Execute ordinary suite once, fmt/Clippy/all-target check and diff/status.
  Preserve290 previous passes/3 ignored, no extra ignored or genuine workload.
- [x] Fresh independent mathematical/source review; resolve material findings,
  verify protected algorithms/CI scope and record actual workload/results/limits.
- [x] Stop for external review and owner acceptance; no stage/commit/push/P2.3.

Plan self-review: all required fixtures, failure boundaries, provenance and workload
constraints are covered. Explicit implementation approval authorizes inline work;
no second plan approval is requested. Final public names retain the design contracts.

## Executed implementation and verification

**PE6.4-P2.2 — READY FOR INDEPENDENT REVIEW.** External ChatGPT review and
explicit owner acceptance are pending. P2.3 has not begun.

### Actual public interfaces and invariants

The new `matchup_outcomes` module is exported from `src/lib.rs`:

| Type / API | Verified behavior |
|---|---|
| ExactOutcomeCounts::new(W:u32,T:u32) | Private two-u32 payload; checked sum/overflow and N-W-T validation, fixed N1712304. Invalid records cannot be published. |
| wins/losses/ties/total/signed_difference | Read-only authoritative counts and signed integer difference; losses are mathematically bounded by constructor validation. |
| ExactOutcomeCounts::equity / ExactEquity | Exact unreduced SB2W+T, BB2L+T, denominator2N. Numerators sum to2N; no floating equity table or approximate source. |
| CanonicalOutcomeRecord::new(mapping,canonical_counts) | Sealed full canonical identity association, counts explicitly in canonical orientation. Self-reversing mappings require W=L and preserve supplied T. |
| record.for_mapping(mapping) | Rejects mismatched canonical identity or inconsistent self-reversal association; swaps W/L only for Exchanged and preserves ties, denominator and original requested PrivateDeal. |
| RequestedOutcomes::mapping/counts/equity/called_utility | Immutable original association, reconstructed arithmetic and exact rational utility; config/actual big blind retained. No state settlement or equity invocation. |
| OutcomeError | Typed InvalidCounts, ArithmeticOverflow, CanonicalMismatch, AsymmetricSelfReversal and Utility cause; Display/Error retain original utility error. |

`src/utility.rs` adds only the crate-private
`utility_from_supplied_complete_counts(config,W:u32,L:u32,T:u32)` bridge. It creates
private arithmetic OutcomeCounts with the existing fixed denominator and calls
existing `from_complete_counts`, which calls unchanged `from_counts`. No public
raw-count utility boundary or EquityResult constructor was exposed. The existing
utility file with this added bridge removed is identical to baseline (after
line-ending normalization). Quotient/remainder conversion, finiteness/bounds checks,
zero-sum negation and actual-blind division remain unchanged.

All types are sealed/read-only; no unchecked canonical identity is accepted.
PrivateDeal and P2.1 retain card-overlap validation. The two-u32 payload is eight
logical bytes, not a finalized wire schema or complete associated-record size.
Repeated reconstruction is pure and leaves stored canonical counts unchanged.

### Historical reference and synthetic fixture results

Historical B was supplied, not regenerated: canonical W975909,T5854,L730541 at
key1672075. The original requested As Kh/Qc Qd and equivalent Ac Kd/Qh Qs recover
W730541,L975909,T5854. Reversed Qc Qd/As Kh recovers W975909,L730541,T5854.
All24 global suit images agree. Exact SB fractions are1466936/3424608 originally
and1957672/3424608 reversed; numerator conservation holds exactly.

| S (blinds50/100) | Exact original SB utility, reduced chips | Tested unreduced numerator / N |
|---:|---|---|
| 500 | -7667750/107019 | -122684000/1712304 |
| 1000 | -15335500/107019 | -245368000/1712304 |
| 1500 | -23003250/107019 | -368052000/1712304 |

Tests use exact integer cross multiplication for reduced fractions and exact sign
symmetry on reversal. T/N and original SB/BB association remain unchanged.

Separate synthetic arithmetic fixtures cover all wins/losses/ties, balanced
W=L856000 with nonzero T304, and the self-reversing As Kh/Ah Ks class. The latter
preserves T304 and yields zero exact utility; W856001,T304 is rejected for that
self-reversing class. Wrong canonical-class associations fail; reconstruction can
be repeated without reorienting or mutating the canonical source record.

Count failures cover W>N, T>N, W+T>N, u32::MAX inputs and checked-add overflow.
Synthetic utility configs cover3/1/2,101/3/7,500/1000/1500 with50/100,
S2^52 with1/2 and near-stack blinds, and S2^52-7 with near-stack blinds.
All-win/loss endpoints equal +/-S, ties/balanced results give0, and near-endpoint
outcomes remain finite/in bounds without clamping. For W570768,T0, the odd-chip
fixture independently gives -101/3 chips and -101/21 BB with the configured
seven-chip blind. BB chips/BB units are exact negations of SB readouts.

Maximum |S*(W-L)|<2^73 fits i128. Floating conversion is only through the accepted
utility boundary; q and r are integer-derived, avoiding a premature large-numerator
f64 cast. Representative conversion bounds are stated in the approved design
above and apply unchanged to this bridge. Exact counts remove sampling uncertainty,
not downstream solver/reach/response/reduction error. No solver numerical
certification or strategic EV/equilibrium claim is made.

### RED/GREEN evidence and actual new work

| Execution | Actual result | Charged structural applications |
|---|---|---:|
| A RED | 2 failed: valid counts rejected and wrong overflow behavior | 0 |
| A GREEN | 2 passed | 0 |
| B historical RED | Association scaffold missing after one sealed mapping | 48 |
| B mismatch/self-reversal RED | Association scaffold missing after two mappings | 96 |
| B GREEN | 5 passed | 1608 |
| C scaling RED | Utility scaffold missing after original/reversed mappings | 96 |
| C boundary RED | Utility scaffold missing after one mapping | 48 |
| C GREEN | 8 passed | 1800 |
| Final ordinary new target | 8 passed | 1800 |
| **New P2.2 total across development/verification** | **No new catalog work** | **5496** |

The two RED pairs' usage follows the completed sealed48-application mapping calls
before the observed scaffold failures; these are included, not treated as free.
All GREEN target totals were printed from the actual shared budget. No unexpected
behavioral failure required changing mathematical expectations or rounding rules.

Each full new target uses37 mappings*48+24 standalone global suit applications
=1800, below the approved4096 ceiling and authorized10000 maximum/invocation.
Shared mutex-protected accounting prevents independent per-test hidden budgets.
New compatible catalog visits/address checks are0. P2.2 source/tests never call
catalog construction, board enumeration, evaluator, genuine exact/range equity,
solver or dataset generation. Mapping scratch reports5120 scoped bytes, not process
resident memory; arithmetic records add only small fixed data. No cache/matrix.

The final ordinary suite also ran the unchanged accepted P2.1 structural target,
including its existing single complete catalog, and the accepted evaluator/solver
regressions under their separate authorization. That is distinct from the zero
new catalog/evaluator/solver workloads in P2.2; none was added or duplicated by
these new tests. No ignored workload or genuine CLI smoke was executed.

### Final ordinary and compiler evidence

Executed the established ordinary command with `--test matchup_outcomes` appended;
`-- --nocapture` was only for retained evidence:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes -- --nocapture
```

Exit0 across25 targets: **298 passed /0 failed /3 intentionally ignored**.
All290 earlier passes remain, with8 new integration tests. New target finished
in0.01s at harness precision. `cargo fmt --all -- --check`,
`cargo clippy --all-targets --locked -- -D warnings` and
`cargo check --all-targets --locked` each exited0. No warning suppression or
accepted algorithm changes. README/AGENTS/CI ordinary selections append the same
new target; CI platform/matrix/toolchain/shell/permissions/checks remain unchanged.

CI #74 (`48534593676`) is verified successful baseline evidence on both existing
platforms; no new remote CI exists for these uncommitted changes and no push occurred.
Supplemental local transcript: ignored `target/pe6-4-p2-2-ordinary.txt`, SHA256
`B4FF895748E038BC5E117EA5B2542052C78ADF5E7CFAEB392A700D7D577348C7`.
This tracked record retains executed counts, results and arithmetic references.

### Independent review and provenance limitations

Fresh-context `p22_implementation_review` inspected source/tests, actual bridge
and export diffs, sealed types, configs and independent mathematics:
**0 Critical /0 Important /0 Minor** findings. It independently confirmed historical
W-L=-245368, fractions/scaling, overflow and orientation logic, self-reversal
constraints, maximum-stack bound, unchanged utility conversion and1800-app count.
No review workloads or edits. The same fresh reviewer audited the final transcript
and hash, independently summed298/0/3 across25 targets, checked1800/5496 application
accounting, current approvals/provenance, source boundaries and CI/doc selections:
**0 Critical /0 Important /0 Minor** findings. No unresolved findings. Compiler/fmt
results were assessed from implementer evidence and not rerun by the reviewer.

Records contain **supplied unattested counts**. Their constructors check arithmetic
and sealed structural identity, not whether outcomes were genuinely generated or
whether supplied canonical counts are truthful. ExpectedShowdownUtility similarly
does not authenticate hand provenance. No certification flag, dataset identity,
manifest, loader, serializer, provider or promotion path is added. P2.3 owns source
attestation. Historical fixtures remain references, synthetic fixtures remain
arithmetic examples. External review and explicit owner acceptance of P2.2 remain
pending; internal review/tests are not automatic phase acceptance.

### Changed files and scope

New: `src/matchup_outcomes.rs`, `tests/matchup_outcomes.rs`, this focused record.
Modified: `src/lib.rs`, `src/utility.rs` (private bridge only), CI (one test-selection
addition), README, AGENTS, ADR-0008 approval addendum, ADR index and P2.1 acceptance
addendum. Prior P2.1 record is unchanged before its new owner-acceptance addendum;
ADR-0008 body from `## Context` is unchanged. Existing Card/Combo/chance/game/equity/
evaluator/symmetry/CFR/verification implementations and prior tests, Cargo files,
toolchain, approved product documents and roadmap are untouched.

No stage/commit/push/merge/deploy. No genuine generation or solver integration.
P2.3 remains unstarted and unauthorized. Stop for external independent review and
explicit owner acceptance.

### Final lightweight checks and Git status

`git diff --check` exited0; untracked source/tests/record also have no trailing
whitespace. Changed-document local Markdown links resolve. README/AGENTS/CI have
one identical ordinary selection. CI is exactly baseline plus the single appended
test target. Accepted conversion, historical P2.1 body and ADR-0008 mathematical
body preservation were checked directly against HEAD. Protected-file diff is empty
except the explicitly listed library export/private bridge and permitted CI line.

Git emitted its existing inaccessible user-global ignore and LF/CRLF warnings;
no configuration, permissions or development environment changes were made or
investigated. Final working tree has no staged files:

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M README.md
 M docs/decisions/ADR-0008-genuine-payoff-source.md
 M docs/decisions/README.md
 M docs/reviews/pe6-4-p2-1-canonical-matchup-mapping.md
 M src/lib.rs
 M src/utility.rs
?? docs/reviews/pe6-4-p2-2-exact-outcome-representation.md
?? src/matchup_outcomes.rs
?? tests/matchup_outcomes.rs
```
