use std::convert::Infallible;
use study_poker_engine::{
    cards::Card,
    chance::PrivateDeal,
    combos::Combo,
    fixed_policy::{BoundedPayoffs, EvaluationError, MatchupPayoff, PayoffError},
};
use study_poker_engine::{
    cfr::{BinaryStrategy, regret_match},
    combos::all_combos,
    game::{GameConfig, Position, SeatId},
    hu_cfr::*,
};
fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn binary(primary: f64) -> BinaryStrategy {
    BinaryStrategy::new([1.0 - primary, primary]).unwrap()
}
fn near(a: f64, b: f64, budget: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= budget,
        "actual={a:e}, expected={b:e}, budget={budget:e}"
    );
}
fn gamma(n: f64) -> f64 {
    let u = f64::EPSILON / 2.0;
    n * u / (1.0 - n * u)
}
fn chip_budget() -> f64 {
    (4e-12 + 64.0 * f64::EPSILON) * 1000.0
}
// <=1225 opponent terms, <=10 rounded products/reduction operations per term;
// gamma16384 conservatively covers that local reduction plus conversions.
// Explicit reach normalization error <=tau_p propagates as S*tau_p.
fn general_q_budget() -> f64 {
    (chip_budget() + 1000.0 * 1e-12 + gamma(16384.0) * 1000.0) / 1326.0
}
fn source(
    config: GameConfig,
    capacity: usize,
    value: impl Fn(PrivateDeal) -> f64,
) -> BoundedPayoffs<impl FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, Infallible>> {
    BoundedPayoffs::new(config, capacity, move |d| {
        Ok(Some(MatchupPayoff::reference(config, d, value(d)).unwrap()))
    })
}
fn config() -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
}
fn limits() -> Limits {
    Limits {
        iterations: 100,
        pairs: 4 * PAIRS,
        requests: 4 * PAIRS,
        reference_terms: 100 * 5304,
    }
}
fn profile(
    index: &InformationSets,
    f: impl Fn(Position, study_poker_engine::combos::Combo) -> BinaryStrategy,
) -> Profile {
    Profile::new(
        index.clone(),
        [Position::SmallBlindButton, Position::BigBlind]
            .into_iter()
            .flat_map(|p| index.hands().iter().map(move |h| (p, *h)))
            .map(|(p, h)| (index.key(p, h).clone(), f(p, h))),
    )
    .unwrap()
}
#[test]
fn canonical_bijection_complete_profiles_and_strict_configuration_identity() {
    let index = InformationSets::new(config());
    assert_eq!(index.hands().len(), 1326);
    assert_eq!(index.keys().len(), 2652);
    assert_eq!(index.hands(), all_combos().collect::<Vec<_>>());
    for (i, key) in index.keys().iter().enumerate() {
        assert_eq!(index.slot(key).unwrap(), i);
        let position = if i < HANDS {
            Position::SmallBlindButton
        } else {
            Position::BigBlind
        };
        assert_eq!(index.key(position, index.hands()[i % HANDS]), key);
    }
    let entries: Vec<_> = index
        .keys()
        .iter()
        .cloned()
        .map(|k| (k, BinaryStrategy::uniform()))
        .collect();
    assert!(matches!(
        Profile::new(index.clone(), entries[..SETS - 1].iter().cloned()),
        Err(HuError::Input(InputError::Incomplete))
    ));
    let mut dup = entries.clone();
    dup[SETS - 1] = dup[0].clone();
    assert!(matches!(
        Profile::new(index.clone(), dup),
        Err(HuError::Input(InputError::Duplicate))
    ));
    assert_eq!(
        Profile::new(index.clone(), entries.into_iter().rev()).unwrap(),
        Profile::uniform(index.clone())
    );
    let other =
        InformationSets::new(GameConfig::new(SeatId::new(17), SeatId::new(42), 101, 3, 7).unwrap());
    assert!(matches!(
        index.slot(&other.keys()[0]),
        Err(HuError::Input(InputError::Identity))
    ));
}
#[test]
fn action_policy_conversion_preserves_roles_and_tiny_mass() {
    let index = InformationSets::new(config());
    let uniform = Profile::uniform(index.clone());
    let sb = uniform.action_policy(Position::SmallBlindButton).unwrap();
    let bb = uniform.action_policy(Position::BigBlind).unwrap();
    assert_eq!(
        sb.role(),
        study_poker_engine::chance::PolicyRole::SmallBlindShove
    );
    assert_eq!(
        bb.role(),
        study_poker_engine::chance::PolicyRole::BigBlindCall
    );
    for h in index.hands() {
        assert_eq!(sb.probability(*h), 0.5);
        assert_eq!(bb.fold_probability(*h), 0.5);
    }
    let tiny = profile(&index, |_, _| regret_match([1e-20, 1.0]).unwrap());
    let retained = tiny.action_policy(Position::SmallBlindButton).unwrap();
    for h in index.hands() {
        assert_eq!(retained.fold_probability(*h), 1e-20);
    }
    assert!(tiny.strategy(&index.keys()[0]).unwrap().probabilities()[0] > 0.0);
}

