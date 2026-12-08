use super::*;

#[test]
fn complete_utility_binding_retains_configuration_and_explicit_caller_matchup() {
    use crate::chance::PrivateDeal;
    use crate::fixed_policy::{MatchupPayoff, PayoffOrigin};
    let cfg = config(1000, 50, 100);
    let result = from_complete_counts(&cfg, counts(730541, 975909, 5854)).unwrap();
    assert_eq!(result.config(), cfg);
    let deal = PrivateDeal::new(hand("As", "Kh"), hand("Qc", "Qd")).unwrap();
    let bound = MatchupPayoff::from_showdown(deal, &result);
    assert_eq!(bound.config(), cfg);
    assert_eq!(bound.deal(), deal);
    assert_eq!(bound.origin(), PayoffOrigin::CompleteShowdown);
    assert_eq!(bound.sb_chips(), result.sb_chips());
    // This is a private count fixture, not newly executed genuine equity.
}
use crate::cards::Card;
use crate::game::{Action, SeatId, ShowdownOutcome};
use std::cell::Cell;
use std::error::Error;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn config(s: u64, small: u64, big: u64) -> GameConfig {
    GameConfig::new(SeatId::new(17), SeatId::new(42), s, small, big).unwrap()
}
fn called(config: GameConfig) -> GameState {
    GameState::new(config)
        .unwrap()
        .apply_action(SeatId::new(17), Action::Shove)
        .unwrap()
        .apply_action(SeatId::new(42), Action::Call)
        .unwrap()
}
fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn counts(wins: u64, losses: u64, ties: u64) -> OutcomeCounts {
    OutcomeCounts {
        wins,
        losses,
        ties,
        total: wins + losses + ties,
    }
}
fn tolerance(s: u64) -> f64 {
    (4e-12 + 64.0 * f64::EPSILON) * s as f64
}
fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn historical_candidate_b_and_reverse_have_independent_rational_expectations() {
    let cfg = config(1000, 50, 100);
    for (c, sign) in [
        (counts(730541, 975909, 5854), -1.0),
        (counts(975909, 730541, 5854), 1.0),
    ] {
        let u = from_complete_counts(&cfg, c).unwrap();
        assert_eq!(
            u.numerator(),
            if sign < 0.0 { -245368000 } else { 245368000 }
        );
        assert_eq!(u.denominator(), 1712304);
        close(u.sb_chips(), sign * 15335500.0 / 107019.0, tolerance(1000));
        close(u.sb_chips(), sign * 143.29698464758593, tolerance(1000));
        close(
            u.sb_big_blinds(),
            sign * 1.4329698464758593,
            tolerance(1000) / 100.0,
        );
        assert_eq!(u.bb_chips(), -u.sb_chips());
        assert_eq!(u.bb_big_blinds(), -u.sb_big_blinds());
        let equity = (2 * c.wins + c.ties) as f64 / (2 * c.total) as f64;
        close(u.sb_chips(), 1000.0 * (2.0 * equity - 1.0), tolerance(1000));
        assert_eq!(c.ties, 5854);
    }
}

#[test]
fn analytic_distributions_and_fractional_chips() {
    let cfg = config(1000, 50, 100);
    for (c, expected) in [
        (counts(4, 0, 0), 1000.0),
        (counts(0, 4, 0), -1000.0),
        (counts(0, 0, 4), 0.0),
        (counts(1, 1, 2), 0.0),
        (counts(1, 2, 1), -250.0),
    ] {
        let u = from_counts(&cfg, c).unwrap();
        assert_eq!(u.sb_chips(), expected);
        assert_eq!(u.bb_chips(), -expected);
        close(
            u.sb_chips(),
            1000.0 * (2.0 * ((2 * c.wins + c.ties) as f64 / (2 * c.total) as f64) - 1.0),
            tolerance(1000),
        );
    }
    let u = from_counts(&config(101, 3, 7), counts(1, 0, 2)).unwrap();
    assert_eq!(u.numerator(), 101);
    assert_eq!(u.denominator(), 3);
    close(u.sb_chips(), 101.0 / 3.0, tolerance(101));
    assert_ne!(u.sb_chips().fract(), 0.0);
    close(u.sb_big_blinds(), 101.0 / 21.0, tolerance(101) / 7.0);
}

