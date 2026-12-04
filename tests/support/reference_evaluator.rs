//! Independent PE2 test oracle, extracted without ranking changes for PE3 Task 5A.
//! Precondition: five/best inputs are distinct, with 5 or 5..=7 Cards respectively.
//! Callers handling untrusted showdown inputs must validate before evaluation.
use std::collections::{BTreeMap, HashSet};
use study_poker_engine::cards::Card;

// Independent contract: category 0..8 (weakest first), then variable-length
// descending significance ranks. Lexicographic comparison; no production key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OracleRank(pub u8, pub Vec<u8>);

pub fn oracle_five(cards: [Card; 5]) -> OracleRank {
    assert_eq!(cards.into_iter().collect::<HashSet<_>>().len(), 5);
    let mut frequencies = BTreeMap::new();
    let mut rank_bits = 0_u16;
    let mut suits = HashSet::new();
    for card in cards {
        let rank = card.id() / 4 + 2;
        *frequencies.entry(rank).or_insert(0_u8) += 1;
        rank_bits |= 1 << (rank - 2);
        suits.insert(card.id() % 4);
    }
    // Match rank bitsets, rather than checking sorted adjacent rank differences.
    let straight = (6_u8..=14)
        .rev()
        .find(|&high| rank_bits == 0b11111 << (high - 6))
        .or_else(|| (rank_bits == 0x100f).then_some(5));
    let flush = suits.len() == 1;
    let ranks_with_count = |count| {
        frequencies
            .iter()
            .rev()
            .filter_map(|(&rank, &frequency)| (frequency == count).then_some(rank))
            .collect::<Vec<_>>()
    };
    // Select each multiplicity explicitly; never sort (count, rank) groups.
    let quads = ranks_with_count(4);
    let trips = ranks_with_count(3);
    let pairs = ranks_with_count(2);
    let singles = ranks_with_count(1);
    let descending = || {
        frequencies
            .iter()
            .rev()
            .flat_map(|(&rank, &count)| std::iter::repeat_n(rank, usize::from(count)))
            .collect::<Vec<_>>()
    };
    if let (true, Some(high)) = (flush, straight) {
        return OracleRank(8, vec![high]);
    }
    if !quads.is_empty() {
        return OracleRank(7, [quads, singles].concat());
    }
    if !trips.is_empty() && !pairs.is_empty() {
        return OracleRank(6, [trips, pairs].concat());
    }
    if flush {
        return OracleRank(5, descending());
    }
    if let Some(high) = straight {
        return OracleRank(4, vec![high]);
    }
    if !trips.is_empty() {
        return OracleRank(3, [trips, singles].concat());
    }
    if pairs.len() == 2 {
        return OracleRank(2, [pairs, singles].concat());
    }
    if pairs.len() == 1 {
        return OracleRank(1, [pairs, singles].concat());
    }
    OracleRank(0, descending())
}

pub fn oracle_best(cards: &[Card]) -> OracleRank {
    assert!((5..=7).contains(&cards.len()));
    assert_eq!(
        cards.iter().copied().collect::<HashSet<_>>().len(),
        cards.len()
    );
    let mut ranks = Vec::new();
    let mut subsets = HashSet::new();
    for mask in 0_u32..(1 << cards.len()) {
        if mask.count_ones() != 5 {
            continue;
        }
        let selected: Vec<_> = cards
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, card)| card)
            .collect();
        let subset: [Card; 5] = selected.try_into().unwrap();
        let mut ids = subset.map(Card::id);
        ids.sort_unstable();
        assert!(subsets.insert(ids));
        ranks.push(oracle_five(subset));
    }
    assert_eq!(ranks.len(), [1, 6, 21][cards.len() - 5]);
    ranks.into_iter().max().unwrap()
}
