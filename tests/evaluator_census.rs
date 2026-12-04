use std::time::Instant;
use study_poker_engine::cards::Card;
use study_poker_engine::evaluator::{HandCategory, evaluate_five};

// Fixed mathematical expectations, independent of the evaluator under test.
const EXPECTED: [(HandCategory, u64); 9] = [
    (HandCategory::HighCard, 1_302_540),
    (HandCategory::OnePair, 1_098_240),
    (HandCategory::TwoPair, 123_552),
    (HandCategory::ThreeOfAKind, 54_912),
    (HandCategory::Straight, 10_200),
    (HandCategory::Flush, 5_108),
    (HandCategory::FullHouse, 3_744),
    (HandCategory::FourOfAKind, 624),
    (HandCategory::StraightFlush, 40),
];

#[test]
fn exhaustive_five_card_category_census() {
    let started = Instant::now();
    let mode = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "Five-card census: {}/{}, {mode}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let deck: [Card; 52] = std::array::from_fn(|id| Card::try_from_id(id as u8).unwrap());
    let expected_total = 52_u64 * 51 * 50 * 49 * 48 / (5 * 4 * 3 * 2);
    assert_eq!(expected_total, 2_598_960);
    assert_eq!(
        EXPECTED.iter().map(|(_, count)| count).sum::<u64>(),
        expected_total
    );
    let mut counts = [0_u64; 9];
    let mut total = 0_u64;
    let mut previous: Option<[u8; 5]> = None;
    let mut royals = 0_u64;
    let mut royal_straight_flushes = 0_u64;
    let mut inclusive_flushes = 0_u64;
    let mut inclusive_straights = 0_u64;

    // Every increasing tuple appears once, in lexicographic order, without storage.
    for a in 0..48 {
        for b in a + 1..49 {
            for c in b + 1..50 {
                for d in c + 1..51 {
                    for e in d + 1..52 {
                        let cards = [deck[a], deck[b], deck[c], deck[d], deck[e]];
                        let ids = cards.map(Card::id);
                        assert!(ids.iter().all(|&id| id < 52));
                        assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
                        if let Some(prior) = previous {
                            assert!(prior < ids, "non-increasing tuple: {prior:?} then {ids:?}");
                        } else {
                            assert_eq!(ids, [0, 1, 2, 3, 4]);
                        }
                        previous = Some(ids);
                        let category = evaluate_five(cards)
                            .unwrap_or_else(|error| {
                                panic!("evaluation failed for {ids:?}: {error}")
                            })
                            .category();
                        // Exhaustive match: exactly one exclusive bucket per hand.
                        let index = match category {
                            HandCategory::HighCard => 0,
                            HandCategory::OnePair => 1,
                            HandCategory::TwoPair => 2,
                            HandCategory::ThreeOfAKind => 3,
                            HandCategory::Straight => 4,
                            HandCategory::Flush => 5,
                            HandCategory::FullHouse => 6,
                            HandCategory::FourOfAKind => 7,
                            HandCategory::StraightFlush => 8,
                        };
                        counts[index] += 1;
                        total += 1;

                        // Independent input inspection, not production category helpers.
                        // Rank-major ascending IDs give nondecreasing rank indices.
                        let ranks = ids.map(|id| id / 4);
                        let flush = ids.iter().all(|id| id % 4 == ids[0] % 4);
                        let straight = ranks == [0, 1, 2, 3, 12]
                            || ranks.windows(2).all(|pair| pair[1] == pair[0] + 1);
                        inclusive_flushes += u64::from(flush);
                        inclusive_straights += u64::from(straight);
                        if flush && ranks == [8, 9, 10, 11, 12] {
                            royals += 1;
                            royal_straight_flushes +=
                                u64::from(category == HandCategory::StraightFlush);
                        }
                    }
                }
            }
        }
    }

    // Print all observed evidence before final assertions, including on mismatches.
    println!("Total: {total}; first: [0, 1, 2, 3, 4]; last: {previous:?}");
    for (index, (category, expected)) in EXPECTED.iter().enumerate() {
        println!(
            "{category:?}: observed={}, expected={expected}",
            counts[index]
        );
    }
    println!(
        "Royals: {royals}; royals classified StraightFlush: {royal_straight_flushes}; inclusive flushes: {inclusive_flushes}; inclusive straights: {inclusive_straights}"
    );
    println!(
        "Census elapsed ({mode}): {:.6} seconds",
        started.elapsed().as_secs_f64()
    );

    assert_eq!(previous, Some([47, 48, 49, 50, 51]));
    assert_eq!(total, expected_total, "total distinct five-card hands");
    assert_eq!(counts.iter().sum::<u64>(), total, "exclusive category sum");
    for (index, (category, expected)) in EXPECTED.iter().enumerate() {
        assert_eq!(
            counts[index], *expected,
            "category {category:?}: observed vs expected"
        );
    }
    assert_eq!(royals, 4, "directly identified royal flushes");
    assert_eq!(
        royal_straight_flushes, royals,
        "royals belong to StraightFlush"
    );
    assert_eq!(inclusive_flushes, 5_148, "direct inclusive flush count");
    assert_eq!(inclusive_flushes, counts[5] + counts[8]);
    assert_eq!(
        inclusive_straights, 10_240,
        "direct inclusive straight count"
    );
    assert_eq!(inclusive_straights, counts[4] + counts[8]);
}
