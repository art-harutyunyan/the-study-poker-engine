# PE2 final acceptance evidence

Date: 2026-12-04

## Repository, authority and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe2-hand-evaluator`; existing PR #4.
- Task 4 baseline/current HEAD: `d6ccae6bf0fd761ebff14b4e6c652dc00d271974`.
- Initial tree clean. Applicable instructions, ADR-0002/0003, mathematical §§3/10,
  PE2 plan/roadmap, Tasks 1–3 evidence and existing source/tests supplied contracts.
- ADR-0003 remains Accepted under the owner's Task 1 authorization.
- Task 4 creates only `tests/evaluator_differential.rs` and this report.
  No production source, existing tests, dependencies, lockfile, CI, toolchain,
  approved ADR, or PokerCoachApp changes. No Git publication operations.

## PE2 Tasks 1–4

1. Exact five-card evaluation: private totally ordered HandRank, nine categories,
   every kicker, wheel handling and typed duplicate errors; Accepted ADR-0003.
2. Exact five-to-seven-card evaluation: validated input, maximum over all 1/6/21
   five-card subsets, typed invalid counts and whole-hand duplicate rejection.
3. Complete deterministic five-card category census, ordinary non-ignored test.
4. Current task: structurally separate test oracle, golden and generated ranking
   comparisons, independent best-five selection, errors and local timings.

Historical detailed records: `pe2-task1-evidence.md`, `pe2-task2-evidence.md`,
`pe2-task3-evidence.md` in this directory. Their original execution results remain
historical; the reruns below are current Task 4 execution evidence.

## Independent test oracle

`OracleRank(u8, Vec<u8>)` is test-only: explicit category strength 0..8 then a
variable-length list of ranks in descending tiebreak significance, compared
lexicographically. It has no production HandRank construction or private access.

The five-card reference uses a BTreeMap keyed by rank, explicitly extracts quads,
trips, pairs and singletons in rank order, and represents distinct ranks as a
13-bit set. Straight detection matches exact bit patterns, including `0x100f`
for the wheel. Flush detection uses a set of suit identities. Production instead
counts a fixed array, sorts `(multiplicity,rank)` groups, checks adjacent sorted
ranks and compares fixed zero-padded keys. The reference does not copy that
group-sorting or straight traversal, and calls neither production evaluator.

Reference best-five selection enumerates input-index bitmasks with five set bits,
checks distinct canonical subset identities and exact 6/21 counts, evaluates only
with the independent oracle, and chooses its maximum. Production uses nested
index loops and `evaluate_five` instead. Calls to production occur only in test
comparison/measurement code, outside both reference evaluation functions.

Shared assumptions remain: accepted Card identities and rank/suit formula,
standard category hierarchy and poker tiebreak rules. Both implementations were
authored in this task chain; independent source review is separate from author
tests. There is no third-party oracle or proof of every possible rank comparison.

## Golden fixtures and differential samples

Five-card goldens: 15 explicit category/key fixtures, all nine categories plus
wheel/six-high/Broadway, wheel straight flush, royal, repeated-rank near-straight
and ace-wraparound. Twenty-eight explicit stronger/weaker fixture pairs exercise
every tiebreak component, including all high-card/flush positions, pair/trips late
kickers, both two-pair ranks/kicker, full-house trip/pair and quad kicker. All 36
cross-category stronger/weaker relations are asserted. Global suit relabeling
preserves all 15 golden keys and production ties.

Best-five goldens: nine seven-card hands have explicit OracleRank keys and named
five-card maxima, plus a six-card trips example. Full production ranks match
those named maxima. Cases include two full houses, three pairs, seven-suit flush,
six-suit straight flush, overlapping straights, wheel with high discards, quad
kicker, noninitial best five, three explicit tie pairs and suit relabelings.
All prior difficult-case tests remain unchanged and pass as well.

Deterministic corpora use nonzero xorshift64 state updates `<<13`, `>>7`, `<<17`,
partial Fisher–Yates selection from IDs 0..51, and canonical sorted-ID HashSet
deduplication. Only membership uses HashSet, so randomized set iteration does not
affect corpus order. Modulo selection is a reproducible sampling rule, not a
uniformity claim. Every hand has distinct cards; accepted corpus sizes are exact.

