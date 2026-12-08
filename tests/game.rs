use study_poker_engine::game::{Action, ActionError, ActionRecord, GamePhase, GameState};
use study_poker_engine::game::{ConfigError, GameConfig, MAX_STARTING_STACK, Position, SeatId};
use study_poker_engine::game::{ShowdownOutcome, TerminalOutcome, TransitionError};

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

// Expected fields and all positional arrays are [SB, BB], independently derived
// from ADR-0005, never obtained by calling production accounting helpers.
struct TerminalFixture {
    outcome: TerminalOutcome,
    gross: [u64; 2],
    returned: [u64; 2],
    awards: [u64; 2],
    finals: [u64; 2],
    utilities: [i64; 2],
}

fn assert_settled(state: &GameState, expected: &TerminalFixture, history: &[ActionRecord]) {
    assert_eq!(state.validate(), Ok(()));
    assert_eq!(state.phase(), GamePhase::Settled);
    assert_eq!(state.acting_player(), None);
    assert!(state.legal_actions().is_empty());
    assert_eq!(state.history(), history);
    assert_eq!(state.pot(), 0);
    assert_eq!(state.contribution(Position::SmallBlindButton), 0);
    assert_eq!(state.contribution(Position::BigBlind), 0);
    assert_eq!(state.final_stacks().unwrap(), Some(expected.finals));
    assert_eq!(
        state.remaining(Position::SmallBlindButton),
        expected.finals[0]
    );
    assert_eq!(state.remaining(Position::BigBlind), expected.finals[1]);
    assert_eq!(
        state.terminal_utilities().unwrap(),
        Some(expected.utilities)
    );
    assert_eq!(expected.utilities[0] + expected.utilities[1], 0);
    let record = state.settlement().unwrap();
    assert_eq!(record.outcome(), expected.outcome);
    assert_eq!(record.gross_contributions(), expected.gross);
    assert_eq!(record.returned(), expected.returned);
    assert_eq!(record.awards(), expected.awards);
}

fn assert_live(state: &GameState, phase: GamePhase, amounts: [u64; 5], history: &[ActionRecord]) {
    assert_eq!(state.validate(), Ok(()));
    assert_eq!(state.phase(), phase);
    assert_eq!(
        [
            state.remaining(Position::SmallBlindButton),
            state.remaining(Position::BigBlind),
            state.contribution(Position::SmallBlindButton),
            state.contribution(Position::BigBlind),
            state.pot()
        ],
        amounts
    );
    assert_eq!(state.history(), history);
    assert!(state.settlement().is_none());
    assert_eq!(state.final_stacks().unwrap(), None);
    assert_eq!(state.terminal_utilities().unwrap(), None);
}

fn run_complete_tree(config: GameConfig, live: [[u64; 5]; 3], expected: [TerminalFixture; 5]) {
    let sb = config.seat(Position::SmallBlindButton);
    let bb = config.seat(Position::BigBlind);
    let initial = GameState::new(config).unwrap();
    let initial_copy = initial.clone();
    assert_live(&initial, GamePhase::SmallBlindDecision, live[0], &[]);
    assert_eq!(initial.acting_player(), Some(sb));
    assert_eq!(initial.legal_actions(), [Action::Fold, Action::Shove]);
    let fold = initial.apply_action(sb, Action::Fold).unwrap();
    assert_settled(&fold, &expected[0], &[ActionRecord::new(sb, Action::Fold)]);
    let shove = initial.apply_action(sb, Action::Shove).unwrap();
    let shove_copy = shove.clone();
    let sh = ActionRecord::new(sb, Action::Shove);
    assert_live(&shove, GamePhase::BigBlindResponse, live[1], &[sh]);
    assert_eq!(shove.acting_player(), Some(bb));
    assert_eq!(shove.legal_actions(), [Action::Fold, Action::Call]);
    let fold = shove.apply_action(bb, Action::Fold).unwrap();
    assert_settled(
        &fold,
        &expected[1],
        &[sh, ActionRecord::new(bb, Action::Fold)],
    );
    let called = shove.apply_action(bb, Action::Call).unwrap();
    let called_copy = called.clone();
    let history = [sh, ActionRecord::new(bb, Action::Call)];
    assert_live(&called, GamePhase::CalledAllIn, live[2], &history);
    assert_eq!(called.acting_player(), None);
    assert!(called.legal_actions().is_empty());
    for (outcome, expected) in [
        ShowdownOutcome::SmallBlindWin,
        ShowdownOutcome::BigBlindWin,
        ShowdownOutcome::Tie,
    ]
    .into_iter()
    .zip(&expected[2..])
    {
        let settled = called.settle_showdown(outcome).unwrap();
        assert_settled(&settled, expected, &history);
    }
    assert_eq!(initial, initial_copy);
    assert_eq!(shove, shove_copy);
    assert_eq!(called, called_copy);
}

