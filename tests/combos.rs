use std::collections::{HashMap, HashSet, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use study_poker_engine::cards::Card;
use study_poker_engine::combos::{
    ClassError, Combo, ComboError, HandClass, all_classes, all_combos, combos_for_class,
};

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

// Reference fixtures use literal rank order and card IDs, not class helpers.
fn expected_class_labels() -> Vec<String> {
    let descending = b"AKQJT98765432";
    let mut labels = Vec::new();
    for &rank in descending {
        labels.push(format!("{0}{0}", char::from(rank)));
    }
    for (index, &high) in descending.iter().enumerate() {
        for &low in &descending[index + 1..] {
            for suffix in ['s', 'o'] {
                labels.push(format!("{}{}{suffix}", char::from(high), char::from(low)));
            }
        }
    }
    labels
}

fn reference_class_label([a, b]: [u8; 2]) -> String {
    let symbols = b"23456789TJQKA";
    let rank_a = a / 4;
    let rank_b = b / 4;
    let high = char::from(symbols[usize::from(rank_a.max(rank_b))]);
    let low = char::from(symbols[usize::from(rank_a.min(rank_b))]);
    if rank_a == rank_b {
        format!("{high}{low}")
    } else {
        let suffix = if a % 4 == b % 4 { 's' } else { 'o' };
        format!("{high}{low}{suffix}")
    }
}

#[test]
fn canonical_class_examples_parse_and_display_without_changes() {
    for label in ["AA", "22", "AKs", "AKo", "32s", "32o", "TT", "QJs", "QJo"] {
        assert_eq!(HandClass::parse(label).unwrap().to_string(), label);
    }
}

#[test]
fn malformed_class_labels_return_descriptive_typed_errors() {
    for (label, expected) in [
        ("", ClassError::InvalidFormat),
        ("AAs", ClassError::InvalidFormat),
        ("AAo", ClassError::InvalidFormat),
        ("AK", ClassError::InvalidFormat),
        ("KAs", ClassError::InvalidOrder),
        ("AKS", ClassError::InvalidSuffix('S')),
        ("aks", ClassError::InvalidRank('a')),
        ("ZZ", ClassError::InvalidRank('Z')),
        ("A1s", ClassError::InvalidRank('1')),
        ("TTs", ClassError::InvalidFormat),
        ("23s", ClassError::InvalidOrder),
        ("AKx", ClassError::InvalidSuffix('x')),
        ("AKs ", ClassError::InvalidFormat),
        (" AKs", ClassError::InvalidFormat),
        ("é", ClassError::InvalidFormat),
        ("Aés", ClassError::InvalidFormat),
        ("🂡", ClassError::InvalidFormat),
        ("A", ClassError::InvalidFormat),
        ("AAAA", ClassError::InvalidFormat),
        ("A\0s", ClassError::InvalidRank('\0')),
    ] {
        let error = HandClass::parse(label).unwrap_err();
        assert_eq!(error, expected, "label {label:?}");
        let standard_error: &dyn std::error::Error = &error;
        assert!(!standard_error.to_string().is_empty());
    }
    assert!(
        HandClass::parse("A1s")
            .unwrap_err()
            .to_string()
            .contains('1')
    );
    assert!(
        HandClass::parse("AKx")
            .unwrap_err()
            .to_string()
            .contains('x')
    );
    assert!(
        HandClass::parse("KAs")
            .unwrap_err()
            .to_string()
            .contains("descending")
    );
}

#[test]
fn complete_class_inventory_has_exact_order_round_trips_and_identity() {
    let classes: Vec<_> = all_classes().collect();
    let labels: Vec<_> = classes.iter().map(ToString::to_string).collect();
    assert_eq!(labels, expected_class_labels());
    assert_eq!(classes.len(), 169);
    assert_eq!(classes.iter().copied().collect::<HashSet<_>>().len(), 169);
    assert_eq!(labels.iter().collect::<HashSet<_>>().len(), 169);
    assert_eq!(labels.iter().filter(|s| s.len() == 2).count(), 13);
    assert_eq!(labels.iter().filter(|s| s.ends_with('s')).count(), 78);
    assert_eq!(labels.iter().filter(|s| s.ends_with('o')).count(), 78);
    assert_eq!(labels[0], "AA");
    assert_eq!(labels[12], "22");
    assert_eq!(labels[13], "AKs");
    assert_eq!(labels[14], "AKo");
    assert_eq!(labels[168], "32o");
    assert_eq!(classes, all_classes().collect::<Vec<_>>());
    for class in classes {
        let parsed = HandClass::parse(&class.to_string()).unwrap();
        let copied = class;
        assert_eq!(class, copied);
        assert_eq!(class, parsed);
        let mut first = DefaultHasher::new();
        let mut second = DefaultHasher::new();
        class.hash(&mut first);
        parsed.hash(&mut second);
        assert_eq!(first.finish(), second.finish());
        assert_eq!(HashSet::from([class, parsed]).len(), 1);
    }
}

#[test]
fn rank_spellings_accept_only_canonical_pair_and_nonpair_grammar() {
    let ranks = b"23456789TJQKA";
    let mut accepted = 0;
    for (first_index, &first) in ranks.iter().enumerate() {
        for (second_index, &second) in ranks.iter().enumerate() {
            let pair_text = format!("{}{}", char::from(first), char::from(second));
            assert_eq!(
                HandClass::parse(&pair_text).is_ok(),
                first_index == second_index
            );
            accepted += usize::from(HandClass::parse(&pair_text).is_ok());
            for suffix in ['s', 'o'] {
                let text = format!("{pair_text}{suffix}");
                assert_eq!(HandClass::parse(&text).is_ok(), first_index > second_index);
                accepted += usize::from(HandClass::parse(&text).is_ok());
            }
        }
    }
    assert_eq!(accepted, 169);
}

#[test]
fn explicit_suit_fixtures_map_to_the_expected_class_in_both_orders() {
    for (first, second, label) in [
        ("As", "Ah", "AA"),
        ("As", "Ks", "AKs"),
        ("As", "Kd", "AKo"),
        ("3c", "2c", "32s"),
        ("3c", "2d", "32o"),
    ] {
        let first = Card::parse(first).unwrap();
        let second = Card::parse(second).unwrap();
        for combo in [
            Combo::new(first, second).unwrap(),
            Combo::new(second, first).unwrap(),
        ] {
            assert_eq!(HandClass::of(combo), HandClass::parse(label).unwrap());
            assert_eq!(HandClass::of(combo).to_string(), label);
        }
    }
}

#[test]
fn inverse_membership_is_an_exact_ordered_partition_with_all_multiplicities() {
    let classes: Vec<_> = all_classes().collect();
    assert_eq!(classes.len(), 169);
    let mut expected: HashMap<String, Vec<[u8; 2]>> = HashMap::new();
    for low in 0_u8..52 {
        for high in low + 1..52 {
            expected
                .entry(reference_class_label([low, high]))
                .or_default()
                .push([low, high]);
        }
    }
    assert_eq!(expected.len(), 169);
    let mut owner = HashMap::new();
    let mut totals = [0; 3];
    for &class in &classes {
        let label = class.to_string();
        let category = if label.len() == 2 {
            0
        } else if label.ends_with('s') {
            1
        } else {
            2
        };
        let members: Vec<_> = combos_for_class(class).collect();
        let member_ids: Vec<_> = members.iter().copied().map(ids).collect();
        assert_eq!(members.len(), [6, 4, 12][category], "class {label}");
        assert_eq!(
            member_ids.iter().copied().collect::<HashSet<_>>().len(),
            members.len()
        );
        assert_eq!(member_ids, expected[&label], "class {label}");
        assert!(member_ids.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(members, combos_for_class(class).collect::<Vec<_>>());
        for combo in members {
            let pair = ids(combo);
            assert!(pair[0] < pair[1] && pair[1] < 52);
            assert_eq!(reference_class_label(pair), label);
            assert_eq!(HandClass::of(combo), class);
            assert!(
                owner.insert(pair, class).is_none(),
                "multiple classes own {pair:?}"
            );
        }
        totals[category] += member_ids.len();
    }
    assert_eq!(totals, [78, 312, 936]);
    assert_eq!(totals.iter().sum::<usize>(), 1326);
    assert_eq!(owner.len(), 1326);
    let inventory: Vec<_> = all_combos().collect();
    assert_eq!(inventory.len(), 1326);
    for combo in inventory {
        let pair = ids(combo);
        let class = HandClass::of(combo);
        assert_eq!(class.to_string(), reference_class_label(pair));
        assert!(classes.contains(&class));
        assert_eq!(owner.get(&pair), Some(&class));
        let reversed = Combo::new(combo.cards()[1], combo.cards()[0]).unwrap();
        assert_eq!(HandClass::of(reversed), class);
    }
}
