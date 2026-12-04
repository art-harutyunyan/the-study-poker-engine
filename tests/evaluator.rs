use std::collections::HashSet;
use study_poker_engine::cards::Card;
use study_poker_engine::evaluator::{
    EvalError, HandCategory, HandRank, evaluate_best, evaluate_five,
};

fn hand(text: &str) -> [Card; 5] {
    let cards: Vec<_> = text
        .split_whitespace()
        .map(|s| Card::parse(s).unwrap())
        .collect();
    assert_eq!(cards.len(), 5);
    assert_eq!(cards.iter().copied().collect::<HashSet<_>>().len(), 5);
    cards.try_into().unwrap()
}

fn rank(text: &str) -> HandRank {
    evaluate_five(hand(text)).unwrap()
}

const CATEGORIES: [(&str, HandCategory); 9] = [
    ("As Kd 9c 6s 2h", HandCategory::HighCard),
    ("Ac Ad Kc 9h 3s", HandCategory::OnePair),
    ("Kc Kd 2h 2s 8c", HandCategory::TwoPair),
    ("Qc Qd Qs 8h 2c", HandCategory::ThreeOfAKind),
    ("As 2c 3d 4h 5s", HandCategory::Straight),
    ("Ah Jh 9h 5h 2h", HandCategory::Flush),
    ("Kh Kd Kc 2h 2s", HandCategory::FullHouse),
    ("As Ah Ad Ac 2d", HandCategory::FourOfAKind),
    ("9h Th Jh Qh Kh", HandCategory::StraightFlush),
];

#[test]
fn all_nine_known_categories_are_identified() {
    for (text, category) in CATEGORIES {
        assert_eq!(rank(text).category(), category, "{text}");
    }
    assert_eq!(
        rank("Th Jh Qh Kh Ah").category(),
        HandCategory::StraightFlush
    );
}

#[test]
fn every_category_beats_every_weaker_category() {
    for (strong_index, (strong, _)) in CATEGORIES.iter().enumerate() {
        for (weak, _) in &CATEGORIES[..strong_index] {
            assert!(rank(strong) > rank(weak), "{strong} must beat {weak}");
        }
    }
    for (strong, weak) in [
        ("Ah 2h 3h 4h 5h", "As Ac Ad Ah Kc"),
        ("2h 4h 6h 8h 9h", "Tc Jd Qh Ks Ac"),
        ("As 2c 3d 4h 5s", "Ac Ad Ah Ks Qd"),
    ] {
        assert!(rank(strong) > rank(weak));
    }
}

#[test]
fn straights_and_straight_flushes_have_all_ten_correct_high_cards() {
    let straights = [
        "As 2c 3d 4h 5s",
        "2s 3c 4d 5h 6s",
        "3s 4c 5d 6h 7s",
        "4s 5c 6d 7h 8s",
        "5s 6c 7d 8h 9s",
        "6s 7c 8d 9h Ts",
        "7s 8c 9d Th Js",
        "8s 9c Td Jh Qs",
        "9s Tc Jd Qh Ks",
        "Ts Jc Qd Kh As",
    ];
    let flushes = [
        "As 2s 3s 4s 5s",
        "2s 3s 4s 5s 6s",
        "3s 4s 5s 6s 7s",
        "4s 5s 6s 7s 8s",
        "5s 6s 7s 8s 9s",
        "6s 7s 8s 9s Ts",
        "7s 8s 9s Ts Js",
        "8s 9s Ts Js Qs",
        "9s Ts Js Qs Ks",
        "Ts Js Qs Ks As",
    ];
    for (texts, category) in [
        (straights, HandCategory::Straight),
        (flushes, HandCategory::StraightFlush),
    ] {
        for text in texts {
            assert_eq!(rank(text).category(), category);
        }
        for high in 1..10 {
            for low in 0..high {
                assert!(rank(texts[high]) > rank(texts[low]));
            }
        }
    }
}

#[test]
fn ace_wraparound_gaps_and_duplicate_ranks_are_not_straights() {
    for (text, category) in [
        ("Qc Kd As 2h 3c", HandCategory::HighCard),
        ("Jc Qd Ks Ah 2c", HandCategory::HighCard),
        ("Ac 2d 3h 4s 6c", HandCategory::HighCard),
        ("2c 3d 4h 5s 5c", HandCategory::OnePair),
        ("Ah 2h 3h 4h 6h", HandCategory::Flush),
    ] {
        assert_eq!(rank(text).category(), category);
    }
}

