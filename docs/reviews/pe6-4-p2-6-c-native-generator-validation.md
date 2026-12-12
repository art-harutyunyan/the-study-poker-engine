# PE6.4-P2.6-C — bounded native generator calibration

Date: 2026-12-12. Status: one calibration completed and independently reviewed;
final owner acceptance remains separate.

## Authorization and execution ledger

The owner's current P2.6-C request accepts PE-AUD-04 and closes scoped AUD-05,
accepts P2.6-B/R1 within synthetic scope, and authorizes this one native calibration.
Baseline: `eccbf6f931c90ae0e01aa11f383034c9c660ce4a`, branch
`feature/pe6-independent-verification`; initial working tree clean, index empty.
Retrieved CI #92 / run48901925782: both existing jobs succeeded, including
mathematical regressions, formatting, Clippy and all-target compilation. The
ordinary baseline is330/0/6 in each retrieved job log (27 result blocks each).
CI tested merge checkout `e35147c0a329b7ce0fb8dc34bdcefe5fb94a77de`, combining
head `eccbf6f931c90ae0e01aa11f383034c9c660ce4a` with main/base
`9396f6c24b6d585e67ab9621df281e592a85d0a5`. It is baseline evidence, not CI for
these uncommitted artifacts. No new ordinary suite ran.

Concrete plan: Calibration kind2, complete47008-row sealed inventory, exactly the
six B2 tuples in the current owner request, sorted by resolved inventory ordinal.
Initial/max workers2/2; attempts6; board reservations10273824; task deadline115s;
start wall840s; scoped data64MiB; requested stacks4MiB; root disk16MiB;
extensions disabled; retries empty; authority session1, zero predecessor.
Fresh root: `docs/reviews/artifacts/pe6-4-p2-6-c/calibration` under this checkout.
No previously generated outcomes will be inputs to generation.

Plan-authoring allowance: one catalog plus SourceInventory preparation,120s,
1624350 visits/4512768 transformations maximum, zero ranking. Native prepare and
start each have their existing initialization pass with the same work maxima;
total ceilings4873050 visits/13538304 transformations. Prepare is separately timed.
One release build, actual plan inspection, native prepare, zero-admission status,
one start and read-only reconciliation are the intended sequence. Any genuine
failure stops execution without retry/recover/resume/assemble or cap changes.

Ruling: the private versioned codecs are used verbatim in an isolated author
translation unit generated from reviewed `src/generation/mod.rs`, with only its
two child-module paths redirected to the unchanged originals and an appended
author/readback entry point. This retains the actual codecs without widening
production visibility or duplicating canonicalization. The helper is not the
genuine execution binary and its entry point cannot dispatch genuine work.
Its actual source and provenance are retained with the calibration artifacts.

Before execution, the retained B2 exact table was read and all six owner-provided
W/L/T expectations matched. Adopted evaluator revision:
`1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3`; Git comparison confirms no subsequent
changes to `equity.rs`, `evaluator.rs` or `evaluator/direct_seven.rs`.
Generator claim will use the current reviewed checkpoint; evaluator claim uses
that accepted adoption revision. Concrete binary/plan/authority identities and
resolved ordinals will be recorded before start.

## Frozen pre-execution checkpoint

Release compilation passed with existing Rust1.100.1/MSVC. The helper's initial
compile could not resolve dependency search paths: this Cargo build uses
`target/release/build/*/out`, not the assumed `deps` directory. Supplying actual
artifact directories from retained Cargo JSON fixed the helper compile; zero
structural/genuine work ran on that failed compile. No environment change.

One author pass succeeded:260841400ns internally,1624350 visits and4512768
transforms, zero evaluator calls; complete47008 mappings. Scope resolves to
`[0,1,2,37,469,539]` (S1,S5,S4,S3,S6,S2); every orientation Preserved.
Required data18411904 bytes, below67108864 reserved.

