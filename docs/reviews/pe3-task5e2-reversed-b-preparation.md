# PE3 Task 5E2 — Reversed Candidate B preparation

Date: 2026-12-06 (client date, Asia/Yerevan).
Repository: `art-harutyunyan/the-study-poker-engine`.
Branch: `feature/pe3-heads-up-equity`.
Exact baseline and unchanged HEAD: `126f0a541a01d1ba1374a5e4abc9a85134b7fe7e`.

## Scope and preflight

**No reversed-B full calculation, production/reference equity experiment or
genuine execution authorization was performed.** No range calculation, permit,
execution ledger or attempt was created. No ignored entry, including synthetic
smoke, was selected. Historical authorizations remain consumed. The new static
authorization string in test-harness source defines a future guard identity;
it is not an owner grant or an enabled execution environment variable.

Preflight confirmed expected origin, branch, exact HEAD and a clean tree including
untracked files. `rust-toolchain.toml` pins 1.100.1 with rustfmt/clippy.
Actual tools were `rustc 1.100.1 (20ddd0171 2026-11-25)`, Cargo 1.100.1,
host `x86_64-pc-windows-msvc`, LLVM 23.1.5. Compiler commit:
`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`.
No PE3 environment variables or active equity experiment were found. Cargo/rustc
processes were observed while this task's ordinary baseline build was running;
no equity supervisor/reference process was reported. No relevant processes
remained after verification.
The user Cargo bin directory was prepended to the verification shell PATH.
Git used command-local safe-directory handling; no configuration or permissions
changed. Git global-ignore access/LF-CRLF warnings were nonfatal.

Inspected applicable `AGENTS.md`, the [PE3 plan](../plans/pe3-equity-plan.md),
[ADR-0004](../decisions/ADR-0004-equity-semantics.md),
[acceptance audit](pe3-final-acceptance.md),
[5E1 evidence](pe3-task5e1-ready-hardening.md),
[production child/candidate harness](../../tests/equity_supervised.rs),
[supervisor](../../tests/support/pe3_supervisor.rs),
[differential tests](../../tests/equity_differential.rs),
[B1 evidence](pe3-task4b2-b1-evidence.md) and
[5C2 full-reference result](pe3-task5c2-full-oracle-result.md).

The ordinary baseline `cargo test --locked` completed before any source edit:
**181 passed, 16 ignored, 0 failed; exit 0**. No unexpected source or environment
difference required scope expansion.

## Candidate mapping and minimal implementation

Only `tests/equity_supervised.rs` changes. `Candidate::BR` adds one exact entry
to the existing parse, pair, ID, authorization and cards matches. Existing
candidate-driven parent, child and supervisor execution bodies are reused without
modification. No arbitrary-pair parser, new execution entry or runtime golden is
introduced. Existing positive/negative candidate tables now recognize BR instead
of treating its specifically approved pair as unsupported.

| Candidate | Oriented Hero/Villain pair | Card IDs in supplied order | Static guard identity |
|---|---|---|---|
| A (unchanged) | `Ac Ad\|Ah As` | 48, 49, 50, 51 | `EXECUTE-ONE-ACAD-AHAS` |
| B (unchanged) | `As Kh\|Qc Qd` | 51, 46, 40, 41 | `EXECUTE-ONE-PE3-CANDIDATE-B` |
| C (unchanged) | `7c 6c\|Ad Kh` | 20, 16, 49, 46 | `EXECUTE-ONE-PE3-CANDIDATE-C` |
| BR (new) | `Qc Qd\|As Kh` | **40, 41, 51, 46** | `EXECUTE-ONE-PE3-CANDIDATE-B-REVERSE` |

BR accepts exactly `Qc Qd|As Kh`. Reordered cards (`Qd Qc|As Kh`,
`Qc Qd|Kh As`), altered spacing/case, extra players and other hands fail parsing.
`As Kh|Qc Qd` remains original B, with its original identity and permission
requirement. The candidate ID `BR` alone is not an accepted pair spelling.

The existing measurement formatter emits BR's candidate/orientation metadata;
its test uses a synthetic source and timing, not a real measurement. All four
authorization identities are distinct. Tests exercise the full 4×4 candidate/token
matrix: matching identities pass only synthetic metadata validation, every
cross-candidate pairing fails, and missing authorization fails before work.
Passing a pure guard test does not launch a child or issue owner permission.

## Mathematical prediction, not execution evidence

Historical production B1 source:
`1b9b0f5f055acbe3d4d749badaf840d560c19b95`.
Complete authored independent B reference source:
`759cb6850b6fa20ac5fe195feca5b3236f7417f5`.
Both recorded original B as Hero `As Kh`, Villain `Qc Qd` with the same counts.
Those are historical observations, not new results from this task.

| Quantity | Historical original B | Predicted future BR |
|---|---:|---:|
| W | 730,541 | **975,909** |
| L | 975,909 | **730,541** |
| T | 5,854 | **5,854** |
| N | 1,712,304 | **1,712,304** |
| H2 | 1,466,936 | **1,957,672** |
| V2 | 1,957,672 | **1,466,936** |

