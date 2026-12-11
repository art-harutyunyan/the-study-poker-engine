# PE6.4-P2.6-B-R1 — Generator acceptance corrections

Date: 2026-12-12. Reviewed implementation revision:
`a551e09cbec98c81d5832a379d3597821936a598`; generator checkpoint:
`e2db6225577f35a72116f3ba79e4958d1d40f287`. Latest accepted implementation
checkpoint remains P2.5-C `1e4cb6aa9fc7c2ac43949dd1edd56bce3fc560b3`.
P2.6-B remains pending owner acceptance. No genuine execution is authorized.

## Authorized correction plan

Spec: the owner's P2.6-B-R1 request and the [unchanged independent review](independent-p2-6-b-acceptance-2026-12-12.md).
Use TDD and inline execution for one cohesive correction; routine checks/rechecks
are included. No new dependency or mathematical algorithm/wire-format changes.

- [x] Reproduce P26-01 through the real coordinator fallback with a narrow
  deterministic scheduling seam, then unify receive/unknown handling with explicit
  identity, cancellation, local credit and bounded live evidence rules.
- [x] Add deterministic finalization-overrun and interrupted-status regressions,
  then correct observed deadline classification and derived read-only status.
- [x] Strengthen outcome/orientation, assembly order, mode and readback/recovery
  fixtures using small existing mappings and the existing complete-source fixture;
  no additional complete catalog or genuine calculation.
- [x] Run focused synthetic checks, the ordinary selection (with the disclosed
  failed-target correction and targeted continuation), formatting,
  Clippy, compilation and Git/document checks. Obtain fresh focused independent
  review of source and actual evidence. Record each P26 disposition/limitation.

Source scope: `src/generation/mod.rs`, `journal.rs`, `tests.rs` and, where needed,
existing assembly/source fixture. Documentation: this record, original review,
PROJECT_STATUS and relevant remediation status. Preserve evaluator/equity/mapping/
outcome algorithms, SourceIdentity, publication fences and conservative accounting.

Review focus: combined missing-worker/concurrent-report interleaving; invalid or
stale worker identity; frozen writer and terminal readback; final-fence deadline
observations; interrupted reservations and no implicit retry. Synthetic work is
bounded to small fixture scopes, not evidence of genuine runtime/scaling/durability.

## Evidence and dispositions

Initial tree contained only the root review, no tracked changes. Original review
moved byte-for-byte unchanged (41,199 bytes). PR #9 is open/unmerged at the reviewed
revision. CI #88 (48870925860) was retrieved: both jobs150286873703/150286874233
passed all gates and each log sums27 result blocks to309/0/6. CI #87 passed the
generator revision. These are baseline results, not CI of uncommitted corrections.

### P26 dispositions and changed behavior

| Finding | Correction / source | Evidence and remaining boundary |
| --- | --- | --- |
| P26-01 Important | `mod.rs`: one `handle_report` for normal/fallback receives, dispatch failure and missing/disconnected workers. Check worker bounds, active credit, attempt/ordinal/session before indexing or event construction. Cancel on failure, retain at most P observations of at most512 UTF-8 bytes each, release only matching local credit; failed fences preserve durable reservations. | Deterministic actual fallback tests observe finished worker0, queue worker1 only between timeout and fallback, with six-task scope. Validation/readback failures stop at3 admissions, preserve one prior commitment and3N reservations; cancellation observed. Invalid worker/stale attempt tests preserve other credits and close unknown work. Already-admitted healthy drain remains covered. |
| P26-02 Minor | `mod.rs`: classify post-join overrun before closure; preserve completed outcomes. `finish_observed` separates summary, pre-terminal and post-terminal observations and returns error for any observed overrun. Earlier durable snapshots are never rewritten. | Injected post-join clock and three finalization crossings (before summary, during summary retention, during terminal readback). Mathematical counts/publication stay unchanged; terminal failure recorded where known before its fence, otherwise final error explicitly reports the later observation. Cooperative only. |
| P26-03 Minor | `tests.rs`, new `tests/revision.rs`, production `assembly::ordered_records`, existing complete-source fixture. Distinct conserved row outcomes, forced reverse completion, replay/orientation checks and actual serial comparison; self-reversal failure with conserved asymmetric W/L; readback/recovery; actual start-mode rejection. Names narrowed for legacy annotation/unsubmitted/incomplete-plan assertions. | Small scopes only. Full serialization reuses the existing inventory and adds one encoding plus bounded47008-row reconstruction; validation visit accounting remains94016. No additional catalog per fixture. Provenance is not established by mode rejection or synthetic correctness. |
| P26-04 Minor | `journal.rs` read-only derived outstanding count; `mod.rs` summary shows unresolved attempts, progress unavailable, session identity/open-or-interrupted state, while preserving recorded unknown counters and reservations. | Actual `run(status)` on a real synthetic admitted/nonterminal journal: reserved N, outstanding1, unknown0 explicitly means no classification yet, progress unavailable; journal bytes unchanged, zero executor calls. |
| P26-05 Informational | Shared handler; named admitted/reserved/committed/unknown accessors and outstanding projection in touched logic. | Journal numeric wire values/framing untouched. Broad counter/state refactoring deferred; no new framework or architecture. |

