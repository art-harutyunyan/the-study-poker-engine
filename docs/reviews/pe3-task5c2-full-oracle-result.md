# PE3 Task 5C2 - Independent full-count oracle result

## Result and authorization accounting

**SUCCESS.** Exactly one owner-authorized independent PE2 reference calculation
completed all **1,712,304** legal boards for Candidate **B**, Hero `As Kh`,
Villain `Qc Qd`, oriented pair `As Kh|Qc Qd`, selector `lex-full-v1`.
The independently computed exact W/L/T matches historical B1 production:
**730,541 / 975,909 / 5,854**.

Approved and observed source:
`759cb6850b6fa20ac5fe195feca5b3236f7417f5`.
Branch: `feature/pe3-heads-up-equity`.
Repository: `art-harutyunyan/the-study-poker-engine`.
Attempt: `c83e3eca68ca52432911624b1bd92d4f`.

Owner Task 5C2 authorized one full B calculation under the explicit 600/660-second
envelope. **One invocation, one child attempt, zero retries. Permission consumed.**
No other full calculation, reversed full matchup, production full matchup,
smoke, calibration, range workload or performance repeat was run in this task.
No source was changed.

Invocation began `2026-12-04T22:18:51.1971253Z`
(2026-12-05 02:18:51 Armenia time). Terminal ledger timestamp:
`2026-12-04T22:21:53.1494545Z`.

This establishes one independently evaluated complete fixed-pair comparison.
It is not validation of every possible poker matchup, external poker-oracle
certification, automatic final PE3 acceptance or permission to start PE4.

## Mandatory independent pre-execution review

Fresh separate read-only reviewer:
`/root/full_oracle_execution_preflight_review`.
Reviewed exact committed approved HEAD and clean branch before any valid permit
was generated. Findings: **Critical=0, Important=0, Minor=0**.

The reviewer confirmed complete ordinal ownership and distinct legal coverage,
four-card exclusions, binomial unranking bijection, immutable independent PE2
ranking, checked integer/tie arithmetic, complete-only publication, all required
checkpoints, canonical 27-record progress/result validation and historical
comparison only after completion. They reviewed full-only permit/source/attempt
binding and atomic durable consumption, compiler/snapshot identity, exact
READY/PID/nonce/partial/duplicate handling, START/PING/CANCEL, one-child Job,
kill-on-close, shared mutex, independent watchdog, memory/output/gap checks and
reaping/zero-membership acceptance. Production/calibration separation was intact.

They read the task, repository instructions, ADR-0004, PE3 plan and Task
5A/5B1/5B2/5C1 reports. They ran no tests/calculations/smoke, created no permit or
marker, set no authorization and changed no files. Source review did not itself
establish runtime success or count certification.

## Preflight and executable identity

Applicable instructions and referenced architecture/evidence/source were read.
Correct origin, exact SHA, feature branch and completely clean working tree,
including untracked files, were checked before and after release preparation and
immediately before invocation. Current full adapter/supervisor/shared-reference
SHA-256 values match the Task 5C1 review. Existing production/calibration
supervisors and immutable reference evaluator were unchanged; baseline-to-HEAD
changes were only the four allowed Task 5C1 files.

Exact preparation command passed without executing tests:

```powershell
cargo test --release --locked --test reference_full_supervised --no-run
```

Dynamic preflight was repeated in the actual Windows invocation environment:

| Check | Observed |
|---|---|
| Machine / account | `ARTHUR-PC` / `ARTHUR-PC\Lenovo` |
| Native checkout / compiled manifest directory | `C:\Arthur\Repos\Poker\the-study-poker-engine` |
| Active toolchain | `1.100.1-x86_64-pc-windows-msvc`, pinned by repository |
| rustc | `1.100.1 (20ddd0171 2026-11-25)`; host `x86_64-pc-windows-msvc` |
| Compiler commit | `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf` |
| Cargo | `1.100.1 (3acc79c0c 2026-11-05)` |
| Git | `C:\Program Files\Git\mingw64\bin\git.exe`, `2.45.2.windows.1` |
| Concurrent equity/reference/Cargo/rustc | None |
| Shared mutex | `Local\TheStudyPe3EquitySupervisor` absent |
| Existing PE3 execution variables | None |
| External available bytes | 53,488,984,064 |
| New attempt permit/marker before preparation | Absent |

Prepared release executable:
`C:\Arthur\Repos\Poker\the-study-poker-engine\target\release\build\study-poker-engine\2577a7b077ca1f27\out\reference_full_supervised-2577a7b077ca1f27.exe`

