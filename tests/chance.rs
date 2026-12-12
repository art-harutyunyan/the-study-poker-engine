use std::collections::HashSet;
use study_poker_engine::cards::Card;
use study_poker_engine::chance::*;
use study_poker_engine::combos::{Combo, HandClass, all_combos, combos_for_class};
use study_poker_engine::game::Position;

fn hand(a: &str, b: &str) -> Combo {
    Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
}
fn policy(role: PolicyRole, probability: impl Fn(Combo) -> f64) -> ActionPolicy {
    ActionPolicy::new(role, all_combos().map(|h| (h, probability(h)))).unwrap()
}

#[test]
fn aud02_checked_pairs_retain_both_components_and_scalar_compatibility() {
    for role in [PolicyRole::SmallBlindShove, PolicyRole::BigBlindCall] {
        for pair in [
            [0.1, 0.9],
            [0.2, 0.8],
            [1.0 / 6.0, 5.0 / 6.0],
            [0.5, 0.5],
            [0.0, 1.0],
            [1.0, 0.0],
            [1e-20, 1.0],
            [1.0, 1e-20],
            [f64::from_bits(1), 1.0],
            [1.0, f64::from_bits(1)],
        ] {
            let p = ActionPolicy::from_pairs(role, all_combos().map(|h| (h, pair))).unwrap();
            assert_eq!(p.role(), role);
            assert_eq!(p.paired_entries().count(), 1326);
            for (h, stored) in p.paired_entries() {
                assert_eq!(stored, pair);
                assert_eq!(p.probabilities(h), pair);
            }
        }
        let scalar = policy(role, |_| 0.9);
        for h in all_combos() {
            assert_eq!(scalar.probabilities(h), [1.0 - 0.9, 0.9]);
        }
        for bad in [
            [f64::NAN, 0.0],
            [0.0, f64::INFINITY],
            [-1e-20, 1.0],
            [1.0, 1.000000000000001],
            [0.2, 0.7],
            [0.0, 0.0],
        ] {
            assert!(ActionPolicy::from_pairs(role, all_combos().map(|h| (h, bad))).is_err());
        }
        let rows: Vec<_> = all_combos().map(|h| (h, [0.1, 0.9])).collect();
        assert!(matches!(
            ActionPolicy::from_pairs(role, rows[..1325].iter().copied()),
            Err(ChanceError::MissingCombinations { .. })
        ));
        let mut duplicate = rows.clone();
        duplicate[1] = duplicate[0];
        assert!(matches!(
            ActionPolicy::from_pairs(role, duplicate),
            Err(ChanceError::DuplicateCombination(_))
        ));
        let wrong = ActionPolicy::from_pairs(role, rows).unwrap();
        let own = all_combos().next().unwrap();
        if role == PolicyRole::SmallBlindShove {
            assert!(matches!(
                calling_distribution(own, &wrong),
                Err(ChanceError::WrongPolicyRole { .. })
            ));
        } else {
            assert!(matches!(
                conditional_shove_distribution(own, &wrong),
                Err(ChanceError::WrongPolicyRole { .. })
            ));
        }
    }
}
fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 1e-12, "{actual} != {expected}");
}
fn calls(own: Combo, p: &ActionPolicy) -> ConditionalDistribution {
    match calling_distribution(own, p).unwrap() {
        CallDistribution::Calls(d) => d,
        CallDistribution::NoCalls => panic!("expected calls"),
    }
}
fn shoves(own: Combo, p: &ActionPolicy) -> ConditionalDistribution {
    match conditional_shove_distribution(own, p).unwrap() {
        ShoveDistribution::Reached(d) => d,
        ShoveDistribution::UnreachableInformationSet => panic!("expected reach"),
    }
}
fn normalized(d: &ConditionalDistribution, own: Combo) {
    near(d.entries().iter().map(|(_, p)| p).sum(), 1.0);
    let mut seen = HashSet::new();
    let mut previous = None;
    for &(h, p) in d.entries() {
        assert!(own.compatible(h));
        assert!(seen.insert(h));
        assert!(p.is_finite() && p > 0.0 && p <= 1.0);
        let ids = h.cards().map(Card::id);
        if let Some(prior) = previous {
            assert!(prior < ids);
        }
        previous = Some(ids);
    }
    assert_eq!(d.probability(own), 0.0);
}

