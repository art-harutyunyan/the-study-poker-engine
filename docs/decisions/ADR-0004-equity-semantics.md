# ADR-0004 — Heads-up equity semantics

Status: Accepted for exact equity semantics and exact-first evaluation architecture.
Date: 2026-12-04
Decision owner: Product owner
Authorization: Explicit PE3 Task 1 instruction in this session.

**Approval boundary:** Sections 1–2 record the accepted mathematical contract and
initial architecture. Sections 3–6 propose APIs, range implementation policies,
resource limits and verification work for review. No resource envelope, cache,
sampling method, range implementation or later phase is approved by this ADR.
**PE3 Task 2 is blocked until the owner approves its precise API/control and
initial resource envelope and separately authorizes implementation.**

## 1. Accepted exact showdown semantics

The initial calculation is preflop heads-up showdown equity for two supplied
exact, compatible `Combo` values in the standard uniformly shuffled 52-card
Texas Hold'em deck. Each Combo already contains two distinct validated Cards.
The opposing combos must be disjoint; their union contains exactly four cards.
Remove only those four cards, leaving 48. No additional dead cards, partial
boards, extra players, rake, side pots or betting decisions are supported.

Every unordered five-card board from those 48 cards is equally probable:

`N = C(48,5) = 48*47*46*45*44/120 = 1,712,304`.

Use deterministic ascending-ID board order, with each legal board visited once.
For Hero's perspective let `W`, `L`, `T` be wins, losses and ties:

- `W + L + T = N = 1,712,304`, all exact `u64` integers.
- `H2 = 2*W + T`, `V2 = 2*L + T`, `D2 = 2*N`.
- `H2 + V2 = D2` exactly; each numerator lies in `0..=D2`.
- Hero equity is the rational `H2/D2`, Villain equity is `V2/D2`.
- Convert at the boundary as `H2 as f64 / D2 as f64` and likewise for Villain.
  Never truncate `T/2` using integer division. These `f64` values approximate
  the rational values; retained counts/numerators are the exact evidence.

All counts and doubled numerators fit far below `u64` limits and `2^53`, so their
conversion to `f64` is exact; division generally is not. Planned fixed-pair
verification requires `abs(hero_equity + villain_equity - 1) <= 4*f64::EPSILON`
(about `8.882e-16`). This predeclared absolute bound covers the two divisions
and addition of values in [0,1]; exact integer conservation is the primary check.
Do not relax the tolerance to accommodate a failure.

Swapping players preserves the legal board set and N/T, exchanges W with L,
and exchanges H2 with V2. Thus `equity(A,B)+equity(B,A)=1` as rational values;
floating-point checks use the bound above. Both API orientations count actual
wins/losses from their supplied Hero perspective.

Equity is dimensionless showdown share, independent of blinds, stacks and
tournament payouts. It is not a chip-EV payoff, recommendation, range posterior
or solving result. Chip utility and betting belong to the separate PE4 contract.
The ordered private-deal chance law in mathematical §12 is a separate weighting
of compatible hole-card assignments; it must not be multiplied into this
conditional fixed-pair board equity.

## 2. Accepted exact-first architecture

Use the existing Card/Combo model and `evaluate_best(&[Card])` to compare the two
seven-card hands on each board. Retain only the remaining deck, board/index
state, two seven-card arrays and scalar counters: streaming O(1) working state.
No per-board result archive, global matrix, cache, approximation, parallelism,
cloud/paid service, external evaluator dependency or alternate card encoding.

One matchup visits 1,712,304 boards and makes 3,424,608 seven-card evaluator calls.
All ordered compatible hole pairs number `1326*1225 = 1,624,350`; naive independent
enumeration would visit **2,781,381,002,400 boards** before symmetry reduction.
Do not attempt full precomputation. Caching, sampling, symmetry reduction and
larger batches need separate evidence and explicit approval, starting in Task 4.

## 3. Proposed result/API and typed errors (not implemented)

The minimal conceptual operation is `exact_equity(hero, villain)`. To make stop
and cancellation requirements explicit, the proposed executable signature adds
one execution-control argument, rather than hiding a global or unlimited policy:

```rust,ignore
pub fn exact_equity(
    hero: Combo,
    villain: Combo,
    control: &EquityControl<'_>,
) -> Result<EquityResult, EquityError>;
```

This is a proposal, not an existing public API. `EquityControl<'a>` is proposed
to borrow an `AtomicBool` cancellation flag and hold an absolute `Instant`
deadline; construction takes both explicitly. It contains no default unbounded
mode. The owner must review this small addition to the suggested two-argument
interface before Task 2. `Instant` is process-local, never an artifact identity.

