use std::cell::RefCell;
use std::error::Error;
use std::fmt;
use std::rc::Rc;
use study_poker_engine::cards::Card;
use study_poker_engine::chance::{ActionPolicy, PolicyRole, PrivateDeal};
use study_poker_engine::combos::{Combo, all_combos};
use study_poker_engine::fixed_policy::*;
use study_poker_engine::game::{Action, GameConfig, GameState, Position, SeatId};
use study_poker_engine::information::{InternalGameContext, Observation};

#[derive(Debug, PartialEq)]
struct FixtureFailure(u8);
impl fmt::Display for FixtureFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "fixture failure {}", self.0)
    }
}
impl Error for FixtureFailure {}
fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn cfg(s: u64, small: u64, big: u64) -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), s, small, big).unwrap()
}
fn primary() -> GameConfig {
    cfg(1000, 50, 100)
}
fn policy(role: PolicyRole, p: impl Fn(Combo) -> f64) -> ActionPolicy {
    ActionPolicy::new(role, all_combos().map(|h| (h, p(h)))).unwrap()
}
fn constant(role: PolicyRole, p: f64) -> ActionPolicy {
    policy(role, |_| p)
}
fn observation(config: GameConfig, position: Position, own: Combo) -> Observation {
    let mut state = GameState::new(config).unwrap();
    if position == Position::BigBlind {
        state = state
            .apply_action(config.seat(Position::SmallBlindButton), Action::Shove)
            .unwrap();
    }
    Observation::new(&state, config.seat(position), own).unwrap()
}
fn sb() -> Combo {
    hand("As", "Kh")
}
fn bb() -> Combo {
    hand("Qc", "Qd")
}
fn near(a: f64, b: f64, s: u64) {
    let approved_budget = (4e-12 + 64.0 * f64::EPSILON) * s as f64;
    assert!((a - b).abs() <= approved_budget, "{a} != {b}");
}
fn probability_near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-12, "{a} != {b}");
}
fn reference_source(
    config: GameConfig,
    budget: usize,
    value: f64,
) -> BoundedPayoffs<impl FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, FixtureFailure>> {
    BoundedPayoffs::new(config, budget, move |deal| {
        Ok(Some(MatchupPayoff::reference(config, deal, value).unwrap()))
    })
}

