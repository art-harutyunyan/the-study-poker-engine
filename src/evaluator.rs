use crate::cards::Card;
use std::fmt;

/// Categories in increasing strength; discriminants are not a wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandCategory {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

/// A checked showdown rank. Greater values are stronger; suits never break ties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct HandRank {
    category: HandCategory,
    tiebreak: [u8; 5],
}

impl HandRank {
    /// Inspect the category without exposing the private comparison key.
    pub fn category(self) -> HandCategory {
        self.category
    }
}

/// Invalid input to exact hand evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalError {
    DuplicateCard(Card),
}

impl fmt::Display for EvalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateCard(card) => write!(formatter, "duplicate card {card} in hand"),
        }
    }
}

impl std::error::Error for EvalError {}

/// Exactly rank five distinct cards. No suit has greater showdown strength.
pub fn evaluate_five(cards: [Card; 5]) -> Result<HandRank, EvalError> {
    let mut seen = 0_u64;
    let mut counts = [0_u8; 15];
    let mut ranks = [0_u8; 5];
    for (index, card) in cards.iter().copied().enumerate() {
        if seen & card.mask() != 0 {
            return Err(EvalError::DuplicateCard(card));
        }
        seen |= card.mask();
        // Approved rank-major IDs map to poker rank values 2..=14.
        let rank = card.id() / 4 + 2;
        counts[usize::from(rank)] += 1;
        ranks[index] = rank;
    }
    ranks.sort_unstable_by(|a, b| b.cmp(a));
    let flush = cards.iter().all(|card| card.suit() == cards[0].suit());
    let straight_high = if ranks == [14, 5, 4, 3, 2] {
        Some(5)
    } else if ranks.windows(2).all(|pair| pair[0] == pair[1] + 1) {
        Some(ranks[0])
    } else {
        None
    };

    // At most five distinct ranks. Sort groups by multiplicity, then rank.
    let mut groups = [(0_u8, 0_u8); 5];
    let mut group_count = 0;
    for rank in 2_u8..=14 {
        let count = counts[usize::from(rank)];
        if count != 0 {
            groups[group_count] = (count, rank);
            group_count += 1;
        }
    }
    groups.sort_unstable_by(|a, b| b.cmp(a));
    let mut tiebreak = groups.map(|(_, rank)| rank);
    let category = if let Some(high) = straight_high {
        tiebreak = [high, 0, 0, 0, 0];
        if flush {
            HandCategory::StraightFlush
        } else {
            HandCategory::Straight
        }
    } else if groups[0].0 == 4 {
        HandCategory::FourOfAKind
    } else if groups[0].0 == 3 && groups[1].0 == 2 {
        HandCategory::FullHouse
    } else if flush {
        tiebreak = ranks;
        HandCategory::Flush
    } else if groups[0].0 == 3 {
        HandCategory::ThreeOfAKind
    } else if groups[0].0 == 2 && groups[1].0 == 2 {
        HandCategory::TwoPair
    } else if groups[0].0 == 2 {
        HandCategory::OnePair
    } else {
        tiebreak = ranks;
        HandCategory::HighCard
    };
    Ok(HandRank { category, tiebreak })
}