#[test]
fn aud02_decimal_and_internal_pairs_survive_profile_conversion() {
    let index = InformationSets::new(config());
    for pair in [
        [0.1, 0.9],
        [0.2, 0.8],
        [1.0 / 6.0, 5.0 / 6.0],
        [0.5, 0.5],
        [0.0, 1.0],
        [1.0, 0.0],
    ] {
        let strategy = BinaryStrategy::new(pair).unwrap();
        let p = profile(&index, |_, _| strategy);
        for (position, role) in [
            (
                Position::SmallBlindButton,
                study_poker_engine::chance::PolicyRole::SmallBlindShove,
            ),
            (
                Position::BigBlind,
                study_poker_engine::chance::PolicyRole::BigBlindCall,
            ),
        ] {
            let converted = p.action_policy(position).unwrap();
            assert_eq!(converted.role(), role);
            for h in index.hands() {
                assert_eq!(
                    [converted.fold_probability(*h), converted.probability(*h)],
                    strategy.probabilities()
                );
            }
        }
    }
    for regrets in [
        [1e-20, 1.0],
        [1.0, 1e-20],
        [f64::from_bits(1), 1.0],
        [1.0, f64::from_bits(1)],
        [1.0, 9.0],
    ] {
        let strategy = regret_match(regrets).unwrap();
        let p = profile(&index, |_, _| strategy);
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            let converted = p.action_policy(position).unwrap();
            for h in index.hands() {
                assert_eq!(
                    [converted.fold_probability(*h), converted.probability(*h)],
                    strategy.probabilities()
                );
            }
        }
    }
}
#[test]
fn explicit_task_limits_are_validated_and_counters_start_empty() {
    let budget = Budget::new(limits()).unwrap();
    assert_eq!(budget.used(), Workload::default());
    assert_eq!(budget.used().engine_equity_calculations(), 0);
    for invalid in [
        Limits {
            iterations: 101,
            ..limits()
        },
        Limits {
            pairs: 4 * PAIRS + 1,
            ..limits()
        },
        Limits {
            requests: 4 * PAIRS + 1,
            ..limits()
        },
        Limits {
            reference_terms: 530401,
            ..limits()
        },
    ] {
        assert!(matches!(
            Budget::new(invalid),
            Err(HuError::Input(InputError::Workload))
        ));
    }
}