fn pair_policy(role: PolicyRole, p: impl Fn(Combo) -> [f64; 2]) -> ActionPolicy {
    ActionPolicy::from_pairs(role, all_combos().map(|h| (h, p(h)))).unwrap()
}
fn relative_nonzero(actual: f64, expected: f64) {
    assert_ne!(actual, 0.0, "positive branch erased");
    assert!(
        (actual / expected - 1.0).abs() < 1e-13,
        "{actual} != {expected}"
    );
}
#[test]
fn aud02_own_mixtures_preserve_tiny_fold_components() {
    let cfg = primary();
    let tiny = 1e-20;
    let sb_policy = pair_policy(PolicyRole::SmallBlindShove, |_| [tiny, 1.0]);
    let bb_policy = pair_policy(PolicyRole::BigBlindCall, |_| [tiny, 1.0]);
    let mut source = reference_source(cfg, 1225, 0.0);
    let s = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &constant(PolicyRole::BigBlindCall, 1.0),
        Some(&sb_policy),
        &mut source,
    )
    .unwrap();
    relative_nonzero(s.mixed().unwrap().chips(), -50.0 * tiny);
    let mut source = reference_source(cfg, 1225, 0.0);
    let BbEvaluation::Reachable(b) = evaluate_bb(
        &observation(cfg, Position::BigBlind, bb()),
        &constant(PolicyRole::SmallBlindShove, 1.0),
        Some(&bb_policy),
        &mut source,
    )
    .unwrap() else {
        panic!()
    };
    relative_nonzero(b.mixed().unwrap().chips(), -100.0 * tiny);
}
#[test]
fn aud02_retained_fold_reaches_survive_call_aggregation_and_terminal_masses() {
    let cfg = primary();
    let tiny = 1e-20;
    let bb_policy = pair_policy(PolicyRole::BigBlindCall, |_| [tiny, 1.0]);
    let mut source = reference_source(cfg, 1225, 0.0);
    let s = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &bb_policy,
        None,
        &mut source,
    )
    .unwrap();
    relative_nonzero(s.shove().chips(), 100.0 * tiny);
    let sb_policy = pair_policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { [0.0, 1.0] } else { [1.0, 0.0] }
    });
    let mut source = reference_source(cfg, 1225, 0.0);
    let mut visits = TraversalBudget::new(1225);
    let whole = evaluate_whole_game_counted(&cfg, &sb_policy, &bb_policy, &mut source, &mut visits)
        .unwrap();
    relative_nonzero(whole.branch_masses().unwrap()[1], tiny / 1326.0);
    assert_eq!(visits.used(), 1225);
    assert_eq!(source.requests(), 1225);
    let sb_policy = pair_policy(PolicyRole::SmallBlindShove, |_| [tiny, 1.0]);
    let mut source = reference_source(cfg, 0, 0.0);
    let mut visits = TraversalBudget::new(0);
    let whole = evaluate_whole_game_counted(
        &cfg,
        &sb_policy,
        &constant(PolicyRole::BigBlindCall, 0.0),
        &mut source,
        &mut visits,
    )
    .unwrap();
    relative_nonzero(whole.branch_masses().unwrap()[0], tiny);
    assert_eq!(visits.used(), 0);
    assert_eq!(source.requests(), 0);
}
#[test]
fn aud02_nonunit_fold_only_work_is_counted_and_underflow_stays_explicit() {
    let cfg = primary();
    let sb_policy = pair_policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { [0.0, 1.0] } else { [1.0, 0.0] }
    });
    let bb_policy = pair_policy(PolicyRole::BigBlindCall, |h| {
        if h == bb() {
            [1.0 - 5e-13, 0.0]
        } else {
            [1.0, 0.0]
        }
    });
    let mut source = reference_source(cfg, 0, 0.0);
    let mut visits = TraversalBudget::new(1);
    evaluate_whole_game_counted(&cfg, &sb_policy, &bb_policy, &mut source, &mut visits).unwrap();
    assert_eq!(visits.used(), 1);
    assert_eq!(source.requests(), 0);
    let mut zero = TraversalBudget::new(0);
    assert!(matches!(
        evaluate_whole_game_counted(&cfg, &sb_policy, &bb_policy, &mut source, &mut zero),
        Err(EvaluationError::TraversalLimitExceeded { .. })
    ));
    let min = f64::from_bits(1);
    let sb_policy = pair_policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { [1.0, min] } else { [1.0, 0.0] }
    });
    let mut visits = TraversalBudget::new(1);
    assert!(matches!(
        evaluate_whole_game_counted(
            &cfg,
            &sb_policy,
            &constant(PolicyRole::BigBlindCall, 1.0),
            &mut source,
            &mut visits
        ),
        Err(EvaluationError::NumericalDynamicRangeUnsupported(_))
    ));
    assert_eq!(visits.used(), 1);
    assert_eq!(source.requests(), 0);
}

#[test]
fn primary_sb_analytic_values_equities_mixtures_and_differences() {
    let cfg = primary();
    let obs = observation(cfg, Position::SmallBlindButton, sb());
    for (call, equity, utility, shove, difference) in [
        (0.4, 0.35, -300.0, -60.0, -10.0),
        (1.0, 0.47, -60.0, -60.0, -10.0),
        (1.0, 0.5, 0.0, 0.0, 50.0),
    ] {
        let mut source = reference_source(cfg, 1225, utility);
        let result = evaluate_sb(
            &obs,
            &constant(PolicyRole::BigBlindCall, call),
            Some(&constant(PolicyRole::SmallBlindShove, 1.0 / 3.0)),
            &mut source,
        )
        .unwrap();
        near(result.fold().chips(), -50.0, 1000);
        near(result.shove().chips(), shove, 1000);
        near(result.shove_minus_fold().chips(), difference, 1000);
        near(
            result.shove_minus_fold().big_blinds(),
            difference / 100.0,
            10,
        );
        probability_near(result.calling_mass(), call);
        let CalledShowdown::Defined(called) = result.called() else {
            panic!("called expectation missing")
        };
        probability_near(called.equity(), equity);
        near(called.utility().chips(), utility, 1000);
        near(
            result.mixed().unwrap().chips(),
            -50.0 * 2.0 / 3.0 + shove / 3.0,
            1000,
        );
        assert_eq!(source.requests(), 1225);
        assert_eq!(result.payoff_usage().reference_requests(), 1225);
    }
}

