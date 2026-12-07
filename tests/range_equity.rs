//! Ordinary bounded range fixtures and one explicitly ignored genuine integration.
//! No supervisor or process-launch integration.
use std::error::Error;
use study_poker_engine::cards::Card;
use study_poker_engine::combos::{Combo, all_combos};
use study_poker_engine::ranges::{NORMALIZATION_TOLERANCE, RangeEquityError, WeightedRange};

fn combo(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}

fn hero() -> Combo {
    combo("Ac", "Ad")
}

fn probability(entries: &[(Combo, f64)], hand: Combo) -> f64 {
    entries.iter().find(|(c, _)| *c == hand).unwrap().1
}

fn assert_probability(actual: f64, rational_expected: f64) {
    assert!((actual - rational_expected).abs() <= NORMALIZATION_TOLERANCE);
}

#[test]
fn blockers_are_removed_before_normalization_and_source_bits_are_unchanged() {
    let blocked = combo("Ac", "Kc");
    let aces = combo("Ah", "As");
    let kings = combo("Kd", "Ks");
    let range = WeightedRange::try_from_entries(&[
        (blocked, 5.0),
        (aces, 2.0),
        (kings, 3.0),
        (combo("2c", "3d"), -0.0),
    ])
    .unwrap();
    assert_eq!(
        probability(range.entries(), blocked).to_bits(),
        5.0_f64.to_bits()
    );
    assert_eq!(
        probability(range.entries(), aces).to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        probability(range.entries(), kings).to_bits(),
        3.0_f64.to_bits()
    );
    assert_eq!(
        probability(range.entries(), combo("2c", "3d")).to_bits(),
        (-0.0_f64).to_bits()
    );
    let before: Vec<_> = range
        .entries()
        .iter()
        .map(|(c, w)| (*c, w.to_bits()))
        .collect();
    let conditioned = range.conditioned_for(hero()).unwrap();
    assert_eq!(conditioned.hero(), hero());
    assert_eq!(conditioned.entries().len(), 2);
    assert_probability(probability(conditioned.entries(), aces), 2.0 / 5.0);
    assert_probability(probability(conditioned.entries(), kings), 3.0 / 5.0);
    assert_eq!(
        before,
        range
            .entries()
            .iter()
            .map(|(c, w)| (*c, w.to_bits()))
            .collect::<Vec<_>>()
    );
    let other = range.conditioned_for(combo("2h", "3s")).unwrap();
    assert_eq!(other.entries().len(), 3);
    assert_eq!(probability(other.entries(), blocked), 0.5);
}

#[test]
fn unnormalized_two_three_five_weights_have_rational_probabilities() {
    let hands = [combo("2c", "3d"), combo("4h", "5s"), combo("6c", "7d")];
    let range =
        WeightedRange::try_from_entries(&[(hands[0], 2.0), (hands[1], 3.0), (hands[2], 5.0)])
            .unwrap();
    let result = range.conditioned_for(hero()).unwrap();
    assert_eq!(
        result.entries(),
        &[(hands[0], 0.2), (hands[1], 0.3), (hands[2], 0.5)]
    );
}

#[test]
fn duplicate_identity_is_rejected_including_reversal_zero_and_blocked_rows() {
    for (a, b, weight) in [("2c", "3d", 1.0), ("2c", "3d", 0.0), ("Ac", "Kc", 2.0)] {
        let c = combo(a, b);
        assert_eq!(
            WeightedRange::try_from_entries(&[(c, 1.0), (combo(b, a), weight)]).unwrap_err(),
            RangeEquityError::DuplicateCombo { combo: c }
        );
    }
}

#[test]
fn invalid_source_weights_fail_even_when_the_hand_would_be_blocked() {
    for c in [combo("2c", "3d"), combo("Ac", "Kc")] {
        for weight in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            match WeightedRange::try_from_entries(&[(c, weight)]).unwrap_err() {
                RangeEquityError::InvalidWeight {
                    combo,
                    weight: observed,
                } => {
                    assert_eq!(combo, c);
                    assert_eq!(observed.to_bits(), weight.to_bits());
                }
                other => panic!("unexpected error: {other}"),
            }
        }
    }
}

