use std::convert::Infallible;
use std::sync::atomic::{AtomicU64, Ordering};
use study_poker_engine::cards::Card;
use study_poker_engine::cfr::BinaryStrategy;
use study_poker_engine::chance::PrivateDeal;
use study_poker_engine::combos::Combo;
use study_poker_engine::fixed_policy::{
    BoundedPayoffs, EvaluationError, MatchupPayoff, PayoffError,
};
use study_poker_engine::game::{Action, GameState};
use study_poker_engine::game::{GameConfig, Position, SeatId};
use study_poker_engine::hu_cfr::{InformationSets, Profile, ReferenceModel};
use study_poker_engine::information::Observation;
use study_poker_engine::verification::best_response::*;
use study_poker_engine::verification::policy_value::FrozenPolicy;
use study_poker_engine::verification::policy_value::VerificationWorkload;

fn config() -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
}
// One integration executable, potentially concurrent tests. Private library seam
// tests separately spend1328 analytic terms and zero visits/callbacks/iterations.
static VISITS: AtomicU64 = AtomicU64::new(0);
static CALLBACKS: AtomicU64 = AtomicU64::new(0);
static TERMS: AtomicU64 = AtomicU64::new(0);
static ITERATIONS: AtomicU64 = AtomicU64::new(0);
fn ledger(work: VerificationWorkload, iterations: u64) {
    let visits = VISITS.fetch_add(work.pair_visits, Ordering::SeqCst) + work.pair_visits;
    let callbacks =
        CALLBACKS.fetch_add(work.callback_attempts, Ordering::SeqCst) + work.callback_attempts;
    let terms = TERMS.fetch_add(work.analytic_terms, Ordering::SeqCst) + work.analytic_terms;
    let iterations = ITERATIONS.fetch_add(iterations, Ordering::SeqCst) + iterations;
    assert!(visits <= 445_000 && callbacks <= 445_000 && terms + 1328 <= 68_956 && iterations <= 3);
    println!(
        "PE6.2 integration cumulative: visits={visits} callbacks={callbacks} terms={terms} iterations={iterations}"
    );
}

fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn custom(q: impl Fn(Combo) -> f64, c: impl Fn(Combo) -> f64) -> FrozenPolicy {
    let index = InformationSets::new(config());
    FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let p = if key.position() == Position::SmallBlindButton {
                    q(key.own_hand())
                } else {
                    c(key.own_hand())
                };
                (key, BinaryStrategy::new([1.0 - p, p]).unwrap())
            }),
        )
        .unwrap(),
    )
}
fn observation(p: &FrozenPolicy, position: Position, hand: Combo) -> Observation {
    let mut state = GameState::new(p.config()).unwrap();
    if position == Position::BigBlind {
        state = state
            .apply_action(p.config().seat(Position::SmallBlindButton), Action::Shove)
            .unwrap();
    }
    Observation::new(&state, p.config().seat(position), hand).unwrap()
}

