use std::collections::{HashMap, HashSet, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use study_poker_engine::cards::{Card, CardError, DeckMask, Rank, Suit};

// Literal test fixtures implement the approved formula without production helpers.
const RANKS: [(u8, Rank); 13] = [
    (b'2', Rank::Two),
    (b'3', Rank::Three),
    (b'4', Rank::Four),
    (b'5', Rank::Five),
    (b'6', Rank::Six),
    (b'7', Rank::Seven),
    (b'8', Rank::Eight),
    (b'9', Rank::Nine),
    (b'T', Rank::Ten),
    (b'J', Rank::Jack),
    (b'Q', Rank::Queen),
    (b'K', Rank::King),
    (b'A', Rank::Ace),
];
const SUITS: [(u8, Suit); 4] = [
    (b'c', Suit::Clubs),
    (b'd', Suit::Diamonds),
    (b'h', Suit::Hearts),
    (b's', Suit::Spades),
];

#[test]
fn specified_id_examples_match_both_construction_paths() {
    for (id, text) in [
        (0, "2c"),
        (1, "2d"),
        (2, "2h"),
        (3, "2s"),
        (48, "Ac"),
        (49, "Ad"),
        (50, "Ah"),
        (51, "As"),
    ] {
        let card = Card::try_from_id(id).unwrap();
        assert_eq!(card.id(), id);
        assert_eq!(card.to_string(), text);
        assert_eq!(Card::parse(text).unwrap(), card);
    }
}

#[test]
fn every_invalid_u8_id_is_rejected() {
    for id in 52..=u8::MAX {
        assert_eq!(Card::try_from_id(id), Err(CardError::InvalidId(id)));
    }
}

#[test]
fn rank_suit_and_text_follow_the_independent_id_formula() {
    for (rank_index, &(rank_symbol, rank)) in RANKS.iter().enumerate() {
        for (suit_index, &(suit_symbol, suit)) in SUITS.iter().enumerate() {
            let expected_id = (4 * rank_index + suit_index) as u8;
            let text = format!("{}{}", char::from(rank_symbol), char::from(suit_symbol));
            let from_id = Card::try_from_id(expected_id).unwrap();
            let from_text = Card::parse(&text).unwrap();
            assert_eq!(from_id.rank(), rank);
            assert_eq!(from_id.suit(), suit);
            assert_eq!(from_id.to_string(), text);
            assert_eq!(from_text.id(), expected_id);
            assert_eq!(from_text.rank(), rank);
            assert_eq!(from_text.suit(), suit);
        }
    }
}

#[test]
fn inventory_has_52_unique_cards_and_expected_rank_suit_multiplicities() {
    let mut cards = HashSet::new();
    let mut rank_counts = HashMap::new();
    let mut suit_counts = HashMap::new();
    for id in 0..52 {
        let card = Card::try_from_id(id).unwrap();
        assert!(cards.insert(card));
        *rank_counts.entry(card.rank()).or_insert(0) += 1;
        *suit_counts.entry(card.suit()).or_insert(0) += 1;
    }
    assert_eq!(cards.len(), 52);
    assert_eq!(rank_counts.len(), 13);
    assert_eq!(suit_counts.len(), 4);
    for (_, rank) in RANKS {
        assert_eq!(rank_counts[&rank], 4);
    }
    for (_, suit) in SUITS {
        assert_eq!(suit_counts[&suit], 13);
    }
}

#[test]
fn every_card_round_trips_through_display_and_parse() {
    for id in 0..52 {
        let original = Card::try_from_id(id).unwrap();
        let parsed = Card::parse(&original.to_string()).unwrap();
        assert_eq!(parsed.id(), id);
        assert_eq!(parsed, original);
    }
}

#[test]
fn invalid_strings_report_typed_errors() {
    for (text, expected) in [
        ("", CardError::InvalidFormat),
        ("10s", CardError::InvalidFormat),
        ("AS", CardError::InvalidSuit('S')),
        ("as", CardError::InvalidRank('a')),
        ("2x", CardError::InvalidSuit('x')),
        ("1c", CardError::InvalidRank('1')),
        ("Zs", CardError::InvalidRank('Z')),
        ("As ", CardError::InvalidFormat),
        (" As", CardError::InvalidFormat),
        ("AA", CardError::InvalidSuit('A')),
        ("2", CardError::InvalidFormat),
        ("2cc", CardError::InvalidFormat),
        ("é", CardError::InvalidFormat),
        ("2é", CardError::InvalidFormat),
        ("🂡", CardError::InvalidFormat),
        ("\0c", CardError::InvalidRank('\0')),
        ("2\0", CardError::InvalidSuit('\0')),
    ] {
        assert_eq!(Card::parse(text), Err(expected), "input {text:?}");
    }
}

#[test]
fn exactly_the_approved_two_ascii_character_spellings_are_accepted() {
    let mut accepted = 0;
    for rank_symbol in 0..=127 {
        for suit_symbol in 0..=127 {
            let bytes = [rank_symbol, suit_symbol];
            let text = std::str::from_utf8(&bytes).unwrap();
            let rank_index = b"23456789TJQKA".iter().position(|&r| r == rank_symbol);
            let suit_index = b"cdhs".iter().position(|&s| s == suit_symbol);
            match (rank_index, suit_index) {
                (Some(rank), Some(suit)) => {
                    assert_eq!(Card::parse(text).unwrap().id(), (4 * rank + suit) as u8);
                    accepted += 1;
                }
                _ => assert!(Card::parse(text).is_err(), "unexpectedly accepted {text:?}"),
            }
        }
    }
    assert_eq!(accepted, 52);
}

#[test]
fn masks_are_unique_single_bits_covering_the_deck() {
    let mut masks = HashSet::new();
    let mut union = 0_u64;
    for id in 0..52 {
        let mask = Card::try_from_id(id).unwrap().mask();
        assert_eq!(mask.count_ones(), 1);
        assert_eq!(mask.trailing_zeros(), u32::from(id));
        assert!(masks.insert(mask));
        union |= mask;
    }
    assert_eq!(masks.len(), 52);
    assert_eq!(union, (1_u64 << 52) - 1);
}

#[test]
fn card_identity_is_copyable_equal_and_hashable_across_construction_paths() {
    for id in 0..52 {
        let from_id = Card::try_from_id(id).unwrap();
        let from_text = Card::parse(&from_id.to_string()).unwrap();
        let copied = from_id;
        assert_eq!(copied, from_id);
        assert_eq!(from_id, from_text);

        let mut id_hasher = DefaultHasher::new();
        let mut text_hasher = DefaultHasher::new();
        from_id.hash(&mut id_hasher);
        from_text.hash(&mut text_hasher);
        assert_eq!(id_hasher.finish(), text_hasher.finish());

        let mut set = HashSet::new();
        assert!(set.insert(from_id));
        assert!(!set.insert(from_text));
        assert_eq!(set.len(), 1);
    }
}

#[test]
fn errors_describe_invalid_input_and_implement_standard_error() {
    let invalid_id = Card::try_from_id(52).unwrap_err();
    assert!(invalid_id.to_string().contains("52"));
    let invalid_rank = Card::parse("1c").unwrap_err();
    assert!(invalid_rank.to_string().contains("rank"));
    let invalid_suit = Card::parse("2x").unwrap_err();
    assert!(invalid_suit.to_string().contains("suit"));
    let invalid_format = Card::parse("").unwrap_err();
    for error in [invalid_id, invalid_rank, invalid_suit, invalid_format] {
        let standard_error: &dyn std::error::Error = &error;
        assert!(!standard_error.to_string().is_empty());
    }
}

#[test]
fn empty_deck_mask_has_no_members() {
    let mask = DeckMask::from_cards(&[]).unwrap();
    assert_eq!(mask.len(), 0);
    assert!(mask.is_empty());
    assert_eq!(mask.iter().next(), None);
    for id in 0..52 {
        assert!(!mask.contains(Card::try_from_id(id).unwrap()));
    }
}

#[test]
fn every_singleton_contains_exactly_its_card() {
    for id in 0..52 {
        let card = Card::try_from_id(id).unwrap();
        let mask = DeckMask::from_cards(&[card]).unwrap();
        assert_eq!(mask.len(), 1);
        assert!(!mask.is_empty());
        assert_eq!(mask.iter().collect::<Vec<_>>(), [card]);
        for candidate in 0..52 {
            assert_eq!(
                mask.contains(Card::try_from_id(candidate).unwrap()),
                candidate == id
            );
        }
    }
}

#[test]
fn unsorted_cards_iterate_in_ascending_id_order_without_consuming_mask() {
    let cards = [51, 0, 45, 17].map(|id| Card::try_from_id(id).unwrap());
    let mask = DeckMask::from_cards(&cards).unwrap();
    assert_eq!(mask.len(), 4);
    let expected = [0, 17, 45, 51];
    for _ in 0..2 {
        assert_eq!(mask.iter().map(Card::id).collect::<Vec<_>>(), expected);
    }
    for id in 0..52 {
        assert_eq!(
            mask.contains(Card::try_from_id(id).unwrap()),
            expected.contains(&id)
        );
    }
    assert_eq!(mask.len(), 4);
}

#[test]
fn full_deck_contains_and_iterates_all_52_cards() {
    let cards: Vec<_> = (0..52)
        .rev()
        .map(|id| Card::try_from_id(id).unwrap())
        .collect();
    let mask = DeckMask::from_cards(&cards).unwrap();
    assert_eq!(mask.len(), 52);
    for &card in &cards {
        assert!(mask.contains(card));
    }
    assert_eq!(
        mask.iter().map(Card::id).collect::<Vec<_>>(),
        (0..52).collect::<Vec<_>>()
    );
}

#[test]
fn adjacent_duplicate_identifies_the_card_and_describes_the_error() {
    let ace = Card::parse("As").unwrap();
    let error = DeckMask::from_cards(&[ace, ace]).unwrap_err();
    assert_eq!(error, CardError::DuplicateCard(ace));
    let standard_error: &dyn std::error::Error = &error;
    assert!(standard_error.to_string().contains("duplicate"));
    assert!(standard_error.to_string().contains("As"));
}

#[test]
fn nonadjacent_duplicate_is_rejected() {
    let cards = ["As", "Kd", "2c", "As"].map(|text| Card::parse(text).unwrap());
    assert_eq!(
        DeckMask::from_cards(&cards),
        Err(CardError::DuplicateCard(cards[0]))
    );
}

#[test]
fn duplicate_identity_is_independent_of_card_construction_path() {
    let from_id = Card::try_from_id(51).unwrap();
    let from_text = Card::parse("As").unwrap();
    assert_eq!(
        DeckMask::from_cards(&[from_id, from_text]),
        Err(CardError::DuplicateCard(from_id))
    );
}

#[test]
fn deck_mask_is_independent_of_input_order() {
    let expected = [0, 17, 45, 51];
    let cards = expected.map(|id| Card::try_from_id(id).unwrap());
    let canonical = DeckMask::from_cards(&cards).unwrap();
    for order in [[51, 45, 17, 0], [17, 51, 0, 45], [45, 0, 51, 17]] {
        let permutation = order.map(|id| Card::try_from_id(id).unwrap());
        let mask = DeckMask::from_cards(&permutation).unwrap();
        assert_eq!(mask, canonical);
        assert_eq!(mask.iter().map(Card::id).collect::<Vec<_>>(), expected);
    }
}

#[test]
fn every_distinct_unordered_pair_has_exact_membership_and_ascending_iteration() {
    let mut pairs = 0;
    for low in 0..52 {
        for high in low + 1..52 {
            let first = Card::try_from_id(low).unwrap();
            let second = Card::try_from_id(high).unwrap();
            let mask = DeckMask::from_cards(&[first, second]).unwrap();
            assert_eq!(mask.len(), 2);
            assert_eq!(mask.iter().collect::<Vec<_>>(), [first, second]);
            assert_eq!(mask, DeckMask::from_cards(&[second, first]).unwrap());
            for id in 0..52 {
                assert_eq!(
                    mask.contains(Card::try_from_id(id).unwrap()),
                    id == low || id == high
                );
            }
            pairs += 1;
        }
    }
    assert_eq!(pairs, 1326);
}

#[test]
fn duplicate_after_a_full_deck_is_rejected() {
    let mut cards: Vec<_> = (0..52).map(|id| Card::try_from_id(id).unwrap()).collect();
    let ace = Card::parse("As").unwrap();
    cards.push(ace);
    assert_eq!(
        DeckMask::from_cards(&cards),
        Err(CardError::DuplicateCard(ace))
    );
}