| Width | Seed | Distinct inputs | Category comparisons |
| --- | --- | ---: | ---: |
| Five | `0x5eed000000000005` | 20,000 | 20,000 |
| Six | `0x5eed000000000006` | 2,000 | 2,000 |
| Seven | `0x5eed000000000007` | 2,000 | 2,000 |

For five cards, every index `i` compares with `(i+997)%20000`: **20,000** three-way
ordering comparisons, **zero mismatches**. Printed less/equal/greater counts:
**9,980 / 6 / 10,014**. The generated category histogram in weakest-first order
was `[10109,8400,945,407,75,32,24,6,2]`, covering all nine categories in this seed.

For combined six/seven results, every index `i` compares with `(i+997)%4000`:
**4,000** ordering comparisons, **zero mismatches**; less/equal/greater:
**2,026 / 3 / 1,971**. This includes same-width and cross-width comparisons.
Every six/seven input also passes reversed and rotated production ordering and
suit-relabel invariance; the relabeled oracle maximum is checked independently.
Each oracle traversal verifies every subset identity and the expected 6/21 count.

Error regressions cover all invalid counts in 0..52, count-before-duplicate
precedence, all duplicate-position pairs for lengths 5/6/7 (46 cases), text-vs-ID
duplicate identity, five-card duplicate API consistency and discarded-card errors.

No production discrepancy was found. The test-only task passed on first oracle
execution; no artificial RED or production changes were introduced.

## Current full census and regression evidence

The unchanged exhaustive census ran in both the Task 4 baseline and required
full-suite gate, **6.96 s** and **8.65 s** respectively (debug harness timings).
Each run evaluated every one of the **2,598,960** valid distinct five-card hands
and passed all nine fixed count assertions, endpoint/order/total checks and direct
royal/inclusive checks. Current asserted observed counts:

| Category | Expected and observed |
| --- | ---: |
| Straight flush including royal | 40 |
| Four of a kind | 624 |
| Full house | 3,744 |
| Flush excluding straight flush | 5,108 |
| Straight excluding straight flush | 10,200 |
| Three of a kind | 54,912 |
| Two pair | 123,552 |
| One pair | 1,098,240 |
| High card | 1,302,540 |
| **Total** | **2,598,960** |

Also passed: 4 royals classified as straight flushes; inclusive flushes 5,148;
inclusive straights 10,240. These are fresh assertion outcomes, not just copied
Task 3 evidence. No extra census was run for performance measurement.

| Command | Current outcome |
| --- | --- |
| Baseline `cargo test --locked` | PASS: 51 existing tests |
| `cargo test --locked --test evaluator_differential` | PASS: 5 correctness tests; 1 local timing test intentionally ignored |
| `cargo test --locked` with new test discovered | PASS: **56 tests**, 0 failures, 1 timing test ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS: exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 after test-only iterator-style correction |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| Debug and release timing commands below | PASS: 1 explicitly selected test each |
| `git diff --check` / new-file whitespace checks | PASS: tracked check exit 0; no whitespace diagnostics in either new file |
| `git status --short` | Only two new Task 4 files, untracked and unstaged |

Initial Clippy found two `needless_range_loop` issues in a new golden comparison
loop. Replaced numeric indexing with iterator traversal, preserving all 36
assertions. Focused differential tests, formatting, Clippy and Cargo check then
passed. The full-suite success above preceded that style-only correction; the
affected test was rerun successfully afterward. No repeat census was necessary.

## Local performance, environment and reproducibility

- CPU: **11th Gen Intel Core i7-1165G7 @ 2.80 GHz**, read from local registry.
- OS: **Microsoft Windows NT 10.0.26200.0**, x86_64.
- Rust: **1.100.1**, commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, MSVC
  x86_64 host/target, LLVM 23.1.5. Cargo's unchanged default test/release profiles.
- CPU/RAM CIM queries yielded no usable data; registry supplied the CPU name.
  Available RAM and measured process peak memory remain unavailable/unmeasured.

Reproduce, respectively:

```text
cargo test --locked --test evaluator_differential local_evaluator_performance -- --ignored --exact --nocapture
cargo test --release --locked --test evaluator_differential local_evaluator_performance -- --ignored --exact --nocapture
```