### TDD and focused evidence

First compiling RED command:

```text
cargo test --locked --bin payoff-generator generation::tests::revision::fallback -- --nocapture
```

Actual **0 passed /2 failed** against the original report logic with only scheduling
seams: validation case reported admitted4 instead of3; readback case lacked the
consumed ordinal1 report in bounded live evidence. Both passed after unification.
An earlier compile caught test-module visibility and ran no tests.

Next RED selection `generation::tests::revision` reported2 passed/3 failed:
post-join overrun falsely succeeded, finalization overrun falsely succeeded, and
status lacked unresolved-progress fields. These passed after correction. A later
mode-boundary regression first failed on the debug guard rather than the intended
kind guard; moving the existing kind rejection before debug validation made the
actual mode boundary observable before inventory/work. No genuine executor ran.

Final focused command:

```text
cargo test --locked --bin payoff-generator -- --nocapture
```

**10 passed /0 failed /0 ignored**,0.24s test body: original63-scenario fixture
plus9 R1 test functions. This count does not equate scenarios with independent
proofs. Six-row mappings per new fixture, condition-variable/finished-handle seams,
no arbitrary sleeps, no complete catalog or genuine boards. Late-fence tests use
injected clock/store observations, not performance measurements.

Persistence regression scans actual fully written/unacknowledged terminal bytes,
then records a real recovery boundary: replay retains2 valid commitments,
3 admissions/3N reserved, classifies the other unresolved attempt as unknown,
rejects implicit retry, dispatches nothing. Live pre-recovery state correctly had
only1 acknowledged commitment. The fixture does not establish power-loss durability.

Intermediate compile/lint findings (test report ownership, production imports,
collapsible conditionals) were corrected within task scope. Final static checks
are recorded below; no per-invocation owner gates were added.

Local supplemental transcript: `target/p26-r1-focused.txt`; committed documentation
retains the meaningful results, not a guarantee of ignored-artifact recoverability.

### Final ordinary verification and independent review