#[test]
fn empty_and_zero_or_fully_blocked_ranges_return_typed_errors() {
    assert_eq!(
        WeightedRange::try_from_entries(&[]).unwrap_err(),
        RangeEquityError::EmptyRange
    );
    for entries in [
        vec![(combo("2c", "3d"), 0.0)],
        vec![(combo("Ac", "Kc"), 5.0)],
        vec![(combo("Ac", "Kc"), 5.0), (combo("2c", "3d"), 0.0)],
    ] {
        let range = WeightedRange::try_from_entries(&entries).unwrap();
        assert_eq!(
            range.conditioned_for(hero()).unwrap_err(),
            RangeEquityError::NoCompatiblePositiveWeight { hero: hero() }
        );
    }
}

#[test]
fn permutations_and_repeated_conditioning_are_bit_identical() {
    let mut entries = vec![
        (combo("6c", "7d"), 5.0),
        (combo("2c", "3d"), 2.0),
        (combo("4h", "5s"), 3.0),
    ];
    let expected = WeightedRange::try_from_entries(&entries).unwrap();
    let expected_prob = expected.conditioned_for(hero()).unwrap();
    for _ in 0..3 {
        for input in [entries.clone(), entries.iter().copied().rev().collect()] {
            let range = WeightedRange::try_from_entries(&input).unwrap();
            assert_eq!(range.entries(), expected.entries());
            for _ in 0..2 {
                let actual = range.conditioned_for(hero()).unwrap();
                assert_eq!(
                    actual
                        .entries()
                        .iter()
                        .map(|(c, w)| (*c, w.to_bits()))
                        .collect::<Vec<_>>(),
                    expected_prob
                        .entries()
                        .iter()
                        .map(|(c, w)| (*c, w.to_bits()))
                        .collect::<Vec<_>>()
                );
            }
        }
        entries.rotate_left(1);
    }
}

#[test]
fn validation_precedence_is_canonical_and_permutation_independent() {
    let low = combo("2c", "3d");
    let high = combo("Ah", "As");
    for entries in [
        vec![(high, -3.0), (low, -2.0)],
        vec![(low, -2.0), (high, -3.0)],
    ] {
        assert_eq!(
            WeightedRange::try_from_entries(&entries).unwrap_err(),
            RangeEquityError::InvalidWeight {
                combo: low,
                weight: -2.0
            }
        );
    }
    for entries in [
        vec![(high, -3.0), (low, 0.0), (low, 1.0)],
        vec![(low, 1.0), (high, -3.0), (low, 0.0)],
    ] {
        assert_eq!(
            WeightedRange::try_from_entries(&entries).unwrap_err(),
            RangeEquityError::DuplicateCombo { combo: low }
        );
    }
}

