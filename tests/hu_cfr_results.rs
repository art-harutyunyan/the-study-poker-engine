use study_poker_engine::cfr::AverageStrategy;
use study_poker_engine::game::{Action, GameConfig, Position, SeatId};
use study_poker_engine::hu_cfr::results::*;
use study_poker_engine::hu_cfr::{
    Budget, HuSolver, Limits, ReferenceModel, SETS, Workload, evaluate_reference,
};

fn config() -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
}

fn near(actual: f64, expected: f64) {
    near_scaled(actual, expected, 1000.0);
}
fn near_scaled(actual: f64, expected: f64, scale: f64) {
    // <=64 rounded operations/conversions for these well-scaled literal fixtures.
    let u = f64::EPSILON / 2.0;
    let bound = 64.0 * u / (1.0 - 64.0 * u) * scale;
    assert!(
        (actual - expected).abs() <= bound,
        "{actual} != {expected}; bound={bound}"
    );
}
fn available(values: ConditionalValues) -> ConditionalActionValues {
    match values {
        ConditionalValues::Available(v) => v,
        other => panic!("{other:?}"),
    }
}
#[test]
fn zero_reference_values_belong_to_uniform_used_profile_not_current() {
    let mut solver = HuSolver::new(config());
    let mut work = budget();
    let snapshot = solver
        .step_reference(&ReferenceModel::constant(config(), 0.0).unwrap(), &mut work)
        .unwrap();
    let before = solver.clone();
    let usage = work.used();
    let result = ResearchResult::extract(
        &solver,
        &[
            EvaluationInput::new(ProfileTarget::LastUsed, &snapshot),
            EvaluationInput::new(ProfileTarget::Average, &snapshot),
        ],
        DeclaredSource::SyntheticReference("U=0".into()),
        Some(&work),
    )
    .unwrap();
    assert_eq!(solver, before);
    assert_eq!(work.used(), usage);
    let evaluation = result.evaluation(ProfileTarget::LastUsed).unwrap();
    assert_eq!(
        evaluation.relationship(),
        ProfileRelationship::LastUsedIteration(1)
    );
    assert_eq!(evaluation.profile(), snapshot.used_profile());
    assert_eq!(
        evaluation.origin(),
        study_poker_engine::hu_cfr::InputOrigin::Reference
    );
    near(evaluation.whole_chips()[0], 0.0);
    for (i, row) in result.rows().iter().enumerate() {
        assert_eq!(row.current().probabilities(), [0.0, 1.0]);
        assert_eq!(
            row.average(),
            AverageStrategy::Defined(study_poker_engine::cfr::BinaryStrategy::uniform())
        );
        let ev = evaluation.row(row.key()).unwrap();
        near_scaled(
            ev.counterfactual_reach(),
            if i < 1326 { 1.0 / 1326.0 } else { 0.5 / 1326.0 },
            1.0 / 1326.0,
        );
        near_scaled(ev.opponent_action_mass(), 0.5, 1.0);
        let c = available(ev.conditional());
        let expected = if i < 1326 {
            [-50.0, 50.0]
        } else {
            [-100.0, 0.0]
        };
        for (a, b) in c.chips().into_iter().zip(expected) {
            near(a, b);
        }
        let rho = if i < 1326 { 1.0 / 1326.0 } else { 0.5 / 1326.0 };
        for (q, expected) in ev.q().into_iter().zip(expected) {
            near_scaled(q, expected * rho, 1000.0 * rho);
        }
        near(c.primary_minus_fold(), 100.0);
        near(ev.value(), (ev.q()[0] + ev.q()[1]) * 0.5);
        assert_eq!(
            result
                .conditional(ProfileTarget::Current, row.key())
                .unwrap(),
            ConditionalValues::EvaluationUnavailable
        );
    }
    assert!(matches!(
        ResearchResult::extract(
            &solver,
            &[EvaluationInput::new(ProfileTarget::Current, &snapshot)],
            DeclaredSource::Unspecified,
            None
        ),
        Err(ResultError::Identity)
    ));
    assert_eq!(work.used().reference_terms, 2652);
    assert_eq!(work.used().pairs, 0);
    assert_eq!(work.used().requests, 0);
}

