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

const CLASS_RANK_SYMBOLS: &[u8; 13] = b"23456789TJQKA";

/// A validated canonical starting-hand class; fields are not a wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HandClass {
    high: u8,
    low: u8,
    kind: ClassKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ClassKind {
    Pair,
    Suited,
    Offsuit,
}

/// Invalid canonical starting-hand class text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassError {
    InvalidFormat,
    InvalidRank(char),
    InvalidOrder,
    InvalidSuffix(char),
}

impl HandClass {
    /// Parse canonical labels without trimming, changing case, or reordering.
    pub fn parse(text: &str) -> Result<Self, ClassError> {
        if !text.is_ascii() || !matches!(text.len(), 2 | 3) {
            return Err(ClassError::InvalidFormat);
        }
        let bytes = text.as_bytes();
        let rank_index = |symbol| {
            CLASS_RANK_SYMBOLS
                .iter()
                .position(|&rank| rank == symbol)
                .map(|index| index as u8)
                .ok_or(ClassError::InvalidRank(char::from(symbol)))
        };
        let high = rank_index(bytes[0])?;
        let low = rank_index(bytes[1])?;
        let kind = if bytes.len() == 2 {
            if high != low {
                return Err(ClassError::InvalidFormat);
            }
            ClassKind::Pair
        } else {
            if high == low {
                return Err(ClassError::InvalidFormat);
            }
            if high < low {
                return Err(ClassError::InvalidOrder);
            }
            match bytes[2] {
                b's' => ClassKind::Suited,
                b'o' => ClassKind::Offsuit,
                suffix => return Err(ClassError::InvalidSuffix(char::from(suffix))),
            }
        };
        Ok(Self { high, low, kind })
    }

    /// Classify a valid exact combination using the approved card-ID formula.
    pub fn of(combo: Combo) -> Self {
        let [first, second] = combo.cards();
        let low = first.id() / 4;
        let high = second.id() / 4;
        let kind = if high == low {
            ClassKind::Pair
        } else if first.suit() == second.suit() {
            ClassKind::Suited
        } else {
            ClassKind::Offsuit
        };
        Self { high, low, kind }
    }
}

impl fmt::Display for HandClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let high = char::from(CLASS_RANK_SYMBOLS[usize::from(self.high)]);
        let low = char::from(CLASS_RANK_SYMBOLS[usize::from(self.low)]);
        let suffix = match self.kind {
            ClassKind::Pair => "",
            ClassKind::Suited => "s",
            ClassKind::Offsuit => "o",
        };
        write!(formatter, "{high}{low}{suffix}")
    }
}

/// Enumerate pairs AA..22, then descending high/low ranks, suited before offsuit.
pub fn all_classes() -> impl Iterator<Item = HandClass> {
    let pairs = (0_u8..13).rev().map(|rank| HandClass {
        high: rank,
        low: rank,
        kind: ClassKind::Pair,
    });
    let nonpairs = (1_u8..13).rev().flat_map(|high| {
        (0..high).rev().flat_map(move |low| {
            [ClassKind::Suited, ClassKind::Offsuit]
                .into_iter()
                .map(move |kind| HandClass { high, low, kind })
        })
    });
    pairs.chain(nonpairs)
}

/// Lazily return all class members in canonical exact-combination order.
pub fn combos_for_class(class: HandClass) -> impl Iterator<Item = Combo> {
    all_combos().filter(move |&combo| HandClass::of(combo) == class)
}

impl fmt::Display for ClassError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat => formatter.write_str(
                "class must be an ASCII pair without suffix (AA) or a nonpair with s/o (AKs/AKo)",
            ),
            Self::InvalidRank(rank) => write!(
                formatter,
                "invalid class rank {rank:?}; expected 2..9, T, J, Q, K, or A"
            ),
            Self::InvalidOrder => {
                formatter.write_str("nonpair class ranks must be in descending order")
            }
            Self::InvalidSuffix(suffix) => write!(
                formatter,
                "invalid class suffix {suffix:?}; expected s or o"
            ),
        }
    }
}

impl std::error::Error for ClassError {}