Executable SHA-256:
`08d2a6b8ef261f4b547a2d49acd805d80f8041847693591e952f343c91af9ea8`.

Cargo metadata supplied exact manifest spelling/casing, corroborated by the
compiled directory literal in that executable. Parent and child runtime source
snapshots/compiler/permit/Job checks passed. Git checks used command-local
`safe.directory` for this checkout; no Git configuration or security policy changed.

## Durable external permit and accounting

Store derived from the compiled checkout parent:
`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence`.
The store was initially absent and was prepared only after review/preflight.
It is outside the checkout and OS temporary storage. A fresh 16-byte system
cryptographic RNG identity was converted to lowercase 32-hex and checked against
prior production/calibration evidence and existing full-store identities.

Unique CreateNew attempt directory, **D** below:

`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence\BFull-759cb6850b6fa20ac5fe195feca5b3236f7417f5-c83e3eca68ca52432911624b1bd92d4f`

Exact `D\permit.txt` bytes are UTF-8 without BOM, LF only, with final newline:

```text
PE3_REF_FULL_PERMIT_V1
checkout=C:/Arthur/Repos/Poker/the-study-poker-engine
source=759cb6850b6fa20ac5fe195feca5b3236f7417f5
attempt=c83e3eca68ca52432911624b1bd92d4f
pair=As_Kh|Qc_Qd
selector=lex-full-v1
count=1712304
```

Permit bytes were compared exactly with the committed contract before launch
and during post-run validation. No existing file was overwritten. The separate
`D\execution-ledger.jsonl` used CreateNew/WriteThrough/durable flush before
invocation and durable flushed appends. Its three records are:

1. `NOT-INVOKED / ABOUT-TO-CONSUME`: owner scope, SHA, attempt, pair, exact domain,
   command, limits, review/preflight, binary/source identities, allowance 1,
   retries 0, permit hash and historical file inventory.
2. `INVOCATION-BEGIN; OWNER ALLOWANCE CONSUMED; NO RETRY`.
3. `TERMINAL - NO RETRY`: exit 0, output length/hash, marker content/hash,
   no truncation/exception, cleared variables, no remaining processes and
   unchanged historical evidence.

The reviewed supervisor atomically created, before its sole spawn:

`C:\Arthur\Repos\Poker\pe3-reference-full-attempt-evidence\759cb6850b6fa20ac5fe195feca5b3236f7417f5-c83e3eca68ca52432911624b1bd92d4f.consumed`

```text
PE3_REF_FULL_CONSUMED_V1 source=759cb6850b6fa20ac5fe195feca5b3236f7417f5 attempt=c83e3eca68ca52432911624b1bd92d4f nonce=000000000000000018ee2cf4ee1bf5f0
```

The wrapper did not create the marker. Its source/attempt key, full-only version
and nonce bind this execution; the permit/marker/identity must not be reused.

## Sole invocation and complete bounded output

Only the twelve required parent `PE3_REF_FULL_*` values were set: authorization,
pair, selector, count, reviewed SHA, attempt, permit and five numeric limits.
The parent supplied child-specific nonce/source/toolchain fields.

```powershell
cargo test --release --locked --test reference_full_supervised pe3_reference_full_supervisor -- --ignored --exact --nocapture --test-threads=1
```

Numeric Cargo exit **0**. Complete merged stdout/stderr was retained as UTF-8 LF
text in `D\supervisor-output.txt`. The outer capture was bounded to 65,536 UTF-16
characters, with bounded durable writes; its truncation flag is false.

