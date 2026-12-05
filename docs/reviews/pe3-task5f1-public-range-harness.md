# PE3 Task 5F1 — Public real-range supervised harness preparation

Date: 2026-12-06 (client date, Asia/Yerevan).
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Exact baseline and unchanged HEAD: `7611cf1dfd7b1022667f20fbb690b2a9cbeead03`.

**No real public range-equity calculation, full fixed-pair calculation, reference
calculation, genuine permit or owner execution authorization was created or used.**
No ignored entry, synthetic supervisor process, smoke experiment, B/BR repeat or
real equity experiment was selected. Source authorization constants define guards;
they are not issued execution permission. Historical allowances remain consumed.

## Preflight and authorized scope

Preflight confirmed the exact source, expected origin/branch and completely clean
tracked/untracked tree. Actual tools: `rustc 1.100.1 (20ddd0171 2026-11-25)`,
Cargo 1.100.1, `x86_64-pc-windows-msvc`, LLVM 23.1.5. Compiler commit:
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`. The Cargo bin directory was added
to the verification shell PATH. No PE3 authorization variables were set. Git used
command-local safe-directory handling; no persistent config or permissions
changed. Global-ignore access and LF/CRLF warnings were nonfatal.

Applicable `AGENTS.md`, [ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[PE3 plan](../plans/pe3-equity-plan.md),
[final acceptance audit](pe3-final-acceptance.md),
[5E1 READY evidence](pe3-task5e1-ready-hardening.md),
[5E3 actual reversed-B evidence](pe3-task5e3-reversed-b-result.md) and
[5C2 independent original-B evidence](pe3-task5c2-full-oracle-result.md)
were inspected alongside [ranges](../../src/ranges.rs),
[equity](../../src/equity.rs), [range tests](../../tests/range_equity.rs),
[candidate/child harness](../../tests/equity_supervised.rs) and
[Windows supervisor](../../tests/support/pe3_supervisor.rs).

Ordinary baseline verification ran before source edits:
`cargo test --locked`, **186 passed, 16 ignored, 0 failed**, exit 0.
Implementation stayed within the two permitted test-harness source files and this
new report. No production API/math, reference, dependencies, CI, prior evidence,
roadmap, PokerCoachApp or later-phase code was modified. Nothing was committed,
pushed, merged or deployed.

## Exact fixed workload and conditioning derivation

Hero is `As Kh`. `public_range_workload()` constructs a validated `WeightedRange`:

| Source Villain combo | Weight | Conditioned treatment |
|---|---:|---|
| `Qc Qd` | 3.0 | Compatible positive row; retained |
| `As Ac` | 10.0 | Blocked by Hero's `As`; excluded before normalization |
| `2c 3d` | 0.0 | Compatible zero mass; excluded |

These are three distinct legal combos. Source validation, including duplicates
and invalid weights, remains the existing public constructor's responsibility.
The harness separately binds Hero, all three row identities/weight bits and the
source inventory size. It then calls public `conditioned_for(hero)` and requires
exactly `[(Qc Qd, 1.0)]`. Thus compatible positive mass is 3, normalization is
3/3=1, and required exact-matchup count is one. Altered Hero, rows, weight,
opponent or inventory fails before evaluator work.

Canonical workload identity, shared by guards and result records:

```text
As_Kh|Qc_Qd:3.0,As_Ac:10.0,2c_3d:0.0|max=1
```

The only future real API call is in ignored `pe3_public_range_child`:

```rust,ignore
let control = RangeEquityControl::new(&bridge.cancelled, deadline, 1)
    .expect("one-matchup control");