#[test]
fn supplied_rows_aggregate_hidden_hands_before_maximum_and_condition_posteriors() {
    let hero = hand("As", "Kh");
    let v1 = hand("Qc", "Qd");
    let v2 = hand("Jc", "Jd");
    let original = custom(|_| 0.0, |v| if v == v1 || v == v2 { 1.0 } else { 0.0 });
    let before = original.profile().clone();
    let mut budget = ResponseBudget::new(20_000, 0).unwrap();
    let mut source =
        BoundedPayoffs::new(config(), 2, |deal: PrivateDeal| -> Result<_, Infallible> {
            assert_eq!(deal.hand(Position::SmallBlindButton), hero);
            let u = if deal.hand(Position::BigBlind) == v1 {
                1000.0
            } else {
                -1000.0
            };
            Ok(Some(MatchupPayoff::reference(config(), deal, u).unwrap()))
        });
    let r = evaluate_information_set(
        &original,
        &observation(&original, Position::SmallBlindButton, hero),
        &mut source,
        &mut budget,
    )
    .unwrap();
    close(r.primary().unwrap().chips(), 122300.0 / 1225.0);
    assert_eq!(r.ordering(), ComputedOrdering::Primary);
    let clairvoyant = (1223.0 * 100.0 + 1000.0 - 50.0) / 1225.0;
    close(clairvoyant - r.primary().unwrap().chips(), 950.0 / 1225.0);
    assert_eq!(r.strategy().probabilities(), [0.0, 1.0]);
    assert_eq!(
        r.ranking(Some(1e-7)).unwrap(),
        RankingStatus::InputAccuracyUnverified
    );
    assert_eq!(original.profile(), &before);
    assert_eq!(source.requests(), 2);

    // Same legitimate BB observation aggregates both hidden SB hands first.
    let original = custom(|h| if h == v1 || h == v2 { 1.0 } else { 0.0 }, |_| 0.0);
    let mut source =
        BoundedPayoffs::new(config(), 2, |deal: PrivateDeal| -> Result<_, Infallible> {
            let u = if deal.hand(Position::SmallBlindButton) == v1 {
                -1000.0
            } else {
                1000.0
            };
            Ok(Some(MatchupPayoff::reference(config(), deal, u).unwrap()))
        });
    let obs = observation(&original, Position::BigBlind, hero);
    let r = evaluate_information_set(&original, &obs, &mut source, &mut budget).unwrap();
    assert_eq!(r.primary().unwrap().chips(), 0.0);
    assert_eq!(r.ordering(), ComputedOrdering::Primary);
    close(r.reach(), 2.0 / 1225.0);
    assert!(450.0 > r.primary().unwrap().chips()); // illegal hidden-hand maximum

    let original = custom(
        |h| {
            if h == v1 {
                1.0
            } else if h == v2 {
                0.5
            } else {
                0.0
            }
        },
        |_| 0.0,
    );
    let mut source =
        BoundedPayoffs::new(config(), 2, |deal: PrivateDeal| -> Result<_, Infallible> {
            let u = if deal.hand(Position::SmallBlindButton) == v1 {
                -1000.0
            } else {
                1000.0
            };
            Ok(Some(MatchupPayoff::reference(config(), deal, u).unwrap()))
        });
    let r = evaluate_information_set(&original, &obs, &mut source, &mut budget).unwrap();
    close(r.primary().unwrap().chips(), 1000.0 / 3.0);
    close(r.reach(), 1.5 / 1225.0);
    let blocked = hand("As", "Qd");
    let original = custom(|h| f64::from(h == blocked), |_| 0.0);
    let mut source = BoundedPayoffs::new(
        config(),
        0,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!("blocked support") },
    );
    let r = evaluate_information_set(&original, &obs, &mut source, &mut budget).unwrap();
    assert_eq!(r.ordering(), ComputedOrdering::Unreachable);
    assert!(r.primary().is_none());
    assert_eq!(budget.used().pair_visits, 4 * 1225);
    assert_eq!(budget.used().callback_attempts, 6);
    assert_eq!(budget.used().reference_callbacks, 6);
    ledger(budget.used(), 0);
}

#[test]
fn supplied_historical_payoff_is_oriented_and_not_limited_by_own_action() {
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let u = -15335500.0 / 107019.0;
    assert_eq!(730541 + 975909 + 5854, 1712304);
    let mut budget = ResponseBudget::new(2450, 0).unwrap();
    for position in [Position::SmallBlindButton, Position::BigBlind] {
        let p = if position == Position::SmallBlindButton {
            custom(|_| 0.0, |v| f64::from(v == villain))
        } else {
            custom(|h| f64::from(h == hero), |_| 0.0)
        };
        let own = if position == Position::SmallBlindButton {
            hero
        } else {
            villain
        };
        let mut source =
            BoundedPayoffs::new(config(), 1, |deal: PrivateDeal| -> Result<_, Infallible> {
                assert_eq!(deal, PrivateDeal::new(hero, villain).unwrap());
                Ok(Some(MatchupPayoff::reference(config(), deal, u).unwrap()))
            });
        let r = evaluate_information_set(
            &p,
            &observation(&p, position, own),
            &mut source,
            &mut budget,
        )
        .unwrap();
        close(
            r.primary().unwrap().chips(),
            if position == Position::SmallBlindButton {
                (1224.0 * 100.0 + u) / 1225.0
            } else {
                -u
            },
        );
        close(
            r.reach(),
            if position == Position::SmallBlindButton {
                1.0
            } else {
                1.0 / 1225.0
            },
        );
    }
    assert_eq!(budget.used().pair_visits, 2450);
    assert_eq!(budget.used().callback_attempts, 2);
    ledger(budget.used(), 0);
}