#[test]
fn actual_general_complete_constant_nonconstant_and_zero_coefficient_paths() {
    let index = InformationSets::new(config());
    let mut budget = Budget::new(limits()).unwrap();
    let uniform = Profile::uniform(index.clone());
    let mut constant = source(config(), PAIRS as usize, |_| -200.0);
    let mut general_solver = HuSolver::new(config());
    let s = general_solver
        .step_general(&mut constant, &mut budget)
        .unwrap();
    assert_eq!(s.used_profile(), &uniform);
    for (i, key) in index.keys().iter().enumerate() {
        let expected = if i < HANDS {
            [-50.0 / 1326.0, -50.0 / 1326.0]
        } else {
            [-50.0 / 1326.0, 100.0 / 1326.0]
        };
        for (actual, expected) in s.values(key).unwrap().q.into_iter().zip(expected) {
            near(actual, expected, general_q_budget());
        }
        near(
            s.values(key).unwrap().counterfactual_reach,
            if i < HANDS {
                1.0 / 1326.0
            } else {
                0.5 / 1326.0
            },
            1e-15,
        );
        assert_eq!(
            general_solver.local(key).unwrap().current().probabilities(),
            if i < HANDS { [0.5, 0.5] } else { [0.0, 1.0] }
        );
    }
    near(s.whole_chips()[0], -50.0, chip_budget());
    assert_eq!(constant.requests(), PAIRS as usize);
    assert_eq!(s.origin(), InputOrigin::Reference);
    let anchor = Card::parse("As").unwrap().mask();
    let group = |h: Combo| usize::from(h.mask() & anchor != 0);
    let p = profile(&index, |pos, h| {
        binary(match pos {
            Position::SmallBlindButton => [0.25, 0.75][group(h)],
            Position::BigBlind => [0.5, 0.125][group(h)],
        })
    });
    let payoff = [[50.0, -200.0], [300.0, 0.0]];
    let mut nonconstant = source(config(), PAIRS as usize, |d| {
        payoff[group(d.hand(Position::SmallBlindButton))][group(d.hand(Position::BigBlind))]
    });
    let s = evaluate_general(&p, &mut nonconstant, &mut budget).unwrap();
    let mut whole = 0.0;
    for g in 0..2 {
        let counts = if g == 0 {
            [1176.0, 49.0]
        } else {
            [1225.0, 0.0]
        };
        let sizes = [1275.0, 51.0];
        let sb_shove = (counts[0] * (0.5 * 100.0 + 0.5 * payoff[g][0])
            + counts[1] * (0.875 * 100.0 + 0.125 * payoff[g][1]))
            / 1624350.0;
        let bb_fold = -(counts[0] * 0.25 + counts[1] * 0.75) * 100.0 / 1624350.0;
        let bb_call =
            -(counts[0] * 0.25 * payoff[0][g] + counts[1] * 0.75 * payoff[1][g]) / 1624350.0;
        for h in index.hands().iter().copied().filter(|h| group(*h) == g) {
            let sb = s.values(index.key(Position::SmallBlindButton, h)).unwrap();
            let bb = s.values(index.key(Position::BigBlind, h)).unwrap();
            near(sb.q[1], sb_shove, general_q_budget());
            near(bb.q[0], bb_fold, general_q_budget());
            near(bb.q[1], bb_call, general_q_budget());
        }
        whole +=
            sizes[g] * ((1.0 - [0.25, 0.75][g]) * (-50.0 / 1326.0) + [0.25, 0.75][g] * sb_shove);
    }
    near(s.whole_chips()[0], whole, chip_budget());
    assert_eq!(s.whole_chips()[0] + s.whole_chips()[1], 0.0);
    let mut analytic_budget = Budget::new(limits()).unwrap();
    let model =
        ReferenceModel::card_partition(config(), Card::parse("As").unwrap(), payoff).unwrap();
    let factored = evaluate_reference(&p, &model, &mut analytic_budget).unwrap();
    for key in index.keys() {
        for (a, b) in s
            .values(key)
            .unwrap()
            .q
            .into_iter()
            .zip(factored.values(key).unwrap().q)
        {
            near(a, b, general_q_budget());
        }
    }
    near(factored.whole_chips()[0], whole, chip_budget());
    assert_eq!(analytic_budget.used().pairs, 0);
    assert_eq!(analytic_budget.used().requests, 0);
    assert_eq!(analytic_budget.used().reference_terms, 5202);
    assert_eq!(nonconstant.requests(), PAIRS as usize);
    let zero = profile(&index, |_, _| binary(0.0));
    let mut none = BoundedPayoffs::new(
        config(),
        0,
        |_| -> Result<Option<MatchupPayoff>, Infallible> { panic!("q=c=0 has no required payoff") },
    );
    let s = evaluate_general(&zero, &mut none, &mut budget).unwrap();
    near(s.whole_chips()[0], -50.0, chip_budget());
    assert_eq!(s.origin(), InputOrigin::NoShowdownInput);
    assert_eq!(budget.used().pairs, 3 * PAIRS);
    assert_eq!(budget.used().requests, 2 * PAIRS);
    println!("general complete tests: {:?}", budget.used());
}

#[test]
fn selected_historical_composition_and_forced_action_requirements() {
    let index = InformationSets::new(config());
    let hero = hand("As", "Kh");
    let villain = hand("Qc", "Qd");
    let p = profile(&index, |pos, h| {
        binary(if pos == Position::SmallBlindButton && h == hero {
            0.25
        } else if pos == Position::BigBlind && h == villain {
            0.75
        } else {
            0.0
        })
    });
    let u = -15335500.0 / 107019.0;
    let mut src = source(config(), 2, |d| {
        assert_eq!(d, PrivateDeal::new(hero, villain).unwrap());
        u
    });
    let mut budget = Budget::new(limits()).unwrap();
    let sb =
        evaluate_selected(&p, Position::SmallBlindButton, hero, &mut src, &mut budget).unwrap();
    let bb = evaluate_selected(&p, Position::BigBlind, villain, &mut src, &mut budget).unwrap();
    near(
        sb.q[1],
        (1224.0 * 100.0 + 0.25 * 100.0 + 0.75 * u) / 1624350.0,
        general_q_budget(),
    );
    near(bb.q[1], -0.25 * u / 1624350.0, general_q_budget());
    near(sb.counterfactual_reach, 1.0 / 1326.0, 1e-15);
    near(bb.counterfactual_reach, 0.25 / 1624350.0, 1e-18);
    near(bb.q[0], -25.0 / 1624350.0, general_q_budget());
    assert_eq!(src.requests(), 2);
    assert_eq!(budget.used().pairs, 2450);
    for (q, c) in [(0.0, 1.0), (1.0, 0.0)] {
        let p = profile(&index, |pos, _| {
            binary(if pos == Position::SmallBlindButton {
                q
            } else {
                c
            })
        });
        let mut missing = BoundedPayoffs::new(config(), 1, |_| Ok::<_, Infallible>(None));
        assert!(matches!(
            evaluate_general(&p, &mut missing, &mut budget),
            Err(HuError::Payoff(EvaluationError::MissingPayoff { .. }))
        ));
        assert_eq!(missing.requests(), 1);
    }
    println!("selected and union failures: {:?}", budget.used());
}