Inputs are 15 validated five-card and nine seven-card golden fixtures in fixed
round-robin order. Input construction and validation occur outside timing.
`Instant` measures each evaluator loop separately; `black_box` covers both input
and successful output. Seven-card timing includes production validation and all
21 five-card evaluations. The oracle and corpus generator are not timed.

| Mode / API | Evaluations | Seconds | Evaluations/second |
| --- | ---: | ---: | ---: |
| Debug five-card | 1,000,000 | 1.743949 | 573,411.428 |
| Debug seven-card best-five | 100,000 | 4.810995 | 20,785.720 |
| Release five-card | 1,000,000 | 0.070563 | 14,171,652.726 |
| Release seven-card best-five | 100,000 | 0.146628 | 681,997.051 |

Compilation time is excluded. These are single local runs, with a small repeated
hot-input corpus; there is no confidence interval, cold-cache study, memory
profiling or promise of throughput on generated boards or another machine.
The short release intervals are particularly sensitive to scheduling/timer noise.
No retrospective performance threshold was imposed. No optimization was made.
Production source inspection indicates fixed-size stack state; no allocations
were instrumented. Reference tests intentionally allocate bounded collections.

PE3 concern: even this release hot-corpus rate implies about **5.02 seconds of
bare evaluation work** for `2*C(48,5)=3,424,608` seven-card evaluations for one
fixed compatible heads-up hole-card pairing. This arithmetic illustration omits
board generation, cache effects and all other equity work; it is not an equity
measurement or solver-runtime promise. Full pairwise computation needs explicit
resource/caching decisions and broader PE3 measurements before implementation.

## Independent review and evidence limits

Separate reviewer `pe2_final_review` independently inspected oracle independence,
fixtures, corpus/comparison assertions, validation and timing methodology.
Critical: none; Important: none; Minor: none. No behaviors were declined.
Verdict: PASS for local Task 4 acceptance. The reviewer confirmed a materially
different reference algorithm and correct keys, reproducible deduplication,
complete fixture/comparison coverage for the bounded scope, and qualified timing
claims. This was a read-only source audit; the reviewer did not rerun Cargo,
census or measurements. Author-executed tests remain distinct from that review.

- Exhaustive category census checks global category frequencies for every hand;
  aggregate counts cannot prove per-hand categorization or tiebreak correctness.
- Independent differential comparisons check sampled categories and three-way
  order using a structurally different implementation; sampling is not exhaustive,
  and shared rules/identity assumptions can still conceal common misunderstandings.
- Literal goldens protect rare categories and every kicker family, but are finite.
- Oracle-based subset checks separate selection and ranking from production for
  4,000 generated six/seven inputs; this is not exhaustive seven-card enumeration.
- Timings characterize this local kernel workload, not complete equity or solving.

## Acceptance and PE3 prerequisites

**PE2 acceptance recommendation: PASS** based on local execution and independent
source review, with the limitations above. Product-owner approval remains required
for final PE2 acceptance. **Technical PE3 readiness: YES** for separately authorized
planning, subject to owner acceptance and the ADR-0004 prerequisites below.

| Evidence dimension | Status |
| --- | --- |
| Current Task 4 local Windows verification | PASS as detailed above |
| Current independent source review | PASS; no Critical/Important/Minor findings |
| Current Task 4 remote Windows CI | Not run; no commit/push authorized |
| Current Task 4 remote Linux CI | Not run; no commit/push authorized |
| Earlier Tasks 1–3 Windows/Linux CI | User-reported successful; not independently rechecked here |
| Product-owner PE2 acceptance | Pending |

PE3 may proceed only after owner acceptance and separate authorization. Before
equity implementation, settle ADR-0004 exact equity/conditional blocker semantics,
resource/time/storage budgets, enumeration/caching strategy and reproducibility
requirements. The evaluator foundation is ready for that review; no equity,
game, solver, PE3 or PokerCoachApp implementation was started. No commit, push,
merge or deployment was performed.

Final inspection confirmed unchanged tracked files and HEAD, with only
`?? tests/evaluator_differential.rs` and
`?? docs/reviews/pe2-final-acceptance.md`, both unstaged. Complete new source and
evidence inspected and whitespace-checked. Git emitted line-ending and sandbox
global-ignore access warnings without patch whitespace errors. Remaining local
implementation blockers: none. Remote Task 4 Windows/Linux CI and owner approval
are outstanding acceptance gates, not claimed as completed.