#[test]
fn no_calls_has_undefined_called_quantities_and_no_payoff_requests() {
    let cfg = primary();
    let obs = observation(cfg, Position::SmallBlindButton, sb());
    for blocked_only in [false, true] {
        let p = policy(PolicyRole::BigBlindCall, |h| {
            if blocked_only && !sb().compatible(h) {
                1.0
            } else {
                0.0
            }
        });
        let mut source = reference_source(cfg, 0, 0.0);
        let r = evaluate_sb(&obs, &p, None, &mut source).unwrap();
        assert_eq!(r.called(), &CalledShowdown::UndefinedNoCalls);
        assert_eq!(r.calling_mass(), 0.0);
        assert_eq!(r.shove().chips(), 100.0);
        assert!(r.mixed().is_none());
        assert_eq!(source.requests(), 0);
    }
}

#[test]
fn counterfactual_actions_are_not_suppressed_by_zero_own_action_probability() {
    let cfg = primary();
    let call = policy(
        PolicyRole::BigBlindCall,
        |h| if h == bb() { 1.0 } else { 0.0 },
    );
    let shove = policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { 1.0 } else { 0.0 }
    });
    let mut source = reference_source(cfg, 1, -200.0);
    let r = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &call,
        Some(&constant(PolicyRole::SmallBlindShove, 0.0)),
        &mut source,
    )
    .unwrap();
    assert_eq!(r.mixed().unwrap().chips(), -50.0);
    assert_eq!(source.requests(), 1);
    let mut source = reference_source(cfg, 1, -200.0);
    let BbEvaluation::Reachable(r) = evaluate_bb(
        &observation(cfg, Position::BigBlind, bb()),
        &shove,
        Some(&constant(PolicyRole::BigBlindCall, 0.0)),
        &mut source,
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(r.mixed().unwrap().chips(), -100.0);
    assert_eq!(r.call().chips(), 200.0);
    assert_eq!(source.requests(), 1);
}