#[test]
fn payoff_and_traversal_budget_failures_remain_typed_and_consumed() {
    let p = Profile::uniform(InformationSets::new(config()));
    let mut budget = Budget::new(limits()).unwrap();
    let mut late = BoundedPayoffs::new(config(), 10, {
        let mut calls = 0;
        move |d| {
            calls += 1;
            Ok::<_, u8>(if calls == 4 {
                None
            } else {
                Some(MatchupPayoff::reference(config(), d, 0.0).unwrap())
            })
        }
    });
    assert!(matches!(
        evaluate_general(&p, &mut late, &mut budget),
        Err(HuError::Payoff(EvaluationError::MissingPayoff { .. }))
    ));
    assert_eq!(late.requests(), 4);
    assert_eq!(budget.used().pairs, 4);
    let wrong = GameConfig::new(SeatId::new(17), SeatId::new(42), 101, 3, 7).unwrap();
    let mut wrong_config = source(wrong, 1, |_| 0.0);
    assert!(matches!(
        evaluate_general(&p, &mut wrong_config, &mut budget),
        Err(HuError::Payoff(EvaluationError::Input(
            PayoffError::ConfigurationMismatch
        )))
    ));
    assert_eq!(wrong_config.requests(), 0);
    let mut wrong_match = BoundedPayoffs::new(config(), 1, |_| {
        Ok::<_, u8>(Some(
            MatchupPayoff::reference(
                config(),
                PrivateDeal::new(hand("As", "Kh"), hand("Qc", "Qd")).unwrap(),
                0.0,
            )
            .unwrap(),
        ))
    });
    assert!(matches!(
        evaluate_general(&p, &mut wrong_match, &mut budget),
        Err(HuError::Payoff(EvaluationError::Input(
            PayoffError::MatchupMismatch
        )))
    ));
    let mut provider = BoundedPayoffs::new(config(), 1, |_| Err::<Option<MatchupPayoff>, _>(77_u8));
    assert!(matches!(
        evaluate_general(&p, &mut provider, &mut budget),
        Err(HuError::Payoff(EvaluationError::Provider(77)))
    ));
    let mut exhausted = source(config(), 0, |_| 0.0);
    assert!(matches!(
        evaluate_general(&p, &mut exhausted, &mut budget),
        Err(HuError::Payoff(EvaluationError::WorkloadExceeded { .. }))
    ));
    assert_eq!(exhausted.requests(), 0);
    let mut low = Budget::new(Limits {
        pairs: PAIRS - 1,
        ..limits()
    })
    .unwrap();
    let mut src = source(config(), 1, |_| 0.0);
    assert!(matches!(
        evaluate_general(&p, &mut src, &mut low),
        Err(HuError::Input(InputError::Workload))
    ));
    assert_eq!(src.requests(), 0);
    assert_eq!(low.used().pairs, 0);
    println!("failure prefixes: {:?}", budget.used());
}

