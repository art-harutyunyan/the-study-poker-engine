# PE3 Task 3B — bounded range equity aggregation

Date: 2026-12-04. Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Baseline HEAD: `2c417a7df62a33275b6250e31b1a1bf4afe6026f`; initially clean.
Windows, Rust `1.100.1-x86_64-pc-windows-msvc`, rustc
`1.100.1 (20ddd0171 2026-11-25)`.
Baseline `cargo test --locked`: 108 passed, 0 failed, 5 ignored, 0 doc tests.

## Scope and execution ledger

The supplied Task 3B request authorizes code and cheap synthetic tests only.
The accepted Task 3A conditioning and exact-equity kernel remain unchanged.
Modified `src/ranges.rs`, appended tests to `tests/range_equity.rs`, created this
report. No lib export, dependency, historical report, ADR, plan, exact kernel,
Card/Combo, evaluator or supervisor change is needed.

Ruling: use the owner's detailed Task 3B design and test-first sequence in the
requested existing checkout, retaining the ledger here without extra planning
files/worktrees or commits. Cost if wrong: API preferences require review before
integration; this implementation grants no experimental execution permission.

- [x] Preflight baseline, source contracts, instructions and ordinary regression.
- [x] Synthetic aggregation, budget, stop and error tests RED → GREEN.
- [x] Invalid probability/contribution/aggregate guards RED → GREEN.
- [x] Required full gate and diff/scope checks.
- [x] Independent review (replacement completed after initial service limit).

## Public API, controls and budgets

```rust,ignore
RangeEquityControl::new(&AtomicBool, Instant, usize)
    -> Result<RangeEquityControl<'_>, RangeEvaluationError>
range_equity(Combo, &WeightedRange, &RangeEquityControl<'_>)
    -> Result<RangeEquityResult, RangeEvaluationError>
```

The control owns an existing `EquityControl` constructed once from the same
borrowed flag and absolute deadline retained for request checks. Exact control's
private polling method cannot be called from ranges; retaining these two inputs
allows before/after/publication checks without modifying the approved kernel.
No deadline is reset and cancellation precedes deadline. There is no Default,
unbounded mode, public mutable state or arbitrary public provider.

Constructor accepts maxima 0 or 1 only; larger maxima return
UnapprovedRequestedMatchups with requested/approved counts. Request preflight
conditions the already validated immutable source, counts all compatible positive
entries, redundantly checks the hard one-matchup policy, and checks the entire
required count against the budget before invoking any provider. A 1,225-hand
workload cannot start its first exact calculation. Zero budget fails closed.

The public operation always delegates to production `exact_equity` with its
embedded shared control, consuming only the checked `EquityResult::hero_equity()`
accessor. No fabricated exact result constructor exists. Private provider and
pure aggregation helpers allow synthetic tests; only pure private helper tests
exercise multi-hand arithmetic. They do not bypass the public execution budget.

`RangeEquityResult` has private fields and read-only `hero_equity()`,
`villain_equity()`, `compatible_positive_count()` and
`completed_exact_matchups()`. Results are published only after all required
successful calls, numeric validation and a final request control check. No
synthetic W/L/T totals, successful empty distribution or partial result is exposed.

## Errors and numerical policy

Task 3A `RangeEquityError` remains intact. Separate `RangeEvaluationError` covers
Conditioning, UnapprovedRequestedMatchups, MatchupBudgetExceeded,
ExactMatchup (opponent and original EquityError), InvalidPairEquity,
NumericalInvariantViolation, and request-level Cancelled/DeadlineExceeded
(completed matchup count). Display is descriptive; Error::source preserves the
structured conditioning/exact error and nested evaluator cause. Underlying exact
cancellation/deadline retains its original completed-board count; request-level
stops report matchup counts without inventing board progress.

After Task 3A conditioning p(v)=w(v)/Z over compatible positive mass,
E_H=sum(p(v)*e(v)), E_V=1-E_H. Canonical deterministic iteration and Neumaier
compensated summation are used. Probability validation precedes any provider;
pair equities and contributions must be finite and in [0,1]. Positive products
that round to zero return a numerical invariant error. Final shares must remain
in [0,1] and sum to one within the established absolute 1e-12 tolerance; no
clamping, renormalization of an aggregate, or tolerance widening.

For normal arithmetic, products add at most rounding-scale absolute error per
term, bounded by the unit probability mass; compensation reduces sum error.
Even a naive 1,225-term nonnegative accumulation has γ1224≈1.36e-13,
below 1e-12 before allowing for the much smaller product/compensated-sum errors.
Task 3A sum deviation is checked independently; final bounds can still reject
an endpoint overshoot, never clamp it. Public successful workload has one
probability exactly 1, so no multi-term accumulation error there. Subnormals
remain approximate; a nonzero subnormal need not have small relative error.
Runtime checks remain authoritative. Range equity is a floating approximation,
not a board census or exact rational aggregate.

## Independent cheap fixtures and RED/GREEN

Initial stub run: 1 passed, 8 failed among nine aggregation unit tests. The
passing invalid-state test only showed the stub rejected everything; after
arithmetic/preflight were implemented it failed because invalid probabilities
reached the provider. The final-aggregate checks were split into their own test
and also failed against a permissive stub. Implemented both guards; all passed.
No failed expectation was fixed by widening tolerance.

