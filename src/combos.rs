use crate::cards::Card;
use std::fmt;

/// Two distinct cards in ascending card-ID order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Combo([Card; 2]);

/// Invalid input when constructing an exact two-card combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComboError {
    DuplicateCard(Card),
}

impl Combo {
    /// Reject repeated cards and normalize argument order by card ID.
    pub fn new(first: Card, second: Card) -> Result<Self, ComboError> {
        if first == second {
            return Err(ComboError::DuplicateCard(first));
        }
        let cards = if first.id() < second.id() {
            [first, second]
        } else {
            [second, first]
        };
        Ok(Self(cards))
    }

    /// Return the two distinct cards in ascending card-ID order.
    pub fn cards(self) -> [Card; 2] {
        self.0
    }

    /// Return the two constituent card bits.
    pub fn mask(self) -> u64 {
        self.0[0].mask() | self.0[1].mask()
    }

    /// Return whether the combinations share no cards.
    pub fn compatible(self, other: Self) -> bool {
        self.mask() & other.mask() == 0
    }
}

/// Lazily enumerate all 1,326 pairs in ascending `(low_id, high_id)` order.
pub fn all_combos() -> impl Iterator<Item = Combo> {
    (0_u8..51).flat_map(|low| {
        let first = Card::try_from_id(low).expect("low ID is bounded by 0..51");
        (low + 1..52).map(move |high| {
            let second = Card::try_from_id(high).expect("high ID is bounded by low+1..52");
            // The ranges ensure distinct valid cards already in canonical order.
            Combo([first, second])
        })
    })
}

impl fmt::Display for ComboError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateCard(card) => write!(formatter, "duplicate card {card} in combination"),
        }
    }
}

impl std::error::Error for ComboError {}
