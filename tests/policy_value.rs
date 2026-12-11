use std::convert::Infallible;
use study_poker_engine::cards::Card;
use study_poker_engine::cfr::BinaryStrategy;
use study_poker_engine::chance::PrivateDeal;
use study_poker_engine::combos::Combo;
use study_poker_engine::fixed_policy::{
    BoundedPayoffs, EvaluationError, MatchupPayoff, PayoffError,
};
use study_poker_engine::game::{GameConfig, Position, SeatId};
use study_poker_engine::hu_cfr::results::{
    DeclaredSource, ProfileTarget, ResearchClassification, ResearchResult,
};
use study_poker_engine::hu_cfr::{HuSolver, Profile, ReferenceModel};
use study_poker_engine::verification::policy_value::*;

fn config() -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
}
fn profile(q: f64, c: f64) -> Profile {
    profile_for(config(), q, c)
}
fn profile_for(config: GameConfig, q: f64, c: f64) -> Profile {
    let solver = HuSolver::new(config);
    Profile::new(
        solver.index().clone(),
        solver.index().keys().iter().cloned().map(|key| {
            let p = if key.position() == Position::SmallBlindButton {
                q
            } else {
                c
            };
            (key, BinaryStrategy::new([1.0 - p, p]).unwrap())
        }),
    )
    .unwrap()
}

#[test]
fn numeric_boundaries_and_analytic_capacity_remain_explicit() {
    use study_poker_engine::hu_cfr::results::{BbConversion, ExternalCallbackActivity};
    let mut work = VerificationBudget::new(0, 20).unwrap();
    for cfg in [
        GameConfig::new(SeatId::new(1), SeatId::new(2), 3, 1, 2).unwrap(),
        config(),
        GameConfig::new(SeatId::new(1), SeatId::new(2), 101, 3, 7).unwrap(),
        GameConfig::new(SeatId::new(1), SeatId::new(2), 1 << 52, 3, 7).unwrap(),
    ] {
        let policy = FrozenPolicy::from_profile(profile_for(cfg, 1.0, 1.0));
        for u in [
            -(cfg.starting_stack() as f64),
            0.0,
            cfg.starting_stack() as f64,
        ] {
            let r = evaluate_analytic(
                &policy,
                &ReferenceModel::constant(cfg, u).unwrap(),
                &mut work,
            )
            .unwrap();
            assert_eq!(r.values()[0].chips(), u);
            assert_eq!(r.branch_masses(), [0.0, 0.0, 1.0]);
            assert_eq!(
                r.values()[0].big_blinds(),
                BbConversion::Value(u / cfg.posted_blind(Position::BigBlind) as f64)
            );
            assert_eq!(
                r.numerical_status(),
                NumericalStatus::FixtureSpecificBoundsRequired
            );
            assert_eq!(r.engine_originated_equity_calculations(), 0);
            assert_eq!(
                r.external_callback_activity(),
                ExternalCallbackActivity::Unobserved
            );
        }
    }
    let policy = FrozenPolicy::from_profile(profile(1.0, 1.0));
    for u in [f64::from_bits(1), -f64::from_bits(1)] {
        let r = evaluate_analytic(
            &policy,
            &ReferenceModel::constant(config(), u).unwrap(),
            &mut work,
        )
        .unwrap();
        assert_eq!(r.values()[0].chips(), u);
        assert_eq!(r.values()[0].big_blinds(), BbConversion::PrecisionLoss);
    }
    assert_eq!(work.used().analytic_terms, 14);
    let mut exhausted = VerificationBudget::new(0, 0).unwrap();
    assert!(matches!(
        evaluate_analytic(
            &policy,
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut exhausted
        ),
        Err(VerificationError::AnalyticLimitExceeded)
    ));
    assert_eq!(exhausted.used().analytic_terms, 0);
    let sparse = sparse(
        hand("As", "Kh"),
        hand("Qc", "Qd"),
        binary(0.25),
        binary(0.75),
    );
    assert!(matches!(
        evaluate_analytic(
            &sparse,
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut work
        ),
        Err(VerificationError::UnsupportedProfile)
    ));
    let other = GameConfig::new(SeatId::new(99), SeatId::new(42), 1000, 50, 100).unwrap();
    assert!(matches!(
        evaluate_analytic(
            &policy,
            &ReferenceModel::constant(other, 0.0).unwrap(),
            &mut work
        ),
        Err(VerificationError::Identity)
    ));
    assert_eq!(work.used().analytic_terms, 14);
    assert!(VerificationBudget::new(1_624_351, 0).is_err());
    assert!(VerificationBudget::new(0, 38_027).is_err());
}
fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn sparse(hero: Combo, villain: Combo, q: BinaryStrategy, c: BinaryStrategy) -> FrozenPolicy {
    let solver = HuSolver::new(config());
    FrozenPolicy::from_profile(
        Profile::new(
            solver.index().clone(),
            solver.index().keys().iter().cloned().map(|key| {
                let p = if key.position() == Position::SmallBlindButton && key.own_hand() == hero {
                    q
                } else if key.position() == Position::BigBlind && key.own_hand() == villain {
                    c
                } else {
                    BinaryStrategy::new([1.0, 0.0]).unwrap()
                };
                (key, p)
            }),
        )
        .unwrap(),
    )
}
fn binary(p: f64) -> BinaryStrategy {
    BinaryStrategy::new([1.0 - p, p]).unwrap()
}

