use std::error::Error;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use study_poker_engine::cards::Card;
use study_poker_engine::combos::Combo;
use study_poker_engine::equity::{EquityControl, EquityError};
use study_poker_engine::game::{Action, GameConfig, GamePhase, GameState, SeatId, ShowdownOutcome};
use study_poker_engine::utility::{UtilityError, calculate_called_showdown_utility};

fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn initial() -> GameState {
    GameState::new(GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap())
        .unwrap()
}
fn called() -> GameState {
    initial()
        .apply_action(SeatId::new(17), Action::Shove)
        .unwrap()
        .apply_action(SeatId::new(42), Action::Call)
        .unwrap()
}

#[test]
fn actual_equity_api_propagates_pre_cancelled_and_expired_controls_without_enumeration() {
    let state = called();
    let before = state.clone();
    for cancelled in [true, false] {
        let flag = AtomicBool::new(cancelled);
        let control = EquityControl::new(&flag, Instant::now());
        let error =
            calculate_called_showdown_utility(&state, hand("As", "Kh"), hand("Qc", "Qd"), &control)
                .unwrap_err();
        let expected = if cancelled {
            EquityError::Cancelled {
                completed_boards: 0,
            }
        } else {
            EquityError::DeadlineExceeded {
                completed_boards: 0,
            }
        };
        assert_eq!(
            error.source().unwrap().downcast_ref::<EquityError>(),
            Some(&expected)
        );
        assert_eq!(error, UtilityError::Equity(expected));
        assert_eq!(state, before);
        assert_eq!(state.terminal_utilities(), Ok(None));
    }
}

#[test]
fn overlapping_hands_reject_before_cancelled_calculation() {
    let state = called();
    let before = state.clone();
    let flag = AtomicBool::new(true);
    let control = EquityControl::new(&flag, Instant::now());
    assert_eq!(
        calculate_called_showdown_utility(&state, hand("As", "Kh"), hand("As", "Qd"), &control),
        Err(UtilityError::Equity(EquityError::OverlappingHoleCards {
            card: Card::parse("As").unwrap()
        }))
    );
    assert_eq!(state, before);
}

#[test]
fn all_inapplicable_phases_reject_without_state_changes() {
    let initial = initial();
    let response = initial
        .apply_action(SeatId::new(17), Action::Shove)
        .unwrap();
    let fold = initial.apply_action(SeatId::new(17), Action::Fold).unwrap();
    let settled = called()
        .settle_showdown(ShowdownOutcome::SmallBlindWin)
        .unwrap();
    let flag = AtomicBool::new(true);
    let control = EquityControl::new(&flag, Instant::now());
    for state in [initial, response, fold, settled] {
        let before = state.clone();
        assert_ne!(state.phase(), GamePhase::CalledAllIn);
        assert_eq!(
            calculate_called_showdown_utility(&state, hand("As", "Kh"), hand("Qc", "Qd"), &control),
            Err(UtilityError::WrongPhase(state.phase()))
        );
        assert_eq!(state, before);
    }
}