#[test]
fn uniform_law_and_bounded_enumeration_match_independent_counts() {
    assert_eq!(EXACT_COMBINATIONS, 52 * 51 / 2);
    assert_eq!(COMPATIBLE_OPPONENTS, 50 * 49 / 2);
    assert_eq!(ORDERED_DEALS, 1_624_350);
    assert_eq!(ORDERED_DEALS, 1326 * 1225);
    assert_eq!(all_combos().count(), 1326);
    near(1326.0 * marginal_probability(), 1.0);
    for own in [
        hand("As", "Kh"),
        hand("Qc", "Qd"),
        hand("2c", "3c"),
        hand("As", "Ks"),
    ] {
        let opponents: Vec<_> = compatible_opponents(own).collect();
        assert_eq!(opponents.len(), 1225);
        assert_eq!(all_combos().filter(|&v| !own.compatible(v)).count(), 101);
        assert_eq!(
            opponents.iter().copied().collect::<HashSet<_>>().len(),
            1225
        );
        let ids: Vec<_> = opponents.iter().map(|h| h.cards().map(Card::id)).collect();
        assert!(ids.windows(2).all(|w| w[0] < w[1]));
        let mut marginal = 0.0;
        let mut conditional = 0.0;
        for other in all_combos() {
            let compatible = own.cards().iter().all(|c| !other.cards().contains(c));
            assert_eq!(own.compatible(other), compatible);
            assert_eq!(joint_probability(own, other), joint_probability(other, own));
            assert_eq!(
                joint_probability(own, other),
                if compatible { 1.0 / 1624350.0 } else { 0.0 }
            );
            assert_eq!(
                conditional_probability(own, other),
                if compatible { 1.0 / 1225.0 } else { 0.0 }
            );
            marginal += joint_probability(own, other);
            conditional += conditional_probability(own, other);
        }
        near(marginal, 1.0 / 1326.0);
        near(conditional, 1.0);
    }
}

#[test]
fn ordered_deals_reject_overlap_and_preserve_canonical_position() {
    let sb = hand("As", "Kh");
    let bb = hand("Qc", "Qd");
    let deal = PrivateDeal::new(sb, bb).unwrap();
    assert_eq!(deal.hand(Position::SmallBlindButton), sb);
    assert_eq!(deal.hand(Position::BigBlind), bb);
    assert_ne!(deal, PrivateDeal::new(bb, sb).unwrap());
    assert_eq!(
        deal,
        PrivateDeal::new(hand("Kh", "As"), hand("Qd", "Qc")).unwrap()
    );
    assert_eq!(
        PrivateDeal::new(sb, hand("As", "Qd")),
        Err(ChanceError::OverlappingHands {
            card: Card::parse("As").unwrap()
        })
    );
}

#[test]
fn class_masses_count_exact_combos_and_actual_card_removal() {
    // As Kh: 3 choose 2 aces/kings, 4 choose 2 queens;
    // AK: 3*3=9, two surviving suited pairs, seven offsuit.
    // AQ: 3*4=12, three surviving suited pairs, nine offsuit.
    for (label, unconditional, ak, aks, aa) in [
        ("AA", 6, 3, 3, 1),
        ("KK", 6, 3, 3, 6),
        ("QQ", 6, 6, 6, 6),
        ("AKs", 4, 2, 3, 2),
        ("AKo", 12, 7, 6, 6),
        ("AQs", 4, 3, 3, 2),
        ("AQo", 12, 9, 9, 6),
    ] {
        let class = HandClass::parse(label).unwrap();
        assert_eq!(combos_for_class(class).count(), unconditional);
        near(
            unconditional as f64 * marginal_probability(),
            unconditional as f64 / 1326.0,
        );
        for (own, expected) in [
            (hand("As", "Kh"), ak),
            (hand("As", "Ks"), aks),
            (hand("As", "Ah"), aa),
        ] {
            let available: Vec<_> = compatible_opponents(own)
                .filter(|&h| HandClass::of(h) == class)
                .collect();
            assert_eq!(available.len(), expected, "{label} given {own:?}");
            near(
                available
                    .iter()
                    .map(|&h| conditional_probability(own, h))
                    .sum(),
                expected as f64 / 1225.0,
            );
        }
    }
    assert_ne!(6.0 / 1326.0, 1.0 / 169.0);
}

#[test]
fn complete_policy_preserves_every_identity_role_and_complement() {
    let mut rows: Vec<_> = all_combos()
        .enumerate()
        .map(|(i, h)| (h, i as f64 / 1325.0))
        .collect();
    rows.reverse();
    let p = ActionPolicy::new(PolicyRole::SmallBlindShove, rows.clone()).unwrap();
    assert_eq!(p.role(), PolicyRole::SmallBlindShove);
    for (h, v) in rows {
        assert_eq!(p.probability(h), v);
        near(p.fold_probability(h) + v, 1.0);
    }
    assert_eq!(
        p.entries().map(|(h, _)| h).collect::<Vec<_>>(),
        all_combos().collect::<Vec<_>>()
    );
    assert!(matches!(
        calling_distribution(hand("As", "Kh"), &p),
        Err(ChanceError::WrongPolicyRole { .. })
    ));
    let bb = policy(PolicyRole::BigBlindCall, |_| 0.25);
    assert!(matches!(
        conditional_shove_distribution(hand("As", "Kh"), &bb),
        Err(ChanceError::WrongPolicyRole { .. })
    ));
}

