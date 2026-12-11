//! Exact preflop heads-up showdown equity with explicit cooperative controls.

use crate::cards::Card;
use crate::combos::Combo;
#[cfg(test)]
use crate::evaluator::evaluate_best;
use crate::evaluator::{EvalError, HandRank, evaluate_seven_direct};
use std::cmp::Ordering as Outcome;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[cfg(test)]
mod evaluator_comparison;

/// Explicit cooperative cancellation and absolute deadline for one calculation.
///
/// This does not enforce process memory, log limits or a hard termination time.
/// Callers running full matchups need separately reviewed external supervision.
pub struct EquityControl<'a> {
    cancelled: &'a AtomicBool,
    deadline: Instant,
}

impl<'a> EquityControl<'a> {
    /// Borrow a cancellation flag and set a finite, process-local deadline.
    /// A set flag takes precedence over an expired deadline.
    pub fn new(cancelled: &'a AtomicBool, deadline: Instant) -> Self {
        Self {
            cancelled,
            deadline,
        }
    }

    fn check(&self, completed_boards: u64) -> Result<(), EquityError> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(EquityError::Cancelled { completed_boards });
        }
        if Instant::now() >= self.deadline {
            return Err(EquityError::DeadlineExceeded { completed_boards });
        }
        Ok(())
    }
}

const EXPECTED_BOARDS: u64 = 1_712_304;

/// Complete exact-matchup counts. Construction and mutation are private.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquityResult {
    wins: u64,
    losses: u64,
    ties: u64,
    total_boards: u64,
}

impl EquityResult {
    fn invariant_error(&self) -> EquityError {
        EquityError::CounterInvariantViolation {
            wins: self.wins,
            losses: self.losses,
            ties: self.ties,
            total_boards: self.total_boards,
        }
    }

    fn validate(self) -> Result<Self, EquityError> {
        if self.total_boards != EXPECTED_BOARDS {
            return Err(EquityError::BoardCountMismatch {
                expected: EXPECTED_BOARDS,
                observed: self.total_boards,
            });
        }
        let sum = self
            .wins
            .checked_add(self.losses)
            .and_then(|sum| sum.checked_add(self.ties));
        let hero = self
            .wins
            .checked_mul(2)
            .and_then(|twice| twice.checked_add(self.ties));
        let villain = self
            .losses
            .checked_mul(2)
            .and_then(|twice| twice.checked_add(self.ties));
        let denominator = self.total_boards.checked_mul(2);
        let conserved = hero.zip(villain).and_then(|(h, v)| h.checked_add(v));
        if sum != Some(self.total_boards) || denominator.is_none() || conserved != denominator {
            return Err(self.invariant_error());
        }
        Ok(self)
    }

    fn record(&mut self, outcome: Outcome) -> Result<(), EquityError> {
        let mut next = *self;
        let counter = match outcome {
            Outcome::Greater => &mut next.wins,
            Outcome::Less => &mut next.losses,
            Outcome::Equal => &mut next.ties,
        };
        *counter = counter
            .checked_add(1)
            .ok_or_else(|| self.invariant_error())?;
        next.total_boards = next
            .total_boards
            .checked_add(1)
            .ok_or_else(|| self.invariant_error())?;
        *self = next;
        Ok(())
    }
    /// Number of boards won by Hero.
    pub fn wins(&self) -> u64 {
        self.wins
    }
    /// Number of boards won by Villain.
    pub fn losses(&self) -> u64 {
        self.losses
    }
    /// Number of boards tied exactly.
    pub fn ties(&self) -> u64 {
        self.ties
    }
    /// Number of fully evaluated boards; always 1,712,304 in a public result.
    pub fn total_boards(&self) -> u64 {
        self.total_boards
    }
    /// Exact Hero numerator, 2*wins + ties, with denominator 2*total_boards.
    pub fn hero_twice_numerator(&self) -> u64 {
        self.wins
            .checked_mul(2)
            .and_then(|n| n.checked_add(self.ties))
            .expect("validated numerator")
    }
    /// Exact Villain numerator, 2*losses + ties, with denominator 2*total_boards.
    pub fn villain_twice_numerator(&self) -> u64 {
        self.losses
            .checked_mul(2)
            .and_then(|n| n.checked_add(self.ties))
            .expect("validated numerator")
    }
    /// Floating approximation of Hero's exact showdown share, including half ties.
    pub fn hero_equity(&self) -> f64 {
        self.hero_twice_numerator() as f64
            / self
                .total_boards
                .checked_mul(2)
                .expect("validated denominator") as f64
    }
    /// Floating approximation of Villain's exact showdown share.
    pub fn villain_equity(&self) -> f64 {
        self.villain_twice_numerator() as f64
            / self
                .total_boards
                .checked_mul(2)
                .expect("validated denominator") as f64
    }
}

