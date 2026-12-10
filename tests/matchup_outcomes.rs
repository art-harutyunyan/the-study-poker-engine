use std::{
    sync::{Mutex, MutexGuard, OnceLock},
    time::Duration,
};
use study_poker_engine::game::{GameConfig, MAX_STARTING_STACK, SeatId};
use study_poker_engine::matchup_outcomes::CanonicalOutcomeRecord;
use study_poker_engine::matchup_outcomes::{COMPLETE_BOARDS, ExactOutcomeCounts, OutcomeError};
use study_poker_engine::matchup_symmetry::{CanonicalMapping, StructuralBudget, SuitPermutation};
use study_poker_engine::{cards::Card, chance::PrivateDeal, combos::Combo};

static WORK: OnceLock<Mutex<StructuralBudget>> = OnceLock::new();
fn work() -> MutexGuard<'static, StructuralBudget> {
    WORK.get_or_init(|| {
        Mutex::new(
            StructuralBudget::new(0, 4096, Duration::from_secs(120), 256 * 1024 * 1024).unwrap(),
        )
    })
    .lock()
    .unwrap_or_else(|poison| poison.into_inner())
}
fn deal(a: &str, b: &str, c: &str, d: &str) -> PrivateDeal {
    let hand = |x, y| Combo::new(Card::parse(x).unwrap(), Card::parse(y).unwrap()).unwrap();
    PrivateDeal::new(hand(a, b), hand(c, d)).unwrap()
}
fn print_work(work: &StructuralBudget) {
    let usage = work.usage();
    assert!(usage.transformations <= 4096);
    assert_eq!(usage.compatible_visits, 0);
    assert_eq!(usage.address_checks, 0);
    println!(
        "OUTCOME_WORK applications={} catalog_visits=0 scoped_bytes={}",
        usage.transformations, usage.peak_scoped_bytes
    );
}
fn config(stack: u64, sb: u64, bb: u64) -> GameConfig {
    GameConfig::new(SeatId::new(7), SeatId::new(19), stack, sb, bb).unwrap()
}

// Catches accepting malformed W/T and publishing overflowed loss counts.
#[test]
fn counts_reject_invalid_and_overflowing_inputs_before_publication() {
    for (w, t) in [
        (COMPLETE_BOARDS + 1, 0),
        (0, COMPLETE_BOARDS + 1),
        (COMPLETE_BOARDS, 1),
        (u32::MAX, 0),
    ] {
        assert!(matches!(
            ExactOutcomeCounts::new(w, t),
            Err(OutcomeError::InvalidCounts { .. })
        ));
    }
    for (w, t) in [(u32::MAX, 1), (1, u32::MAX), (u32::MAX, u32::MAX)] {
        assert!(matches!(
            ExactOutcomeCounts::new(w, t),
            Err(OutcomeError::ArithmeticOverflow(_))
        ));
    }
}

// Literal arithmetic fixtures, not generated poker outcomes.
#[test]
fn valid_counts_reconstruct_losses_and_preserve_exact_equity_conservation() {
    for (w, t, l, sb, bb) in [
        (1_712_304, 0, 0, 3_424_608, 0),
        (0, 0, 1_712_304, 0, 3_424_608),
        (0, 1_712_304, 0, 1_712_304, 1_712_304),
        (856_000, 304, 856_000, 1_712_304, 1_712_304),
        (730_541, 5854, 975_909, 1_466_936, 1_957_672),
    ] {
        let counts = ExactOutcomeCounts::new(w, t).unwrap();
        assert_eq!(
            (
                counts.wins(),
                counts.losses(),
                counts.ties(),
                counts.total()
            ),
            (w, l, t, 1_712_304)
        );
        assert_eq!(counts.signed_difference(), i128::from(w) - i128::from(l));
        let equity = counts.equity();
        assert_eq!(
            (
                equity.sb_numerator(),
                equity.bb_numerator(),
                equity.denominator()
            ),
            (sb, bb, 3_424_608)
        );
        assert_eq!(
            equity.sb_numerator() + equity.bb_numerator(),
            equity.denominator()
        );
    }
}