- Plan identity: `47cc4e5589860459f05e1f46702446c32c57a53ad177944a1f29fcb7da3442a8`.
- Inventory identity: `aa59db84f285d9dfac8444e0a034a4b3dcc70a97bb4f730a3fa829c6d6737ce6`.
- Authority identity: `b6641d0ac12e286b29f40704be139fd1dd9a7f3c3b567bb72483200861fe2edd`.
- Release SHA256: `65154c11734c3ca0ecff2235bcf9346fe92cb0fb0569db408f5a15a8bc8828b3`.
- Helper-source SHA256: `aa644d178d5be8f45f1753b9dbad5744bdc3609a92cdc4ca7a6436e1f8fc26ef`.

Native plan inspection and the sole prepare succeeded. Retained native status
reports zero admissions/starts/reservations/evaluated boards/commits, no
failure/cancellation/unknown/outstanding work, session0 not_opened, tail0.
A preparation-only assertion initially expected `tail_bytes` immediately after
`session_state`; native status includes an explanatory clause between them.
Corrected independent field checks passed against the same retained output;
prepare/status were not repeated. This was an evidence-check error, not a native
failure. `pre-start-bindings.json` retains file hashes including the pristine
512-byte initial journal. Production source diff against HEAD remains empty and
release digest was rechecked before execution.

## Actual execution and exact comparison

All commands used the existing environment. Native command sequence, with
`E=docs/reviews/artifacts/pe6-4-p2-6-c` and absolute root `E/calibration`:

```text
cargo build --release --locked --bin payoff-generator --message-format=json
rustc <retained author-build-args.json>          # compile only, corrected paths
target/p26c-plan-author.exe author <absolute E> # structural pass1 only
target/release/payoff-generator.exe plan --input <E/proposal.bin>
target/release/payoff-generator.exe prepare --proposal <E/proposal.bin> --root <root> --authority <E/authority.bin>
target/release/payoff-generator.exe status --root <root>
target/release/payoff-generator.exe start --root <root> --authority <E/authority.bin>
target/release/payoff-generator.exe status --root <root>
target/p26c-plan-author.exe readback <absolute E> # read-only, no catalog/ranking
```

All final operations above exited0. Exactly one start; its permission is consumed.
The retained `start-intent.json` preceded start. No warmup, reference calculation,
retry, continuation, recover, resume, assemble, scaling or solver experiment ran.
Source SHA256 inventory and release binary matched before/after; HEAD unchanged.

All rows have N=1712304 and denominator2N=3424608. Results below are **actual
journal completions**, exactly equal to the separately retained B2 expectations.
Ordinal/tuple/key/orbit association agrees with the sealed inventory; all mappings
are Preserved orientation, session1. Admission order is sorted ordinal order.

| Case | Ordinal | Tuple | Key / orbit / self-reversing | W | L | T | Hero2 | Villain2 | Match |
| --- | ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| S1 |0 |[0,1,2,3] |101 /6 /true |35668 |35668 |1640968 |1712304 |1712304 |Exact |
| S5 |1 |[0,1,2,4] |102 /48 /false |1086446 |520917 |104941 |2277833 |1146775 |Exact |
| S4 |2 |[0,1,2,6] |104 /24 /false |1025545 |587497 |99262 |2150352 |1274256 |Exact |
| S3 |37 |[0,1,4,5] |198 /12 /false |280610 |1345882 |85812 |647032 |2777576 |Exact |
| S6 |469 |[0,4,1,5] |4032 /12 /true |122148 |122148 |1468008 |1712304 |1712304 |Exact |
| S2 |539 |[0,4,8,12] |4361 /8 /false |480669 |899174 |332461 |1293799 |2130809 |Exact |