#[test]
fn scaling_handles_overflowing_raw_sums_tiny_weights_and_common_rescaling() {
    let a = combo("2c", "3d");
    let b = combo("4h", "5s");
    for weight in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
        let range = WeightedRange::try_from_entries(&[(a, weight), (b, weight)]).unwrap();
        assert_eq!(
            range.conditioned_for(hero()).unwrap().entries(),
            &[(a, 0.5), (b, 0.5)]
        );
    }
    let baseline = WeightedRange::try_from_entries(&[(a, 2.0), (b, 3.0)])
        .unwrap()
        .conditioned_for(hero())
        .unwrap();
    for scale in [1.0, 2_f64.powi(900), 2_f64.powi(-900)] {
        let range = WeightedRange::try_from_entries(&[(a, 2.0 * scale), (b, 3.0 * scale)]).unwrap();
        let p = range.conditioned_for(hero()).unwrap();
        assert_probability(probability(p.entries(), a), 2.0 / 5.0);
        assert_probability(probability(p.entries(), b), 3.0 / 5.0);
        assert_eq!(
            p.entries()
                .iter()
                .map(|(_, p)| p.to_bits())
                .collect::<Vec<_>>(),
            baseline
                .entries()
                .iter()
                .map(|(_, p)| p.to_bits())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn widely_separated_representable_probabilities_are_retained() {
    let a = combo("2c", "3d");
    let b = combo("4h", "5s");
    let tiny = 2_f64.powi(-1000);
    let range = WeightedRange::try_from_entries(&[(a, tiny), (b, 1.0)]).unwrap();
    assert_eq!(
        range.conditioned_for(hero()).unwrap().entries(),
        &[(a, tiny), (b, 1.0)]
    );
    // The largest SOURCE weight is blocked; it must not set the scale.
    let range = WeightedRange::try_from_entries(&[
        (combo("Ac", "Kc"), f64::MAX),
        (a, f64::from_bits(1)),
        (b, f64::from_bits(1)),
    ])
    .unwrap();
    assert_eq!(
        range.conditioned_for(hero()).unwrap().entries(),
        &[(a, 0.5), (b, 0.5)]
    );
}

#[test]
fn underflow_during_scaling_or_normalizing_is_rejected_without_losing_mass() {
    let a = combo("2c", "3d");
    let b = combo("4h", "5s");
    let c = combo("6c", "7d");
    for entries in [
        vec![(a, f64::from_bits(1)), (b, f64::MAX)],
        vec![(a, f64::from_bits(1)), (b, 1.0), (c, 1.0)],
    ] {
        let range = WeightedRange::try_from_entries(&entries).unwrap();
        assert_eq!(
            range.conditioned_for(hero()).unwrap_err(),
            RangeEquityError::WeightDynamicRangeUnsupported { combo: a }
        );
        assert_eq!(
            range
                .entries()
                .iter()
                .map(|(c, w)| (*c, w.to_bits()))
                .collect::<Vec<_>>(),
            entries
                .iter()
                .map(|(c, w)| (*c, w.to_bits()))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn complete_inventory_matches_independent_card_removal_counts() {
    // C(52,2)=1326; C(50,2)=1225; 2*50+1=101 containing Hero cards.
    let entries: Vec<_> = all_combos().map(|c| (c, 1.0)).collect();
    assert_eq!(entries.len(), 52 * 51 / 2);
    let range = WeightedRange::try_from_entries(&entries).unwrap();
    for h in [hero(), combo("2c", "3d"), combo("7h", "Ks")] {
        let result = range.conditioned_for(h).unwrap();
        assert_eq!(result.entries().len(), 50 * 49 / 2);
        assert_eq!(range.entries().len() - result.entries().len(), 2 * 50 + 1);
        for (villain, p) in result.entries() {
            assert!(villain.cards().iter().all(|c| !h.cards().contains(c)));
            assert_eq!(*p, 1.0 / 1225.0);
        }
        assert!(
            (result.entries().iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs()
                <= NORMALIZATION_TOLERANCE
        );
    }
}

#[test]
fn compensated_normalization_retains_small_contributions_in_a_large_inventory() {
    let entries: Vec<_> = all_combos()
        .filter(|c| c.compatible(hero()))
        .enumerate()
        .map(|(i, c)| (c, if i == 0 { 1.0 } else { 2_f64.powi(-54) }))
        .collect();
    let result = WeightedRange::try_from_entries(&entries)
        .unwrap()
        .conditioned_for(hero())
        .unwrap();
    // 1224 * 2^-54 = 306 * 2^-52; this total is exactly representable.
    let denominator = 1.0 + 306.0 * f64::EPSILON;
    assert_eq!(result.entries()[0].1, 1.0 / denominator);
    assert_eq!(result.entries()[1].1, 2_f64.powi(-54) / denominator);
}

#[test]
fn typed_error_display_is_descriptive_and_has_no_underlying_source() {
    let c = combo("2c", "3d");
    let cases = [
        (RangeEquityError::EmptyRange, "empty"),
        (RangeEquityError::DuplicateCombo { combo: c }, "duplicate"),
        (
            RangeEquityError::InvalidWeight {
                combo: c,
                weight: -2.0,
            },
            "-2",
        ),
        (
            RangeEquityError::NoCompatiblePositiveWeight { hero: hero() },
            "positive",
        ),
        (
            RangeEquityError::WeightDynamicRangeUnsupported { combo: c },
            "dynamic",
        ),
        (
            RangeEquityError::NumericalInvariantViolation { context: "sum" },
            "sum",
        ),
    ];
    for (error, fragment) in cases {
        assert!(error.to_string().contains(fragment), "{error}");
        assert!(error.source().is_none());
    }
}

#[test]
fn public_execution_preflight_rejects_whole_workload_without_board_evaluation() {
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};
    use study_poker_engine::ranges::{RangeEquityControl, RangeEvaluationError, range_equity};
    let cancelled = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(60);
    let one = WeightedRange::try_from_entries(&[(combo("2c", "3d"), 1.0)]).unwrap();
    let two =
        WeightedRange::try_from_entries(&[(combo("2c", "3d"), 1.0), (combo("4h", "5s"), 1.0)])
            .unwrap();
    let full = WeightedRange::try_from_entries(&all_combos().map(|c| (c, 1.0)).collect::<Vec<_>>())
        .unwrap();
    for (range, max, required) in [(&one, 0, 1), (&two, 1, 2), (&full, 1, 1225)] {
        let control = RangeEquityControl::new(&cancelled, deadline, max).unwrap();
        assert!(
            matches!(range_equity(hero(),range,&control),Err(RangeEvaluationError::MatchupBudgetExceeded{required:r,permitted:p}) if r==required && p==max)
        );
    }
    assert!(matches!(
        RangeEquityControl::new(&cancelled, deadline, usize::MAX),
        Err(RangeEvaluationError::UnapprovedRequestedMatchups {
            requested: usize::MAX,
            approved: 1
        })
    ));
}

#[test]
fn public_conditioning_failures_preserve_original_error_chain() {
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};
    use study_poker_engine::ranges::{RangeEquityControl, RangeEvaluationError, range_equity};
    let flag = AtomicBool::new(false);
    let control =
        RangeEquityControl::new(&flag, Instant::now() + Duration::from_secs(60), 1).unwrap();
    let blocked = WeightedRange::try_from_entries(&[(combo("Ac", "Kc"), 1.0)]).unwrap();
    let error = range_equity(hero(), &blocked, &control).unwrap_err();
    assert!(
        matches!(error,RangeEvaluationError::Conditioning(RangeEquityError::NoCompatiblePositiveWeight{hero:h}) if h==hero())
    );
    assert!(matches!(
        error.source().unwrap().downcast_ref::<RangeEquityError>(),
        Some(RangeEquityError::NoCompatiblePositiveWeight { .. })
    ));
    assert!(error.to_string().contains("conditioning"));
}

/// PE3-R2 preparation only: one public request, one exact matchup, no retries.
/// Genuine execution needs separate PE3-R3 owner authorization.
///
/// Independent expectation: docs/reviews/pe3-task5c2-full-oracle-result.md,
/// Candidate B, Hero As Kh versus Qc Qd, source
/// 759cb6850b6fa20ac5fe195feca5b3236f7417f5,
/// attempt c83e3eca68ca52432911624b1bd92d4f. No oracle is rerun here.
///
/// PROPOSED D01 mapping, NOT APPROVED: time from immediately before request
/// input construction/validation through return of the public range_equity call.
/// Includes card parsing, range/control construction, source validation, blocker
/// conditioning, exact evaluation, aggregation and result availability. Excludes
/// compilation, Cargo/test-process startup/exit, assertions, output and cleanup.
/// Historical D01 included calculation-child spawn, handshake and observed exit;
/// this in-process measurement is narrower and is not automatically equivalent.
/// The 20-second criterion remains pending an explicitly approved mapping; this
/// test reports only a proposed duration and does not assert D01 satisfaction.
///
/// Retain the historical 115-second cooperative budget (Task 5F1). Existing
/// public controls do not enforce hard termination, memory or output ceilings.
#[test]
#[ignore = "genuine full preflop equity: separate PE3-R3 owner execution authorization required"]
fn genuine_public_range_equity_matches_independent_candidate_b() {
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};
    use study_poker_engine::ranges::{RangeEquityControl, range_equity};

    // Preserved independent integer counts, oriented from As Kh's perspective.
    let wins = 730_541_u64;
    let losses = 975_909_u64;
    let ties = 5_854_u64;
    let boards = 1_712_304_u64;
    assert_eq!(wins + losses + ties, boards);
    let hero_twice = 2 * wins + ties;
    let villain_twice = 2 * losses + ties;
    assert_eq!(hero_twice, 1_466_936);
    assert_eq!(villain_twice, 1_957_672);
    assert_eq!(hero_twice + villain_twice, 2 * boards);
    // The sole conditioned opponent has mass one; the aggregate equals this
    // independent rational expectation, not a second production calculation.
    let expected_hero = hero_twice as f64 / (2 * boards) as f64;
    let expected_villain = villain_twice as f64 / (2 * boards) as f64;

    let cancelled = AtomicBool::new(false);
    let cooperative_budget = Duration::from_secs(115);
    let request_started = Instant::now();
    let deadline = request_started + cooperative_budget;
    let hero = combo("As", "Kh");
    let opponent = combo("Qc", "Qd");
    let blocked = combo("As", "Ac");
    let zero_weight = combo("2c", "3d");
    let range =
        WeightedRange::try_from_entries(&[(opponent, 3.0), (blocked, 10.0), (zero_weight, 0.0)])
            .expect("approved source range must validate");
    let control = RangeEquityControl::new(&cancelled, deadline, 1)
        .expect("one compatible positive opponent is the existing approved ceiling");
    let calculated = range_equity(hero, &range, &control);
    let request_finished = Instant::now();
    let request_duration = request_finished.duration_since(request_started);

    // Public success represents complete aggregation; failures cannot substitute
    // partial counts or a historical expected value for an actual API result.
    let result = calculated.expect("genuine public range request must complete successfully");
    assert!(
        request_finished < deadline,
        "request exceeded its 115-second cooperative budget: {request_duration:?}"
    );
    assert_eq!(range.entries().len(), 3);
    assert_eq!(probability(range.entries(), opponent), 3.0);
    assert_eq!(probability(range.entries(), blocked), 10.0);
    assert_eq!(probability(range.entries(), zero_weight), 0.0);
    let conditioned = range.conditioned_for(hero).unwrap();
    assert_eq!(conditioned.hero(), hero);
    assert_eq!(conditioned.entries(), &[(opponent, 1.0)]);
    assert_eq!(result.compatible_positive_count(), 1);
    assert_eq!(result.completed_exact_matchups(), 1);
    for equity in [result.hero_equity(), result.villain_equity()] {
        assert!(equity.is_finite() && (0.0..=1.0).contains(&equity));
    }
    assert_probability(result.hero_equity(), expected_hero);
    assert_probability(result.villain_equity(), expected_villain);
    assert_probability(result.hero_equity() + result.villain_equity(), 1.0);
    println!(
        "PE3_PUBLIC_RANGE_COMPLETE hero=As_Kh opponent=Qc_Qd compatible={} completed={} hero_equity={:.17} villain_equity={:.17} proposed_request_seconds={:.9} d01_mapping=UNAPPROVED",
        result.compatible_positive_count(),
        result.completed_exact_matchups(),
        result.hero_equity(),
        result.villain_equity(),
        request_duration.as_secs_f64()
    );
}