Observed synthetic arithmetic (`--nocapture`, no real evaluator):

| Fixture | Independent expected Hero | Observed Hero / Villain |
| --- | ---: | --- |
| p=2/5,3/5; e=4/5,3/10 | 1/2 | 0.50000000000000011 / 0.49999999999999989 |
| p=1/4,3/4; e=1,0 | 1/4 | 0.25000000000000000 / 0.75000000000000000 |
| Ac Kc blocked; Ah As 2, Kd Ks 3; e=1/2,4/5 | 17/25 | 0.68000000000000016 / 0.31999999999999984 |

All agree within the predeclared 1e-12 tolerance. The last fixture never requests
the blocked opponent; canonical order and output bits match all six source
permutations and repeated runs. Source weights remain unchanged.

Additional tests cover:

- One positive opponent's p=1 preserves synthetic e=0, minimum subnormal, 0.37,
  1-epsilon and 1 exactly; count fields equal 1.
- Zero budget for one, budget 1 for two, and budget 1 for 1,225 opponents all
  fail before provider invocation (observed calls exactly zero). A forged private
  control also cannot bypass redundant policy validation; constructor rejects >1.
- Typed exact cancellation/deadline/evaluation errors retain source chains.
  A later synthetic error after one contribution returns no partial aggregate.
- Pre-cancellation and expired deadline invoke no provider; synthetic late
  cancellation/expiry rejects publication after the one successful fake call.
  The bounded late-deadline test waits about one second, not a full calculation.
- NaN, infinities, negative/>1 pair equities, malformed probabilities, empty/bad
  sums, positive-product underflow and invalid final shares all fail closed.
- A compatible inventory with p0=1-1224*2^-55, others 2^-55 and e0=1/2,
  others 1 has analytic E_H=1/2+612*2^-55, exactly matched by compensation.
  A separate 2^-1000 conditional probability contributes without being dropped.

Focused GREEN: 11 new unit tests passed; range integration suite passed 15
(13 unchanged Task 3A tests plus two public rejection/source-chain tests).

## Verification and review

| Command | Actual result |
| --- | --- |
| `cargo test --locked --lib aggregation_tests -- --nocapture` | PASS: 11 passed |
| `cargo test --locked --test range_equity` | PASS: 15 passed |
| `cargo test --locked` | PASS: 121 passed, 0 failed, 5 ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` and new-file whitespace check | PASS |
| Complete diff/scope inspection | Only the three requested files, unstaged |

All 108 existing correctness tests remain unchanged and passing; 11 unit tests
and two integration tests account for the increase to 121. Final unchanged
evaluator census passed in 4.97 s and differential group in 1.52 s; those are
regression durations, not equity performance experiments. Full ordinary gate log:
`C:\Users\Lenovo\AppData\Local\Temp\pe3-task3b-cargo-gate.log`.

Independent reviewer `range_aggregation_review` failed before returning findings
because the service reported a usage limit. No review pass or findings can be
claimed from that attempt. Replacement read-only review was requested from the
existing `range_conditioning_review`; that reviewer completed independent source
and mathematical review with **Critical 0, Important 0, Minor 0**. Reviewed full
workload and hard maximum preflight, closed zero budget, actual exact/accessor
boundary, shared flag/absolute deadline, structured causes, complete publication,
finite/range/underflow checks, compensated canonical math and synthetic fixtures.
The reviewer did not run tests or real calculations and did not assess the final
gate/report edits; command outcomes above are author-executed evidence. No finding
remains open or deferred. Real end-to-end range execution, external oracle and
remote CI remain unverified; no source review is treated as those observations.

Tests use synthetic providers only for allowed workloads.
Public integration tests call only blocked/over-budget requests that abort before
exact invocation. No successful real range call is executed in the tests.

**No actual range-equity matchup was executed.** No full exact-pair calculation,
ignored full-matchup/supervisor test, performance experiment or prior execution
authorization was invoked. Ordinary existing exact tests retain their approved
invalid/pre-cancelled/expired and bounded fixture behavior.

## Remaining gates

Actual full-matchup execution still needs new owner authorization and reviewed
external resource supervision; the library maximum is a restriction, not an
execution grant. The existing single-pair supervisor has not been extended or
claimed to supervise a range request. Any such experiment needs its own reviewed
entry/identity/clean-checkout controls and approved envelope before execution.
More than one matchup per request requires explicit policy and execution-budget
approval, not a larger argument or reuse of consumed authorization.
No performance, cache, sampling, parallelism, class projection, Task 4, PE4,
solver or PokerCoachApp work occurred. Full independent pair oracle validation,
swap/repeat evidence and final PE3 acceptance remain separately gated.
No commit, push, merge or deployment occurred.

Final HEAD remains the baseline above. Working tree:

```text
 M src/ranges.rs
 M tests/range_equity.rs
?? docs/reviews/pe3-task3b-evidence.md
```

Nothing is staged; the current tree is deliberately unclean for execution.
No PE3_AUTHORIZATION is present. Known Git global-ignore permission and LF/CRLF
warnings are nonfatal and no configuration changes were made. Implementation
and local gates are ready for owner review; independent review is complete.
Recommendation: accept Task 3B's code/synthetic-verification scope. No next task
is authorized or started.