```text
    Finished `release` profile [optimized] target(s) in 0.06s
     Running tests\reference_full_supervised.rs (target\release\build\study-poker-engine/2577a7b077ca1f27\out\reference_full_supervised-2577a7b077ca1f27.exe)

running 1 test
test pe3_reference_full_supervisor ... PE3_REF_FULL_RUN Report { fixture: "full", attempts: 1, reaped: true, elapsed_ms: 181099, max_sample_gap_ms: 82, retained_bytes: 1643, log_limit: 1048576, exit_code: Some(0), outcome: "success", ready: true, output_preview: "\nrunning 1 test\ntest pe3_reference_full_child ... PE3_REF_FULL_READY=48552:000000000000000018ee2cf4ee1bf5f0\nPE3_REF_FULL_PROGRESS processed=65536\nPE3_REF_FULL_PROGRESS processed=131072\nPE3_REF_FULL_PROGRESS processed=196608\nPE3_REF_FULL_PROGRESS processed=262144\nPE3_REF_FULL_PROGRESS processed=327680\nPE3_REF_FULL_PROGRESS processed=393216\nPE3_REF_FULL_PROGRESS processed=458752\nPE3_REF_FULL_PROGRESS processed=524288\nPE3_REF_FULL_PROGRESS processed=589824\nPE3_REF_FULL_PROGRESS processed=655360\nPE3_REF_FULL_PROGRESS processed=720896\nPE3_REF_FULL_PROGRESS processed=786432\nPE3_REF_FULL_PROGRESS processed=851968\nPE3_REF_FULL_PROGRESS processed=917504\nPE3_REF_FULL_PROGRESS processed=983040\nPE3_REF_FULL_PROGRESS processed=1048576\nPE3_REF_FULL_PROGRESS processed=1114112\nPE3_REF_FULL_PROGRESS processed=1179648\nPE3_REF_FULL_PROGRESS processed=1245184\nPE3_REF_FULL_PROGRESS processed=1310720\nPE3_REF_FULL_PROGRESS processed=1376256\nPE3_REF_FULL_PROGRESS processed=1441792\nPE3_REF_FULL_PROGRESS processed=1507328\nPE3_REF_FULL_PROGRESS processed=1572864\nPE3_REF_FULL_PROGRESS processed=1638400\nPE3_REF_FULL_PROGRESS processed=1703936\nPE3_REF_FULL_PROGRESS processed=1712304\nPE3_REF_FULL_RESULT candidate=B pair=As_Kh|Qc_Qd selector=lex-full-v1 count=1712304 W=730541 L=975909 T=5854 H2=1466936 V2=1957672 hero=1466936/3424608 villain=1957672/3424608 hero_equity=0.42835150767620706 villain_equity=0.57164849232379300 source=759cb6850b6fa20ac5fe195feca5b3236f7417f5 attempt=c83e3eca68ca52432911624b1bd92d4f kernel_ns=181029963800 complete=true\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 23 filtered out; finished in 181.04s\n\n", forced: false, trigger: "", child_pid: 48552, nonce: "000000000000000018ee2cf4ee1bf5f0", peak_working_set: 5857280, output_bytes: 1643, cancellation_to_exit_ms: None, active_after_exit: 0, memory_limit: 536870912, termination_to_exit_ms: None }
PE3_REF_FULL_RESULT candidate=B pair=As_Kh|Qc_Qd selector=lex-full-v1 count=1712304 W=730541 L=975909 T=5854 H2=1466936 V2=1957672 hero=1466936/3424608 villain=1957672/3424608 hero_equity=0.42835150767620706 villain_equity=0.57164849232379300 source=759cb6850b6fa20ac5fe195feca5b3236f7417f5 attempt=c83e3eca68ca52432911624b1bd92d4f kernel_ns=181029963800 complete=true
PE3_REF_FULL_HISTORICAL candidate=B W=730541 L=975909 T=5854 source=759cb6850b6fa20ac5fe195feca5b3236f7417f5 attempt=c83e3eca68ca52432911624b1bd92d4f
PE3_REF_FULL_COMPARISON matched=true source=759cb6850b6fa20ac5fe195feca5b3236f7417f5 attempt=c83e3eca68ca52432911624b1bd92d4f
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 23 filtered out; finished in 181.27s

```

The Rust-escaped child preview was independently decoded. Its UTF-8 size equals
both raw and retained child capture: **1,643 = 1,643 = 1,643 bytes**. The preview
is therefore complete. Exactly one result occurs in the child protocol; the
parent re-emits that same verified result as a plain record before comparison.
This is one computation and one child result, not a second calculation.

## Complete-domain/protocol and mathematical verification

The reviewed implementation independently derives `C(48,5)` and owns the loop
over ordinals 0..1712303, with a legal 48-card deck and accepted binomial
unranking. Prefix blocks partition combinations bijectively, so those ordinals
cover each distinct legal board exactly once. Immutable PE2 bitmask best-five
ranking evaluates both players; production evaluation/traversal does not enter
this calculation. Completion requires checked accumulation and final controls.

Exactly 27 child progress records were verified, in this exact sequence:

```text
65536,131072,196608,262144,327680,393216,458752,524288,589824,
655360,720896,786432,851968,917504,983040,1048576,1114112,
1179648,1245184,1310720,1376256,1441792,1507328,1572864,
1638400,1703936,1712304
```

One exact READY record has child PID **48552** and nonce
`000000000000000018ee2cf4ee1bf5f0`, matching parent report and marker. START is
not separately logged: its successful current-nonce acceptance is established
by the reviewed bridge path requiring START before work, plus the completed
successful full result. READY is directly captured. Source, attempt,
candidate, pair, selector, count and `complete=true` all match. No `PE3_REF_SAMPLE`
or `PE3_VERIFIED` classification occurs in this run's output.

