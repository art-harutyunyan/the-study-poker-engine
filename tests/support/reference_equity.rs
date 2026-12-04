//! Shared Task 5A reference showdown and direct board selection; test-only.
use std::cmp::Ordering;
use std::collections::HashSet;
use study_poker_engine::cards::{Card, CardError};
use study_poker_engine::combos::Combo;
#[path = "reference_evaluator.rs"]
mod reference_evaluator;
use reference_evaluator::oracle_best;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OracleError {
    HoleOverlap(Card),
    DuplicateBoardCard(Card),
    BoardHoleOverlap(Card),
    BoardLength(usize),
    BoardCard(CardError),
    DistinctCardCount(usize),
    InvalidCombinationShape,
    ArithmeticOverflow,
    OrdinalOutOfRange(u64),
    SampleSize(usize),
    DuplicateOrdinal(u64),
    #[allow(dead_code)] // Constructed by the separate reference-supervised crate.
    Cancelled,
    #[allow(dead_code)] // Constructed by the separate reference-supervised crate.
    DeadlineExceeded,
}

pub fn oracle_outcome(
    hero: Combo,
    villain: Combo,
    board: [Card; 5],
) -> Result<Ordering, OracleError> {
    oracle_outcome_checked(hero, villain, board, || Ok(()))
}

/// Check before work, between immutable PE2 evaluations, and before return.
/// One seven-card oracle_best (21 subsets) is the non-cooperative maximum.
pub fn oracle_outcome_checked(
    hero: Combo,
    villain: Combo,
    board: [Card; 5],
    mut checkpoint: impl FnMut() -> Result<(), OracleError>,
) -> Result<Ordering, OracleError> {
    checkpoint()?;
    let mut holes = HashSet::new();
    for card in hero.cards().into_iter().chain(villain.cards()) {
        if !holes.insert(card) {
            return Err(OracleError::HoleOverlap(card));
        }
    }
    validate_board(board)?;
    for card in board {
        if !holes.insert(card) {
            return Err(OracleError::BoardHoleOverlap(card));
        }
    }
    if holes.len() != 9 {
        return Err(OracleError::DistinctCardCount(holes.len()));
    }
    let [a, b, c, d, e] = board;
    let [h0, h1] = hero.cards();
    let [v0, v1] = villain.cards();
    let hero_rank = oracle_best(&[h0, h1, a, b, c, d, e]);
    checkpoint()?;
    let villain_rank = oracle_best(&[v0, v1, a, b, c, d, e]);
    checkpoint()?;
    Ok(hero_rank.cmp(&villain_rank))
}

pub fn validate_board(board: [Card; 5]) -> Result<(), OracleError> {
    let mut seen = HashSet::new();
    for card in board {
        if !seen.insert(card) {
            return Err(OracleError::DuplicateBoardCard(card));
        }
    }
    Ok(())
}

pub fn parse_board(text: &str) -> Result<[Card; 5], OracleError> {
    let tokens: Vec<_> = text.split_whitespace().collect();
    if tokens.len() != 5 {
        return Err(OracleError::BoardLength(tokens.len()));
    }
    let cards = tokens
        .into_iter()
        .map(|s| Card::parse(s).map_err(OracleError::BoardCard))
        .collect::<Result<Vec<_>, _>>()?;
    let board: [Card; 5] = cards
        .try_into()
        .map_err(|v: Vec<Card>| OracleError::BoardLength(v.len()))?;
    validate_board(board)?;
    Ok(board)
}

pub const MAX_SELECTED: usize = 256;

pub fn choose(n: u64, k: u64) -> Result<u64, OracleError> {
    if k > n {
        return Err(OracleError::InvalidCombinationShape);
    }
    let k = k.min(n - k);
    let mut value = 1_u64;
    for i in 1..=k {
        let factor = n
            .checked_sub(k)
            .and_then(|base| base.checked_add(i))
            .ok_or(OracleError::ArithmeticOverflow)?;
        // Wide intermediate avoids rejecting a fitting coefficient just because
        // multiplication before exact division would overflow u64 (e.g. C(64,32)).
        let next = u128::from(value)
            .checked_mul(u128::from(factor))
            .and_then(|p| p.checked_div(u128::from(i)))
            .ok_or(OracleError::ArithmeticOverflow)?;
        value = u64::try_from(next).map_err(|_| OracleError::ArithmeticOverflow)?;
    }
    Ok(value)
}

