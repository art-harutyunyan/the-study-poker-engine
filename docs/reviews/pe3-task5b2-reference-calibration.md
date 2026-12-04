# PE3 Task 5B2 - First supervised independent reference calibration

## Result and scope

**SUCCESS.** Exactly one owner-authorized Windows release B/256 reference
calibration was invoked. Observed W=114, L=142, T=0 matches the approved Task 5A
sample target; 114 + 142 + 0 = 256. No retry, full reference matchup, production
full equity calculation, range workload or extra synthetic experiment occurred.

Expected and observed source: `31c9f425376154de0bf3a98e14e6de99e9ebace0`.
Branch: `feature/pe3-heads-up-equity`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Attempt: `867cda57c10c219688df0decd14fdb86`.
Invocation intent timestamp: `2026-12-04T21:11:34.0987038Z`
(2026-12-05 01:11:34 Armenia time).
Terminal ledger timestamp: `2026-12-04T21:11:35.0446350Z`.

This is reproducibility evidence for 256 selected independent reference outcomes.
It is not a complete 1,712,304-board comparison or independent external poker
oracle certification. No production, reference, test or supervisor source changed.

## Independent pre-execution review

A separate read-only reviewer, `/root/reference_calibration_preflight_review`,
reviewed final committed Task 5B1 source at the approved SHA before any valid
permit was prepared. Findings: **Critical=0, Important=0, Minor=0**.

The review covered exact READY/PID/nonce framing, partial READY handling,
malformed/duplicate rejection, removal of only the validated handshake line from
result parsing, checkout-bound permits, stable source/attempt replay prevention,
Windows/Linux conditional compilation, library/reference snapshot coverage,
exact ignored selection, real/synthetic separation and process cleanup. It
confirmed the earlier Important corrections. The reviewer executed no tests,
calibrations or mutations and made no external oracle certification claim.

## Preflight and preparation

Applicable instructions, PE3 plan, ADR-0004, Task 5A/5B1 evidence and all four
reference source files were inspected. HEAD, branch and the complete working
tree (including untracked files) were checked clean before preparation, after
compilation and immediately before invocation. Existing source snapshots and
reference behavior were unchanged. Parent and child source snapshot checks also
passed within the committed execution path.

The exact preparation command passed without executing tests:

```powershell
cargo test --release --locked --test reference_supervised --no-run
```

Prepared executable:
`C:\Arthur\Repos\Poker\the-study-poker-engine\target\release\build\study-poker-engine\0c07007f42c32244\out\reference_supervised-0c07007f42c32244.exe`

Executable SHA-256:
`df7d57c6463f6e7b2ab77a30c1f6426bb1c42eb94a81ccdf290fd3496c11785c`.

Dynamic checks were repeated in the actual invocation environment:

| Check | Observed |
|---|---|
| Machine / account | Windows `ARTHUR-PC` / `ARTHUR-PC\Lenovo` |
| Native cwd / compiled manifest directory | `C:\Arthur\Repos\Poker\the-study-poker-engine` |
| Active toolchain | `1.100.1-x86_64-pc-windows-msvc` from pinned toolchain file |
| rustc | `1.100.1 (20ddd0171 2026-11-25)`; host `x86_64-pc-windows-msvc` |
| Compiler full commit | `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf` |
| Cargo | `1.100.1 (3acc79c0c 2026-11-05)` |
| Git | `C:\Program Files\Git\mingw64\bin\git.exe`, `2.45.2.windows.1` |
| Concurrent equity/reference/Cargo/rustc processes | None |
| Common mutex | `Local\TheStudyPe3EquitySupervisor` absent |
| Existing PE3 execution variables | None |
| External free storage before preparation | 53,615,529,984 bytes |

Cargo metadata supplied exact manifest spelling/casing, corroborated by the
manifest directory literal in the prepared executable. Slash normalization was
identical to committed `permit_text()`. Git preflight used a command-local
`safe.directory` for this checkout; no Git configuration was changed.

## Sample and one-use permit

