use std::time::Duration;
use study_poker_engine::cards::Card;
use study_poker_engine::chance::PrivateDeal;
use study_poker_engine::combos::Combo;
use study_poker_engine::game::Position;
use study_poker_engine::matchup_symmetry::CanonicalCatalog;
use study_poker_engine::matchup_symmetry::SuitPermutation;
use study_poker_engine::matchup_symmetry::{CanonicalMapping, MatchupOrbit, MatchupOrientation};
use study_poker_engine::matchup_symmetry::{StructuralBudget, StructuralError};

use std::{
    ops::{Deref, DerefMut},
    sync::{Mutex, MutexGuard, OnceLock},
    time::Instant,
};
static TEST_SERIAL: Mutex<()> = Mutex::new(());
static LEDGER: OnceLock<Mutex<(u64, u64, Instant)>> = OnceLock::new();
fn serial() -> MutexGuard<'static, ()> {
    let guard = TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    LEDGER.get_or_init(|| Mutex::new((0, 0, Instant::now())));
    guard
}
struct TestBudget(StructuralBudget);
impl Deref for TestBudget {
    type Target = StructuralBudget;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for TestBudget {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl Drop for TestBudget {
    fn drop(&mut self) {
        let mut ledger = LEDGER.get().unwrap().lock().unwrap();
        ledger.0 += self.0.usage().transformations;
        ledger.1 += self.0.usage().compatible_visits;
        println!(
            "STRUCTURAL_LEDGER applications={} compatible_visits={} elapsed_seconds={:.6}",
            ledger.0,
            ledger.1,
            ledger.2.elapsed().as_secs_f64()
        );
        if !std::thread::panicking() {
            assert!(ledger.0 <= 2_356_384);
            assert!(ledger.1 <= 3_248_700);
            assert!(ledger.2.elapsed() <= Duration::from_secs(120));
        }
    }
}
fn limited(visits: u64, applications: u64, duration: Duration, bytes: usize) -> TestBudget {
    let ledger = LEDGER.get().unwrap().lock().unwrap();
    let remaining = Duration::from_secs(120)
        .checked_sub(ledger.2.elapsed())
        .unwrap();
    assert!(applications <= 8_000_000 - ledger.0);
    TestBudget(StructuralBudget::new(visits, applications, duration.min(remaining), bytes).unwrap())
}
fn budget(applications: u64) -> TestBudget {
    limited(
        1_624_350,
        applications,
        Duration::from_secs(120),
        256 * 1024 * 1024,
    )
}
fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn deal(a: &str, b: &str, c: &str, d: &str) -> PrivateDeal {
    PrivateDeal::new(hand(a, b), hand(c, d)).unwrap()
}

// Catches a wrong suit map, changed rank, lost normalization or inverse.
#[test]
fn global_transforms_preserve_ranks_and_restore_every_card_and_deal() {
    let _serial = serial();
    let mut work = budget(10_000);
    for p in SuitPermutation::all() {
        for id in 0..52 {
            let original = Card::try_from_id(id).unwrap();
            let mapped = p.transform_card(original, &mut work).unwrap();
            assert_eq!(mapped.id() / 4, id / 4);
            assert_eq!(mapped.id() % 4, p.suit_indices()[usize::from(id % 4)]);
            assert_eq!(
                p.inverse().transform_card(mapped, &mut work).unwrap(),
                original
            );
        }
        let original = deal("As", "Kh", "Qc", "Qd");
        let mapped = p.transform_deal(original, &mut work).unwrap();
        assert_eq!(
            p.inverse().transform_deal(mapped, &mut work).unwrap(),
            original
        );
        assert!(
            mapped
                .hand(Position::SmallBlindButton)
                .compatible(mapped.hand(Position::BigBlind))
        );
        let combo = p.transform_combo(hand("As", "Kh"), &mut work).unwrap();
        assert_eq!(combo, mapped.hand(Position::SmallBlindButton));
        assert!(combo.cards()[0].id() < combo.cards()[1].id());
    }
    assert_eq!(work.usage().transformations, 24 * (52 * 2 + 3));
    println!("A transformations={}", work.usage().transformations);
}

// Catches silent capacity expansion, invalid limits or consumed-work resets.
#[test]
fn structural_limits_fail_closed_and_keep_consumption() {
    let _serial = serial();
    assert!(matches!(
        StructuralBudget::new(3_248_701, 1, Duration::from_secs(1), 1),
        Err(StructuralError::InvalidLimits)
    ));
    assert!(matches!(
        StructuralBudget::new(1, 8_000_001, Duration::from_secs(1), 1),
        Err(StructuralError::InvalidLimits)
    ));
    assert!(matches!(
        StructuralBudget::new(1, 1, Duration::from_secs(121), 1),
        Err(StructuralError::InvalidLimits)
    ));
    assert!(matches!(
        StructuralBudget::new(1, 1, Duration::from_secs(1), 256 * 1024 * 1024 + 1),
        Err(StructuralError::InvalidLimits)
    ));
    let p = SuitPermutation::all()[0];
    let card = Card::parse("As").unwrap();
    let mut work = budget(1);
    p.transform_card(card, &mut work).unwrap();
    assert_eq!(
        p.transform_card(card, &mut work),
        Err(StructuralError::TransformationCapacity)
    );
    assert_eq!(work.usage().transformations, 1);
    let mut expired = limited(1, 1, Duration::ZERO, 1024);
    assert_eq!(
        p.transform_card(card, &mut expired),
        Err(StructuralError::Deadline)
    );
    assert_eq!(expired.usage().transformations, 0);
    assert!(PrivateDeal::new(hand("As", "Kh"), hand("As", "Qd")).is_err());
}

// Catches missing or duplicated members of the actual global suit group.
#[test]
fn suit_group_contains_exactly_twenty_four_unique_bijections() {
    let _serial = serial();
    let permutations = SuitPermutation::all();
    assert_eq!(permutations.len(), 24);
    let mut maps = std::collections::HashSet::new();
    for permutation in permutations {
        let map = permutation.suit_indices();
        let mut sorted = map;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3]);
        assert!(maps.insert(map));
    }
}