/// A rejected input, failed invariant/evaluation or stopped incomplete calculation.
#[derive(Debug, PartialEq, Eq)]
pub enum EquityError {
    OverlappingHoleCards {
        card: Card,
    },
    BoardCountMismatch {
        expected: u64,
        observed: u64,
    },
    CounterInvariantViolation {
        wins: u64,
        losses: u64,
        ties: u64,
        total_boards: u64,
    },
    EvaluatorFailure {
        source: EvalError,
        board: [Card; 5],
    },
    Cancelled {
        completed_boards: u64,
    },
    DeadlineExceeded {
        completed_boards: u64,
    },
}

impl fmt::Display for EquityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverlappingHoleCards { card } => {
                write!(formatter, "hole cards overlap at {card}")
            }
            Self::BoardCountMismatch { expected, observed } => {
                write!(formatter, "expected {expected} boards, observed {observed}")
            }
            Self::CounterInvariantViolation {
                wins,
                losses,
                ties,
                total_boards,
            } => write!(
                formatter,
                "counter invariant violation: wins={wins}, losses={losses}, ties={ties}, total_boards={total_boards}"
            ),
            Self::EvaluatorFailure { source, board } => {
                formatter.write_str("evaluator failed on board [")?;
                for (index, card) in board.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(" ")?;
                    }
                    write!(formatter, "{card}")?;
                }
                write!(formatter, "]: {source}")
            }
            Self::Cancelled { completed_boards } => write!(
                formatter,
                "cancelled after {completed_boards} completed boards"
            ),
            Self::DeadlineExceeded { completed_boards } => write!(
                formatter,
                "deadline exceeded after {completed_boards} completed boards"
            ),
        }
    }
}

impl std::error::Error for EquityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::EvaluatorFailure { source, .. } => Some(source),
            _ => None,
        }
    }
}

struct LegalBoards {
    remaining: [Card; 48],
    indices: [usize; 5],
    done: bool,
}

impl LegalBoards {
    // Called only after the public boundary has rejected shared hole cards.
    fn new(hero: Combo, villain: Combo) -> Self {
        debug_assert!(hero.compatible(villain));
        let excluded = hero.mask() | villain.mask();
        let mut cards = (0_u8..52)
            .filter(|id| excluded & (1_u64 << id) == 0)
            .map(|id| Card::try_from_id(id).expect("deck IDs are bounded by 0..52"));
        let remaining =
            std::array::from_fn(|_| cards.next().expect("four excluded cards leave 48"));
        Self {
            remaining,
            indices: [0, 1, 2, 3, 4],
            done: false,
        }
    }
}

impl Iterator for LegalBoards {
    type Item = [Card; 5];
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let board = self.indices.map(|index| self.remaining[index]);
        // Advance the rightmost index that can move; reset its suffix minimally.
        if let Some(position) = (0..5)
            .rev()
            .find(|&position| self.indices[position] < 43 + position)
        {
            self.indices[position] += 1;
            for next in position + 1..5 {
                self.indices[next] = self.indices[next - 1] + 1;
            }
        } else {
            self.done = true;
        }
        Some(board)
    }
}

#[cfg(test)]
fn reference_hand(cards: [Card; 7]) -> Result<HandRank, EvalError> {
    evaluate_best(&cards)
}

