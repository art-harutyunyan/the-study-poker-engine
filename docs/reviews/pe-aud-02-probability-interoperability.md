# PE-AUD-02 — Probability interoperability correction

Date: 2026-12-12. Accepted starting checkpoint:
`2d73ab8439eb4dba52fc15076869d949d1cf88fe`, branch
`feature/pe6-independent-verification`. PR #9 is open/unmerged at that revision;
CI #89 (48881036856) passed. Starting tree clean, baseline318/0/6.
The owner accepts PE-AUD-01 and P2.6-B/R1 within implemented/synthetic scope.
Genuine generation/scaling/crash durability remain unverified and unauthorized.

## Scoped design and implementation plan

The owner explicitly approves the additive pair-preserving correction. This
record selects its routine implementation details; no tolerance, CFR update,
game, quality criterion or public strategy wire change is proposed.

1. Reproduce valid decimal/internal-pair adapter failures with TDD.
2. Add `ActionPolicy::from_pairs` taking complete `(Combo,[fold,primary])` entries.
   Store both checked components; retain scalar `new` semantics `[1-primary,primary]`.
   Both components must be finite/in[0,1], sum within existing1e-12. No repair,
   floor, clamp or reverse-complement conversion. Existing typed errors remain.
   Convert Profile from actual BinaryStrategy components, not a reconstructed pair.
3. PE4 mixtures use both components. Conditional SB evaluation obtains independent
   call and fold mass in its existing compatible scan, including no-call cases.
   Whole-game SB folds use stored folds; BB folds sum stored fold values. To
   preserve sparse behavior, sum caller folds in the existing payoff loop and
   include unit-fold/noncaller hands by an exact integer count; scan only exceptional
   noncaller entries whose retained fold differs from1. Charge those visits to
   existing traversal budgets. Never derive fold mass from1 minus rounded call mass.
4. Keep conditioning on primary actions, legitimate information and independent
   terminal algebra. Assess the all-zero-opponent BR shortcut for pair semantics.
   CFR/update/average internals, HU evaluation, quality identities remain unchanged.
5. Test decimals/endpoints, internal ratios/learned averages, both roles, invalid
   pairs/coverage, tiny branch-sensitive utilities, general supplied value and
   selected legal responses/terminal checks. Reuse existing training fixtures.
   New tests use small sparse supplied models (no dense nonconstant milestone),
   at most30000 counted visits and30000 payoff attempts per new sparse test group;
   existing target budgets/caps remain unchanged unless explicit accounting of
   newly required fold-only work is necessary. No public runtime cap expansion.
6. Run focused verification, one applicable ordinary selection, format/Clippy/
   compilation/Git checks and one fresh focused independent source/evidence review.

The [original audit](independent-audit-2026-12-11.md) remains unchanged. ADR-0005's
scalar semantics and ADR-0006's distinct external/internal construction remain
intact; the owner's additive checked verification boundary retains actual pairs.
Preservation does not promise representable weighted products/reductions. Existing
typed underflow/dynamic-range and calculation failures remain valid outcomes.

## Actual RED / GREEN evidence

- Original RED: `cargo test --locked --test hu_cfr aud02_decimal_and_internal_pairs_survive_profile_conversion -- --nocapture`
  failed 0 passed / 1 failed at the decimal conversion with `Input(PolicyRepresentation)`.
  After the checked-pair adapter, the same test passed 1/0.
- Downstream RED: `cargo test --locked --test fixed_policy aud02_ -- --nocapture`
  failed all three new tests: tiny own-fold mixture and aggregate BB-fold reach
  were erased, and exceptional fold-only work was not charged. After the algebra
  correction all three passed. The new chance test passed 1/0 and the new
  policy-value tests passed 2/0.
- The six-target focused run (`chance`, `information`, `fixed_policy`, `hu_cfr`,
  `policy_value`, `best_response`, with `--locked -- --nocapture`) initially
  reported 74 passed / 1 failed. It exposed another obsolete expectation that a
  minimum-subnormal fold must fail Profile conversion. That assertion now checks
  exact retention followed by the legitimate zero-capacity payoff error; its
  focused recheck passed 1/0. This was not an ignored numerical failure: separate
  true weighted-product underflow tests remain, and the ordinary suite below
  subsequently passed every affected target.

## Representation and affected algebra

`chance::ActionPolicy` privately stores both components and offers additive
`from_pairs`, `probabilities` and `paired_entries` APIs. Scalar `new`, primary
`probability`/`entries`, validation ordering, complete canonical coverage and
existing error variants remain compatible. Pair normalization uses the existing
1e-12 tolerance; neither component is normalized, clamped or reconstructed.