// Historical evidence is supplied in canonical (opposite) orientation, not regenerated.
#[test]
fn historical_candidate_b_reconstructs_original_equivalent_and_reverse() {
    let mut work = work();
    let original = CanonicalMapping::new(deal("As", "Kh", "Qc", "Qd"), &mut work).unwrap();
    let stored = ExactOutcomeCounts::new(975_909, 5854).unwrap();
    let record = CanonicalOutcomeRecord::new(&original, stored).unwrap();
    assert_eq!(record.canonical().key(), 1_672_075);
    assert_eq!(record.counts().losses(), 730_541);
    for (input, w, l, equity) in [
        (deal("As", "Kh", "Qc", "Qd"), 730_541, 975_909, 1_466_936),
        (deal("Ac", "Kd", "Qh", "Qs"), 730_541, 975_909, 1_466_936),
        (deal("Qc", "Qd", "As", "Kh"), 975_909, 730_541, 1_957_672),
    ] {
        let mapping = CanonicalMapping::new(input, &mut work).unwrap();
        for _ in 0..3 {
            let requested = record.for_mapping(&mapping).unwrap();
            assert_eq!(requested.mapping().original(), input);
            assert_eq!(requested.mapping().canonical(), record.canonical());
            assert_eq!(
                (
                    requested.counts().wins(),
                    requested.counts().losses(),
                    requested.counts().ties()
                ),
                (w, l, 5854)
            );
            assert_eq!(
                (
                    requested.equity().sb_numerator(),
                    requested.equity().denominator()
                ),
                (equity, 3_424_608)
            );
        }
    }
    assert_eq!(record.counts(), stored);
    print_work(&work);
}

// Catches binding to a different structural class or inventing self-reversal ties.
#[test]
fn records_reject_wrong_identity_and_asymmetric_self_reversal() {
    let mut work = work();
    let original = CanonicalMapping::new(deal("As", "Kh", "Qc", "Qd"), &mut work).unwrap();
    let different = CanonicalMapping::new(deal("As", "Ah", "Kc", "Kd"), &mut work).unwrap();
    let record =
        CanonicalOutcomeRecord::new(&original, ExactOutcomeCounts::new(975_909, 5854).unwrap())
            .unwrap();
    assert!(matches!(
        record.for_mapping(&different),
        Err(OutcomeError::CanonicalMismatch { .. })
    ));
    let symmetric = CanonicalMapping::new(deal("As", "Kh", "Ah", "Ks"), &mut work).unwrap();
    assert!(symmetric.is_self_reversing());
    assert!(matches!(
        CanonicalOutcomeRecord::new(&symmetric, ExactOutcomeCounts::new(856_001, 304).unwrap()),
        Err(OutcomeError::AsymmetricSelfReversal)
    ));
    let symmetric_counts = ExactOutcomeCounts::new(856_000, 304).unwrap();
    let symmetric_record = CanonicalOutcomeRecord::new(&symmetric, symmetric_counts).unwrap();
    let reversed = CanonicalMapping::new(deal("Ah", "Ks", "As", "Kh"), &mut work).unwrap();
    assert_eq!(
        symmetric_record.for_mapping(&reversed).unwrap().counts(),
        symmetric_counts
    );
    assert_eq!(
        symmetric_record
            .for_mapping(&symmetric)
            .unwrap()
            .counts()
            .ties(),
        304
    );
    print_work(&work);
}

// Catches orientation drift under a global transformation of all four cards.
#[test]
fn all_global_suit_images_reconstruct_the_same_historical_counts() {
    let mut work = work();
    let input = deal("As", "Kh", "Qc", "Qd");
    let mapping = CanonicalMapping::new(input, &mut work).unwrap();
    let record =
        CanonicalOutcomeRecord::new(&mapping, ExactOutcomeCounts::new(975_909, 5854).unwrap())
            .unwrap();
    for permutation in SuitPermutation::all() {
        let image = permutation.transform_deal(input, &mut work).unwrap();
        let image_mapping = CanonicalMapping::new(image, &mut work).unwrap();
        assert_eq!(
            record.for_mapping(&image_mapping).unwrap().counts(),
            ExactOutcomeCounts::new(730_541, 5854).unwrap()
        );
    }
    print_work(&work);
}

// Exact historical rational identities, without a generated EquityResult.
#[test]
fn historical_utility_scaling_and_reversal_retain_exact_signed_rationals() {
    let mut work = work();
    let mapping = CanonicalMapping::new(deal("As", "Kh", "Qc", "Qd"), &mut work).unwrap();
    let reverse = CanonicalMapping::new(deal("Qc", "Qd", "As", "Kh"), &mut work).unwrap();
    let record =
        CanonicalOutcomeRecord::new(&mapping, ExactOutcomeCounts::new(975_909, 5854).unwrap())
            .unwrap();
    let original = record.for_mapping(&mapping).unwrap();
    let reversed = record.for_mapping(&reverse).unwrap();
    for (stack, reduced) in [
        (500, -7_667_750i128),
        (1000, -15_335_500),
        (1500, -23_003_250),
    ] {
        let cfg = config(stack, 50, 100);
        let u = original.called_utility(&cfg).unwrap();
        let r = reversed.called_utility(&cfg).unwrap();
        assert_eq!(u.config(), cfg);
        assert_eq!(u.numerator(), -245_368 * i128::from(stack));
        assert_eq!(u.denominator(), 1_712_304);
        assert_eq!(
            u.numerator() * 107_019,
            reduced * i128::from(u.denominator())
        );
        assert_eq!(r.numerator(), -u.numerator());
        assert_eq!(r.sb_chips(), -u.sb_chips());
        assert_eq!(r.sb_big_blinds(), -u.sb_big_blinds());
        let independent = reduced as f64 / 107_019.0;
        let bound = f64::EPSILON * (stack as f64 + 1.0);
        assert!((u.sb_chips() - independent).abs() <= bound);
        assert!((u.sb_big_blinds() - independent / 100.0).abs() <= bound / 100.0);
    }
    print_work(&work);
}