Integer readback verified W+L+T=N, Hero2=2W+T, Villain2=2L+T,
Hero2+Villain2=2N and W=L for both self-reversing rows. Each completion matches
its original admission/attempt/session/worker; six distinct ordinals, no duplicate.
Existing native replay validated the actual codecs, event checksums, chain and
projection. Separate bounded frame extraction also checked every frame checksum,
predecessor, sequence and plan/session binding. An initial extraction cast the
non-task ordinal sentinel `u32::MAX` to signed32 and emitted four conversion
errors; task rows were valid, but that event index was not accepted. Corrected
signed64 extraction with terminating errors independently validated all16 frames
and non-task sentinels. No engine/structural work was repeated for this correction.

## Timing and resource observations

Task clocks below are nanoseconds from the **native start invocation origin**;
duration is worker end minus start, not an external per-process clock.

| Case / attempt | Worker | Admission ns | Start ns | End ns | Calculation ns |
| --- | ---: | ---: | ---: | ---: | ---: |
| S1 /1 |0 |364956300 |367488000 |757503800 |390015800 |
| S5 /2 |1 |367473800 |370226500 |750890700 |380664200 |
| S4 /3 |1 |754945400 |757387300 |1119150000 |361762700 |
| S3 /4 |0 |760101400 |762905800 |1130985000 |368079200 |
| S6 /5 |1 |1123889200 |1126757900 |1558932400 |432174500 |
| S2 /6 |0 |1133524300 |1136052100 |1567832400 |431780300 |

| Observation | Actual / scope |
| --- | --- |
| Author internal / external wall |0.2608414s /0.2888114s |
| Native prepare external wall |0.4431367s, separately charged; no genuine calls |
| Native start external wall |1.6070258s, exit0 |
| Start internal final observation |1.5785799s; final fence completed; no observed overrun |
| Start initialization |Exact component interval unavailable; first admission at0.3649563s bounds all pre-admission work, including read/replay, inventory and session-open fence |
| Author+prepare+start external wall |2.3389739s, excludes compilation and later readback/documentation |
| Calculation sum / batch makespan |2.3644767s /1.2003444s (first worker start through last worker end) |
| Two-worker interval overlap |1.1641323s; positive overlap verifies concurrency |
| Worker0 /worker1 busy time |1.1898753s /1.1746014s;99.13% /97.86% of batch makespan |
| Mean occupied workers |1.969831908 within that batch interval; not CPU utilization |
| Batch / whole start throughput |8559063.55 /6393067.24 boards/s, distinct clocks |
| Logical calibration-root disk |485679 bytes in5 files, below16777216 |
| Scoped data / requested stacks |67108864 /4194304 bytes reserved; required-data calculation18411904; not RSS measurements |
| Author structural usage |1624350 visits /4512768 transforms; source allocation1128192 bytes; structural/source peaks1976276 /2448512 bytes, separate scopes |
| Three initialization passes |One author, one prepare, one start; at most4873050 visits /13538304 transforms, zero rankings during initialization |

Author work counters are directly reported. Native prepare/start do not expose
their structural usage counters; successful sealed initialization and unchanged
finite budgets establish the per-pass ceiling, not newly measured counter output.
Release compilation reported14.59s; corrected helper compile tool wall4.91s.
Those compile observations are not calculation time. CPU metadata is retained in
`build-identity.json`: Intel64 Family6 Model140 Stepping1,8 logical processors;
Rust1.100.1, edition2024, x86_64-pc-windows-msvc, optimized release, pinned lockfile.
No CPU/RSS sampling or system/environment investigation was performed.

Journal timing, ordered **write /flush /sync /readback**, from native stdout:

- Summary snapshot: `[771900,900,34878700,351700]` ns over14 calls per stage.
- Final stdout observation: `[792000,900,36938000,359600]` ns, includes terminal
  frame; source establishes15 fences in this start invocation. The prepare's
  initial frame is the16th overall frame and is outside those start counters.
- Durable summary snapshot1.5732910s; pre-terminal observation1.5763943s;
  final post-fence observation1.5785799s. The final stdout observation is retained
  separately and cannot be part of the preceding self-timing durable fence.