#[test]
fn malformed_and_incomplete_counts_publish_no_result() {
    let cfg = config(1000, 50, 100);
    assert_eq!(
        from_counts(&cfg, counts(0, 0, 0)),
        Err(UtilityError::ZeroBoards)
    );
    for c in [
        OutcomeCounts {
            wins: 1,
            losses: 2,
            ties: 1,
            total: 5,
        },
        OutcomeCounts {
            wins: u64::MAX,
            losses: 1,
            ties: 0,
            total: u64::MAX,
        },
    ] {
        assert!(matches!(
            from_counts(&cfg, c),
            Err(UtilityError::InvalidCounts { .. })
        ));
    }
    assert_eq!(
        from_complete_counts(&cfg, counts(1, 2, 1)),
        Err(UtilityError::IncompleteBoardCount {
            expected: 1712304,
            observed: 4
        })
    );
}

#[test]
fn full_stack_domain_preserves_exact_numerators_and_unclamped_bounds() {
    let max = 1_u64 << 52;
    for cfg in [
        config(3, 1, 2),
        config(101, 3, 7),
        config(1000, 50, 100),
        config(max, 1, 2),
        config(max, max - 2, max - 1),
        config(max - 7, 3, 7),
    ] {
        let s = cfg.starting_stack();
        let b = cfg.posted_blind(Position::BigBlind);
        for c in [
            counts(1712304, 0, 0),
            counts(0, 1712304, 0),
            counts(730541, 975909, 5854),
            counts(975909, 730541, 5854),
        ] {
            let u = from_complete_counts(&cfg, c).unwrap();
            assert_eq!(
                u.numerator(),
                i128::from(s) * (i128::from(c.wins) - i128::from(c.losses))
            );
            assert!(u.sb_chips().is_finite() && u.sb_big_blinds().is_finite());
            assert!(u.sb_chips().abs() <= s as f64);
            assert!(u.sb_big_blinds().abs() <= s as f64 / b as f64);
            assert_eq!(u.bb_chips(), -u.sb_chips());
            assert_eq!(u.bb_big_blinds(), -u.sb_big_blinds());
            close(
                u.sb_big_blinds(),
                u.sb_chips() / b as f64,
                tolerance(s) / b as f64,
            );
            if c.losses == 0 {
                assert_eq!(u.sb_chips(), s as f64);
            }
            if c.wins == 0 {
                assert_eq!(u.sb_chips(), -(s as f64));
            }
        }
    }
}

#[test]
fn successful_bounded_composition_preserves_orientation_control_and_state() {
    let cfg = config(1000, 50, 100);
    let state = called(cfg);
    let before = state.clone();
    let flag = AtomicBool::new(true); // Never allow accidental genuine enumeration.
    let control = EquityControl::new(&flag, Instant::now());
    let sb = hand("As", "Kh");
    let bb = hand("Qc", "Qd");
    let calls = Cell::new(0);
    for c in [counts(730541, 975909, 5854), counts(975909, 730541, 5854)] {
        let u = calculate_with(&state, sb, bb, &control, |hero, villain, received| {
            calls.set(calls.get() + 1);
            assert_eq!((hero, villain), (sb, bb));
            assert!(std::ptr::eq(received, &control));
            Ok(c)
        })
        .unwrap();
        let outcomes = [
            ShowdownOutcome::SmallBlindWin,
            ShowdownOutcome::BigBlindWin,
            ShowdownOutcome::Tie,
        ];
        let mut expected = [0.0; 2];
        for (outcome, weight) in outcomes.into_iter().zip([c.wins, c.losses, c.ties]) {
            let terminal = state
                .settle_showdown(outcome)
                .unwrap()
                .terminal_utilities()
                .unwrap()
                .unwrap();
            let literal = match outcome {
                ShowdownOutcome::SmallBlindWin => [1000, -1000],
                ShowdownOutcome::BigBlindWin => [-1000, 1000],
                ShowdownOutcome::Tie => [0, 0],
            };
            assert_eq!(terminal, literal);
            for i in 0..2 {
                expected[i] += weight as f64 / c.total as f64 * terminal[i] as f64;
            }
        }
        close(u.sb_chips(), expected[0], tolerance(1000));
        close(u.bb_chips(), expected[1], tolerance(1000));
        close(u.sb_chips() + u.bb_chips(), 0.0, 2.0 * tolerance(1000));
        assert_eq!(state, before);
        assert_eq!(state.phase(), GamePhase::CalledAllIn);
        assert_eq!(state.terminal_utilities(), Ok(None));
        assert!(state.settlement().is_none());
    }
    assert_eq!(calls.get(), 2);
}

