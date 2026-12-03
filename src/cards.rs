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

/// Invalid input at the card-construction boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardError {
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
