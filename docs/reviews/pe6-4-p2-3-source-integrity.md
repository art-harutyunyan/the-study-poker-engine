# PE6.4-P2.3 — Immutable source and integrity validation

Date: 2026-12-10. Decision owner: Arthur Harutyunyan.

**Status: PROPOSED DESIGN — awaiting explicit owner approval.**
No P2.3 production code, tests, dependency changes or workload execution is
authorized by this document. P2.4 and later checkpoints remain gated.

## 1. Checkpoint and authority

The current P2.3 request explicitly accepts P2.2 at
`b9c47e1daf8df4c93b17381ee4d83ac3338a91c6`, following external review and CI #75.
This narrowly supersedes historical pending-P2.2 statements; the accepted bodies
and historical evidence remain unchanged. P2.3 design preparation alone is active.

Read-only inspection confirmed:

- Branch `feature/pe6-independent-verification`, exact expected HEAD above.
- Initially clean working tree; no changes beyond the accepted checkpoint.
- Accepted PE3, PE4, PE5, PE6.1, PE6.2, PE6.3, P1 and P2.1 checkpoints are ancestors
  of HEAD (`merge-base --is-ancestor` returned 0 for each).
- [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9) is open,
  unmerged, and points to that exact HEAD.
- [CI #75](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48546095113)
  is completed/success; both existing verification jobs and their test/lint/check
  steps succeeded. This is remote baseline evidence, not newly executed local work.
- Accepted ordinary baseline: **298 passed / 0 failed / 3 intentionally ignored**.
  No test, build, census, cryptographic workload or poker calculation ran here.

Applicable context: root AGENTS/README; approved PRD, architecture and roadmap;
mathematical specification; ADR-0005/0006/0007/0008; P1, P2.1 and P2.2 records;
accepted PE6 value/response/quality evidence. Their applicability, chip utility,
chance, orientation, numerical and approval boundaries remain intact.

## 2. Inspected interfaces and integration consequence

`matchup_symmetry` seals `CanonicalMatchup` and `CanonicalMapping`.
`CanonicalCatalog::build` returns sorted representatives; `representatives()`
exposes identities, not their individual self-reversal flags/mappings.
`CanonicalMapping::new(deal, budget)` performs 48 structural applications.
`StructuralBudget` accounts its own scoped work; it does not automatically account
for allocations retained by a new consumer.

`matchup_outcomes` supplies `ExactOutcomeCounts::new(W,T)` and
`CanonicalOutcomeRecord::new(&mapping, counts)`. The latter requires a sealed
mapping and checks self-reversal. `for_mapping` preserves requested orientation.
The crate-private utility bridge and all these algorithms remain unchanged.
`Card::try_from_id`, `Combo::new`, and `PrivateDeal::new` validate card/deal inputs.
The library currently has no dependencies; Cargo.lock contains only this package.

Therefore prepare one reusable, sealed `SourceInventory` from an accepted catalog:
map each of its 47,008 representatives once using the existing mapping constructor.
Retain these mappings for every candidate validation. Do not recanonicalize every
record in every corruption test, infer self-reversal from W/T, or implement another
canonicalizer. This costs 2,256,384 applications in addition to the catalog's
2,256,384, with only one complete compatible-deal traversal.

## 3. Recommended approach and alternatives

All choices in sections 3–12 are **PROPOSED**, including dependency and budgets.

| Area | Recommendation | Alternative and trade-off |
|---|---|---|
| Ownership | Private owned `Vec<CanonicalOutcomeRecord>` with shared read-only slice access | Borrowed caller vectors cannot guarantee independent ownership; Arc/cache adds unnecessary lifecycle machinery. |
| Input | Deterministic bounded byte-slice encoding and strict decoder | Object-only validation misses serialized corruption; general persistence/import tooling exceeds P2.3. |
| Ordering | Exactly accepted catalog order; reject shuffled input | Sorting accepts more inputs but adds allocation/work and risks concealing duplicate errors. No normalization is supported. |
| Identity | Explicit four CardIds plus W,T | A numeric derived key is compact but would make an internal ordering formula a persistence contract. Four IDs express actual sealed identity directly at the same 12-byte size. |
| Digest | RustCrypto SHA-256, exact direct dependency pin | std-only checksums are weaker; Rust std supplies no equivalent SHA-256. A local SHA implementation creates avoidable correctness and maintenance risk. |
| Compatibility | Exact supported semantic descriptors/versions | Automatic upgrades or ignored unknown fields would imply unverified mathematical compatibility. |

Success establishes arithmetic consistency and complete dataset integrity only.
Even an all-tie synthetic corpus can pass. No public genuine/certified/production
classification, source authentication, payoff provider or solver adapter is added.

## 4. Proposed Rust boundary

Signatures describe the approval contract; routine accessor/error naming is left
to the builder. All object fields are private; no mutable accessors or unchecked
complete-source constructor. No unsafe code or shared global production cache.

```rust
pub struct SourceInventory { /* owned sealed mappings, private */ }
impl SourceInventory {
    pub fn prepare(catalog: &CanonicalCatalog, structural: &mut StructuralBudget,
                   data: &mut SourceBudget) -> Result<Self, SourceError>;
    pub fn mappings(&self) -> &[CanonicalMapping];
}
pub struct SourceManifest { /* validated bounded descriptor and claims */ }
pub struct ImplementationClaim { /* bounded id, version, revision */ }
pub enum GenerationMethod { SyntheticArithmetic, DeclaredExhaustiveEnumeration }
pub struct ContentDigest([u8; 32]);
pub struct SourceIdentity([u8; 32]);
pub struct SourceLimits { /* finite attempts/records/bytes/hashes/memory/duration */ }
pub struct SourceUsage { /* read-only cumulative counters and scoped peak */ }
pub struct SourceBudget { /* private limits, usage and cooperative clock */ }
impl SourceBudget {
    pub fn new(limits: SourceLimits) -> Result<Self, SourceError>;
    pub fn usage(&self) -> SourceUsage;
}
pub struct SourceCandidate<'a> { /* borrowed bytes, not validated */ }
pub struct IntegrityValidatedSource { /* owned manifest, records, digests */ }
impl<'a> SourceCandidate<'a> {
    pub fn new(bytes: &'a [u8]) -> Self;
    pub fn validate(self, expected: SourceIdentity, inventory: &SourceInventory,
                    budget: &mut SourceBudget)
        -> Result<IntegrityValidatedSource, SourceError>;
}
pub fn encode_candidate(manifest: &SourceManifest,
                        records: &[CanonicalOutcomeRecord], budget: &mut SourceBudget)
    -> Result<Vec<u8>, SourceError>;
```

Manifest/claim constructors validate section 5. Identity has a fixed `[u8;32]`
constructor and byte accessor; optional textual import, if included, accepts
exactly 64 lowercase hex digits. A caller-supplied expected identity is an integrity
anchor, not authenticated provenance. Encoding returns only candidate bytes,
never a complete validated source, and preserves the supplied record order.
It permits incomplete candidates up to 47,008 records for explicit rejection by
the complete validator. It does not invent missing values or repair input.

The complete source exposes `manifest()`, `records()`, `content_digest()` and
`identity()` by immutable access. No configuration/stack enters its identity.
Validation copies records into owned storage, retains no candidate byte borrow,
and publishes only after coverage, arithmetic, digests and budgets all succeed.
Dropping or changing the original buffer cannot change the result. No infallible
deep-clone API is needed. Allocation uses checked capacities and fallible reserve.

## 5. Proposed minimal binary contract, v1.0.0

This is a P2.3 integrity format, not a general product API/storage standard.
All integers are unsigned with the widths below and **little-endian** encoding.
No padding, native structs, pointers, map order, implicit defaults or extensions.

| Ordered envelope field | Width/rule |
|---|---|
| Magic | 8 literal bytes `TSP2SRC\0` |
| Format major/minor/patch | Three u16 values, exactly 1/0/0 |
| Manifest length M | u16, 176 through 356 inclusive; exact parsed length |
| Actual encoded record count R | u32, 0 through 47,008 |
| Manifest | Exactly M bytes, contract below |
| Declared record-content digest | Exactly 32 binary bytes |
| Records | Exactly R consecutive 12-byte records |

Exact envelope size is `52 + M + 12*R`, computed with checked arithmetic before
record allocation. Maximum supported input/output is **564,504 bytes**. An input
over this cap is rejected before hashing/allocation; shorter-than-declared input
is truncated; longer-than-declared input is trailing data. No unknown fields.

Manifest has this fixed field sequence:

1. Eight descriptors, each `(id:u16, major:u16, minor:u16, patch:u16)`:
   rules, deck, card encoding, combo ordering, canonicalization, orientation,
   outcome representation, inventory coverage. Every supported descriptor is
   exactly `(1,1,0,0)`; each slot has its own namespace and the meanings below.
2. Fixed board denominator `N:u32 = 1,712,304`; required inventory `u32 = 47,008`.
3. Claimed generation method `u16`: 1 synthetic arithmetic, 2 declared exhaustive
   enumeration; method version is three u16 values exactly 1/0/0.
4. Generator claim, then evaluator claim. Each is `id_len:u8`, id bytes,
   `version_len:u8`, version bytes, then exactly 40 ASCII revision bytes.
   IDs are 1–64 ASCII bytes matching `[A-Za-z0-9][A-Za-z0-9._-]*`.
   Versions are 1–32 ASCII bytes representing exactly three canonical unsigned
   u32 decimal components separated by dots, without leading zeros except `0`.
   Revisions are exactly 40 lowercase hexadecimal digits. Missing/empty/invalid
   fields reject; raw arbitrary text/UTF-8/JSON is not supported.

The eight descriptor meanings are: heads-up standard NLHE preflop showdown,
52-card no-joker deck, accepted `CardId=4*rank+suit` with cdhs suits, accepted
ascending exact Combo convention, accepted 24 global suits × hand exchange
lexicographic canonicalization, canonical first-hand W with exchanged W/L and
self-reversal W=L, u32 W/T and L=N-W-T, and the complete P2.1 47,008 inventory
covering 1,624,350 ordered compatible deals with its accepted orbit mathematics.

Method 2 claims enumeration of all unordered five-card boards from the remaining
48 cards, no supplied board/dead-card exclusions, no sampling/seed/rake. Method 1
claims synthetic arithmetic only. The claim's truth is **never verified here**.
Unknown methods/descriptor IDs or any different semantic/method version reject.
Generator/evaluator implementation versions are bounded claims, not compatibility
switches; different well-formed claims are accepted and change full source identity.
Matching claims do not prove a particular code revision or executable ran.

Each record: four u8 CardIds `(canonical first c0,c1, second c2,c3)`, W:u32,
T:u32. Require c0<c1 and c2<c3; Card/Combo/PrivateDeal constructors validate
range, distinctness and overlap. The tuple must match a sealed inventory member.
Records are strictly in the accepted catalog order, not raw-memory order or an
assumed numeric-key encoding. No requested-orientation bit is stored. The supplied
W/T always describe that canonical first/second orientation. Counts cannot prove
that a caller originally oriented them truthfully.

All serialized metadata is identity-bearing. Timestamps, paths, free labels,
external evidence references, execution settings and stack sizes are omitted.
Completeness evidence is the actual successful validation against the sealed
catalog, not a serialized `complete=true` claim. Independent generation/review
evidence remains a separate future, identity-linked review record; P2.3 cannot
manufacture it. No signature/authentication infrastructure is introduced.

## 6. Digest contract and proposed dependency

Use exact ASCII domain bytes including terminal NUL:

```text
content = SHA256("the-study/p2.3/records\0" || format_version_bytes
                 || manifest_first_72_bytes || R:u32 || record_bytes)
identity = SHA256("the-study/p2.3/source\0" || magic || format_version_bytes
                  || M:u16 || R:u32 || manifest_bytes || content)
```

The first 72 manifest bytes contain every mathematical/structural descriptor,
N and required inventory. Thus content binds identities, orientation/count and
board semantics independently of generator claims. Full identity additionally
binds all claims and envelope meaning. Digests never include themselves; the
declared content digest must match recomputation, and the recomputed full identity
must match the independently supplied expected identity. SHA output is 32 binary
bytes; human display is lowercase hex. No DefaultHasher or randomized iteration.
Different claims change full identity, without changing the record digest when
the mathematical semantics and records are identical.

Propose the sole direct dependency:

```toml
sha2 = { version = "=0.10.9", default-features = false, features = ["force-soft"] }
```

RustCrypto's [published manifest](https://docs.rs/crate/sha2/0.10.9/source/Cargo.toml)
defines the portable feature and MIT/Apache-2.0 license. Its
[versioned release documentation](https://docs.rs/crate/sha2/0.10.9) states MSRV
1.41, below pinned Rust 1.100.1. This supports compatibility in principle; the
resolved graph must still compile in the unchanged existing environment.
No assertion of security certification or current vulnerability clearance is made.

Direct footprint is cfg-if, digest, and target-conditional cpufeatures even with
force-soft; optional sha2-asm is not enabled. Expected transitive families include
block-buffer, crypto-common, generic-array, typenum and build helper version_check;
cpufeatures can introduce target-conditional libc. No runtime I/O or native
assembler feature is requested. Upstream development dependencies are not ours.
After approval inspect the actual resolved graph, licenses/features/MSRV and
registry checksums; retain exact resolved versions in Cargo.lock. No dependency
is downloaded or Cargo file changed during design. If resolution adds unexpected
packages/features or fails compatibility, stop and report rather than change the
toolchain, select an unapproved dependency, or implement local cryptography.

Independent expectations: published SHA-256 empty/`abc`/multi-block vectors;
literal format bytes and independently derived framed-digest goldens. A small
reference calculation using an existing standard SHA-256 implementation may be
performed only after design approval and charged to the ledger. Its serializer
must be independently written from this contract, never call our encoder, and
retain exact literal bytes/digests in tests/evidence. No additional dependency
or installation for a reference implementation. If unavailable, report the gate.

## 7. Coverage, validation order and typed errors

Inventory preparation verifies catalog length/order, reserves mappings fallibly,
constructs each accepted mapping once, and checks its canonical member equals the
catalog representative. Any structural error retains its cause; no partial
inventory is published. Retained allocation is charged separately from the
StructuralBudget's own temporary accounting.

Complete candidate validation uses this deterministic precedence:

1. Charge attempt, time and byte limits; inspect bounded framing/magic/version.
2. Check lengths/count bounds with checked arithmetic, exact input length and
   manifest boundaries; reject truncation/trailing bytes before reading records.
3. Validate manifest fields in wire order, exact descriptor/method compatibility,
   N/inventory claims and implementation-claim grammar. Unknown fields cannot be
   ignored because manifest length must equal the exact parsed end.
4. Reserve the output vector fallibly. Scan records in wire order. Validate tuple
   syntax and PrivateDeal; binary-search membership in the sealed inventory using
   its accepted ordering. Membership checking is not a new canonicalizer.
   Invalid compatible tuples outside the complete inventory produce
   `UnexpectedIdentity { reason: Noncanonical }`; invalid IDs/order/overlap retain
   their distinct causes. No numeric key can mint a CanonicalMatchup.
5. Track a bounded 47,008-bit seen set. A repeated member is Duplicate regardless
   of position. A previously unseen descending ordinal is Unsorted. Record a gap
   but finish structural/count checking so later duplicates/reordering are not
   concealed by an earlier gap. At scan end report the first Missing member if
   any; successful coverage requires R=47,008 and every bit present.
6. For each otherwise valid identity, invoke the unchanged P2.2 count and record
   constructors with its retained mapping. Preserve OutcomeError for overflow,
   W+T>N and asymmetric self-reversal. First encountered record error wins.
7. Only after complete coverage/count success, compare recomputed content digest
   then full expected identity. Any budget/allocation failure encountered while
   processing takes precedence immediately. Publish the immutable source last.

Errors distinguish framing/magic, unsupported format, invalid/missing metadata,
semantic incompatibility, denominator/inventory conflicts, length overflow,
truncation/trailing, identity reasons, duplicate/missing/unsorted, underlying
OutcomeError/StructuralError, content/identity mismatch, resource and allocation
failure. Errors include bounded field/index/identity context and retain causes;
usage remains in the caller-owned budget after failure. No panic on malformed
input, repair, implicit default, catalog rebuild, retry or partial source result.
Hashing may stream during parsing, but digest success never bypasses validation.

## 8. Proposed finite resource and test ledger

These are ceilings, not measured results or permission to retry. Use a serial
new-target ledger, one shared fixture/inventory, checked cumulative counters and
cooperative elapsed checks. Production `SourceBudget` limits attempts, record
visits, bytes read/written/hashed, hash operations, scoped capacity and duration;
its limits cannot raise StructuralBudget ceilings. Charge before consuming work.

| New P2.3 target / cumulative implementation allowance | Maximum |
|---|---:|
| Complete catalog constructions | 1 |
| Complete catalog compatible visits | 1,624,350 |
| Catalog transformations | 2,256,384 |
| Representative mapping associations | 47,008 = 2,256,384 transformations |
| Additional small record/orientation fixture transformations | 4,096 |
| All new structural transformations | 4,516,864 |
| Catalog address checks | 1,758,276; report other structural usage separately |
| Complete/prefix candidate validation attempts, successful and failed | 96 |
| Record scans across validation attempts | 4,512,768 = 96 × 47,008 |
| Candidate encodings | 32 |
| All SHA-256 operations, including test reference/vector work | 320 |
| Bytes consumed as decoder input | 128 MiB |
| Bytes emitted by encoders/reference serialization | 64 MiB |
| Bytes passed to hash implementations, including domains/manifests | 128 MiB |
| One input / output buffer | 564,504 bytes |
| New-target concurrent scoped data, including caller fixtures, retained inventory/source and structural scratch | 64 MiB |
| Structural plus source fixture/validation cooperative elapsed time | 120 seconds |

In addition bound serialized record writes to 32×47,008; tuple membership searches
use binary search over 47,008 sealed entries, at most 17 tuple comparisons per
lookup. Account the seen bitmap (5,876 bytes), every vector capacity using actual
`size_of`, manifest storage, retained inventory/source, candidate copies and
structural scratch in the shared 64 MiB peak. Reserve known maxima rather than
per-record allocation. Report actual allocation requests/capacities and elapsed
time. These scoped estimates do not describe process RSS or allocator overhead;
the 120-second cooperative check is not an externally enforced hard timeout.

The 96 attempts include all malformed-input cases; reject early rather than
hash/copy a full buffer where possible. Reuse all-tie bytes, one mutable corruption
buffer at a time and the same inventory; do not clone/rebuild the catalog per case.
No complete compatible-deal scan is added by source validation itself.

**Cumulative RED/GREEN/final plan:** primitive/helper RED/GREEN invocations consume
only small literal/mapping fixtures under a shared recorded 4,096-app allowance.
Full end-to-end tests first demonstrate RED at the missing API/implementation
boundary without building a catalog. Private per-record/framing helpers can be
tested incrementally without constructing an unchecked complete-source object.
After all stages, run the full new-target fixture for its first complete GREEN
inside the single final ordinary suite. This is the sole new full catalog run,
not a separate full GREEN followed by a duplicate ordinary run. Independent review
is static plus transcript inspection, without another full fixture execution.
If this full run fails or review requires a second full run, stop and report used
work and request an explicit revised finite allowance; do not retry automatically.
All failed work and reference calculations count. No implicit budget reset between
focused commands. Existing ordinary targets retain their separate accepted work.

New tests perform zero boards, evaluator/equity/range calls, genuine generation,
CFR training, best-response or quality workloads. Ordinary regressions retain the
mandatory census and existing independently authorized workloads unchanged.

## 9. Test matrix after approval

| Group | Independent expectations and cases |
|---|---|
| Format/metadata | Literal field offsets/endianness/header lengths; SHA vectors and independent framed goldens; missing/empty claims, illegal ASCII/revisions/digests, oversized lengths, descriptor ID and major/minor/patch mismatch, unknown method, N/count conflicts, unsupported extra fields. |
| Record mathematics | Valid nonzero ties, u32 addition overflow, W+T>N, invalid CardId/in-hand order, overlap, noncanonical tuple, wrong association, self-reversal W≠L; preserve P2.2 causes. |
| Complete synthetic coverage | Exactly 47,008 all-tie records pass integrity only; missing and duplicate first/middle/final; same-count identity replacement; shuffled records; unexpected noncanonical identity; wrong declared R/required inventory; missing record with correctly recomputed content/full hashes still fails. |
| Corruption | Header/count/identity/single-byte changes, truncations at fixed-header/manifest/digest/record boundaries, trailing byte, incorrect expected identity, altered digest; invalid counts or coverage with recomputed hashes still fail. |
| Determinism | Repeated validation and fresh caller allocations agree; strict shuffled input rejects rather than normalizes; exact encode/decode/re-encode; independent golden agrees; changed valid generator/evaluator claim changes identity only; changed valid counts changes content digest. Across-process/platform execution is limited to the later ordinary CI evidence, not claimed from one local run. |
| Ownership/publication | Candidate mutation/drop after success leaves owned records/manifest/digests unchanged; repeated reads preserve state; every failure returns no complete source; low budget/time/capacity and simulated reservation error paths reject without publication. No real OOM is induced. |
| Historical B | Supplied key 1,672,075, canonical W/T/L=975909/5854/730541, requested W/L=730541/975909, equity 1466936/3424608, S1000 utility −15335500/107019; no regeneration. It does not substitute for complete-source evidence. |

Use a case table to keep all negative cases within 96 validation attempts. Tiny
unit-level parser/hash cases that do not invoke source validation still count
their byte/hash work. No manufactured genuine labels, zero-utility inference of
ties, unchecked public fixtures, or encoder-as-its-own-oracle expectations.

## 10. Phased implementation and proposed files

After explicit approval, invoke writing-plans and retain a focused implementation
checklist here. Each stage uses meaningful failing tests before its minimum code:

1. A: bounded manifest/version/identity/encoding primitives and independent hashes.
2. B: sealed inventory preparation and per-record/coverage validation.
3. C: atomic immutable complete-source publication and ownership.
4. D: corruption, compatibility, digest-versus-mathematics failures and budgets.
5. E: sole full-fixture GREEN within ordinary verification, then fresh independent
   source/mathematical/evidence review; external review and owner acceptance follow.

Proposed changes after approval only:

- New `src/matchup_source.rs`, `tests/matchup_source.rs`; minimal `src/lib.rs` export.
- Cargo.toml sole approved SHA dependency and reproducible Cargo.lock resolution.
- This record: approvals, plan, executed evidence, resource ledger and limitations.
- Narrow chronological P2.2 acceptance/P2.3 status in AGENTS, README, ADR-0008,
  ADR index and prior P2.2 review record where needed; preserve accepted bodies.
- Append `--test matchup_source` once to the identical current ordinary selection
  in AGENTS, README and CI. No platform, shell, provisioning or permission changes.

No accepted cards, combos, chance/information, canonical/outcome mathematics,
utility conversion, evaluator/equity, game, solver or independent-verifier algorithm
changes. No product/specification/toolchain/environment changes or legacy wrappers.

Verification after approval: inspect selected tests and run the current ordinary
command with only the new target appended, preserving 298/0/3 and reporting new
tests separately. Then fmt check, locked all-target Clippy with warnings denied,
locked all-target check, diff whitespace and status. No ignored flags or genuine
experiments. New remote CI exists only after owner commit/push and actual success.

## 11. Approval requested and remaining gates

Owner approval is required for the owned source/inventory API, exact bounded
format and strict order, manifest/claim compatibility rules, SHA dependency and
portable feature policy, digest scopes, and finite cumulative workload above.
These remain proposals until an explicit design approval reply. Implementation
success still requires fresh independent internal review, external review and
separate owner acceptance. It never authorizes a genuine source pilot, P2.4,
complete payoff generation, provider integration or solver experiment.

## 12. Design-turn evidence and status

Only this document is created. Baseline/source/document reads, Git ancestry/status
and read-only GitHub/package-documentation inspection were performed. Git emits
the existing inaccessible global-ignore warning; no environment/configuration
change or investigation was undertaken. No workload or dependency execution.

Fresh read-only builder check (`p23_design_builder_check`) reported **“Nothing
important left.”** It reviewed the design's implementability and material open
questions; this is not an implementation, mathematical-results or security
certification. No review workloads or edits were performed by the reviewer.

`git diff --check` exited 0 and a separate check of this untracked document found
no trailing whitespace. Branch and HEAD remain the checkpoint above. Final status
contains only this new, unstaged design:

```text
?? docs/reviews/pe6-4-p2-3-source-integrity.md
```

No source/tests/Cargo/CI or other documentation changes, staging, commits, pushes,
merges or deployments occurred. No new local or remote implementation verification
is claimed. Explicit owner design approval is the next gate.

**PE6.4-P2.3 — DESIGN PREPARED; IMPLEMENTATION AWAITS OWNER APPROVAL.**

## 13. Owner approval and implementation plan — 2026-12-10

The owner explicitly replied **“Approve design and implement P2.3.”** This approves
the design above, including its sole complete new-fixture run, digest dependency,
and staged execution. Historical proposal/preparation labels above are retained.
No P2.4 or genuine calculation is authorized.

### P2.3 implementation plan

> Required execution skills: executing-plans, TDD, independent code review and
> verification-before-completion. Execute the approved stages inline in the
> requested feature checkout; do not create a branch, stage or commit.

Goal: publish an immutable complete source only after arithmetic, sealed inventory,
strict format and digest validation. Architecture/tech stack: approved sections
3–8, Rust 1.100.1/edition2024, sha2 exactly0.10.9 force-soft. Spec: this document.
Global constraints: all section8 ceilings apply cumulatively; accepted algorithms
unchanged; no genuine work; one new full catalog execution only.

Review focus: malformed length arithmetic; canonical membership/order versus
duplicates; recomputed hashes on incomplete data; source ownership after caller
mutation; cumulative byte/hash/memory accounting and error-path publication.

- [x] A: `tests/matchup_source.rs` literal candidate/manifest/digest regressions
  fail at the missing module boundary; add the minimal `src/matchup_source.rs`,
  export and approved dependency. Focused primitive GREEN uses no catalog.
- [x] B: add private single-record helpers and coverage tests that fail before
  implementation; add SourceInventory preparation and existing-constructor reuse.
  Focused helper GREEN uses bounded mappings, never an unchecked public inventory.
- [x] C: add ownership/atomic-publication test at the missing validator boundary;
  implement SourceCandidate validation into private owned complete-source fields.
  Small unit/helper GREEN precedes the reserved complete-fixture execution.
- [x] D: add malformed/corruption/version/budget tests before the corresponding
  behavior; demonstrate focused GREEN; full matrix stays in the reserved fixture.
- [x] E: append the new test target once to current ordinary selection and update
  narrow acceptance chronology; run one ordinary suite, fmt/Clippy/check; obtain
  fresh independent source/math/evidence review and record actual consumed work.

Expected focused commands: `cargo test --locked --test matchup_source primitive`
and selected `cargo test --locked --lib matchup_source::tests::...` (no catalog).
Full-suite command is the current AGENTS selection plus `--test matchup_source`.
Success requires actual assertions, unchanged historical298/0/3, separately counted
new passes, all required checks and no unresolved material review findings.

Preflight: A produces framing/manifest/hash helpers consumed by B–D; B produces
sealed mappings consumed by C; C publishes only after D's framing/digest checks.
No conflicting signatures: use section4 boundary. Full end-to-end GREEN is deferred
to E as expressly approved, avoiding a second complete catalog run. This focused
record is the persistent plan/ledger rather than a separate infrastructure workspace.

### Execution ledger before reserved full verification

- A RED: missing `matchup_source` export (E0432); GREEN: both integration primitive
  tests passed. Exact approved sha2 dependency resolved after sandbox registry
  access failed; approved `cargo fetch` outside sandbox succeeded. No source or
  toolchain substitution. Context7 lacked0.10.9 indexing; actual downloaded0.10.9
  API/manifest documentation was inspected directly.
- B RED: missing source-identity/record helpers; GREEN: independent SHA/framing
  unit test and single-record helper passed, consuming48 transformations/0 visits.
- C RED: complete-source/inventory APIs absent; the full fixture did not execute.
  After implementing the boundary, both primitive integration tests passed with
  the complete test filtered out. Full ownership/coverage GREEN remains reserved.
- D RED: missing framing/parser helper; GREEN: framing mutation/truncation and
  limits test passed (26 charged parsing attempts plus one rejected-at-cap call).
  This duplicate primitive matrix is reduced to9 charged attempts plus one
  rejected-at-cap call in final verification; all larger cases remain in the
  complete fixture. This preserves the cumulative96-call ceiling.
- Additional RED/GREEN: allocation error/cause and resource tests; indexed record
  context test. These use no catalog/mappings. The retained-capacity regression
  was also observed failing with prior-capacity accounting disabled, then passing
  after restoration. No complete fixture ran during these cycles.
- Independent static review:0 Critical/1 Important/1 Minor. Important retained
  allocation accounting corrected. The record-index diagnostic omission was
  treated as material against the approved error-context contract and corrected
  in the same fix pass. Causes remain chained without boxed error allocation.
  Reviewer ran no workloads. Final verification/evidence inspection still pending.
- Clippy identified constant-size chunk iteration; switched to array chunks as
  suggested by the pinned compiler. No semantic/accepted algorithm change.

Ruling: reserve credits are cumulative actual Vec capacities for the lifetime of
SourceBudget, never refunded on drop/failure. Operational external-input/inventory/
scratch estimates are added conservatively. This bounds retained results without
reference counting; peak is a conservative capacity upper bound, not measured
live bytes/RSS. Cost: a budget can exhaust after outputs have already been dropped.

Independent reference: .NET SHA256, independently assembled literal188-byte
manifest and empty record sequence. Content input105 bytes gives
`589068ffc0e6d1e5264bb1df303beccf9afa4efdfc33099e2f34819baa972b56`;
source input262 bytes gives
`038d7abf5babfc2e907eb42571ff7e34b8193cc71047c6e35d54c4b07297a4f6`.
Two reference hashes/367 bytes are counted separately. No production encoder was
used to assemble the reference input. Tests also retain three standard SHA vectors.

Resolved dependency inventory (all registry checksums retained in Cargo.lock):
sha2 0.10.9, cfg-if1.0.5, cpufeatures0.2.17, digest0.10.7, block-buffer0.10.4,
crypto-common0.1.7, generic-array0.14.7, typenum1.20.1, version_check0.9.5 and
target-conditional libc0.2.191. No assembler, network client or other package family
was added. Existing pinned-toolchain compilation and strict Clippy/check passed
at this stage; final checks follow after all source changes.

## 14. Implemented result and executed verification — 2026-12-10

**Implementation complete within approved P2.3 scope; external review and owner
acceptance remain pending.** Earlier preparation/proposal labels retain chronology.

Actual module: `src/matchup_source.rs`. Public boundary is section4's
`SourceInventory`, `SourceCandidate`, `IntegrityValidatedSource`, `SourceManifest`,
`ImplementationClaim`, `GenerationMethod`, `ContentDigest`, `SourceIdentity`,
`SourceLimits`, `SourceBudget`, `SourceUsage`, `SourceError`, `RecordFailure`,
and `encode_candidate`. Limits are validated/capped; usage is read-only.
Claims/manifests use bounded inline arrays, not heap strings; output records and
inventory mappings use owned vectors. The optional textual digest parser was
omitted: identities/digests use fixed32-byte arrays exclusively. Revision strings
retain the exact40-lowercase-hex contract. Format, hash scopes, strict compatibility,
sealed membership, error precedence and immutability follow sections4–7.

Resource accounting is deliberately conservative: all requested/actual vector
capacity remains charged after drop or failed validation, plus per-operation
external data estimates. Allocation failure retains TryReserveError. Invalid
record errors carry wire index, tuple and original typed cause. No boxed error,
repair/default values, retry, or partial complete-source publication is present.

### Executed checks

The current ordinary selection was executed exactly once, with
`--test matchup_source` appended once and `-- --nocapture` for retained counters:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source -- --nocapture
```

Exit0, **306 passed /0 failed /3 intentionally ignored across26 targets**.
This preserves the accepted298/0/3 and adds **8 new passes**: five private unit
tests and three new integration tests. The single complete synthetic-source test
contains the coverage/corruption/ownership matrix. The mandatory2,598,960-hand
five-card category census passed (11.971280 seconds); existing differentials and
other accepted ordinary mathematical coverage passed. No ignored test executed.

After final source changes, these all exited0:

```text
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
```

The exact ordinary selection matches AGENTS, README and CI. CI change is exactly
one target addition; platforms, matrix, shell, provisioning, Rust pin, checks and
permissions are unchanged. Remote evidence remains successful baseline CI #75;
no new remote CI is claimed for uncommitted changes.

Supplemental ignored transcript: `target/pe6-4-p2-3-ordinary.txt`,122140 bytes,
SHA256 `4b16ce1dca6e68480efbc3b02ce6f2d70f78541e432b49584bba24d30a0eda99`.
Verified source snapshot hashes:

- `src/matchup_source.rs` (35290 bytes):
  `81fbc89bf2962ce19496607096f2d10455dd67a4b4e2dbeb0547be465e4383fb`.
- `tests/matchup_source.rs` (15091 bytes):
  `52d4243793b2ee2df14c4b5b9412d8fe5008a5e57c64fb2d4c3801c03db9fff0`.

This tracked record retains results/counters independently of supplemental files;
it does not claim an independent backup or complete-source provenance.

### Actual new structural/data work

The sole complete fixture took **33.758 seconds**. Exact transcript counters:

| Scope | Actual |
|---|---:|
| Complete catalog builds | 1 |
| Compatible visits / covered deals | 1,624,350 /1,624,350 |
| Address checks | 1,758,276 |
| Catalog +47,008 mapping transformations | 4,512,768 |
| Structural scoped peak | 1,976,276 bytes |
| Main source validations /record scans | 54 /658,122 |
| Main encodings /SHA starts | 6 /23 |
| Main input /output /hash bytes | 24,831,795 /3,386,022 /8,465,117 |
| Main allocation requests /charged capacity | 37 /22,567,374 bytes |
| Main conservative scoped peak | 25,022,002 bytes |
| Independent test-reference SHA starts /bytes | 35 /8,468,225 |
| Separate low-budget calls | 4;47,008 additional record scans;0 SHA starts |
| Conservative fixture capacity estimate | 14,015,220 bytes |

Separate low-budget calls tested record, hash, scoped-memory and input-byte
exhaustion; each retained one consumed attempt. Three admitted564336 input bytes,
one admitted0; two reserved752128 bytes each, two reserved0. The hash-capacity case
visited47008 records before failing, with no digest/source publication.

**Cumulative implementation accounting**, combining the earlier execution ledger
and final transcript rather than attributing all work to the final transcript:

- 1 complete catalog;96 extra small-helper transformations in two48-application
  executions: **4,512,864 total**, below4,516,864. No additional compatible visits.
- **95 candidate/parser calls**, including two rejected before attempt-capacity
  admission: focused26+1, final private9+1, complete main54+4 failure-budget calls.
  Thus93 charged attempts and2 denied calls, below the96-call ceiling.
- **705,130 charged source record scans**, plus six separately accounted tiny
  per-record helper decodes. No additional full inventory traversal/canonicalization.
- Manual SHA accounting:81 core charged starts (including independent .NET2,
  test-reference35, primitive/failed-budget work); three artifact hashes give84
  overall, below320. Failed byte-budget starts are counted conservatively even
  when no digest finalized. Core hashed input16,935,095 bytes; artifact hashes add
  172521 bytes, total17,107,616 (<17MiB, below128MiB).
- Combined source input remains below27MiB, encoder output below4MiB; reference
  framing remains bounded, and serialization/copy estimates remain below64MiB.
- Adding the conservative fixture estimate to the main scoped upper bound gives
  **39,037,222 bytes**, below64MiB. This includes retained allocation estimates;
  it is not process RSS or an allocator/OS hard cap. Small focused work consumed
  negligible test-reported runtime; no additional complete timed fixture ran.

The final transcript establishes its counters directly. Earlier focused work,
denied attempts and external reference calculations are separately retained above.
All failed work is counted. No budget expansion or automatic full-fixture retry.

### Independent review and scope preservation

Fresh `p23_implementation_review` performed independent static source/mathematical
inspection and later checked the final transcript and scope evidence without
executing workloads. Its initial1 Important retained-capacity finding and1 Minor
diagnostic finding were both fixed with observed regressions. Final outstanding
findings: **0 Critical /0 Important /0 Minor**. It independently summed306/0/3,
confirmed mandatory census/new tests and source counters, and confirmed selection
equality and unchanged accepted algorithms. It distinguished prior focused-ledger
work from final transcript counters. Formatting/Clippy/check results come from
the implementer's actual command output, not the ordinary-test transcript.

Protected tracked source/tests: `git diff --exit-code HEAD -- <all63 existing
source/test paths except src/lib.rs>` exited0. Library diff is only the new module
export. ADR-0008's body from `## Context` onward equals HEAD after newline
normalization. Approved PRD/architecture/roadmap/specification, Rust pin and all
accepted canonicalization/outcome/utility/equity/game/solver/verification algorithms
remain unchanged. No accepted prior test was edited.

Changed files and reasons:

- New `src/matchup_source.rs`, `tests/matchup_source.rs`: approved implementation
  and independent integrity/ownership/compatibility/resource coverage.
- New focused P2.3 record: approved design, plan, ledger and durable results.
- `src/lib.rs`: module export only.
- Cargo.toml/Cargo.lock: approved digest dependency and exact reproducible graph.
  Inspected packages use MIT/Apache licensing; generic-array is MIT. Resolved
  toolchain compatibility is supported by actual locked compile/lint/test success.
- AGENTS/README: chronological approval/boundary guidance and new ordinary target.
- `.github/workflows/ci.yml`: only the new target in existing ordinary command.
- ADR-0008/index and P2.2 review: narrow chronological owner acceptance/authorization.

### Final checkpoint, limitations and Git status

Branch `feature/pe6-independent-verification`, HEAD
`b9c47e1daf8df4c93b17381ee4d83ac3338a91c6` remain unchanged. PR #9 remains the
existing open/unmerged baseline PR; source changes below are local/uncommitted.
Git still emits its existing inaccessible-global-ignore and line-ending warnings;
no configuration/environment/permissions changes were made.

```text
 M .github/workflows/ci.yml
 M AGENTS.md
 M Cargo.lock
 M Cargo.toml
 M README.md
 M docs/decisions/ADR-0008-genuine-payoff-source.md
 M docs/decisions/README.md
 M docs/reviews/pe6-4-p2-2-exact-outcome-representation.md
 M src/lib.rs
?? docs/reviews/pe6-4-p2-3-source-integrity.md
?? src/matchup_source.rs
?? tests/matchup_source.rs
```

Nothing staged, committed, pushed, merged or deployed. No genuine dataset was
generated; no new board enumeration/evaluator/equity/range/solver/BR/quality workload
was introduced by P2.3. Existing ordinary census/differentials retain their separate
authorization. No provenance or poker-correctness certificate follows from hashing.
No solver/verifier provider, file loader workflow, registry/cache, authentication
or production strategy path was integrated. Complete genuine generation, candidate
quality experiments, P2.4 and later work remain gated. Fresh-process/platform
complete-fixture reproducibility awaits actual later CI, not assumed here.

**PE6.4-P2.3 — READY FOR INDEPENDENT REVIEW**