#[test]
fn all_equity_failures_remain_typed_and_are_never_retried() {
    let state = called(config(1000, 50, 100));
    let before = state.clone();
    let flag = AtomicBool::new(true);
    let control = EquityControl::new(&flag, Instant::now());
    let board = ["2c", "3c", "4c", "5c", "6c"].map(|s| Card::parse(s).unwrap());
    for error in [
        EquityError::BoardCountMismatch {
            expected: 1712304,
            observed: 7,
        },
        EquityError::CounterInvariantViolation {
            wins: 1,
            losses: 2,
            ties: 3,
            total_boards: 9,
        },
        EquityError::Cancelled {
            completed_boards: 7,
        },
        EquityError::DeadlineExceeded {
            completed_boards: 8,
        },
        EquityError::EvaluatorFailure {
            source: crate::evaluator::EvalError::InvalidCardCount(4),
            board,
        },
    ] {
        let calls = Cell::new(0);
        let description = error.to_string();
        let result = calculate_with(
            &state,
            hand("As", "Kh"),
            hand("Qc", "Qd"),
            &control,
            |_, _, _| {
                calls.set(calls.get() + 1);
                Err(error)
            },
        )
        .unwrap_err();
        let source = result
            .source()
            .unwrap()
            .downcast_ref::<EquityError>()
            .unwrap();
        assert_eq!(source.to_string(), description);
        if matches!(source, EquityError::EvaluatorFailure { .. }) {
            assert!(source.source().is_some());
        }
        assert_eq!(calls.get(), 1);
        assert_eq!(state, before);
    }
}

#[test]
fn applicability_and_overlap_reject_before_provider() {
    let cfg = config(1000, 50, 100);
    let initial = GameState::new(cfg).unwrap();
    let response = initial
        .apply_action(SeatId::new(17), Action::Shove)
        .unwrap();
    let called = called(cfg);
    let flag = AtomicBool::new(true);
    let control = EquityControl::new(&flag, Instant::now());
    for state in [
        initial.clone(),
        response,
        initial.apply_action(SeatId::new(17), Action::Fold).unwrap(),
        called.settle_showdown(ShowdownOutcome::Tie).unwrap(),
    ] {
        let before = state.clone();
        assert_eq!(
            calculate_with(
                &state,
                hand("As", "Kh"),
                hand("Qc", "Qd"),
                &control,
                |_, _, _| panic!("provider reached")
            ),
            Err(UtilityError::WrongPhase(state.phase()))
        );
        assert_eq!(state, before);
    }
    assert!(matches!(
        calculate_with(
            &called,
            hand("As", "Kh"),
            hand("As", "Qd"),
            &control,
            |_, _, _| panic!("provider reached")
        ),
        Err(UtilityError::Equity(
            EquityError::OverlappingHoleCards { .. }
        ))
    ));
}