#[test]
fn aud02_sparse_decimals_reach_general_value_and_legal_response_rows() {
    use study_poker_engine::game::{Action, GameState};
    use study_poker_engine::information::Observation;
    use study_poker_engine::verification::best_response as br;
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let mut total_visits = 0;
    let mut total_calls = 0;
    for pair in [
        [0.1, 0.9],
        [0.2, 0.8],
        [1.0 / 6.0, 5.0 / 6.0],
        [0.5, 0.5],
        [0.0, 1.0],
        [1.0, 0.0],
    ] {
        let strategy = BinaryStrategy::new(pair).unwrap();
        let p = sparse(hero, villain, strategy, strategy);
        let mut source = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
            assert_eq!(deal, PrivateDeal::new(hero, villain).unwrap());
            Ok(Some(
                MatchupPayoff::reference(config(), deal, -300.0).unwrap(),
            ))
        });
        let mut budget = VerificationBudget::new(1, 0).unwrap();
        let v = evaluate_supplied(&p, &mut source, &mut budget).unwrap();
        let q = pair[1];
        let called = q * q / 1_624_350.0;
        let expected = -50.0 + 150.0 * q / 1326.0 - 400.0 * called;
        assert!((v.values()[0].chips() - expected).abs() < 1e-11);
        for (actual, expected) in
            v.branch_masses()
                .into_iter()
                .zip([1.0 - q / 1326.0, q / 1326.0 - called, called])
        {
            assert!((actual - expected).abs() < 1e-13);
        }
        total_visits += budget.used().pair_visits;
        total_calls += budget.used().callback_attempts;
    }
    let p = sparse(
        hero,
        villain,
        BinaryStrategy::new([0.1, 0.9]).unwrap(),
        BinaryStrategy::new([0.2, 0.8]).unwrap(),
    );
    let before = p.profile().clone();
    let mut budget = br::ResponseBudget::new(2450, 0).unwrap();
    let mut source = BoundedPayoffs::new(config(), 2, |deal| -> Result<_, Infallible> {
        Ok(Some(
            MatchupPayoff::reference(config(), deal, -300.0).unwrap(),
        ))
    });
    for position in [Position::SmallBlindButton, Position::BigBlind] {
        let mut state = GameState::new(config()).unwrap();
        if position == Position::BigBlind {
            state = state
                .apply_action(config().seat(Position::SmallBlindButton), Action::Shove)
                .unwrap();
        }
        let obs = Observation::new(
            &state,
            config().seat(position),
            if position == Position::SmallBlindButton {
                hero
            } else {
                villain
            },
        )
        .unwrap();
        let row = br::evaluate_information_set(&p, &obs, &mut source, &mut budget).unwrap();
        let expected = if position == Position::SmallBlindButton {
            100.0 - 320.0 / 1225.0
        } else {
            300.0
        };
        assert!((row.primary().unwrap().chips() - expected).abs() < 1e-10);
        assert_eq!(row.ordering(), br::ComputedOrdering::Primary);
        assert_eq!(row.strategy().probabilities(), [0.0, 1.0]);
        if position == Position::BigBlind {
            assert!((row.reach() - 0.9 / 1225.0).abs() < 1e-15);
        }
    }
    assert_eq!(before, *p.profile());
    total_visits += budget.used().pair_visits;
    total_calls += budget.used().callback_attempts;
    assert_eq!(total_visits, 2455);
    assert_eq!(total_calls, 7);
    assert!(total_visits <= 30000 && total_calls <= 30000);
}