| Quantity | Actual independent result |
|---|---:|
| W | 730,541 |
| L | 975,909 |
| T | 5,854 |
| N = W+L+T | 1,712,304 |
| H2 = 2W+T | 1,466,936 |
| V2 = 2L+T | 1,957,672 |
| H2+V2 = 2N | 3,424,608 |
| Exact Hero equity | 1,466,936 / 3,424,608 |
| Exact Villain equity | 1,957,672 / 3,424,608 |
| Hero floating conversion | 0.42835150767620706 (about 42.8351507676%) |
| Villain floating conversion | 0.57164849232379300 (about 57.1648492324%) |

Counts, doubled numerators and denominator conserve exactly. Both floating
conversions match the rational-derived values and sum to one within the
predeclared `4*f64::EPSILON` absolute bound; no half ties were truncated.

Historical production comparison was performed only after independent completion
and validation. All three W/L/T integers agree, as do N/H2/V2, and exactly one
`PE3_REF_FULL_COMPARISON matched=true` is present.

Historical B1 production source:
`1b9b0f5f055acbe3d4d749badaf840d560c19b95`.
Original evidence:
`C:\Arthur\Repos\Poker\pe3-experiment-evidence\B1-1b9b0f5f055acbe3d4d749badaf840d560c19b95\supervised-output.txt`
(1,599 bytes, SHA-256
`87c0fd608e92bcaf172c2f471b626f192756f9b8db72a6648f61c483243dc352`).
Its ledger is 3,213 bytes, SHA-256
`c0be4f7574c52209f2c7d67df0f39c6d5f209bb0207d1e6409e7840fc21c16e6`.
The new parent's HISTORICAL record bears the current comparison source/attempt;
the original production source identity is preserved above and in the unchanged
historical output. The targets were never used to accumulate reference outcomes.

## Performance, resource compliance and cleanup

| Measurement | Observed | Approved maximum / interpretation |
|---|---:|---|
| Kernel duration | 181,029,963,800 ns = 181.0299638 s | Cooperative deadline 600,000 ms |
| Supervised elapsed | 181,099 ms = 181.099 s | Hard timeout 660,000 ms |
| Boards per kernel second | 9,458.677249 | 1,712,304 / 181.0299638 |
| Boards per supervised second | 9,455.071535 | 1,712,304 / 181.099 |
| Source-implied oracle_best calls | 3,424,608 | Two per board |
| Source-implied oracle_five calls | 71,916,768 | 21 subsets per seven-card evaluation |
| Peak child working set | 5,857,280 bytes = 5.5859375 MiB | 536,870,912 bytes |
| Maximum monitoring gap | 82 ms | 250 ms |
| Raw / retained child output | 1,643 / 1,643 bytes | 1,048,576 combined ceiling |
| Parent diagnostic reserve | 65,536 bytes | Preserved within combined ceiling |
| Outer output file | 3,173 bytes | No truncation |
| Child attempts / retries | 1 / 0 | One active calculation child |
| Child / Cargo exit | 0 / 0 | Supervisor outcome success |
| Reaped / final active Job members | true / 0 | No orphan calculation |
| Forced termination / trigger | false / empty | No memory/output/gap/deadline stop |
| Cancellation / termination acknowledgement | None / None | Neither was requested |

Kernel time begins after source/permit attestation and START, and includes
configuration checking, literal combos, legal deck/domain construction, board
unranking/validation, both independent evaluations, counters, control checkpoints,
sparse progress output and pre-publication control. Final result formatting and
writing follow its clock reading. This is not pure evaluator throughput.
Supervised time spans immediately before child spawn through observed child
exit, including child setup, calculation and ongoing capture. The clock freezes
before subsequent reader joins, explicit reaping and final Job cleanup; those
checks succeeded separately. Parent metadata/compilation preparation is outside
that clock. Outer libtest reports 181.27 s including parent overhead and cleanup.

The measured kernel is **20.89676523125 seconds (13.0496%) longer** than Task
5B2's illustrative 160.13319856875-second extrapolation. The sample was not a
runtime guarantee. This single observation cannot attribute the difference to
allocator behavior, sample composition, sequential unranking or system load;
those remain possible influences, not established causes. Memory/gap controls
are sampled stop triggers, not instantaneous physical caps.

The external wrapper cleared all execution-specific variables in `finally`
before the durable terminal record. Terminal scan found no active Cargo/rustc,
equity/reference supervised process. Supervisor evidence independently records
reaping and zero final Job membership. No tool disconnect or timeout occurred.