#[test]
fn supplied_errors_retain_work_and_exact_zero_complete_paths_do_not_scan_pairs() {
    use study_poker_engine::verification::policy_value as pv;
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let p = custom(|_| 0.0, |v| f64::from(v == villain));
    let original = p.profile().clone();
    let obs = observation(&p, Position::SmallBlindButton, hero);
    let mut budget = ResponseBudget::new(10_000, 0).unwrap();
    let mut missing = BoundedPayoffs::new(
        config(),
        1,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { Ok(None) },
    );
    assert!(matches!(
        evaluate_information_set(&p, &obs, &mut missing, &mut budget),
        Err(ResponseError::Payoff(EvaluationError::MissingPayoff { .. }))
    ));
    let mut wrong = BoundedPayoffs::new(config(), 1, |_| -> Result<_, Infallible> {
        Ok(Some(
            MatchupPayoff::reference(config(), PrivateDeal::new(villain, hero).unwrap(), 0.0)
                .unwrap(),
        ))
    });
    assert!(matches!(
        evaluate_information_set(&p, &obs, &mut wrong, &mut budget),
        Err(ResponseError::Payoff(EvaluationError::Input(
            PayoffError::MatchupMismatch
        )))
    ));
    let mut fail = BoundedPayoffs::new(config(), 1, |_| -> Result<Option<MatchupPayoff>, u32> {
        Err(77)
    });
    assert!(matches!(
        evaluate_information_set(&p, &obs, &mut fail, &mut budget),
        Err(ResponseError::Payoff(EvaluationError::Provider(77)))
    ));
    let mut empty = BoundedPayoffs::new(
        config(),
        0,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!("capacity") },
    );
    assert!(matches!(
        evaluate_information_set(&p, &obs, &mut empty, &mut budget),
        Err(ResponseError::Payoff(EvaluationError::WorkloadExceeded {
            limit: 0
        }))
    ));
    let mut limited = ResponseBudget::new(1224, 0).unwrap();
    assert!(matches!(
        evaluate_information_set(&p, &obs, &mut empty, &mut limited),
        Err(ResponseError::TraversalCapacity)
    ));
    assert_eq!(limited.used().pair_visits, 0);
    assert_eq!(budget.used().pair_visits, 4 * 1225);
    assert_eq!(budget.used().callback_attempts, 3);
    assert_eq!(budget.used().reference_callbacks, 0);
    assert_eq!(p.profile(), &original);
    let mut verification_work = pv::VerificationBudget::new(0, 0).unwrap();
    for position in [Position::SmallBlindButton, Position::BigBlind] {
        let p = policy(config(), 0.0, 0.0);
        let r = evaluate_supplied(&p, position, &mut empty, &mut limited).unwrap();
        assert_eq!(r.rows().len(), 1326);
        close(
            r.value().chips(),
            if position == Position::SmallBlindButton {
                100.0
            } else {
                50.0
            },
        );
        assert_eq!(r.workload().pair_visits, 0);
        assert_eq!(r.reference_identity(), None);
        let baseline = pv::evaluate_supplied(&p, &mut empty, &mut verification_work).unwrap();
        let independent = pv::evaluate_supplied(
            &FrozenPolicy::from_profile(r.profile().clone()),
            &mut empty,
            &mut verification_work,
        )
        .unwrap();
        let checked = verify_response(&r, &independent, Some(1e-7)).unwrap();
        assert_eq!(
            checked.provenance(),
            ResponseProvenance::UnverifiedPayoffModel
        );
        assert_eq!(checked.within_budget(), None);
        let g = individual_gain(&r, &baseline, &checked, Some(1e-7)).unwrap();
        assert_eq!(g.nonnegative_within_budget(), None);
        assert_eq!(g.provenance(), ResponseProvenance::UnverifiedPayoffModel);
    }
    assert_eq!(limited.used().pair_visits, 0);
    ledger(budget.used(), 0);
    ledger(limited.used(), 0);
    ledger(verification_work.used(), 0);
}