#[test]
fn negative_reference_timing_zero_reach_and_mismatch_regressions() {
    let mut solver = HuSolver::new(config());
    let mut work = budget();
    let model = ReferenceModel::constant(config(), -200.0).unwrap();
    let first = solver.step_reference(&model, &mut work).unwrap();
    let r = ResearchResult::extract(
        &solver,
        &[EvaluationInput::new(ProfileTarget::LastUsed, &first)],
        DeclaredSource::Unspecified,
        None,
    )
    .unwrap();
    near(
        r.evaluation(ProfileTarget::LastUsed).unwrap().whole_chips()[0],
        -50.0,
    );
    for (i, row) in r.rows().iter().enumerate() {
        let c = available(r.conditional(ProfileTarget::LastUsed, row.key()).unwrap());
        let expected = if i < 1326 {
            [-50.0, -50.0]
        } else {
            [-100.0, 200.0]
        };
        for (a, b) in c.chips().into_iter().zip(expected) {
            near(a, b);
        }
        near(c.primary_minus_fold(), if i < 1326 { 0.0 } else { 300.0 });
    }
    let second = solver.step_reference(&model, &mut work).unwrap();
    let average = solver.average_profile().unwrap().unwrap();
    let avg_snapshot = evaluate_reference(&average, &model, &mut work).unwrap();
    let result = ResearchResult::extract(
        &solver,
        &[
            EvaluationInput::new(ProfileTarget::LastUsed, &second),
            EvaluationInput::new(ProfileTarget::Average, &avg_snapshot),
        ],
        DeclaredSource::Unspecified,
        Some(&work),
    )
    .unwrap();
    near(
        result
            .evaluation(ProfileTarget::LastUsed)
            .unwrap()
            .whole_chips()[0],
        -125.0,
    );
    near(
        result
            .evaluation(ProfileTarget::Average)
            .unwrap()
            .whole_chips()[0],
        -87.5,
    );
    assert_eq!(
        result
            .evaluation(ProfileTarget::Average)
            .unwrap()
            .whole_chips()[1],
        -result
            .evaluation(ProfileTarget::Average)
            .unwrap()
            .whole_chips()[0]
    );
    for (i, row) in result.rows().iter().enumerate() {
        assert_eq!(
            row.current().probabilities(),
            if i < 1326 { [1.0, 0.0] } else { [0.0, 1.0] }
        );
        let AverageStrategy::Defined(p) = row.average() else {
            panic!()
        };
        assert_eq!(
            p.probabilities(),
            if i < 1326 { [0.5, 0.5] } else { [0.25, 0.75] }
        );
    }
    for (target, snapshot) in [
        (ProfileTarget::Current, &second),
        (ProfileTarget::Average, &second),
        (ProfileTarget::LastUsed, &first),
    ] {
        assert!(matches!(
            ResearchResult::extract(
                &solver,
                &[EvaluationInput::new(target, snapshot)],
                DeclaredSource::Unspecified,
                None
            ),
            Err(ResultError::Identity)
        ));
    }
    let third = solver.step_reference(&model, &mut work).unwrap();
    let before = solver.clone();
    let used = work.used();
    let result = ResearchResult::extract(
        &solver,
        &[
            EvaluationInput::new(ProfileTarget::LastUsed, &third),
            EvaluationInput::new(ProfileTarget::Current, &third),
        ],
        DeclaredSource::Unspecified,
        Some(&work),
    )
    .unwrap();
    assert_eq!(solver, before);
    assert_eq!(work.used(), used);
    for (i, row) in result.rows().iter().enumerate() {
        let ev = result
            .evaluation(ProfileTarget::LastUsed)
            .unwrap()
            .row(row.key())
            .unwrap();
        assert_eq!(row.average_denominator(), 3.0);
        assert_eq!(row.completed_updates(), 3);
        if i >= 1326 {
            assert_eq!(ev.opponent_action_mass(), 0.0);
            assert_eq!(ev.counterfactual_reach(), 0.0);
            assert_eq!(ev.q(), [0.0, 0.0]);
            assert_eq!(ev.conditional(), ConditionalValues::Unreachable);
            assert_eq!(row.current().probabilities(), [0.0, 1.0]);
            let AverageStrategy::Defined(p) = row.average() else {
                panic!()
            };
            near_scaled(p.probabilities()[0], 1.0 / 6.0, 1.0);
            near_scaled(p.probabilities()[1], 5.0 / 6.0, 1.0);
            near(row.cumulative_regrets()[0], -225.0 / 1326.0);
            near(row.cumulative_regrets()[1], 75.0 / 1326.0);
        } else {
            let c = available(ev.conditional());
            near(c.chips()[0], -50.0);
            near(c.chips()[1], -200.0);
            near_scaled(ev.counterfactual_reach(), 1.0 / 1326.0, 1.0 / 1326.0);
        }
    }
    assert_eq!(work.used().reference_terms, 4 * 2652);
    assert_eq!(work.used().pairs, 0);
    assert_eq!(work.used().requests, 0);
}
fn budget() -> Budget {
    Budget::new(Limits {
        iterations: 10,
        pairs: 0,
        requests: 0,
        reference_terms: 79_560,
    })
    .unwrap()
}
#[test]
fn initial_result_is_complete_research_only_and_read_only() {
    let solver = HuSolver::new(config());
    let before = solver.clone();
    let budget = budget();
    let result =
        ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, Some(&budget)).unwrap();
    assert_eq!(solver, before);
    assert_eq!(budget.used(), Workload::default());
    assert_eq!(
        result.classification(),
        ResearchClassification::ResearchOnly
    );
    assert_eq!(result.config(), config());
    assert_eq!(result.completed_iterations(), 0);
    assert_eq!(result.model(), ResearchModel::HuEqualStackChipEvPushFoldV1);
    assert_eq!(
        result.algorithm(),
        SolverAlgorithm::SignedVanillaCfrSimultaneousOwnReachUnitWeightsV1
    );
    assert_eq!(result.rows().len(), SETS);
    assert_eq!(result.current_profile(), &solver.current_profile());
    assert_eq!(result.average_profile(), None);
    assert_eq!(result.last_used_profile(), None);
    assert_eq!(result.budget_counters(), Some(Workload::default()));
    assert_eq!(result.run_history(), RunHistory::Unverified);
    assert_eq!(
        result.complete_run_counters(),
        CompleteRunCounters::Unavailable
    );
    for (i, row) in result.rows().iter().enumerate() {
        assert_eq!(row.key(), &solver.index().keys()[i]);
        assert_eq!(row.key().config(), config());
        assert_eq!(row.key().own_hand(), solver.index().hands()[i % 1326]);
        assert_eq!(
            row.key().position(),
            if i < 1326 {
                Position::SmallBlindButton
            } else {
                Position::BigBlind
            }
        );
        assert_eq!(row.key().history().len(), usize::from(i >= 1326));
        if i >= 1326 {
            assert_eq!(row.key().history()[0].action(), Action::Shove);
            assert_eq!(
                row.key().history()[0].actor(),
                config().seat(Position::SmallBlindButton)
            );
        }
        assert_eq!(row.current().probabilities(), [0.5, 0.5]);
        assert_eq!(row.average(), AverageStrategy::UndefinedAverage);
        assert_eq!(row.cumulative_regrets(), [0.0; 2]);
        assert_eq!(row.average_numerator(), [0.0; 2]);
        assert_eq!(row.average_denominator(), 0.0);
        assert_eq!(row.completed_updates(), 0);
        assert_eq!(
            row.actions(),
            if i < 1326 {
                [Action::Fold, Action::Shove]
            } else {
                [Action::Fold, Action::Call]
            }
        );
        assert_eq!(
            row.key().actor(),
            config().seat(if i < 1326 {
                Position::SmallBlindButton
            } else {
                Position::BigBlind
            })
        );
        assert_eq!(
            result
                .conditional(ProfileTarget::Current, row.key())
                .unwrap(),
            ConditionalValues::EvaluationUnavailable
        );
    }
    assert!(result.evaluation(ProfileTarget::Current).is_none());
    assert!(
        result
            .limitations()
            .contains(&Limitation::IndependentPe6VerificationPending)
    );
}

