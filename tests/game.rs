use study_poker_engine::game::{Action, ActionError, ActionRecord, GamePhase, GameState};
use study_poker_engine::game::{ConfigError, GameConfig, MAX_STARTING_STACK, Position, SeatId};

const SB: SeatId = SeatId::new(17);
const BB: SeatId = SeatId::new(42);

#[test]
fn configuration_preserves_exact_inputs_and_maps_distinct_seats_to_positions() {
    for (stack, small, big) in [(1000, 50, 100), (101, 3, 7), (3, 1, 2)] {
        let c = GameConfig::new(SB, BB, stack, small, big).unwrap();
        assert_eq!(c.starting_stack(), stack);
        assert_eq!(c.posted_blind(Position::SmallBlindButton), small);
        assert_eq!(c.posted_blind(Position::BigBlind), big);
        assert_eq!(c.seat(Position::SmallBlindButton), SB);
        assert_eq!(c.seat(Position::BigBlind), BB);
        assert_eq!(c.position(SB), Some(Position::SmallBlindButton));
        assert_eq!(c.position(BB), Some(Position::BigBlind));
        assert_eq!(c.position(SeatId::new(9)), None);
        assert_eq!(SB.value(), 17);
    }
}

#[test]
fn seat_labels_do_not_determine_button_or_impose_an_order() {
    let c = GameConfig::new(BB, SB, 101, 3, 7).unwrap();
    assert_eq!(c.seat(Position::SmallBlindButton), BB);
    assert_eq!(c.position(SB), Some(Position::BigBlind));
    assert!(GameConfig::new(SeatId::new(0), SeatId::new(255), 3, 1, 2).is_ok());
}

#[test]
fn invalid_configuration_boundaries_return_specific_errors() {
    for (stack, small, big, error) in [
        (0, 1, 2, ConfigError::ZeroStartingStack),
        (
            1000,
            0,
            100,
            ConfigError::ZeroBlind(Position::SmallBlindButton),
        ),
        (1000, 50, 0, ConfigError::ZeroBlind(Position::BigBlind)),
        (100, 50, 100, ConfigError::InsufficientStack),
        (99, 50, 100, ConfigError::InsufficientStack),
        (1000, 100, 100, ConfigError::BlindOrder),
        (1000, 101, 100, ConfigError::BlindOrder),
        (
            MAX_STARTING_STACK + 1,
            1,
            2,
            ConfigError::StackLimitExceeded {
                supplied: MAX_STARTING_STACK + 1,
                maximum: MAX_STARTING_STACK,
            },
        ),
        (
            u64::MAX,
            1,
            2,
            ConfigError::StackLimitExceeded {
                supplied: u64::MAX,
                maximum: MAX_STARTING_STACK,
            },
        ),
    ] {
        assert_eq!(GameConfig::new(SB, BB, stack, small, big), Err(error));
    }
    assert_eq!(
        GameConfig::new(SB, SB, 1000, 50, 100),
        Err(ConfigError::DuplicateSeats(SB))
    );
}

#[test]
fn maximum_domain_and_near_stack_blinds_are_accepted_without_smaller_cap() {
    assert_eq!(MAX_STARTING_STACK, 4_503_599_627_370_496);
    let c = GameConfig::new(
        SB,
        BB,
        MAX_STARTING_STACK,
        MAX_STARTING_STACK - 2,
        MAX_STARTING_STACK - 1,
    )
    .unwrap();
    assert_eq!(c.total_chips(), 9_007_199_254_740_992);
}

#[test]
fn configuration_failures_have_standard_error_context() {
    let error = GameConfig::new(SB, BB, 100, 50, 100).unwrap_err();
    let error: &dyn std::error::Error = &error;
    assert!(error.to_string().contains("InsufficientStack"));
    assert!(error.source().is_none());
}

#[test]
fn initial_states_match_independent_post_blind_accounting_fixtures() {
    for (stack, small, big, sb_remaining, bb_remaining, pot, total) in [
        (1000, 50, 100, 950, 900, 150, 2000),
        (101, 3, 7, 98, 94, 10, 202),
        (3, 1, 2, 2, 1, 3, 6),
        (
            4_503_599_627_370_496,
            1,
            3,
            4_503_599_627_370_495,
            4_503_599_627_370_493,
            4,
            9_007_199_254_740_992,
        ),
        (
            4_503_599_627_370_496,
            4_503_599_627_370_494,
            4_503_599_627_370_495,
            2,
            1,
            9_007_199_254_740_989,
            9_007_199_254_740_992,
        ),
    ] {
        let config = GameConfig::new(SB, BB, stack, small, big).unwrap();
        let state = GameState::new(config).unwrap();
        assert_eq!(state.config(), config);
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            assert_eq!(state.starting_stack(position), stack);
        }
        assert_eq!(state.remaining(Position::SmallBlindButton), sb_remaining);
        assert_eq!(state.remaining(Position::BigBlind), bb_remaining);
        assert_eq!(state.contribution(Position::SmallBlindButton), small);
        assert_eq!(state.contribution(Position::BigBlind), big);
        assert_eq!(state.posted_blind(Position::SmallBlindButton), small);
        assert_eq!(state.posted_blind(Position::BigBlind), big);
        assert_eq!(state.pot(), pot);
        assert_eq!(config.total_chips(), total);
        assert_eq!(sb_remaining + bb_remaining + state.pot(), total);
        assert_eq!(state.phase(), GamePhase::SmallBlindDecision);
        assert_eq!(state.acting_player(), Some(SB));
        assert_eq!(state.legal_actions(), [Action::Fold, Action::Shove]);
        assert!(state.history().is_empty());
        assert!(state.settlement().is_none());
        assert_eq!(state.validate(), Ok(()));
    }
}