#[test]
fn supplied_identity_and_numerical_failures_preserve_original_and_consumption() {
    use study_poker_engine::cfr::regret_match;
    let hero = hand("As", "Kh");
    let v1 = hand("Qc", "Qd");
    let v2 = hand("Jc", "Jd");
    let cfg = config();
    let index = InformationSets::new(cfg);
    let nonfaithful = regret_match([f64::from_bits(1), 1.0]).unwrap();
    assert_ne!(
        nonfaithful.probabilities()[0],
        1.0 - nonfaithful.probabilities()[1]
    );
    let original = FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let p = if key.position() == Position::BigBlind {
                    nonfaithful
                } else {
                    BinaryStrategy::uniform()
                };
                (key, p)
            }),
        )
        .unwrap(),
    );
    let mut work = ResponseBudget::new(20_000, 0).unwrap();
    let mut source =
        BoundedPayoffs::new(cfg, 0, |_| -> Result<Option<MatchupPayoff>, Infallible> {
            panic!()
        });
    // Reverse-complement mismatch is no longer a representation error. Check
    // retention directly; the actual unsupported operations below remain errors.
    let retained = original
        .profile()
        .action_policy(Position::BigBlind)
        .unwrap();
    assert_eq!(retained.probabilities(hero), nonfaithful.probabilities());
    assert_eq!(retained.fold_probability(hero), f64::from_bits(1));
    assert_eq!(work.used().pair_visits, 0);
    let p = policy(cfg, 0.5, 0.5);
    let other = GameConfig::new(SeatId::new(99), SeatId::new(42), 1000, 50, 100).unwrap();
    let mut wrong =
        BoundedPayoffs::new(other, 0, |_| -> Result<Option<MatchupPayoff>, Infallible> {
            panic!()
        });
    assert!(matches!(
        evaluate_information_set(
            &p,
            &observation(&p, Position::BigBlind, hero),
            &mut wrong,
            &mut work
        ),
        Err(ResponseError::Payoff(EvaluationError::Input(
            PayoffError::ConfigurationMismatch
        )))
    ));
    let invalid_obs = observation(&policy(other, 0.5, 0.5), Position::BigBlind, hero);
    assert!(matches!(
        evaluate_information_set(&p, &invalid_obs, &mut source, &mut work),
        Err(ResponseError::Profile(_))
    ));
    assert_eq!(work.used().pair_visits, 0);
    assert!(Profile::new(index.clone(), std::iter::empty()).is_err());
    assert!(MatchupPayoff::reference(cfg, PrivateDeal::new(hero, v1).unwrap(), f64::NAN).is_err());
    assert!(MatchupPayoff::reference(cfg, PrivateDeal::new(hero, v1).unwrap(), 1001.0).is_err());

    // Internal independent primary component retains positive subnormal reach.
    let tiny = regret_match([1.0, f64::from_bits(1)]).unwrap();
    let p = FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let strategy = if key.position() == Position::SmallBlindButton {
                    tiny
                } else {
                    BinaryStrategy::uniform()
                };
                (key, strategy)
            }),
        )
        .unwrap(),
    );
    let mut zero = BoundedPayoffs::new(cfg, 1225, |deal| -> Result<_, Infallible> {
        Ok(Some(MatchupPayoff::reference(cfg, deal, 0.0).unwrap()))
    });
    let r = evaluate_information_set(
        &p,
        &observation(&p, Position::BigBlind, hero),
        &mut zero,
        &mut work,
    )
    .unwrap();
    assert_eq!(r.reach(), f64::from_bits(1));
    assert_eq!(r.ordering(), ComputedOrdering::Primary);
    assert_eq!(zero.requests(), 1225);

    // Positive mass that cannot be represented after conditioning must fail.
    let p = FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let strategy =
                    if key.position() == Position::SmallBlindButton && key.own_hand() == v1 {
                        tiny
                    } else {
                        BinaryStrategy::new([1.0, 0.0]).unwrap()
                    };
                (key, strategy)
            }),
        )
        .unwrap(),
    );
    assert!(matches!(
        evaluate_information_set(
            &p,
            &observation(&p, Position::BigBlind, hero),
            &mut source,
            &mut work
        ),
        Err(ResponseError::Payoff(EvaluationError::Chance(_)))
    ));
    let tiny_scaled = regret_match([1.0, f64::from_bits(1)]).unwrap();
    let p = FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let strategy =
                    if key.position() == Position::SmallBlindButton && key.own_hand() == v1 {
                        tiny_scaled
                    } else if key.position() == Position::SmallBlindButton && key.own_hand() == v2 {
                        BinaryStrategy::new([0.0, 1.0]).unwrap()
                    } else {
                        BinaryStrategy::new([1.0, 0.0]).unwrap()
                    };
                (key, strategy)
            }),
        )
        .unwrap(),
    );
    let mut underflow = BoundedPayoffs::new(cfg, 2, |deal: PrivateDeal| -> Result<_, Infallible> {
        let u = if deal.hand(Position::SmallBlindButton) == v1 {
            -0.5
        } else {
            0.0
        };
        Ok(Some(MatchupPayoff::reference(cfg, deal, u).unwrap()))
    });
    assert!(matches!(
        evaluate_information_set(
            &p,
            &observation(&p, Position::BigBlind, hero),
            &mut underflow,
            &mut work
        ),
        Err(ResponseError::Payoff(
            EvaluationError::NumericalDynamicRangeUnsupported(_)
        ))
    ));
    assert_eq!(work.used().callback_attempts, 1227);
    assert_eq!(work.used().pair_visits, 3 * 1225);
    ledger(work.used(), 0);
}
fn policy(cfg: GameConfig, q: f64, c: f64) -> FrozenPolicy {
    let index = InformationSets::new(cfg);
    let p = Profile::new(
        index.clone(),
        index.keys().iter().cloned().map(|key| {
            let primary = if key.position() == Position::SmallBlindButton {
                q
            } else {
                c
            };
            (key, BinaryStrategy::new([1.0 - primary, primary]).unwrap())
        }),
    )
    .unwrap();
    FrozenPolicy::from_profile(p)
}
fn close(actual: f64, expected: f64) {
    // Predeclared primary-scale independent rational fixture tolerance.
    assert!((actual - expected).abs() <= 1e-7, "{actual} != {expected}");
}