#[test]
fn analytic_models_validate_inputs_blockers_endpoints_and_profile_capability() {
    for (stack, small, big) in [(3, 1, 2), (1000, 50, 100), (101, 3, 7), (1_u64 << 52, 3, 7)] {
        let cfg = GameConfig::new(SeatId::new(17), SeatId::new(42), stack, small, big).unwrap();
        let index = InformationSets::new(cfg);
        let p = Profile::uniform(index.clone());
        for u in [0.0, -(stack as f64), stack as f64] {
            let model = ReferenceModel::constant(cfg, u).unwrap();
            let mut budget = Budget::new(limits()).unwrap();
            let s = evaluate_reference(&p, &model, &mut budget).unwrap();
            let tolerance = (4e-12 + 64.0 * f64::EPSILON) * stack as f64;
            for (i, key) in index.keys().iter().enumerate() {
                let expected = if i < HANDS {
                    [-(small as f64) / 1326.0, (big as f64 + u) / 2652.0]
                } else {
                    [-(big as f64) / 2652.0, -u / 2652.0]
                };
                for (a, b) in s.values(key).unwrap().q.into_iter().zip(expected) {
                    near(a, b, tolerance / 1326.0);
                }
            }
            near(
                s.whole_chips()[0],
                -0.5 * small as f64 + 0.25 * (big as f64 + u),
                tolerance,
            );
            assert_eq!(budget.used().reference_terms, 2652);
            assert_eq!(budget.used().pairs, 0);
            assert_eq!(s.origin(), InputOrigin::Reference);
        }
        for bad in [
            f64::NAN,
            f64::INFINITY,
            -(stack as f64) * 2.0,
            stack as f64 * 2.0,
        ] {
            assert!(matches!(
                ReferenceModel::constant(cfg, bad),
                Err(HuError::Input(InputError::ReferenceValue))
            ));
        }
    }
    let index = InformationSets::new(config());
    let anchor = Card::parse("As").unwrap();
    let p = profile(&index, |pos, h| {
        binary(
            if pos == Position::BigBlind && h.mask() & anchor.mask() != 0 {
                1.0
            } else {
                0.0
            },
        )
    });
    let model =
        ReferenceModel::card_partition(config(), anchor, [[50.0, -200.0], [300.0, 0.0]]).unwrap();
    let mut budget = Budget::new(limits()).unwrap();
    let s = evaluate_reference(&p, &model, &mut budget).unwrap();
    near(
        s.values(index.key(Position::SmallBlindButton, hand("As", "Kh")))
            .unwrap()
            .q[1],
        100.0 / 1326.0,
        general_q_budget(),
    );
    assert_eq!(
        s.values(index.key(Position::SmallBlindButton, hand("As", "Kh")))
            .unwrap()
            .opponent_action_mass,
        0.0
    );
    let queen = s
        .values(index.key(Position::SmallBlindButton, hand("Qc", "Qd")))
        .unwrap();
    near(queen.opponent_action_mass, 49.0 / 1225.0, 1e-12);
    near(
        queen.q[1],
        (1176.0 * 100.0 - 49.0 * 200.0) / 1624350.0,
        general_q_budget(),
    );
    let single = profile(&index, |_, h| {
        binary(if h == hand("As", "Kh") { 1.0 } else { 0.0 })
    });
    let before = budget.used();
    assert!(matches!(
        evaluate_reference(
            &single,
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut budget
        ),
        Err(HuError::Input(InputError::ReferenceProfile))
    ));
    assert_eq!(budget.used(), before);
    let mut no_terms = Budget::new(Limits {
        reference_terms: 0,
        ..limits()
    })
    .unwrap();
    assert!(matches!(
        evaluate_reference(&Profile::uniform(index), &model, &mut no_terms),
        Err(HuError::Input(InputError::Workload))
    ));
    assert_eq!(no_terms.used().reference_terms, 0);
}

