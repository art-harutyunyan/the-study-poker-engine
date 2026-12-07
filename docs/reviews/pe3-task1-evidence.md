# PE3 Task 1 evidence: equity architecture and plan

Date: 2026-12-04

## Preflight and scope

- Repository: `art-harutyunyan/the-study-poker-engine`.
- Branch: `feature/pe3-heads-up-equity`.
- Base/current HEAD: `6d4466ab27738b05179fc333ba650d1750028343`.
- Initial tree clean, correct origin and existing PE2 implementation intact.
- Read applicable instructions and relevant PRD, architecture, mathematical
  §§4/9/10/12, roadmap, PE2 plan, ADR index/0002/0003, final PE2 evidence and
  current Card/Combo/evaluator/test contracts. Unchanged task-chain context reused.
- Pinned active `1.100.1-x86_64-pc-windows-msvc`, confirmed with rustup/rustc;
  `rustc 1.100.1 (20ddd0171 2026-11-25)`. Cargo remains one edition-2024 library
  with no external dependencies and a tracked lockfile.
- Created ADR-0004, `docs/plans/pe3-equity-plan.md` and this evidence file.
  Modified only `docs/decisions/README.md` to link the scoped accepted decision.
- No Rust production/test files, existing ADRs, specification, Cargo or CI changes.

## Decisions and proposals

[ADR-0004](../decisions/ADR-0004-equity-semantics.md) is Accepted **only** for exact
heads-up showdown semantics and exact-first streaming architecture, under this
explicit owner instruction. API/control, range implementation numerical policy,
resources, cache/sampling and later phases retain their separate approvals.

Fixed exact compatible combos remove four hole cards only. Equal-probability
unordered boards number `C(48,5)=1,712,304`. With `u64` W/L/T/N:

`W+L+T=N`; `H2=2W+T`; `V2=2L+T`; `H2+V2=2N` exactly.

Hero equity is `H2/(2N)`, Villain equity `V2/(2N)`; convert to `f64` only at the
boundary. Planned floating complement check: absolute error at most
`4*f64::EPSILON` (about `8.882e-16`), declared before execution and secondary to
exact integer checks. Swap W/L and preserve T/N. No truncating integer tie half,
extra dead cards, rake, side pots, blind/payout assumptions or PE4 chip utility.

The proposed signature is `exact_equity(hero, villain, &EquityControl) ->
Result<EquityResult,EquityError>`, reusing Combo and evaluate_best. The extra
explicit control parameter makes the requested deadline/cancellation enforceable;
it is a reviewable proposal beyond the suggested two-argument interface, not an
accepted API change. Proposed control holds an Instant deadline and borrowed
AtomicBool flag, without an unbounded default. Private results expose read-only
counts, exact doubled numerators and both equities; no unchecked constructor.
Typed proposed errors cover overlap Card, board count mismatch, counter invariant,
existing evaluator failure with board context, cancellation and expired deadline.
No incomplete run yields an EquityResult.

Range design uses exact Combo source weights, validates all entries (even if
blocked), rejects duplicate identities including zero/blocked rows, filters Hero
blockers then normalizes. Weights must be finite/nonnegative; zero allowed;
empty/all-blocked/all-zero mass is a typed error, not zero equity. Stable canonical
iteration and proposed scaled/compensated accumulation avoid overflow; unsupported
positive-weight underflow is rejected. Proposed `1e-12` range numerical checks
require independent fixtures/error analysis before adoption. Fixed Hero versus
Villain range only; no naive class averages or reach/range-versus-range claims.

## Proposed resources — NOT approved

| Item | Initial proposal requiring owner approval |
| --- | --- |
| Work per run | One explicitly supplied exact compatible pair |
| Runtime | Hard 120 s after build; cooperative deadline 115 s + up to 5 s cleanup |
| Memory | Evaluator child peak working set 512 MiB; algorithm state target <1 MiB |
| Temporary/log disk | 1 MiB per run; no board archives |
| Initial verification set | Up to three sequential A/B, B/A, repeated A/B runs |
| Aggregate | At most 360 s runtime and 3 MiB logs for that set; no parallel jobs |
| Build mode | Release for full pairs; debug for small correctness tests |

The proposed supervisor monitors child working set at most 250 ms apart and log
bytes, signals cancellation at a violation, and hard-stops by 120 seconds. Equity
polling would occur on entry, at most every 1,024 boards and before publication.
Detection latency is documented; these are stop triggers, not instantaneous OS
memory enforcement. Missing monitoring/termination capability blocks a run.
Record source/oriented inputs, counts/progress, build, elapsed/peak memory and
abort reason; no automatic retry, enlargement or partial exact result.

