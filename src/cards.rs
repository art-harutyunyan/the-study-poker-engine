use std::fmt;

const RANK_SYMBOLS: &[u8; 13] = b"23456789TJQKA";
const SUIT_SYMBOLS: &[u8; 4] = b"cdhs";
const RANKS: [Rank; 13] = [
    Rank::Two,
    Rank::Three,
    Rank::Four,
    Rank::Five,
    Rank::Six,
    Rank::Seven,
    Rank::Eight,
    Rank::Nine,
    Rank::Ten,
    Rank::Jack,
    Rank::Queen,
    Rank::King,
    Rank::Ace,
];
const SUITS: [Suit; 4] = [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades];

/// A valid card, identified by `4 * rank_index + suit_index` in `0..=51`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card(u8);

/// A set of unique cards, using only bits 0..=51 of a private mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeckMask(u64);

impl DeckMask {
    /// Build a set, rejecting the first repeated card in input order.
    pub fn from_cards(cards: &[Card]) -> Result<Self, CardError> {
        let mut bits = 0;
        for &card in cards {
            let bit = card.mask();
            if bits & bit != 0 {
                return Err(CardError::DuplicateCard(card));
            }
            bits |= bit;
        }
        Ok(Self(bits))
    }

    /// Check membership without allocating.
    pub fn contains(self, card: Card) -> bool {
        self.0 & card.mask() != 0
    }

    /// Return the number of unique cards.
    pub fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Return whether the set contains no cards.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Iterate a snapshot in ascending card-ID order without allocating.
    pub fn iter(self) -> impl Iterator<Item = Card> {
        let mut remaining = self.0;
        std::iter::from_fn(move || {
            if remaining == 0 {
                return None;
            }
            // Only validated Cards can set bits, so this ID is in 0..=51.
            let id = remaining.trailing_zeros() as u8;
            remaining &= remaining - 1;
            Some(Card(id))
        })
    }
}

/// Poker ranks in ascending order; enum discriminants are not a wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rank {
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

/// Suits in canonical `c, d, h, s` order, without a strength ordering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

/// Invalid card input, including repeated cards when constructing a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardError {
    DuplicateCard(Card),
    InvalidId(u8),
    InvalidFormat,
    InvalidRank(char),
    InvalidSuit(char),
}

impl Card {
    /// Reject IDs outside the standard 52-card deck.
    pub fn try_from_id(id: u8) -> Result<Self, CardError> {
        if id < 52 {
            Ok(Self(id))
        } else {
            Err(CardError::InvalidId(id))
        }
    }

    /// Parse exactly one uppercase rank and one lowercase suit, without trimming.
    pub fn parse(text: &str) -> Result<Self, CardError> {
        if text.len() != 2 || !text.is_ascii() {
            return Err(CardError::InvalidFormat);
        }
        let bytes = text.as_bytes();
        let rank_index = RANK_SYMBOLS
            .iter()
            .position(|&symbol| symbol == bytes[0])
            .ok_or(CardError::InvalidRank(char::from(bytes[0])))?;
        let suit_index = SUIT_SYMBOLS
            .iter()
            .position(|&symbol| symbol == bytes[1])
            .ok_or(CardError::InvalidSuit(char::from(bytes[1])))?;
        // Indices from these fixed tables bound the formula to 0..=51.
        Self::try_from_id((4 * rank_index + suit_index) as u8)
    }

    /// Return the stable card ID.
    pub fn id(self) -> u8 {
        self.0
    }

    /// Return the rank associated with this valid ID.
    pub fn rank(self) -> Rank {
        RANKS[usize::from(self.0 / 4)]
    }

    /// Return the suit associated with this valid ID.
    pub fn suit(self) -> Suit {
        SUITS[usize::from(self.0 % 4)]
    }

    /// Return the single set bit at this card's ID.
    pub fn mask(self) -> u64 {
        1_u64 << self.0
    }
}

impl fmt::Display for Card {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rank = char::from(RANK_SYMBOLS[usize::from(self.0 / 4)]);
        let suit = char::from(SUIT_SYMBOLS[usize::from(self.0 % 4)]);
        write!(formatter, "{rank}{suit}")
    }
}

impl fmt::Display for CardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateCard(card) => write!(formatter, "duplicate card {card}"),
            Self::InvalidId(id) => write!(formatter, "card ID {id} is outside 0..=51"),
            Self::InvalidFormat => {
                formatter.write_str("card text must contain exactly two ASCII characters")
            }
            Self::InvalidRank(rank) => {
                write!(
                    formatter,
                    "invalid rank {rank:?}; expected 2..9, T, J, Q, K, or A"
                )
            }
            Self::InvalidSuit(suit) => {
                write!(formatter, "invalid suit {suit:?}; expected c, d, h, or s")
            }
        }
    }
}

impl std::error::Error for CardError {}