// Catches incorrect tuple minimization, numeric encoding and orientation aliasing.
#[test]
fn canonical_fixtures_preserve_requested_orientation_and_self_reversal() {
    let _serial = serial();
    let mut work = budget(10_000);
    for (input, tuple, key, size, orientation, self_reverse) in [
        (
            deal("As", "Kh", "Qc", "Qd"),
            [40, 41, 46, 51],
            1672075,
            24,
            MatchupOrientation::Exchanged,
            false,
        ),
        (
            deal("Ac", "Kd", "Qh", "Qs"),
            [40, 41, 46, 51],
            1672075,
            24,
            MatchupOrientation::Exchanged,
            false,
        ),
        (
            deal("Qc", "Qd", "As", "Kh"),
            [40, 41, 46, 51],
            1672075,
            24,
            MatchupOrientation::Preserved,
            false,
        ),
        (
            deal("As", "Ah", "Kc", "Kd"),
            [44, 45, 50, 51],
            1722473,
            12,
            MatchupOrientation::Exchanged,
            false,
        ),
        (
            deal("As", "Ks", "Qh", "Jh"),
            [36, 40, 45, 49],
            1604442,
            24,
            MatchupOrientation::Exchanged,
            false,
        ),
        (
            deal("As", "Kh", "Ah", "Ks"),
            [44, 49, 45, 48],
            1727759,
            12,
            MatchupOrientation::Preserved,
            true,
        ),
    ] {
        let mapping = CanonicalMapping::new(input, &mut work).unwrap();
        assert_eq!(mapping.original(), input);
        assert_eq!(mapping.canonical().tuple(), tuple);
        assert_eq!(mapping.canonical().key(), key);
        assert_eq!(mapping.orbit_size(), size);
        assert_eq!(mapping.orientation(), orientation);
        assert_eq!(mapping.is_self_reversing(), self_reverse);
        let again = CanonicalMapping::new(mapping.canonical().deal(), &mut work).unwrap();
        assert_eq!(again.canonical(), mapping.canonical());
        assert_eq!(again.orientation(), MatchupOrientation::Preserved);
    }
    assert_eq!(work.usage().transformations, 12 * 48);
    println!(
        "B_fixtures transformations={}",
        work.usage().transformations
    );
}

