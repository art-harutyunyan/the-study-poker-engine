use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::hint::black_box;
use std::time::Instant;
use study_poker_engine::cards::Card;
use study_poker_engine::evaluator::{
    EvalError, HandCategory, HandRank, evaluate_best, evaluate_five,
};

// Independent contract: category 0..8 (weakest first), then variable-length
// descending significance ranks. Lexicographic comparison; no production key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct OracleRank(u8, Vec<u8>);

fn oracle_five(cards: [Card; 5]) -> OracleRank {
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

fn oracle_best(cards: &[Card]) -> OracleRank {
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

fn category_number(category: HandCategory) -> u8 {
    match category {
        HandCategory::HighCard => 0,
        HandCategory::OnePair => 1,
        HandCategory::TwoPair => 2,
        HandCategory::ThreeOfAKind => 3,
        HandCategory::Straight => 4,
        HandCategory::Flush => 5,
        HandCategory::FullHouse => 6,
        HandCategory::FourOfAKind => 7,
        HandCategory::StraightFlush => 8,
    }
}

fn parse<const N: usize>(text: &str) -> [Card; N] {
    let cards: Vec<_> = text
        .split_whitespace()
        .map(|s| Card::parse(s).unwrap())
        .collect();
    assert_eq!(cards.len(), N);
    assert_eq!(cards.iter().copied().collect::<HashSet<_>>().len(), N);
    cards.try_into().unwrap()
}

// First nine entries are in independent weakest-to-strongest category order.
const GOLDEN_FIVE: [(&str, u8, &[u8]); 15] = [
    ("As Kd 9c 6s 2h", 0, &[14, 13, 9, 6, 2]),
    ("Ac Ad Kc 9h 3s", 1, &[14, 13, 9, 3]),
    ("Kc Kd 2h 2s 8c", 2, &[13, 2, 8]),
    ("Qc Qd Qs 8h 2c", 3, &[12, 8, 2]),
    ("As 2c 3d 4h 5s", 4, &[5]),
    ("Ah Jh 9h 5h 2h", 5, &[14, 11, 9, 5, 2]),
    ("Kh Kd Kc 2h 2s", 6, &[13, 2]),
    ("As Ah Ad Ac 2d", 7, &[14, 2]),
    ("9h Th Jh Qh Kh", 8, &[13]),
    ("2s 3c 4d 5h 6s", 4, &[6]),
    ("Ts Jc Qd Kh As", 4, &[14]),
    ("As 2s 3s 4s 5s", 8, &[5]),
    ("Ts Js Qs Ks As", 8, &[14]),
    ("2c 3d 4h 5s 5c", 1, &[5, 4, 3, 2]),
    ("Qc Kd As 2h 3c", 0, &[14, 13, 12, 3, 2]),
];

const GREATER_FIVE: [(&str, &str); 28] = [
    ("As Qd 9c 6s 3h", "Ks Qd 9c 6s 3h"),
    ("As Kd 9c 6s 3h", "As Qd 9c 6s 3h"),
    ("As Kd Tc 6s 3h", "As Kd 9c 6s 3h"),
    ("As Kd Tc 7s 3h", "As Kd Tc 6s 3h"),
    ("As Kd Tc 7s 4h", "As Kd Tc 7s 3h"),
    ("Ah Qh 9h 6h 3h", "Kh Qh 9h 6h 3h"),
    ("Ah Kh 9h 6h 3h", "Ah Qh 9h 6h 3h"),
    ("Ah Kh Th 6h 3h", "Ah Kh 9h 6h 3h"),
    ("Ah Kh Th 7h 3h", "Ah Kh Th 6h 3h"),
    ("Ah Kh Th 7h 4h", "Ah Kh Th 7h 3h"),
    ("Ac Ad Kc 9h 3s", "Qc Qd Kc 9h 3s"),
    ("Ac Ad Kc 9h 3s", "Ac Ad Qc 9h 3s"),
    ("Ac Ad Kc Th 3s", "Ac Ad Kc 9h 3s"),
    ("Ac Ad Kc Th 4s", "Ac Ad Kc Th 3s"),
    ("Ac Ad 2c 2d 9s", "Kc Kd 2c 2d 9s"),
    ("Ac Ad 3c 3d 9s", "Ac Ad 2c 2d 9s"),
    ("Ac Ad 3c 3d Ts", "Ac Ad 3c 3d 9s"),
    ("Qc Qd Qs 8h 2c", "Jc Jd Js 8h 2c"),
    ("Qc Qd Qs 9h 2c", "Qc Qd Qs 8h 2c"),
    ("Qc Qd Qs 9h 3c", "Qc Qd Qs 9h 2c"),
    ("Kh Kd Kc 2h 2s", "Qh Qd Qc Ah As"),
    ("Kh Kd Kc 3h 3s", "Kh Kd Kc 2h 2s"),
    ("As Ah Ad Ac 2d", "Ks Kh Kd Kc Ad"),
    ("As Ah Ad Ac 3d", "As Ah Ad Ac 2d"),
    ("2s 3c 4d 5h 6s", "As 2c 3d 4h 5s"),
    ("Ts Jc Qd Kh As", "9s Tc Jd Qh Ks"),
    ("2s 3s 4s 5s 6s", "As 2s 3s 4s 5s"),
    ("Ts Js Qs Ks As", "9s Ts Js Qs Ks"),
];

const GOLDEN_SEVEN: [(&str, u8, &[u8]); 9] = [
    ("As Ks Qs Js Ts 2c 3d", 8, &[14]),
    ("As Ah Ad Ac 2s Qc Kd", 7, &[14, 13]),
    ("As Ah Ad Ks Kh Kd 2c", 6, &[14, 13]),
    ("Ah Kh Jh 9h 5h 3h 2h", 5, &[14, 13, 11, 9, 5]),
    ("Ah 2h 3h 4h 5h 6h Kc", 8, &[6]),
    ("2c 3d 4h 5s 6c 7d 8h", 4, &[8]),
    ("As 2c 3d 4h 5s Kd Qc", 4, &[5]),
    ("Ac Ad Kc Kd Qc Qd 2s", 2, &[14, 13, 12]),
    ("Ac Ad Kc 9h 3s 2c 4d", 1, &[14, 13, 9, 4]),
];

const GOLDEN_BEST_FIVE: [&str; 9] = [
    "As Ks Qs Js Ts",
    "As Ah Ad Ac Kd",
    "As Ah Ad Ks Kh",
    "Ah Kh Jh 9h 5h",
    "2h 3h 4h 5h 6h",
    "4h 5s 6c 7d 8h",
    "As 2c 3d 4h 5s",
    "Ac Ad Kc Kd Qc",
    "Ac Ad Kc 9h 4d",
];

fn relabel_suits<const N: usize>(cards: [Card; N]) -> [Card; N] {
    cards.map(|card| Card::try_from_id(card.id() / 4 * 4 + (card.id() % 4 + 1) % 4).unwrap())
}

#[test]
fn golden_five_card_keys_comparisons_and_suit_ties() {
    for (text, category, kickers) in GOLDEN_FIVE {
        let cards = parse(text);
        let expected = OracleRank(category, kickers.to_vec());
        assert_eq!(oracle_five(cards), expected, "golden {text}");
        assert_eq!(
            category_number(evaluate_five(cards).unwrap().category()),
            category
        );
        let changed = relabel_suits(cards);
        assert_eq!(oracle_five(changed), expected);
        assert_eq!(evaluate_five(cards), evaluate_five(changed));
    }
    for (strong, weak) in GREATER_FIVE {
        let first = parse(strong);
        let second = parse(weak);
        assert_eq!(
            oracle_five(first).cmp(&oracle_five(second)),
            Ordering::Greater,
            "oracle: {strong} vs {weak}"
        );
        assert_eq!(
            evaluate_five(first)
                .unwrap()
                .cmp(&evaluate_five(second).unwrap()),
            Ordering::Greater,
            "production: {strong} vs {weak}"
        );
    }
    for (high, &(first_text, _, _)) in GOLDEN_FIVE.iter().take(9).enumerate() {
        for &(second_text, _, _) in GOLDEN_FIVE.iter().take(high) {
            let first = parse(first_text);
            let second = parse(second_text);
            assert_eq!(
                oracle_five(first).cmp(&oracle_five(second)),
                Ordering::Greater
            );
            assert_eq!(
                evaluate_five(first)
                    .unwrap()
                    .cmp(&evaluate_five(second).unwrap()),
                Ordering::Greater
            );
        }
    }
}

// Fixed xorshift64 seed; partial Fisher-Yates on IDs, with canonical-hand dedup.
// The modulo selection is deterministic sampling, not a uniformity claim.
fn corpus<const N: usize>(size: usize, mut state: u64) -> Vec<[Card; N]> {
    let mut hands = Vec::new();
    let mut seen = HashSet::new();
    while hands.len() < size {
        let mut deck: [u8; 52] = std::array::from_fn(|i| i as u8);
        for i in 0..N {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let j = i + (state % (52 - i) as u64) as usize;
            deck.swap(i, j);
        }
        let input: [u8; N] = std::array::from_fn(|i| deck[i]);
        let mut identity = input;
        identity.sort_unstable();
        assert!(identity.windows(2).all(|pair| pair[0] < pair[1]));
        if seen.insert(identity) {
            hands.push(input.map(|id| Card::try_from_id(id).unwrap()));
        }
    }
    assert_eq!(seen.len(), size);
    hands
}

#[test]
fn twenty_thousand_distinct_five_card_hands_and_ordering_pairs() {
    let hands = corpus::<5>(20_000, 0x5eed_0000_0000_0005);
    let mut results = Vec::new();
    let mut categories = [0_usize; 9];
    for &cards in &hands {
        let reference = oracle_five(cards);
        let actual = evaluate_five(cards).unwrap();
        assert_eq!(category_number(actual.category()), reference.0, "{cards:?}");
        categories[usize::from(reference.0)] += 1;
        results.push((reference, actual));
    }
    let mut outcomes = [0_usize; 3];
    for i in 0..hands.len() {
        let j = (i + 997) % hands.len();
        let expected = results[i].0.cmp(&results[j].0);
        assert_eq!(
            results[i].1.cmp(&results[j].1),
            expected,
            "pair: {:?} vs {:?}",
            hands[i],
            hands[j]
        );
        outcomes[match expected {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        }] += 1;
    }
    println!(
        "Five-card corpus: {} unique hands, {} ordering pairs; category counts={categories:?}; less/equal/greater={outcomes:?}",
        hands.len(),
        hands.len()
    );
}

#[test]
fn golden_best_five_keys_ties_and_noninitial_maxima() {
    for (index, (text, category, kickers)) in GOLDEN_SEVEN.into_iter().enumerate() {
        let cards = parse::<7>(text);
        let expected = OracleRank(category, kickers.to_vec());
        assert_eq!(oracle_best(&cards), expected, "{text}");
        let known_best = parse::<5>(GOLDEN_BEST_FIVE[index]);
        assert_eq!(oracle_five(known_best), expected);
        assert_eq!(
            evaluate_best(&cards).unwrap(),
            evaluate_five(known_best).unwrap(),
            "complete best rank: {text}"
        );
        assert_eq!(
            category_number(evaluate_best(&cards).unwrap().category()),
            category
        );
        let changed = relabel_suits(cards);
        assert_eq!(oracle_best(&changed), expected);
        assert_eq!(evaluate_best(&cards), evaluate_best(&changed));
    }
    let cards = parse::<7>("2c 3d As Ks Qs Js Ts");
    assert_eq!(oracle_best(&cards), OracleRank(8, vec![14]));
    assert!(
        evaluate_best(&cards).unwrap() > evaluate_five(cards[..5].try_into().unwrap()).unwrap()
    );
    for (first, second) in [
        ("As Ks Qs Js Ts 2c 3d", "Ah Kh Qh Jh Th 4s 5c"),
        ("As Ah Ad Ac Ks Qc 2d", "As Ah Ad Ac Kh Jc 3d"),
        ("Ac Ad Kc 9h 4s 2c 3d", "Ah As Kd 9s 4c 2h 3c"),
    ] {
        let first = parse::<7>(first);
        let second = parse::<7>(second);
        assert_eq!(oracle_best(&first), oracle_best(&second));
        assert_eq!(evaluate_best(&first), evaluate_best(&second));
    }
    let six = parse::<6>("Qc Qd Qs 8h 2c 7s");
    assert_eq!(oracle_best(&six), OracleRank(3, vec![12, 8, 7]));
    assert_eq!(category_number(evaluate_best(&six).unwrap().category()), 3);
    assert_eq!(evaluate_best(&six), evaluate_five(parse("Qc Qd Qs 8h 7s")));
}

fn check_best_corpus<const N: usize>(hands: &[[Card; N]]) -> Vec<(OracleRank, HandRank)> {
    hands
        .iter()
        .map(|&cards| {
            let expected = oracle_best(&cards);
            let actual = evaluate_best(&cards).unwrap();
            assert_eq!(category_number(actual.category()), expected.0, "{cards:?}");
            let mut changed = cards;
            changed.reverse();
            assert_eq!(
                evaluate_best(&changed).unwrap(),
                actual,
                "reversed {cards:?}"
            );
            changed.rotate_left(2);
            assert_eq!(
                evaluate_best(&changed).unwrap(),
                actual,
                "rotated {cards:?}"
            );
            let suited = relabel_suits(cards);
            assert_eq!(oracle_best(&suited), expected, "suit relabel {cards:?}");
            assert_eq!(evaluate_best(&suited).unwrap(), actual);
            (expected, actual)
        })
        .collect()
}

#[test]
fn two_thousand_each_six_and_seven_card_hands_and_four_thousand_pairs() {
    let six = corpus::<6>(2_000, 0x5eed_0000_0000_0006);
    let seven = corpus::<7>(2_000, 0x5eed_0000_0000_0007);
    let mut results = check_best_corpus(&six);
    results.extend(check_best_corpus(&seven));
    let inputs: Vec<_> = six
        .iter()
        .map(|c| c.to_vec())
        .chain(seven.iter().map(|c| c.to_vec()))
        .collect();
    let mut outcomes = [0_usize; 3];
    for i in 0..results.len() {
        let j = (i + 997) % results.len();
        let expected = results[i].0.cmp(&results[j].0);
        assert_eq!(
            results[i].1.cmp(&results[j].1),
            expected,
            "pair: {:?} vs {:?}",
            inputs[i],
            inputs[j]
        );
        outcomes[match expected {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        }] += 1;
    }
    println!(
        "Best-five corpus: {} six-card + {} seven-card unique inputs, {} ordering pairs; less/equal/greater={outcomes:?}",
        six.len(),
        seven.len(),
        results.len()
    );
}

#[test]
fn errors_preserve_duplicate_identity_lengths_and_precedence() {
    let deck: Vec<_> = (0..52).map(|id| Card::try_from_id(id).unwrap()).collect();
    for count in 0..=52 {
        if (5..=7).contains(&count) {
            continue;
        }
        assert_eq!(
            evaluate_best(&deck[..count]),
            Err(EvalError::InvalidCardCount(count))
        );
    }
    assert_eq!(
        evaluate_best(&[deck[0]; 8]),
        Err(EvalError::InvalidCardCount(8))
    );
    for count in 5..=7 {
        for first in 0..count {
            for last in first + 1..count {
                let mut cards = deck[..count].to_vec();
                cards[last] = Card::parse(&cards[first].to_string()).unwrap();
                let expected = EvalError::DuplicateCard(cards[first]);
                assert_eq!(evaluate_best(&cards), Err(expected));
                if count == 5 {
                    assert_eq!(evaluate_five(cards.try_into().unwrap()), Err(expected));
                }
            }
        }
    }
    let mut unused = parse::<7>("As Ks Qs Js Ts 2c 3d");
    unused[6] = unused[5];
    assert_eq!(
        evaluate_best(&unused),
        Err(EvalError::DuplicateCard(unused[5]))
    );
}

#[test]
#[ignore = "local performance measurement; invoke explicitly in debug or release"]
fn local_evaluator_performance() {
    let five: Vec<_> = GOLDEN_FIVE
        .iter()
        .map(|(text, _, _)| parse::<5>(text))
        .collect();
    let seven: Vec<_> = GOLDEN_SEVEN
        .iter()
        .map(|(text, _, _)| parse::<7>(text))
        .collect();
    for &cards in &five {
        assert!(evaluate_five(cards).is_ok());
    }
    for cards in &seven {
        assert!(evaluate_best(cards).is_ok());
    }
    let mode = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "Performance: {}/{}, {mode}; fixed round-robin {} five-card / {} seven-card inputs",
        std::env::consts::OS,
        std::env::consts::ARCH,
        five.len(),
        seven.len()
    );
    let repetitions = 1_000_000;
    let start = Instant::now();
    for i in 0..repetitions {
        black_box(evaluate_five(black_box(five[i % five.len()])).unwrap());
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "five-card: n={repetitions}, seconds={elapsed:.6}, evaluations_per_second={:.3}",
        repetitions as f64 / elapsed
    );
    let repetitions = 100_000;
    let start = Instant::now();
    for i in 0..repetitions {
        black_box(evaluate_best(black_box(&seven[i % seven.len()])).unwrap());
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "seven-card: n={repetitions}, seconds={elapsed:.6}, evaluations_per_second={:.3}",
        repetitions as f64 / elapsed
    );
}
