# PE-AUD-03 — Independent Kuhn best-response verification

Date: 2026-12-12. Status: **READY FOR INDEPENDENT REVIEW; owner acceptance pending**.
The owner explicitly approved this written design and implementation in chat.
Accepted starting checkpoint: `e19424f68b8dc732b30e3c6bc061163c9002a3d0`,
branch `feature/pe6-independent-verification`, clean initial tree. The owner
accepts PE-AUD-02 and closes AUD-01 within its probability-interoperability scope.
Complete general-path verification and genuine solver certification remain open.

CI #90, run48890825273, completed successfully. Retrieved logs for jobs
150356593753 and150356594245 each reconcile 27 result blocks to325/0/6;
formatting, Clippy and compilation also succeeded. Their checkout is PR merge
`5138c72b566606dafcfbf9452a123d16f39f9f4f`, based on the accepted head above.
PR #9 remains open/unmerged. This is accepted baseline CI evidence, not CI for
the uncommitted task changes; local new verification is recorded below.

## Original finding and proposed scoped design

AUD-04 correctly observes that matching -1/18 alone does not establish equilibrium.
Use the owner's preferred exhaustive **test-only** oracle in `tests/kuhn.rs`:

- Enumerate masks0..63 over six explicit own-rank/public-history keys per player:
  P1 `(Empty,J/Q/K),(Kb,J/Q/K)`; P2 `(K,J/Q/K),(B,J/Q/K)`.
  Bit0 at each key chooses action0 (Check/Fold); bit1 chooses action1 (Bet/Call).
  Each candidate replaces only the responder's six entries with exact pure pairs.
  Copy every opponent BinaryStrategy unchanged, including both components.
- Evaluate complete profiles only with unchanged `kuhn::evaluate_profile`.
  It sums five terminal branches on six ordered deals without CFR traversal,
  counterfactual values, regrets or training. Maximize the responding player's
  utility (P2 uses value[1]). Retain the selected profile, mask and measured value.
- In ascending mask order, replace the selected candidate only on strict computed
  improvement. Exact computed ties retain the lowest mask; no epsilon tie rule,
  clamping or replacement of measured values. Retain all64 candidate values to
  check completeness, maximum selection and deterministic tie ordering without
  another oracle execution. Read back each selected response once.
- Verify all64 distinct policies, stable legal keys, fixed opponent equality,
  original profile equality and zero-sum baseline/candidate/readback values.
  Complete profiles include unreachable histories; no hidden opponent rank enters
  a strategy key. Verify solver equality before/after learned-profile evaluation.

Pure enumeration is sufficient: expected utility against a fixed opponent is
multi-affine in the responder's six behavioral choices, and no information set
recurs on a path. Repeatedly choose an endpoint of each linear coordinate without
decreasing value. Thus a pure vertex attains the optimum. Perfect recall ensures
these are legal own-information strategies; hidden deals are averaged before
maximization, never optimized separately.

Alternatives: information-set backward induction would be faster but add another
response-algebra implementation to validate. Reusing CFR action values would
break independence. The specified64-policy oracle is small and auditable.

## Numerical allowance — approved, declared before learned BR results

Units throughout: Kuhn net utility per initial hand, not Hold'em BB.
Per independently evaluated baseline/maximum value, set `E=1e-10`.
For signed gains use `3E`; NashConv `7E`; exploitability `4E`.

Rationale for this bounded toy calculation:

- All components are finite in[0,1]. Check stored pair sums against the unchanged
  1e-12 contract. Accounting for binary addition, exact row-mass defect is bounded
  by `delta=1e-12+EPSILON`. Paths contain at most three behavioral factors and
  terminal magnitudes are at most2. Comparing retained weights to ideal unit-row
  weights has absolute value effect at most `2*((1+delta)^3-1)`, below6.1e-12.
  This is uncertainty accounting only: never normalize or reconstruct the profile.
- Five short terminal products/reductions per deal, six chance-weighted deals
  and compensated sums fit a conservative256-operation rounding envelope.
  With `u=EPSILON/2`, `12*gamma256` is below3.5e-13; 12 bounds the absolute-term
  scale conservatively. Decimal fixture representation and tiny absolute
  subnormal-rounding terms fit inside the remaining margin. Existing typed
  numerical failures are not suppressed. This is no long-run training-error bound.
