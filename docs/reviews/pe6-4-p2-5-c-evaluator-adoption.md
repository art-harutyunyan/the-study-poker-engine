# PE6.4-P2.5-C — Direct evaluator adoption design

Date: 2026-12-11 (Asia/Yerevan). Owner: Arthur Harutyunyan.
**OWNER-APPROVED DESIGN — implementation authorized with explicit exceptions.**
Design preparation below is retained chronologically; section8 records approval,
the implementation plan and actual evidence. No genuine calculation is authorized.

## 1. Owner decision and verified baseline

The C request explicitly accepts and closes [B2](pe6-4-p2-5-b2-equity-performance.md)
after external independent review, CI #85 and twelve genuine calls with six exact
matching complete results, zero discrepancies and zero outstanding B2 findings.
The owner selects the validated direct evaluator for future exact-equity generation,
subject to successful scoped production integration. The subset evaluator remains
the independent reference. This authorizes C design preparation only.

Accepted B1 rank-only speedup 20.489677078× and B2 end-to-end aggregate
14.123631122× remain historical measurements at their actual source identities.
Neither experiment may rerun. Historical R2 findings remain **0 Critical /
2 Important /1 Minor open**; adoption does not resolve them.

Read-only preflight verified:

- Branch `feature/pe6-independent-verification`, clean including untracked files.
- HEAD `aab44154f5ae589abe31829c9bd133651da6a33c`, accepted B2 checkpoint.
- Accepted B1 `752366b2f5c8f1ab654d55c546a4630e4c94d3af` is an ancestor.
- B2 commit changed exactly its review document, evaluator.rs, direct_seven.rs,
  equity.rs and equity/evaluator_comparison.rs (five paths).