#[test]
fn aud02_tiny_general_branches_and_complete_zero_path_response_checks() {
    use study_poker_engine::cfr::regret_match;
    use study_poker_engine::verification::best_response as br;
    let hero = hand("As", "Kh");
    let tiny = regret_match([1e-20, 1.0]).unwrap();
    let solver = HuSolver::new(config());
    let profile_with = |all_sb: bool, bb: BinaryStrategy| {
        FrozenPolicy::from_profile(
            Profile::new(
                solver.index().clone(),
                solver.index().keys().iter().cloned().map(|key| {
                    let p = if key.position() == Position::BigBlind {
                        bb
                    } else if all_sb || key.own_hand() == hero {
                        tiny
                    } else {
                        BinaryStrategy::new([1.0, 0.0]).unwrap()
                    };
                    (key, p)
                }),
            )
            .unwrap(),
        )
    };
    let mut zero = BoundedPayoffs::new(config(), 1225, |deal| -> Result<_, Infallible> {
        Ok(Some(MatchupPayoff::reference(config(), deal, 0.0).unwrap()))
    });
    let p = profile_with(false, tiny);
    let mut budget = VerificationBudget::new(1225, 0).unwrap();
    let v = evaluate_supplied(&p, &mut zero, &mut budget).unwrap();
    assert!((v.branch_masses()[1] / (1e-20 / 1326.0) - 1.0).abs() < 1e-13);
    assert_eq!(budget.used().pair_visits, 1225);
    assert_eq!(budget.used().callback_attempts, 1225);
    let p = profile_with(true, BinaryStrategy::new([1.0, 0.0]).unwrap());
    let mut budget = VerificationBudget::new(0, 0).unwrap();
    let v = evaluate_supplied(&p, &mut zero, &mut budget).unwrap();
    assert!((v.branch_masses()[0] / 1e-20 - 1.0).abs() < 1e-13);
    let mut responses = br::ResponseBudget::new(0, 0).unwrap();
    for (position, p, expected) in [
        (Position::SmallBlindButton, p, 100.0),
        (
            Position::BigBlind,
            FrozenPolicy::from_profile(profile(0.0, 0.9)),
            50.0,
        ),
    ] {
        let r = br::evaluate_supplied(&p, position, &mut zero, &mut responses).unwrap();
        let checked_policy = FrozenPolicy::from_profile(r.profile().clone());
        let independent = evaluate_supplied(&checked_policy, &mut zero, &mut budget).unwrap();
        assert_eq!(
            independent.values()[if position == Position::SmallBlindButton {
                0
            } else {
                1
            }]
            .chips(),
            expected
        );
        let verified = br::verify_response(&r, &independent, Some(1e-7)).unwrap();
        assert_eq!(verified.within_budget(), None); // supplied provenance remains uncertified
    }
    assert_eq!(responses.used().pair_visits, 0);
    assert_eq!(budget.used().pair_visits, 0);
}
#[test]
fn sparse_historical_blockers_and_zero_coefficients_use_actual_pe4_path() {
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let u = -15335500.0 / 107019.0;
    let mut work = VerificationBudget::new(10, 0).unwrap();
    let mut source = BoundedPayoffs::new(config(), 1, |d: PrivateDeal| -> Result<_, Infallible> {
        assert_eq!(d, PrivateDeal::new(hero, villain).unwrap());
        Ok(Some(MatchupPayoff::reference(config(), d, u).unwrap()))
    });
    let p = sparse(hero, villain, binary(0.25), binary(0.75));
    let result = evaluate_supplied(&p, &mut source, &mut work).unwrap();
    let called = 0.25 * 0.75 / 1624350.0;
    let masses = [1.0 - 0.25 / 1326.0, 0.25 / 1326.0 - called, called];
    for (a, b) in result.branch_masses().into_iter().zip(masses) {
        near(a, b, 1.0);
    }
    near(
        result.values()[0].chips(),
        -50.0 + 150.0 * 0.25 / 1326.0 + (u - 100.0) * called,
        1000.0,
    );
    assert_eq!(source.requests(), 1);
    assert_eq!(work.used().pair_visits, 1);
    assert_eq!(work.used().callback_attempts, 1);
    assert_eq!(work.used().reference_callbacks, 1);
    for (v, q, c) in [
        (hand("As", "Qd"), 0.25, 0.75),
        (villain, 0.0, 1.0),
        (villain, 1.0, 0.0),
    ] {
        let mut none = BoundedPayoffs::new(
            config(),
            0,
            |_| -> Result<Option<MatchupPayoff>, Infallible> {
                panic!("no reached compatible call")
            },
        );
        let result =
            evaluate_supplied(&sparse(hero, v, binary(q), binary(c)), &mut none, &mut work)
                .unwrap();
        near(
            result.values()[0].chips(),
            -50.0 + 150.0 * q / 1326.0,
            1000.0,
        );
        assert_eq!(
            result.origin(),
            study_poker_engine::hu_cfr::InputOrigin::NoShowdownInput
        );
        assert_eq!(result.workload().pair_visits, 0);
        assert_eq!(none.requests(), 0);
    }
    // Actual all-fold and shove/fold paths have analytically combined fold masses.
    for (q, c, expected) in [(0.0, 0.37, -50.0), (1.0, 0.0, 100.0)] {
        let mut none = BoundedPayoffs::new(
            config(),
            0,
            |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!() },
        );
        let r = evaluate_supplied(
            &FrozenPolicy::from_profile(profile(q, c)),
            &mut none,
            &mut work,
        )
        .unwrap();
        near(r.values()[0].chips(), expected, 1000.0);
        assert_eq!(none.requests(), 0);
        assert_eq!(r.workload().pair_visits, 0);
    }
    assert_eq!(work.used().pair_visits, 1);
    assert_eq!(work.used().callback_attempts, 1);
}