#[test]
fn checked_units_preserve_chips_and_explicit_subnormal_precision_loss() {
    for (chips, bb) in [(250.0, 2.5), (-250.0, -2.5), (0.0, 0.0)] {
        let v = ChipValue::new(config(), chips).unwrap();
        assert_eq!(v.chips(), chips);
        assert_eq!(v.big_blinds(), BbConversion::Value(bb));
    }
    let odd = GameConfig::new(SeatId::new(1), SeatId::new(2), 101, 3, 7).unwrap();
    assert_eq!(
        ChipValue::new(odd, -14.0).unwrap().big_blinds(),
        BbConversion::Value(-2.0)
    );
    let max = GameConfig::new(SeatId::new(1), SeatId::new(2), 1 << 52, 3, 1 << 51).unwrap();
    assert_eq!(
        ChipValue::new(max, (1u64 << 52) as f64)
            .unwrap()
            .big_blinds(),
        BbConversion::Value(2.0)
    );
    for value in [f64::from_bits(1), -f64::from_bits(1)] {
        let v = ChipValue::new(config(), value).unwrap();
        assert_eq!(v.chips(), value);
        assert_eq!(v.big_blinds(), BbConversion::PrecisionLoss);
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            ChipValue::new(config(), value),
            Err(ConversionError::Nonfinite)
        );
    }
}