// Catches per-hand renaming, incomplete group traversal and incorrect orbit dedup.
#[test]
fn every_orbit_member_has_one_identity_and_global_images_keep_orientation() {
    let _serial = serial();
    let input = deal("As", "Kh", "Qc", "Qd");
    let mut work = budget(20_000);
    let orbit = MatchupOrbit::new(input, &mut work).unwrap();
    assert_eq!(orbit.members().len(), 24);
    // c<->d fixes Qc Qd and leaves As/Kh fixed: stabilizer size2, 24/2=12.
    // Reversal is a distinct suit orbit, giving combined size24.
    assert_eq!(orbit.suit_only_size(), 12);
    assert!(orbit.members().contains(&input));
    assert!(orbit.members().contains(&deal("Qc", "Qd", "As", "Kh")));
    let mut keys = std::collections::HashSet::new();
    for &member in orbit.members() {
        let mapping = CanonicalMapping::new(member, &mut work).unwrap();
        assert_eq!(mapping.canonical().key(), 1672075);
        let a = member.hand(Position::SmallBlindButton);
        let b = member.hand(Position::BigBlind);
        assert!(a.compatible(b));
        assert!(keys.insert((a, b)));
    }
    for p in SuitPermutation::all() {
        let image = p.transform_deal(input, &mut work).unwrap();
        let mapping = CanonicalMapping::new(image, &mut work).unwrap();
        assert_eq!(mapping.canonical().key(), 1672075);
        assert_eq!(mapping.orientation(), MatchupOrientation::Exchanged);
    }
    let same_suit = CanonicalMapping::new(deal("As", "Ks", "Qs", "Js"), &mut work).unwrap();
    let different_suit = CanonicalMapping::new(deal("As", "Ks", "Qh", "Jh"), &mut work).unwrap();
    assert_ne!(same_suit.canonical(), different_suit.canonical());
    // Same individual classes, different equality of suits across the two hands.
    assert_eq!(same_suit.orbit_size(), 8);
    assert_eq!(different_suit.orbit_size(), 24);
    let reversed_self = CanonicalMapping::new(deal("Ah", "Ks", "As", "Kh"), &mut work).unwrap();
    assert!(reversed_self.is_self_reversing());
    assert_eq!(reversed_self.orientation(), MatchupOrientation::Preserved);
    println!("B_orbits transformations={}", work.usage().transformations);
}

// Catches partial-orbit publication and budget reset after failure.
#[test]
fn incomplete_orbits_return_only_errors_and_keep_consumed_work() {
    let _serial = serial();
    let mut work = budget(47);
    assert!(matches!(
        MatchupOrbit::new(deal("As", "Kh", "Qc", "Qd"), &mut work),
        Err(StructuralError::TransformationCapacity)
    ));
    assert_eq!(work.usage().transformations, 47);
    assert!(matches!(
        CanonicalMapping::new(deal("As", "Kh", "Qc", "Qd"), &mut work),
        Err(StructuralError::TransformationCapacity)
    ));
    assert_eq!(work.usage().transformations, 47);
    let mut memory = limited(0, 48, Duration::from_secs(120), 0);
    assert!(matches!(
        MatchupOrbit::new(deal("As", "Kh", "Qc", "Qd"), &mut memory),
        Err(StructuralError::MemoryCapacity)
    ));
    assert_eq!(memory.usage().transformations, 0);
}