#[cfg(test)]
fn board_outcome(hero: Combo, villain: Combo, board: [Card; 5]) -> Result<Outcome, EquityError> {
    board_outcome_with(hero, villain, board, &mut reference_hand)
}

fn board_outcome_with<F>(
    hero: Combo,
    villain: Combo,
    board: [Card; 5],
    evaluator: &mut F,
) -> Result<Outcome, EquityError>
where
    F: FnMut([Card; 7]) -> Result<HandRank, EvalError>,
{
    let [h0, h1] = hero.cards();
    let [v0, v1] = villain.cards();
    let [a, b, c, d, e] = board;
    let hero_rank = evaluator([h0, h1, a, b, c, d, e])
        .map_err(|source| EquityError::EvaluatorFailure { source, board })?;
    let villain_rank = evaluator([v0, v1, a, b, c, d, e])
        .map_err(|source| EquityError::EvaluatorFailure { source, board })?;
    Ok(hero_rank.cmp(&villain_rank))
}

fn publish(counts: EquityResult, control: &EquityControl<'_>) -> Result<EquityResult, EquityError> {
    let complete = counts.validate()?;
    control.check(complete.total_boards)?;
    Ok(complete)
}

#[cfg(test)]
fn run_boards(
    hero: Combo,
    villain: Combo,
    boards: impl Iterator<Item = [Card; 5]>,
    control: &EquityControl<'_>,
) -> Result<EquityResult, EquityError> {
    run_boards_with(hero, villain, boards, control, reference_hand)
}

fn run_boards_with<F>(
    hero: Combo,
    villain: Combo,
    boards: impl Iterator<Item = [Card; 5]>,
    control: &EquityControl<'_>,
    mut evaluator: F,
) -> Result<EquityResult, EquityError>
where
    F: FnMut([Card; 7]) -> Result<HandRank, EvalError>,
{
    control.check(0)?;
    let mut counts = EquityResult {
        wins: 0,
        losses: 0,
        ties: 0,
        total_boards: 0,
    };
    for board in boards {
        // Every board, stronger than the required once per 1,024 boards.
        control.check(counts.total_boards)?;
        counts.record(board_outcome_with(hero, villain, board, &mut evaluator)?)?;
    }
    publish(counts, control)
}

/// Stream every legal unordered board for two exact preflop hole-card combos.
///
/// Shared hole cards are rejected first (lowest shared ID), then controls are
/// checked before traversal, on every board and immediately before publication.
/// No partial exact result is returned on failure. Uses bounded working memory
/// and the checked direct seven-card evaluator; this is an expensive operation on
/// valid inputs, requiring the caller's approved execution controls.
pub fn exact_equity(
    hero: Combo,
    villain: Combo,
    control: &EquityControl<'_>,
) -> Result<EquityResult, EquityError> {
    exact_equity_with(hero, villain, control, evaluate_seven_direct)
}

#[cfg(test)]
fn reference_equity(
    hero: Combo,
    villain: Combo,
    control: &EquityControl<'_>,
) -> Result<EquityResult, EquityError> {
    exact_equity_with(hero, villain, control, reference_hand)
}

