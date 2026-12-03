use std::collections::HashSet;
use study_poker_engine::cards::Card;
use study_poker_engine::evaluator::{EvalError, HandCategory, HandRank, evaluate_five};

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
