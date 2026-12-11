//! Targeted AUD-05 coverage of the adopted evaluator; no production API expansion.
use crate::cards::Card;
use crate::evaluator::{HandCategory, HandRank, evaluate_seven_direct};
use std::cmp::Ordering;
use std::collections::HashSet;

#[path = "../../../../tests/support/reference_evaluator.rs"]
mod reference_evaluator;
use reference_evaluator::{OracleRank, oracle_best};

fn translate(rank: &OracleRank) -> HandRank {
    let (category, width) = match rank.0 {
        0 => (HandCategory::HighCard, 5),
        1 => (HandCategory::OnePair, 4),
        2 => (HandCategory::TwoPair, 3),
        3 => (HandCategory::ThreeOfAKind, 3),
        4 => (HandCategory::Straight, 1),
        5 => (HandCategory::Flush, 5),
        6 => (HandCategory::FullHouse, 2),
        7 => (HandCategory::FourOfAKind, 2),
        8 => (HandCategory::StraightFlush, 1),
        _ => panic!("unknown independent category: {rank:?}"),
    };
    assert_eq!(rank.1.len(), width);
    assert!(rank.1.iter().all(|r| (2..=14).contains(r)));
    let mut tiebreak = [0; 5];
    tiebreak[..width].copy_from_slice(&rank.1);
    HandRank { category, tiebreak }
}

#[test]
fn aud04_independent_stratified_full_ranks() {
    // Independent representation literals: all categories, arities and zero padding.
    let adapter_literals = [
        (HandCategory::HighCard, 0, [14, 13, 9, 6, 4], 5),
        (HandCategory::OnePair, 1, [12, 14, 9, 6, 0], 4),
        (HandCategory::TwoPair, 2, [14, 13, 12, 0, 0], 3),
        (HandCategory::ThreeOfAKind, 3, [12, 14, 9, 0, 0], 3),
        (HandCategory::Straight, 4, [5, 0, 0, 0, 0], 1),
        (HandCategory::Flush, 5, [14, 13, 9, 6, 4], 5),
        (HandCategory::FullHouse, 6, [14, 13, 0, 0, 0], 2),
        (HandCategory::FourOfAKind, 7, [9, 14, 0, 0, 0], 2),
        (HandCategory::StraightFlush, 8, [5, 0, 0, 0, 0], 1),
    ];
    for (category, number, key, width) in adapter_literals {
        let oracle = OracleRank(number, key[..width].to_vec());
        assert_eq!(
            translate(&oracle),
            HandRank {
                category,
                tiebreak: key
            }
        );
    }
    run_corpus();
}

type Fixture = (&'static str, &'static str, HandCategory, [u8; 5]);