#[test]
fn conditional_conversion_has_no_reach_cutoff_and_no_certified_ranking() {
    let k = 1.0 / 1326.0;
    let v = available(ConditionalValues::from_counterfactual(
        config(),
        [-50.0 * k, 50.0 * k],
        k,
    ));
    near(v.primary_minus_fold(), 100.0);
    assert_eq!(
        v.difference_resolution(),
        DifferenceResolution::UnresolvedInputUncertainty
    );
    assert_eq!(v.uncertainty().counterfactual_reach(), k);
    near(
        v.uncertainty().pe4_comparison_resolution_chips(),
        2.0 * (4e-12 + 64.0 * f64::EPSILON) * 1000.0,
    );
    assert_eq!(
        v.values()[0].big_blinds(),
        BbConversion::Value(v.chips()[0] / 100.0)
    );
    near(v.difference().chips(), 100.0);
    let tiny = f64::from_bits(1);
    let v = available(ConditionalValues::from_counterfactual(
        config(),
        [0.0, tiny],
        tiny,
    ));
    assert_eq!(v.chips(), [0.0, 1.0]);
    assert_eq!(v.uncertainty().counterfactual_reach(), tiny);
    assert_eq!(
        ConditionalValues::from_counterfactual(config(), [0.0, 0.0], 0.0),
        ConditionalValues::Unreachable
    );
    for (q, rho, cause) in [
        ([1.0, 0.0], 0.0, ConversionError::InconsistentZeroReach),
        ([f64::MAX, 0.0], tiny, ConversionError::Nonfinite),
        ([1.0, 0.0], -1.0, ConversionError::InvalidReach),
        ([f64::NAN, 0.0], k, ConversionError::Nonfinite),
        ([2.0, 0.0], k, ConversionError::OutsideChipBounds),
    ] {
        assert_eq!(
            ConditionalValues::from_counterfactual(config(), q, rho),
            ConditionalValues::UnsupportedNumericalConversion(cause)
        );
    }
    let zero = available(ConditionalValues::from_counterfactual(
        config(),
        [0.0, 0.0],
        tiny,
    ));
    assert_eq!(zero.chips(), [0.0, 0.0]);
    assert_eq!(zero.primary_minus_fold(), 0.0);
}