#[test]
fn bb_break_even_and_nonuniform_posterior_use_sb_oriented_payoffs() {
    for config in [primary(), cfg(101, 3, 7), cfg(3, 1, 2), cfg(1 << 52, 1, 2)] {
        let s = config.starting_stack();
        let b = config.posted_blind(Position::BigBlind);
        let expected_equity = (s - b) as f64 / (2 * s) as f64;
        near(s as f64 * (2.0 * expected_equity - 1.0), -(b as f64), s);
        let shove = policy(PolicyRole::SmallBlindShove, |h| {
            if h == sb() { 1.0 } else { 0.0 }
        });
        let mut source = reference_source(config, 1, b as f64);
        let BbEvaluation::Reachable(r) = evaluate_bb(
            &observation(config, Position::BigBlind, bb()),
            &shove,
            Some(&constant(PolicyRole::BigBlindCall, 0.25)),
            &mut source,
        )
        .unwrap() else {
            panic!()
        };
        assert_eq!(r.fold().chips(), -(b as f64));
        assert_eq!(r.call().chips(), -(b as f64));
        assert_eq!(r.call_minus_fold().chips(), 0.0);
        assert!(!r.difference_is_resolved());
        assert_eq!(r.mixed().unwrap().chips(), -(b as f64));
    }
    let cfg = primary();
    let first = sb();
    let second = hand("Ac", "Kd");
    let third = hand("Jc", "Jd");
    let shove = policy(PolicyRole::SmallBlindShove, |h| {
        if h == first {
            1.0
        } else if h == second {
            0.5
        } else {
            0.0
        }
    });
    let seen = Rc::new(RefCell::new(Vec::new()));
    let recorded = seen.clone();
    let mut source = BoundedPayoffs::new(cfg, 2, move |deal: PrivateDeal| {
        recorded.borrow_mut().push(deal);
        assert_eq!(deal.hand(Position::BigBlind), bb());
        let h = deal.hand(Position::SmallBlindButton);
        assert_ne!(h, third);
        Ok::<_, FixtureFailure>(Some(
            MatchupPayoff::reference(cfg, deal, if h == first { -1000.0 } else { 1000.0 }).unwrap(),
        ))
    });
    let BbEvaluation::Reachable(r) = evaluate_bb(
        &observation(cfg, Position::BigBlind, bb()),
        &shove,
        Some(&constant(PolicyRole::BigBlindCall, 0.4)),
        &mut source,
    )
    .unwrap() else {
        panic!()
    };
    probability_near(r.shove_reach(), 3.0 / (2.0 * 1225.0));
    near(r.call().chips(), 1000.0 / 3.0, 1000);
    near(r.call_minus_fold().chips(), 1300.0 / 3.0, 1000);
    near(
        r.mixed().unwrap().chips(),
        0.6 * (-100.0) + 0.4 * (1000.0 / 3.0),
        1000,
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn unreachable_bb_returns_no_action_comparison_or_fabricated_call_value() {
    let cfg = primary();
    let obs = observation(cfg, Position::BigBlind, bb());
    for blocked_only in [false, true] {
        let p = policy(PolicyRole::SmallBlindShove, |h| {
            if blocked_only && !h.compatible(bb()) {
                1.0
            } else {
                0.0
            }
        });
        let mut source = reference_source(cfg, 0, 0.0);
        assert_eq!(
            evaluate_bb(&obs, &p, None, &mut source).unwrap(),
            BbEvaluation::UnreachableInformationSet
        );
        assert_eq!(source.requests(), 0);
    }
}

#[test]
fn whole_game_fold_only_and_no_calls_use_no_payoffs_or_dense_traversal() {
    let cfg = primary();
    for (q, c, expected) in [(0.0, 1.0, -50.0), (1.0, 0.0, 100.0), (1.0 / 3.0, 0.0, 0.0)] {
        let mut source = reference_source(cfg, 0, 0.0);
        let r = evaluate_whole_game(
            &cfg,
            &constant(PolicyRole::SmallBlindShove, q),
            &constant(PolicyRole::BigBlindCall, c),
            &mut source,
        )
        .unwrap();
        near(r.sb().chips(), expected, 1000);
        assert_eq!(r.bb().chips(), -r.sb().chips());
        near(r.sb().big_blinds(), expected / 100.0, 10);
        assert_eq!(source.requests(), 0);
    }
}

#[test]
fn constant_mixed_profile_is_analytic_factorization_not_full_deal_execution() {
    // Explicit terminal branches, in chips, independent of production reductions.
    let branch_masses = [2.0 / 3.0, 1.0 / 4.0, 1.0 / 12.0];
    let terminal = [-50.0, 100.0, -200.0];
    let reference: f64 = branch_masses
        .into_iter()
        .zip(terminal)
        .map(|(p, u)| p * u)
        .sum();
    near(reference, -25.0, 1000);
    let cfg = primary();
    let mut source = reference_source(cfg, 1225, -200.0);
    let r = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &constant(PolicyRole::BigBlindCall, 0.25),
        Some(&constant(PolicyRole::SmallBlindShove, 1.0 / 3.0)),
        &mut source,
    )
    .unwrap();
    near(r.mixed().unwrap().chips(), reference, 1000);
    assert_eq!(source.requests(), 1225); // Conditional only; no dense whole-game call.
}

#[test]
fn actual_sparse_whole_game_matches_independent_rational_and_requests_one_pair() {
    let cfg = primary();
    let q = policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { 0.5 } else { 0.0 }
    });
    for (villain, expected, requests) in [
        (bb(), -50.0 + (150.0 - 75.0 / 1225.0) / 2652.0, 1),
        (hand("As", "Ah"), -50.0 + 150.0 / 2652.0, 0),
    ] {
        let c = policy(PolicyRole::BigBlindCall, |h| {
            if h == villain { 0.25 } else { 0.0 }
        });
        let seen = Rc::new(RefCell::new(Vec::new()));
        let recorded = seen.clone();
        let mut source = BoundedPayoffs::new(cfg, 1, move |deal| {
            recorded.borrow_mut().push(deal);
            Ok::<_, FixtureFailure>(Some(MatchupPayoff::reference(cfg, deal, -200.0).unwrap()))
        });
        let r = evaluate_whole_game(&cfg, &q, &c, &mut source).unwrap();
        near(r.sb().chips(), expected, 1000);
        assert_eq!(r.bb().chips(), -r.sb().chips());
        assert_eq!(source.requests(), requests);
        assert_eq!(r.payoff_usage().requests(), requests);
        if requests == 1 {
            assert_eq!(*seen.borrow(), vec![PrivateDeal::new(sb(), bb()).unwrap()]);
            // Independently enumerate only the three possible terminal masses.
            let sb_fold = 1.0 - 0.5 / 1326.0;
            let called = 0.5 * 0.25 / 1624350.0;
            let bb_fold = 0.5 / 1326.0 - called;
            probability_near(sb_fold + called + bb_fold, 1.0);
            near(
                r.sb().chips(),
                sb_fold * (-50.0) + bb_fold * 100.0 + called * (-200.0),
                1000,
            );
            let mut conditional = reference_source(cfg, 1, -200.0);
            let sb_result = evaluate_sb(
                &observation(cfg, Position::SmallBlindButton, sb()),
                &c,
                Some(&q),
                &mut conditional,
            )
            .unwrap();
            near(
                r.sb().chips(),
                (-50.0 * 1325.0 + sb_result.mixed().unwrap().chips()) / 1326.0,
                1000,
            );
        }
    }
}