fn hu_budgets(rho: f64) -> (f64, f64, f64) {
    let u = f64::EPSILON / 2.0;
    let g4 = 4.0 * u / (1.0 - 4.0 * u);
    let tau = (4e-12 + 64.0 * f64::EPSILON) * 1000.0;
    let q = rho * tau + g4 * rho * (1000.0 + tau);
    let v = q + g4 * rho * 1000.0;
    (q, v, q + v + u * 2.0 * rho * 1000.0)
}
#[test]
fn all_2652_sets_match_zero_and_three_step_negative_reference_through_global_solver() {
    let k = 1.0 / 1326.0;
    let mut zero = HuSolver::new(config());
    let mut budget = Budget::new(limits()).unwrap();
    let uniform = zero.current_profile();
    assert_eq!(zero.average_profile().unwrap(), None);
    let s = zero
        .step_reference(
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut budget,
        )
        .unwrap();
    for (i, key) in zero.index().keys().iter().enumerate() {
        let local = zero.local(key).unwrap();
        let expected = if i < HANDS {
            [-50.0, 50.0]
        } else {
            [-50.0, 0.0]
        };
        for (a, b) in s.values(key).unwrap().q.into_iter().zip(expected) {
            near(a, b * k, hu_budgets(k).0);
        }
        assert_eq!(local.current().probabilities(), [0.0, 1.0]);
        assert_eq!(local.averages().numerator(), [0.5, 0.5]);
        assert_eq!(local.averages().denominator(), 1.0);
    }
    near(s.whole_chips()[0], 0.0, chip_budget());
    assert_eq!(s.used_profile(), &uniform);
    let mut solver = HuSolver::new(config());
    let model = ReferenceModel::constant(config(), -200.0).unwrap();
    let mut budget = Budget::new(limits()).unwrap();
    for t in 1..=3 {
        let used = solver.current_profile();
        let snapshot = solver.step_reference(&model, &mut budget).unwrap();
        assert_eq!(snapshot.used_profile(), &used);
        assert_eq!(solver.completed_iterations(), t);
        let avg = solver.average_profile().unwrap().unwrap();
        for (i, key) in solver.index().keys().iter().enumerate() {
            let sb = i < HANDS;
            let local = solver.local(key).unwrap();
            let values = snapshot.values(key).unwrap();
            let rho = if sb {
                k
            } else if t <= 2 {
                k / 2.0
            } else {
                0.0
            };
            let (bq, bv, br) = hu_budgets(rho);
            let (q, v, r, total, next, average) = match (sb, t) {
                (true, 1) => (
                    [-50.0, -50.0],
                    -50.0,
                    [0.0, 0.0],
                    [0.0, 0.0],
                    [0.5, 0.5],
                    [0.5, 0.5],
                ),
                (false, 1) => (
                    [-50.0, 100.0],
                    25.0,
                    [-75.0, 75.0],
                    [-75.0, 75.0],
                    [0.0, 1.0],
                    [0.5, 0.5],
                ),
                (true, 2) => (
                    [-50.0, -200.0],
                    -125.0,
                    [75.0, -75.0],
                    [75.0, -75.0],
                    [1.0, 0.0],
                    [0.5, 0.5],
                ),
                (false, 2) => (
                    [-50.0, 100.0],
                    100.0,
                    [-150.0, 0.0],
                    [-225.0, 75.0],
                    [0.0, 1.0],
                    [0.25, 0.75],
                ),
                (true, 3) => (
                    [-50.0, -200.0],
                    -50.0,
                    [0.0, -150.0],
                    [75.0, -225.0],
                    [1.0, 0.0],
                    [2.0 / 3.0, 1.0 / 3.0],
                ),
                (false, 3) => (
                    [0.0, 0.0],
                    0.0,
                    [0.0, 0.0],
                    [-225.0, 75.0],
                    [0.0, 1.0],
                    [1.0 / 6.0, 5.0 / 6.0],
                ),
                _ => unreachable!(),
            };
            let ev = study_poker_engine::cfr::CounterfactualEvaluation::new(
                used.strategy(key).unwrap(),
                values.q,
            )
            .unwrap();
            near(ev.value(), v * k, bv);
            near(values.counterfactual_reach, rho, 1e-12 * rho);
            let history = if sb {
                [[0.0_f64, 0.0], [75.0, -75.0], [0.0, -150.0]]
            } else {
                [[-75.0, 75.0], [-150.0, 0.0], [0.0, 0.0]]
            };
            let cumulative_budget = (1..=t)
                .map(|step| {
                    hu_budgets(if sb {
                        k
                    } else if step <= 2 {
                        k / 2.0
                    } else {
                        0.0
                    })
                    .2
                })
                .sum::<f64>();
            for a in 0..2 {
                near(values.q[a], q[a] * k, bq);
                near(ev.regrets()[a], r[a] * k, br);
                near(
                    local.regrets().values()[a],
                    total[a] * k,
                    cumulative_budget
                        + gamma((t - 1) as f64)
                            * history
                                .iter()
                                .take(t as usize)
                                .map(|r| r[a].abs() * k)
                                .sum::<f64>(),
                );
                near(local.current().probabilities()[a], next[a], 1e-12);
            }
            for (actual, expected) in avg
                .strategy(key)
                .unwrap()
                .probabilities()
                .into_iter()
                .zip(average)
            {
                near(actual, expected, 1e-12);
            }
            assert_eq!(local.completed_updates(), t);
            assert_eq!(local.averages().denominator(), t as f64);
            if !sb && t == 3 {
                assert_eq!(values.opponent_action_mass, 0.0);
            }
        }
        near(
            snapshot.whole_chips()[0],
            if t == 2 { -125.0 } else { -50.0 },
            chip_budget(),
        );
    }
    assert_eq!(budget.used().iterations, 3);
    assert_eq!(budget.used().pairs, 0);
    assert_eq!(budget.used().requests, 0);
    assert_eq!(budget.used().reference_terms, 3 * 2652);
}

#[test]
fn failed_general_iteration_preserves_solver_and_retains_provider_usage() {
    let mut solver = HuSolver::new(config());
    let before = solver.clone();
    let mut budget = Budget::new(limits()).unwrap();
    let mut missing = BoundedPayoffs::new(config(), 4, {
        let mut n = 0;
        move |d| {
            n += 1;
            Ok::<_, Infallible>(if n == 4 {
                None
            } else {
                Some(MatchupPayoff::reference(config(), d, 0.0).unwrap())
            })
        }
    });
    assert!(matches!(
        solver.step_general(&mut missing, &mut budget),
        Err(HuError::Payoff(EvaluationError::MissingPayoff { .. }))
    ));
    assert_eq!(solver, before);
    assert_eq!(budget.used().requests, 4);
    assert_eq!(budget.used().pairs, 4);
    assert_eq!(budget.used().iterations, 0);
}