- The maximum of64 values each withinE remains withinE of the exact maximum;
  the measured selected policy may be within2E of the true optimum. Metrics use
  the measured maximum, with selected-policy readback separately verified.
  `3E`, `7E`, `4E` conservatively cover baseline subtraction, two signed gains,
  summation and halving. No multiplication of the value error by64 is needed.

Keep signed measurements. Gain below `-3E` fails verification. For the learned
profile, retain the existing absolute value error<=0.01 against -1/18; additionally
require each `gain+3E<=0.02` and `exploitability+4E<=0.01`. If an uncertainty
interval crosses a threshold, report inconclusive; if wholly above, report a
quality miss. Never increase iterations, tune a bound or change the algorithm.
These toy criteria do not amend ADR-0007's Hold'em requirements.

## Predeclared fixtures and finite work

1. Accepted equilibrium family at alpha=1/6 (ADR-0006 §10.1): baseline
   `[-1/18,+1/18]`, BR values `[-1/18,+1/18]`, gains approximately0.
2. Audit counterexample: P1 Check at Empty and Fold at Kb for every rank;
   P2 Bet at K with probability1/18 for every rank, Fold at B for every rank.
   Full off-path rows are specified. Baseline `[-1/18,+1/18]`, BR1=55/54,
   BR2=1, gains29/27 and17/18, NashConv109/54 and exploitability109/108. Original
   value criterion passes while the new criterion fails. P2's B rows are
   unreachable against the original P1; their bits must not change its value.
   P1's best conditional values are `[1,1,19/18]`: bet J/Q, check/call K.
   P2 may check K or bet K for the same value1, so the lowest tied mask is3.
3. Uniform: baseline `[1/8,-1/8]`, BR1=1/2, BR2=5/12;
   gains3/8 and13/24, NashConv11/12 and exploitability11/24.
   Independent reasoning: P1 optimizes conditional own-rank values
   `[-1/2,1/2,3/2]`; P2 optimizes `[-3/4,1/4,7/4]`, averaged over ranks.
4. Actual final average from the existing cumulative1/2/10/100/1000/10000
   trajectory. Record all12 canonical actual pairs, timing=Average andT=10000;
   do not copy through an external scalar constructor or start another trajectory.

Each oracle measurement: 1 baseline +128 candidates +2 selected readbacks =131
terminal-profile evaluations, 786 ordered-deal evaluations. The three fixtures
and one learned measurement total524 evaluations /3144 deals per complete test
pass. No separate training is used for fixtures. Routine focused and ordinary
repetitions will be reported separately with their actual counts.

## Implementation and verification plan

Execution: inline using Superpowers writing-plans/executing-plans and TDD; the
owner-specified feature checkout is retained. No worktree/branch creation or Git
publication is part of this task. This single record holds the plan and evidence.
Goal: independently quantify both legal unilateral gains of the existing average.
Architecture/stack: test-only Rust, unchanged Profile/BinaryStrategy and terminal
evaluator. Interfaces: `independent_quality(&Profile) -> KuhnQuality`, retaining
baseline, two complete responses/masks/candidate-value arrays, signed metrics and
evaluation count. `quality_assessment` uses the separate approved uncertainty.
Review focus: reversed P2 sign, incomplete/duplicate masks, opponent component
loss, unreachable-history tie handling, and uncertainty at threshold boundaries.

- [x] Add fixture assertions first; run a focused RED without the learned trajectory.
- [x] Implement the test-only oracle and signed metrics; run fixture GREEN.
- [x] Extend only the existing final-average trajectory check and preserve its
  original value assertion/checkpoints/ceiling. Run it once focused for metrics.
- [x] Run the established ordinary selection once, mandatory census included;
  format, Clippy, all-target compilation and Git checks. No ignored workloads.
- [x] Obtain one focused independent implementation/evidence review and address
  substantive findings. Update this record, PROJECT_STATUS and AUD-04 disposition.