#[test]
fn additional_sparse_profile_has_four_nonuniform_positive_pairs() {
    let cfg = primary();
    let h2 = hand("Ac", "Kd");
    let v2 = hand("Jc", "Jd");
    let q = policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() {
            0.5
        } else if h == h2 {
            0.25
        } else {
            0.0
        }
    });
    let c = policy(PolicyRole::BigBlindCall, |v| {
        if v == bb() {
            0.25
        } else if v == v2 {
            0.75
        } else {
            0.0
        }
    });
    let mut source = BoundedPayoffs::new(cfg, 4, |deal: PrivateDeal| {
        let (h, v) = (
            deal.hand(Position::SmallBlindButton),
            deal.hand(Position::BigBlind),
        );
        let u = if h == sb() {
            if v == bb() { -200.0 } else { 100.0 }
        } else if v == bb() {
            300.0
        } else {
            -500.0
        };
        Ok::<_, FixtureFailure>(Some(MatchupPayoff::reference(cfg, deal, u).unwrap()))
    });
    let r = evaluate_whole_game(&cfg, &q, &c, &mut source).unwrap();
    let expected = -50.0 + 112.5 / 1326.0 - 137.5 / 1624350.0;
    near(r.sb().chips(), expected, 1000);
    assert_eq!(source.requests(), 4);
    let mut terminal_reference = -50.0 * (1.0 - 0.75 / 1326.0);
    for (qh, utilities) in [(0.5, [-200.0, 100.0]), (0.25, [300.0, -500.0])] {
        terminal_reference += qh * (1224.0 / 1225.0) / 1326.0 * 100.0;
        for (cv, u) in [0.25, 0.75].into_iter().zip(utilities) {
            terminal_reference += qh * cv / 1624350.0 * u;
        }
    }
    near(r.sb().chips(), terminal_reference, 1000);
}

#[test]
fn retained_candidate_b_is_a_reference_payoff_not_a_forged_equity_result() {
    let cfg = primary();
    let historical = -15335500.0 / 107019.0;
    let c = policy(
        PolicyRole::BigBlindCall,
        |h| if h == bb() { 1.0 } else { 0.0 },
    );
    let mut source = reference_source(cfg, 1, historical);
    let r = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &c,
        None,
        &mut source,
    )
    .unwrap();
    probability_near(r.calling_mass(), 1.0 / 1225.0);
    let CalledShowdown::Defined(called) = r.called() else {
        panic!()
    };
    near(called.utility().chips(), -143.29698464758593, 1000);
    // Exact combined fraction: (122400*107019 - 15335500)/(1225*107019).
    near(r.shove().chips(), 13083790100.0 / 131098275.0, 1000);
    near(
        r.shove_minus_fold().chips(),
        13083790100.0 / 131098275.0 + 50.0,
        1000,
    );
    assert_eq!(r.payoff_usage().reference_requests(), 1);
}