#[test]
fn production_tree_matches_all_primary_literal_returns_awards_and_utilities() {
    run_complete_tree(
        GameConfig::new(SB, BB, 1000, 50, 100).unwrap(),
        [
            [950, 900, 50, 100, 150],
            [0, 900, 1000, 100, 1100],
            [0, 0, 1000, 1000, 2000],
        ],
        [
            TerminalFixture {
                outcome: TerminalOutcome::SmallBlindFold,
                gross: [50, 100],
                returned: [0, 50],
                awards: [0, 100],
                finals: [950, 1050],
                utilities: [-50, 50],
            },
            TerminalFixture {
                outcome: TerminalOutcome::BigBlindFold,
                gross: [1000, 100],
                returned: [900, 0],
                awards: [200, 0],
                finals: [1100, 900],
                utilities: [100, -100],
            },
            TerminalFixture {
                outcome: TerminalOutcome::SmallBlindWin,
                gross: [1000, 1000],
                returned: [0, 0],
                awards: [2000, 0],
                finals: [2000, 0],
                utilities: [1000, -1000],
            },
            TerminalFixture {
                outcome: TerminalOutcome::BigBlindWin,
                gross: [1000, 1000],
                returned: [0, 0],
                awards: [0, 2000],
                finals: [0, 2000],
                utilities: [-1000, 1000],
            },
            TerminalFixture {
                outcome: TerminalOutcome::Tie,
                gross: [1000, 1000],
                returned: [0, 0],
                awards: [1000, 1000],
                finals: [1000, 1000],
                utilities: [0, 0],
            },
        ],
    );
}

#[test]
fn production_tree_matches_all_odd_chip_nonstandard_blind_literals() {
    run_complete_tree(
        GameConfig::new(BB, SB, 101, 3, 7).unwrap(),
        [
            [98, 94, 3, 7, 10],
            [0, 94, 101, 7, 108],
            [0, 0, 101, 101, 202],
        ],
        [
            TerminalFixture {
                outcome: TerminalOutcome::SmallBlindFold,
                gross: [3, 7],
                returned: [0, 4],
                awards: [0, 6],
                finals: [98, 104],
                utilities: [-3, 3],
            },
            TerminalFixture {
                outcome: TerminalOutcome::BigBlindFold,
                gross: [101, 7],
                returned: [94, 0],
                awards: [14, 0],
                finals: [108, 94],
                utilities: [7, -7],
            },
            TerminalFixture {
                outcome: TerminalOutcome::SmallBlindWin,
                gross: [101, 101],
                returned: [0, 0],
                awards: [202, 0],
                finals: [202, 0],
                utilities: [101, -101],
            },
            TerminalFixture {
                outcome: TerminalOutcome::BigBlindWin,
                gross: [101, 101],
                returned: [0, 0],
                awards: [0, 202],
                finals: [0, 202],
                utilities: [-101, 101],
            },
            TerminalFixture {
                outcome: TerminalOutcome::Tie,
                gross: [101, 101],
                returned: [0, 0],
                awards: [101, 101],
                finals: [101, 101],
                utilities: [0, 0],
            },
        ],
    );
}