#[test]
fn sparse_failures_preserve_typed_causes_and_consumed_work() {
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let p = sparse(hero, villain, binary(1.0), binary(1.0));
    let mut work = VerificationBudget::new(10, 0).unwrap();
    let mut missing = BoundedPayoffs::new(
        config(),
        1,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { Ok(None) },
    );
    assert!(matches!(
        evaluate_supplied(&p, &mut missing, &mut work),
        Err(VerificationError::Payoff(
            EvaluationError::MissingPayoff { .. }
        ))
    ));
    let mut wrong = BoundedPayoffs::new(config(), 1, |_| -> Result<_, Infallible> {
        Ok(Some(
            MatchupPayoff::reference(config(), PrivateDeal::new(villain, hero).unwrap(), 10.0)
                .unwrap(),
        ))
    });
    assert!(matches!(
        evaluate_supplied(&p, &mut wrong, &mut work),
        Err(VerificationError::Payoff(EvaluationError::Input(
            PayoffError::MatchupMismatch
        )))
    ));
    let mut failed = BoundedPayoffs::new(config(), 1, |_| -> Result<Option<MatchupPayoff>, u32> {
        Err(77)
    });
    assert!(matches!(
        evaluate_supplied(&p, &mut failed, &mut work),
        Err(VerificationError::Payoff(EvaluationError::Provider(77)))
    ));
    let mut exhausted = BoundedPayoffs::new(
        config(),
        0,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!() },
    );
    assert!(matches!(
        evaluate_supplied(&p, &mut exhausted, &mut work),
        Err(VerificationError::Payoff(
            EvaluationError::WorkloadExceeded { limit: 0 }
        ))
    ));
    assert_eq!(work.used().pair_visits, 4);
    assert_eq!(work.used().callback_attempts, 3);
    let mut no_visits = VerificationBudget::new(0, 0).unwrap();
    assert!(matches!(
        evaluate_supplied(&p, &mut exhausted, &mut no_visits),
        Err(VerificationError::Payoff(
            EvaluationError::TraversalLimitExceeded { limit: 0 }
        ))
    ));
    assert_eq!(no_visits.used().pair_visits, 0);
    assert_eq!(exhausted.requests(), 0);
    assert!(
        MatchupPayoff::reference(config(), PrivateDeal::new(hero, villain).unwrap(), f64::NAN)
            .is_err()
    );
    let other = GameConfig::new(SeatId::new(18), SeatId::new(42), 1000, 50, 100).unwrap();
    let mut foreign =
        BoundedPayoffs::new(other, 1, |_| -> Result<Option<MatchupPayoff>, Infallible> {
            panic!()
        });
    assert!(matches!(
        evaluate_supplied(&p, &mut foreign, &mut work),
        Err(VerificationError::Payoff(EvaluationError::Input(
            PayoffError::ConfigurationMismatch
        )))
    ));
    assert_eq!(work.used().pair_visits, 4);
    let mut foreign_payload = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
        Ok(Some(MatchupPayoff::reference(other, deal, 0.0).unwrap()))
    });
    assert!(matches!(
        evaluate_supplied(&p, &mut foreign_payload, &mut work),
        Err(VerificationError::Payoff(EvaluationError::Input(
            PayoffError::ConfigurationMismatch
        )))
    ));
    assert_eq!(work.used().pair_visits, 5);
    assert_eq!(work.used().callback_attempts, 4);
}