#[test]
fn constants_have_complete_legal_unilateral_responses() {
    use study_poker_engine::verification::policy_value as pv;
    let cfg = config();
    let mut budget = ResponseBudget::new(0, 8000).unwrap();
    let mut terminal = pv::VerificationBudget::new(0, 20).unwrap();
    for (u, q, c, sb, bb, ordering) in [
        (0.0, 0.5, 0.5, 50.0, 25.0, ComputedOrdering::Primary),
        (-200.0, 0.5, 0.5, -50.0, 125.0, ComputedOrdering::Tie),
        (-200.0, 0.0, 1.0, -50.0, 50.0, ComputedOrdering::Fold),
    ] {
        let original = policy(cfg, q, c);
        let model = ReferenceModel::constant(cfg, u).unwrap();
        let baseline = pv::evaluate_analytic(&original, &model, &mut terminal).unwrap();
        for (position, expected) in [(Position::SmallBlindButton, sb), (Position::BigBlind, bb)] {
            let response = evaluate_analytic(&original, position, &model, &mut budget).unwrap();
            assert_eq!(response.rows().len(), 1326);
            assert_eq!(response.original().profile(), original.profile());
            assert_eq!(response.position(), position);
            assert_eq!(response.reference_identity(), Some(model.identity()));
            close(response.value().chips(), expected);
            let independent = pv::evaluate_analytic(
                &FrozenPolicy::from_profile(response.profile().clone()),
                &model,
                &mut terminal,
            )
            .unwrap();
            let verified = verify_response(&response, &independent, Some(1e-7)).unwrap();
            let gain = individual_gain(&response, &baseline, &verified, Some(1e-7)).unwrap();
            let expected_gain = if q == 0.0 {
                0.0
            } else if u == 0.0 {
                if position == Position::SmallBlindButton {
                    50.0
                } else {
                    25.0
                }
            } else if position == Position::SmallBlindButton {
                0.0
            } else {
                75.0
            };
            close(gain.gain().chips(), expected_gain);
            for row in response.rows() {
                assert_eq!(row.key().position(), position);
                assert_eq!(
                    response.profile().strategy(row.key()).unwrap(),
                    row.strategy()
                );
                if position == Position::SmallBlindButton {
                    assert_eq!(row.ordering(), ordering);
                    assert_eq!(row.fold().unwrap().chips(), -50.0);
                    close(
                        row.primary().unwrap().chips(),
                        if u == 0.0 {
                            50.0
                        } else if c == 1.0 {
                            -200.0
                        } else {
                            -50.0
                        },
                    );
                } else if q == 0.0 {
                    assert_eq!(row.ordering(), ComputedOrdering::Unreachable);
                    assert!(row.primary().is_none());
                    assert!(row.fold().is_none());
                    assert_eq!(row.reach(), 0.0);
                    assert_eq!(row.strategy().probabilities(), [1.0, 0.0]);
                } else {
                    assert_eq!(row.ordering(), ComputedOrdering::Primary);
                    assert_eq!(row.primary().unwrap().chips(), -u);
                    assert_eq!(row.fold().unwrap().chips(), -100.0);
                    assert_eq!(row.reach(), q);
                }
            }
            for key in original
                .profile()
                .index()
                .keys()
                .iter()
                .filter(|k| k.position() != position)
            {
                assert_eq!(
                    response.profile().strategy(key).unwrap(),
                    original.profile().strategy(key).unwrap()
                );
            }
        }
    }
    assert_eq!(budget.used().pair_visits, 0);
    assert_eq!(budget.used().callback_attempts, 0);
    assert_eq!(budget.used().analytic_terms, 7956);
    assert_eq!(terminal.used().analytic_terms, 9);
    ledger(budget.used(), 0);
    ledger(terminal.used(), 0);
}

