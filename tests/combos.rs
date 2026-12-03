use std::collections::{HashSet, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use study_poker_engine::cards::Card;
use study_poker_engine::combos::{Combo, ComboError, all_combos};

fn card(id: u8) -> Card {
    Card::try_from_id(id).unwrap()
}

fn ids(combo: Combo) -> [u8; 2] {
    combo.cards().map(Card::id)
}

fn hash(combo: Combo) -> u64 {
    let mut hasher = DefaultHasher::new();
    combo.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn named_fixture_is_canonical_in_both_argument_orders() {
    let ace = Card::parse("As").unwrap();
    let king = Card::parse("Kd").unwrap();
    let forward = Combo::new(ace, king).unwrap();
    let reverse = Combo::new(king, ace).unwrap();
    assert_eq!(ids(forward), [45, 51]);
    assert_eq!(forward, reverse);
    assert_eq!(forward.mask(), (1_u64 << 45) | (1_u64 << 51));
    assert_eq!(forward.mask(), reverse.mask());
    assert_eq!(hash(forward), hash(reverse));
}

#[test]
fn every_duplicate_card_returns_a_descriptive_typed_error() {
    for id in 0..52 {
        let original = card(id);
        let parsed = Card::parse(&original.to_string()).unwrap();
        let error = Combo::new(original, parsed).unwrap_err();
        assert_eq!(error, ComboError::DuplicateCard(original));
        let standard_error: &dyn std::error::Error = &error;
        assert!(standard_error.to_string().contains("duplicate"));
        assert!(standard_error.to_string().contains(&original.to_string()));
    }
}

#[test]
fn every_distinct_pair_has_order_independent_identity_and_hash() {
    let mut unique = HashSet::new();
    for low in 0..52 {
        for high in low + 1..52 {
            let forward = Combo::new(card(low), card(high)).unwrap();
            let reverse = Combo::new(card(high), card(low)).unwrap();
            // Assignment requires Copy; Copy also requires Clone.
            let copied = forward;
            assert_eq!(forward, copied);
            assert_eq!(ids(forward), [low, high]);
            assert_eq!(ids(reverse), [low, high]);
            assert_eq!(forward, reverse);
            assert_eq!(forward.mask(), reverse.mask());
            assert_eq!(hash(forward), hash(reverse));
            assert!(unique.insert(forward));
            assert!(!unique.insert(reverse));
        }
    }
    assert_eq!(unique.len(), 1326);
}

#[test]
fn enumeration_matches_the_complete_independent_pair_set_in_order() {
    let actual: Vec<_> = all_combos().map(ids).collect();
    let mut expected = HashSet::new();
    for low in 0_u8..52 {
        for high in low + 1..52 {
            expected.insert([low, high]);
        }
    }
    assert_eq!(actual.len(), 1326);
    assert_eq!(actual.iter().copied().collect::<HashSet<_>>().len(), 1326);
    assert_eq!(actual.iter().copied().collect::<HashSet<_>>(), expected);
    assert_eq!(actual.first(), Some(&[0, 1]));
    assert_eq!(actual.get(1), Some(&[0, 2]));
    assert_eq!(actual.last(), Some(&[50, 51]));
    assert!(actual.windows(2).all(|pair| pair[0] < pair[1]));
    for &[low, high] in &actual {
        assert!(low < high && high < 52);
    }
    assert_eq!(actual, all_combos().map(ids).collect::<Vec<_>>());
}

#[test]
fn every_enumerated_mask_matches_independently_shifted_card_ids() {
    let mut count = 0;
    for combo in all_combos() {
        let [low, high] = ids(combo);
        let expected = (1_u64 << low) | (1_u64 << high);
        assert_eq!(combo.mask(), expected);
        assert_eq!(combo.mask().count_ones(), 2);
        assert_eq!(combo.mask() >> 52, 0);
        count += 1;
    }
    assert_eq!(count, 1326);
}

#[test]
fn every_card_occurs_in_exactly_51_combinations() {
    let mut occurrences = [0_u32; 52];
    for combo in all_combos() {
        for id in ids(combo) {
            occurrences[usize::from(id)] += 1;
        }
    }
    assert_eq!(occurrences, [51; 52]);
    assert_eq!(occurrences.iter().sum::<u32>(), 2652);
}

#[test]
fn explicit_blocker_fixtures_are_symmetric_in_both_constructor_orders() {
    let hero_cards = [Card::parse("As").unwrap(), Card::parse("Kd").unwrap()];
    for (opponent_text, compatible) in [
        (["2c", "3h"], true),
        (["As", "2c"], false),
        (["2c", "Kd"], false),
        (["Kd", "As"], false),
    ] {
        let opponent_cards = opponent_text.map(|text| Card::parse(text).unwrap());
        for hero_order in [hero_cards, [hero_cards[1], hero_cards[0]]] {
            for opponent_order in [opponent_cards, [opponent_cards[1], opponent_cards[0]]] {
                let hero = Combo::new(hero_order[0], hero_order[1]).unwrap();
                let opponent = Combo::new(opponent_order[0], opponent_order[1]).unwrap();
                assert_eq!(hero.compatible(opponent), compatible);
                assert_eq!(opponent.compatible(hero), compatible);
                assert!(!hero.compatible(hero));
            }
        }
    }
}

#[test]
fn every_hero_has_1225_compatible_opponents_using_an_independent_id_predicate() {
    let inventory: Vec<_> = all_combos().collect();
    assert_eq!(inventory.len(), 1326);
    let mut total_compatible = 0_u64;
    for &hero in &inventory {
        let [a, b] = ids(hero);
        let mut compatible = 0;
        let mut incompatible = 0;
        for &opponent in &inventory {
            let [c, d] = ids(opponent);
            let expected = a != c && a != d && b != c && b != d;
            let actual = hero.compatible(opponent);
            assert_eq!(actual, expected, "Hero {a},{b}; opponent {c},{d}");
            assert_eq!(actual, opponent.compatible(hero));
            if actual {
                compatible += 1;
            } else {
                incompatible += 1;
            }
        }
        assert!(!hero.compatible(hero));
        assert_eq!(compatible, 1225, "Hero {a},{b}");
        assert_eq!(incompatible, 101, "Hero {a},{b}");
        total_compatible += compatible;
    }
    assert_eq!(total_compatible, 1_624_350);
}