#[test]
fn sparse_tiny_positive_products_fail_instead_of_skipping_reached_calls() {
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let tiny = study_poker_engine::cfr::regret_match([1.0, f64::from_bits(1)]).unwrap();
    let mut work = VerificationBudget::new(10, 0).unwrap();
    for c in [tiny, binary(1.0)] {
        let mut none = BoundedPayoffs::new(
            config(),
            0,
            |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!() },
        );
        assert!(matches!(
            evaluate_supplied(&sparse(hero, villain, tiny, c), &mut none, &mut work),
            Err(VerificationError::Payoff(
                EvaluationError::NumericalDynamicRangeUnsupported(_)
            ))
        ));
        assert_eq!(none.requests(), 0);
    }
    let lost_fold = study_poker_engine::cfr::regret_match([f64::from_bits(1), 1.0]).unwrap();
    let retained = sparse(hero, villain, lost_fold, binary(1.0));
    assert_eq!(
        retained
            .profile()
            .action_policy(Position::SmallBlindButton)
            .unwrap()
            .fold_probability(hero),
        f64::from_bits(1)
    );
    let mut none = BoundedPayoffs::new(
        config(),
        0,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!() },
    );
    assert!(matches!(
        evaluate_supplied(&retained, &mut none, &mut work),
        Err(VerificationError::Payoff(
            EvaluationError::WorkloadExceeded { limit: 0 }
        ))
    ));
    assert_eq!(work.used().pair_visits, 3);
    assert_eq!(work.used().callback_attempts, 0);
}