- Prepared journal was512 bytes; final journal8192 bytes,16 complete frames:
  initialize, session-open,6 admissions,6 completions, session-completed, terminal.
  Completion order2,1,3,4,5,6 differs from admission order and preserves association.

## Operational disposition and consumption

The native start returned exit0 and **disposition3**, the intended closed
calibration/no-complete-source disposition (not complete-source publication).
Mathematical scope complete=true; operational wall overrun=false, including final
observation. Replay/status agree: admitted6, started6, observed_complete6,
observed_validated6, canonical_count6; reserved/known-evaluated10273824 boards;
failed0, cancelled0, unknown0, outstanding0, remaining0, tail0. Session1 is closed.
The remaining counter refers to the six-row execution scope, not all47008 rows.
Exactly20547648 seven-card evaluator entries are source-derived from complete
board counts and two rankings per board, not hot-loop instrumentation.
No source published; no assembly/publication event. Calibration records are not
reusable generation credits for any future GenuineComplete run.

All six task durations are below115s and their recorded effective deadlines;
the invocation is below840s. Worker credits never exceed two, authoritative
admissions remain six, stack/data/disk reservations stay in scope. Initialization
and genuine allowances are consumed; none may be retried under this request.
Native controls remain cooperative; hard wall/memory/output enforcement, blocked
I/O preemption, parent-death cleanup and whole-process RSS are not established.

### Historical R2 obligations: prospective assessment only

| Historical obligation | This new contract/evidence | Remaining boundary |
| --- | --- | --- |
| Important1:18s processing gate failed | Owner prospectively approved native840s wall and finite task/work limits; this calibration meets those limits | Old R2 remains failed; no revised historical threshold or retroactive pass |
| Important2:live counters/trigger sample missing | Native durable admissions/reservations/completions, typed failure schema and I/O timing replace the old caller's operational model; success accounting reconciles | No new genuine failure/trigger/interruption observed; old hash/scalar/poll/write counters remain unavailable, not passed |
| Minor:zero canonical summary | Native summary/replay retains actual canonical_count6 | No rewrite of old failed summary |
| Long-run interruption/resumption | Existing synthetic R1 evidence retained; genuine successful session now observed | No genuine interrupted recovery, crash/power-loss durability or long-run proof |
| Complete provenance/coverage | Six fresh native results, exact sealed associations and retained chain | No complete47008-result source, independent complete verification or consumer binding |

## Complete-generation feasibility — PROPOSED planning only

Future complete generation needs **47008 fresh representatives /80491986432
boards**; these calibration results grant no reusable credit. At this selected
six-case batch rate, simple linear extrapolation is9404.30s, **2.61 hours** of
batch makespan. Scaling the entire1.6070258s six-case start as repeated blocks
instead gives12590.51s,3.50 hours; that charges structural startup per block and
is not the architecture of one full session. Neither is a sustained estimate,
deadline, confidence interval or approved complete-generation budget.

Historical B2 candidate sum2.4838778s versus current concurrent worker sum
2.3644767s is context only: different build/session/clocks. The observed overlap
does not establish controlled two-worker speedup or scaling efficiency.
Selected minimum representatives span orbit sizes, not the full rank/suit workload
distribution, thermal behavior, journal growth, storage latency or long-run failure
rates. Whole-session overhead, approximately94k task frames for a future full
inventory, recovery and complete-source assembly need separate resource planning;
the calibration16MiB/6-attempt authority cannot authorize that work.

Recommend retaining **two workers** for the next planning baseline; no evidence
justifies more. Before approving complete generation, obtain one separately
scoped, bounded, rank/suit-stratified sustained native calibration at two workers,
with enough journal growth to observe throughput/latency distribution and derive
a conservative wall/disk budget. Its exact sample, caps, identities, stopping
criteria and approval must be fixed before execution. No automatic scaling run.
Host-crash/power-loss durability, interrupted genuine recovery, full generation,
complete source acceptance, P2.7 consumer work and genuine solver quality remain
unverified and separately gated. Mathematical validity, throughput feasibility,
operational closure and final owner acceptance remain distinct.