#[test]
fn policies_reject_missing_duplicate_and_every_invalid_scalar_before_blockers() {
    let own = hand("As", "Kh");
    let mut rows: Vec<_> = all_combos().map(|h| (h, 0.0)).collect();
    rows.pop();
    assert!(matches!(
        ActionPolicy::new(PolicyRole::BigBlindCall, rows),
        Err(ChanceError::MissingCombinations { .. })
    ));
    let mut rows: Vec<_> = all_combos().map(|h| (h, 0.0)).collect();
    rows[1] = rows[0];
    assert!(matches!(
        ActionPolicy::new(PolicyRole::BigBlindCall, rows),
        Err(ChanceError::DuplicateCombination(_))
    ));
    for invalid in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1e-15,
        1.0 + 1e-15,
        -0.1,
        1.1,
    ] {
        let rows = all_combos().map(|h| (h, if h == own { invalid } else { 0.0 }));
        assert!(matches!(
            ActionPolicy::new(PolicyRole::BigBlindCall, rows),
            Err(ChanceError::InvalidProbability { .. })
        ));
    }
}

#[test]
fn calling_zero_full_and_constant_policies_have_independent_mass() {
    let own = hand("As", "Kh");
    assert_eq!(
        calling_distribution(own, &policy(PolicyRole::BigBlindCall, |_| 0.0)),
        Ok(CallDistribution::NoCalls)
    );
    for weight in [1.0, 0.25] {
        let d = calls(own, &policy(PolicyRole::BigBlindCall, |_| weight));
        assert_eq!(d.reach(), weight);
        assert_eq!(d.entries().len(), 1225);
        for &(_, p) in d.entries() {
            near(p, 1.0 / 1225.0);
        }
        normalized(&d, own);
    }
}

#[test]
fn ace_only_calls_change_with_blockers() {
    let aa = HandClass::parse("AA").unwrap();
    let p = policy(PolicyRole::BigBlindCall, |h| {
        if HandClass::of(h) == aa { 1.0 } else { 0.0 }
    });
    for (own, n) in [(hand("As", "Kh"), 3), (hand("Qc", "Qd"), 6)] {
        let d = calls(own, &p);
        near(d.reach(), n as f64 / 1225.0);
        assert_eq!(d.entries().len(), n);
        for &(h, p) in d.entries() {
            assert_eq!(HandClass::of(h), aa);
            near(p, 1.0 / n as f64);
        }
        normalized(&d, own);
    }
}

#[test]
fn nonuniform_call_and_shove_distributions_exclude_blocked_and_zero_weights() {
    let own = hand("As", "Kh");
    let a = hand("Qc", "Qd");
    let b = hand("Jc", "Jd");
    let zero = hand("Tc", "Td");
    let blocked = hand("As", "Ah");
    for role in [PolicyRole::BigBlindCall, PolicyRole::SmallBlindShove] {
        let p = policy(role, |h| {
            if h == a || h == blocked {
                1.0
            } else if h == b {
                0.5
            } else {
                0.0
            }
        });
        let d = if role == PolicyRole::BigBlindCall {
            calls(own, &p)
        } else {
            shoves(own, &p)
        };
        near(d.reach(), 3.0 / (2.0 * 1225.0));
        assert_eq!(d.entries().len(), 2);
        near(d.probability(a), 2.0 / 3.0);
        near(d.probability(b), 1.0 / 3.0);
        assert_eq!(d.probability(blocked), 0.0);
        assert_eq!(d.probability(zero), 0.0);
        normalized(&d, own);
    }
}

#[test]
fn shove_zero_full_mixed_and_blocked_only_reach_are_distinct() {
    let own = hand("Qc", "Qd");
    for blocked_only in [false, true] {
        let p = policy(PolicyRole::SmallBlindShove, |h| {
            if blocked_only && !h.compatible(own) {
                1.0
            } else {
                0.0
            }
        });
        assert_eq!(
            conditional_shove_distribution(own, &p),
            Ok(ShoveDistribution::UnreachableInformationSet)
        );
    }
    for weight in [1.0, 0.4] {
        let d = shoves(own, &policy(PolicyRole::SmallBlindShove, |_| weight));
        near(d.reach(), weight);
        assert_eq!(d.entries().len(), 1225);
        normalized(&d, own);
        for &(_, p) in d.entries() {
            near(p, 1.0 / 1225.0);
        }
    }
}