fn exact_equity_with<F>(
    hero: Combo,
    villain: Combo,
    control: &EquityControl<'_>,
    evaluator: F,
) -> Result<EquityResult, EquityError>
where
    F: FnMut([Card; 7]) -> Result<HandRank, EvalError>,
{
    let shared = hero.mask() & villain.mask();
    if shared != 0 {
        return Err(EquityError::OverlappingHoleCards {
            card: Card::try_from_id(shared.trailing_zeros() as u8)
                .expect("shared bit belongs to a valid Combo card"),
        });
    }
    control.check(0)?;
    run_boards_with(
        hero,
        villain,
        LegalBoards::new(hero, villain),
        control,
        evaluator,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counters(wins: u64, losses: u64, ties: u64, total_boards: u64) -> EquityResult {
        EquityResult {
            wins,
            losses,
            ties,
            total_boards,
        }
    }

    fn card(id: u8) -> Card {
        Card::try_from_id(id).unwrap()
    }

    fn pair(ids: [u8; 2]) -> Combo {
        Combo::new(card(ids[0]), card(ids[1])).unwrap()
    }

    fn text_pair(first: &str, second: &str) -> Combo {
        Combo::new(Card::parse(first).unwrap(), Card::parse(second).unwrap()).unwrap()
    }

    fn board(text: &str) -> [Card; 5] {
        text.split_whitespace()
            .map(|s| Card::parse(s).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    #[test]
    fn known_boards_resolve_pairs_categories_kickers_and_board_only_ties() {
        for (hero, villain, cards, expected) in [
            (
                text_pair("Ac", "Ad"),
                text_pair("Kh", "Ks"),
                "2c 3d 7h 9s Jc",
                Outcome::Greater,
            ),
            (
                text_pair("Ah", "Kh"),
                text_pair("Qc", "Qd"),
                "2h 5h 9h Js 3c",
                Outcome::Greater,
            ),
            (
                text_pair("As", "Qd"),
                text_pair("Ah", "Jd"),
                "Ac 7s 6h 4c 2d",
                Outcome::Greater,
            ),
            (
                text_pair("2c", "3d"),
                text_pair("4c", "5d"),
                "Th Jh Qh Kh Ah",
                Outcome::Equal,
            ),
        ] {
            assert_eq!(
                board_outcome(hero, villain, board(cards)),
                Ok(expected),
                "{cards}"
            );
            assert_eq!(
                board_outcome(villain, hero, board(cards)),
                Ok(expected.reverse()),
                "swapped {cards}"
            );
        }
    }

    #[test]
    fn invalid_known_boards_preserve_evaluator_cause_and_failing_board() {
        let hero = text_pair("Ac", "Ad");
        let villain = text_pair("Kh", "Ks");
        for (text, duplicate) in [
            ("Ac 2d 3h 4s 8c", "Ac"),
            ("Kh 2d 3h 4s 8c", "Kh"),
            ("2c 2d 3h 4s 2c", "2c"),
        ] {
            let cards = board(text);
            let error = board_outcome(hero, villain, cards).unwrap_err();
            let source = EvalError::DuplicateCard(Card::parse(duplicate).unwrap());
            assert_eq!(
                error,
                EquityError::EvaluatorFailure {
                    source,
                    board: cards
                }
            );
            assert_eq!(
                std::error::Error::source(&error).unwrap().to_string(),
                source.to_string()
            );
        }
    }

    #[test]
    fn bounded_cancellation_during_traversal_reports_only_completed_boards() {
        let cancelled = AtomicBool::new(false);
        let control = EquityControl::new(
            &cancelled,
            Instant::now() + std::time::Duration::from_secs(30),
        );
        let hero = pair([48, 49]);
        let villain = pair([50, 51]);
        let mut visited = 0;
        let boards = LegalBoards::new(hero, villain).take(3).inspect(|_| {
            visited += 1;
            if visited == 3 {
                cancelled.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(
            run_boards(hero, villain, boards, &control),
            Err(EquityError::Cancelled {
                completed_boards: 2
            })
        );
        assert_eq!(visited, 3);
    }

    #[test]
    fn a_bounded_prefix_cannot_be_published_as_exact_equity() {
        let cancelled = AtomicBool::new(false);
        let control = EquityControl::new(
            &cancelled,
            Instant::now() + std::time::Duration::from_secs(30),
        );
        let hero = pair([48, 49]);
        let villain = pair([50, 51]);
        assert_eq!(
            run_boards(
                hero,
                villain,
                LegalBoards::new(hero, villain).take(2),
                &control
            ),
            Err(EquityError::BoardCountMismatch {
                expected: 1_712_304,
                observed: 2,
            })
        );
    }

    #[test]
    fn publication_rechecks_cancellation_and_deadline_after_complete_validation() {
        let cancelled = AtomicBool::new(false);
        let control = EquityControl::new(
            &cancelled,
            Instant::now() + std::time::Duration::from_secs(30),
        );
        let counts = counters(5, EXPECTED_BOARDS - 6, 1, EXPECTED_BOARDS);
        assert_eq!(publish(counts, &control), Ok(counts));
        cancelled.store(true, Ordering::Relaxed);
        assert_eq!(
            publish(counts, &control),
            Err(EquityError::Cancelled {
                completed_boards: EXPECTED_BOARDS
            })
        );
        cancelled.store(false, Ordering::Relaxed);
        let expired = EquityControl::new(
            &cancelled,
            Instant::now() - std::time::Duration::from_secs(1),
        );
        assert_eq!(
            publish(counts, &expired),
            Err(EquityError::DeadlineExceeded {
                completed_boards: EXPECTED_BOARDS
            })
        );
    }

    #[test]
    fn evaluator_failure_stops_the_bounded_kernel() {
        let cancelled = AtomicBool::new(false);
        let control = EquityControl::new(
            &cancelled,
            Instant::now() + std::time::Duration::from_secs(30),
        );
        let cards = board("Ac 2d 3h 4s 8c");
        assert_eq!(
            run_boards(
                text_pair("Ac", "Ad"),
                text_pair("Kh", "Ks"),
                std::iter::once(cards),
                &control
            ),
            Err(EquityError::EvaluatorFailure {
                source: EvalError::DuplicateCard(Card::parse("Ac").unwrap()),
                board: cards
            })
        );
    }

    fn verify_board_inventory(hero: [u8; 2], villain: [u8; 2], first: [u8; 5], last: [u8; 5]) {
        let mut boards = LegalBoards::new(pair(hero), pair(villain));
        let excluded = [hero[0], hero[1], villain[0], villain[1]];
        let independent_deck: Vec<_> = (0_u8..52).filter(|id| !excluded.contains(id)).collect();
        assert_eq!(boards.remaining.map(Card::id).as_slice(), independent_deck);
        assert_eq!(boards.remaining.len(), 48);
        let expected = (48_u64 * 47 * 46 * 45 * 44) / (5 * 4 * 3 * 2);
        assert_eq!(expected, 1_712_304);
        let mut count = 0_u64;
        let mut previous = None;
        for board in boards.by_ref() {
            let ids = board.map(Card::id);
            if count == 0 {
                assert_eq!(ids, first);
            }
            assert!(ids.windows(2).all(|p| p[0] < p[1]));
            for id in ids {
                assert!(id < 52 && !excluded.contains(&id));
            }
            if let Some(previous) = previous {
                assert!(ids > previous);
            }
            previous = Some(ids);
            count += 1;
        }
        assert_eq!(count, expected);
        assert_eq!(previous, Some(last));
        assert_eq!(boards.next(), None);
        assert_eq!(boards.next(), None);
    }

    #[test]
    fn ace_pair_board_inventory_is_complete_legal_and_strictly_lexicographic() {
        verify_board_inventory([48, 49], [50, 51], [0, 1, 2, 3, 4], [43, 44, 45, 46, 47]);
    }

    #[test]
    fn scattered_exclusions_preserve_noncontiguous_ids_and_complete_inventory() {
        verify_board_inventory([0, 7], [22, 51], [1, 2, 3, 4, 5], [46, 47, 48, 49, 50]);
    }

    #[test]
    fn synthetic_complete_results_preserve_exact_half_ties_and_conservation() {
        let n = 1_712_304;
        for (w, l, t, h2, v2) in [
            (n, 0, 0, 2 * n, 0),
            (0, n, 0, 0, 2 * n),
            (0, 0, n, n, n),
            (5, n - 6, 1, 11, 2 * n - 11),
        ] {
            let result = counters(w, l, t, n).validate().unwrap();
            assert_eq!(
                (
                    result.wins(),
                    result.losses(),
                    result.ties(),
                    result.total_boards()
                ),
                (w, l, t, n)
            );
            assert_eq!(result.hero_twice_numerator(), h2);
            assert_eq!(result.villain_twice_numerator(), v2);
            assert_eq!(h2 + v2, 2 * n);
            assert_eq!(result.hero_equity(), h2 as f64 / (2 * n) as f64);
            assert_eq!(result.villain_equity(), v2 as f64 / (2 * n) as f64);
            assert!(
                (result.hero_equity() + result.villain_equity() - 1.0).abs() <= 4.0 * f64::EPSILON
            );
            assert!((0.0..=1.0).contains(&result.hero_equity()));
        }
    }

    #[test]
    fn incomplete_totals_and_invalid_or_overflowing_counters_are_errors() {
        for total in [0, 1, EXPECTED_BOARDS - 1, EXPECTED_BOARDS + 1, u64::MAX] {
            assert_eq!(
                counters(total, 0, 0, total).validate(),
                Err(EquityError::BoardCountMismatch {
                    expected: 1_712_304,
                    observed: total,
                })
            );
        }
        for (w, l, t) in [
            (1, 2, 3),
            (EXPECTED_BOARDS, 1, 0),
            (u64::MAX, 1, 0),
            (0, u64::MAX, 2),
            (u64::MAX, 0, 0),
        ] {
            assert_eq!(
                counters(w, l, t, EXPECTED_BOARDS).validate(),
                Err(EquityError::CounterInvariantViolation {
                    wins: w,
                    losses: l,
                    ties: t,
                    total_boards: EXPECTED_BOARDS,
                })
            );
        }
    }

    #[test]
    fn record_orients_outcomes_and_rejects_overflow_without_mutation() {
        let mut result = counters(0, 0, 0, 0);
        for outcome in [Outcome::Greater, Outcome::Less, Outcome::Equal] {
            result.record(outcome).unwrap();
        }
        assert_eq!(result, counters(1, 1, 1, 3));
        for (mut result, outcome) in [
            (counters(u64::MAX, 0, 0, 0), Outcome::Greater),
            (counters(0, u64::MAX, 0, 0), Outcome::Less),
            (counters(0, 0, u64::MAX, 0), Outcome::Equal),
            (counters(0, 0, 0, u64::MAX), Outcome::Greater),
        ] {
            let before = result;
            assert!(matches!(
                result.record(outcome),
                Err(EquityError::CounterInvariantViolation { .. })
            ));
            assert_eq!(result, before);
        }
    }

    /// PE3-R4 only: sequential component costs, never a complete showdown.
    /// Fixed budgets: 4 * 1,000 validation batches, 32,768 boards and 54,000
    /// evaluations over nine hands; no warmup, retry or historical benchmark.
    #[test]
    #[ignore = "PE3-R4 bounded release component measurement; select this exact entry only"]
    fn pe3_r4_component_costs() {
        use crate::ranges::WeightedRange;
        use std::hint::black_box;
        use std::time::Duration;

        fn timed(label: &str, count: usize, deadline: Instant, mut operation: impl FnMut(usize)) {
            let started = Instant::now();
            for index in 0..count {
                assert!(Instant::now() < deadline, "{label}: stopped before {index}");
                operation(index);
                assert!(Instant::now() < deadline, "{label}: stopped after {index}");
            }
            let elapsed = started.elapsed();
            assert!(!elapsed.is_zero());
            println!(
                "PE3_D02 phase={label} count={count} elapsed_ns={} units_per_second={:.3} ns_per_unit={:.3}",
                elapsed.as_nanos(),
                count as f64 / elapsed.as_secs_f64(),
                elapsed.as_nanos() as f64 / count as f64
            );
        }

        if cfg!(debug_assertions) {
            panic!("component measurements require release mode");
        }
        const VALIDATION_BATCHES: usize = 1_000;
        const BOARDS: usize = 32_768;
        const EVALUATIONS: usize = 54_000;
        const LIMIT: Duration = Duration::from_secs(20);
        // Setup is outside component timings: four combos and one source range.
        let hero = text_pair("As", "Kh");
        let opponent = text_pair("Qc", "Qd");
        let entries = [
            (opponent, 3.0),
            (text_pair("As", "Ac"), 10.0),
            (text_pair("2c", "3d"), 0.0),
        ];
        let range = WeightedRange::try_from_entries(&entries).unwrap();
        let cancelled = AtomicBool::new(true);
        let validation_started = Instant::now();
        let validation_deadline = validation_started + LIMIT;
        let control = EquityControl::new(&cancelled, validation_deadline);
        // One card/combo batch = eight parses and four Combo constructors.
        timed(
            "card_combo_batch",
            VALIDATION_BATCHES,
            validation_deadline,
            |_| {
                for (a, b) in [("As", "Kh"), ("Qc", "Qd"), ("As", "Ac"), ("2c", "3d")] {
                    let a = Card::parse(black_box(a)).unwrap();
                    let b = Card::parse(black_box(b)).unwrap();
                    black_box(Combo::new(black_box(a), black_box(b)).unwrap());
                }
            },
        );
        timed(
            "range_construction",
            VALIDATION_BATCHES,
            validation_deadline,
            |_| {
                black_box(WeightedRange::try_from_entries(black_box(&entries)).unwrap());
            },
        );
        timed(
            "conditioning",
            VALIDATION_BATCHES,
            validation_deadline,
            |_| {
                let conditioned = black_box(&range).conditioned_for(black_box(hero)).unwrap();
                assert_eq!(conditioned.entries(), &[(opponent, 1.0)]);
                black_box(conditioned);
            },
        );
        // Two public checks per batch, both guaranteed to reject before boards:
        // overlap precedence, then valid holes with pre-set cancellation.
        timed(
            "exact_preflight_batch",
            VALIDATION_BATCHES,
            validation_deadline,
            |_| {
                assert!(matches!(
                    black_box(exact_equity(black_box(hero), black_box(hero), &control)),
                    Err(EquityError::OverlappingHoleCards { .. })
                ));
                assert!(matches!(
                    black_box(exact_equity(black_box(hero), black_box(opponent), &control)),
                    Err(EquityError::Cancelled {
                        completed_boards: 0
                    })
                ));
            },
        );
        assert!(validation_started.elapsed() < LIMIT);
        println!(
            "PE3_D02 validation_batches={} validation_component_ns={}",
            4 * VALIDATION_BATCHES,
            validation_started.elapsed().as_nanos()
        );

        // The production private iterator is accessible only in this cfg(test)
        // module. Stream a lexicographic prefix; no ranking, archive or copy.
        let enumeration_deadline = Instant::now() + LIMIT;
        let mut boards = LegalBoards::new(black_box(hero), black_box(opponent));
        timed("legal_boards", BOARDS, enumeration_deadline, |_| {
            black_box(
                boards
                    .next()
                    .expect("bounded prefix must have a next board"),
            );
        });

        // Setup parses nine distinct seven-card inputs spanning all categories.
        // No evaluator call occurs during setup or warmup.
        let texts = [
            "Ac Kd 9h 7s 5c 3d 2h",
            "Ac Ad Kh Qs 9c 5d 2h",
            "Ac Ad Kh Ks 9c 5d 2h",
            "Ac Ad Ah Ks 9c 5d 2h",
            "Ac 2d 3h 4s 5c 9d Kh",
            "Ac Jc 9c 7c 3c Kd 2h",
            "Ac Ad Ah Ks Kc 5d 2h",
            "Ac Ad Ah As Kc 5d 2h",
            "As Ks Qs Js Ts 2c 3d",
        ];
        let hands: [[Card; 7]; 9] = texts.map(|text| {
            let mut cards = text.split_whitespace().map(|s| Card::parse(s).unwrap());
            let hand = std::array::from_fn(|_| cards.next().unwrap());
            assert!(cards.next().is_none());
            hand
        });
        println!(
            "PE3_D02 seven_card_distinct_hands={} warmup_calls=0",
            hands.len()
        );
        let evaluation_deadline = Instant::now() + LIMIT;
        timed("seven_card", EVALUATIONS, evaluation_deadline, |index| {
            black_box(evaluate_best(black_box(&hands[index % hands.len()])).unwrap());
        });
    }
}
