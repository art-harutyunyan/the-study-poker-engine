# PE3 Task 3A — weighted range validation and blocker conditioning

Date: 2026-12-04. Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Baseline: `5582fdf42f794aebbe7d93f49ba63b90adce832e`; initially completely clean.
Active toolchain: `1.100.1-x86_64-pc-windows-msvc`, rustc
`1.100.1 (20ddd0171 2026-11-25)` on Windows.

## Scope and execution ledger

The owner accepts Task 2 within its one-matchup scope and explicitly approves
ADR-0004 §4 validation/numerical policy for conditioning only. The supplied
Task 3A design, ordered test-first steps and existing PE3 plan govern this work.
Only four authorized files change: new `src/ranges.rs`, new
`tests/range_equity.rs`, this report, and one `pub mod ranges` export in
`src/lib.rs`. Historical evidence and accepted contracts remain unchanged.

Ruling: execute the supplied detailed design/plan in the requested existing
checkout and keep the ledger here, without extra design/plan/worktree files or
commits, respecting the explicit four-file scope. Cost if wrong: different API
preferences need owner review before integration; no execution permission follows.

- [x] Inspect source contracts, instructions, approved baseline and toolchain.
- [x] Independent conditioning and validation fixtures RED → GREEN.
- [x] Synthetic invalid-probability guard fixtures RED → GREEN.
- [x] Full Cargo gate, final scope/whitespace checks and independent review.

## Public API and error policy

`WeightedRange::try_from_entries(&[(Combo, f64)]) -> Result<Self, RangeEquityError>`
stores private canonical `(low_id,high_id)` ordered entries. `entries()` returns
an immutable slice of source weights. Construction preserves source float bits,
including signed zero, and does not require normalized input.

`WeightedRange::conditioned_for(hero: Combo) -> Result<ConditionedRange, RangeEquityError>`
returns private validated state; `ConditionedRange::entries()` exposes an
immutable slice of positive compatible probabilities, and `hero()` binds that
distribution to the exact conditioning identity for later consumers. Neither
type has an unchecked constructor or mutable accessor. Cloning preserves state.

Errors implement Display and std Error: EmptyRange, DuplicateCombo (Combo),
InvalidWeight (Combo and original f64), NoCompatiblePositiveWeight (Hero),
WeightDynamicRangeUnsupported (affected Combo), NumericalInvariantViolation
(operation context). There is no equity result or successful empty distribution.

Deterministic precedence is empty input, lowest canonical duplicate, then lowest
canonical invalid weight. Duplicates are detected before any filtering, including
zero, blocked and reversed-constructor duplicates; no rows are merged. Negative
finite values and all nonfinite values are rejected even on blocked identities.
Both signed zeros are valid and excluded from conditional mass. Unique validated
Combo identities inherently cap successful ranges at C(52,2)=1,326; no additional
encoding or arbitrary inventory limit is introduced.

## Conditioning mathematics and numerical decisions

For fixed Hero h, a(v)=w(v) when disjoint(h,v), otherwise zero. Require
Z=sum(a)>0. Retain only compatible positive entries, with p(v)=a(v)/Z.
Source weights remain unchanged across successful and failed conditioning.

Implementation uses s=max compatible positive weight, x(v)=w(v)/s,
D=NeumaierSum(x), p(v)=x(v)/D, all in canonical order. Thus 1≤D≤1,225 for a
conditioned standard-deck range, so the scaled denominator cannot overflow or
underflow. No raw source sum is needed, even if it would exceed f64::MAX.
Neumaier compensation is also used to verify the final probability sum.

`NORMALIZATION_TOLERANCE` is predeclared as absolute 1e-12. Every final probability
must be finite and in (0,1], and the compensated sum must be within that tolerance
of one. No clamping or tolerance widening. A positive contribution rounding to
zero in either division returns WeightDynamicRangeUnsupported; no mass is
silently dropped. Nonzero subnormals remain approximate: strict relative accuracy
is not promised. Ratios between widely separated positive values may be rounded.

Error-budget rationale: at most 1,225 compatible positive entries, bounded scaled
sum and nonnegative terms avoid cancellation/overflow. Even the usual naive
normal-range accumulation bound γ1224≈1.36e-13 is below 1e-12; compensated
summation reduces that accumulation error further. Division roundoff and absolute
subnormal errors are small relative to the fixed absolute check, which is always
enforced at runtime. This is not a claim of exact rational floating arithmetic.

## Independent fixtures and RED/GREEN

Before behavior, 13 integration tests compiled and all failed at intentional
constructor/conditioning/Display stubs. Two private numerical-validation tests
also failed at a permissive stub before the guards were implemented.

Initial implementation: 11 integration tests passed, two failed because the test
expected bitwise rational 3/5. Approved scaling computes 0.6000000000000001,
not the rounded direct division 0.6. Corrected that test expectation to the
predeclared 1e-12 absolute comparison; the production policy and tolerance were
unchanged. Bitwise permutation/repeat and power-of-two scale checks remain.
Final focused runs: 13 integration tests passed (0.01 s), two unit tests passed.