#[test]
fn tiny_positive_reach_is_not_structural_zero() {
    let own = hand("As", "Kh");
    let a = hand("Qc", "Qd");
    let b = hand("Jc", "Jd");
    for role in [PolicyRole::SmallBlindShove, PolicyRole::BigBlindCall] {
        for weight in [1e-15, 1e-200, f64::MIN_POSITIVE] {
            let p = policy(role, |h| if h == a || h == b { weight } else { 0.0 });
            let d = if role == PolicyRole::BigBlindCall {
                calls(own, &p)
            } else {
                shoves(own, &p)
            };
            assert!(d.reach() > 0.0);
            near(d.reach() / (weight * 2.0 / 1225.0), 1.0);
            assert_eq!(d.probability(a), 0.5);
            assert_eq!(d.probability(b), 0.5);
        }
        // A single weight below tau_p still has positive representable reach.
        let p = policy(role, |h| if h == a { 1e-15 } else { 0.0 });
        let d = if role == PolicyRole::BigBlindCall {
            calls(own, &p)
        } else {
            shoves(own, &p)
        };
        assert!(d.reach() > 0.0);
        assert_eq!(d.probability(a), 1.0);
    }
}

#[test]
fn uniform_subnormal_weights_preserve_reach_but_unrepresentable_reach_fails() {
    let own = hand("As", "Kh");
    let a = hand("Qc", "Qd");
    let tiny = f64::from_bits(1);
    for role in [PolicyRole::SmallBlindShove, PolicyRole::BigBlindCall] {
        let p = policy(role, |_| tiny);
        let d = if role == PolicyRole::BigBlindCall {
            calls(own, &p)
        } else {
            shoves(own, &p)
        };
        assert_eq!(d.reach(), tiny);
        normalized(&d, own);
        let p = policy(role, |h| if h == a { tiny } else { 0.0 });
        if role == PolicyRole::BigBlindCall {
            assert!(matches!(
                calling_distribution(own, &p),
                Err(ChanceError::NumericalDynamicRangeUnsupported(_))
            ));
        } else {
            assert!(matches!(
                conditional_shove_distribution(own, &p),
                Err(ChanceError::NumericalDynamicRangeUnsupported(_))
            ));
        }
    }
}

#[test]
fn representable_mixed_tails_survive_and_unrepresentable_posterior_fails() {
    let own = hand("As", "Kh");
    let a = hand("Qc", "Qd");
    let b = hand("Jc", "Jd");
    let c = hand("Tc", "Td");
    for role in [PolicyRole::SmallBlindShove, PolicyRole::BigBlindCall] {
        let p = policy(role, |h| {
            if h == a {
                1.0
            } else if h == b {
                1e-200
            } else {
                0.0
            }
        });
        let d = if role == PolicyRole::BigBlindCall {
            calls(own, &p)
        } else {
            shoves(own, &p)
        };
        assert!(d.probability(b) > 0.0);
        near(d.probability(b) / 1e-200, 1.0);
        normalized(&d, own);
        // Three unit weights make min-subnormal/3 round to zero in posterior.
        let p = policy(role, |h| {
            if h == a || h == b || h == c {
                1.0
            } else if h == hand("9c", "9d") {
                f64::from_bits(1)
            } else {
                0.0
            }
        });
        if role == PolicyRole::BigBlindCall {
            assert!(matches!(
                calling_distribution(own, &p),
                Err(ChanceError::NumericalDynamicRangeUnsupported(_))
            ));
        } else {
            assert!(matches!(
                conditional_shove_distribution(own, &p),
                Err(ChanceError::NumericalDynamicRangeUnsupported(_))
            ));
        }
    }
}

#[test]
fn compensated_reduction_retains_many_small_positive_weights() {
    let own = hand("As", "Kh");
    let first = hand("2c", "2d");
    let tiny = 2.0_f64.powi(-54);
    // One unit plus 1224 exact binary weights: 1 + 306*2^-52.
    let exact_sum = 1.0 + 1224.0 * tiny;
    let p = policy(PolicyRole::BigBlindCall, |h| {
        if h == first { 1.0 } else { tiny }
    });
    let d = calls(own, &p);
    assert_eq!(d.reach(), exact_sum / 1225.0);
    assert_eq!(d.probability(first), 1.0 / exact_sum);
    assert!(d.reach() > 1.0 / 1225.0);
    normalized(&d, own);
    let blocked = policy(PolicyRole::BigBlindCall, |h| {
        if h.compatible(own) { 0.0 } else { 1.0 }
    });
    assert_eq!(
        calling_distribution(own, &blocked),
        Ok(CallDistribution::NoCalls)
    );
}