// Frozen in the owner-approved design before either evaluator was executed.
const BASE: [Fixture; 56] = [
    (
        "H0",
        "As Kd 9c 6s 4h 3d 2c",
        HandCategory::HighCard,
        [14, 13, 9, 6, 4],
    ),
    (
        "H1",
        "Ks Qd 9c 6s 4h 3d 2c",
        HandCategory::HighCard,
        [13, 12, 9, 6, 4],
    ),
    (
        "H2",
        "As Qd 9c 6s 4h 3d 2c",
        HandCategory::HighCard,
        [14, 12, 9, 6, 4],
    ),
    (
        "H3",
        "As Kd Tc 6s 4h 3d 2c",
        HandCategory::HighCard,
        [14, 13, 10, 6, 4],
    ),
    (
        "H4",
        "As Kd 9c 7s 4h 3d 2c",
        HandCategory::HighCard,
        [14, 13, 9, 7, 4],
    ),
    (
        "H5",
        "As Kd 9c 6s 5h 3d 2c",
        HandCategory::HighCard,
        [14, 13, 9, 6, 5],
    ),
    (
        "P0",
        "Qc Qd As 9h 6c 3d 2s",
        HandCategory::OnePair,
        [12, 14, 9, 6, 0],
    ),
    (
        "P1",
        "Jc Jd As 9h 6c 3d 2s",
        HandCategory::OnePair,
        [11, 14, 9, 6, 0],
    ),
    (
        "P2",
        "Qc Qd Ks 9h 6c 3d 2s",
        HandCategory::OnePair,
        [12, 13, 9, 6, 0],
    ),
    (
        "P3",
        "Qc Qd As Th 6c 3d 2s",
        HandCategory::OnePair,
        [12, 14, 10, 6, 0],
    ),
    (
        "P4",
        "Qc Qd As 9h 7c 3d 2s",
        HandCategory::OnePair,
        [12, 14, 9, 7, 0],
    ),
    (
        "P5",
        "2h 4c 6s 9d Ah Qs Qh",
        HandCategory::OnePair,
        [12, 14, 9, 6, 0],
    ),
    (
        "T0",
        "Ac Ad Kc Kd Qs 3h 2c",
        HandCategory::TwoPair,
        [14, 13, 12, 0, 0],
    ),
    (
        "T1",
        "Kc Kd Qc Qd As 3h 2c",
        HandCategory::TwoPair,
        [13, 12, 14, 0, 0],
    ),
    (
        "T2",
        "Ac Ad Qc Qd Ks 3h 2c",
        HandCategory::TwoPair,
        [14, 12, 13, 0, 0],
    ),
    (
        "T3",
        "Ac Ad Kc Kd Js 3h 2c",
        HandCategory::TwoPair,
        [14, 13, 11, 0, 0],
    ),
    (
        "T4",
        "Ac Ad Kc Kd Qc Qd 2s",
        HandCategory::TwoPair,
        [14, 13, 12, 0, 0],
    ),
    (
        "T5",
        "Qc Qd 4c 4d 2s 2h 3c",
        HandCategory::TwoPair,
        [12, 4, 3, 0, 0],
    ),
    (
        "R0",
        "Qc Qd Qh As 9c 3d 2s",
        HandCategory::ThreeOfAKind,
        [12, 14, 9, 0, 0],
    ),
    (
        "R1",
        "Jc Jd Jh As 9c 3d 2s",
        HandCategory::ThreeOfAKind,
        [11, 14, 9, 0, 0],
    ),
    (
        "R2",
        "Qc Qd Qh Ks 9c 3d 2s",
        HandCategory::ThreeOfAKind,
        [12, 13, 9, 0, 0],
    ),
    (
        "R3",
        "Qc Qd Qh As Tc 3d 2s",
        HandCategory::ThreeOfAKind,
        [12, 14, 10, 0, 0],
    ),
    (
        "R4",
        "2c 2d 2h As Ks 9d 4s",
        HandCategory::ThreeOfAKind,
        [2, 14, 13, 0, 0],
    ),
    (
        "R5",
        "2s 3d 9h Ac Qs Qc Qd",
        HandCategory::ThreeOfAKind,
        [12, 14, 9, 0, 0],
    ),
    (
        "S0",
        "As 2d 3c 4h 5s 9d Jh",
        HandCategory::Straight,
        [5, 0, 0, 0, 0],
    ),
    (
        "S1",
        "As 2d 3c 4h 5s 6d Jh",
        HandCategory::Straight,
        [6, 0, 0, 0, 0],
    ),
    (
        "S2",
        "2s 3d 4c 5h 6s 7d 8c",
        HandCategory::Straight,
        [8, 0, 0, 0, 0],
    ),
    (
        "S3",
        "8s 9d Tc Jh Qs Kd Ac",
        HandCategory::Straight,
        [14, 0, 0, 0, 0],
    ),
    (
        "S4",
        "Ts Jd Qc Kh As 2d 3c",
        HandCategory::Straight,
        [14, 0, 0, 0, 0],
    ),
    (
        "S5",
        "3s 4d 5c 6h 7s 9d Ah",
        HandCategory::Straight,
        [7, 0, 0, 0, 0],
    ),
    (
        "F0",
        "Ah Kh 9h 6h 4h 3h 2h",
        HandCategory::Flush,
        [14, 13, 9, 6, 4],
    ),
    (
        "F1",
        "Kh Qh 9h 6h 4h 3h 2h",
        HandCategory::Flush,
        [13, 12, 9, 6, 4],
    ),
    (
        "F2",
        "Ah Qh 9h 6h 4h 3h 2h",
        HandCategory::Flush,
        [14, 12, 9, 6, 4],
    ),
    (
        "F3",
        "Ah Kh Th 6h 4h 3h 2h",
        HandCategory::Flush,
        [14, 13, 10, 6, 4],
    ),
    (
        "F4",
        "Ah Kh 9h 7h 4h 3h 2h",
        HandCategory::Flush,
        [14, 13, 9, 7, 4],
    ),
    (
        "F5",
        "Ah Kh 9h 6h 5h 2c 3d",
        HandCategory::Flush,
        [14, 13, 9, 6, 5],
    ),
    (
        "F6",
        "Ah Kh 9h 6h 4h 3h 2c",
        HandCategory::Flush,
        [14, 13, 9, 6, 4],
    ),
    (
        "F7",
        "Ah 2h 3h 4h 9h 5c Ks",
        HandCategory::Flush,
        [14, 9, 4, 3, 2],
    ),
    (
        "B0",
        "Ac Ad Ah Kc Kd 2s 3h",
        HandCategory::FullHouse,
        [14, 13, 0, 0, 0],
    ),
    (
        "B1",
        "Kc Kd Kh Ac Ad 2s 3h",
        HandCategory::FullHouse,
        [13, 14, 0, 0, 0],
    ),
    (
        "B2",
        "Ac Ad Ah Qc Qd 2s 3h",
        HandCategory::FullHouse,
        [14, 12, 0, 0, 0],
    ),
    (
        "B3",
        "Ac Ad Ah Kc Kd Kh 2s",
        HandCategory::FullHouse,
        [14, 13, 0, 0, 0],
    ),
    (
        "B4",
        "Qc Qd Qh 9c 9d 4s 4h",
        HandCategory::FullHouse,
        [12, 9, 0, 0, 0],
    ),
    (
        "B5",
        "2c 2d 2h Ac Ad Kh Ks",
        HandCategory::FullHouse,
        [2, 14, 0, 0, 0],
    ),
    (
        "Q0",
        "9c 9d 9h 9s As Kd Qc",
        HandCategory::FourOfAKind,
        [9, 14, 0, 0, 0],
    ),
    (
        "Q1",
        "8c 8d 8h 8s As Kd Qc",
        HandCategory::FourOfAKind,
        [8, 14, 0, 0, 0],
    ),
    (
        "Q2",
        "9c 9d 9h 9s Ks Qd Jc",
        HandCategory::FourOfAKind,
        [9, 13, 0, 0, 0],
    ),
    (
        "Q3",
        "Ac Ad Ah As 2s 3d 4c",
        HandCategory::FourOfAKind,
        [14, 4, 0, 0, 0],
    ),
    (
        "Q4",
        "2c 2d 2h 2s Ac Kd Qh",
        HandCategory::FourOfAKind,
        [2, 14, 0, 0, 0],
    ),
    (
        "Q5",
        "3c 4d Kh Ac Ad Ah As",
        HandCategory::FourOfAKind,
        [14, 13, 0, 0, 0],
    ),
    (
        "Z0",
        "As 2s 3s 4s 5s 9d Jh",
        HandCategory::StraightFlush,
        [5, 0, 0, 0, 0],
    ),
    (
        "Z1",
        "As 2s 3s 4s 5s 6s Jh",
        HandCategory::StraightFlush,
        [6, 0, 0, 0, 0],
    ),
    (
        "Z2",
        "2h 3h 4h 5h 6h 7h 8h",
        HandCategory::StraightFlush,
        [8, 0, 0, 0, 0],
    ),
    (
        "Z3",
        "8c 9c Tc Jc Qc Kc Ac",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    (
        "Z4",
        "Th Jh Qh Kh Ah 2c 3d",
        HandCategory::StraightFlush,
        [14, 0, 0, 0, 0],
    ),
    (
        "Z5",
        "2c 3d 4h 5h 6h 7h 8h",
        HandCategory::StraightFlush,
        [8, 0, 0, 0, 0],
    ),
];
const TRANSFORMED: [&str; 18] = [
    "H0", "H5", "P0", "P5", "T4", "T5", "R0", "R5", "S0", "S2", "F0", "F7", "B3", "B4", "Q0", "Q3",
    "Z0", "Z2",
];
const RELATIONS: [(&str, Ordering, &str); 55] = [
    ("H0", Ordering::Greater, "H1"),
    ("H0", Ordering::Greater, "H2"),
    ("H3", Ordering::Greater, "H0"),
    ("H4", Ordering::Greater, "H0"),
    ("H5", Ordering::Greater, "H0"),
    ("P0", Ordering::Greater, "P1"),
    ("P0", Ordering::Greater, "P2"),
    ("P3", Ordering::Greater, "P0"),
    ("P4", Ordering::Greater, "P0"),
    ("P0", Ordering::Equal, "P5"),
    ("T0", Ordering::Greater, "T1"),
    ("T0", Ordering::Greater, "T2"),
    ("T0", Ordering::Greater, "T3"),
    ("T0", Ordering::Equal, "T4"),
    ("T0", Ordering::Greater, "T5"),
    ("R0", Ordering::Greater, "R1"),
    ("R0", Ordering::Greater, "R2"),
    ("R3", Ordering::Greater, "R0"),
    ("R0", Ordering::Greater, "R4"),
    ("R0", Ordering::Equal, "R5"),
    ("S1", Ordering::Greater, "S0"),
    ("S2", Ordering::Greater, "S1"),
    ("S3", Ordering::Greater, "S2"),
    ("S3", Ordering::Equal, "S4"),
    ("S2", Ordering::Greater, "S5"),
    ("F0", Ordering::Greater, "F1"),
    ("F0", Ordering::Greater, "F2"),
    ("F3", Ordering::Greater, "F0"),
    ("F4", Ordering::Greater, "F0"),
    ("F5", Ordering::Greater, "F0"),
    ("F0", Ordering::Equal, "F6"),
    ("F0", Ordering::Greater, "F7"),
    ("B0", Ordering::Greater, "B1"),
    ("B0", Ordering::Greater, "B2"),
    ("B0", Ordering::Equal, "B3"),
    ("B4", Ordering::Greater, "B5"),
    ("B0", Ordering::Greater, "B4"),
    ("Q0", Ordering::Greater, "Q1"),
    ("Q0", Ordering::Greater, "Q2"),
    ("Q3", Ordering::Greater, "Q0"),
    ("Q0", Ordering::Greater, "Q4"),
    ("Q5", Ordering::Greater, "Q3"),
    ("Z1", Ordering::Greater, "Z0"),
    ("Z2", Ordering::Greater, "Z1"),
    ("Z3", Ordering::Greater, "Z2"),
    ("Z3", Ordering::Equal, "Z4"),
    ("Z2", Ordering::Equal, "Z5"),
    ("H0", Ordering::Less, "P0"),
    ("P0", Ordering::Less, "T0"),
    ("T0", Ordering::Less, "R0"),
    ("R0", Ordering::Less, "S0"),
    ("S0", Ordering::Less, "F0"),
    ("F0", Ordering::Less, "B0"),
    ("B0", Ordering::Less, "Q0"),
    ("Q0", Ordering::Less, "Z0"),
];

#[derive(Debug, Default)]
struct Counts {
    direct_attempts: usize,
    direct_returns: usize,
    oracle_attempts: usize,
    oracle_returns: usize,
    five_reserved: usize,
    five_completed: usize,
    full_ranks: usize,
    literal_ranks: usize,
    metamorphic_equalities: usize,
    ordering_judgments: usize,
    mismatches: usize,
    categories: [usize; 9],
    last: Option<(&'static str, &'static str, [u8; 7])>,
}
impl Counts {
    fn equal<T: std::fmt::Debug + PartialEq>(&mut self, actual: T, expected: T) {
        if actual != expected {
            self.mismatches += 1;
        }
        assert_eq!(actual, expected, "AUD04 context={:?}", self.last);
    }

    fn compare(
        &mut self,
        fixture: &Fixture,
        cards: [Card; 7],
        transform: &'static str,
    ) -> (HandRank, OracleRank) {
        self.last = Some((fixture.0, transform, cards.map(Card::id)));
        assert_eq!(cards.iter().copied().collect::<HashSet<_>>().len(), 7);
        self.direct_attempts += 1;
        assert!(self.direct_attempts <= 4096);
        // The identical crate-private alias is selected by production exact_equity.
        let direct = evaluate_seven_direct(cards);
        self.direct_returns += 1;
        let direct = direct.expect("AUD04 legal seven-card input rejected");
        self.oracle_attempts += 1;
        self.five_reserved += 21; // Conservative consumption if the oracle panics.
        assert!(self.oracle_attempts <= 4096 && self.five_reserved <= 86_016);
        let oracle = oracle_best(&cards); // Original source asserts exactly21 subsets.
        self.oracle_returns += 1;
        self.five_completed += 21;
        let expected = translate(&oracle);
        self.categories[usize::from(oracle.0)] += 1;
        self.full_ranks += 1;
        self.equal(direct, expected); // Category AND every private key/padding entry.
        self.literal_ranks += 1;
        self.equal(
            expected,
            HandRank {
                category: fixture.2,
                tiebreak: fixture.3,
            },
        );
        (direct, oracle)
    }
}
impl Drop for Counts {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("AUD04 incomplete: {self:?}; retained attempts, STOP");
        }
    }
}