The established ordinary command was invoked once, adding only `-- --nocapture`
for retained evidence:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator -- --nocapture
```

It stopped at `matchup_source` with exit101:21 earlier successful target blocks
totaled280/0/5; the source block had2 passed/1 failed. The new fixture incorrectly
expected141024 validation visits. Actual94016 was correct: the extra encoding
does not charge validation visits. Only that expectation/limit was restored to
94016; no mathematical source or corpus was changed to obtain a pass.

The failed source target and only the five unexecuted ordinary targets then ran:

```text
cargo test --locked --test matchup_source --test matchup_symmetry --test policy_value --test quality --test range_equity --test utility -- --nocapture
```

Exit0, six target blocks totaling **38 passed /0 failed /1 ignored**. Thus latest
results for every target in the full27-target ordinary selection total
**318 passed /0 failed /6 ignored**. This is complete coverage across an interrupted
invocation plus targeted continuation, **not one uninterrupted passing suite**.
Counting actual attempts includes the two repeated primitive successes and the
failed assertion:320 passed/1 failed/6 ignored across28 result blocks. The source
rerun repeated its existing catalog to verify the concrete correction; there was
no unnecessary full-suite rerun or new catalog test. All prior ordinary target
definitions/criteria remained intact, including the mandatory2598960-hand census,
direct-evaluator corpus and existing structural inventory coverage. Ignored
experiments remained ignored; no new solver trajectory was introduced.

Existing complete-source fixture final helper usage:

```text
attempts=3 record_visits=94016 encodings=2 hashes=7
input_bytes=1693008 output_bytes=1128672 hash_bytes=2257590
peak_scoped_bytes=5088268 allocation_requests=6 allocation_bytes=2633640
```

Separate independent identity check adds1 hash/262 bytes. Encoding cap2 and hash
cap12 cover the added deterministic serialization; validation attempts/visits and
4MiB input/hash,2MiB output limits stay finite. The manual47008-row reconstruction
and encoder scan add bounded synthetic row work; no new complete catalog is built
within the fixture. This does not attest genuine counts, publication, whole-process
memory or power-loss durability.

| Final check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit0 |
| `cargo check --all-targets --locked` | exit0 |
| `git diff --check` | exit0 |
| Fresh focused independent correction/evidence review | **0 Critical /0 Important /0 Minor findings** |

Supplemental transcripts: `target/p26-r1-ordinary.txt` and
`target/p26-r1-ordinary-continuation.txt`. The meaningful failed/passing results
are retained here; ignored files are not independently recoverable evidence.
No new remote CI result is claimed; CI #88 remains baseline evidence only.

Remaining limitations: all new executor results are synthetic; no genuine/native
calibration, scaling, complete generation, host/power-loss durability, accepted
genuine source/provider or solver quality is established. P2.6-B owner acceptance
and concrete later execution plans remain separate gates. Historical R2 remains
FAILED/INCOMPLETE,0 Critical/2 Important/1 Minor open. Probability interoperability
and all subsequent phase work remain untouched and unauthorized here.

### Independent review and final scope

Fresh focused reviewer inspected actual source/diffs and focused/ordinary
transcripts; independently reconciled latest27-target318/0/6 and the initial
failed assertion. **No remaining R1 acceptance blocker;0 Critical/0 Important/
0 Minor findings.** RED observations and static-check execution were assessed
from this retained record and implementer evidence; reviewer ran no workloads,
hashes or edits. This is scoped review, not owner acceptance or universal proof.

Retained RED excerpts (actual assertion failures, not a hypothetical mutation):

```text
fallback_validation_stops_admission_and_cancels_active_work:
assertion `left == right` failed: admission after observed failure
  left: 4
 right: 3

fallback_terminal_readback_keeps_live_report_and_reservations:
consumed uncommitted report missing: injected terminal readback; ...
bounded live reports=["unknown worker=0 attempt=3"]
test result: FAILED. 0 passed; 2 failed; 0 ignored
```

Final paths (nothing staged):

```text
 M PROJECT_STATUS.md
 M docs/plans/audit-remediation.md
 M src/generation/assembly.rs
 M src/generation/journal.rs
 M src/generation/mod.rs
 M src/generation/tests.rs
 M tests/matchup_source.rs
?? docs/reviews/independent-p2-6-b-acceptance-2026-12-12.md
?? docs/reviews/pe6-4-p2-6-b-r1-corrections.md
?? src/generation/tests/revision.rs
```

Source scope is limited to generator coordination/reporting/assembly and synthetic
fixtures. Evaluator/reference/equity/mapping/outcome/utility algorithms, source
wire/identity, solver behavior, dependencies, CI and toolchain are unchanged.
The old generator implementation ledger and historical R2/R3 records are intact.
Git HEAD remains the reviewed revision, branch unchanged. Existing external-ignore
permission and LF/CRLF notices were observed without configuration changes.

**PE6.4-P2.6-B-R1 — READY FOR INDEPENDENT REVIEW.** Required fresh focused review
is complete; external owner acceptance remains pending. No stage/commit/push/
merge/deploy, genuine validation, scaling or next phase was performed.
