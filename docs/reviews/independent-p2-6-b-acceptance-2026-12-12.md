# The Study Poker Engine — Independent P2.6-B Acceptance Review

Date: 12 December 2026 (Asia/Yerevan)  
Review type: read-only source and evidence assessment  
Repository: [art-harutyunyan/the-study-poker-engine](https://github.com/art-harutyunyan/the-study-poker-engine)  
Branch: feature/pe6-independent-verification · [PR #9][PR]  
Reviewed revision: a551e09cbec98c81d5832a379d3597821936a598

**Final verdict: 3. CORRECTIONS REQUIRED — Resolve identified material findings before genuine validation.**

**Findings:** 0 Critical; 1 Important; 3 Minor; 1 Informational. The Important finding is the acceptance blocker. The Minor findings should remain visible but do not each justify a separate approval gate.

## A. Executive summary

P2.6-B is close to being ready for its first separately authorized bounded genuine experiment. Its central architecture is appropriate: a private offline binary, one coordinator and journal writer, one outstanding credit per worker, bounded channels, conservative admission accounting, immutable continuation authorities, and complete-only source publication. I found no reason to replace that architecture.

One material defect remains in a secondary report-receive path. When a timed receive notices a finished worker and then retrieves a concurrently arriving report, it handles that report differently from the main receive path. A coordinator validation failure can be recorded without setting cancellation; a persistence failure can lose the consumed report from bounded live diagnostics. Under the exceptional failure interleaving described in P26-01, further work can be admitted after the coordinator has already observed a validation failure. This contradicts the accepted stop-on-failure contract. [Fallback handler][M-fallback] · [Main handler][M-main] · [Accepted contract][D-workers]

This is a source-confirmed fault-handling defect, not a demonstrated normal-run equity error. The genuine executor itself validates complete outcomes, and ordinary executor failures and caught panics already signal cancellation. The finding concerns the additional worker-disconnection and invalid-report conditions the coordinator explicitly undertakes to handle.

The mathematical integration is sound by inspection. Production exact_equity selects the accepted direct seven-card evaluator; protected evaluator, equity, canonical mapping, outcome and utility files are unchanged from P2.5-C. Canonical outcomes are evaluated and stored in canonical orientation. The SourceIdentity addition delegates to the existing P2.3 implementation rather than creating another identity algorithm. [Production selection][EQ] · [Canonical worker][M-genuine] · [Identity adapter][S-identity]

The reported test result is real: all four retrieved job logs from CI #87 and #88 contain 27 result blocks totaling 309 passed, 0 failed and 6 ignored per job. That establishes successful execution of the selected fixtures. It does not establish that each of the 64 named scenarios discriminates its claimed failure mode. Several use identical all-tie outcomes or directly test existing APIs while bypassing the new handoff. [CI #87][CI87] · [CI #88][CI88] · [Synthetic suite][T-suite]

**Recommended next action:** one focused correction to unify report handling, with deterministic synthetic coverage of the fallback interleaving. Address the small reporting/test improvements in the same task where practical. Then perform a narrow review of the correction and separately authorize the concrete bounded genuine experiment. No rewrite, new attestation framework, exhaustive verification campaign, or per-command approval process is warranted.

## B. Verified review scope

### Revision and changes

| Checkpoint | Verified SHA | Role |
| --- | --- | --- |
| Accepted P2.5-C | 1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3 | Mathematical and evaluator-adoption baseline |
| P2.6-B | e2db6225577f35a72116f3ba79e4958d1d40f287 | Generator implementation |
| PR head / reviewed snapshot | a551e09cbec98c81d5832a379d3597821936a598 | Documentation alignment; generator code unchanged |

Live PR metadata identifies the reviewed SHA as the open, unmerged PR head. Git comparison confirms that e2db6225 to a551e09c changes documentation only. The implementation comparison against P2.5-C contains the five new generator Rust files, the additive source helper, the existing source-test extension, the binary-selection additions, and the design/evidence document. [PR][PR] · [Implementation comparison][DIFF-B] · [Alignment comparison][DIFF-D]

I inspected all five generator files, src/matchup_source.rs, tests/matchup_source.rs, relevant equity/canonical/outcome APIs, and the CI selection. I compared the protected mathematical files against the accepted baseline. I reviewed PROJECT_STATUS.md, AGENTS.md, the accepted P2.6 design and implementation ledger, the P2.5-C adoption record, R3 operational assessment, original independent audit, and remediation register. The original audit in the repository is byte-for-byte equal to the previously delivered audit.

### CI evidence retrieved

| Run | Job | Job ID | Verified result |
| --- | --- | ---: | --- |
| #87 / 48863390725 | Verify (ubuntu-latest) | 150260085297 | 309 / 0 / 6 |
| #87 / 48863390725 | Verify (windows-latest) | 150260085978 | 309 / 0 / 6 |
| #88 / 48870925860 | Verify (windows-latest) | 150286873703 | 309 / 0 / 6 |
| #88 / 48870925860 | Verify (ubuntu-latest) | 150286874233 | 309 / 0 / 6 |

Each log includes the passing generator synthetic suite and mandatory five-card census. Job metadata records successful formatting, Clippy and all-target compilation. CI #87 checked PR merge 74c899b82032f385f6b7d132dd2157863bbfd8fe; CI #88 checked a8ccd57069da5d0402a2670c146c4bc4592cdfe8. The logs identify these as merges of the corresponding implementation/documentation heads into main at 9396f6c24b6d585e67ab9621df281e592a85d0a5. These are PR merge tests, not direct execution of an unmerged head. [CI #87][CI87] · [CI #88][CI88]

The CI change adds only --bin payoff-generator to the existing ordinary test command. It does not enable ignored experiments or change the platform matrix, shell or toolchain. [CI selection][CI-source]

### Verification limitations

No repository source was modified. No local Rust compilation, tests, genuine equity calculations, benchmarks, scaling experiments, dataset generation or solver trajectories were executed. No stage, commit, push or merge occurred. Verification comprised source inspection, Git comparisons, existing CI retrieval, failure-interleaving reasoning, and scalar arithmetic.

All required source files were accessible. The implementation team's ignored local target transcripts were not independently retrieved; their committed summaries were read, and the independent current runtime evidence came from CI logs. No actual generator throughput, host power-loss behavior, whole-process memory peak or genuine source provenance is certified by this review.

The chronological P2.6 ledger still describes its pre-publication state, while PROJECT_STATUS describes e2db6225/CI #87. Those are understandable historical checkpoints, but the actual inspected PR head is a551e09c and CI #88 is available. I did not use the earlier zero-finding conclusion as proof of correctness. [Status][STATUS] · [Implementation ledger][D-ledger]

## C. Findings register

### P26-01 — Secondary report-receive path omits required cancellation and failure evidence

**Severity:** Important  
**Type:** Confirmed implementation defect under the supported exceptional-failure model  
**Confidence:** High from source; not reproduced through execution  
**Acceptance effect:** Resolve before bounded genuine validation.

**Exact locations:** src/generation/mod.rs:1481–1496; compare 1458–1479. Supporting behavior is in 1184–1211 and 1330–1447. [Fallback][M-fallback] · [Main handling][M-main] · [Report acceptance][M-accept] · [Admission loop][M-admit]

The main receive branch distinguishes successful commitment, a durably recorded task/validation failure, and a persistence error. It sets the shared stop flag on the latter two and retains a report when its terminal event cannot be committed.

The timeout fallback calls accept_report only through an if-let-Err expression. It therefore ignores Ok(true), even though that means a failure was recorded. On Err it saves an error string but neither signals cancellation nor retains that consumed report in the bounded live-report collection. It also bypasses the main branch's expected-worker check.

**Concrete interleaving:**

1. P=2; one worker terminates without reporting its outstanding task.
2. The timed receive returns Timeout and observes that worker as finished.
3. The other worker's report arrives before the following try_recv.
4. The fallback consumes it.
5. Coordinator validation rejects the result; accept_report records a replacement failure and returns Ok(true).
6. The fallback discards that outcome and frees the local worker slot.
7. The next loop can admit another task before the missing worker is classified, despite the already observed validation failure.

A related terminal-write/sync/readback failure freezes the writer but leaves this consumed report out of the bounded live-report collection and does not immediately cancel other active computation. The error text can still contain the uncommitted event payload; this is not a claim that every observation is necessarily lost.

**Impact:** violation of the accepted stop-on-first-observed-failure boundary and inconsistent preservation of failed-session observations. Durable reservations still constrain work; this is not evidence of unlimited execution, silent refund, or acceptance of invalid exact counts.

**Reachability qualification:** normal genuine results are validated before success is returned, and normal executor errors/caught panics set the stop flag. The invalid-success example requires the exceptional disconnection/invalid-result conditions expressly covered by the design. Existing synthetic injection already provides the building blocks to exercise them.

**Correction:** make both receive paths invoke one shared report-handling operation, including identity/credit checks, the complete accept_report result match, cancellation, bounded live evidence and local-credit disposition.

**Suggested verification:** deterministically force the timeout/finished-worker/report-arrival interleaving with an authorized synthetic scope larger than P. Exercise an invalid successful report and a terminal persistence failure. Assert that no subsequent admission occurs after the observed failure, cancellation reaches other active work, the uncommitted report is retained, and already valid durable completions remain counted. Existing separate disconnect and invalid-plus-valid tests do not cover this combined path. [Disconnect fixture][T-disconnect] · [Concurrent invalid/valid fixture][T-invalid]

### P26-02 — Finalization can observe a wall overrun without explicitly classifying it

**Severity:** Minor  
**Type:** Confirmed operational-reporting limitation; no additional work admission demonstrated  
**Confidence:** High  
**Acceptance effect:** Clarify or correct within the next bounded experiment's timing semantics.

**Exact locations:** src/generation/mod.rs:1547–1582, 886–925 and 1866–1867. [Coordinator closure][M-close] · [Final summary][M-finish] · [Calibration return][M-publish]

After the final loop deadline check, worker joining can cross the wall limit. The code then measures elapsed time, but the failed decision considers only the prior failure flag and whether the complete scope was admitted. Likewise, finish preserves its supplied disposition even when its newly observed invocation time exceeds the wall allowance.

For example, the final valid result is committed before the deadline, the loop exits with no outstanding tasks, and shutdown scheduling passes the deadline before line 1557. That line observes the overrun, but the session can still close without an explicit deadline-failure classification. A slow final persistence fence presents a similar reporting boundary.

**Impact:** a consumer of the operational disposition or exit status must independently compare timing values to the allowance. Completed mathematical work remains valid, and no further calculation is admitted in this finalization interval.

This is distinct from promising hard termination: the accepted design correctly disclaims preemption of blocked I/O and acknowledges that a durable snapshot cannot time its own final persistence. SessionCompleted also means that the authorized task scope completed. Preserve those distinctions. [Timing limitations][D-timing] · [Session completion semantics][D-events]

**Correction:** explicitly classify overruns that have already been observed before closing/terminal records, while allowing cleanup and preserving completed results. Define the final stdout/exit outcome for an overrun detected after the final fence. Do not erase valid task completions or claim a self-timing durable last write.

**Suggested verification:** a focused injected clock/store case crossing the wall limit during shutdown or closure, asserting unchanged committed counts plus an explicit operational overrun. No real sleep, genuine calculation or benchmark is necessary.

### P26-03 — Several synthetic scenarios do not discriminate their claimed properties

**Severity:** Minor  
**Type:** Confirmed evidence gap; not proof of an incorrect mathematical implementation  
**Confidence:** High  
**Acceptance effect:** Required focused coverage for P26-01; additional assertions are advisable before broader generation claims.

**Exact locations:** src/generation/tests.rs:213–218, 448–545, 602–632, 653–658, 757–784 and 985–1052; tests/matchup_source.rs:395–464. [Synthetic results][T-fake] · [Worker assertions][T-workers] · [Timing assertions][T-time] · [Persistence assertions][T-persist] · [Assembly assertions][T-assembly] · [Complete-source extension][TS-extension]

The suite is useful, but 63 loop entries plus one fixture extension are not 64 independent proofs:

| Claimed property | What the current assertion establishes | Remaining gap |
| --- | --- | --- |
| Out-of-order outcome handoff | Different completion order with every result equal to [0,0,N] | Cannot detect swapping W/L or exchanging identical outcome payloads between rows |
| No double reversal | Existing CanonicalOutcomeRecord requested-orientation behavior | Bypasses the new worker/report/journal handoff |
| Sorted assembly | Unsorted plan rejection | Does not compare serialization after distinct completion orders |
| Synthetic rejected as genuine | Relabeling a six-row fixture fails GenuineComplete validation | Missing full-inventory cardinality alone explains rejection |
| Actual timing / violated limit | Manually constructed observations and annotation arithmetic round-trip | Does not exercise coordinator deadline selection or finalization overrun |
| Sync/readback failure | The named persistence case injects stage 3, sync | No stage-4 readback failure is selected in these cases |

The computed/uncommitted cases construct an unused completion event and check that committed count remains zero. They do not themselves replay a completion written fully but not acknowledged, or an interrupted task through the public recovery flow. Other tests provide partial supporting coverage, so these names should not be read as complete integration verification.

The complete-source extension is stronger evidence for its actual scope: it uses the real encoder and validator, independent P2.3 identity composition, real create-new retention, readback equality, and failure on a missing parent or existing destination. It remains an unpublished synthetic fixture and does not test genuine execution provenance or the full coordinator-to-SourcePublished lifecycle.

**Correction:** align names with assertions and add a few discriminating cases using the existing small mappings and fault seams. For two non-self-reversing rows, use distinct conserved triples such as [100,N−120,20] and [200,N−230,30]; force reverse completion order; assert exact row-specific values in events and replay. Submit [1,N−1,0] for a self-reversing row so conservation passes and only the self-reversal guard rejects it. Inject readback failure after a full terminal frame, then check conservative reconstruction without redispatch.

**Suggested verification:** those bounded synthetic assertions, plus the P26-01 interleaving regression. Reuse the existing full fixture only where a serialization assertion needs it. No additional full catalog, exhaustive fault sweep or genuine calculation is required.

### P26-04 — Read-only status leaves interrupted outstanding work implicit

**Severity:** Minor  
**Type:** Confirmed reporting ambiguity; reservation accounting remains conservative  
**Confidence:** High  
**Acceptance effect:** Nonblocking reporting improvement.

**Exact locations:** src/generation/mod.rs:1639–1657 and 1733–1739; src/generation/journal.rs:616–619 and 738–748. [Status formatting][M-status] · [Status command][M-status-run] · [Admission accounting][J-admission] · [Recovery accounting][J-recovery]

After a durable admission with no terminal record, replay preserves admitted=1 and reserved_boards=N. However, status prints unknown=0, start_unavailable=0 and observation_unavailable=false until a recovery/failure event changes those durable counters. It prints no pending-attempt count or open-session qualifier.

**Counterexample:** the process ends after admission, perhaps after performing some work but before a terminal fence. A subsequent shared-lock status call shows the reserved work, but the zero unknown counters can be misread as evidence that no execution uncertainty exists.

**Impact:** ambiguity for the operator, not a silent refund. Full N and reserved session time remain charged, and later execution still requires compatible explicit continuation/retry authority.

**Correction:** preserve durable counters but add a read-only derived field for unclosed attempts and a clear execution-progress-unavailable qualifier. Distinguish “no recorded unknown classification yet” from “known zero unknown work.”

**Suggested verification:** replay a small admitted/nonterminal fixture, query its status projection, and assert full reservations plus the explicit pending/unknown-progress qualifier. Status must remain nonmutating and must not dispatch work.

### P26-05 — Complexity is defensible, but duplicated handling and numeric state fields increase maintenance risk

**Severity:** Informational  
**Type:** Maintainability assessment and future improvement  
**Confidence:** High  
**Acceptance effect:** No rewrite or separate acceptance gate recommended.

**Exact locations:** src/generation/mod.rs:1458–1544; src/generation/journal.rs:388–417 and 509–789; src/generation/tests.rs:303–369 and 372–1069. [Report branches][M-main] · [Projection][J-projection] · [Test matrix][T-suite]

The five generator Rust files total 3,957 physical lines, including comments/blanks: 2,874 in runtime/helper/binary files and 1,083 in the synthetic suite. The separate source fixture adds 72 lines and the source helper adds 13. The roughly 3,900-line estimate is accurate.

A durable resumable generator needs more than a thread pool: admission ordering, unknown work, torn tails, continuation identity, serialization and publication are real requirements. Most of the implementation serves these requirements. The private binary, standard scoped threads, bounded channels and absence of a new runtime/database/dependency are proportionate.

The clearest avoidable complexity is duplicated report handling, which already caused P26-01. Other pressure points are twelve counters accessed by numeric index, raw event/category/limit codes throughout the state machine, and test names maintained separately from a large numeric match.

**Targeted improvements:** unify report handling as part of P26-01; introduce named counter fields/accessors and named event/limit conversions when touching those areas; keep explicit wire values unchanged; separate test helpers by behavior so names and assertions remain connected. Preserve the single logical writer and shared live/replay transition rules. Do not add a generic orchestration framework merely to reduce line count.

**Suggested verification:** existing format/identity fixtures must remain byte-identical, and focused state-transition regressions must continue to cover the changed paths. A module split alone does not justify extra computational experiments.

## D. Positive findings and detailed acceptance reasoning

### Worker coordination

The normal path correctly implements one credit per worker from durable admission through terminal handling. Each task channel has capacity one; the shared result channel has capacity P. The projection checks ordinal ordering, active-worker capacity, outstanding representative identity and existing commitments. A second task for a worker cannot be admitted while its prior durable credit remains active. [Coordinator][M-coordinator] · [Admission projection][J-admission]

Out-of-order completion is associated with the original admitted attempt/key/ordinal/session. The normal receive path drains healthy results after another failure, and StopGuard cancels and drops task senders and the result receiver before scoped joining. With at most one result per credit, the bounded channel arrangement does not require a worker's second send while the coordinator is persisting its first result. I found no demonstrated channel deadlock in that design. Joining and filesystem I/O remain cooperative rather than hard termination guarantees. [Shutdown guard][M-guard] · [Terminal association][J-terminal]

The genuine kernel checks controls before enumeration, for every board and again before complete publication. Task deadlines include admission persistence and are capped by the session deadline. Caught execution panics and typed executor failures set shared cancellation before sending their report. [Equity controls][EQ-control] · [Worker body][M-coordinator]

### Journal and recovery

Journal frames have fixed size, explicit version/length/kind, sequence, session/attempt/task identity, plan identity, predecessor digest, bounded payload, zero padding and checksum. Parsing rejects malformed full frames rather than skipping them. The single writer validates transitions and acknowledges only after write, flush, sync and exact readback; failed persistence freezes the segment. Admission dispatch and committed counts follow that acknowledgment. [Frame codec][J-codec] · [Commit fence][J-fence] · [Transactional projection][M-record]

The retained lock handle uses exclusive locking for mutation and shared locking for status. Its semantics are correctly limited to cooperating processes; it is not a defense against arbitrary external modification. [Lock][J-lock]

Recovery distinguishes an incomplete final frame from a corrupt complete frame. It preserves torn bytes, links their exact prefix/tail evidence into the next segment and rejects an unlinked older torn tail. Missing segment/authority relationships block continuation. It distinguishes the latest segment from the latest opened execution session, which matters when recovery itself was interrupted. [Segment replay][M-replay]

A durable admission without completion retains N. Recovery marks unresolved attempts terminal/unknown without undoing reservations; a potentially hidden torn admission adds one conservative opaque charge only within the old session's remaining capacity. A committed representative cannot be re-admitted. A known prior unresolved attempt requires an explicit retry entry in the new authority. No automatic retry or reference fallback was found. [Recovery counters][J-recovery] · [Authority validation][M-authority]

Within the stated intact-file, cooperating-writer model, I found no demonstrated path silently refunding a durable admission, automatically duplicating an interrupted calculation, or dropping it from reserved-board consumption. This conclusion does not cover loss of previously acknowledged filesystem contents or directory entries. The design explicitly disclaims universal power-loss durability and calls for conservative external disposition when such evidence is missing. That limitation is appropriate. [Durability boundary][D-durability]

### Mathematics, source integrity and publication

The P2.5-C evaluator and mathematical implementations are preserved. Canonical workers enumerate the canonical SB/BB pair and store those results directly; self-reversing representatives require W=L. Completion framing checks W+L+T=N using widened arithmetic. The source builder subsequently reconstructs checked records against the same sealed inventory. [Canonical execution][M-genuine] · [Completion validation][J-terminal] · [Outcome API][OUT]

Using the preserved sealed inventory of 47,008 representatives, independent scalar arithmetic gives the following workload totals. The inventory cardinality itself was not independently re-enumerated during this review.

| Quantity | Exact value |
| --- | ---: |
| Boards per complete representative, C(48,5) | 1,712,304 |
| Fresh representatives for complete generation | 47,008 |
| Base board evaluations | 80,491,986,432 |
| Seven-card evaluator entries | 160,983,972,864 |
| Two 512-byte task events per representative, before other overhead | 48,136,192 bytes |

GenuineComplete plans require the full inventory and complete scope. Mutating execution verifies every plan row against the sealed inventory. Historical experiments and separate Calibration roots have no production import route into the complete generation source. Test executors are confined to test compilation; production start/resume use the genuine executor and reject Synthetic plans. [Plan validation][M-plan] · [Sealed initialization][M-init] · [Execution/publication][M-publish]

Serialization is deterministic for fixed manifest and committed records: assembly traverses ordinal order, and the unchanged P2.3 encoder writes canonical tuple/W/T in fixed little-endian form. Completion order, elapsed times and candidate filename do not enter those bytes.

The additive identity helper reuses the existing P2.3 framing and domain-separated identity. Full validation still requires every canonical representative once, correct ordering, valid integer outcome counts satisfying conservation and self-reversal constraints, content digest and expected identity. Candidate retention uses create-new, flush/sync, length/byte readback and validation before SourcePublished. An abandoned candidate filename is not a publication marker. [Identity][S-identity] · [Complete validation][S-validation] · [Candidate persistence][A-persist]

Integrity validation remains distinct from genuine provenance. The method and implementation claims identify declared content; they do not authenticate an owner or prove historical computation. The existing source test explicitly demonstrates that changing a method claim does not turn synthetic arithmetic into independently established genuine origin. That boundary is preserved. [Method-claim test][TS-provenance]

### Resources, failures and historical R2

Attempt/board limits are explicit and tied by N; session authority binds scope, workers, time, data, stacks, disk and retries. Checked reservations, bounded attempt/session/root sizes, requested 2 MiB worker stacks, retained-file accounting, and separate admission versus hard journal limits are meaningful controls. Reserved terminal/closure space remains usable after new admissions stop. [Limits][M-limits] · [Data reservation][M-data] · [Disk/closure reservation][M-disk]

Memory figures are scoped data/requested-stack reservations, not measured RSS. Disk figures are retained logical bytes, not guaranteed free space or hard filesystem quotas. No full-run throughput is inferred from these limits. Worker event timing and journal I/O observations are useful; actual native-stage costs and genuine concurrent performance still need the bounded experiment.

The implementation prospectively improves all three historical R2 areas: it removes the detached 18-second processing gate, derives committed counts from durable events, and retains failure timing/progress fields and conservative reservations. P26-01 shows that the failure-reporting improvement is not yet uniform across every receive branch. P26-02 and P26-04 identify narrower reporting ambiguities.

**The historical R2 attempt remains FAILED/INCOMPLETE.** Passing synthetic fixtures, the new design and this review do not close or recertify that historical run. [R3 operational assessment][R3] · [Remediation register][REMEDIATION]

## E. Acceptance matrix

“Meets by inspection” means sufficient static/available synthetic support for this stage, not runtime certification.

| Area | Assessment | Evidence and remaining qualification |
| --- | --- | --- |
| Worker coordination | Corrections required | Normal credits/channels/shutdown are coherent; P26-01 breaks uniform failure handling |
| Journal correctness | Meets by inspection | Fixed bounded frames, sequence/hash links, checked transitions and commit fences |
| Recovery correctness | Meets by inspection, with reporting follow-up | Conservative admissions/tails/retries; P26-04 clarifies status before recovery |
| Mathematical preservation | Meets | Protected files unchanged; correct adopted evaluator, canonical orientation and W/L/T checks |
| Resource accounting | Meets with minor follow-up | Finite attempts/boards/data/stacks/disk and closure reserves; P26-02 concerns observed finalization overruns |
| Source integrity | Meets by inspection and existing fixture | Complete coverage, existing identity/wire algorithm, deterministic ordering, persistence before publication |
| Failure handling | Corrections required | Main path is strong; fallback cancellation and live-report retention require P26-01 |
| Synthetic test adequacy | Useful but insufficient for the unresolved branch | CI verified; add the focused regression and strengthen misleading assertions under P26-03 |
| Maintainability | Acceptable with targeted simplification | Architecture is proportionate; duplicated branches and unnamed numeric state deserve cleanup |
| Readiness for bounded genuine validation | Not yet | Resolve P26-01 and inspect focused evidence before the separately authorized experiment |

## F. Final verdict

**3. CORRECTIONS REQUIRED — Resolve identified material findings before genuine validation.**

The reason is narrow and evidenced: the timeout fallback does not implement the same stop and evidence-retention rules as the main report path. Its correction should be small, and deterministic synthetic verification can establish the intended behavior without running any genuine equity.

The next cohesive task should:

1. Unify the two report-processing paths and preserve the current credit, persistence and publication rules.
2. Add focused regressions for fallback validation failure and fallback persistence failure, with scope greater than P so prohibited later admission is observable.
3. Clarify finalization-overrun and interrupted-status reporting, and improve the small discriminating assertions where practical.
4. Review the actual correction and its ordinary/synthetic evidence.

After the material correction is verified, the existing proposal for an isolated two-worker, six-case Calibration experiment is proportionate: six fresh calls, 10,273,824 boards, no warmup or automatic retry, exact comparison with retained B2 outcomes, and meaningful finite resource limits. Its measurements should separate calculation and session wall time and retain durable outcomes and failed-work accounting. That execution requires its own concrete authorization; this review does not grant it. [Proposed bounded experiment][D-next]

No fundamental redesign, complete-data generation, scaling conclusion or solver promotion is needed to close this acceptance review.

## Source references

All source permalinks below are pinned to a551e09cbec98c81d5832a379d3597821936a598 unless otherwise indicated. Line ranges identify reviewed evidence, not locally executed workloads.

[PR]: https://github.com/art-harutyunyan/the-study-poker-engine/pull/9
[CI87]: https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48863390725
[CI88]: https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48870925860
[DIFF-B]: https://github.com/art-harutyunyan/the-study-poker-engine/compare/1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3...e2db6225577f35a72116f3ba79e4958d1d40f287
[DIFF-D]: https://github.com/art-harutyunyan/the-study-poker-engine/compare/e2db6225577f35a72116f3ba79e4958d1d40f287...a551e09cbec98c81d5832a379d3597821936a598

[STATUS]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/PROJECT_STATUS.md#L1-L97
[CI-source]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/.github/workflows/ci.yml#L13-L57
[M-fallback]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1481-L1496
[M-main]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1458-L1544
[M-accept]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1184-L1211
[M-admit]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1330-L1447
[M-close]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1547-L1582
[M-finish]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L886-L925
[M-publish]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1744-L1960
[M-status]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1639-L1657
[M-status-run]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1733-L1739
[M-genuine]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1061-L1118
[M-guard]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1171-L1182
[M-coordinator]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L1237-L1324
[M-record]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L927-L979
[M-replay]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L709-L818
[M-authority]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L601-L665
[M-plan]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L275-L335
[M-init]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L669-L694
[M-limits]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L207-L225
[M-data]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L347-L360
[M-disk]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/mod.rs#L820-L879
[J-codec]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L40-L231
[J-fence]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L291-L330
[J-lock]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L334-L351
[J-admission]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L576-L619
[J-terminal]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L621-L675
[J-recovery]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L708-L752
[J-projection]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/journal.rs#L388-L789
[T-suite]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L267-L1083
[T-disconnect]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L571-L581
[T-invalid]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L992-L1020
[T-fake]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L213-L218
[T-workers]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L448-L545
[T-time]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L602-L632
[T-persist]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L653-L784
[T-assembly]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/tests.rs#L985-L1052
[TS-extension]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/tests/matchup_source.rs#L395-L464
[TS-provenance]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/tests/matchup_source.rs#L365-L393
[S-identity]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/matchup_source.rs#L456-L529
[S-validation]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/matchup_source.rs#L806-L875
[A-persist]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/generation/assembly.rs#L69-L105
[EQ]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/equity.rs#L353-L374
[EQ-control]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/equity.rs#L312-L350
[OUT]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/src/matchup_outcomes.rs#L64-L166
[D-workers]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L170-L223
[D-events]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L265-L294
[D-durability]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L301-L371
[D-timing]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L729-L757
[D-ledger]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L703-L894
[D-next]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-6-generator-design.md#L578-L602
[R3]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/reviews/pe6-4-p2-4-r3-acceptance-assessment.md#L227-L345
[REMEDIATION]: https://github.com/art-harutyunyan/the-study-poker-engine/blob/a551e09cbec98c81d5832a379d3597821936a598/docs/plans/audit-remediation.md#L159-L181