The four excluded hole cards are unchanged, so the legal board set is identical.
For every board, exchanging players reverses a strict win/loss and preserves a
tie. This bijection exchanges W/L and H2/V2 while preserving T/N. Therefore:

```text
C(48,5) = 48*47*46*45*44/120 = 1,712,304
975,909 + 730,541 + 5,854 = 1,712,304
2*975,909 + 5,854 = 1,957,672
2*730,541 + 5,854 = 1,466,936
1,957,672 + 1,466,936 = 3,424,608 = 2*N
```

The ordinary test derives the swapped tuple from literal historical B integers,
compares it with the independently specified BR tuple, checks the same excluded
cards, and uses checked multiplication/addition/division for board total and
conservation. No board is evaluated or enumerated by the new tests. These
predictions do not close the acceptance requirement for an actual completed
reversed matchup. No BR expected counts are imposed by a newly executing golden.

## Guard and safety coverage

Five new ordinary tests cover identity/card mapping, authorization isolation,
source/platform/limits, checked mathematical predictions and frozen A/B/C
identities. Existing tests remain and their applicable candidate tables include
BR. The inherited exact-entry test covers both existing names:
`pe3_supervisor_candidate` and `pe3_exact_candidate`; missing flags, broad ignored
selection, extra names and duplicate selections remain rejected.

BR-specific synthetic tests reject missing authorization; empty, malformed,
nonhex, wrong or missing reviewed SHA; debug mode; non-Windows mode; and both
one-below/one-above changes to each of the four approved numeric limits. These
are synthetic flag/metadata tests, not actual Linux process-supervision runs.
Live reviewed-HEAD/clean-tree checks remain in the unmodified supervisor, with
its ordinary source-attestation regressions still passing.

The supervisor's Git blob is unchanged:
`e96193e8f9b3b2837072684ced44c736ecd0665e` matches both the working file's
Git hash and `HEAD:tests/support/pe3_supervisor.rs`. Thus 5E1's strict READY
parser, actual launch-entry/PID/nonce binding, post-exit revalidation, IPC, Job
membership/one-child ownership, hard watchdog and cleanup are preserved.
The production envelope remains 115,000/120,000 ms, 536,870,912 bytes memory,
1,048,576 bytes output with the existing diagnostic reserve, and 250 ms maximum
monitoring gap. No retry or limit increase was added. Production library,
reference code, CI and historical evidence are unchanged.

## RED/GREEN and verification

| Check | Actual result |
|---|---|
| Baseline `cargo test --locked` | PASS: 181 passed, 16 ignored, 0 failed; exit 0 |
| RED `cargo test --locked --test equity_supervised reversed_b -- --nocapture` | Four new BR tests failed with `unsupported pair`, exit 101, before adding the variant/mappings; compilation succeeded |
| GREEN `cargo test --locked --test equity_supervised` | PASS: 42 passed, 7 ignored, 0 failed; exit 0 |
| `cargo test --locked` | PASS: 186 passed, 16 ignored, 0 failed; 0 doc tests; exit 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0; final two-file scope and report whitespace/link checks also pass |

Logs are local ignored build artifacts:
`target/pe3-task5e2-baseline.log`, `target/pe3-task5e2-red.log`,
`target/pe3-task5e2-focused.log`, `target/pe3-task5e2-ordinary.log`.
PowerShell may render redirected native Cargo stderr as `NativeCommandError`
text; native exit codes and test summaries above are the actual results.
All 16 ignored entries remained unselected, including real production/reference
calculations and synthetic supervisor smoke. No smoke rerun was necessary because
supervision and guard implementation bodies did not change. Existing ordinary
READY, differential, mathematical, evaluator and range tests passed. These local
working-tree checks are not a new remote CI run or owner approval.

## Independent read-only review

Reviewer `pe3_reversed_b_preparation_review` independently inspected the request,
relevant instructions, source diff, original B1/5C2 observations and existing
execution paths. Final findings: **Critical 0, Important 0, Minor 0**.
The reviewer confirmed exact BR orientation/card IDs, isolated authorization,
unchanged A/B/C mappings, checked swap derivation and unchanged guard/supervisor
execution bodies. The reviewer also inspected this report and baseline, RED,
focused and ordinary logs, confirmed the two-file inventory and unchanged
supervisor blob, and found no documentation corrections or outstanding issues.
The reviewer performed no tests, experiments, permits, edits or Git mutations.

## File inventory, Git state and separate execution gate

Only these two files are changed:

1. Modified `tests/equity_supervised.rs`.
2. Created `docs/reviews/pe3-task5e2-reversed-b-preparation.md`.

Final verified status:

```text
 M tests/equity_supervised.rs
?? docs/reviews/pe3-task5e2-reversed-b-preparation.md
```

Nothing is staged, committed, pushed or merged. No other source/configuration,
previous report, supervisor or production file is modified. No genuine execution
permission is included: any future BR run requires review of this preparation,
a fresh reviewed clean source checkpoint and separate explicit owner authorization
for one supervised attempt within the unchanged envelope. This dirty preparation
checkout is not ready for execution under the clean-source guard. The actual
reversed-B count verification and real public range integration gaps remain open.
No PE4, CFR, PokerCoachApp, caching or batching work was started.