- [PR #9](https://github.com/art-harutyunyan/the-study-poker-engine/pull/9) is open,
  unmerged and points to this HEAD.
- [CI #85](https://github.com/art-harutyunyan/the-study-poker-engine/actions/runs/48793135994)
  is completed/success. Actual job logs, not just badges, were inspected:

| Existing job | Job ID | Actual ordinary result |
| --- | ---: | --- |
| Verify (windows-latest) | 150011177462 | 308 passed /0 failed /6 ignored |
| Verify (ubuntu-latest) | 150011178114 | 308 passed /0 failed /6 ignored |

Both logs show A correctness, census and B2 adapter passing, and B1/B2 experiments
ignored. Both jobs' formatting, Clippy and compilation steps succeeded. Reading
existing CI is not an operating-system investigation or a new CI invocation.

Text comparisons against accepted A `3e74decd47034274b780fc2dbddf7c3d2bd214fd`
confirmed the evaluator.rs region from category definitions through both public
algorithms unchanged, and the entire direct source unchanged except B2's approved
`pub(super)` → `pub(crate)` visibility change. No hash or evaluator ran.

## 2. Applicable contracts and actual call structure

Governing instructions: AGENTS.md and README; approved [PRD](../PRD/poker-engine-prd.md),
[architecture](../architecture/technical-architecture.md), [roadmap](../plans/implementation-roadmap.md),
[mathematics](../specifications/mathematical-specification.md) and ADRs
[0005](../decisions/ADR-0005-heads-up-push-fold-game.md),
[0006](../decisions/ADR-0006-vanilla-cfr-mathematical-contract.md),
[0007](../decisions/ADR-0007-solver-quality-acceptance.md),
[0008](../decisions/ADR-0008-genuine-payoff-source.md).
Relevant retained evidence: [PE2](pe2-final-acceptance.md),
[PE3](pe3-final-acceptance.md), [P2.1](pe6-4-p2-1-canonical-matchup-mapping.md),
[P2.2](pe6-4-p2-2-exact-outcome-representation.md),
[P2.3](pe6-4-p2-3-source-integrity.md), [R3](pe6-4-p2-4-r3-acceptance-assessment.md),
[P2.5](pe6-4-p2-5-generation-feasibility.md),
[A](pe6-4-p2-5-a-direct-seven-card-evaluator.md),
[B1](pe6-4-p2-5-b1-rank-performance.md) and B2. Their historical approval text
does not grant another workload. No approved mathematical body is edited.

| Actual source/caller | Starting behavior / integration consequence |
| --- | --- |
| evaluator.rs | Private direct_seven is cfg(test); test-only candidate re-export. Public evaluate_best always validates 5–7 cards then enumerates subsets; evaluate_five unchanged |
| direct_seven.rs | Checked `[Card;7]` → `Result<HandRank,EvalError>`, whole-array duplicates first. Its trailing `mod tests;` currently inherits enclosing test gating |
| equity.rs | Public exact_equity selects reference_hand → evaluate_best. Shared generic helpers own validation, enumeration, every-board checks, typed failures, counters and publication |
| equity/evaluator_comparison.rs | A's reference preflight branch and the ignored B2 reference calculation currently call public exact_equity; these must become explicitly reference-only |
| A tests / B1 rank_performance | Already call evaluate_best for reference and evaluate_seven for candidate directly; no dependency on equity default, no change required |
| Existing equity unit wrappers | board_outcome/run_boards explicitly select reference_hand; retain them and all existing fixtures |
| tests/equity_differential.rs | Fixed-board helper named production_outcome directly calls evaluate_best; it remains subset-reference coverage, not proof of the newly selected production path |
| tests/equity.rs | Public overlap tests (four calls), pre-cancelled and expired inputs (one each) reject before ranking and cover the production boundary |
| CLI, ranges, utility | Delegate to public exact_equity; inherit direct selection, with signatures, CLI policy, range bound and complete-result controls unchanged |
| tests/equity_supervised.rs | Historical source caller outside ordinary selection; no restoration, execution or edits |
| Ignored PE3 component test in equity.rs | Public exact preflight rejects before ranks; seven-card timing explicitly calls evaluate_best. Retain source/ignored status; no new timing or authorization |

lib.rs exposes existing modules only. Cargo.toml/lock retain edition 2024 and
sha2 =0.10.9; pinned Rust 1.100.1 and CI selection remain intact. No dependency,
public API, unsafe code, mode flag, runtime selector, fallback or retry is proposed.

## 3. Recommended minimal integration — five paths

**Recommended approach:** promote only the existing checked implementation's module
availability and statically select it through the existing shared kernel.
Changing public evaluate_best dispatch would broaden scope and weaken the obvious
reference boundary; a new runtime selector adds unnecessary hot-path complexity.
Neither alternative fits the requested integration.

Future implementation, subject to approval:

1. **src/evaluator.rs:** remove cfg(test) from private `mod direct_seven`; add
   crate-private `evaluate_seven_direct` re-export of its existing evaluate_seven.
   Retain the cfg(test) `evaluate_seven_candidate` alias so existing B2 calls keep
   their explicit identity. Both aliases refer to the same checked function.
2. **src/evaluator/direct_seven.rs:** add explicit cfg(test) to trailing `mod tests`;
   update the module comment to describe its scoped production use. No function
   body, rank construction, helper algorithm or visibility expansion changes.
3. **src/equity.rs:** public exact_equity calls
   `exact_equity_with(hero,villain,control,evaluate_seven_direct)` unconditionally.
   Gate reference_hand and evaluate_best import with cfg(test). Add one private
   cfg(test) `reference_equity` adapter delegating to exact_equity_with with
   reference_hand. Keep existing reference-only board_outcome/run_boards wrappers.
   Adjust documentation to identify the direct production path accurately.
4. **src/equity/evaluator_comparison.rs:** replace its two public-default reference
   calls (A preflight and ignored B2 reference branch) with reference_equity; update
   the preflight comment. Preserve candidate calls, all fixtures/assertions,
   evaluator-call counts, CASES, order, limits, historical IDs and ignored flags.
5. **This document:** chronological approval, concise implementation sequence,
   actual evidence, identities, review and final status.

All other files, including existing A/B1 tests, remain unchanged. The direct
function's exact argument/result types already satisfy the generic kernel contract;
the array fixes length at seven and duplicate rejection remains checked. Errors
retain source/board and never trigger reference fallback. The bodies of
exact_equity_with, board_outcome_with, run_boards_with, LegalBoards, EquityControl,
EquityResult and publish remain unchanged. All public type/signature contracts
and public evaluate_best/evaluate_five bodies remain unchanged.

## 4. Selection proof and independent verification

Selection is deliberately structural: independent source review must trace normal
non-test exact_equity → exact_equity_with → evaluate_seven_direct → the accepted
direct body. Normal library/CLI compilation must succeed with test descendants
excluded. Equal mathematical outputs alone cannot distinguish the algorithms.

The new reference_equity adapter must trace to unchanged reference_hand →
evaluate_best → evaluate_five subsets. Review both replaced B2 call sites; otherwise
activation would silently make its future reference calculation direct-versus-direct.
A/B1 direct calls remain unchanged and independent. All six ignored workloads
remain ignored; their availability is not renewed authorization. Historical B2
source hashes/results remain historical, not rewritten to match adoption.

No new fixed-board cases or selection instrumentation is needed: existing A
compares the exact adopted function against the subset reference; B2's 45 scenarios
exercise both through shared board/control/error helpers. Existing public integration
tests cover overlap/cancellation/deadline without ranks. Source review and explicit
non-test compilation establish production selection. No genuine smoke is required.

**Proposed workflow approval:** reuse these existing meaningful regressions in one
ordinary invocation, with no preliminary focused RED/GREEN invocation or new
corpus. This is an explicit integration-only exception to adding/running a new
failing test: mathematical behavior is unchanged, and a fabricated output difference
cannot prove selection. No mathematical algorithm is developed or corrected here.

## 5. Finite verification allocation — requires explicit approval

One local ordinary invocation, matching the unchanged existing CI/AGENTS selection:

```text
cargo test --locked --lib --test cards --test combos --test evaluator --test evaluator_census --test evaluator_differential --test equity --test equity_differential --test range_equity --bin equity-calculator --test equity_cli --test game --test utility --test chance --test information --test fixed_policy --test cfr --test kuhn --test hu_cfr --test hu_cfr_results --test policy_value --test best_response --test quality --test matchup_symmetry --test matchup_outcomes --test matchup_source
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo check --all-targets --locked
git diff --check
git status --short
```

One later existing two-job CI workflow attempt is proposed, conditional on separate
owner Git publication authority. No current stage/commit/push or CI change.
Expected unchanged test inventory is 308 passed /0 failed /6 ignored, not a new
result now. One whole-suite invocation locally and once in each of two CI jobs:

| Existing major workload | Per suite | Local + two conditional CI jobs |
| --- | ---: | ---: |
| A reference / direct attempts | 96,466 /96,306 | 289,398 /288,918 |
| A reference five-card charge | 2,022,202 | 6,066,606 |
| Mandatory five-card census | 2,598,960 | 7,796,880 |
| B2 adapter scenarios | 45 | 135 |
| Adapter reference / direct attempts | 29 /28 | 87 /84 |
| Adapter callbacks / reference-five charge | 59 /546 | 177 /1,638 |
| Existing inventory-only board iterations | 3,424,608 | 10,273,824 |
| Existing complete canonical catalogs | 2 | 6 |
| Symmetry target transformation ceiling | 2,356,384 | 7,069,152 |
| Source target transformation ceiling | 4,516,864 | 13,550,592 |

Other ordinary targets retain accepted per-suite fixtures, independent assertions,
tolerances and work/time/memory budgets, including supplied-payoff/CFR trajectories
and source-integrity hashes. No ignored selector, benchmark, genuine equity or
new solver workload. Ordinary CLI help/invalid-input tests retain existing scope.
Do not automatically repeat tests after a failure; additional evaluator work
requires explicit approval. Formatting/lint/compilation corrections may use the
ordinary necessary checks without artificial micro-budgets, but never silently
expand mathematical verification or genuine work.

### Owner decision needed: inventory-only traversal exception

Request §12 prohibits complete legal-board traversal in ordinary tests, while
§13 requires the existing full selection. That selection already contains two
unchanged equity inventory tests, each enumerating 1,712,304 boards with **zero
rank/equity evaluations**. These are not genuine exact-equity calls, but they are
complete traversals. They cannot be described as prefixes or silently exempted.

**PROPOSED:** explicitly permit only these two existing inventory tests within
the above one-local/two-conditional-CI allocation. No new full traversal test or
complete evaluated matchup. This preserves unchanged mandatory ordinary coverage
and CI parity. If declined, stop for revised verification scope before implementation;
do not edit, skip or weaken the tests or modify CI without a new owner decision.

## 6. Compilation, identity and future provenance

cargo check --all-targets --locked checks normal lib/CLI and test targets without
running them. Review its actual normal build availability, gated descendants and
call graph; ordinary integration binaries also link the non-test library. No extra
release build/list/benchmark is proposed. Source review covers semantic selection,
while compilation checks visibility/import/dead-code errors; neither alone proves
the other's property.

Before final evidence closure, compare protected bodies against accepted A/B2
through read-only Git/text comparison, allowing only the approved declarations,
gating, adapter/default changes and comments. Record the actual five-path diff.
After corrections/review, one final 13-file SHA256 snapshot (≤1MiB input) is
proposed: lib.rs, cards.rs, combos.rs, evaluator.rs, evaluator/direct_seven.rs,
equity.rs, equity/evaluator_comparison.rs, chance.rs, game.rs, matchup_symmetry.rs,
Cargo.toml, Cargo.lock, rust-toolchain.toml (src/ prefix for source paths).
No hashing during this design turn or runtime hashing. Ordinary source-integrity
test hashes retain their separate accepted per-suite budget.

The package is currently version 0.1.0; that alone does not identify the newly
selected production execution. B2's candidate/source claims cannot silently be
reused as generation provenance. Future P2.6 must bind the actual adopted evaluator
and generator identifiers/version/source checkpoint, immutable generation plan
and output identity; integrity validation alone does not attest genuine generation.
Do not alter the P2.3 wire schema, current source artifacts, package version or
historical experiment identifiers in C.

P2.6 still owns 47,008 fresh representatives, bounded workers, one durable journal
writer, admission/completion accounting, failure/recovery/resume authorization,
final assembly/validation and the SourceIdentity derivation adapter decision.
The historical R2 findings and proposed two-worker experiment remain separately
gated. No generator, journal, worker pool, scaling experiment or source adapter now.

## 7. Gates and review

Current authorization: only this focused design/document and fresh read-only
design review. Implementation approval must expressly cover the five-file scope,
one-shot ordinary workflow without a new RED invocation, the inventory-only
exception and local/conditional-CI allocation. After approval, prepare the concise
implementation plan here, apply selection/gating/explicit-reference changes,
run the approved checks and obtain fresh independent actual source/evidence review.
Zero genuine or benchmark calls throughout C. No production activation now.

Fresh independent design/builder review: **0 Critical /0 Important /0 Minor**.
Actual source, signatures, gating, both reference call sites, independence,
workload arithmetic, approval exceptions and future provenance were reviewed
read-only. Builder decisions needing owner approval are the explicit choices
above; no other material unanswered implementation questions. Reviewer performed
no edits, hashes or workloads. CI facts were verified directly by the parent;
the reviewer independently confirmed local Git/source facts without retrieving CI.

Final document/reference/encoding/Git checks: **passed**. Strict UTF-8 readback,
relative Markdown destinations, new-document whitespace and git diff --check
passed. Tracked source diff is empty; final Git status is only:

```text
?? docs/reviews/pe6-4-p2-5-c-evaluator-adoption.md
```

Branch/HEAD remain the verified baseline. Existing external Git ignore permission
warnings were reported; no configuration/environment investigation or change.
Only this document is created during design. No build, test, evaluator, inventory,
catalog, selector, hash, benchmark, genuine or solver workload; no dependency,
CI, environment, security, application or historical-body change; no Git publication.

**PE6.4-P2.5-C — DESIGN READY FOR OWNER APPROVAL** is the intended stopping point.

## 8. Owner approval and implementation plan

The owner explicitly replied **“Approve C design and these explicit exceptions”**,
authorizing the five-path integration, existing-regression workflow without a new
RED invocation, the two existing zero-rank inventory tests and finite allocation
above. No genuine/benchmark/scaling/generator work or Git publication is included.
The initial feature checkout remains at the verified baseline with only this
document untracked. Use this section as the inline progress ledger; the approved
single-document location and scope supersede extra planning/scratch files.

### Direct evaluator adoption implementation plan

Goal: select the unchanged checked direct evaluator in production exact_equity,
while preserving the subset reference and all public mathematical contracts.
Architecture: the existing private generic kernel has one static direct default;
test-only reference adapters explicitly select the subset algorithm.
Technology: existing Rust 1.100.1 /edition 2024, no dependency/configuration change.
Spec: sections1–7 above and the owner's C request/explicit approval.

One cohesive task, five approved paths; no new interfaces between independent
tasks. Global constraints are the unchanged algorithms/kernel/public APIs, test
gating, zero genuine work and no publication stated above.

Review focus: normal-build test leakage; public selection silently remaining
reference; B2 reference labels selecting direct; changed first-error/control
precedence; source identities mistaken for genuine generation attestation.
Source/call-path inspection and non-test compilation cover selection/isolation;
existing A/B2/equity regressions cover mathematical/errors/control boundaries;
final independent review checks provenance and scope. No extra runtime fixture.

- [x] Apply precisely the module gating, aliases, static selection and two
  explicit-reference call replacements described in section3. Expected: only
  those four source paths change; protected bodies remain text-identical.
- [x] Compare protected bodies/call sites to the accepted checkpoint, format,
  and run the section5 ordinary command once. Expected: unchanged inventory,
  308/0/6 with A/census/adapter coverage, no ignored workload executed.
- [x] Run required format, Clippy and all-target compilation checks. Expected:
  test and non-test library/CLI targets compile, no warnings/format errors.
- [x] Obtain fresh independent source/evidence review, resolve material findings
  within authorization, then record the final13-file source snapshot and final
  scope/Git/document checks. Expected: no unresolved material findings, actual
  identities and evidence retained, no genuine work or publication.

Plan self-review: scope/interfaces and all approval requirements reconcile;
no new design decision or verification allocation is introduced by these steps.

### Actual integration and ordinary verification

Applied all four approved source changes. Protected evaluator text comparisons passed against accepted B2; Git diff shows no shared-kernel body change. Initial formatting completed. The sole local ordinary invocation is now consumed; no automatic retry.

Actual command is the unchanged complete section5 selection. Retained stdout/stderr follows:

```text
   Compiling study-poker-engine v0.1.0 (C:\Arthur\Repos\Poker\the-study-poker-engine)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 17.20s
     Running unittests src\lib.rs (target\debug\build\study-poker-engine/c8482d30236a32b1\out\study_poker_engine-c8482d30236a32b1.exe)

running 79 tests
test equity::evaluator_comparison::complete_matchup_release ... ignored, B2 genuine twelve-call experiment: separate concrete Gate3 owner approval required
test equity::evaluator_comparison::select_representatives ... ignored, B2 approved prefix selector only; zero evaluator/equity calls
test cfr::tests::compensated_increment_retained_then_recovered ... ok
test cfr::tests::structural_count_boundary_is_checked_before_publication ... ok
test cfr::tests::average_accumulator_overflow_preserves_local_state ... ok
test cfr::tests::unretained_third_component_is_an_error_and_local_state_is_unchanged ... ok
test equity::tests::a_bounded_prefix_cannot_be_published_as_exact_equity ... ok
test equity::tests::bounded_cancellation_during_traversal_reports_only_completed_boards ... ok
test equity::tests::incomplete_totals_and_invalid_or_overflowing_counters_are_errors ... ok
test equity::tests::pe3_r4_component_costs ... ignored, PE3-R4 bounded release component measurement; select this exact entry only
test equity::tests::invalid_known_boards_preserve_evaluator_cause_and_failing_board ... ok
test equity::tests::evaluator_failure_stops_the_bounded_kernel ... ok
test equity::tests::publication_rechecks_cancellation_and_deadline_after_complete_validation ... ok
test equity::tests::record_orients_outcomes_and_rejects_overflow_without_mutation ... ok
test evaluator::direct_seven::tests::rank_performance::rank_only_release ... ignored, Separately authorized P2.5-B1 release rank-only performance experiment
test equity::evaluator_comparison::adapter_suite ... ok
test equity::tests::synthetic_complete_results_preserve_exact_half_ties_and_conservation ... ok
test equity::tests::known_boards_resolve_pairs_categories_kickers_and_board_only_ties ... ok
test game::tests::action_validation_exposes_invalid_state_as_original_error_and_stays_read_only ... ok
test game::tests::historical_pot_exhaustion_and_ledger_arithmetic_are_checked ... ok
test game::tests::financial_validation_rejects_wrong_allocation_even_when_total_chips_are_conserved ... ok
test game::tests::information_boundary_rejects_corrupted_public_state_with_typed_cause ... ok
test game::tests::financial_record_fields_and_recipients_must_match_the_actual_terminal_path ... ok
test game::tests::invalid_internal_states_cannot_transition_or_publish_terminal_accessors ... ok
test game::tests::live_invariants_reject_corrupt_balances_pot_and_wrong_phase_amounts ... ok
test game::tests::settlement_presence_and_cleared_live_funds_are_required ... ok
test game::tests::showdown_expectation_rejects_corrupted_state_before_equity ... ok
test game::tests::private_overflow_and_underflow_fixtures_fail_explicitly ... ok
test game::tests::synthetic_chance_and_settled_states_reject_every_action_without_mutation ... ok
test game::tests::synthetic_noninitial_phases_pass_structural_invariants_without_transitions ... ok
test game::tests::synthetic_response_rejects_wrong_actor_and_repeated_shove_without_mutation ... ok
test game::tests::terminal_utilities_are_absent_before_settlement_and_signed_only_after_it ... ok
test hu_cfr::solver::tests::actual_lost_increment_and_iteration_exhaustion_are_atomic ... ok
test hu_cfr::solver::tests::unsupported_next_policy_and_tiny_reach_fail_without_publication ... ok
test kuhn::solver::tests::inconsistent_counts_and_workload_ceiling_fail_without_publication ... ok
test kuhn::solver::tests::incremental_run_retains_completed_steps_and_never_publishes_failed_step ... ok
test kuhn::solver::tests::late_candidate_failure_preserves_every_published_information_set ... ok
test hu_cfr::solver::tests::late_candidate_and_count_failures_preserve_entire_solver ... ok
test kuhn::solver::tests::partial_average_is_not_filled_and_traversal_failure_is_atomic ... ok
test matchup_source::tests::framing_rejects_corruption_and_consumes_attempts_without_catalog ... ok
test matchup_source::tests::record_helper_preserves_math_and_identity_failures ... ok
test matchup_source::tests::primitive_independent_sha_and_framed_identity_vectors ... ok
test matchup_source::tests::record_context_retains_index_tuple_and_underlying_cause ... ok
test matchup_source::tests::resource_failures_preserve_usage_and_allocation_cause ... ok
test ranges::aggregation_tests::approved_single_synthetic_matchup_has_probability_one_and_identity_equity ... ok
test ranges::aggregation_tests::blockers_are_never_requested_and_canonical_permutations_are_bit_identical ... ok
test matchup_symmetry::tests::combo_indices_match_independent_accepted_enumeration_and_boundaries ... ok
test matchup_symmetry::tests::inconsistent_coverage_associations_fail_without_recounting ... ok
test ranges::aggregation_tests::compensated_aggregate_retains_small_positive_contributions ... ok
test ranges::aggregation_tests::entire_workload_budget_preflight_makes_zero_provider_calls_on_rejection ... ok
test ranges::aggregation_tests::failed_provider_preserves_typed_errors_and_never_returns_a_partial_aggregate ... ok
test ranges::aggregation_tests::independent_rational_averages_and_complements ... ok
test ranges::aggregation_tests::invalid_probabilities_and_aggregate_values_never_get_clamped ... ok
test ranges::aggregation_tests::invalid_final_aggregate_and_empty_publication_fail_closed ... ok
test ranges::aggregation_tests::invalid_pair_equities_and_underflowing_contributions_fail_closed ... ok
test ranges::tests::invalid_probability_states_fail_closed_without_clamping ... ok
test ranges::aggregation_tests::request_provider_errors_preserve_structured_causes_and_nested_sources ... ok
test ranges::tests::probability_sum_tolerance_is_fixed_and_not_widened_on_failure ... ok
test tests::test_runner_smoke ... ok
test utility::tests::all_equity_failures_remain_typed_and_are_never_retried ... ok
test utility::tests::analytic_distributions_and_fractional_chips ... ok
test utility::tests::applicability_and_overlap_reject_before_provider ... ok
test utility::tests::complete_utility_binding_retains_configuration_and_explicit_caller_matchup ... ok
test utility::tests::full_stack_domain_preserves_exact_numerators_and_unclamped_bounds ... ok
test utility::tests::historical_candidate_b_and_reverse_have_independent_rational_expectations ... ok
test utility::tests::malformed_and_incomplete_counts_publish_no_result ... ok
test utility::tests::successful_bounded_composition_preserves_orientation_control_and_state ... ok
test verification::best_response::tests::invalid_private_response_metadata_and_short_arithmetic_fail_closed ... ok
test verification::policy_value::tests::invalid_terminal_metadata_and_unsupported_short_arithmetic_fail_closed ... ok
test verification::quality::tests::scalar_fixtures_preserve_signed_values_and_reject_material_engineering_discrepancy ... ok
test verification::quality::tests::sealed_metadata_checks_distinguish_components_timing_and_actual_models ... ok
test verification::quality::tests::units_and_invalid_arithmetic_preserve_precision_loss_and_typed_failures ... ok
test ranges::aggregation_tests::request_cancellation_and_deadline_are_checked_before_and_after_provider ... ok
test verification::best_response::tests::private_comparison_seams_preserve_signed_negative_gains_and_require_association ... ok
test hu_cfr::solver::tests::equal_current_average_associations_preserve_distinct_timing ... ok
test equity::tests::scattered_exclusions_preserve_noncontiguous_ids_and_complete_inventory ... ok
test equity::tests::ace_pair_board_inventory_is_complete_legal_and_strictly_lexicographic ... ok
test hu_cfr::results::tests::snapshot_origin_is_carried_without_certifying_solver_history ... ok
test evaluator::direct_seven::tests::correctness_pass ... ok

test result: ok. 75 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 8.79s

     Running unittests src\bin\equity-calculator.rs (target\debug\build\study-poker-engine/2a1b97dba26eb9c1\out\equity_calculator-2a1b97dba26eb9c1.exe)

running 12 tests
test tests::genuine_debug_invocation_is_rejected_after_validation ... ok
test tests::accepts_exact_cards_and_json_with_canonical_engine_identity ... ok
test tests::engine_failures_publish_no_result_and_are_never_retried ... ok
test tests::help_must_be_requested_alone ... ok
test tests::help_and_validation_never_call_calculator_in_either_build_mode ... ok
test tests::human_percentages_round_only_at_the_four_decimal_display_boundary ... ok
test tests::human_output_distinguishes_win_percentage_from_half_tie_equity ... ok
test tests::json_is_one_numeric_object_with_canonical_cards_and_full_precision ... ok
test tests::rejects_duplicate_cards_within_either_hand_and_across_hands ... ok
test tests::every_canonical_card_is_safe_in_json_and_inputs_keep_their_display_order ... ok
test tests::rejects_invalid_cards_and_abstract_hand_categories_without_correction ... ok
test tests::rejects_wrong_arity_and_unknown_repeated_or_conflicting_options ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\best_response.rs (target\debug\build\study-poker-engine/16585fbc48d25723\out\best_response-16585fbc48d25723.exe)

running 10 tests
test complete_nonzero_supplied_prefixes_fail_atomically_with_consumed_work ... ok
test supplied_historical_payoff_is_oriented_and_not_limited_by_own_action ... ok
test supplied_rows_aggregate_hidden_hands_before_maximum_and_condition_posteriors ... ok
test supplied_errors_retain_work_and_exact_zero_complete_paths_do_not_scan_pairs ... ok
test supplied_identity_and_numerical_failures_preserve_original_and_consumption ... ok
test analytic_factoring_requires_only_the_fixed_opponent_to_be_group_uniform ... ok
test partition_responses_match_independent_terminal_values_and_individual_gains ... ok
test generated_average_responses_use_same_original_profile_without_training_side_effects ... ok
test constants_have_complete_legal_unilateral_responses ... ok
test numerical_boundaries_preserve_explicit_uncertainty_and_precision_loss ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.28s

     Running tests\cards.rs (target\debug\build\study-poker-engine/d82800f1c67f100d\out\cards-d82800f1c67f100d.exe)

running 20 tests
test duplicate_identity_is_independent_of_card_construction_path ... ok
test adjacent_duplicate_identifies_the_card_and_describes_the_error ... ok
test card_identity_is_copyable_equal_and_hashable_across_construction_paths ... ok
test deck_mask_is_independent_of_input_order ... ok
test duplicate_after_a_full_deck_is_rejected ... ok
test errors_describe_invalid_input_and_implement_standard_error ... ok
test every_card_round_trips_through_display_and_parse ... ok
test empty_deck_mask_has_no_members ... ok
test every_singleton_contains_exactly_its_card ... ok
test every_invalid_u8_id_is_rejected ... ok
test full_deck_contains_and_iterates_all_52_cards ... ok
test masks_are_unique_single_bits_covering_the_deck ... ok
test inventory_has_52_unique_cards_and_expected_rank_suit_multiplicities ... ok
test invalid_strings_report_typed_errors ... ok
test nonadjacent_duplicate_is_rejected ... ok
test rank_suit_and_text_follow_the_independent_id_formula ... ok
test exactly_the_approved_two_ascii_character_spellings_are_accepted ... ok
test specified_id_examples_match_both_construction_paths ... ok
test unsorted_cards_iterate_in_ascending_id_order_without_consuming_mask ... ok
test every_distinct_unordered_pair_has_exact_membership_and_ascending_iteration ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\cfr.rs (target\debug\build\study-poker-engine/c1669caa91a84a30\out\cfr-c1669caa91a84a30.exe)

running 13 tests
test independent_matching_table_and_scale_invariance ... ok
test own_reach_weighted_average_not_arithmetic_average ... ok
test asymmetric_values_regrets_and_weighted_zero ... ok
test failed_public_updates_preserve_all_state ... ok
test distinct_zero_reach_cases ... ok
test signed_cumulative_regrets_retain_history_and_cross_zero ... ok
test large_tiny_and_unrepresentable_positive_mass ... ok
test near_equal_values_use_value_scale_for_roundoff_budget ... ok
test tiny_positive_own_reach_and_internal_strategy_mass_are_preserved ... ok
test supplied_hu_analytic_snapshots_with_approved_budgets ... ok
test value_cancellation_subnormal_rescue_and_numerical_errors ... ok
test strategy_strict_scalars_and_external_complement ... ok
test two_updates_use_frozen_policy_and_publish_complete_candidates ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\chance.rs (target\debug\build\study-poker-engine/2ae7a178a9b14b1b\out\chance-2ae7a178a9b14b1b.exe)

running 13 tests
test ordered_deals_reject_overlap_and_preserve_canonical_position ... ok
test compensated_reduction_retains_many_small_positive_weights ... ok
test policies_reject_missing_duplicate_and_every_invalid_scalar_before_blockers ... ok
test class_masses_count_exact_combos_and_actual_card_removal ... ok
test complete_policy_preserves_every_identity_role_and_complement ... ok
test nonuniform_call_and_shove_distributions_exclude_blocked_and_zero_weights ... ok
test ace_only_calls_change_with_blockers ... ok
test uniform_law_and_bounded_enumeration_match_independent_counts ... ok
test tiny_positive_reach_is_not_structural_zero ... ok
test representable_mixed_tails_survive_and_unrepresentable_posterior_fails ... ok
test calling_zero_full_and_constant_policies_have_independent_mass ... ok
test shove_zero_full_mixed_and_blocked_only_reach_are_distinct ... ok
test uniform_subnormal_weights_preserve_reach_but_unrepresentable_reach_fails ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

     Running tests\combos.rs (target\debug\build\study-poker-engine/1d521169a2c93e25\out\combos-1d521169a2c93e25.exe)

running 14 tests
test every_card_occurs_in_exactly_51_combinations ... ok
test enumeration_matches_the_complete_independent_pair_set_in_order ... ok
test every_enumerated_mask_matches_independently_shifted_card_ids ... ok
test canonical_class_examples_parse_and_display_without_changes ... ok
test complete_class_inventory_has_exact_order_round_trips_and_identity ... ok
test every_duplicate_card_returns_a_descriptive_typed_error ... ok
test every_distinct_pair_has_order_independent_identity_and_hash ... ok
test malformed_class_labels_return_descriptive_typed_errors ... ok
test explicit_blocker_fixtures_are_symmetric_in_both_constructor_orders ... ok
test inverse_membership_is_an_exact_ordered_partition_with_all_multiplicities ... ok
test explicit_suit_fixtures_map_to_the_expected_class_in_both_orders ... ok
test named_fixture_is_canonical_in_both_argument_orders ... ok
test rank_spellings_accept_only_canonical_pair_and_nonpair_grammar ... ok
test every_hero_has_1225_compatible_opponents_using_an_independent_id_predicate ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s

     Running tests\equity.rs (target\debug\build\study-poker-engine/12fb2201c31e34b2\out\equity-12fb2201c31e34b2.exe)

running 4 tests
test expired_valid_pair_returns_no_result_or_processed_boards ... ok
test typed_errors_have_context_and_only_evaluator_failures_have_a_source ... ok
test overlaps_report_the_lowest_shared_card_in_both_orientations ... ok
test pre_cancelled_valid_pair_returns_no_result_or_processed_boards ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\equity_cli.rs (target\debug\build\study-poker-engine/fe81129543be0bc9\out\equity_cli-fe81129543be0bc9.exe)

running 3 tests
test actual_help_succeeds_on_stdout_without_calculation ... ok
test actual_debug_binary_rejects_a_valid_matchup ... ok
test actual_invalid_inputs_fail_on_stderr_with_empty_stdout ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s

     Running tests\equity_differential.rs (target\debug\build\study-poker-engine/3a326408992ae861\out\equity_differential-3a326408992ae861.exe)

running 9 tests
test direct_unranking_matches_an_independent_tiny_bitmask_inventory ... ok
test invalid_board_construction_is_rejected_at_the_boundary ... ok
test checked_combinatorics_counts_without_traversal_and_rejects_overflow ... ok
test invalid_showdowns_return_typed_errors_never_ties ... ok
test selector_rejects_duplicate_out_of_domain_and_over_budget_requests ... ok
test legal_deck_excludes_all_holes_and_unranks_first_last_and_carry_boards ... ok
test manually_reasoned_showdowns_cover_all_categories_kickers_and_ties ... ok
test suit_maps_are_explicit_bijections_preserving_ranks ... ok
test primary_lex_spread_v1_has_768_unique_legal_board_comparisons ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.02s

     Running tests\evaluator.rs (target\debug\build\study-poker-engine/ca83686e1cf9d16a\out\evaluator-ca83686e1cf9d16a.exe)

running 15 tests
test equivalent_rank_patterns_tie_under_global_suit_permutations ... ok
test best_evaluation_validates_length_first_and_all_cards_before_subsets ... ok
test all_nine_known_categories_are_identified ... ok
test duplicates_in_all_positions_return_typed_card_identity_and_diagnostic ... ok
test seven_card_and_difficult_fixtures_select_complete_known_ranks ... ok
test independent_bitmask_subsets_match_the_best_rank_and_exact_subset_counts ... ok
test best_of_five_preserves_all_categories_and_duplicate_errors ... ok
test seven_card_ties_ignore_unused_cards_and_later_kickers_break_ties ... ok
test every_category_specific_tiebreak_component_can_decide ... ok
test ace_wraparound_gaps_and_duplicate_ranks_are_not_straights ... ok
test every_category_beats_every_weaker_category ... ok
test straights_and_straight_flushes_have_all_ten_correct_high_cards ... ok
test six_card_fixtures_select_the_exact_known_best_five ... ok
test best_rank_is_independent_of_reversals_rotations_and_other_permutations ... ok
test all_120_input_permutations_preserve_each_category_rank ... ok

test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s

     Running tests\evaluator_census.rs (target\debug\build\study-poker-engine/bb73abda8fec383a\out\evaluator_census-bb73abda8fec383a.exe)

running 1 test
test exhaustive_five_card_category_census ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.51s

     Running tests\evaluator_differential.rs (target\debug\build\study-poker-engine/a689cf28f4a9dc4f\out\evaluator_differential-a689cf28f4a9dc4f.exe)

running 6 tests
test local_evaluator_performance ... ignored, local performance measurement; invoke explicitly in debug or release
test errors_preserve_duplicate_identity_lengths_and_precedence ... ok
test golden_five_card_keys_comparisons_and_suit_ties ... ok
test golden_best_five_keys_ties_and_noninitial_maxima ... ok
test twenty_thousand_distinct_five_card_hands_and_ordering_pairs ... ok
test two_thousand_each_six_and_seven_card_hands_and_four_thousand_pairs ... ok

test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.45s

     Running tests\fixed_policy.rs (target\debug\build\study-poker-engine/0c78d88b5134be29\out\fixed_policy-0c78d88b5134be29.exe)

running 17 tests
test constant_mixed_profile_is_analytic_factorization_not_full_deal_execution ... ok
test additional_sparse_profile_has_four_nonuniform_positive_pairs ... ok
test actual_sparse_whole_game_matches_independent_rational_and_requests_one_pair ... ok
test missing_payoffs_provider_errors_and_capacity_are_distinct_and_never_retried ... ok
test counterfactual_actions_are_not_suppressed_by_zero_own_action_probability ... ok
test invalid_payoff_role_context_config_and_identity_fail_without_fallback ... ok
test representable_subnormal_bb_mean_is_preserved_but_true_mean_loss_is_an_error ... ok
test hidden_deals_do_not_affect_actions_values_mixtures_or_requested_matchups ... ok
test retained_candidate_b_is_a_reference_payoff_not_a_forged_equity_result ... ok
test bb_break_even_and_nonuniform_posterior_use_sb_oriented_payoffs ... ok
test no_calls_has_undefined_called_quantities_and_no_payoff_requests ... ok
test unreachable_bb_returns_no_action_comparison_or_fabricated_call_value ... ok
test primary_sb_analytic_values_equities_mixtures_and_differences ... ok
test whole_game_fold_only_and_no_calls_use_no_payoffs_or_dense_traversal ... ok
test configuration_endpoints_fractional_expectations_and_indifference ... ok
test tiny_reach_required_product_underflow_and_exact_cancellation_are_distinct ... ok
test full_conditional_range_preserves_constant_payoff_endpoints_and_whole_game_limits ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests\game.rs (target\debug\build\study-poker-engine/1d9c37d1069305eb\out\game-1d9c37d1069305eb.exe)

running 14 tests
test configuration_failures_have_standard_error_context ... ok
test initial_action_validation_is_typed_read_only_and_does_not_apply_actions ... ok
test configuration_preserves_exact_inputs_and_maps_distinct_seats_to_positions ... ok
test initial_states_match_independent_post_blind_accounting_fixtures ... ok
test invalid_configuration_boundaries_return_specific_errors ... ok
test maximum_domain_and_near_stack_blinds_are_accepted_without_smaller_cap ... ok
test invalid_strategic_transitions_preserve_state_history_and_error_semantics ... ok
test phases_derive_the_exact_actor_and_strategic_action_table ... ok
test production_tree_matches_all_odd_chip_nonstandard_blind_literals ... ok
test seat_labels_do_not_determine_button_or_impose_an_order ... ok
test production_tree_matches_all_primary_literal_returns_awards_and_utilities ... ok
test history_descriptions_accept_only_approved_prefixes_and_phase_pairs ... ok
test showdown_rejects_early_folded_and_already_settled_states_without_history_changes ... ok
test minimum_maximum_and_bounded_small_configs_execute_the_complete_tree ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\hu_cfr.rs (target\debug\build\study-poker-engine/eb2c18bb80687e12\out\hu_cfr-eb2c18bb80687e12.exe)

running 14 tests
test explicit_task_limits_are_validated_and_counters_start_empty ... ok
test failed_general_iteration_preserves_solver_and_retains_provider_usage ... ok
test cumulative_request_capacity_and_invalid_payloads_fail_before_extra_callbacks ... ok
test hidden_opponent_changes_neither_identity_lookup_nor_distribution_values ... ok
test payoff_and_traversal_budget_failures_remain_typed_and_consumed ... ok
test action_policy_conversion_preserves_roles_and_rejects_tiny_mass_loss ... ok
test selected_forced_values_do_not_compute_unused_own_reach_products ... ok
test independent_pe4_paths_confirm_conditional_scaling_and_zero_sum_identities ... ok
test selected_historical_composition_and_forced_action_requirements ... ok
test canonical_bijection_complete_profiles_and_strict_configuration_identity ... ok
test all_2652_sets_match_zero_and_three_step_negative_reference_through_global_solver ... ok
test bounded_analytic_100_iteration_reference_trajectory ... ok
test analytic_models_validate_inputs_blockers_endpoints_and_profile_capability ... ok
test actual_general_complete_constant_nonconstant_and_zero_coefficient_paths ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.89s

     Running tests\hu_cfr_results.rs (target\debug\build\study-poker-engine/3c51bd45b0877ef7\out\hu_cfr_results-3c51bd45b0877ef7.exe)

running 7 tests
test checked_units_preserve_chips_and_explicit_subnormal_precision_loss ... ok
test conditional_conversion_has_no_reach_cutoff_and_no_certified_ranking ... ok
test initial_result_is_complete_research_only_and_read_only ... ok
test changed_models_and_unrelated_budgets_never_certify_lifetime_history ... ok
test zero_reference_values_belong_to_uniform_used_profile_not_current ... ok
test equal_profiles_can_share_values_but_foreign_identity_and_duplicates_fail ... ok
test negative_reference_timing_zero_reach_and_mismatch_regressions ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.60s

     Running tests\information.rs (target\debug\build\study-poker-engine/aaddcbec2f860095\out\information-aaddcbec2f860095.exe)

running 6 tests
test wrong_actor_and_nondecision_states_have_no_observation_or_key ... ok
test keys_use_canonical_cards_and_value_identity_not_addresses_or_hidden_deals ... ok
test initial_and_response_observations_expose_only_legitimate_public_values ... ok
test conditional_error_preserves_original_typed_cause ... ok
test observed_shove_and_call_wrappers_require_correct_legitimate_decision_and_role ... ok
test hidden_opponent_changes_do_not_affect_either_players_information_or_distributions ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

     Running tests\kuhn.rs (target\debug\build\study-poker-engine/9e23aeaa918206db\out\kuhn-9e23aeaa918206db.exe)

running 10 tests
test complete_independent_uniform_counterfactual_reference_table ... ok
test direct_terminal_algebra_matches_equilibrium_family_per_deal_and_values ... ok
test distinct_own_and_opponent_reach_zero_actions_and_hidden_aggregation ... ok
test complete_profiles_reject_missing_and_duplicate_keys_and_preserve_lookup ... ok
test all_thirty_terminal_accounts_and_hidden_opponent_noninterference ... ok
test direct_evaluator_rejects_lost_positive_products_with_original_typed_cause ... ok
test exact_chance_and_twelve_legitimate_information_sets ... ok
test literal_complete_tree_and_every_illegal_transition ... ok
test simultaneous_first_and_second_iterations_match_independent_literal_tables ... ok
test bounded_kuhn_trajectory_predeclared_checkpoints_and_value_criterion ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s

     Running tests\matchup_outcomes.rs (target\debug\build\study-poker-engine/865b43d30fcc35b7\out\matchup_outcomes-865b43d30fcc35b7.exe)

running 8 tests
test counts_reject_invalid_and_overflowing_inputs_before_publication ... ok
test valid_counts_reconstruct_losses_and_preserve_exact_equity_conservation ... ok
test historical_candidate_b_reconstructs_original_equivalent_and_reverse ... ok
test synthetic_utilities_cover_minimum_odd_and_maximum_configs_without_clamping ... ok
test historical_utility_scaling_and_reversal_retain_exact_signed_rationals ... ok
test records_reject_wrong_identity_and_asymmetric_self_reversal ... ok
test symmetric_synthetic_record_has_zero_utility_without_inventing_ties ... ok
test all_global_suit_images_reconstruct_the_same_historical_counts ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\matchup_source.rs (target\debug\build\study-poker-engine/3b12ec2a61580e14\out\matchup_source-3b12ec2a61580e14.exe)

running 3 tests
test primitive_claims_reject_noncanonical_text ... ok
test primitive_literal_header_and_manifest_have_no_native_layout ... ok
test complete_synthetic_source_integrity_coverage_corruption_and_ownership ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.35s

     Running tests\matchup_symmetry.rs (target\debug\build\study-poker-engine/eba68d011eae5c62\out\matchup_symmetry-eba68d011eae5c62.exe)

running 8 tests
test canonical_fixtures_preserve_requested_orientation_and_self_reversal ... ok
test catalog_failures_keep_partial_consumption_without_partial_catalogs ... ok
test complete_catalog_matches_independent_burnside_and_rank_pattern_counts ... ok
test every_orbit_member_has_one_identity_and_global_images_keep_orientation ... ok
test global_transforms_preserve_ranks_and_restore_every_card_and_deal ... ok
test incomplete_orbits_return_only_errors_and_keep_consumed_work ... ok
test structural_limits_fail_closed_and_keep_consumption ... ok
test suit_group_contains_exactly_twenty_four_unique_bijections ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.73s

     Running tests\policy_value.rs (target\debug\build\study-poker-engine/227eb4608de86f40\out\policy_value-227eb4608de86f40.exe)

running 8 tests
test sparse_new_branch_diagnostics_preserve_legacy_subnormal_result_behavior ... ok
test sparse_failures_preserve_typed_causes_and_consumed_work ... ok
test sparse_tiny_positive_products_fail_instead_of_skipping_reached_calls ... ok
test sparse_historical_blockers_and_zero_coefficients_use_actual_pe4_path ... ok
test generated_average_trajectory_uses_exact_profile_and_actual_common_model ... ok
test nonconstant_actual_pe4_path_agrees_with_independent_count_algebra ... ok
test independent_constant_branch_algebra_and_frozen_research_identity ... ok
test numeric_boundaries_and_analytic_capacity_remain_explicit ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.97s

     Running tests\quality.rs (target\debug\build\study-poker-engine/929aa119999b8a75\out\quality-929aa119999b8a75.exe)

running 1 test
test actual_reference_metrics_compose_matching_evidence_and_reject_mismatches ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.44s

     Running tests\range_equity.rs (target\debug\build\study-poker-engine/9c3d609a8c93e4d6\out\range_equity-9c3d609a8c93e4d6.exe)

running 16 tests
test genuine_public_range_equity_matches_independent_candidate_b ... ignored, genuine full preflop equity: separate PE3-R3 owner execution authorization required
test invalid_source_weights_fail_even_when_the_hand_would_be_blocked ... ok
test empty_and_zero_or_fully_blocked_ranges_return_typed_errors ... ok
test blockers_are_removed_before_normalization_and_source_bits_are_unchanged ... ok
test duplicate_identity_is_rejected_including_reversal_zero_and_blocked_rows ... ok
test public_conditioning_failures_preserve_original_error_chain ... ok
test permutations_and_repeated_conditioning_are_bit_identical ... ok
test scaling_handles_overflowing_raw_sums_tiny_weights_and_common_rescaling ... ok
test public_execution_preflight_rejects_whole_workload_without_board_evaluation ... ok
test typed_error_display_is_descriptive_and_has_no_underlying_source ... ok
test complete_inventory_matches_independent_card_removal_counts ... ok
test underflow_during_scaling_or_normalizing_is_rejected_without_losing_mass ... ok
test compensated_normalization_retains_small_contributions_in_a_large_inventory ... ok
test validation_precedence_is_canonical_and_permutation_independent ... ok
test unnormalized_two_three_five_weights_have_rational_probabilities ... ok
test widely_separated_representable_probabilities_are_retained ... ok

test result: ok. 15 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\utility.rs (target\debug\build\study-poker-engine/e41badfb8fd59e58\out\utility-e41badfb8fd59e58.exe)

running 3 tests
test actual_equity_api_propagates_pre_cancelled_and_expired_controls_without_enumeration ... ok
test overlapping_hands_reject_before_cancelled_calculation ... ok
test all_inapplicable_phases_reject_without_state_changes ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

Ordinary command exit=0. This invocation consumed the sole local ordinary allocation; no automatic repeat.

### Verification results and actual selection proof

The sole local ordinary command returned0: **308 passed /0 failed /6 ignored**
across26 target result blocks. Library75/0/4, remaining targets233/0/2. Retained
stdout/stderr above includes A correctness, B2 adapter and exhaustive census
passing. Every existing mandatory target ran; no ignored workload executed.
The test inventory and accepted assertions/tolerances/corpora remain unchanged.
No failed invocation, repeat or new focused RED/GREEN run occurred.

Actual static checks, each one invocation:

- cargo fmt --all -- --check: exit0.
- cargo clippy --all-targets --locked -- -D warnings: exit0, no warnings.
- cargo check --all-targets --locked: exit0; normal non-test library and CLI,
  plus test targets, compile with the new private module boundary.

Production source now traces exact_equity → exact_equity_with with the static
function item evaluate_seven_direct → direct_seven::evaluate_seven. The latter's
checked seven-card body is the accepted implementation, not a new wrapper or
unchecked fast path. Its tests subtree has explicit cfg(test); A/B1/B2 modules
cannot be included through this subtree in normal builds. No new public API.

Reference verification traces reference_equity → exact_equity_with with
reference_hand → unchanged public evaluate_best → unchanged evaluate_five subsets.
Both B2 reference call sites use that explicit adapter. Candidate call sites use
the alias of the same direct function selected in production. B2's45 scenarios,
29 reference/28 direct attempts,59 callbacks and546 reference-five charges retain
their original assertions. Public overlap/cancel/deadline integration tests run
against the non-test library; fixed-board tests compare both genuine algorithms.
Structural inspection/independent review and normal compilation prove selection;
equal outputs alone are not presented as proof of which algorithm was selected.

Only the authorized local ordinary allocation was consumed: A96,466 reference /
96,306 direct attempts and2,022,202 reference-five charge; census2,598,960 hands;
adapter45 scenarios; existing two zero-rank inventory tests3,424,608 iterations;
existing two catalog tests once each and other unchanged accepted ordinary work.
The proposed future two existing CI jobs are unused, conditional on separate
owner publication permission. CI #85 remains accepted B2 baseline evidence,
not post-adoption CI. No new benchmark or performance measurement is claimed;
14.123631122x remains the historical accepted B2 result.

Protected reference/direct algorithm text comparisons passed against accepted B2,
allowing only the approved module/test gating and comment changes. Complete source
diff leaves shared kernel, LegalBoards, controls, errors, checked counts, invariants
and publication bodies untouched. Existing A/B1 tests, CASES, limits, historical
identifiers, ignored semantics and all public evaluate_best/evaluate_five behavior
are preserved. No fallback, retry, new dependency, configuration or unsafe code.

Fresh independent actual source review currently reports0 Critical /0 Important
/0 Minor; final evidence readback and source snapshot follow. No genuine calculation,
CLI smoke, benchmark, selector, scaling, generator or new solver workload ran.

### Actual integration source identity

Final manual C source snapshot: exactly13 SHA256 operations, 144561 input bytes, within1MiB. Existing ordinary source-integrity fixture hashing has its separate accepted per-suite allocation. No runtime/manual repeat hashes. Snapshot binds accepted B2 HEADaab44154f5ae589abe31829c9bd133651da6a33c plus the reviewed four-source diff; this document is evidence, not a digest input. No source edit after snapshot.

| Path | Bytes | SHA256 |
| --- | ---: | --- |
| src/lib.rs | 494 | ab177cc8c661cbd3fc9373ae6677b78b883a4581e8499c3fb06aee1ca2304fa4 |
| src/cards.rs | 5525 | 31811c7d85ad6c8667a783aeb5e2fa152cc62b9b155fbbe5e3baf9b2add409a4 |
| src/combos.rs | 6600 | 187e676541337ab22c39a5f088493469c2a8d3ef4465cc1478ac09b66e9aac91 |
| src/evaluator.rs | 5090 | 86b4752d7723ec44ba360f2e2362831de5e53382cadb18d9f59fdf0b65075aa2 |
| src/evaluator/direct_seven.rs | 4200 | 3de00a9452193756bcd9d2dd8a2883adb23723ad62dd2c2bcbee23240843a09c |
| src/equity.rs | 29327 | 5bcb7e69525952c200f599efe3231d2b44842c67bd74b3cdadfce0bf99eca47a |
| src/equity/evaluator_comparison.rs | 27068 | 49a25336423d5596b6dd0c1fc5345911ea9e4c428e947de2f2d51a93a09b9513 |
| src/chance.rs | 11755 | db5bfc74f610ee90632fc6db32300eb55489bcf1147fcfe919d82addef895aff |
| src/game.rs | 27726 | 86bbb43e1fb65c42b53cfab9b151a60fdb6ce4a589ff78d27dd9a3db25f3c0e4 |
| src/matchup_symmetry.rs | 24049 | e973b954022b03c3128cb77c3bc2fbb7208533152327c83ff0c6e4128ec08da4 |
| Cargo.toml | 235 | 2425a60e91b2656efdfb5bcd7f456041e2a630911c64ad4a53e10f4c56c6d575 |
| Cargo.lock | 2401 | db9af686d3bbfcf4879a85cf10290b743d845e9543f068bbcdb8762678c15891 |
| rust-toolchain.toml | 91 | db1a5027d0c84e1949736f7495c0faf97adf182397ae425987fe2645965b255d |

The current uncommitted integration identity differs from historical B2. Future generator/evaluator claims must bind actual adopted source/build identities after their own approval; package0.1.0 or old candidate labels alone cannot attest this execution. No source artifact, schema or version claim was changed.

### Independent review and final closure

Fresh independent implementation/evidence review: **0 Critical /0 Important /
0 Minor**, no unresolved or deferred findings. The reviewer inspected the actual
four-source diff/call graph and retained evidence, independently summed the26
ordinary result blocks to308/0/6, confirmed non-test direct selection, test
isolation, protected algorithm/kernel/public contracts, A/B1/B2 independence and
final13-file/144,561-byte source snapshot scope. No reviewer hashes, builds,
tests, evaluator work, edits or external changes occurred.

Final changed paths:

```text
 M src/equity.rs
 M src/equity/evaluator_comparison.rs
 M src/evaluator.rs
 M src/evaluator/direct_seven.rs
?? docs/reviews/pe6-4-p2-5-c-evaluator-adoption.md
```

Tracked source diff is14 additions/2 deletions in equity.rs,3 replacements in
comparison.rs,2 additions/1 deletion in evaluator.rs and2 additions/1 deletion
in direct_seven.rs. No additional source/test files changed. Strict UTF-8,
relative-reference, document-whitespace and git diff --check readback passed.
Branch remains feature/pe6-independent-verification; HEAD remains accepted B2
checkpoint aab44154f5ae589abe31829c9bd133651da6a33c. Git's existing external
ignore permission and LF/CRLF warnings were reported; no configuration/environment
investigation or change was made.

The direct evaluator is now selected by production exact_equity in the local
implementation. Both accepted evaluator bodies and public evaluate_best/five
remain unchanged. Exact-equity signature, legal boards, every-board controls,
typed errors, checked counters and complete-only publication remain unchanged.
The explicit reference adapter prevents direct-versus-direct B2 comparisons.

Local verification is complete: one ordinary308/0/6, one formatting check,
one Clippy check and one all-target compilation check, all exit0. One final
manual13-file snapshot consumed. No automatic ordinary rerun is authorized.
The proposed two existing CI jobs remain unused and conditional on separate
owner publication permission. CI #85 is accepted B2 baseline, not a new adoption
CI result; owner acceptance is still pending.

No genuine exact-equity call, CLI smoke, B1/B2 benchmark, ignored selector,
parallel scaling, generator, journal, source adapter or new solver work ran.
The authorized two existing inventory tests performed zero ranking; mandatory
ordinary catalogs/census/A corpus used only this fresh approved allocation.
No new performance measurement is claimed; B1/B2 results retain their historical
source identities. No staging, commit, push, merge, deployment, PokerCoachApp,
dependency, toolchain, CI, security or environment change.

Future P2.6 generation/scaling, source-provenance binding and historical R2
operational obligations retain their separate approval gates. This integration
neither creates/certifies a complete genuine source nor authorizes a subsequent
phase. Next action is external review/owner acceptance; Git publication remains
owner-controlled.

**PE6.4-P2.5-C — READY FOR INDEPENDENT REVIEW**