#[test]
fn independent_pe4_paths_confirm_conditional_scaling_and_zero_sum_identities() {
    use study_poker_engine::{
        fixed_policy::{BbEvaluation, evaluate_bb, evaluate_sb},
        game::{Action, GameState},
        information::Observation,
    };
    let index = InformationSets::new(config());
    let p = profile(&index, |pos, _| {
        binary(if pos == Position::SmallBlindButton {
            0.25
        } else {
            0.75
        })
    });
    let sb_policy = p.action_policy(Position::SmallBlindButton).unwrap();
    let bb_policy = p.action_policy(Position::BigBlind).unwrap();
    let mut budget = Budget::new(limits()).unwrap();
    let snapshot = evaluate_reference(
        &p,
        &ReferenceModel::constant(config(), -200.0).unwrap(),
        &mut budget,
    )
    .unwrap();
    let sb_state = GameState::new(config()).unwrap();
    let bb_state = sb_state
        .apply_action(config().seat(Position::SmallBlindButton), Action::Shove)
        .unwrap();
    let mut sb_sum = 0.0;
    let mut bb_sum = 0.0;
    for (i, key) in index.keys().iter().enumerate() {
        let q = snapshot.values(key).unwrap().q;
        let v = study_poker_engine::cfr::CounterfactualEvaluation::new(p.strategy(key).unwrap(), q)
            .unwrap()
            .value();
        if i < HANDS { sb_sum += v } else { bb_sum += v }
    }
    near(sb_sum, snapshot.whole_chips()[0], chip_budget());
    near(
        bb_sum + 0.75 * 50.0,
        snapshot.whole_chips()[1],
        chip_budget(),
    );
    for own in [hand("As", "Kh"), hand("Qc", "Qd")] {
        let sb_obs =
            Observation::new(&sb_state, config().seat(Position::SmallBlindButton), own).unwrap();
        let bb_obs = Observation::new(&bb_state, config().seat(Position::BigBlind), own).unwrap();
        let mut source_sb = source(config(), 1225, |_| -200.0);
        let mut source_bb = source(config(), 1225, |_| -200.0);
        let sb = evaluate_sb(&sb_obs, &bb_policy, Some(&sb_policy), &mut source_sb).unwrap();
        let BbEvaluation::Reachable(bb) =
            evaluate_bb(&bb_obs, &sb_policy, Some(&bb_policy), &mut source_bb).unwrap()
        else {
            panic!("positive opponent reach")
        };
        let qsb = snapshot.values(&sb_obs.information_set()).unwrap().q;
        let qbb = snapshot.values(&bb_obs.information_set()).unwrap().q;
        near(qsb[0], sb.fold().chips() / 1326.0, general_q_budget());
        near(qsb[1], sb.shove().chips() / 1326.0, general_q_budget());
        near(
            qbb[0],
            bb.shove_reach() * bb.fold().chips() / 1326.0,
            general_q_budget(),
        );
        near(
            qbb[1],
            bb.shove_reach() * bb.call().chips() / 1326.0,
            general_q_budget(),
        );
    }
}

#[test]
fn bounded_analytic_100_iteration_reference_trajectory() {
    let mut solver = HuSolver::new(config());
    let model = ReferenceModel::constant(config(), -200.0).unwrap();
    let mut budget = Budget::new(limits()).unwrap();
    for target in [1, 2, 3, 10, 100] {
        let mut last = None;
        while solver.completed_iterations() < target {
            last = Some(solver.step_reference(&model, &mut budget).unwrap());
        }
        let avg = solver.average_profile().unwrap().unwrap();
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            let converted = avg.action_policy(position).unwrap();
            for key in solver
                .index()
                .keys()
                .iter()
                .filter(|k| k.position() == position)
            {
                assert_eq!(
                    converted.probabilities(key.own_hand()),
                    avg.strategy(key).unwrap().probabilities()
                );
            }
        }
        let value = evaluate_reference(&avg, &model, &mut budget)
            .unwrap()
            .whole_chips();
        for (i, key) in solver.index().keys().iter().enumerate() {
            let local = solver.local(key).unwrap();
            assert_eq!(local.completed_updates(), target);
            assert_eq!(local.averages().denominator(), target as f64);
            let current = local.current().probabilities();
            let average = avg.strategy(key).unwrap().probabilities();
            for distribution in [current, average] {
                for p in distribution {
                    assert!(p.is_finite() && (0.0..=1.0).contains(&p));
                }
                near(distribution[0] + distribution[1], 1.0, 1e-12);
            }
            if target >= 3 {
                near(
                    average[1],
                    if i < HANDS {
                        1.0 / target as f64
                    } else {
                        1.0 - 0.5 / target as f64
                    },
                    1e-12,
                );
            }
        }
        let first = solver.index().keys()[0].clone();
        let bb = solver.index().keys()[HANDS].clone();
        println!(
            "HU CHECKPOINT T={target} frozen_whole={:?} average_whole={value:?} SB={:?} BB={:?} usage={:?}",
            last.unwrap().whole_chips(),
            solver.local(&first).unwrap(),
            solver.local(&bb).unwrap(),
            budget.used()
        );
        near(
            value[0],
            if target == 1 {
                -50.0
            } else {
                -50.0 - 150.0 / target as f64 + 150.0 / (target * target) as f64
            },
            chip_budget(),
        );
    }
    assert_eq!(budget.used().iterations, 100);
    assert_eq!(budget.used().pairs, 0);
    assert_eq!(budget.used().requests, 0);
    assert_eq!(budget.used().reference_terms, 105 * 2652);
    println!(
        "HU STATE bytes={} local_size={} total_sets={}",
        std::mem::size_of::<study_poker_engine::cfr::LocalCfrState>() * SETS,
        std::mem::size_of::<study_poker_engine::cfr::LocalCfrState>(),
        SETS
    );
}