#[test]
fn generated_average_responses_use_same_original_profile_without_training_side_effects() {
    use study_poker_engine::hu_cfr::results::{DeclaredSource, ProfileTarget, ResearchResult};
    use study_poker_engine::hu_cfr::{Budget, HuSolver, Limits};
    use study_poker_engine::verification::policy_value as pv;
    let mut solver = HuSolver::new(config());
    let model = ReferenceModel::constant(config(), -200.0).unwrap();
    let mut training = Budget::new(Limits {
        iterations: 3,
        pairs: 0,
        requests: 0,
        reference_terms: 7956,
    })
    .unwrap();
    let mut budget = ResponseBudget::new(0, 8000).unwrap();
    let mut terminal = pv::VerificationBudget::new(0, 20).unwrap();
    for (t, baseline_value, bb_value, sb_gain, bb_gain) in [
        (1, -50.0, 125.0, 0.0, 75.0),
        (2, -87.5, 125.0, 37.5, 37.5),
        (3, -250.0 / 3.0, 100.0, 100.0 / 3.0, 50.0 / 3.0),
    ] {
        solver.step_reference(&model, &mut training).unwrap();
        let before = solver.clone();
        let extracted =
            ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, None).unwrap();
        let original = FrozenPolicy::from_research(&extracted, ProfileTarget::Average).unwrap();
        let baseline = pv::evaluate_analytic(&original, &model, &mut terminal).unwrap();
        close(baseline.values()[0].chips(), baseline_value);
        for (position, expected, gain) in [
            (Position::SmallBlindButton, -50.0, sb_gain),
            (Position::BigBlind, bb_value, bb_gain),
        ] {
            let r = evaluate_analytic(&original, position, &model, &mut budget).unwrap();
            assert_eq!(r.original().relationship(), original.relationship());
            close(r.value().chips(), expected);
            let independent = pv::evaluate_analytic(
                &FrozenPolicy::from_profile(r.profile().clone()),
                &model,
                &mut terminal,
            )
            .unwrap();
            let verified = verify_response(&r, &independent, Some(1e-7)).unwrap();
            close(
                individual_gain(&r, &baseline, &verified, Some(1e-7))
                    .unwrap()
                    .gain()
                    .chips(),
                gain,
            );
        }
        assert_eq!(solver, before);
        assert_eq!(solver.completed_iterations(), t);
    }
    assert_eq!(budget.used().analytic_terms, 7956);
    assert_eq!(terminal.used().analytic_terms, 9);
    assert_eq!(training.used().reference_terms, 7956);
    assert_eq!(training.used().iterations, 3);
    assert_eq!(training.used().pairs, 0);
    assert_eq!(training.used().requests, 0);
    ledger(budget.used(), 0);
    ledger(terminal.used(), 0);
    ledger(
        VerificationWorkload {
            analytic_terms: training.used().reference_terms,
            ..VerificationWorkload::default()
        },
        training.used().iterations,
    );
}

#[test]
fn numerical_boundaries_preserve_explicit_uncertainty_and_precision_loss() {
    use study_poker_engine::hu_cfr::results::BbConversion;
    use study_poker_engine::verification::policy_value::NumericalStatus;
    let mut budget = ResponseBudget::new(0, 36_000).unwrap();
    for cfg in [
        GameConfig::new(SeatId::new(1), SeatId::new(2), 3, 1, 2).unwrap(),
        config(),
        GameConfig::new(SeatId::new(1), SeatId::new(2), 101, 3, 7).unwrap(),
        GameConfig::new(SeatId::new(1), SeatId::new(2), 1 << 52, 3, 7).unwrap(),
    ] {
        let original = policy(cfg, 1.0, 1.0);
        for u in [
            -(cfg.starting_stack() as f64),
            0.0,
            cfg.starting_stack() as f64,
        ] {
            for position in [Position::SmallBlindButton, Position::BigBlind] {
                let r = evaluate_analytic(
                    &original,
                    position,
                    &ReferenceModel::constant(cfg, u).unwrap(),
                    &mut budget,
                )
                .unwrap();
                let expected = if position == Position::SmallBlindButton {
                    u.max(-(cfg.posted_blind(position) as f64))
                } else {
                    (-u).max(-(cfg.posted_blind(position) as f64))
                };
                assert_eq!(r.value().chips(), expected);
                assert_eq!(
                    r.numerical_status(),
                    NumericalStatus::FixtureSpecificBoundsRequired
                );
                assert_eq!(r.engine_originated_equity_calculations(), 0);
            }
        }
    }
    // Exact computed maximum is preserved despite an unresolved numerical ranking.
    let r = evaluate_analytic(
        &policy(config(), 0.0, 1.0),
        Position::SmallBlindButton,
        &ReferenceModel::constant(config(), -50.0 + 1e-10).unwrap(),
        &mut budget,
    )
    .unwrap();
    assert_eq!(r.rows()[0].ordering(), ComputedOrdering::Primary);
    assert_eq!(
        r.rows()[0].ranking(Some(1e-7)).unwrap(),
        RankingStatus::Unresolved
    );
    assert!(r.value().chips() > -50.0);
    assert!(r.rows()[0].ranking(Some(f64::NAN)).is_err());
    let r = evaluate_analytic(
        &policy(config(), 1.0, 0.0),
        Position::BigBlind,
        &ReferenceModel::constant(config(), -f64::from_bits(1)).unwrap(),
        &mut budget,
    )
    .unwrap();
    assert_eq!(r.value().chips(), f64::from_bits(1));
    assert_eq!(r.value().big_blinds(), BbConversion::PrecisionLoss);
    assert_eq!(budget.used().analytic_terms, 34476);
    let mut exhausted = ResponseBudget::new(0, 0).unwrap();
    assert!(matches!(
        evaluate_analytic(
            &policy(config(), 0.5, 0.5),
            Position::SmallBlindButton,
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut exhausted
        ),
        Err(ResponseError::AnalyticCapacity)
    ));
    assert_eq!(exhausted.used().analytic_terms, 0);
    assert!(ResponseBudget::new(1_624_351, 0).is_err());
    assert!(ResponseBudget::new(0, 75_001).is_err());
    ledger(budget.used(), 0);
    ledger(exhausted.used(), 0);
}

