use super::*;

// Explicit synthetic states for phases PE4.3 cannot yet produce in production.
// These are literal accounting fixtures, not applied betting transitions.
fn fixture(phase: GamePhase) -> GameState {
    let sb = SeatId::new(17);
    let bb = SeatId::new(42);
    let config = GameConfig::new(sb, bb, 1000, 50, 100).unwrap();
    let shove = ActionRecord::new(sb, Action::Shove);
    let call = ActionRecord::new(bb, Action::Call);
    let (remaining, contributions, pot, history, settlement) = match phase {
        GamePhase::SmallBlindDecision => ([950, 900], [50, 100], 150, vec![], None),
        GamePhase::BigBlindResponse => ([0, 900], [1000, 100], 1100, vec![shove], None),
        GamePhase::CalledAllIn => ([0, 0], [1000, 1000], 2000, vec![shove, call], None),
        GamePhase::Settled => (
            [1000, 1000],
            [0, 0],
            0,
            vec![shove, call],
            Some(SettlementRecord {
                outcome: TerminalOutcome::Tie,
                gross_contributions: [1000, 1000],
                returned: [0, 0],
                awards: [1000, 1000],
            }),
        ),
    };
    GameState {
        config,
        remaining,
        contributions,
        pot,
        history,
        phase,
        settlement,
    }
}

#[test]
fn synthetic_noninitial_phases_pass_structural_invariants_without_transitions() {
    for phase in [
        GamePhase::SmallBlindDecision,
        GamePhase::BigBlindResponse,
        GamePhase::CalledAllIn,
        GamePhase::Settled,
    ] {
        assert_eq!(fixture(phase).validate(), Ok(()));
    }
    let pending = fixture(GamePhase::CalledAllIn);
    let settled = fixture(GamePhase::Settled);
    assert_eq!(pending.history(), settled.history());
    assert_eq!(pending.pot(), 2000);
    assert_eq!(settled.pot(), 0);
    assert!(pending.settlement().is_none());
    let record = settled.settlement().unwrap();
    assert_eq!(record.outcome(), TerminalOutcome::Tie);
    assert_eq!(record.gross_contributions(), [1000, 1000]);
    assert_eq!(record.returned(), [0, 0]);
    assert_eq!(record.awards(), [1000, 1000]);
}

#[test]
fn synthetic_chance_and_settled_states_reject_every_action_without_mutation() {
    for phase in [GamePhase::CalledAllIn, GamePhase::Settled] {
        let state = fixture(phase);
        let before = state.clone();
        for actor in [SeatId::new(17), SeatId::new(42)] {
            for action in [Action::Fold, Action::Shove, Action::Call] {
                assert_eq!(
                    state.validate_action(actor, action),
                    Err(ActionError::NoStrategicActions(phase))
                );
                assert_eq!(state, before);
            }
        }
    }
}

#[test]
fn synthetic_response_rejects_wrong_actor_and_repeated_shove_without_mutation() {
    let state = fixture(GamePhase::BigBlindResponse);
    let before = state.clone();
    assert_eq!(
        state.validate_action(SeatId::new(17), Action::Shove),
        Err(ActionError::WrongActor {
            expected: SeatId::new(42),
            actual: SeatId::new(17)
        })
    );
    assert_eq!(
        state.validate_action(SeatId::new(42), Action::Shove),
        Err(ActionError::IllegalAction {
            phase: GamePhase::BigBlindResponse,
            action: Action::Shove
        })
    );
    assert!(state.validate_action(SeatId::new(42), Action::Call).is_ok());
    assert!(state.validate_action(SeatId::new(42), Action::Fold).is_ok());
    assert_eq!(state, before);
}

#[test]
fn live_invariants_reject_corrupt_balances_pot_and_wrong_phase_amounts() {
    let mut state = fixture(GamePhase::SmallBlindDecision);
    state.remaining[0] = 951;
    assert_eq!(
        state.validate(),
        Err(StateError::PlayerBalance(Position::SmallBlindButton))
    );
    let mut state = fixture(GamePhase::SmallBlindDecision);
    state.pot = 151;
    assert_eq!(state.validate(), Err(StateError::PotMismatch));
    // Conserves all chips and each player's balance but is not an approved phase.
    let mut state = fixture(GamePhase::SmallBlindDecision);
    state.remaining = [951, 900];
    state.contributions = [49, 100];
    state.pot = 149;
    assert_eq!(state.validate(), Err(StateError::PhaseAmountsMismatch));
    let mut state = fixture(GamePhase::BigBlindResponse);
    state.history.clear();
    assert_eq!(
        state.validate(),
        Err(StateError::HistoryPhaseMismatch(
            GamePhase::BigBlindResponse
        ))
    );
}

#[test]
fn settlement_presence_and_cleared_live_funds_are_required() {
    let mut state = fixture(GamePhase::Settled);
    state.settlement = None;
    assert_eq!(state.validate(), Err(StateError::MissingSettlement));
    let mut state = fixture(GamePhase::Settled);
    state.pot = 1;
    assert_eq!(state.validate(), Err(StateError::LiveFundsAfterSettlement));
    let mut state = fixture(GamePhase::Settled);
    state.contributions[1] = 1;
    assert_eq!(state.validate(), Err(StateError::LiveFundsAfterSettlement));
    let mut state = fixture(GamePhase::Settled);
    state.remaining[0] = 1001;
    assert_eq!(state.validate(), Err(StateError::ChipConservation));
    let mut live = fixture(GamePhase::CalledAllIn);
    live.settlement = fixture(GamePhase::Settled).settlement;
    assert_eq!(live.validate(), Err(StateError::UnexpectedSettlement));
    let mut settled = fixture(GamePhase::Settled);
    settled.settlement.as_mut().unwrap().outcome = TerminalOutcome::SmallBlindFold;
    assert_eq!(
        settled.validate(),
        Err(StateError::SettlementHistoryMismatch)
    );
}

#[test]
fn private_overflow_and_underflow_fixtures_fail_explicitly() {
    let mut state = fixture(GamePhase::SmallBlindDecision);
    state.remaining[0] = u64::MAX;
    state.contributions[0] = 1;
    assert!(matches!(
        state.validate(),
        Err(StateError::ArithmeticOverflow(_))
    ));
    let mut state = fixture(GamePhase::Settled);
    state.remaining = [u64::MAX, 1];
    assert!(matches!(
        state.validate(),
        Err(StateError::ArithmeticOverflow(_))
    ));
    let mut c = fixture(GamePhase::SmallBlindDecision).config;
    c.starting_stack = 0;
    assert!(matches!(
        GameState::new(c),
        Err(StateError::ArithmeticOverflow(_))
    ));
    c.starting_stack = u64::MAX;
    c.blinds = [u64::MAX - 2, u64::MAX - 1];
    assert!(matches!(
        GameState::new(c),
        Err(StateError::ArithmeticOverflow(_))
    ));
}

#[test]
fn action_validation_exposes_invalid_state_as_original_error_and_stays_read_only() {
    let mut state = fixture(GamePhase::SmallBlindDecision);
    state.pot = 0;
    let before = state.clone();
    let error = state
        .validate_action(SeatId::new(17), Action::Shove)
        .unwrap_err();
    assert_eq!(error, ActionError::InvalidState(StateError::PotMismatch));
    assert_eq!(state, before);
    let error: &dyn std::error::Error = &error;
    assert!(error.source().unwrap().to_string().contains("PotMismatch"));
}