Candidate **B**, hero `As Kh`, villain `Qc Qd`, oriented pair `As Kh|Qc Qd`.
Selector `lex-spread-v1`, exactly 256 boards. The complete CSV in the immutable
intent ledger was passed unchanged through `PE3_REF_ORDINALS`:

`ordinal(i) = floor(i * 1712303 / 255)`, for every integer `i=0..255`.

Integer division was used. Before invocation and again during evidence analysis,
every ordinal was verified against this formula: 256 distinct entries, strictly
increasing, in domain 0..1712303. First three: `0,6714,13429`; last two:
`1705588,1712303`. This is the unchanged Task 5A sequence and the committed
`spread_ordinals(256)` identity. The harness checked legal, distinct boards and
exact configuration before accepting the sample.

External store derived from the compiled checkout parent:
`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence`.
It is outside the checkout and OS temporary directories. It did not exist before
this task. The attempt was generated using .NET's secure system RNG (16 bytes,
lowercase hexadecimal), checked against historical and existing reference
evidence, and used in a new unique directory. No file was overwritten.

Attempt evidence directory, called **D** below:

`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence\B256-31c9f425376154de0bf3a98e14e6de99e9ebace0-867cda57c10c219688df0decd14fdb86`

Exact `D\permit.txt` content (UTF-8 without BOM, LF only, final newline):

```text
PE3_REF_PERMIT_V1
checkout=C:/Arthur/Repos/Poker/the-study-poker-engine
source=31c9f425376154de0bf3a98e14e6de99e9ebace0
attempt=867cda57c10c219688df0decd14fdb86
pair=As_Kh|Qc_Qd
selector=lex-spread-v1
count=256
```

Permit bytes were compared exactly against the implementation contract before
invocation and during evidence analysis. The permit and initial intent ledger
used CreateNew, WriteThrough and `Flush(true)`. Ledger appends also used
WriteThrough and durable flush, with bounded writes. The three JSONL records are:

1. `NOT-INVOKED / ABOUT-TO-CONSUME`: owner scope, source, attempt, complete
   ordinal CSV, command, limits, review/preflight, allowance=1 and retries=0.
2. `INVOCATION-BEGIN; OWNER ALLOWANCE CONSUMED; NO RETRY`.
3. `TERMINAL - NO RETRY`: numeric exit, bounded output hash/length, marker
   content/hash, variable/process cleanup and historical evidence inventory.

The supervisor, not the wrapper, created this stable source/attempt marker:

`C:\Arthur\Repos\Poker\pe3-reference-attempt-evidence\31c9f425376154de0bf3a98e14e6de99e9ebace0-867cda57c10c219688df0decd14fdb86.consumed`

```text
PE3_REF_CONSUMED_V1 source=31c9f425376154de0bf3a98e14e6de99e9ebace0 attempt=867cda57c10c219688df0decd14fdb86 nonce=000000000000000018ee2948f6c554f8
```

**One invocation, one child attempt, zero retries. Owner allowance consumed.**
The permit, source/attempt identity and marker must not be reused.

## Exact invocation and captured output

Only the 13 necessary owner-specified PE3_REF variables were set for the parent:
authorization, pair, selector, count, full ordinals, reviewed SHA, attempt,
permit and five limits. Child-specific nonce/source/toolchain fields were
supplied by the reviewed supervisor.

```powershell
cargo test --release --locked --test reference_supervised pe3_reference_supervisor_calibration -- --ignored --exact --nocapture --test-threads=1
```

Numeric Cargo exit: **0**. Complete combined parent stdout/stderr, captured as
UTF-8 text with LF line endings in `D\supervisor-output.txt`:

```text
    Finished `release` profile [optimized] target(s) in 0.03s
     Running tests\reference_supervised.rs (target\release\build\study-poker-engine/0c07007f42c32244\out\reference_supervised-0c07007f42c32244.exe)

running 1 test
test pe3_reference_supervisor_calibration ... PE3_REF_RUN Report { fixture: "calibration", attempts: 1, reaped: true, elapsed_ms: 114, max_sample_gap_ms: 21, retained_bytes: 534, log_limit: 1048576, exit_code: Some(0), outcome: "success", ready: true, output_preview: "\nrunning 1 test\ntest pe3_reference_calibration_child ... PE3_REF_READY=24400:000000000000000018ee2948f6c554f8\nPE3_REF_PROGRESS processed=64\nPE3_REF_PROGRESS processed=128\nPE3_REF_PROGRESS processed=192\nPE3_REF_PROGRESS processed=256\nPE3_REF_SAMPLE candidate=B pair=As_Kh|Qc_Qd selector=lex-spread-v1 count=256 W=114 L=142 T=0 source=31c9f425376154de0bf3a98e14e6de99e9ebace0 attempt=867cda57c10c219688df0decd14fdb86 kernel_ns=23940900\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.04s\n\n", forced: false, trigger: "", child_pid: 24400, nonce: "000000000000000018ee2948f6c554f8", peak_working_set: 5898240, output_bytes: 534, cancellation_to_exit_ms: None, active_after_exit: 0, memory_limit: 536870912, termination_to_exit_ms: None }
PE3_REF_ACCEPTED_SAMPLE source=31c9f425376154de0bf3a98e14e6de99e9ebace0 attempt=867cda57c10c219688df0decd14fdb86 count=256
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.52s

```

The Rust-escaped child preview was decoded and its UTF-8 length checked against
both reported raw and retained child lengths: **534 = 534 = 534 bytes**. Thus the
preview contains the complete child output, rather than a truncated excerpt.
The outer capture was bounded and its truncation flag is false.

## Protocol, mathematics and performance

Exactly one READY record has the accepted libtest prefix, child PID `24400` and
nonce `000000000000000018ee2948f6c554f8`, matching parent report and marker.
Exactly four progress records occurred, in order: **64, 128, 192, 256**.
Exactly one complete sample and one parent accepted-sample record carry the
correct SHA, attempt, candidate, pair, selector and count. `PE3_VERIFIED` does not
occur. No complete-equity success classification was emitted.

READY validation is directly recorded. START is not a standalone captured output
record; its acceptance follows from the reviewed bridge path, which requires a
valid current-nonce START before reference work, and the successful sample.

| Measurement | Actual | Approved envelope / interpretation |
|---|---:|---|
| W / L / T | 114 / 142 / 0 | Expected 114 / 142 / 0; total 256 |
| Sample kernel duration | 23,940,900 ns = 0.0239409 s | Positive, within cooperative deadline |
| Supervised child duration | 114 ms = 0.114 s | Cooperative 115,000 ms; hard 120,000 ms |
| Selected boards per kernel second | 10,692.9982 | 256 / 0.0239409 |
| Selected boards per supervised second | 2,245.6140 | 256 / 0.114 |
| Source-implied oracle_best calls | 512 | Two players per selected board |
| Source-implied oracle_five calls | 10,752 | 512 seven-card evaluations times 21 subsets |
| Peak child working set | 5,898,240 bytes = 5.625 MiB | Stop trigger 536,870,912 bytes |
| Maximum monitoring gap | 21 ms | Stop trigger 250 ms |
| Raw / retained child output | 534 / 534 bytes | Combined ceiling 1,048,576 bytes |
| Parent diagnostic reserve | 65,536 bytes | Preserved inside combined ceiling |
| Combined outer output file | 1,511 bytes | No outer capture truncation |
| Child attempts / Cargo invocations | 1 / 1 | No parallelism; no retries |
| Child exit / supervisor outcome | 0 / success | Parent Cargo exit 0 |
| Reaped / active Job members after exit | true / 0 | No remaining child |
| Forced termination / trigger | false / empty | No resource stop |
| Cancellation / termination acknowledgement timing | None / None | No cancellation or forced termination |