PE2's 681,997 seven-card calls/sec release hot-fixture figure is historical kernel
evidence only. `3,424,608` evaluator calls per matchup is an arithmetic fact, not
measured equity throughput. Naive all-pair enumeration would visit
`2,781,381,002,400` boards; no such workload or new benchmark was run here.
The envelope, pair identity, run count, mechanism and API/control require explicit
owner approval, plus separate Task 2 implementation authorization.

## Five-task boundaries and independent verification plan

[PE3 plan](../plans/pe3-equity-plan.md) defines files, interfaces, tests, acceptance
evidence and stop rules for architecture; fixed-combo exact equity; conditioned
range equity; measured performance/cache decisions; independent verification.
Task 2 contains no range implementation; Task 3 cannot launch a large exact-range
request without its own strategy/budget. Cache, approximation, sampling or symmetry
reduction require later evidence and explicit adoption approval.

Future independent checks cover C(48,5), legal/unique boards, W/L/T and numerator
conservation, half ties, actual swap/repeat counts, independently specified boards,
controls/overlap errors and range conditioning. The PE2 test-only reference can
later be factored under review into `tests/support/reference_evaluator.rs` and
combined with a distinct board traversal; its golden tests remain, with no runtime
dependency. An allocation-heavy full reference run needs its own measured budget.
Derivations, authored executable tests, source review and external oracle evidence
are distinct. No verification code or external oracle result was produced now.

## Documentation and regression checks

Existing project commands were reasonably available and executed on Windows with
the installed user toolchain/profile access. They do not validate any equity code:

| Command | Result |
| --- | --- |
| `cargo test --locked` | PASS: 56 correctness tests; 1 existing local timing test ignored; 0 doc tests |
| `cargo fmt --all -- --check` | PASS: exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS: exit 0 |
| `cargo check --all-targets --locked` | PASS: exit 0 |
| Markdown links/consistency | PASS: 17 local Markdown file links resolve; equations/contracts reviewed |
| `git diff --check` / new-file whitespace inspection | PASS: tracked check exit 0; no new-file whitespace diagnostics |
| `git status --short` | One modified ADR index and three new task documents; all unstaged |

The unchanged evaluator census passed as part of the existing suite (14.61 s);
these are five-card regression hands, not equity-board evaluations. No performance
test or new costly equity workload ran. No equity has been calculated in Task 1.

## Independent review, limitations and disposition

Separate reviewer `equity_architecture_review` audited equations, exclusions,
counter orientation, floating bounds, range policy, API/errors, resources and
five-task boundaries against existing contracts. Critical: none; Important:
none. One Minor completion note requested replacing pending final-check/review
fields and completing the Task 1 checklist; those updates are resolved here.
No deferred findings or declined behaviors. Task 1 is technically acceptable
after these completion updates. The reviewer confirmed the supervisor-to-flag
cancellation bridge remains a Task 2 design obligation behind the explicit
approval and working-mechanism gate, not an implemented capability now.
This was read-only source/mathematical review; no reviewer-run Cargo commands
or equity experiments. No implementation or budget compliance is claimed.
Earlier PE2/main Windows/Linux CI completion is
user-supplied context; no current remote CI run is claimed.

**Task 1 acceptance: PASS. Task 2 readiness: NO**: precise initial
resource envelope and API/control approval, selected pair/run identity, enforcement
mechanism and separate implementation authorization remain outstanding. The
existing evaluator API is compatible with the proposed design; no core code
defect or conflicting mathematics was found. Broader unsupported configurations
need future explicit contracts. No Task 2, PE4, PokerCoachApp, CLI, equity, range,
cache, solver or new benchmark implementation; no commit, push, merge or deployment.

Final inspection: only ` M docs/decisions/README.md` plus
`?? docs/decisions/ADR-0004-equity-semantics.md`,
`?? docs/plans/pe3-equity-plan.md`, `?? docs/reviews/pe3-task1-evidence.md`.
All unstaged; HEAD unchanged. Complete changed/new documents inspected. Git's
line-ending notices and sandbox global-ignore access warnings did not indicate
whitespace errors. No new mathematical contradiction identified. The explicit
Task 2 approval gates above are the remaining blockers, not a claim of equity
functionality or resource compliance.