`EquityResult` has private `u64` wins/losses/ties/total_boards and no unchecked
public constructor or mutable fields. Read-only methods: `wins()`, `losses()`,
`ties()`, `total_boards()`, `hero_twice_numerator()`,
`villain_twice_numerator()`, `hero_equity()->f64`, `villain_equity()->f64`.
The exact denominator is `2*total_boards()`. Results are published only after
full traversal, count/conservation validation and final control checks.

Proposed `EquityError` cases, all with descriptive Display and standard Error:

| Case | Payload/meaning |
| --- | --- |
| `OverlappingHoleCards` | A shared Card; report the lowest shared ID if two overlap |
| `BoardCountMismatch` | Expected and observed `u64` board counts |
| `CounterInvariantViolation` | Observed W/L/T/N; disallow overflow or conservation failure |
| `EvaluatorFailure` | Existing `EvalError` as cause, with failing board context |
| `Cancelled` | Completed-board count, no partial EquityResult |
| `DeadlineExceeded` | Completed-board count, no partial EquityResult |

Validation order: check Combo overlap first, then cancellation/deadline before
constructing boards; poll controls during traversal and immediately before
publishing the validated complete result. Existing Combo constructors continue
to own intra-combo duplicate rejection. Fixed model assumptions are encoded by
the narrow API: no known-board/dead-card/game configuration parameters exist to
silently coerce. A request for one of those unsupported models is rejected at
its future boundary, which requires a separate contract; no fake support now.
No invalid or aborted request returns equity zero or a partial result as exact.

## 4. Subsequent blocker-conditioned range design

For fixed Hero h, source weight w(v) over exact Villain Combo identities:

`a(v) = w(v)` if disjoint(h,v), otherwise `a(v)=0`;
`Z = sum_v a(v) > 0`; `p(v|h,legal)=a(v)/Z`;
`range_equity(h)=sum_v p(v|h,legal)*exact_equity(h,v)`.

This records the specification's conditioning formula. Initial range scope is
fixed Hero versus weighted exact Villain combos. No naive 169-class average,
range-versus-range, reach-conditioned frequencies or class export aggregation.
Source weights need not sum to one and are not themselves the conditioned
probabilities. No Range type is implemented or authorized by Task 1.

Proposed Task 3 validation and numerical policy, requiring review before code:

- Validate every entry before blocking: weights finite and nonnegative; zero is
  allowed, negative/NaN/infinite values fail even when blocked.
- Reject any repeated canonical Combo identity, including zero-weight or blocked
  duplicates and reversed constructor inputs. Never silently sum duplicate rows.
- Reject empty input and ranges with no compatible positive mass with a typed
  `EmptyRange` or `NoCompatiblePositiveWeight`; neither means equity zero.
- Maximum inventory is 1,326 unique exact combos. Sort by `(low_id,high_id)` before
  deterministic filtering, normalization and accumulation.
- To avoid sum overflow for finite weights, divide compatible positive weights
  by their largest value, then use compensated `f64` summation for the denominator
  and weighted numerator. At least one scaled weight is one, so Z stays positive.
  Reject a positive source weight that underflows to zero during scaling or
  normalization with `WeightDynamicRangeUnsupported`; do not silently erase it.
- Proposed normalized-sum and [0,1] checks use absolute `1e-12`, with independent
  high-precision/analytic fixtures and a summation-error argument required before
  adoption. This range numerical policy is proposed, not frozen by exact equity
  acceptance; no claim of exact floating-point range arithmetic.
- Exact fixed-pair counts remain exact; the range weighted mean is a normalized
  `f64` calculation. Preserve source weights, conditioning identity and method
  metadata in evidence. No sampled equity is introduced.
- Before any exact calls, count compatible positive entries against a separately
  approved range execution budget. Reject `MatchupBudgetExceeded` before work
  if it exceeds the budget. The initial single-matchup envelope does not authorize
  a 1,225-opponent computation. Numerical/validation tests can use analytic known
  values without launching a large exact-range job.

Additional proposed range errors: `DuplicateCombo`, `InvalidWeight` (with Combo
and value), and `NumericalInvariantViolation`; propagate fixed-pair/control errors.
Any future range API/control signature is settled with Task 3 authorization,
before implementation. Cache reuse is not an implicit execution permission.

## 5. Proposed initial resource envelope — owner approval REQUIRED