Actual change scope: `tests/kuhn.rs`, `PROJECT_STATUS.md`,
`docs/plans/audit-remediation.md` and this record only. No production change,
dependency, CI change, genuine equity/generation/scaling, extra training trajectory,
Git publication or subsequent task. Actual results/review are recorded below.

## Execution ledger

Ruling: correct the counterexample's proposed P1 expectation from1 to55/54 —
the first fixture run exposed that checking/calling King earns19/18, beating an
opening bet. Independent rank arithmetic gives gains29/27,17/18, NashConv109/54,
exploitability109/108. This corrects a design-fixture arithmetic error, not the
audit's valid P2 example, solver, allowance or predeclared learned quality target.
The next run exposed the proposed tied P2 mask7 expectation: King also earns1
by checking. Lowest tied computed mask3 is correct; all unreachable B extensions
retain identical values. Cost if wrong: the fixture would misvalidate the oracle;
literal rank-derived values and selected rows are covered by focused review.

Actual TDD: initial oracle RED0/3 at the explicit unimplemented stub, zero terminal
evaluations. First fixture execution2 passed/1 failed (BR1 prediction), then an
interval-gate RED0/1 at its stub, zero evaluations. After implementation,3 passed/
1 failed (tied-mask prediction); counterexample-only recheck passed1/0. All three
oracle measurements completed131 evaluations in each of the two fixture runs;
the recheck added131. Existing evaluator numerical errors remain unchanged.
The interval gate pads comparisons outward by8*EPSILON for bounded |metric|<=4;
this covers comparison arithmetic conservatively without relaxing either threshold.

## Measured oracle and learned-policy evidence

