# PE3 Task 5E1 — Production supervisor READY protocol hardening

Date: 2026-12-06 (client date, Asia/Yerevan).
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Exact baseline and unchanged HEAD: `9ec8a6052e424e6593ff4e48ba313bf99cd90181`.

## Scope and preflight

**No full equity calculation, reference calculation or genuine execution permit
was created or executed.** No partial poker calculation was run either. No
owner authorization variable was created, set or reused. No reversed candidate,
range execution, library/API/math change, dependency, CI change, commit, push,
merge, deployment or later phase is included.

Preflight confirmed the expected origin, branch, exact checkpoint, clean tree
(including untracked files), Rust 1.100.1 and no PE3 environment variables.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`, compiler commit
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, host
`x86_64-pc-windows-msvc`, LLVM 23.1.5; Cargo 1.100.1.
The user Cargo bin directory was prepended to this shell's PATH. Git used
command-local `safe.directory=C:/Arthur/Repos/Poker/the-study-poker-engine`;
no persistent Git setting or permission changed. Global-ignore access and
LF/CRLF messages were nonfatal.

Read applicable root `AGENTS.md`, the [PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[final acceptance audit](pe3-final-acceptance.md), the production supervisor and
[child](../../tests/equity_supervised.rs), both
[calibration](../../tests/support/pe3_reference_supervisor.rs) and
[full-reference](../../tests/support/pe3_reference_full_supervisor.rs)
supervisors, their READY parsers and existing synthetic/result-validation tests.
Baseline `cargo test --locked` passed **174 tests, 15 ignored, 0 failed** before
source changes. No unexpected checkpoint or environment difference was found.

## Defect and correction

The [production supervisor](../../tests/support/pe3_supervisor.rs) used
`text.contains(format!("PE3_READY={pid}:{nonce}"))`. It could accept embedded,
suffixed, duplicated or unterminated tokens. The final measurement verifier
trusted a readiness boolean and did not parse the completed capture again.
This was a framing weakness in the reviewed trusted-child protocol; no historical
calculation mismatch or demonstrated security escape is asserted.

The new byte parser `ready_state`:

- Requires the actual nonzero child PID and current 32-hex nonce, with exactly
  one complete `PE3_READY=<PID>:<nonce>` record.
- Accepts either a standalone line or the exact `test <selected entry> ... `
  libtest prefix. The selected entry is the same variable passed to the child
  launch arguments, limited to `pe3_exact_acad_ahas`, `pe3_exact_candidate` and
  `pe3_supervised_smoke`; output cannot select its own expected child identity.
- Supports LF and a single CRLF terminator. Extra spaces, arbitrary prefixes,
  suffixes, wrong libtest names, stale nonce/PID, malformed bytes and duplicate
  READY-like records fail closed.
- Waits for partial live output without authorizing START. At EOF, unterminated
  READY records or prefixes fail. A live `PE3_RE` can still become `PE3_RESULT`,
  so it is pending rather than prematurely called a duplicate. Once `PE3_REA`
  appears it unambiguously identifies READY-like data and is validated even
  when embedded or malformed (for example `PE3_READ\n`).
- Scans existing capped bytes without per-line allocations or a new stream
  buffer. Only expected-token/prefix strings are allocated. Input over 1 MiB
  is rejected; the existing retained-output budgets remain unchanged.

During monitoring, parser errors set `ready-protocol`, prevent START and enter
the existing cancellation/hard-watchdog path. Monitoring continues after the
first handshake, so later malformed/duplicate data also fails. After both output
readers join, the complete stdout capture is parsed with EOF semantics before
a successful process outcome can be accepted. Finally, `measurement_verification`
rechecks captured readiness with the report's actual PID, launch entry and nonce
before emitting `PE3_VERIFIED`. A previously true boolean cannot override corrupt
final protocol data. The final combined output check also rejects READY-like
data appearing on stderr; the initial handshake must still come from stdout.

`PE3_RESULT` syntax, exact mathematical validation, historical comparisons and
AA golden are unchanged. Source snapshots/clean-checkout checks, candidate
authorization, Job assignment/single ownership, nonce-bound START/PING/CANCEL,
watchdog, cooperative deadline, memory/log triggers, 250 ms monitor threshold,
reaping/zero-members checks and no-retry behavior are preserved.

## Test-first evidence

All protocol regressions use fixed strings and synthetic measurement reports,
without evaluator calls. The old substring expression was first extracted into
the parser seam without changing its behavior, then exercised by failing tests.

| Stage | Command / observation | Result |
|---|---|---|
| Baseline | `cargo test --locked` | 174 passed, 15 ignored, 0 failed; exit 0 |
| Initial RED | `cargo test --locked --test equity_supervised ready_protocol -- --nocapture` | Four new tests failed, exit 101: arbitrary child prefix accepted, incomplete token accepted, invalid protocol not reported as an error, late corrupt readiness received verification |
| Initial GREEN | Same four protocol regressions after strict parsing/final verification | Four passed, exit 0 |
| Pipe-boundary RED | `cargo test --locked --test equity_supervised ready_protocol_does_not_mistake -- --nocapture` | Failed, exit 101: a split RESULT prefix was prematurely treated as duplicate READY |
| Pipe-boundary correction | Distinguish ambiguous live prefix from EOF and READY-specific data | Covered by final passing focused gate |
| Review RED | `cargo test --locked --test equity_supervised ready_protocol_rejects_complete_truncated -- --nocapture` | Failed, exit 101: newline-terminated truncated READY marker was ignored |
| Review GREEN | Scan the unambiguous `PE3_REA` family, reject malformed/truncated complete markers and late tails | Covered by final passing focused gate |

Seven new ordinary protocol tests cover all supported entry names, standalone
and libtest-prefixed LF/CRLF, every byte boundary of a delayed valid line,
unterminated EOF, wrong/stale identities, noncanonical PID, arbitrary embedding,
suffixes, duplicate/late/partial records, invalid bytes/context, capture-size
bound, completed truncated markers and actual final measurement rejection.
Existing source/candidate identity, exact result, golden and safety tests remain.

Local verification logs, excluded by the existing `/target/` ignore rule:

- `target/pe3-task5e1-baseline.log`
- `target/pe3-task5e1-red.log`, `target/pe3-task5e1-green.log`
- `target/pe3-task5e1-partial-red.log` (intermediate prefix regression)
- `target/pe3-task5e1-split-red.log`, `target/pe3-task5e1-review-red.log`
- `target/pe3-task5e1-focused.log`, `target/pe3-task5e1-ordinary-final.log`
- `target/pe3-task5e1-smoke.log`, `target/pe3-task5e1-smoke-final.log`

These are local development logs, not durable full-equity execution artifacts.
PowerShell rendered Cargo progress on stderr as `NativeCommandError` text in
redirected logs; native exit codes and test summaries determine the results.
The expected RED native exits were 101, not compilation failures.

## Bounded synthetic Windows smoke

The existing child `pe3_supervised_smoke` was inspected before execution: it
requires smoke mode, absent full authorization, an allowed synthetic fixture,
nonce/Job connection, and uses fixed output, bounded memory and sleep/control
loops. It has no path to `execute_candidate` or `exact_equity`.

The original `smoke()` suite and its denied real-entry guard cases are preserved.
Its fixture checks are shared with a new ignored, explicitly selected
`supervisor::ready_protocol_synthetic_smoke` runner. This runner selects only the
existing synthetic child, including an injected parent monitoring-gap fixture
mapped to the child's existing uncooperative workload. This avoids selecting
even the denied real-equity child entries while honoring this task's restriction.
The 260 ms parent delay is confined to `fixture == "gap"`; no production limit
is enlarged. The gap must cause the existing monitor threshold to fail closed.

Executed command (debug, synthetic only):

```text
cargo test --locked --test equity_supervised supervisor::ready_protocol_synthetic_smoke -- --ignored --exact --nocapture --test-threads=1
```

Both the initial run and the run after the review correction passed. Final run:
one selected suite passed, exit 0, 8.40 seconds. Each of its **eight fixtures**
recorded **attempts=1, reaped=true, active_after_exit=0**. No automatic retries.

| Fixture | Outcome / trigger | Child exit | Elapsed ms | Max gap ms | Peak bytes | Raw / retained output bytes |
|---|---|---:|---:|---:|---:|---:|
| success | success / none | 0 | 73 | 21 | 5,902,336 | 212 / 212 |
| cancel | cancelled / cancel | 20 | 188 | 21 | 5,578,752 | 117 / 117 |
| uncooperative | forced / deadline | 124 | 1,759 | 21 | 5,414,912 | 95 / 95 |
| memory | forced / memory | 124 | 1,778 | 23 | 9,601,024 | 95 / 95 |
| log | forced / log | 124 | 1,761 | 22 | 5,427,200 | 8,288 / 256 |
| expired | failed / deadline | 101 | 48 | 21 | 6,127,616 | 492 / 492 |
| deadline | deadline / deadline | 21 | 1,007 | 21 | 5,599,232 | 120 / 120 |
| gap | forced / monitor-gap | 124 | 1,773 | 282 | 5,410,816 | 95 / 95 |

Cancellation fixture acknowledgement was 20 ms; forced termination
acknowledgement was 8/18/3/21 ms for uncooperative/memory/log/gap respectively,
all below 250 ms. Memory fixture exceeded its deliberately lowered synthetic
6,422,528-byte trigger. Log fixture exceeded its 256-byte synthetic output
trigger while retaining only 256 bytes. Gap deliberately exceeded 250 ms and
was rejected; other gaps were at most 23 ms. Expired deadline's child exit 101
and missing completed handshake are expected rejection, not a failed suite.
Uncooperative fixtures ignore cancellation until the unchanged hard watchdog
terminates them. Sampled caps are stop triggers, not instantaneous physical caps.

All smoke fixtures retain the existing 1,800 ms hard watchdog (armed 50 ms
early); cooperative settings remain 0 ms for expired, 250 ms for uncooperative,
1,000 ms otherwise. Full production limits remain 115,000/120,000 ms,
512 MiB memory, 1 MiB output with 64 KiB diagnostic reserve and 250 ms monitor
threshold. No full mode or candidate authorization was enabled for smoke.

## Ordinary verification and independent review

| Required check | Final result |
|---|---|
| `cargo test --locked --test equity_supervised` | PASS: 37 passed, 7 ignored, 0 failed; exit 0 |
| `cargo test --locked` | PASS: 181 passed, 16 ignored, 0 failed; 0 doc tests; exit 0 after review correction |
| `cargo fmt --all -- --check` | PASS, exit 0 after review correction |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 after review correction |
| `cargo check --all-targets --locked` | PASS, exit 0 after review correction |
| `git diff --check`, report whitespace/relative links, final scope | PASS: no whitespace errors, all relative links resolve, exactly the two authorized paths changed |

Ordinary gates do not select ignored entries. The ignored total increases by one
because the new synthetic-only smoke entry is opt-in. All real full-matchup,
calibration and reference entries remain ignored and were not selected.

Separate read-only reviewer `pe3_ready_hardening_review` inspected the request,
source diff, launch binding, parser, START gate, final capture validation,
synthetic separation and preserved source/candidate/resource controls. Findings:
**Critical 0, Important 1, Minor 0**. Important R1 was completed truncated-marker
handling (`PE3_READ\n` could be ignored after a valid handshake). Its new
regression failed first, the parser was corrected, and the reviewer confirmed
the source finding resolved. The reviewer also read the evidence report and
independently inspected focused and final eight-fixture smoke logs, confirming
the reported outcomes and two-file scope. Final disposition: **zero outstanding
Critical, Important or Minor findings**. The reviewer made no changes and ran no
tests, child processes or calculations. Affected focused/smoke tests and the full
ordinary gate were rerun by the implementer after the correction.

## Changed-file inventory and remaining gates

Only:

1. Modified `tests/support/pe3_supervisor.rs`: strict parser, integration/final
   checks, fixed-string regressions and shared bounded synthetic smoke runner.
2. Created `docs/reviews/pe3-task5e1-ready-hardening.md`: this evidence report.

Final verified status:

```text
 M tests/support/pe3_supervisor.rs
?? docs/reviews/pe3-task5e1-ready-hardening.md
```

No staged changes. Original evidence, reference supervisors and production library
remain untouched. This hardening does not close the actual reversed-B full-run
gap or the successful public real-range integration gap identified in the
acceptance audit. No reversed candidate is added. Each requires a separately
reviewed implementation step where necessary and fresh owner execution approval.
Historical authorizations remain consumed. PE3 acceptance and PR disposition
remain the owner's decisions; this task stops at implementation review.