#[test]
fn phases_derive_the_exact_actor_and_strategic_action_table() {
    let c = GameConfig::new(SB, BB, 1000, 50, 100).unwrap();
    for (phase, actor, actions) in [
        (
            GamePhase::SmallBlindDecision,
            Some(SB),
            vec![Action::Fold, Action::Shove],
        ),
        (
            GamePhase::BigBlindResponse,
            Some(BB),
            vec![Action::Fold, Action::Call],
        ),
        (GamePhase::CalledAllIn, None, vec![]),
        (GamePhase::Settled, None, vec![]),
    ] {
        assert_eq!(phase.acting_player(&c), actor);
        assert_eq!(phase.legal_actions(), actions);
        for seat in [SB, BB, SeatId::new(255)] {
            for action in [Action::Fold, Action::Shove, Action::Call] {
                let result = phase.validate_action(&c, seat, action);
                assert_eq!(
                    result.is_ok(),
                    actor == Some(seat) && actions.contains(&action)
                );
            }
        }
    }
}

#[test]
fn history_descriptions_accept_only_approved_prefixes_and_phase_pairs() {
    let c = GameConfig::new(SB, BB, 1000, 50, 100).unwrap();
    let sf = ActionRecord::new(SB, Action::Fold);
    let ss = ActionRecord::new(SB, Action::Shove);
    let bf = ActionRecord::new(BB, Action::Fold);
    let bc = ActionRecord::new(BB, Action::Call);
    assert_eq!(ss.actor(), SB);
    assert_eq!(ss.action(), Action::Shove);
    let accepted = [
        (GamePhase::SmallBlindDecision, vec![]),
        (GamePhase::BigBlindResponse, vec![ss]),
        (GamePhase::CalledAllIn, vec![ss, bc]),
        (GamePhase::Settled, vec![sf]),
        (GamePhase::Settled, vec![ss, bf]),
        (GamePhase::Settled, vec![ss, bc]),
    ];
    for (phase, history) in &accepted {
        assert!(phase.validate_history(&c, history).is_ok());
    }
    let alphabet: Vec<_> = [SB, BB, SeatId::new(255)]
        .into_iter()
        .flat_map(|seat| {
            [Action::Fold, Action::Shove, Action::Call]
                .map(|action| ActionRecord::new(seat, action))
        })
        .collect();
    let mut histories = vec![vec![]];
    for length in 1..=3 {
        let previous: Vec<_> = histories
            .iter()
            .filter(|h| h.len() == length - 1)
            .cloned()
            .collect();
        histories.extend(previous.into_iter().flat_map(|history| {
            alphabet.iter().map(move |record| {
                let mut next = history.clone();
                next.push(*record);
                next
            })
        }));
    }
    for phase in [
        GamePhase::SmallBlindDecision,
        GamePhase::BigBlindResponse,
        GamePhase::CalledAllIn,
        GamePhase::Settled,
    ] {
        for history in &histories {
            let expected = accepted.iter().any(|(p, h)| *p == phase && h == history);
            assert_eq!(
                phase.validate_history(&c, history).is_ok(),
                expected,
                "{phase:?} {history:?}"
            );
        }
    }
}

#[test]
fn initial_action_validation_is_typed_read_only_and_does_not_apply_actions() {
    let state = GameState::new(GameConfig::new(SB, BB, 1000, 50, 100).unwrap()).unwrap();
    let before = state.clone();
    assert_eq!(
        state.validate_action(BB, Action::Fold),
        Err(ActionError::WrongActor {
            expected: SB,
            actual: BB
        })
    );
    assert_eq!(
        state.validate_action(SB, Action::Call),
        Err(ActionError::IllegalAction {
            phase: GamePhase::SmallBlindDecision,
            action: Action::Call
        })
    );
    assert!(state.validate_action(SB, Action::Fold).is_ok());
    assert!(state.validate_action(SB, Action::Shove).is_ok());
    assert_eq!(state, before);
}