`Profile::action_policy` copies actual BinaryStrategy components. CFR external
construction, internal regret ratios and average accumulation remain unchanged.
`information` adds only a crate-private, SB-observation-validated fold-reach path.
`fixed_policy` uses retained pairs for own mixtures, independent conditional call
and fold mass, SB-fold terminal mass and BB folds after a shove. Whole-game
unit-fold rows use an integer cardinality complement, not subtraction of rounded
probabilities. Exceptional nonunit zero-call rows consume traversal visits but
never payoff callbacks. BR's no-opponent-call shortcut additionally requires
unit opponent folds when computing SB values. Its legitimate own-information
selection and independent response terminal re-evaluation remain intact.

HU traversal/arithmetic/results, policy-value adapters and quality definitions
were inspected: their existing actual-pair arithmetic needed no change. No CFR
traversal replaces independent terminal algebra.

## Regression coverage and numerical limits

- Both roles retain actual 0.1/0.9, 0.2/0.8, 1/6–5/6, 0.5/0.5 and endpoint pairs.
  Internally computed ratios, existing 100-step averages and the existing
  three-step verification trajectory check exact component equality. A sparse
  fixture uses the latter's actual learned components through general supplied
  evaluation (1 visit / 1 callback), with independently derived terminal value.
- General decimal values and selected legal SB/BB response rows use independent
  payoff/branch expectations: 2,455 total visits / 7 callbacks. Complete response
  and terminal checks added here use structural-zero paths (0 visits/callbacks).
  Complete nonconstant dense response verification remains unexecuted.
- Tiny components in both directions, including minimum subnormals, survive the
  representation boundary. Branch-sensitive 1e-20 tests assert nonzero relative
  results: own mixtures, conditional fold reach and whole-game SB/BB fold masses.
  A general tiny-fold fixture uses 1,225 visits / 1,225 callbacks; exceptional
  fold-only work uses 1 visit / 0 callbacks and fails explicitly at zero budget.
- Invalid/nonfinite/boundedness/normalization, duplicate/missing coverage and role
  errors remain covered. Obsolete guard-rejection tests now assert exact retained
  pairs; genuine unrepresentable weighted products still return typed errors.
  Preservation of an input component does not guarantee representable later
  averages/products. Near-normalized input may still fail downstream conservation;
  accepted tolerances are unchanged. No solver-wide numerical certification,
  supplied-payoff provenance or genuine strategy acceptance follows.

## Ordinary and static verification

Executed once after focused corrections, exit 0:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator -- --nocapture
```

**27 target result blocks: 325 passed / 0 failed / 6 intentionally ignored**
(seven new tests above the accepted 318 baseline). Mandatory census passed all
2,598,960 five-card hands. Ordinary and focused local transcripts are disposable
`target/pe-aud-02-ordinary.txt` and `target/pe-aud-02-focused.txt`; this repository
record retains the commands/results without claiming external artifact retention.
Clippy (`--all-targets --locked -- -D warnings`) and compilation
(`check --all-targets --locked`) passed, exit 0. Final
`cargo fmt --all -- --check` and `git diff --check` passed, exit 0.

Retrieved baseline CI #89 passed both jobs, each 318/0/6. It does not cover this
uncommitted correction; no new remote CI was initiated.

## Exact change scope and disposition

- Production: `src/chance.rs`, `src/information.rs`, `src/fixed_policy.rs`,
  `src/hu_cfr/mod.rs`, `src/verification/best_response.rs`.
- Regressions: `tests/chance.rs`, `tests/fixed_policy.rs`, `tests/hu_cfr.rs`,
  `tests/policy_value.rs`, `tests/best_response.rs`.
- Documentation: `AGENTS.md`, `PROJECT_STATUS.md`, `docs/plans/audit-remediation.md`
  and this record. The scoped AGENTS safeguard now requires preserving actual
  pairs instead of the superseded guard. Original audits/history remain intact.

Fresh focused independent source/test and final evidence review reports
**0 Critical / 0 Important / 0 Minor unresolved findings**. The reviewer inspected
the actual pair boundaries, downstream algebra, relevant existing contracts and
new regressions, and independently reconciled the complete ordinary transcript.
RED/static exit results were assessed from implementer evidence. The reviewer
ran no tests, builds, hashes or mathematical workloads and made no edits.
Recommend AUD-01 closure upon owner acceptance of this scoped correction.
No genuine equity, generation,
benchmark, new expensive trajectory, runtime-cap expansion or later phase ran.
PE-AUD-03 and all other follow-up work remain separately authorized tasks.

Final Git inspection: HEAD/branch unchanged from the starting checkpoint; index
empty, 13 modified tracked files and this one new untracked record, exactly as
listed above. Existing CRLF-conversion warnings and an inaccessible external
user-ignore file were reported; no Git configuration or environment was changed.
No staging, commit, push, merge or deployment occurred.
