//! Checked direct seven-card evaluation for exact equity; subset reference retained.
use super::{EvalError, HandCategory, HandRank};
use crate::cards::Card;

fn bit(rank: u8) -> u16 {
    1_u16 << (rank - 2)
}

fn straight_high(mask: u16) -> Option<u8> {
    for high in (6..=14).rev() {
        let run = 0b11111_u16 << (high - 6);
        if mask & run == run {
            return Some(high);
        }
    }
    (mask & 0x100f == 0x100f).then_some(5)
}

/// Highest distinct ranks, with exact zero padding; callers prove availability.
fn highest(mask: u16, count: usize) -> [u8; 5] {
    let mut ranks = [0; 5];
    let mut used = 0;
    for rank in (2..=14).rev() {
        if mask & bit(rank) != 0 {
            ranks[used] = rank;
            used += 1;
            if used == count {
                break;
            }
        }
    }
    ranks
}

pub(crate) fn evaluate_seven(cards: [Card; 7]) -> Result<HandRank, EvalError> {
    let mut seen = 0_u64;
    // Validate the entire array before classification, preserving first-repeat order.
    for card in cards {
        if seen & card.mask() != 0 {
            return Err(EvalError::DuplicateCard(card));
        }
        seen |= card.mask();
    }
    let mut counts = [0_u8; 15];
    let mut mask = 0_u16;
    let mut suit_masks = [0_u16; 4];
    let mut suit_counts = [0_u8; 4];
    for card in cards {
        let rank = card.id() / 4 + 2;
        let suit = usize::from(card.id() % 4);
        counts[usize::from(rank)] += 1;
        mask |= bit(rank);
        suit_masks[suit] |= bit(rank);
        suit_counts[suit] += 1;
    }
    // Two qualifying flush suits would need at least ten distinct cards.
    let flush_suit = suit_counts.iter().position(|&count| count >= 5);
    if let Some(high) = flush_suit.and_then(|suit| straight_high(suit_masks[suit])) {
        return Ok(HandRank {
            category: HandCategory::StraightFlush,
            tiebreak: [high, 0, 0, 0, 0],
        });
    }
    if let Some(quad) = (2..=14).rev().find(|&r| counts[usize::from(r)] == 4) {
        return Ok(HandRank {
            category: HandCategory::FourOfAKind,
            tiebreak: [quad, highest(mask & !bit(quad), 1)[0], 0, 0, 0],
        });
    }
    let trip = (2..=14).rev().find(|&r| counts[usize::from(r)] >= 3);
    if let Some(trip) = trip {
        // A second trip can supply the pair; maximize trip first, then pair.
        if let Some(pair) = (2..=14)
            .rev()
            .find(|&r| r != trip && counts[usize::from(r)] >= 2)
        {
            return Ok(HandRank {
                category: HandCategory::FullHouse,
                tiebreak: [trip, pair, 0, 0, 0],
            });
        }
    }
    if let Some(suit) = flush_suit {
        return Ok(HandRank {
            category: HandCategory::Flush,
            tiebreak: highest(suit_masks[suit], 5),
        });
    }
    if let Some(high) = straight_high(mask) {
        return Ok(HandRank {
            category: HandCategory::Straight,
            tiebreak: [high, 0, 0, 0, 0],
        });
    }
    if let Some(trip) = trip {
        let kickers = highest(mask & !bit(trip), 2);
        return Ok(HandRank {
            category: HandCategory::ThreeOfAKind,
            tiebreak: [trip, kickers[0], kickers[1], 0, 0],
        });
    }
    let mut pairs = 0_u16;
    for rank in 2..=14 {
        if counts[usize::from(rank)] >= 2 {
            pairs |= bit(rank);
        }
    }
    if pairs.count_ones() >= 2 {
        let [high, low, ..] = highest(pairs, 2);
        return Ok(HandRank {
            category: HandCategory::TwoPair,
            tiebreak: [
                high,
                low,
                highest(mask & !bit(high) & !bit(low), 1)[0],
                0,
                0,
            ],
        });
    }
    if pairs != 0 {
        let pair = highest(pairs, 1)[0];
        let kickers = highest(mask & !bit(pair), 3);
        return Ok(HandRank {
            category: HandCategory::OnePair,
            tiebreak: [pair, kickers[0], kickers[1], kickers[2], 0],
        });
    }
    Ok(HandRank {
        category: HandCategory::HighCard,
        tiebreak: highest(mask, 5),
    })
}

#[cfg(test)]
mod tests;