// Synthetic endpoint and fractional utilities probe all supported config scales.
#[test]
fn synthetic_utilities_cover_minimum_odd_and_maximum_configs_without_clamping() {
    let mut work = work();
    let mapping = CanonicalMapping::new(deal("Qc", "Qd", "As", "Kh"), &mut work).unwrap();
    for cfg in [
        config(3, 1, 2),
        config(101, 3, 7),
        config(500, 50, 100),
        config(1000, 50, 100),
        config(1500, 50, 100),
        config(MAX_STARTING_STACK, 1, 2),
        config(
            MAX_STARTING_STACK,
            MAX_STARTING_STACK - 2,
            MAX_STARTING_STACK - 1,
        ),
        config(
            MAX_STARTING_STACK - 7,
            MAX_STARTING_STACK - 9,
            MAX_STARTING_STACK - 8,
        ),
    ] {
        let stack = cfg.starting_stack();
        for (w, t, difference) in [
            (1_712_304, 0, 1_712_304i128),
            (0, 0, -1_712_304),
            (0, 1_712_304, 0),
            (856_000, 304, 0),
            (570_768, 0, -570_768),
            (1_712_303, 1, 1_712_303),
        ] {
            let record =
                CanonicalOutcomeRecord::new(&mapping, ExactOutcomeCounts::new(w, t).unwrap())
                    .unwrap();
            let u = record
                .for_mapping(&mapping)
                .unwrap()
                .called_utility(&cfg)
                .unwrap();
            assert_eq!(u.numerator(), i128::from(stack) * difference);
            assert_eq!(u.denominator(), 1_712_304);
            assert!(u.sb_chips().is_finite() && u.sb_big_blinds().is_finite());
            assert!(u.sb_chips().abs() <= stack as f64);
            assert_eq!(u.bb_chips(), -u.sb_chips());
            assert_eq!(u.bb_big_blinds(), -u.sb_big_blinds());
            if difference == 1_712_304 {
                assert_eq!(u.sb_chips(), stack as f64);
            }
            if difference == -1_712_304 {
                assert_eq!(u.sb_chips(), -(stack as f64));
            }
            if difference == 0 {
                assert_eq!(u.sb_chips(), 0.0);
            }
        }
    }
    // Independent -101/3 chips and configured seven-chip blind, not hard-coded100.
    let counts = ExactOutcomeCounts::new(570_768, 0).unwrap();
    let u = CanonicalOutcomeRecord::new(&mapping, counts)
        .unwrap()
        .for_mapping(&mapping)
        .unwrap()
        .called_utility(&config(101, 3, 7))
        .unwrap();
    assert!((u.sb_chips() + 101.0 / 3.0).abs() < 2e-14);
    assert!((u.sb_big_blinds() + 101.0 / 21.0).abs() < 3e-15);
    print_work(&work);
}

// A self-reversing class preserves explicitly supplied nonzero T at every stack.
#[test]
fn symmetric_synthetic_record_has_zero_utility_without_inventing_ties() {
    let mut work = work();
    let mapping = CanonicalMapping::new(deal("As", "Kh", "Ah", "Ks"), &mut work).unwrap();
    let record =
        CanonicalOutcomeRecord::new(&mapping, ExactOutcomeCounts::new(856_000, 304).unwrap())
            .unwrap();
    let requested = record.for_mapping(&mapping).unwrap();
    for cfg in [
        config(3, 1, 2),
        config(101, 3, 7),
        config(MAX_STARTING_STACK, 50, 100),
    ] {
        let u = requested.called_utility(&cfg).unwrap();
        assert_eq!(requested.counts().ties(), 304);
        assert_eq!(u.numerator(), 0);
        assert_eq!(u.sb_chips(), 0.0);
        assert_eq!(requested.equity().sb_numerator(), 1_712_304);
    }
    print_work(&work);
}