pub fn lex_indices(n: usize, k: usize, ordinal: u64) -> Result<Vec<usize>, OracleError> {
    if n > 52 || k > 5 || k > n {
        return Err(OracleError::InvalidCombinationShape);
    }
    if ordinal >= choose(n as u64, k as u64)? {
        return Err(OracleError::OrdinalOutOfRange(ordinal));
    }
    let mut residual = ordinal;
    let mut start = 0;
    let mut indices = Vec::with_capacity(k);
    for position in 0..k {
        let suffix_width = k - position - 1;
        for candidate in start..n - suffix_width {
            // All tuples beginning with this prefix form one contiguous block.
            // Skip its binomial size; never visit the boards inside the block.
            let block = choose((n - candidate - 1) as u64, suffix_width as u64)?;
            if residual < block {
                indices.push(candidate);
                start = candidate + 1;
                break;
            }
            residual = residual
                .checked_sub(block)
                .ok_or(OracleError::ArithmeticOverflow)?;
        }
    }
    if indices.len() != k {
        return Err(OracleError::OrdinalOutOfRange(ordinal));
    }
    Ok(indices)
}

pub struct ReferenceBoards {
    pub deck: [Card; 48],
}

impl ReferenceBoards {
    #[allow(dead_code)]
    pub fn at_ordinal(&self, ordinal: u64) -> Result<[Card; 5], OracleError> {
        let indices: [usize; 5] = lex_indices(48, 5, ordinal)?
            .try_into()
            .map_err(|_| OracleError::InvalidCombinationShape)?;
        Ok(indices.map(|i| self.deck[i]))
    }
    pub fn new(hero: Combo, villain: Combo) -> Result<Self, OracleError> {
        let mut excluded = HashSet::new();
        for card in hero.cards().into_iter().chain(villain.cards()) {
            if !excluded.insert(card) {
                return Err(OracleError::HoleOverlap(card));
            }
        }
        let available = (0..52)
            .map(Card::try_from_id)
            .collect::<Result<Vec<_>, _>>()
            .map_err(OracleError::BoardCard)?;
        let remaining: Vec<_> = available
            .into_iter()
            .filter(|c| !excluded.contains(c))
            .collect();
        let deck = remaining
            .try_into()
            .map_err(|_| OracleError::InvalidCombinationShape)?;
        Ok(Self { deck })
    }

    pub fn select(&self, ordinals: &[u64]) -> Result<Vec<[Card; 5]>, OracleError> {
        if ordinals.is_empty() || ordinals.len() > MAX_SELECTED {
            return Err(OracleError::SampleSize(ordinals.len()));
        }
        let count = choose(48, 5)?;
        let mut seen = HashSet::new();
        // Validate the whole request before producing any selected board.
        for &ordinal in ordinals {
            if ordinal >= count {
                return Err(OracleError::OrdinalOutOfRange(ordinal));
            }
            if !seen.insert(ordinal) {
                return Err(OracleError::DuplicateOrdinal(ordinal));
            }
        }
        ordinals
            .iter()
            .map(|&ordinal| {
                let indices: [usize; 5] = lex_indices(48, 5, ordinal)?
                    .try_into()
                    .map_err(|_| OracleError::InvalidCombinationShape)?;
                Ok(indices.map(|i| self.deck[i]))
            })
            .collect()
    }
}

pub fn spread_ordinals(size: usize) -> Result<Vec<u64>, OracleError> {
    if size == 0 || size > MAX_SELECTED {
        return Err(OracleError::SampleSize(size));
    }
    if size == 1 {
        return Ok(vec![0]);
    }
    let last = choose(48, 5)?
        .checked_sub(1)
        .ok_or(OracleError::ArithmeticOverflow)?;
    (0..size)
        .map(|i| {
            (i as u64)
                .checked_mul(last)
                .and_then(|p| p.checked_div((size - 1) as u64))
                .ok_or(OracleError::ArithmeticOverflow)
        })
        .collect()
}