#[test]
fn selected_forced_values_do_not_compute_unused_own_reach_products() {
    let index = InformationSets::new(config());
    let tiny = regret_match([1.0, f64::from_bits(1)]).unwrap();
    let p = profile(&index, |pos, _| {
        if pos == Position::SmallBlindButton {
            tiny
        } else {
            binary(0.999)
        }
    });
    let mut src = source(config(), 1225, |_| 0.0);
    let mut budget = Budget::new(limits()).unwrap();
    let value = evaluate_selected(
        &p,
        Position::SmallBlindButton,
        hand("As", "Kh"),
        &mut src,
        &mut budget,
    )
    .unwrap();
    near(
        value.q[1],
        (1.0 - 0.999) * 100.0 / 1326.0,
        general_q_budget(),
    );
    assert_eq!(budget.used().pairs, 1225);
    assert_eq!(src.requests(), 1225);
}

#[test]
fn cumulative_request_capacity_and_invalid_payloads_fail_before_extra_callbacks() {
    let p = Profile::uniform(InformationSets::new(config()));
    let mut budget = Budget::new(Limits {
        pairs: PAIRS,
        requests: 1,
        ..limits()
    })
    .unwrap();
    let mut src = source(config(), 10, |_| 0.0);
    assert!(matches!(
        evaluate_general(&p, &mut src, &mut budget),
        Err(HuError::Input(InputError::Workload))
    ));
    assert_eq!(src.requests(), 1);
    assert_eq!(budget.used().pairs, 2);
    let before = budget.used();
    assert!(matches!(
        evaluate_general(&p, &mut src, &mut budget),
        Err(HuError::Input(InputError::Workload))
    ));
    assert_eq!(budget.used(), before);
    assert_eq!(src.requests(), 1);
    let other = GameConfig::new(SeatId::new(17), SeatId::new(42), 101, 3, 7).unwrap();
    let mut budget = Budget::new(limits()).unwrap();
    let mut invalid = BoundedPayoffs::new(config(), 1, move |d| {
        Ok::<_, Infallible>(Some(MatchupPayoff::reference(other, d, 0.0).unwrap()))
    });
    assert!(matches!(
        evaluate_general(&p, &mut invalid, &mut budget),
        Err(HuError::Payoff(EvaluationError::Input(
            PayoffError::ConfigurationMismatch
        )))
    ));
    assert_eq!(invalid.requests(), 1);
    for value in [f64::NAN, f64::INFINITY, -1001.0, 1001.0] {
        assert_eq!(
            MatchupPayoff::reference(
                config(),
                PrivateDeal::new(hand("As", "Kh"), hand("Qc", "Qd")).unwrap(),
                value
            ),
            Err(PayoffError::InvalidValue)
        );
    }
    println!("capacity/payload failure pairs=3 callbacks=2");
}

#[test]
fn hidden_opponent_changes_neither_identity_lookup_nor_distribution_values() {
    use study_poker_engine::{game::GameState, information::InternalGameContext};
    let index = InformationSets::new(config());
    let p = Profile::uniform(index.clone());
    let hero = hand("As", "Kh");
    let state = GameState::new(config()).unwrap();
    let keys: Vec<_> = [hand("Qc", "Qd"), hand("Jc", "Td")]
        .into_iter()
        .map(|bb| {
            InternalGameContext::new(state.clone(), PrivateDeal::new(hero, bb).unwrap())
                .unwrap()
                .observation(config().seat(Position::SmallBlindButton))
                .unwrap()
                .information_set()
        })
        .collect();
    assert_eq!(keys[0], keys[1]);
    assert_eq!(index.slot(&keys[0]).unwrap(), index.slot(&keys[1]).unwrap());
    assert_eq!(p.strategy(&keys[0]).unwrap(), p.strategy(&keys[1]).unwrap());
    let mut budget = Budget::new(limits()).unwrap();
    let s = evaluate_reference(
        &p,
        &ReferenceModel::constant(config(), -200.0).unwrap(),
        &mut budget,
    )
    .unwrap();
    assert_eq!(s.values(&keys[0]).unwrap().q, s.values(&keys[1]).unwrap().q);
    let mut solver = HuSolver::new(config());
    solver
        .step_reference(
            &ReferenceModel::constant(config(), -200.0).unwrap(),
            &mut budget,
        )
        .unwrap();
    assert_eq!(
        solver.local(&keys[0]).unwrap().averages(),
        solver.local(&keys[1]).unwrap().averages()
    );
}