#[test]
fn configuration_endpoints_fractional_expectations_and_indifference() {
    for cfg in [
        cfg(3, 1, 2),
        primary(),
        cfg(101, 3, 7),
        cfg(1 << 52, 1, 2),
        cfg(1 << 52, (1 << 52) - 2, (1 << 52) - 1),
    ] {
        let obs = observation(cfg, Position::SmallBlindButton, sb());
        let s = cfg.starting_stack();
        let c = policy(
            PolicyRole::BigBlindCall,
            |h| if h == bb() { 1.0 } else { 0.0 },
        );
        for u in [-(s as f64), 0.0, s as f64, 1.0 / 3.0] {
            let mut source = reference_source(cfg, 1, u);
            let r = evaluate_sb(&obs, &c, None, &mut source).unwrap();
            let CalledShowdown::Defined(called) = r.called() else {
                panic!()
            };
            near(called.utility().chips(), u, s);
            probability_near(called.equity(), (u / s as f64 + 1.0) / 2.0);
            assert!(r.shove().chips().is_finite());
            assert!(r.shove().chips().abs() <= s as f64);
            let b = cfg.posted_blind(Position::BigBlind) as f64;
            assert!(
                (r.shove().big_blinds() - r.shove().chips() / b).abs()
                    <= (4e-12 + 64.0 * f64::EPSILON) * s as f64 / b
            );
        }
    }
    let cfg = primary();
    let mut source = reference_source(cfg, 1, -50.0 + 1e-10);
    let c = constant(PolicyRole::BigBlindCall, 1.0);
    // All 1225 counterfactual payoffs are required when the entire range calls.
    assert!(matches!(
        evaluate_sb(
            &observation(cfg, Position::SmallBlindButton, sb()),
            &c,
            None,
            &mut source
        ),
        Err(EvaluationError::WorkloadExceeded { .. })
    ));
    let mut source = reference_source(cfg, 1225, -50.0 + 1e-10);
    let r = evaluate_sb(
        &observation(cfg, Position::SmallBlindButton, sb()),
        &c,
        None,
        &mut source,
    )
    .unwrap();
    assert!(!r.difference_is_resolved());
}

#[test]
fn invalid_payoff_role_context_config_and_identity_fail_without_fallback() {
    let cfg = primary();
    let deal = PrivateDeal::new(sb(), bb()).unwrap();
    for value in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1000.01,
        -1000.01,
    ] {
        assert!(MatchupPayoff::reference(cfg, deal, value).is_err());
    }
    let obs = observation(cfg, Position::SmallBlindButton, sb());
    let q = constant(PolicyRole::SmallBlindShove, 0.5);
    let c = policy(
        PolicyRole::BigBlindCall,
        |h| if h == bb() { 1.0 } else { 0.0 },
    );
    let mut source = reference_source(cfg, 0, 0.0);
    assert!(matches!(
        evaluate_sb(&obs, &q, None, &mut source),
        Err(EvaluationError::Chance(_))
    ));
    assert!(matches!(
        evaluate_sb(
            &observation(cfg, Position::BigBlind, bb()),
            &c,
            None,
            &mut source
        ),
        Err(EvaluationError::WrongDecision { .. })
    ));
    assert!(matches!(
        evaluate_sb(&obs, &c, Some(&c), &mut source),
        Err(EvaluationError::Chance(_))
    ));
    assert_eq!(source.requests(), 0);
    let other = cfg_for_other();
    let mut source = reference_source(other, 1, 0.0);
    assert!(matches!(
        evaluate_sb(&obs, &c, None, &mut source),
        Err(EvaluationError::Input(PayoffError::ConfigurationMismatch))
    ));
    assert_eq!(source.requests(), 0);
    for wrong_config in [false, true] {
        let mut source = BoundedPayoffs::new(cfg, 1, move |_| {
            Ok::<_, FixtureFailure>(Some(
                MatchupPayoff::reference(
                    if wrong_config { other } else { cfg },
                    if wrong_config {
                        deal
                    } else {
                        PrivateDeal::new(bb(), sb()).unwrap()
                    },
                    0.0,
                )
                .unwrap(),
            ))
        });
        assert!(matches!(
            evaluate_sb(&obs, &c, None, &mut source),
            Err(EvaluationError::Input(_))
        ));
        assert_eq!(source.requests(), 1);
    }
}
fn cfg_for_other() -> GameConfig {
    cfg(1001, 50, 100)
}