let result = study_poker_engine::ranges::range_equity(hero, &range, &control);
```

The child's absolute deadline is derived once immediately after the supervised
START bridge returns; the same deadline and cancellation flag feed the public
range control and its embedded exact control. They are not reset between calls.
Actual successful getters supply `compatible_positive_count()`,
`completed_exact_matchups()`, `hero_equity()` and `villain_equity()`. The child
does not substitute a direct `exact_equity()` call or historical expected shares.
There is no real successful range result from this task.

## Guard architecture and shared supervision

Dedicated ignored entries:

- Parent: `pe3_public_range_supervisor`.
- Child: `pe3_public_range_child`.
- Distinct static identity: `EXECUTE-ONE-PE3-PUBLIC-RANGE-B`.

Both use exact ignored-name selection. The parent requires Windows release,
matching input/authorization and the shared supervisor mutex. Before spawning it
uses `full_source(false)` to read actual HEAD/clean status, match reviewed SHA,
compare all embedded build-input bytes and verify Rust 1.100.1. This is the same
attestation implementation extracted from the fixed-pair parent, preserving its
legacy/nonlegacy distinction. No inputs were removed from `BUILD_INPUTS`.

The child requires exact selection, distinct authorization, precise input,
reviewed source, Windows release, toolchain, mode and numeric envelope. It
validates the fixed workload before any evaluator call, then connects through
the existing current-nonce/PID/Job checks and nonce-bound START bridge. Direct
child selection without the active authorized parent's Job and handshake cannot
reach range computation.

`Workload::PublicRange` and `Workload::Fixed { candidate, legacy }` select
identities within the existing supervision implementation. Range mode sets
`PE3_RANGE_INPUT` and `PE3_MODE=public-range`, removes fixed `PE3_PAIR` from the
child environment, and can use only the full supervised envelope and dedicated
child. Fixed mode retains its original pair, authorization, mode and child
selection and excludes the range-input variable. There is no arbitrary-pair or
arbitrary-range mode. All A/B/C/BR identity/token/guard tests remain.

The common Windows machinery is reused: shared mutex, one active calculation
child, kill-on-close Job, child Job membership, hard watchdog, cooperative
deadline, START/PING/CANCEL, bounded stream capture, sampled working set, monitor
gap rejection, explicit child reaping/zero final Job members and zero retries.

| Control | Unchanged value |
|---|---:|
| Cooperative / hard deadline | 115,000 / 120,000 ms |
| Memory stop trigger | 536,870,912 bytes |
| Combined child/diagnostic output ceiling | 1,048,576 bytes |
| Parent diagnostic reserve within ceiling | 65,536 bytes |
| Maximum monitoring gap | 250 ms |
| Maximum exact matchups | 1 |

Thresholds remain sampled stop triggers, not instantaneous physical caps.
No duplicate Windows ownership/watchdog/capture path was added. Ordinary tests
exercise dispatch metadata and the shared validators; no process smoke was needed
to alter those reviewed OS mechanisms, whose bodies remain unchanged.

## READY framing and complete-result protocol

5E1's strict byte parser is retained. Its explicit child-name set now also
contains `pe3_public_range_child`, while the expected entry remains the actual
launched entry. Prefix matching remains exact, not substring acceptance. Live
partial handling, malformed/duplicate/prefixed/truncated-record rejection,
PID/nonce binding, START prevention and post-reader-join EOF validation are
preserved. Final range verification reparses READY and requires the dedicated
range child. Final fixed-pair verification requires a fixed-pair child; neither
contract can certify the other workload.

New result schema (placeholders below describe fields, not execution output):

```text
PE3_RANGE_RESULT input=<exact fixed identity> source=<reviewed SHA> compatible=1 completed=1 Hero=<actual f64> Villain=<actual f64> kernel_ns=<actual positive u128> complete=true status=success
```

The public API returns a floating aggregate. This record emits no W/L/T/N/H2/V2
census. `PublicRangeCompletion` is private test-harness metadata copied from
actual result getters, not a forged public `RangeEquityResult`. Synthetic scalar
fixtures test formatting without constructing a public successful result.

Child publication requires one compatible and completed matchup, finite bounded
shares, conservation/complement within the existing absolute `1e-12`, positive
bounded duration and valid SHA. Cancellation/deadline are checked before and
after formatting; failures publish no success record. Outer or nested exact
cancellation/deadline errors preserve exit 20/21 through typed matching, while
other errors fail without a success record. The public API's own pre/post-provider
and prepublication checks remain unchanged.

The parent first validates process success/exit, one attempt, unchanged resource
ceilings, timing/retention, no trigger/forced stop, reaping and zero Job members.
It then validates final READY, one newline-terminated range record, exact input
and source, complete conditioned/processed counts, finite conserved shares and
positive kernel duration inside the supervised window. Missing, partial,
duplicated, corrupted, embedded or fixed-pair records fail closed. Historical
comparison happens **only after** these completion checks.

Historical B1 and independently completed original B predict Hero
`1466936/3424608` and Villain `1957672/3424608`. The parent compares the actual
validated aggregate with those expectations using the existing `1e-12` range
policy. The constants are not used to compute the child result. Only then can
it emit **`PE3_RANGE_VERIFIED`**. Fixed-pair `PE3_RESULT`, `PE3_MEASUREMENT`,
`PE3_VERIFIED`, AA golden and historical fixed-pair parsing are preserved.

## RED/GREEN evidence and bounded coverage

| Stage | Executed observation |
|---|---|
| Workload/guards/publication RED | `cargo test --locked --test equity_supervised public_range -- --nocapture`: five assertion/panic failures against explicit not-prepared seams, native exit 101; compiled successfully |
| Workload GREEN | Same five tests passed after input/guard/publication implementation, exit 0 |
| Parent/launch/result RED | `cargo test --locked --test equity_supervised supervisor::public_range -- --nocapture`: three failures against unprepared result validators/range dispatch, exit 101 |
| Parent GREEN | All three passed after strict range parsing, launch binding and final validation, exit 0 |
| Stop-code RED | `cargo test --locked --test equity_supervised public_range_stop_errors -- --nocapture`: failed on missing cancellation mapping, exit 101 |
| Final GREEN | Full focused suite: 51 passed, 9 ignored, 0 failed, exit 0 |

Nine new ordinary tests cover:

- Fixed source identity, blocker/zero exclusions, exactly one probability-one
  opponent and rejection of altered input.
- Separate authorization and all A/B/C/BR cross-authorizations; missing/wrong
  identity; malformed/wrong reviewed SHA; wrong platform/release/limits.
- Maximum budget one, rejected budget two, and zero-budget/cancel/deadline paths
  through the actual public API that stop before any provider/board work.
- Complete-only publication, scalar bounds, numerical conservation and late
  publication controls, without emitting an integer census.
- Outer/nested stop error mapping; exact parent/child selection is covered by
  the extended existing ignored-selection test.
- Dedicated child dispatch and strict READY; record framing, source and input;
  a structurally valid but historically wrong synthetic share that passes parsing
  and fails the subsequent comparison.
- Twenty defective synthetic reports spanning timeout/cancellation/process status,
  limits, one-attempt ownership, PID/nonce/entry, late duplicated/malformed READY,
  timing window and cleanup. Fixed and range verification reject each other's
  result contracts; existing fixed-pair success fixtures still pass.

New public-API stop tests use a closed budget or a preset cancellation flag and/or
already expired deadline. None enumerates or evaluates real boards. Success
protocol tests use fixed strings and synthetic metadata only. No ignored real
or synthetic entry was invoked. No owner authorization environment variable or
execution permit was created. The two new real entries remain ignored.

Ignored local logs under `/target/`:
`pe3-task5f1-baseline.log`, `pe3-task5f1-workload-red.log`,
`pe3-task5f1-workload-green.log`, `pe3-task5f1-parent-red.log`,
`pe3-task5f1-parent-green.log`, `pe3-task5f1-stop-red.log`,
`pe3-task5f1-focused.log`, `pe3-task5f1-range-tests.log`,
`pe3-task5f1-ordinary.log`. PowerShell's redirected native-stderr display is not
the native exit status; the recorded assertion REDs exited 101 and GREENs 0.

## Regression gate and unchanged source inventory

| Required check | Actual result |
|---|---|
| `cargo test --locked --test equity_supervised` | PASS: 51 passed, 9 ignored, 0 failed; exit 0 |
| `cargo test --locked --test range_equity` | PASS: 15 passed, 0 ignored/failed; exit 0 |
| `cargo test --locked` | PASS: 195 passed, 18 ignored, 0 failed; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check`, report links/whitespace/final scope | PASS: new report separately checked; all relative links resolve; exactly three authorized paths changed, with an empty index |

