//! Bounded showdown comparisons only. No full-equity entry or execution grant.
use std::cmp::Ordering;
use std::collections::HashSet;
use study_poker_engine::cards::{Card, CardError};
use study_poker_engine::combos::Combo;
use study_poker_engine::evaluator::evaluate_best;

#[path = "support/reference_evaluator.rs"]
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
}

pub fn oracle_outcome(
    hero: Combo,
    villain: Combo,
    board: [Card; 5],
) -> Result<Ordering, OracleError> {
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
    Ok(oracle_best(&[h0, h1, a, b, c, d, e]).cmp(&oracle_best(&[v0, v1, a, b, c, d, e])))
}

fn validate_board(board: [Card; 5]) -> Result<(), OracleError> {
    let mut seen = HashSet::new();
    for card in board {
        if !seen.insert(card) {
            return Err(OracleError::DuplicateBoardCard(card));
        }
    }
    Ok(())
}

fn parse_board(text: &str) -> Result<[Card; 5], OracleError> {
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

fn card(text: &str) -> Card {
    Card::parse(text).unwrap()
}

fn combo(text: &str) -> Combo {
    let cards: Vec<_> = text.split_whitespace().map(card).collect();
    assert_eq!(cards.len(), 2);
    Combo::new(cards[0], cards[1]).unwrap()
}

// These expectations are reasoned from poker rules, not production results.
// (name, hero, villain, board, expected Hero ordering, reason)
const GOLDENS: [(&str, &str, &str, &str, Ordering, &str); 17] = [
    (
        "high card",
        "As Qd",
        "Ks Jd",
        "2c 4h 7s 9c Tc",
        Ordering::Greater,
        "ace high beats king high; neither has a pair or straight",
    ),
    (
        "pair rank",
        "Ac Ad",
        "Kc Kd",
        "2c 5h 8s 9c Jh",
        Ordering::Greater,
        "pair of aces beats pair of kings",
    ),
    (
        "pair kicker",
        "As Qd",
        "Ah Jd",
        "Ac 9h 7s 4c 2d",
        Ordering::Greater,
        "both pair aces; queen kicker beats jack",
    ),
    (
        "two pair",
        "As Kd",
        "Qc Qd",
        "Ah Kh 8c 5s 2h",
        Ordering::Greater,
        "aces and kings beat one pair of queens",
    ),
    (
        "trips",
        "7c 7d",
        "As Kd",
        "7h Js 9c 4d 2s",
        Ordering::Greater,
        "three sevens beat ace high",
    ),
    (
        "straight",
        "9c 8d",
        "Ac Ah",
        "7s 6h 5c Kd 2s",
        Ordering::Greater,
        "nine-high straight beats pair of aces",
    ),
    (
        "wheel",
        "As 2d",
        "Kc Kd",
        "3c 4h 5s 9d Jh",
        Ordering::Greater,
        "ace plays low in five-high straight, beating kings",
    ),
    (
        "flush",
        "Ah 9h",
        "As Ad",
        "Kh 7h 2h Qc 3s",
        Ordering::Greater,
        "five hearts beat pair of aces",
    ),
    (
        "full house",
        "Qc Qd",
        "As Kd",
        "Qh 7c 7d 2s 9h",
        Ordering::Greater,
        "queens full of sevens beat pair of sevens",
    ),
    (
        "quads",
        "8c 8d",
        "As Ah",
        "8h 8s Kc 4d 2h",
        Ordering::Greater,
        "four eights beat aces and eights",
    ),
    (
        "straight flush",
        "9h 8h",
        "As Ad",
        "7h 6h 5h Kc 2d",
        Ordering::Greater,
        "nine-high heart straight flush beats aces",
    ),
    (
        "board plays",
        "2c 3d",
        "4c 5d",
        "Ts Js Qs Ks As",
        Ordering::Equal,
        "royal flush is entirely on board",
    ),
    (
        "different holes tie",
        "As Kd",
        "Ah Kc",
        "Qc Jd Ts 2h 3s",
        Ordering::Equal,
        "both distinct AK holdings make Broadway",
    ),
    (
        "flush kicker",
        "Ah 3c",
        "Kh 4c",
        "Qh 9h 7h 2h 5s",
        Ordering::Greater,
        "ace-high flush beats king-high flush",
    ),
    (
        "full house trips rank",
        "Ac Ad",
        "Kc Kd",
        "Ah Kh 2c 2d 3s",
        Ordering::Greater,
        "aces full of twos beat kings full of twos",
    ),
    (
        "quad kicker",
        "As 2d",
        "Kh 3d",
        "9c 9d 9h 9s 4c",
        Ordering::Greater,
        "shared four nines; ace kicker beats king",
    ),
    (
        "two pair kicker",
        "Qc 3c",
        "Jc 4c",
        "Ac Ad Kc Kd 2s",
        Ordering::Greater,
        "shared aces and kings; queen kicker beats jack",
    ),
];

const PERMUTATIONS: [[u8; 4]; 2] = [[1, 2, 3, 0], [3, 1, 2, 0]];

fn permute(card: Card, suits: [u8; 4]) -> Card {
    Card::try_from_id(card.id() / 4 * 4 + suits[usize::from(card.id() % 4)]).unwrap()
}

fn permute_combo(combo: Combo, suits: [u8; 4]) -> Combo {
    let [a, b] = combo.cards().map(|c| permute(c, suits));
    Combo::new(a, b).unwrap()
}

fn assert_symmetries(hero: Combo, villain: Combo, board: [Card; 5], expected: Ordering) {
    assert_eq!(
        oracle_outcome(villain, hero, board),
        Ok(expected.reverse()),
        "swap {hero:?} {villain:?} {board:?}"
    );
    for suits in PERMUTATIONS {
        assert_eq!(
            oracle_outcome(
                permute_combo(hero, suits),
                permute_combo(villain, suits),
                board.map(|c| permute(c, suits))
            ),
            Ok(expected),
            "suits={suits:?} {hero:?} {villain:?} {board:?}"
        );
    }
}

#[test]
fn manually_reasoned_showdowns_cover_all_categories_kickers_and_ties() {
    for (name, h, v, b, expected, why) in GOLDENS {
        let (hero, villain, board) = (combo(h), combo(v), parse_board(b).unwrap());
        assert_eq!(
            oracle_outcome(hero, villain, board),
            Ok(expected),
            "{name}: {why}"
        );
        assert_symmetries(hero, villain, board, expected);
    }
}

#[test]
fn invalid_showdowns_return_typed_errors_never_ties() {
    let hero = combo("As Kh");
    let villain = combo("Qc Qd");
    let valid = [card("2c"), card("4h"), card("7s"), card("9c"), card("Tc")];
    for first in 0..5 {
        for second in first + 1..5 {
            let mut board = valid;
            board[second] = board[first];
            assert_eq!(
                oracle_outcome(hero, villain, board),
                Err(OracleError::DuplicateBoardCard(board[first]))
            );
        }
    }
    for hole in hero.cards().into_iter().chain(villain.cards()) {
        for index in 0..5 {
            let mut board = valid;
            board[index] = hole;
            assert_eq!(
                oracle_outcome(hero, villain, board),
                Err(OracleError::BoardHoleOverlap(hole))
            );
        }
    }
    for other in [combo("As 3c"), combo("Kh 3c"), hero] {
        assert!(matches!(
            oracle_outcome(hero, other, valid),
            Err(OracleError::HoleOverlap(_))
        ));
    }
}

#[test]
fn invalid_board_construction_is_rejected_at_the_boundary() {
    for text in ["", "2c 3d 4h 5s", "2c 3d 4h 5s 6c 7d"] {
        assert_eq!(
            parse_board(text),
            Err(OracleError::BoardLength(text.split_whitespace().count()))
        );
    }
    assert_eq!(
        parse_board("2c 3d 4h 5s Xx"),
        Err(OracleError::BoardCard(CardError::InvalidRank('X')))
    );
    assert_eq!(
        parse_board("2c 3d 4h 5s 2c"),
        Err(OracleError::DuplicateBoardCard(card("2c")))
    );
    assert_eq!(Card::try_from_id(52), Err(CardError::InvalidId(52)));
    assert!(Combo::new(card("As"), card("As")).is_err());
}

#[test]
fn suit_maps_are_explicit_bijections_preserving_ranks() {
    for suits in PERMUTATIONS {
        assert_eq!(suits.into_iter().collect::<HashSet<_>>().len(), 4);
        let ids: Vec<_> = (0..52)
            .map(|id| {
                let changed = permute(Card::try_from_id(id).unwrap(), suits);
                assert_eq!(changed.id() / 4, id / 4);
                assert_eq!(changed.id() % 4, suits[usize::from(id % 4)]);
                changed.id()
            })
            .collect();
        assert_eq!(ids.into_iter().collect::<HashSet<_>>().len(), 52);
    }
}

fn production_outcome(hero: Combo, villain: Combo, board: [Card; 5]) -> Ordering {
    let [a, b, c, d, e] = board;
    let [h0, h1] = hero.cards();
    let [v0, v1] = villain.cards();
    evaluate_best(&[h0, h1, a, b, c, d, e])
        .unwrap()
        .cmp(&evaluate_best(&[v0, v1, a, b, c, d, e]).unwrap())
}

const MAX_SELECTED: usize = 256;
const PRIMARY_BUDGET: usize = 1024;
const CANDIDATES: [(&str, &str, &str); 3] = [
    ("A", "Ac Ad", "Ah As"),
    ("B", "As Kh", "Qc Qd"),
    ("C", "7c 6c", "Ad Kh"),
];

fn choose(n: u64, k: u64) -> Result<u64, OracleError> {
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

fn lex_indices(n: usize, k: usize, ordinal: u64) -> Result<Vec<usize>, OracleError> {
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

struct ReferenceBoards {
    deck: [Card; 48],
}

impl ReferenceBoards {
    fn new(hero: Combo, villain: Combo) -> Result<Self, OracleError> {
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

    fn select(&self, ordinals: &[u64]) -> Result<Vec<[Card; 5]>, OracleError> {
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

fn spread_ordinals(size: usize) -> Result<Vec<u64>, OracleError> {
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

#[test]
fn checked_combinatorics_counts_without_traversal_and_rejects_overflow() {
    for (n, k, count) in [
        (0, 0, 1),
        (5, 5, 1),
        (7, 3, 35),
        (48, 5, 1_712_304),
        (52, 2, 1326),
        (64, 32, 1_832_624_140_942_590_534),
    ] {
        assert_eq!(choose(n, k), Ok(count));
    }
    // Independent product identity, checked at every arithmetic boundary.
    let numerator = [48_u64, 47, 46, 45, 44]
        .into_iter()
        .try_fold(1_u64, u64::checked_mul)
        .unwrap();
    let denominator = [1_u64, 2, 3, 4, 5]
        .into_iter()
        .try_fold(1_u64, u64::checked_mul)
        .unwrap();
    assert_eq!(numerator.checked_div(denominator), Some(1_712_304));
    assert_eq!(choose(4, 5), Err(OracleError::InvalidCombinationShape));
    assert_eq!(choose(100, 50), Err(OracleError::ArithmeticOverflow));
}

#[test]
fn direct_unranking_matches_an_independent_tiny_bitmask_inventory() {
    // Only C(7,3)=35 index tuples, never the real deck's complete board domain.
    let mut expected: Vec<Vec<usize>> = (0_u16..128)
        .filter(|mask| mask.count_ones() == 3)
        .map(|mask| (0..7).filter(|i| mask & (1 << i) != 0).collect())
        .collect();
    expected.sort();
    assert_eq!(expected.len(), 35);
    for (ordinal, indices) in expected.into_iter().enumerate() {
        assert_eq!(lex_indices(7, 3, ordinal as u64), Ok(indices));
    }
    assert_eq!(
        lex_indices(7, 3, 35),
        Err(OracleError::OrdinalOutOfRange(35))
    );
    assert_eq!(
        lex_indices(53, 5, 0),
        Err(OracleError::InvalidCombinationShape)
    );
    assert_eq!(
        lex_indices(4, 5, 0),
        Err(OracleError::InvalidCombinationShape)
    );
    assert_eq!(
        lex_indices(7, 6, 0),
        Err(OracleError::InvalidCombinationShape)
    );
    assert_eq!(lex_indices(0, 0, 0), Ok(vec![]));
}

#[test]
fn legal_deck_excludes_all_holes_and_unranks_first_last_and_carry_boards() {
    for ((_, h, v), last) in CANDIDATES.into_iter().zip([
        [43, 44, 45, 46, 47],
        [45, 47, 48, 49, 50],
        [45, 47, 48, 50, 51],
    ]) {
        let (hero, villain) = (combo(h), combo(v));
        let selector = ReferenceBoards::new(hero, villain).unwrap();
        let ids: Vec<_> = selector.deck.map(Card::id).to_vec();
        assert_eq!(ids.len(), 48);
        assert_eq!(ids.iter().copied().collect::<HashSet<_>>().len(), 48);
        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
        for hole in hero.cards().into_iter().chain(villain.cards()) {
            assert!(!ids.contains(&hole.id()));
        }
        let boards = selector.select(&[0, 1_712_303]).unwrap();
        assert_eq!(boards[0].map(Card::id), [0, 1, 2, 3, 4]);
        assert_eq!(boards[1].map(Card::id), last);
    }
    let selector = ReferenceBoards::new(combo("Ac Ad"), combo("Ah As")).unwrap();
    let selected = selector.select(&[0, 1, 43, 44, 1_712_303]).unwrap();
    assert_eq!(
        selected
            .iter()
            .copied()
            .map(|b| b.map(Card::id))
            .collect::<Vec<_>>(),
        vec![
            [0, 1, 2, 3, 4],
            [0, 1, 2, 3, 5],
            [0, 1, 2, 3, 47],
            [0, 1, 2, 4, 5],
            [43, 44, 45, 46, 47]
        ]
    );
    assert_eq!(
        selected,
        selector.select(&[0, 1, 43, 44, 1_712_303]).unwrap()
    );
    assert!(matches!(
        ReferenceBoards::new(combo("As Kh"), combo("As Qd")),
        Err(OracleError::HoleOverlap(_))
    ));
}

#[test]
fn selector_rejects_duplicate_out_of_domain_and_over_budget_requests() {
    let selector = ReferenceBoards::new(combo("Ac Ad"), combo("Ah As")).unwrap();
    assert_eq!(selector.select(&[]), Err(OracleError::SampleSize(0)));
    assert_eq!(
        selector.select(&vec![0; 257]),
        Err(OracleError::SampleSize(257))
    );
    assert_eq!(
        selector.select(&[7, 7]),
        Err(OracleError::DuplicateOrdinal(7))
    );
    for ordinal in [1_712_304, u64::MAX] {
        assert_eq!(
            selector.select(&[ordinal]),
            Err(OracleError::OrdinalOutOfRange(ordinal))
        );
    }
    assert_eq!(spread_ordinals(0), Err(OracleError::SampleSize(0)));
    assert_eq!(spread_ordinals(257), Err(OracleError::SampleSize(257)));
    assert_eq!(spread_ordinals(1), Ok(vec![0]));
    assert_eq!(spread_ordinals(2), Ok(vec![0, 1_712_303]));
}

#[test]
fn primary_lex_spread_v1_has_768_unique_legal_board_comparisons() {
    let ordinals = spread_ordinals(MAX_SELECTED).unwrap();
    assert_eq!(ordinals.len(), 256);
    assert_eq!(&ordinals[..3], &[0, 6714, 13429]);
    assert_eq!(&ordinals[254..], &[1_705_588, 1_712_303]);
    assert_eq!(ordinals, spread_ordinals(MAX_SELECTED).unwrap());
    assert!(CANDIDATES.len().checked_mul(ordinals.len()).unwrap() <= PRIMARY_BUDGET);
    let mut total = 0;
    for (id, h, v) in CANDIDATES {
        let (hero, villain) = (combo(h), combo(v));
        let selector = ReferenceBoards::new(hero, villain).unwrap();
        let boards = selector.select(&ordinals).unwrap();
        assert_eq!(boards.len(), 256);
        assert_eq!(
            boards
                .iter()
                .copied()
                .map(|b| b.map(Card::id))
                .collect::<HashSet<_>>()
                .len(),
            256
        );
        let mut histogram = [0_usize; 3];
        for (&ordinal, board) in ordinals.iter().zip(boards) {
            let nine: HashSet<_> = hero
                .cards()
                .into_iter()
                .chain(villain.cards())
                .chain(board)
                .collect();
            assert_eq!(nine.len(), 9);
            assert!(board.windows(2).all(|pair| pair[0].id() < pair[1].id()));
            let reference = oracle_outcome(hero, villain, board).unwrap();
            let production = production_outcome(hero, villain, board);
            assert_eq!(
                production, reference,
                "candidate={id} pair={h}|{v} ordinal={ordinal} board={board:?} reference={reference:?} production={production:?}"
            );
            assert_symmetries(hero, villain, board, reference);
            histogram[match reference {
                Ordering::Greater => 0,
                Ordering::Less => 1,
                Ordering::Equal => 2,
            }] += 1;
            total += 1;
        }
        println!(
            "candidate={id} sample=lex-spread-v1 selected=256 mismatches=0 sampled_WLT={histogram:?}; not complete counts"
        );
    }
    assert_eq!(total, 768);
}