#[test]
fn every_category_specific_tiebreak_component_can_decide() {
    // Each row ties every earlier component and changes the named later one.
    for (strong, weak) in [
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
    ] {
        assert_eq!(rank(strong).category(), rank(weak).category());
        assert!(rank(strong) > rank(weak), "{strong} must beat {weak}");
    }
}

#[test]
fn equivalent_rank_patterns_tie_under_global_suit_permutations() {
    for (text, _) in CATEGORIES {
        let original = hand(text);
        let expected = evaluate_five(original).unwrap();
        let copied = expected;
        assert_eq!(copied, expected);
        for shift in 1..4 {
            let changed = original.map(|card| {
                Card::try_from_id((card.id() / 4) * 4 + (card.id() % 4 + shift) % 4).unwrap()
            });
            assert_ne!(original, changed);
            assert_eq!(evaluate_five(changed).unwrap(), expected);
            assert_eq!(
                evaluate_five(changed).unwrap().cmp(&expected),
                std::cmp::Ordering::Equal
            );
        }
    }
}

#[test]
fn all_120_input_permutations_preserve_each_category_rank() {
    for (text, _) in CATEGORIES {
        let cards = hand(text);
        let expected = evaluate_five(cards).unwrap();
        let mut count = 0;
        for a in 0..5 {
            for b in 0..5 {
                for c in 0..5 {
                    for d in 0..5 {
                        for e in 0..5 {
                            let indices = [a, b, c, d, e];
                            if indices.iter().copied().collect::<HashSet<_>>().len() == 5 {
                                assert_eq!(
                                    evaluate_five(indices.map(|i| cards[i])).unwrap(),
                                    expected
                                );
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(count, 120);
    }
}

#[test]
fn duplicates_in_all_positions_return_typed_card_identity_and_diagnostic() {
    for start in 0..52 {
        let original =
            [0, 1, 2, 3, 4].map(|offset| Card::try_from_id((start + offset) % 52).unwrap());
        for first in 0..5 {
            for second in first + 1..5 {
                let mut cards = original;
                cards[second] = Card::parse(&cards[first].to_string()).unwrap();
                let error = evaluate_five(cards).unwrap_err();
                assert_eq!(error, EvalError::DuplicateCard(cards[first]));
                let standard_error: &dyn std::error::Error = &error;
                assert!(standard_error.to_string().contains("duplicate"));
                assert!(
                    standard_error
                        .to_string()
                        .contains(&cards[first].to_string())
                );
            }
        }
    }
}

fn best_hand(text: &str) -> Vec<Card> {
    let cards: Vec<_> = text
        .split_whitespace()
        .map(|s| Card::parse(s).unwrap())
        .collect();
    assert!((5..=7).contains(&cards.len()));
    assert_eq!(
        cards.iter().copied().collect::<HashSet<_>>().len(),
        cards.len()
    );
    cards
}

const SIX_CARD_FIXTURES: [(&str, &str, HandCategory); 6] = [
    (
        "As Ah Ad Ks Kd 2c",
        "As Ah Ad Ks Kd",
        HandCategory::FullHouse,
    ),
    ("Ah Qh 9h 5h 2h Kc", "Ah Qh 9h 5h 2h", HandCategory::Flush),
    (
        "As 2c 3d 4h 5s Kd",
        "As 2c 3d 4h 5s",
        HandCategory::Straight,
    ),
    ("Ac Ad Kc Kd Qh 2s", "Ac Ad Kc Kd Qh", HandCategory::TwoPair),
    (
        "As Ks Qd Jh Tc 2c",
        "As Ks Qd Jh Tc",
        HandCategory::Straight,
    ),
    (
        "Qc Qd Qs 8h 2c 7s",
        "Qc Qd Qs 8h 7s",
        HandCategory::ThreeOfAKind,
    ),
];

const SEVEN_CARD_FIXTURES: [(&str, &str, HandCategory); 16] = [
    (
        "As Ks Qs Js Ts 2c 3d",
        "As Ks Qs Js Ts",
        HandCategory::StraightFlush,
    ),
    (
        "As Ah Ad Ac Ks Kh 2d",
        "As Ah Ad Ac Ks",
        HandCategory::FourOfAKind,
    ),
    (
        "As Ah Ad Ks Kh Kd 2c",
        "As Ah Ad Ks Kh",
        HandCategory::FullHouse,
    ),
    (
        "Ah Jh 9h 5h 2h Kc Qd",
        "Ah Jh 9h 5h 2h",
        HandCategory::Flush,
    ),
    (
        "As 2c 3d 4h 5s Kd Qc",
        "As 2c 3d 4h 5s",
        HandCategory::Straight,
    ),
    (
        "As Ks Qd Jh Tc 9h 8d",
        "As Ks Qd Jh Tc",
        HandCategory::Straight,
    ),
    (
        "Qc Qd Qs 8h 2c 7s 3d",
        "Qc Qd Qs 8h 7s",
        HandCategory::ThreeOfAKind,
    ),
    (
        "Ac Ad Kc 9h 3s 2c 4d",
        "Ac Ad Kc 9h 4d",
        HandCategory::OnePair,
    ),
    (
        "Ac Ad Kc Kd Qc Qd 2s",
        "Ac Ad Kc Kd Qc",
        HandCategory::TwoPair,
    ),
    (
        "Ah Kh Jh 9h 5h 2h Qc",
        "Ah Kh Jh 9h 5h",
        HandCategory::Flush,
    ),
    (
        "Ah Kh Jh 9h 5h 3h 2h",
        "Ah Kh Jh 9h 5h",
        HandCategory::Flush,
    ),
    (
        "Ah 2h 3h 4h 5h 6h Kc",
        "2h 3h 4h 5h 6h",
        HandCategory::StraightFlush,
    ),
    (
        "3h 4h 5h 6h 7h 8h 9h",
        "5h 6h 7h 8h 9h",
        HandCategory::StraightFlush,
    ),
    (
        "2c 3d 4h 5s 6c 7d 8h",
        "4h 5s 6c 7d 8h",
        HandCategory::Straight,
    ),
    (
        "As Ah Ad Ac 2s Qc Kd",
        "As Ah Ad Ac Kd",
        HandCategory::FourOfAKind,
    ),
    (
        "As Ah Kd Qc Jh Ts 2d",
        "As Kd Qc Jh Ts",
        HandCategory::Straight,
    ),
];

#[test]
fn best_of_five_preserves_all_categories_and_duplicate_errors() {
    for (text, _) in CATEGORIES {
        let cards = hand(text);
        assert_eq!(evaluate_best(&cards), evaluate_five(cards));
        let mut duplicate = cards;
        duplicate[4] = duplicate[0];
        assert_eq!(evaluate_best(&duplicate), evaluate_five(duplicate));
    }
}

#[test]
fn six_card_fixtures_select_the_exact_known_best_five() {
    for (text, expected, category) in SIX_CARD_FIXTURES {
        let cards = best_hand(text);
        let actual = evaluate_best(&cards).unwrap();
        assert_eq!(actual.category(), category, "{text}");
        assert_eq!(actual, rank(expected), "{text}");
        assert!(actual >= evaluate_five(cards[..5].try_into().unwrap()).unwrap());
    }
}

#[test]
fn seven_card_and_difficult_fixtures_select_complete_known_ranks() {
    for (text, expected, category) in SEVEN_CARD_FIXTURES {
        let cards = best_hand(text);
        let actual = evaluate_best(&cards).unwrap();
        assert_eq!(actual.category(), category, "{text}");
        assert_eq!(actual, rank(expected), "{text}");
        assert!(actual >= evaluate_five(cards[..5].try_into().unwrap()).unwrap());
    }
}

// Distinct traversal: select five set bits from each input-index bitmask.
fn reference_subsets(cards: &[Card]) -> Vec<[Card; 5]> {
    let mut subsets = Vec::new();
    let mut identities = HashSet::new();
    for bits in 0_u32..(1 << cards.len()) {
        if bits.count_ones() != 5 {
            continue;
        }
        let selected: Vec<_> = cards
            .iter()
            .copied()
            .enumerate()
            .filter(|(index, _)| bits & (1 << index) != 0)
            .map(|(_, card)| card)
            .collect();
        assert_eq!(selected.len(), 5);
        assert_eq!(selected.iter().copied().collect::<HashSet<_>>().len(), 5);
        assert!(selected.iter().all(|card| cards.contains(card)));
        let subset: [Card; 5] = selected.try_into().unwrap();
        let mut identity = subset.map(Card::id);
        identity.sort_unstable();
        assert!(identities.insert(identity));
        subsets.push(subset);
    }
    assert_eq!(
        subsets.len(),
        match cards.len() {
            5 => 1,
            6 => 6,
            7 => 21,
            _ => panic!("invalid reference input"),
        }
    );
    subsets
}

#[test]
fn independent_bitmask_subsets_match_the_best_rank_and_exact_subset_counts() {
    for (text, _, _) in SIX_CARD_FIXTURES.into_iter().chain(SEVEN_CARD_FIXTURES) {
        let cards = best_hand(text);
        let subsets = reference_subsets(&cards);
        let maximum = subsets
            .iter()
            .map(|&subset| evaluate_five(subset).unwrap())
            .max()
            .unwrap();
        assert_eq!(evaluate_best(&cards).unwrap(), maximum);
    }
    // Two aces can independently complete the same strongest Broadway.
    let cards = best_hand("As Ah Kd Qc Jh Ts 2d");
    let ranks: Vec<_> = reference_subsets(&cards)
        .into_iter()
        .map(|s| evaluate_five(s).unwrap())
        .collect();
    let maximum = ranks.iter().max().unwrap();
    assert_eq!(ranks.iter().filter(|&rank| rank == maximum).count(), 2);
}

#[test]
fn best_rank_is_independent_of_reversals_rotations_and_other_permutations() {
    for (text, _, _) in SIX_CARD_FIXTURES.into_iter().chain(SEVEN_CARD_FIXTURES) {
        let cards = best_hand(text);
        let expected = evaluate_best(&cards).unwrap();
        let mut reversed = cards.clone();
        reversed.reverse();
        assert_eq!(evaluate_best(&reversed).unwrap(), expected);
        for shift in 1..cards.len() {
            let mut changed = cards.clone();
            changed.rotate_left(shift);
            assert_eq!(evaluate_best(&changed).unwrap(), expected);
        }
        for offset in 0..cards.len() {
            let changed: Vec<_> = (0..cards.len())
                .map(|i| cards[(offset + i * (cards.len() - 1)) % cards.len()])
                .collect();
            assert_eq!(evaluate_best(&changed).unwrap(), expected);
        }
    }
    let mut cards = best_hand("As Ks Qs Js Ts 2c 3d");
    let expected = evaluate_best(&cards).unwrap();
    cards.swap(5, 6);
    assert_eq!(evaluate_best(&cards).unwrap(), expected);
}

#[test]
fn seven_card_ties_ignore_unused_cards_and_later_kickers_break_ties() {
    for (first, second) in [
        ("As Ks Qs Js Ts 2c 3d", "Ah Kh Qh Jh Th 4s 5c"),
        ("As Ah Ad Ac Ks Qc 2d", "As Ah Ad Ac Kh Jc 3d"),
        ("Ac Ad Kc 9h 4s 2c 3d", "Ah As Kd 9s 4c 2h 3c"),
    ] {
        assert_eq!(
            evaluate_best(&best_hand(first)),
            evaluate_best(&best_hand(second))
        );
    }
    for (strong, weak) in [
        ("Ac Ad Kc Jh 4s 2c 3d", "Ah As Kd Ts 9c 2h 3c"),
        ("Ac Ad Kc Jh 5s 2c 3d", "Ah As Kd Js 4c 2h 3c"),
        ("Ac Ad Kc Kd Qh 2c 3d", "Ah As Kh Ks Jc 2h 3c"),
        ("Qc Qd Qs Ah 9c 2d 3h", "Qc Qd Qs As 8c 2h 3d"),
    ] {
        let strong = evaluate_best(&best_hand(strong)).unwrap();
        let weak = evaluate_best(&best_hand(weak)).unwrap();
        assert_eq!(strong.category(), weak.category());
        assert!(strong > weak);
    }
}

#[test]
fn best_evaluation_validates_length_first_and_all_cards_before_subsets() {
    let deck: Vec<_> = (0..52).map(|id| Card::try_from_id(id).unwrap()).collect();
    for count in (0..=52).filter(|n| !(5..=7).contains(n)) {
        let error = evaluate_best(&deck[..count]).unwrap_err();
        assert_eq!(error, EvalError::InvalidCardCount(count));
        let standard_error: &dyn std::error::Error = &error;
        assert!(standard_error.to_string().contains(&count.to_string()));
        assert!(standard_error.to_string().contains("5"));
    }
    assert_eq!(
        evaluate_best(&[deck[0]; 8]),
        Err(EvalError::InvalidCardCount(8))
    );
    for count in 5..=7 {
        for first in 0..count {
            for second in first + 1..count {
                let mut cards = deck[..count].to_vec();
                cards[second] = Card::parse(&cards[first].to_string()).unwrap();
                let error = evaluate_best(&cards).unwrap_err();
                assert_eq!(error, EvalError::DuplicateCard(cards[first]));
                let standard_error: &dyn std::error::Error = &error;
                assert!(standard_error.to_string().contains("duplicate"));
                assert!(
                    standard_error
                        .to_string()
                        .contains(&cards[first].to_string())
                );
            }
        }
    }
    let mut discarded_duplicate = best_hand("As Ks Qs Js Ts 2c 3d");
    discarded_duplicate[6] = Card::parse("2c").unwrap();
    assert_eq!(
        evaluate_best(&discarded_duplicate),
        Err(EvalError::DuplicateCard(Card::parse("2c").unwrap()))
    );
}