#[test]
fn minimum_maximum_and_bounded_small_configs_execute_the_complete_tree() {
    let mut configs = vec![
        (3, 1, 2),
        (1_u64 << 52, 1, 3),
        (1_u64 << 52, (1_u64 << 52) - 2, (1_u64 << 52) - 1),
    ];
    for stack in 4..=10 {
        for big in 2..stack {
            configs.push((stack, 1, big));
        }
    }
    for (s, small, big) in configs {
        let signed = i64::try_from(s).unwrap();
        let ss = i64::try_from(small).unwrap();
        let bb = i64::try_from(big).unwrap();
        run_complete_tree(
            GameConfig::new(SB, BB, s, small, big).unwrap(),
            [
                [s - small, s - big, small, big, small + big],
                [0, s - big, s, big, s + big],
                [0, 0, s, s, 2 * s],
            ],
            [
                TerminalFixture {
                    outcome: TerminalOutcome::SmallBlindFold,
                    gross: [small, big],
                    returned: [0, big - small],
                    awards: [0, 2 * small],
                    finals: [s - small, s + small],
                    utilities: [-ss, ss],
                },
                TerminalFixture {
                    outcome: TerminalOutcome::BigBlindFold,
                    gross: [s, big],
                    returned: [s - big, 0],
                    awards: [2 * big, 0],
                    finals: [s + big, s - big],
                    utilities: [bb, -bb],
                },
                TerminalFixture {
                    outcome: TerminalOutcome::SmallBlindWin,
                    gross: [s, s],
                    returned: [0, 0],
                    awards: [2 * s, 0],
                    finals: [2 * s, 0],
                    utilities: [signed, -signed],
                },
                TerminalFixture {
                    outcome: TerminalOutcome::BigBlindWin,
                    gross: [s, s],
                    returned: [0, 0],
                    awards: [0, 2 * s],
                    finals: [0, 2 * s],
                    utilities: [-signed, signed],
                },
                TerminalFixture {
                    outcome: TerminalOutcome::Tie,
                    gross: [s, s],
                    returned: [0, 0],
                    awards: [s, s],
                    finals: [s, s],
                    utilities: [0, 0],
                },
            ],
        );
    }
}

#[test]
fn invalid_strategic_transitions_preserve_state_history_and_error_semantics() {
    let initial = GameState::new(GameConfig::new(SB, BB, 1000, 50, 100).unwrap()).unwrap();
    let shoved = initial.apply_action(SB, Action::Shove).unwrap();
    let called = shoved.apply_action(BB, Action::Call).unwrap();
    let folded = initial.apply_action(SB, Action::Fold).unwrap();
    let settled = called.settle_showdown(ShowdownOutcome::Tie).unwrap();
    for state in [initial, shoved, called, folded, settled] {
        let before = state.clone();
        for actor in [SB, BB, SeatId::new(255)] {
            for action in [Action::Fold, Action::Shove, Action::Call] {
                if let Err(error) = state.validate_action(actor, action) {
                    assert_eq!(
                        state.apply_action(actor, action),
                        Err(TransitionError::InvalidAction(error))
                    );
                    assert_eq!(state, before);
                }
            }
        }
    }
}

#[test]
fn showdown_rejects_early_folded_and_already_settled_states_without_history_changes() {
    let initial = GameState::new(GameConfig::new(SB, BB, 1000, 50, 100).unwrap()).unwrap();
    let shove = initial.apply_action(SB, Action::Shove).unwrap();
    let called = shove.apply_action(BB, Action::Call).unwrap();
    let fold1 = initial.apply_action(SB, Action::Fold).unwrap();
    let fold2 = shove.apply_action(BB, Action::Fold).unwrap();
    let win = called
        .settle_showdown(ShowdownOutcome::SmallBlindWin)
        .unwrap();
    for state in [initial, shove, fold1, fold2, win] {
        let before = state.clone();
        for result in [
            ShowdownOutcome::SmallBlindWin,
            ShowdownOutcome::BigBlindWin,
            ShowdownOutcome::Tie,
        ] {
            assert_eq!(
                state.settle_showdown(result),
                Err(TransitionError::ShowdownNotPending(state.phase()))
            );
            assert_eq!(state, before);
        }
    }
}