The PE2 [acceptance report](../reviews/pe2-final-acceptance.md) measured about
681,997 seven-card calls/sec in release and 20,786/sec in debug over small hot
fixtures. Its approximately 5.02-second bare-evaluator illustration excludes
board generation and real workload effects; it is not measured equity throughput.
Available RAM and peak process memory were not measured there. No new measurement
or equity experiment is performed in Task 1.

| Limit | Proposal only |
| --- | --- |
| Matchups per run | Exactly one explicitly supplied compatible pair; no batch |
| Initial verification set | At most three sequential runs: A/B, B/A, repeated A/B |
| Runtime per run | Hard 120 seconds after compilation; cooperative deadline 115 seconds, up to 5 seconds cleanup |
| Aggregate initial runtime | At most 360 seconds for the three-run set; never parallel |
| Process memory | 512 MiB peak resident/working-set cap for the evaluator child; algorithm state target below 1 MiB |
| Disk | At most 1 MiB logs/temporary data per run, 3 MiB aggregate; no board files |
| Build mode | Full first-pair experiments release only; debug remains for small correctness fixtures |

Compilation/Cargo target artifacts are outside the experiment runtime/disk
accounting and must be reported separately. No claim that the proposed limits
are currently met. The owner must approve values, measurement mechanism and
initial pair identity before Task 2. If approval covers fewer runs, stop at that
count; repeat/swap experiments require remaining explicit authorization.

Proposed enforcement: a reviewed test-process supervisor samples the evaluator
child working set at most 250 ms apart, tracks disk/log bytes, and requests
cancellation on memory/disk violation. Production polls cancellation and deadline
on entry, at most every 1,024 boards, and before return. Ctrl+C requests the same
cancellation flag where the harness can support it; process termination is the
fallback. The supervisor terminates the child by the 120-second hard limit if
cooperative stop fails. The 250 ms monitor interval and in-flight evaluator call
allow detection latency; caps are stop triggers, not claims of instantaneous
physical memory enforcement. Choose/test a working platform mechanism before
launch; if unavailable, do not start the full run or bypass the controls.

Abort records include source SHA, oriented combo IDs, expected/completed boards,
build/OS/toolchain, elapsed time, measured peak working set and termination reason
(deadline/cancel/memory/disk). No result is published and no automatic retry or
budget increase follows a violation. A late cancellation/deadline is still an
error. This is proposed dev-test execution control, not a new CLI or service.

## 6. Independent verification and subsequent decisions

The [PE3 plan](../plans/pe3-equity-plan.md) separates five tasks and approvals.
Required checks include independent `C(48,5)` derivation; legal-card exclusion,
monotonic/unique complete boards; counter and doubled-numerator conservation;
half ties; actual player-swap runs; deterministic repeats; independently specified
winning/tied boards; cancellation/overlap and invariant failures; and independent
range conditioning fixtures.

For an equity oracle, later use a distinct board traversal and the PE2 independent
reference evaluator, not production `evaluate_best`. Safely move `OracleRank`,
`oracle_five` and `oracle_best` into `tests/support/reference_evaluator.rs` under
Task 5 review, keeping their golden tests and prohibiting production calls from
the reference. Test support is not a runtime dependency. First use controlled
fixtures or bounded partial-board checks with independently known expectations;
any full reference matchup needs a separately approved resource envelope because
the allocation-heavy reference's runtime has not been measured.

A future whole-matchup golden is Ac/Ad versus Ah/As: swapping c with h and d
with s exchanges the players and bijects legal boards, so W=L and each rational
equity is 1/2; this does not predict T or claim an execution now. Final independent
preflop verification must also compare at least one complete fixed-pair count
result against a full separate reference calculation or an approved external
exact oracle. If its budget/provenance is unavailable, report the final gate as
incomplete rather than promote partial-board sampling to full equity evidence.

Mathematical derivations are not execution evidence; source review is not a run;
the same traversal/evaluator cannot certify itself as an independent oracle.
External oracle comparisons need matched deck/tie/known-card rules and provenance
and would be separate evidence. PE2's authored reference is not an external source.
No equity results or external oracle results exist from this task. No PE4 starts
automatically.

## References

- [Mathematical specification §§4,9,10,12](../specifications/mathematical-specification.md)
- [Architecture](../architecture/technical-architecture.md)
- [PRD](../PRD/poker-engine-prd.md)
- [Roadmap](../plans/implementation-roadmap.md)
- [Card conventions](ADR-0002-card-representation.md)
- [Evaluator architecture](ADR-0003-hand-evaluator.md)