The sample-kernel timer includes checkpoints, configuration validation, legal
deck/board selection, two independent player evaluations per board, counters,
checks and bounded progress reporting. It excludes configuration/source/permit
attestation, handshake, initial literal combo construction and final sample
formatting. These rates are **not pure evaluator throughput**. The outer libtest
duration (0.52 s) includes parent setup/verification; it is distinct from the
114 ms supervised child duration. No full-workload runtime guarantee or
projection is made. Memory and monitoring limits are sampled stop triggers,
not physical instantaneous caps.

## Durable evidence lengths and SHA-256

Names without a full path are inside **D**, defined above. The marker is in its
parent store. These hashes were recalculated after the terminal append.

| File | Bytes | SHA-256 |
|---|---:|---|
| `execution-ledger.jsonl` | 9,260 | `11b62c0a7063886ed3582504cb7b759ddb0d5fdd026da2938d6bf0336a8a0795` |
| `permit.txt` | 211 | `707f27c2d0555a4e62aec6a64b05d74a3f874a853f6583c23b2d5f7aa76fc0cf` |
| `supervisor-output.txt` | 1,511 | `42c898db20308547d88373290305bc42c8c8288cbcb293b7a34f3f215ea72fed` |
| `<source>-<attempt>.consumed` | 148 | `c1245988eca3290930917780c52a962c821ce0b6b22a5c7fbd1efcb257060183` |

The external evidence totals 11,130 bytes. A separate temporary analysis asserted
exact permit/marker bytes, complete ordinal identity, protocol cardinalities,
sample arithmetic, timings/resources, exit/cleanup, hashes and one-attempt
accounting. All assertions passed. Its first sandbox shell invocation was
blocked by execution policy; the authorized normal Windows environment ran
analysis successfully without changing policy or invoking calibration again.

All execution-specific PE3_REF variables were removed in `finally`, before the
terminal ledger append. The terminal process scan found no equity/reference,
Cargo or rustc process. Existing A1/A2/B1/C1 files were inventoried with lengths
and SHA-256 before/after and are unchanged; both inventories are in the ledger.
Task 5A/5B1 and all other tracked files remain unchanged.

## Post-execution verification and review

| Command | Result |
|---|---|
| `cargo test --locked` | PASS, exit 0: 154 passed, 11 ignored, 0 failed; doc tests 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0 in normal Windows environment |
| `git status --short` | PASS, exit 0; only `?? docs/reviews/pe3-task5b2-reference-calibration.md` |

An initial plain `git diff --check` in the restricted sandbox returned 129
(`Not a git repository`). This is an environment/ownership context difference;
the calibration's actual Windows Git preflight passed. Final ordinary Git checks
passed in the normal execution environment without changing configuration.
Final HEAD remained the approved SHA.
All ignored calibration/full-equity entries remained ignored in the Cargo gate.

Separate read-only post-execution reviewer:
`/root/reference_calibration_evidence_review`. Findings:
**Critical=0, Important=0, Minor=0**. Assessment: **PASS for the authorized
single B/256 calibration**.

The reviewer independently checked the actual four durable file lengths/hashes,
prepared executable hash, exact permit bytes/final newline, marker binding,
three ledger records and one-invocation/zero-retry accounting. They recomputed
all 256 ordinals, decoded the complete 534-byte child output, checked exact
READY/progress/sample/accepted records, W/L/T arithmetic and Task 5A agreement,
source-implied evaluator calls, timing rates/scope, resource compliance,
exit/reaping/zero Job members, cleanup records and unchanged historical hashes.
They confirmed START acceptance is correctly distinguished as inferred from
the reviewed bridge path. No tests, calibration, authorization changes or file
mutations were performed by the reviewer. Ordinary regression results were
reviewed as recorded execution evidence, not rerun. This independently validates
evidence consistency and the bounded reference execution, **not external
poker-oracle certification**.

## Next gate

Owner review of this one calibration and its evidence is required before any
new experiment. A complete 1,712,304-board independent reference matchup remains
**unapproved** and requires its own explicit authorization, reviewed bounded
execution plan and fresh attempt identity. No commit, push, merge or deployment
was performed.