#[test]
fn missing_payoffs_provider_errors_and_capacity_are_distinct_and_never_retried() {
    let cfg = primary();
    let obs = observation(cfg, Position::SmallBlindButton, sb());
    let c = policy(
        PolicyRole::BigBlindCall,
        |h| if h == bb() { 1.0 } else { 0.0 },
    );
    let mut missing = BoundedPayoffs::new(cfg, 1, |_| Ok::<_, FixtureFailure>(None));
    assert!(matches!(
        evaluate_sb(&obs, &c, None, &mut missing),
        Err(EvaluationError::MissingPayoff { .. })
    ));
    assert_eq!(missing.requests(), 1);
    let mut failing = BoundedPayoffs::new(cfg, 1, |_| {
        Err::<Option<MatchupPayoff>, _>(FixtureFailure(7))
    });
    let error = evaluate_sb(&obs, &c, None, &mut failing).unwrap_err();
    assert_eq!(
        error.source().unwrap().downcast_ref::<FixtureFailure>(),
        Some(&FixtureFailure(7))
    );
    assert_eq!(failing.requests(), 1);
    let mut bounded = reference_source(cfg, 0, 0.0);
    assert!(matches!(
        evaluate_sb(&obs, &c, None, &mut bounded),
        Err(EvaluationError::WorkloadExceeded { limit: 0 })
    ));
    assert_eq!(bounded.requests(), 0);
}

#[test]
fn tiny_reach_required_product_underflow_and_exact_cancellation_are_distinct() {
    let cfg = primary();
    let obs = observation(cfg, Position::SmallBlindButton, sb());
    let c = policy(PolicyRole::BigBlindCall, |h| {
        if h == bb() { 1e-15 } else { 0.0 }
    });
    let mut source = reference_source(cfg, 1, -200.0);
    let r = evaluate_sb(&obs, &c, None, &mut source).unwrap();
    assert!(r.calling_mass() > 0.0);
    assert!(matches!(r.called(), CalledShowdown::Defined(_)));
    let q = policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { 1e-200 } else { 0.0 }
    });
    let c = policy(PolicyRole::BigBlindCall, |h| {
        if h == bb() { 1e-200 } else { 0.0 }
    });
    let mut source = reference_source(cfg, 1, 1.0);
    assert!(matches!(
        evaluate_whole_game(&cfg, &q, &c, &mut source),
        Err(EvaluationError::NumericalDynamicRangeUnsupported(_))
    ));
    // Both conditional weights are 1/2: a min-subnormal payoff term is lost.
    let c = policy(PolicyRole::BigBlindCall, |h| {
        if h == bb() || h == hand("Jc", "Jd") {
            1.0
        } else {
            0.0
        }
    });
    let mut source = reference_source(cfg, 2, f64::from_bits(1));
    assert!(matches!(
        evaluate_sb(&obs, &c, None, &mut source),
        Err(EvaluationError::NumericalDynamicRangeUnsupported(_))
    ));
    let mut source = BoundedPayoffs::new(cfg, 2, |deal: PrivateDeal| {
        Ok::<_, FixtureFailure>(Some(
            MatchupPayoff::reference(
                cfg,
                deal,
                if deal.hand(Position::BigBlind) == bb() {
                    1000.0
                } else {
                    -1000.0
                },
            )
            .unwrap(),
        ))
    });
    let r = evaluate_sb(&obs, &c, None, &mut source).unwrap();
    let CalledShowdown::Defined(called) = r.called() else {
        panic!()
    };
    assert_eq!(called.utility().chips(), 0.0);
    assert_eq!(called.equity(), 0.5);
}