#[test]
fn sparse_new_branch_diagnostics_preserve_legacy_subnormal_result_behavior() {
    let q = study_poker_engine::cfr::regret_match([1.0, f64::from_bits(812_176)]).unwrap();
    let policy = sparse(hand("As", "Kh"), hand("Qc", "Qd"), q, binary(1.0));
    let sb = policy
        .profile()
        .action_policy(Position::SmallBlindButton)
        .unwrap();
    let bb = policy.profile().action_policy(Position::BigBlind).unwrap();
    let mut source = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
        Ok(Some(MatchupPayoff::reference(config(), deal, 0.0).unwrap()))
    });
    // Exactly one manually accounted compatible visit through the legacy path.
    // q/D rounds to the minimum subnormal, but aggregated qc/1326 rounds to0.
    let legacy =
        study_poker_engine::fixed_policy::evaluate_whole_game(&config(), &sb, &bb, &mut source);
    assert!(
        legacy.is_ok(),
        "new diagnostics changed accepted legacy result: {legacy:?}"
    );
    assert_eq!(source.requests(), 1);
    assert_eq!(legacy.unwrap().branch_masses(), None);
    let qp = q.probabilities()[1];
    assert_eq!((qp / 1624350.0).to_bits(), 1);
    assert_eq!((qp * (1.0 / 1225.0)).to_bits(), 663);
    let mut source = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
        Ok(Some(MatchupPayoff::reference(config(), deal, 0.0).unwrap()))
    });
    let mut work = VerificationBudget::new(1, 0).unwrap();
    assert!(matches!(
        evaluate_supplied(&policy, &mut source, &mut work),
        Err(VerificationError::NumericalDynamicRangeUnsupported)
    ));
    assert_eq!(work.used().pair_visits, 1);
    assert_eq!(work.used().callback_attempts, 1);
}
fn comparison_budget(dense_pairs: u64) -> f64 {
    // Predeclared conservative normal-range fixture envelope: <=16 ops per
    // reached pair plus16384 for reference/profile reduction; both errors count.
    let n = 16.0 * dense_pairs as f64 + 16384.0;
    let u = f64::EPSILON / 2.0;
    n * u / (1.0 - n * u) * 1000.0 + 2.0 * study_poker_engine::fixed_policy::utility_tolerance(1000)
}
#[test]
fn generated_average_trajectory_uses_exact_profile_and_actual_common_model() {
    use study_poker_engine::hu_cfr::{Budget, Limits, evaluate_reference};
    let model = ReferenceModel::constant(config(), -200.0).unwrap();
    let mut solver = HuSolver::new(config());
    let mut cfr_work = Budget::new(Limits {
        iterations: 3,
        pairs: 0,
        requests: 0,
        reference_terms: 15912,
    })
    .unwrap();
    let mut work = VerificationBudget::new(0, 10).unwrap();
    let mut first = None;
    for (t, expected) in [(1, -50.0), (2, -87.5), (3, -250.0 / 3.0)] {
        let used = solver.step_reference(&model, &mut cfr_work).unwrap();
        let before = solver.clone();
        let research =
            ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, None).unwrap();
        let policy = FrozenPolicy::from_research(&research, ProfileTarget::Average).unwrap();
        // Reuse this existing learned trajectory; no additional training run.
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            let converted = policy.profile().action_policy(position).unwrap();
            for key in policy
                .profile()
                .index()
                .keys()
                .iter()
                .filter(|k| k.position() == position)
            {
                assert_eq!(
                    converted.probabilities(key.own_hand()),
                    policy.profile().strategy(key).unwrap().probabilities()
                );
            }
        }
        if t == 3 {
            let hero = hand("As", "Kh");
            let villain = hand("Qc", "Qd");
            let index = policy.profile().index();
            let q = policy
                .profile()
                .strategy(index.key(Position::SmallBlindButton, hero))
                .unwrap();
            let c = policy
                .profile()
                .strategy(index.key(Position::BigBlind, villain))
                .unwrap();
            let sparse_average = sparse(hero, villain, q, c);
            let mut payoffs = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
                Ok(Some(
                    MatchupPayoff::reference(config(), deal, -200.0).unwrap(),
                ))
            });
            let mut sparse_work = VerificationBudget::new(1, 0).unwrap();
            let supplied =
                evaluate_supplied(&sparse_average, &mut payoffs, &mut sparse_work).unwrap();
            let expected = -50.0 * (1325.0 + q.probabilities()[0]) / 1326.0
                + q.probabilities()[1]
                    * (100.0 * (1224.0 + c.probabilities()[0]) - 200.0 * c.probabilities()[1])
                    / 1_624_350.0;
            assert!((supplied.values()[0].chips() - expected).abs() < 1e-11);
            assert_eq!(sparse_work.used().pair_visits, 1);
            assert_eq!(sparse_work.used().callback_attempts, 1);
        }
        let independent = evaluate_analytic(&policy, &model, &mut work).unwrap();
        let snapshot = evaluate_reference(policy.profile(), &model, &mut cfr_work).unwrap();
        let comparison = compare(&independent, &snapshot, Some(comparison_budget(0))).unwrap();
        assert_eq!(
            comparison.provenance(),
            ComparisonProvenance::VerifiedSyntheticModel
        );
        assert_eq!(comparison.within_budget(), Some(true));
        near(independent.values()[0].chips(), expected, 1000.0);
        assert!((snapshot.whole_chips()[0] - expected).abs() <= comparison_budget(0));
        assert!(comparison.deltas()[0].chips().abs() <= comparison_budget(0));
        assert_eq!(
            comparison.deltas()[1].chips(),
            -comparison.deltas()[0].chips()
        );
        assert_eq!(solver, before);
        assert_eq!(solver.completed_iterations(), t);
        println!(
            "T={t} independent={} CFR={} delta={}",
            independent.values()[0].chips(),
            snapshot.whole_chips()[0],
            comparison.deltas()[0].chips()
        );
        if t == 1 {
            let wrong = evaluate_analytic(
                &policy,
                &ReferenceModel::constant(config(), 0.0).unwrap(),
                &mut work,
            )
            .unwrap();
            assert!(matches!(
                compare(&wrong, &snapshot, None),
                Err(VerificationError::ModelMismatch)
            ));
            first = Some(snapshot.clone());
        } else {
            assert!(matches!(
                compare(&independent, first.as_ref().unwrap(), None),
                Err(VerificationError::Identity)
            ));
            assert!(matches!(
                compare(&independent, &used, None),
                Err(VerificationError::Identity)
            ));
        }
        if t == 3 {
            let policy = FrozenPolicy::from_profile(used.used_profile().clone());
            let mut none = BoundedPayoffs::new(
                config(),
                0,
                |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!() },
            );
            let unverified = evaluate_supplied(&policy, &mut none, &mut work).unwrap();
            let comparison = compare(&unverified, &used, Some(comparison_budget(0))).unwrap();
            assert_eq!(
                comparison.provenance(),
                ComparisonProvenance::UnverifiedPayoffModel
            );
            assert_eq!(comparison.within_budget(), None);
        }
    }
    assert_eq!(work.used().analytic_terms, 4);
    assert_eq!(cfr_work.used().reference_terms, 15912);
    assert_eq!(work.used().pair_visits, 0);
    assert_eq!(work.used().callback_attempts, 0);
    assert_eq!(cfr_work.used().iterations, 3);
}