fn canonical(cards: [Card; 7]) -> [u8; 7] {
    let mut ids = cards.map(Card::id);
    ids.sort_unstable();
    ids
}
fn fixture_index(id: &str) -> usize {
    BASE.iter()
        .position(|f| f.0 == id)
        .expect("declared fixture ID")
}

fn run_corpus() {
    let mut counts = Counts::default();
    let mut physical = HashSet::new();
    let mut inputs = Vec::new();
    let mut saved = Vec::new();
    let mut base_categories = [0; 9];
    for fixture in &BASE {
        let cards = super::parse::<7>(fixture.1);
        assert!(
            physical.insert(canonical(cards)),
            "duplicate base {}",
            fixture.0
        );
        let ranks = counts.compare(fixture, cards, "base");
        base_categories[usize::from(ranks.1.0)] += 1;
        inputs.push(cards);
        saved.push(ranks);
    }
    assert_eq!(physical.len(), 56);
    assert_eq!(base_categories, [6, 6, 6, 6, 6, 8, 6, 6, 6]);
    let mut transformed = 0;
    for id in TRANSFORMED {
        let index = fixture_index(id);
        let cards = inputs[index];
        let mut reversed = cards;
        reversed.reverse();
        let mut rotated = cards;
        rotated.rotate_left(2);
        let relabeled = cards
            .map(|card| Card::try_from_id(card.id() / 4 * 4 + (card.id() % 4 + 1) % 4).unwrap());
        for (label, changed) in [
            ("reverse", reversed),
            ("rotate-left2", rotated),
            ("suit-cycle", relabeled),
        ] {
            physical.insert(canonical(changed)); // Do not deduplicate ranking calls.
            let ranks = counts.compare(&BASE[index], changed, label);
            transformed += 1;
            counts.metamorphic_equalities += 1;
            counts.equal(ranks.0, saved[index].0);
            counts.metamorphic_equalities += 1;
            counts.equal(&ranks.1, &saved[index].1);
        }
    }
    let mut relations = [0; 3];
    for (left, expected, right) in RELATIONS {
        let a = fixture_index(left);
        let b = fixture_index(right);
        counts.last = Some((left, right, inputs[a].map(Card::id)));
        counts.ordering_judgments += 1;
        counts.equal(saved[a].0.cmp(&saved[b].0), expected);
        counts.ordering_judgments += 1;
        counts.equal(saved[a].1.cmp(&saved[b].1), expected);
        relations[match expected {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        }] += 1;
    }
    println!(
        "AUD04 completed: unique_base={} transformed={} unique_physical={} base_categories={base_categories:?} relation_pairs_less_equal_greater={relations:?} counts={counts:?}",
        inputs.len(),
        transformed,
        physical.len()
    );
    assert_eq!(transformed, 54);
    assert_eq!(physical.len(), 74);
    assert_eq!(relations, [8, 8, 39]);
    assert_eq!(counts.direct_attempts, 110);
    assert_eq!(counts.direct_returns, 110);
    assert_eq!(counts.oracle_attempts, 110);
    assert_eq!(counts.oracle_returns, 110);
    assert_eq!(counts.five_reserved, 2310);
    assert_eq!(counts.five_completed, 2310);
    assert_eq!(counts.full_ranks, 110);
    assert_eq!(counts.literal_ranks, 110);
    assert_eq!(counts.metamorphic_equalities, 108);
    assert_eq!(counts.ordering_judgments, 110);
    assert_eq!(counts.categories, [12, 12, 12, 12, 12, 14, 12, 12, 12]);
    assert_eq!(counts.mismatches, 0);
}