#[test]
fn partition_responses_match_independent_terminal_values_and_individual_gains() {
    use study_poker_engine::verification::policy_value as pv;
    let anchor = Card::parse("As").unwrap();
    let index = InformationSets::new(config());
    let original = FrozenPolicy::from_profile(
        Profile::new(
            index.clone(),
            index.keys().iter().cloned().map(|key| {
                let group = usize::from(key.own_hand().mask() & anchor.mask() != 0);
                let p = if key.position() == Position::SmallBlindButton {
                    [0.25, 0.75][group]
                } else {
                    [0.5, 0.125][group]
                };
                (key, BinaryStrategy::new([1.0 - p, p]).unwrap())
            }),
        )
        .unwrap(),
    );
    let model =
        ReferenceModel::card_partition(config(), anchor, [[50.0, -200.0], [300.0, 0.0]]).unwrap();
    let mut budget = ResponseBudget::new(0, 6000).unwrap();
    let mut terminal = pv::VerificationBudget::new(0, 100).unwrap();
    let baseline = pv::evaluate_analytic(&original, &model, &mut terminal).unwrap();
    close(baseline.values()[0].chips(), -2675.0 / 208.0);
    for (position, expected, gain) in [
        (Position::SmallBlindButton, 4125.0 / 52.0, 1475.0 / 16.0),
        (Position::BigBlind, 475.0 / 26.0, 1125.0 / 208.0),
    ] {
        let r = evaluate_analytic(&original, position, &model, &mut budget).unwrap();
        for row in r.rows() {
            let group = usize::from(row.key().own_hand().mask() & anchor.mask() != 0);
            close(
                row.primary().unwrap().chips(),
                if position == Position::SmallBlindButton {
                    [74.5, 200.0][group]
                } else {
                    [-700.0 / 9.0, 200.0][group]
                },
            );
            close(
                row.reach(),
                if position == Position::SmallBlindButton {
                    1.0
                } else {
                    [0.27, 0.25][group]
                },
            );
            assert_eq!(row.ordering(), ComputedOrdering::Primary);
            assert_eq!(
                row.ranking(Some(1e-7)).unwrap(),
                RankingStatus::ResolvedWithinSuppliedBudget
            );
        }
        close(r.value().chips(), expected);
        if position == Position::BigBlind {
            close(r.sb_fold_contribution().chips(), 475.0 / 13.0);
        }
        let result = pv::evaluate_analytic(
            &FrozenPolicy::from_profile(r.profile().clone()),
            &model,
            &mut terminal,
        )
        .unwrap();
        let verified = verify_response(&r, &result, Some(1e-7)).unwrap();
        assert_eq!(
            verified.provenance(),
            ResponseProvenance::VerifiedSyntheticModel
        );
        assert_eq!(verified.within_budget(), Some(true));
        let g = individual_gain(&r, &baseline, &verified, Some(1e-7)).unwrap();
        close(g.gain().chips(), gain);
        assert_eq!(g.nonnegative_within_budget(), Some(true));
        let wrong =
            pv::evaluate_analytic(&policy(config(), 0.5, 0.5), &model, &mut terminal).unwrap();
        assert!(matches!(
            individual_gain(&r, &wrong, &verified, Some(1e-7)),
            Err(ResponseError::Identity)
        ));
        assert!(matches!(
            verify_response(&r, &wrong, Some(1e-7)),
            Err(ResponseError::Identity)
        ));
        let other = pv::evaluate_analytic(
            &FrozenPolicy::from_profile(r.profile().clone()),
            &ReferenceModel::card_partition(config(), anchor, [[0.0; 2]; 2]).unwrap(),
            &mut terminal,
        )
        .unwrap();
        assert!(matches!(
            verify_response(&r, &other, Some(1e-7)),
            Err(ResponseError::ModelMismatch)
        ));
        let wrong_model = pv::evaluate_analytic(
            &original,
            &ReferenceModel::card_partition(config(), anchor, [[0.0; 2]; 2]).unwrap(),
            &mut terminal,
        )
        .unwrap();
        assert!(matches!(
            individual_gain(&r, &wrong_model, &verified, Some(1e-7)),
            Err(ResponseError::ModelMismatch)
        ));
    }
    assert_eq!(budget.used().analytic_terms, 5202);
    assert_eq!(terminal.used().analytic_terms, 27);
    ledger(budget.used(), 0);
    ledger(terminal.used(), 0);
}