Environment: existing Rust1.100.1 (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`),
`x86_64-pc-windows-msvc`, debug ordinary tests, LLVM23.1.5. No toolchain or
environment configuration changed. Production source and independent terminal
algebra are unchanged; all new mathematical code is private to `tests/kuhn.rs`.

Focused existing trajectory command, exit0 (1 passed/0 failed):

```text
cargo test --locked --test kuhn bounded_kuhn_trajectory_predeclared_checkpoints_and_value_criterion -- --exact --nocapture
```

| Metric (Kuhn net utility / initial hand) | Actual learned result | Absolute allowance |
| --- | ---: | ---: |
| Baseline v1 | -0.05554639582927179 | 1e-10 |
| Baseline v2 | 0.05554639582927179 | 1e-10 |
| BR1 | -0.054345107016824906 | 1e-10 |
| BR2 | 0.05898067964677403 | 1e-10 |
| Signed gain1 | 0.0012012888124468823 | 3e-10 |
| Signed gain2 | 0.0034342838175022428 | 3e-10 |
| NashConv | 0.004635572629949125 | 7e-10 |
| Exploitability | 0.0023177863149745626 | 4e-10 |

Original value error is0.000009159726283763936, below unchanged0.01.
Conservative gain upper bounds (including outward comparison pad) are
0.0012012891124486588 and0.0034342841175040192, both below0.02;
exploitability upper bound0.002317786714976339 is below0.01: **PASS**.
No gain is clamped. Baseline, all128 candidate profiles and both selected-response
readbacks conserve zero sum. The evaluator constructs P2 as negative P1; this
conservation check is not a second independent terminal evaluator.

Fixture results: equilibrium BRs=-0.05555555555555549,+0.055555555555555566;
signed gains9.020562075079397e-17,-1.3877787807814457e-17 (retained), PASS.
Counterexample BRs=1.0185185185185186,1.0, exploitability1.0092592592592593,
quality MISS despite value match. Uniform BRs=0.5,0.4166666666666666,
exploitability0.45833333333333326, quality MISS. All agree with independent
literal/rank-derived expectations under the declared allowances. The separate
interval test covers PASS, MISS and INCONCLUSIVE at both quality boundaries.

### Exact actual average identity

Timing=Average, completedT=10000, same cumulative trajectory/checkpoints.
Canonical keys and actual stored [action0,action1] pairs (round-trip decimals):

| Player/history | Own rank | Actual pair |
| --- | --- | --- |
| P1 Empty | J | [0.7922453071465055,0.2077546928534945] |
| P1 Empty | Q | [0.9996541666666666,0.0003458333333333334] |
| P1 Empty | K | [0.3874071644185106,0.6125928355814894] |
| P2 K | J | [0.6654552724682039,0.3345447275317961] |
| P2 K | Q | [0.9996227272727272,0.0003772727272727273] |
| P2 K | K | [5e-5,0.99995] |
| P2 B | J | [0.99995,5e-5] |
| P2 B | Q | [0.660715369632746,0.339284630367254] |
| P2 B | K | [5e-5,0.99995] |
| P1 Kb | J | [0.9999684441172773,3.1555882722795214e-5] |
| P1 Kb | Q | [0.44921282501350646,0.5507871749864937] |
| P1 Kb | K | [6.45315892325441e-5,0.9999354684107674] |

Selected responses: P1 mask20, P2 mask52 in the predeclared six-key orders.
P1 bets K only at Empty, calls Q only at Kb (its own K/Kb is unreachable after
opening Bet). P2 bets K only after Check and calls Q/K after an opening Bet.
All other response actions are action0. Each resulting profile retains the exact
original opponent rows. Readbacks equal selected measured values. Original
profile, solver (all local states/counts) and solver average readback remain equal.

## Final verification and disposition

The following focused selections all use `cargo test --locked --test kuhn`
with `-- --nocapture`: `aud03_` (stub RED0/3, then2/1, then3/1 as documented),
`aud03_quality_gate_` (stub RED0/1) and
`aud03_value_matching_counterexample_` (corrected focused GREEN1/0).
The full ordinary selection subsequently passed every fixture and the reused
trajectory, exit0: **329 passed /0 failed /6 intentionally ignored**,27 target
result blocks, including the2,598,960-hand exhaustive five-card census. Four new
tests account for the increase from325. Exact ordinary command:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source --bin payoff-generator -- --nocapture
```

Actual new oracle work, including failed fixture runs:12 profile measurements,
1,536 candidate-policy evaluations (768/player),12 baselines,24 selected readbacks
= **1,572 terminal-profile evaluations /9,432 ordered deals**. Breakdown: first
fixture run393, second393, counterexample recheck131, focused learned131,
ordinary524. Stub REDs and interval scalar checks use zero terminal evaluations.
These counts describe the added oracle, not unchanged preexisting suite work.
The existing cumulative10,000-step test executed once focused and once ordinary;
both produced the identical full12-row average identity and metrics above.
No new training trajectory/test was introduced and no ceiling was raised.

`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`,
`cargo check --all-targets --locked` and `git diff --check` passed, exit0.
Disposable local transcripts under ignored `target/pe-aud-03-*` retain REDs,
fixture runs, learned measurement and ordinary output; this repository record
retains substantive commands, values, identity and results for intended tracking.
Some redirected PowerShell logs annotate native compiler stderr; actual Cargo
exit codes and test summaries, including failures, are recorded above.
No new remote CI was triggered.

One fresh focused independent implementation/evidence review completed with
**0 Critical /0 Important /0 Minor unresolved findings**. The reviewer inspected
actual code, accepted contracts, literal mathematics, complete ordinary/learned
transcripts, identity and workload accounting; static exits were reviewed from
implementer evidence. The reviewer ran no tests/builds/hashes/workloads, made no
edits and did not delegate. Recommend scoped AUD-04 closure after explicit owner
acceptance; it is not yet marked owner-accepted. No genuine Hold'em, extra training
fixture, general dense verification, generation, scaling or production activation
occurred. Hold'em acceptance and all subsequent tasks remain separate.

Review correction: the remediation register's current next-action/owner-decision
list still requested already accepted generator/probability work and the already
approved Kuhn bound. It now requests PE-AUD-03 owner disposition and the remaining
separately scoped tasks. Historical PE-AUD-01 closeout remains unchanged.

Final Git inspection: starting HEAD and branch unchanged; empty index, three
modified tracked files (`tests/kuhn.rs`, `PROJECT_STATUS.md`,
`docs/plans/audit-remediation.md`) and this one new untracked record. Source,
dependencies, CI and historical reviews are unchanged. Existing LF/CRLF and
external user-ignore permission warnings were observed without configuration
changes. No stage, commit, push, merge or deploy occurred.