## Evidence retention, review and final scope

All raw calibration evidence is retained under
[`artifacts/pe6-4-p2-6-c`](artifacts/pe6-4-p2-6-c): actual proposal/authority,
native root plan/authority/journal/summary, pre-start bindings, build/source
identities, actual helper source/entry/build arguments, stdout/stderr, external
timings, native replay, event index, exact case extraction and metrics. The artifact
manifest records relative paths, lengths and SHA256; it excludes itself and this
report to avoid self-reference. Binaries remain disposable in ignored target;
their identities are retained. Repository copies are currently untracked pending
owner Git authorization; no committed retention or independent backup is claimed.

Manifest:41 payload files /1125983 bytes, plus the manifest itself. SHA256
`f3a3fe74f458ae539c96630468d11a2352a18bcbdca8d49b6798a62eb512867a`.
Final journal SHA256 `53161ec54b78a39a66c8be7b12e2c08df8440cc48844ac0314839a9c2b024b09`;
summary SHA256 `950fc714bc0606162ff495851ae07a74281193446b05a201885616b5acefb327`.
Proposal SHA256 `bd7b13713163891dd24d59038b6525588bb7e4391b1e57d105d7f31ec81e2f63`;
authority SHA256 `191b7e5db63629b2d753d046f77448fbd873aa9b3c6d2a76ebe16a614e1eb57d`.
Domain-separated plan/authority identities above are distinct from raw-file hashes.

One fresh focused independent read-only reviewer verified all41 manifest payloads,
source/helper/binary identity, actual complete inventory/plan/authority encodings,
the pristine frame, all16 checksummed/chained journal frames, every admission and
completion, exact B2 counts, deadlines, timings/overlap and operational projection.
Initial findings: **0 Critical /0 Important /1 Minor**. The minor identified a
stale remediation sentence saying generator acceptance was pending despite explicit
P2.6-B/R1 synthetic-scope acceptance. Correcting that acceptance disposition is part
of the owner's required remediation update, so it was corrected and read back;
P2.6-C owner acceptance remains pending. CI head/base/merge wording was also
clarified without changing evidence. No source fix, second review or extra workload.
No unresolved or deferred finding remains. Reviewer independently parsed/hashed
files and did scalar reconciliation; no builds/tests/native/helper/engine work or
edits/delegation. Remote CI was reviewed from the parent's retrieved observations.

Reviewer boundaries are retained: no judgment/acceptance of complete generation,
sustained throughput or controlled speedup, genuine interrupted recovery,
crash/power-loss durability, whole-process RSS/hard enforcement, complete-source
provenance, consumer integration, solver quality or production promotion. These
are separately scoped future gates; not silently waived. The helper-codec ruling
above is bounded by exact provenance readback and native sealed initialization;
incorrect helper binding would invalidate the plan/evidence, not justify a retry.

No production source, public API,
dependency, toolchain, CI, security/environment configuration or PokerCoachApp
change. No new ordinary suite, ignored test or benchmark ran. Existing CI #92
remains the accepted330/0/6 baseline. Final source/binary identity readback passed.

Final documentation verification: strict UTF-8, local links, whitespace, artifact
readback and protected-file diff checks pass. Final Git status: two modified
tracked files (`PROJECT_STATUS.md`, `docs/plans/audit-remediation.md`), new report
and42 retained artifact files, all unstaged; index empty. HEAD/branch unchanged.
Existing external user-ignore permission and LF/CRLF notices required no changes.
No staging, commit, push, merge, deployment or additional execution authorization.

**PE6.4-P2.6-C — READY FOR INDEPENDENT REVIEW**
