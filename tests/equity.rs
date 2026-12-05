use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use study_poker_engine::cards::Card;
use study_poker_engine::combos::Combo;
use study_poker_engine::equity::{EquityControl, EquityError, exact_equity};

fn combo(first: &str, second: &str) -> Combo {
    Combo::new(Card::parse(first).unwrap(), Card::parse(second).unwrap()).unwrap()
}

#[test]
fn overlaps_report_the_lowest_shared_card_in_both_orientations() {
    let cancelled = AtomicBool::new(true);
    let control = EquityControl::new(&cancelled, Instant::now() - Duration::from_secs(1));
    for (hero, villain, shared) in [
        (combo("Ac", "Ad"), combo("Ad", "Kh"), "Ad"),
        (combo("Ad", "Ac"), combo("Ac", "Ad"), "Ac"),
    ] {
        for (first, second) in [(hero, villain), (villain, hero)] {
            assert_eq!(
                exact_equity(first, second, &control),
                Err(EquityError::OverlappingHoleCards {
                    card: Card::parse(shared).unwrap(),
                })
            );
        }
    }
}

#[test]
fn pre_cancelled_valid_pair_returns_no_result_or_processed_boards() {
    let cancelled = AtomicBool::new(true);
    let control = EquityControl::new(&cancelled, Instant::now() + Duration::from_secs(1));
    assert_eq!(
        exact_equity(combo("Ac", "Ad"), combo("Ah", "As"), &control),
        Err(EquityError::Cancelled {
            completed_boards: 0
        })
    );
}

#[test]
fn expired_valid_pair_returns_no_result_or_processed_boards() {
    let cancelled = AtomicBool::new(false);
    let control = EquityControl::new(&cancelled, Instant::now() - Duration::from_secs(1));
    assert_eq!(
        exact_equity(combo("Ac", "Ad"), combo("Ah", "As"), &control),
        Err(EquityError::DeadlineExceeded {
            completed_boards: 0
        })
    );
}

#[test]
fn typed_errors_have_context_and_only_evaluator_failures_have_a_source() {
    use std::error::Error;
    use study_poker_engine::evaluator::EvalError;
    let card = Card::parse("Ac").unwrap();
    let board = [card; 5];
    let errors = [
        EquityError::OverlappingHoleCards { card },
        EquityError::BoardCountMismatch {
            expected: 1_712_304,
            observed: 2,
        },
        EquityError::CounterInvariantViolation {
            wins: 1,
            losses: 2,
            ties: 3,
            total_boards: 4,
        },
        EquityError::EvaluatorFailure {
            source: EvalError::DuplicateCard(card),
            board,
        },
        EquityError::Cancelled {
            completed_boards: 7,
        },
        EquityError::DeadlineExceeded {
            completed_boards: 8,
        },
    ];
    for (error, fragments) in errors.iter().zip([
        vec!["Ac"],
        vec!["1712304", "2"],
        vec!["1", "2", "3", "4"],
        vec!["Ac", "duplicate"],
        vec!["7"],
        vec!["8"],
    ]) {
        let message = error.to_string();
        for fragment in fragments {
            assert!(message.contains(fragment), "{message}");
        }
        assert_eq!(
            error.source().is_some(),
            matches!(error, EquityError::EvaluatorFailure { .. })
        );
    }
}