#[test]
fn complete_nonzero_supplied_prefixes_fail_atomically_with_consumed_work() {
    let index = InformationSets::new(config());
    let first = index.hands()[0];
    let positive = *index
        .hands()
        .iter()
        .find(|&&h| h.compatible(first))
        .unwrap();
    let p = custom(|h| f64::from(h == positive), |h| f64::from(h == positive));
    let original = p.profile().clone();
    let mut total = VerificationWorkload::default();
    for position in [Position::SmallBlindButton, Position::BigBlind] {
        let mut work = ResponseBudget::new(1225, 0).unwrap();
        let mut source = BoundedPayoffs::new(config(), 1, |deal| -> Result<_, Infallible> {
            Ok(Some(MatchupPayoff::reference(config(), deal, 0.0).unwrap()))
        });
        assert!(matches!(
            evaluate_supplied(&p, position, &mut source, &mut work),
            Err(ResponseError::TraversalCapacity)
        ));
        assert_eq!(source.requests(), 1);
        assert_eq!(work.used().pair_visits, 1225);
        assert_eq!(work.used().callback_attempts, 1);
        assert_eq!(p.profile(), &original);
        total.pair_visits += work.used().pair_visits;
        total.callback_attempts += work.used().callback_attempts;
        total.reference_callbacks += work.used().reference_callbacks;
    }
    ledger(total, 0);
}

#[test]
fn analytic_factoring_requires_only_the_fixed_opponent_to_be_group_uniform() {
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let model = ReferenceModel::constant(config(), 0.0).unwrap();
    let mut budget = ResponseBudget::new(0, 2652).unwrap();
    for (original, responder, unsupported, expected) in [
        (
            custom(|h| if h == hero { 0.25 } else { 0.0 }, |_| 0.5),
            Position::SmallBlindButton,
            Position::BigBlind,
            50.0,
        ),
        (
            custom(|_| 0.5, |h| if h == villain { 0.75 } else { 0.0 }),
            Position::BigBlind,
            Position::SmallBlindButton,
            25.0,
        ),
    ] {
        let before = budget.used();
        assert!(matches!(
            evaluate_analytic(&original, unsupported, &model, &mut budget),
            Err(ResponseError::UnsupportedProfile)
        ));
        assert_eq!(budget.used(), before);
        let response = evaluate_analytic(&original, responder, &model, &mut budget).unwrap();
        close(response.value().chips(), expected);
        assert_eq!(response.rows().len(), 1326);
        for key in original
            .profile()
            .index()
            .keys()
            .iter()
            .filter(|key| key.position() != responder)
        {
            assert_eq!(
                response.profile().strategy(key).unwrap(),
                original.profile().strategy(key).unwrap()
            );
        }
        let other = GameConfig::new(SeatId::new(99), SeatId::new(42), 1000, 50, 100).unwrap();
        let before = budget.used();
        assert!(matches!(
            evaluate_analytic(
                &original,
                responder,
                &ReferenceModel::constant(other, 0.0).unwrap(),
                &mut budget
            ),
            Err(ResponseError::Identity)
        ));
        assert_eq!(budget.used(), before);
    }
    assert_eq!(budget.used().analytic_terms, 2652);
    ledger(budget.used(), 0);
}