The ordinary ignored total increases by exactly two dedicated real entries.
Existing evaluator, differential, range, READY and fixed candidate regressions
all remain enabled and pass. No new remote CI run is claimed for this uncommitted
working tree, and no experiment result is inferred from ordinary test success.

Git object identities of 13 production/build/reference files were independently
compared with baseline HEAD and all matched: Cargo manifest/lock, toolchain file,
all six `src` modules and four evaluator/traversal/reference-supervisor support
files. In particular:

| File | Unchanged Git blob |
|---|---|
| `src/equity.rs` | `1587ba48b68ef9733ab67dec5e4be63d8c983ec7` |
| `src/ranges.rs` | `c3d704ee9be05b7295aebcaaa4cfd3b0a26a810a` |

Git diff outside the two allowed source paths is empty before this report is
created. Source guard implementations outside those paths, public numerical
policy, dependencies, references and historical evidence are unchanged.

## Independent review, delivery state and execution gate

Separate read-only reviewer `pe3_public_range_harness_review` inspected the
requirements and source for actual API delegation, input/conditioning/budget,
parent/child authorization, READY/source snapshots, stop/partial-result handling,
result validation, shared Windows controls, A/B/C/BR preservation and file scope.
Final findings: **Critical 0, Important 0, Minor 0; PASS**. The reviewer also
inspected this report and the baseline, focused, range, ordinary and three RED
logs; confirmed all reported totals and RED/GREEN observations, the separate
aggregate contract, no real execution, three-file scope and future authorization
gate. No findings remain outstanding. The reviewer executed no tests,
calculations, permits or environment changes and made no edits/Git mutations.

Changed files only:

1. `tests/equity_supervised.rs`: fixed workload, guards, actual public API child,
   separate parent entry, complete-result metadata and bounded tests.
2. `tests/support/pe3_supervisor.rs`: shared workload dispatch/source attestation/
   completion validation, exact new READY name, separate range validation and
   synthetic-record tests.
3. `docs/reviews/pe3-task5f1-public-range-harness.md`: this new evidence report.

Final verified status:

```text
 M tests/equity_supervised.rs
 M tests/support/pe3_supervisor.rs
?? docs/reviews/pe3-task5f1-public-range-harness.md
```

Nothing staged or committed. No source or guard change outside authorized scope.
This preparation does **not** close successful public real-range execution
evidence. Any subsequent one-attempt execution needs separate owner authorization
and review of a fresh, clean committed checkpoint, with the same fixed input,
distinct authorization and unchanged one-matchup/resource limits. Current dirty
preparation is not an executable clean-source checkpoint. No earlier token may
be reused. No multi-opponent real range, caching, batching, Monte Carlo,
parallelism, final PE3 acceptance or later phase is authorized by this report.