#[test]
fn equal_profiles_can_share_values_but_foreign_identity_and_duplicates_fail() {
    let mut solver = HuSolver::new(config());
    let mut work = budget();
    let model = ReferenceModel::constant(config(), 0.0).unwrap();
    let initial = evaluate_reference(&solver.current_profile(), &model, &mut work).unwrap();
    assert!(matches!(
        ResearchResult::extract(
            &solver,
            &[EvaluationInput::new(ProfileTarget::Average, &initial)],
            DeclaredSource::Unspecified,
            None
        ),
        Err(ResultError::UndefinedProfile)
    ));
    assert!(matches!(
        ResearchResult::extract(
            &solver,
            &[EvaluationInput::new(ProfileTarget::LastUsed, &initial)],
            DeclaredSource::Unspecified,
            None
        ),
        Err(ResultError::UndefinedProfile)
    ));
    let result = ResearchResult::extract(
        &solver,
        &[EvaluationInput::new(ProfileTarget::Current, &initial)],
        DeclaredSource::Unspecified,
        None,
    )
    .unwrap();
    assert_eq!(
        result
            .evaluation(ProfileTarget::Current)
            .unwrap()
            .relationship(),
        ProfileRelationship::CurrentAfterCompleted(0)
    );
    let other = GameConfig::new(SeatId::new(18), SeatId::new(42), 1000, 50, 100).unwrap();
    let other_solver = HuSolver::new(other);
    let foreign = evaluate_reference(
        &other_solver.current_profile(),
        &ReferenceModel::constant(other, 0.0).unwrap(),
        &mut work,
    )
    .unwrap();
    assert!(matches!(
        ResearchResult::extract(
            &solver,
            &[EvaluationInput::new(ProfileTarget::Current, &foreign)],
            DeclaredSource::Unspecified,
            None
        ),
        Err(ResultError::Identity)
    ));
    assert!(
        result
            .conditional(ProfileTarget::Current, &other_solver.index().keys()[0])
            .is_err()
    );
    assert!(matches!(
        ResearchResult::extract(
            &solver,
            &[
                EvaluationInput::new(ProfileTarget::Current, &initial),
                EvaluationInput::new(ProfileTarget::Current, &initial)
            ],
            DeclaredSource::Unspecified,
            None
        ),
        Err(ResultError::DuplicateEvaluation)
    ));
    // Used and average are exactly equal after the first step, despite distinct timing.
    let first = solver.step_reference(&model, &mut work).unwrap();
    let result = ResearchResult::extract(
        &solver,
        &[
            EvaluationInput::new(ProfileTarget::LastUsed, &first),
            EvaluationInput::new(ProfileTarget::Average, &initial),
        ],
        DeclaredSource::Unspecified,
        None,
    )
    .unwrap();
    assert_eq!(
        result
            .evaluation(ProfileTarget::LastUsed)
            .unwrap()
            .profile(),
        result.evaluation(ProfileTarget::Average).unwrap().profile()
    );
    assert_ne!(
        result
            .evaluation(ProfileTarget::LastUsed)
            .unwrap()
            .relationship(),
        result
            .evaluation(ProfileTarget::Average)
            .unwrap()
            .relationship()
    );
    assert_eq!(work.used().reference_terms, 3 * 2652);
}

#[test]
fn changed_models_and_unrelated_budgets_never_certify_lifetime_history() {
    let mut solver = HuSolver::new(config());
    let mut first_budget = budget();
    let mut second_budget = budget();
    solver
        .step_reference(
            &ReferenceModel::constant(config(), -200.0).unwrap(),
            &mut first_budget,
        )
        .unwrap();
    let second = solver
        .step_reference(
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut second_budget,
        )
        .unwrap();
    let before = solver.clone();
    let usage = second_budget.used();
    let result = ResearchResult::extract(
        &solver,
        &[EvaluationInput::new(ProfileTarget::LastUsed, &second)],
        DeclaredSource::SyntheticReference("caller supplied model label".into()),
        Some(&second_budget),
    )
    .unwrap();
    assert_eq!(solver, before);
    assert_eq!(second_budget.used(), usage);
    assert_eq!(result.run_history(), RunHistory::Unverified);
    assert_eq!(
        result.complete_run_counters(),
        CompleteRunCounters::Unavailable
    );
    assert_eq!(result.completed_iterations(), 2);
    assert_eq!(result.budget_counters().unwrap().iterations, 1);
    assert_eq!(result.budget_counters().unwrap().reference_terms, 2652);
    assert_eq!(result.engine_originated_equity_calculations(), 0);
    assert_eq!(
        result.external_callback_activity(),
        ExternalCallbackActivity::Unobserved
    );
    assert_eq!(
        result.evaluation(ProfileTarget::LastUsed).unwrap().origin(),
        study_poker_engine::hu_cfr::InputOrigin::Reference
    );
    assert!(matches!(
        result.declared_source(),
        DeclaredSource::SyntheticReference(_)
    ));
    assert!(
        result
            .limitations()
            .contains(&Limitation::DeclaredSourceNotAttested)
    );
    assert_eq!(
        first_budget.used().reference_terms + second_budget.used().reference_terms,
        2 * 2652
    );
    assert_eq!(first_budget.used().pairs + second_budget.used().pairs, 0);
    assert_eq!(
        first_budget.used().requests + second_budget.used().requests,
        0
    );
}