## Durable evidence lengths and SHA-256

Names without a full path are in **D**, defined above. The consumed marker is
in its parent store. Values were recalculated after the terminal ledger append.

| File | Bytes | SHA-256 |
|---|---:|---|
| `execution-ledger.jsonl` | 10,414 | `b1c528e504d5516a70bff6fc97c598b34913e6ee28c33377f7f9a45920055c49` |
| `permit.txt` | 218 | `2aa55766dfb08a7bcf8fb50104e094a16556676bf14d39a7cf4840cb0cc67668` |
| `supervisor-output.txt` | 3,173 | `389a33695bf27241e35ad3fa9086963a5924401fc095ff63916884b2ddd0a423` |
| `<source>-<attempt>.consumed` | 153 | `be4dd8b27f5d38a7fadf982781d890c72b830f2067563a405deeda35e51ea3f2` |

Total new external evidence: 13,958 bytes. Separate post-run analysis asserted
exact permit/marker bytes, complete decoded output, all progress/identity fields,
math/conversion, historical equality, limits, timings, one-use accounting,
cleanup and hashes: all passed. This analysis ran no poker calculation.
Production A1/A2/B1/C1 and B/256 calibration evidence (12 historical files) was
inventoried with byte lengths and hashes before/after: unchanged. Historical
reports and all source remain unchanged in Git.

## Ordinary regression verification

| Command | Result |
|---|---|
| `cargo test --locked` | PASS, exit 0: 174 passed, 15 ignored, 0 failed; doc tests 0 |
| `cargo fmt --all -- --check` | PASS, exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | PASS, exit 0 |
| `cargo check --all-targets --locked` | PASS, exit 0 |
| `git diff --check` | PASS, exit 0, checkout-local safe-directory handling |
| `git status --short` | PASS, exit 0; only this new untracked report |

Ordinary test log: `target/pe3-task5c2-ordinary-test.log` (ignored local evidence).
No ignored real calculation, smoke or calibration entry was selected. Ordinary
small fixtures/differentials and census remained enabled; no source, expectation
or safeguard was changed. No remote CI result is claimed.

## Independent post-execution review

Separate read-only reviewer: `/root/full_oracle_result_evidence_review`.
Assessment: **PASS - Critical=0, Important=0, Minor=1 resolved; no unresolved
findings**. The Minor correction clarified that supervised elapsed ends at
observed child exit, excluding later reader joins/explicit reaping/Job cleanup.
The reviewer verified the corrected wording against source.

They independently verified exact permit/marker bytes, all four external
lengths/hashes, executable and seven source hashes, three ordered ledger records,
one-use identity/accounting and the unchanged 12-file historical inventory.
They decoded the complete 1,643-byte child capture, checked READY/PID/nonce,
all 27 progress records, one complete child result, source/pair/attempt binding,
integer/rational/floating arithmetic, original B1 identity/count agreement,
reference independence/coverage, completion-before-comparison, timing scopes,
throughput/calibration delta, resource/exit/reaping/Job outcomes and terminal
cleanup records. The saved ordinary test log totals 174 passed, 15 ignored,
0 failed; other ordinary command exits are the executing agent's evidence.

The reviewer ran no tests/calculations and changed no files, permits, markers or
authorization. Historical preflight, invocation count, environment cleanup and
process scan are supported by durable records and reviewed guards, rather than
retrospective direct observation. This supports one authored independent complete
fixed-pair comparison, not external oracle certification, universal matchup
correctness or automatic final acceptance.

Final executing-agent checks also found zero PE3 variables and zero active
Cargo/rustc/equity/reference supervised processes, three reviewed code hashes
unchanged and exactly one full-store consumed marker.

## Git state and remaining final PE3 acceptance

HEAD remains `759cb6850b6fa20ac5fe195feca5b3236f7417f5`, branch
`feature/pe3-heads-up-equity`. No tracked file was changed and nothing is staged.
Git status contains exactly:

```text
?? docs/reviews/pe3-task5c2-full-oracle-result.md
```

Restricted global-ignore access warnings are nonfatal. No Git configuration,
resource limit, source or execution guard changed. No commit, push, merge or
deployment occurred.

The one-complete-fixed-pair comparison now has actual independent execution
evidence. Owner review and explicit final PE3 acceptance remain necessary.
The final acceptance review must consolidate the plan's repeat/swap/golden,
range blocking/normalization, numerical and resource evidence and identify any
remaining gaps; this task neither waives those requirements nor authorizes new
runs to close them. No PE4, CFR or PokerCoachApp work starts automatically.