#[test]
fn hidden_deals_do_not_affect_actions_values_mixtures_or_requested_matchups() {
    let cfg = primary();
    let q = policy(PolicyRole::SmallBlindShove, |h| {
        if h == sb() { 0.5 } else { 0.0 }
    });
    let c = policy(
        PolicyRole::BigBlindCall,
        |h| if h == bb() { 0.25 } else { 0.0 },
    );
    for position in [Position::SmallBlindButton, Position::BigBlind] {
        let mut state = GameState::new(cfg).unwrap();
        if position == Position::BigBlind {
            state = state.apply_action(SeatId::new(17), Action::Shove).unwrap();
        }
        let mut observations = Vec::new();
        let mut requests = Vec::new();
        let mut values = Vec::new();
        for hidden in [hand("Jc", "Jd"), hand("Tc", "Td")] {
            let deal = if position == Position::SmallBlindButton {
                PrivateDeal::new(sb(), hidden)
            } else {
                PrivateDeal::new(hidden, bb())
            }
            .unwrap();
            let context = InternalGameContext::new(state.clone(), deal).unwrap();
            let obs = context.observation(cfg.seat(position)).unwrap();
            let seen = Rc::new(RefCell::new(Vec::new()));
            let recorded = seen.clone();
            let mut source = BoundedPayoffs::new(cfg, 1, move |deal| {
                recorded.borrow_mut().push(deal);
                Ok::<_, FixtureFailure>(Some(MatchupPayoff::reference(cfg, deal, -200.0).unwrap()))
            });
            let result = if position == Position::SmallBlindButton {
                let r = evaluate_sb(&obs, &c, Some(&q), &mut source).unwrap();
                vec![
                    r.fold().chips(),
                    r.shove().chips(),
                    r.shove_minus_fold().chips(),
                    r.mixed().unwrap().chips(),
                ]
            } else {
                let BbEvaluation::Reachable(r) =
                    evaluate_bb(&obs, &q, Some(&c), &mut source).unwrap()
                else {
                    panic!()
                };
                vec![
                    r.fold().chips(),
                    r.call().chips(),
                    r.call_minus_fold().chips(),
                    r.mixed().unwrap().chips(),
                ]
            };
            assert_eq!(context.public_state(), &state);
            observations.push(obs);
            requests.push(seen.borrow().clone());
            values.push(result);
        }
        assert_eq!(observations[0], observations[1]);
        assert_eq!(
            observations[0].information_set(),
            observations[1].information_set()
        );
        assert_eq!(values[0], values[1]);
        assert_eq!(requests[0], requests[1]);
        assert_eq!(
            observations[0].calling_distribution(&c),
            observations[1].calling_distribution(&c)
        );
        assert_eq!(
            observations[0].shove_posterior(&q),
            observations[1].shove_posterior(&q)
        );
    }
}

#[test]
fn full_conditional_range_preserves_constant_payoff_endpoints_and_whole_game_limits() {
    for config in [
        primary(),
        cfg(101, 3, 7),
        cfg((1 << 52) - 7, 3, 7),
        cfg(1 << 52, (1 << 52) - 2, (1 << 52) - 1),
    ] {
        let s = config.starting_stack();
        for sign in [-1.0, 1.0] {
            let expected = sign * s as f64;
            let mut source = reference_source(config, 1225, expected);
            let r = evaluate_sb(
                &observation(config, Position::SmallBlindButton, sb()),
                &constant(PolicyRole::BigBlindCall, 1.0),
                None,
                &mut source,
            )
            .unwrap();
            let CalledShowdown::Defined(called) = r.called() else {
                panic!()
            };
            assert_eq!(called.utility().chips(), expected);
            assert_eq!(called.equity(), if sign > 0.0 { 1.0 } else { 0.0 });
        }
        for (q, c, expected) in [
            (
                0.0,
                1.0,
                -(config.posted_blind(Position::SmallBlindButton) as f64),
            ),
            (1.0, 0.0, config.posted_blind(Position::BigBlind) as f64),
        ] {
            let mut source = reference_source(config, 0, 0.0);
            let r = evaluate_whole_game(
                &config,
                &constant(PolicyRole::SmallBlindShove, q),
                &constant(PolicyRole::BigBlindCall, c),
                &mut source,
            )
            .unwrap();
            assert_eq!(r.sb().chips(), expected);
            assert_eq!(source.requests(), 0);
        }
    }
}

#[test]
fn representable_subnormal_bb_mean_is_preserved_but_true_mean_loss_is_an_error() {
    let config = primary();
    let first = sb();
    let second = hand("Ac", "Kd");
    let q = policy(PolicyRole::SmallBlindShove, |h| {
        if h == first || h == second { 1.0 } else { 0.0 }
    });
    let obs = observation(config, Position::BigBlind, bb());
    let minimum = f64::from_bits(1);
    let mut source = reference_source(config, 2, minimum);
    let BbEvaluation::Reachable(result) = evaluate_bb(&obs, &q, None, &mut source).unwrap() else {
        panic!()
    };
    assert_eq!(result.call().chips(), -minimum);
    assert_eq!(source.requests(), 2);
    // Unlike the equal-payoff mean, (-minsub+0)/2 cannot be represented.
    let mut source = BoundedPayoffs::new(config, 2, |deal: PrivateDeal| {
        Ok::<_, FixtureFailure>(Some(
            MatchupPayoff::reference(
                config,
                deal,
                if deal.hand(Position::SmallBlindButton) == first {
                    minimum
                } else {
                    0.0
                },
            )
            .unwrap(),
        ))
    });
    assert!(matches!(
        evaluate_bb(&obs, &q, None, &mut source),
        Err(EvaluationError::NumericalDynamicRangeUnsupported(_))
    ));
}