#[test]
fn nonconstant_actual_pe4_path_agrees_with_independent_count_algebra() {
    use study_poker_engine::hu_cfr::{Budget, Limits, evaluate_reference};
    let anchor = Card::parse("As").unwrap();
    let solver = HuSolver::new(config());
    let profile = Profile::new(
        solver.index().clone(),
        solver.index().keys().iter().cloned().map(|key| {
            let g = usize::from(key.own_hand().mask() & anchor.mask() != 0);
            let p = if key.position() == Position::SmallBlindButton {
                [0.25, 0.0][g]
            } else {
                [0.5, 0.125][g]
            };
            (key, binary(p))
        }),
    )
    .unwrap();
    let policy = FrozenPolicy::from_profile(profile);
    let model =
        ReferenceModel::card_partition(config(), anchor, [[50.0, -200.0], [300.0, 0.0]]).unwrap();
    assert_eq!(1275 * 1176 + 1275 * 49 + 51 * 1225, 1624350);
    let mut work = VerificationBudget::new(1_561_875, 3).unwrap();
    let analytic = evaluate_analytic(&policy, &model, &mut work).unwrap();
    let direct = evaluate_supplied_reference(&policy, &model, &mut work).unwrap();
    let mut cfr_work = Budget::new(Limits {
        iterations: 0,
        pairs: 0,
        requests: 0,
        reference_terms: 5202,
    })
    .unwrap();
    let snapshot = evaluate_reference(policy.profile(), &model, &mut cfr_work).unwrap();
    for r in [&analytic, &direct] {
        for (a, b) in r
            .branch_masses()
            .into_iter()
            .zip([79.0 / 104.0, 103.0 / 832.0, 97.0 / 832.0])
        {
            near(a, b, 1.0);
        }
        assert!((r.values()[0].chips() + 4175.0 / 208.0).abs() <= comparison_budget(1_561_875));
        assert_eq!(
            compare(r, &snapshot, Some(comparison_budget(1_561_875)))
                .unwrap()
                .within_budget(),
            Some(true)
        );
    }
    println!(
        "nonconstant independent={} CFR={} delta={}",
        direct.values()[0].chips(),
        snapshot.whole_chips()[0],
        direct.values()[0].chips() - snapshot.whole_chips()[0]
    );
    assert_eq!(work.used().pair_visits, 1_561_875);
    assert_eq!(work.used().callback_attempts, 1_561_875);
    assert_eq!(work.used().reference_callbacks, 1_561_875);
    assert_eq!(work.used().analytic_terms, 3);
    assert_eq!(cfr_work.used().reference_terms, 5202);
    assert_eq!(cfr_work.used().pairs, 0);
}
fn near(a: f64, b: f64, scale: f64) {
    let u = f64::EPSILON / 2.0;
    let bound = 128.0 * u / (1.0 - 128.0 * u) * scale;
    assert!((a - b).abs() <= bound, "{a} != {b}, bound={bound}");
}
#[test]
fn independent_constant_branch_algebra_and_frozen_research_identity() {
    let mut work = VerificationBudget::new(0, 20).unwrap();
    for (q, c, u, masses, sb) in [
        (0.0, 0.37, -200.0, [1.0, 0.0, 0.0], -50.0),
        (1.0, 0.0, -200.0, [0.0, 1.0, 0.0], 100.0),
        (0.5, 0.5, 0.0, [0.5, 0.25, 0.25], 0.0),
        (0.5, 0.5, -200.0, [0.5, 0.25, 0.25], -50.0),
        (0.5, 0.5, 200.0, [0.5, 0.25, 0.25], 50.0),
        (
            1.0 / 3.0,
            0.25,
            -200.0,
            [2.0 / 3.0, 0.25, 1.0 / 12.0],
            -25.0,
        ),
    ] {
        let policy = FrozenPolicy::from_profile(profile(q, c));
        let result = evaluate_analytic(
            &policy,
            &ReferenceModel::constant(config(), u).unwrap(),
            &mut work,
        )
        .unwrap();
        assert_eq!(result.profile(), policy.profile());
        assert_eq!(
            result.classification(),
            ResearchClassification::ResearchOnly
        );
        for (a, b) in result.branch_masses().into_iter().zip(masses) {
            near(a, b, 1.0);
        }
        near(result.values()[0].chips(), sb, 1000.0);
        assert_eq!(result.values()[1].chips(), -result.values()[0].chips());
    }
    assert_eq!(work.used().analytic_terms, 6);
    assert_eq!(work.used().pair_visits, 0);
    assert_eq!(work.used().callback_attempts, 0);
    let solver = HuSolver::new(config());
    let before = solver.clone();
    let research =
        ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, None).unwrap();
    assert!(FrozenPolicy::from_research(&research, ProfileTarget::Average).is_err());
    assert!(FrozenPolicy::from_research(&research, ProfileTarget::LastUsed).is_err());
    let current = FrozenPolicy::from_research(&research, ProfileTarget::Current).unwrap();
    assert_eq!(current.profile(), &solver.current_profile());
    assert!(current.relationship().is_some());
    assert_eq!(solver, before);
}