// Catches incorrect orbit fill/coverage and nonuniform stabilizer accounting.
#[test]
fn complete_catalog_matches_independent_burnside_and_rank_pattern_counts() {
    let _serial = serial();
    let mut work = budget(2_256_384);
    let catalog = CanonicalCatalog::build(&mut work).unwrap();
    assert_eq!(catalog.representatives().len(), 47_008);
    let stats = catalog.statistics();
    assert_eq!(stats.compatible_deals, 1_624_350);
    assert_eq!(stats.covered_deals, 1_624_350);
    assert_eq!(stats.address_checks, 1_758_276);
    assert_eq!(stats.suit_only_classes, 93_769);
    assert_eq!(stats.self_reversing_classes, 247);
    for (histogram, expected) in [
        (
            stats.combined_histogram,
            vec![(6, 13), (8, 2145), (12, 312), (24, 22269), (48, 22269)],
        ),
        (
            stats.suit_only_histogram,
            vec![(4, 4290), (6, 325), (12, 44538), (24, 44616)],
        ),
        (
            stats.self_reversing_histogram,
            vec![(6, 13), (12, 156), (24, 78)],
        ),
    ] {
        let actual: Vec<_> = histogram
            .into_iter()
            .enumerate()
            .filter(|(_, count)| *count > 0)
            .collect();
        assert_eq!(actual, expected);
    }
    let fixed = [1_624_350u64, 98_306, 650, 4290, 0];
    let exchanged = [0u64, 312, 1300, 0, 26];
    let multiplicities = [1, 6, 3, 8, 6];
    let sum: u64 = fixed
        .into_iter()
        .zip(multiplicities)
        .map(|(a, b)| a * b)
        .sum();
    let swapped: u64 = exchanged
        .into_iter()
        .zip(multiplicities)
        .map(|(a, b)| a * b)
        .sum();
    assert_eq!(sum, 2_250_456);
    assert_eq!(swapped, 5928);
    assert_eq!(stats.suit_only_classes, sum / 24);
    assert_eq!(catalog.representatives().len() as u64, (sum + swapped) / 48);
    assert_eq!(
        stats.self_reversing_classes,
        2 * ((sum + swapped) / 48) - sum / 24
    );
    let combinations: Vec<_> = study_poker_engine::combos::all_combos().collect();
    let indices: std::collections::HashMap<_, _> = combinations
        .into_iter()
        .enumerate()
        .map(|(i, h)| (h, i))
        .collect();
    for representative in catalog.representatives() {
        let pair = representative.deal();
        let first = pair.hand(Position::SmallBlindButton);
        let second = pair.hand(Position::BigBlind);
        assert!(first.compatible(second));
        assert_eq!(
            representative.key() as usize,
            indices[&first] * 1326 + indices[&second]
        );
    }
    for adjacent in catalog.representatives().windows(2) {
        assert!(adjacent[0].tuple() < adjacent[1].tuple());
        assert!(adjacent[0].key() < adjacent[1].key());
    }
    assert_eq!(stats.transformations, 2_256_384);
    assert!(stats.memory.peak_scoped_bytes <= 256 * 1024 * 1024);
    assert!(stats.elapsed <= Duration::from_secs(120));
    println!("CATALOG {stats:?}");
}

// Catches publication after tiny traversal/application/memory capacities exhaust.
#[test]
fn catalog_failures_keep_partial_consumption_without_partial_catalogs() {
    let _serial = serial();
    let mut visits = limited(7, 1000, Duration::from_secs(120), 256 * 1024 * 1024);
    assert!(matches!(
        CanonicalCatalog::build(&mut visits),
        Err(StructuralError::TraversalCapacity)
    ));
    assert_eq!(visits.usage().compatible_visits, 7);
    assert!(visits.usage().transformations > 0);
    let prior = visits.usage();
    assert!(matches!(
        CanonicalCatalog::build(&mut visits),
        Err(StructuralError::TraversalCapacity)
    ));
    assert_eq!(visits.usage().transformations, prior.transformations);
    let mut transforms = budget(47);
    assert!(matches!(
        CanonicalCatalog::build(&mut transforms),
        Err(StructuralError::TransformationCapacity)
    ));
    assert_eq!(transforms.usage().transformations, 47);
    assert_eq!(transforms.usage().compatible_visits, 1);
    let mut memory = limited(0, 0, Duration::from_secs(120), 0);
    assert!(matches!(
        CanonicalCatalog::build(&mut memory),
        Err(StructuralError::MemoryCapacity)
    ));
    assert_eq!(memory.usage().compatible_visits, 0);
    let mut expired = limited(0, 0, Duration::ZERO, 256 * 1024 * 1024);
    assert!(matches!(
        CanonicalCatalog::build(&mut expired),
        Err(StructuralError::Deadline)
    ));
}