Independent expectations include:

- Ac Ad blocks Ac Kc weight 5; Ah As weight 2 and Kd Ks weight 3 yield 2/5,3/5.
  A separate 2,3,5 fixture yields 1/5,3/10,1/2 without prenormalization.
- All six permutations of three source rows and repeated calls give identical
  canonical results and probability bits. Original source bits are preserved.
- Equal f64::MAX, minimum normal and minimum subnormal weights yield 1/2 each.
  Common exact power-of-two scales ±900 preserve output bits for weights 2,3.
- A representable 2^-1000 contribution remains present. Blocked f64::MAX cannot
  determine the scale of two minimum-subnormal compatible weights.
- Minimum-subnormal/f64::MAX fails scaling; minimum-subnormal with two unit
  weights fails normalization. Both return the affected Combo's dynamic error.
- C(52,2)=52*51/2=1,326; C(50,2)=50*49/2=1,225; blocked=2*50+1=101.
  Full inventory tests use three Hero identities and independent card exclusion.
- One unit weight plus 1,224 weights 2^-54 has exact scaled total
  1+306*2^-52. Expected probabilities verify compensation retains small terms.
- Synthetic nonfinite/out-of-range/empty/bad-sum probability states fail closed;
  tests exercise both sides of the fixed tolerance without changing it.

## Verification and independent review

| Command | Actual result |
| --- | --- |
| `cargo test --locked --test range_equity` | PASS: 13 passed, 0 failed |
| `cargo test --locked --lib ranges::tests` | PASS: 2 passed, 0 failed |
| `cargo test --locked` | PASS: 108 passed, 0 failed, 5 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and all three new-file whitespace checks | PASS |
| Final source diff/status inspection | Exactly the four authorized files, all unstaged |

All 93 existing correctness tests continue passing; 13 integration and two unit
tests account for the increase to 108. After adding explicit source-bit assertions
for construction and failed conditioning, the focused suite passed again and the
entire ordinary Cargo gate was repeated successfully. Final census duration was
8.14 s and differential group 1.42 s; these are unchanged evaluator regressions,
not equity workloads. Full gate output is retained outside experiment accounting
at `C:\Users\Lenovo\AppData\Local\Temp\pe3-task3a-cargo-gate.log`.

Independent read-only reviewer `range_conditioning_review` reported Critical 0,
Important 0, Minor 0. The reviewer checked source validation and precedence,
duplicates, blocker filtering before scaling, compensated sums and guards,
underflow/overflow, deterministic order, encapsulation, analytic fixtures and
scope against ADR-0004 §4 and specification §4. The reviewer did not rerun tests
or assess the then-pending final gate/report updates; those are author-executed
observations above. No review finding remains open or deferred. Actual range
equity, remote CI, and later whole-pair oracle agreement were not assessed and
remain outside this conditioning-only task; assuming those passed would require
evidence and separate execution authorization.

HEAD remains `5582fdf42f794aebbe7d93f49ba63b90adce832e`. Final status:

```text
 M src/lib.rs
?? docs/reviews/pe3-task3a-evidence.md
?? src/ranges.rs
?? tests/range_equity.rs
```

No files are staged. Tracked source diff is only the module export; complete new
source/tests were also inspected. Git global-ignore permission and line-ending
warnings were nonfatal. No historical report, contract, Cargo file or existing
implementation/test was changed. Task 3A recommendation: PASS / ready for owner
review and acceptance within conditioning-only scope; no Task 3A blocker found.

No range equity or additional full exact-pair equity has been calculated.
No ignored supervisor/full-matchup test is invoked and no authorization is set.
The new module/tests import only Card/Combo and range functionality; they do not
integrate any evaluator, exact-pair provider or supervisor.

## Task 3B preparation and remaining gates

Recommendation only: a separately approved Task 3B consumer can use the stored
Hero and immutable canonical probabilities with checked complete exact-pair
results, accumulating weighted shares with compensation. Approve its API and
explicit request-wide cancellation/deadline, maximum exact-call count and
resource supervision before implementation/execution. Preflight the entire
compatible-positive inventory against that budget before any call; never infer
permission for a 1,225-matchup batch from a successful conditioning operation.
Cheap aggregation tests can use independently specified analytic result fixtures.
Any production provider abstraction or test seam must be separately reviewed.

No aggregation equation, range-equity API/control/result/provider, runtime
matchup, cache, sampling, strategy or class range is implemented. Task 3B is
not authorized and execution-budget approval is outstanding. Existing Task 2
results do not grant repeat/swap or independent-oracle workload authorization.
No dependency, evaluator, equity mathematics, execution guard or PokerCoachApp
change, commit, push, merge, deploy or next-phase work occurs.
