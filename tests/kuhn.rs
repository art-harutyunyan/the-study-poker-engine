use study_poker_engine::cfr::BinaryStrategy;
use study_poker_engine::cfr::{AverageAccumulator, CounterfactualEvaluation};
use study_poker_engine::kuhn::Action::*;
use study_poker_engine::kuhn::History::*;
use study_poker_engine::kuhn::Player::*;
use study_poker_engine::kuhn::Rank::*;
use study_poker_engine::kuhn::*;

fn near(a: f64, b: f64, budget: f64) {
    assert!(
        a.is_finite() && (a - b).abs() <= budget,
        "actual={a:e}, reference={b:e}, budget={budget:e}"
    );
}

fn profile(primary: [f64; 12]) -> Profile {
    Profile::new(
        information_sets()
            .into_iter()
            .zip(primary.map(|p| BinaryStrategy::new([1.0 - p, p]).unwrap())),
    )
    .unwrap()
}

// Approved before learned-profile BR measurements; Kuhn utility/initial hand.
const AUD03_VALUE_ERROR: f64 = 1e-10;
const AUD03_GAIN_ERROR: f64 = 3.0 * AUD03_VALUE_ERROR;
const AUD03_NASH_ERROR: f64 = 7.0 * AUD03_VALUE_ERROR;
const AUD03_EXPLOIT_ERROR: f64 = 4.0 * AUD03_VALUE_ERROR;

#[derive(Debug)]
struct PureResponse {
    profile: Profile,
    mask: u8,
    value: f64,
    candidate_values: [f64; 64],
}
#[derive(Debug)]
struct KuhnQuality {
    baseline: [f64; 2],
    responses: [PureResponse; 2],
    gains: [f64; 2],
    nash_conv: f64,
    exploitability: f64,
    evaluations: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QualityAssessment {
    Pass,
    Miss,
    Inconclusive,
}

fn quality_assessment(gains: [f64; 2], exploitability: f64) -> QualityAssessment {
    let intervals = [
        (gains[0], AUD03_GAIN_ERROR, 0.02),
        (gains[1], AUD03_GAIN_ERROR, 0.02),
        (exploitability, AUD03_EXPLOIT_ERROR, 0.01),
    ];
    // At |value|<=4, eight EPSILON is an outward pad covering both rounded
    // interval additions. It never makes a threshold comparison more permissive.
    let pad = 8.0 * f64::EPSILON;
    assert!(
        intervals
            .iter()
            .all(|&(v, _, _)| v.is_finite() && v.abs() <= 4.0)
    );
    if intervals.iter().any(|&(v, e, bound)| v - e - pad > bound) {
        QualityAssessment::Miss
    } else if intervals.iter().all(|&(v, e, bound)| v + e + pad <= bound) {
        QualityAssessment::Pass
    } else {
        QualityAssessment::Inconclusive
    }
}

#[test]
fn aud03_quality_gate_uses_upper_bounds_and_distinguishes_uncertain_results() {
    assert_eq!(quality_assessment([0.0; 2], 0.0), QualityAssessment::Pass);
    assert_eq!(
        quality_assessment([0.02, 0.0], 0.0),
        QualityAssessment::Inconclusive
    );
    assert_eq!(
        quality_assessment([0.0; 2], 0.01),
        QualityAssessment::Inconclusive
    );
    assert_eq!(
        quality_assessment([0.02 - 4e-10, 0.0], 0.01 - 5e-10),
        QualityAssessment::Pass
    );
    assert_eq!(
        quality_assessment([0.02 + 4e-10, 0.0], 0.0),
        QualityAssessment::Miss
    );
    assert_eq!(
        quality_assessment([0.0; 2], 0.01 + 5e-10),
        QualityAssessment::Miss
    );
}

fn response_keys(player: Player) -> [InformationSet; 6] {
    let histories = if player == One { [Empty, Kb] } else { [K, B] };
    std::array::from_fn(|i| {
        InformationSet::new(player, [Jack, Queen, King][i % 3], histories[i / 3]).unwrap()
    })
}

fn checked_terminal_value(profile: &Profile, evaluations: &mut usize) -> [f64; 2] {
    *evaluations += 1;
    let values = evaluate_profile(profile).unwrap().players();
    assert!(values.iter().all(|v| v.is_finite()));
    assert_eq!(values[0] + values[1], 0.0);
    values
}

fn independent_response(
    original: &Profile,
    player: Player,
    evaluations: &mut usize,
) -> PureResponse {
    let keys = response_keys(player);
    let player_index = usize::from(player == Two);
    let mut seen = [false; 64];
    let mut candidate_values = [0.0; 64];
    let mut best: Option<(Profile, u8, f64)> = None;
    for mask in 0_u8..64 {
        let candidate = Profile::new(information_sets().into_iter().map(|key| {
            let strategy = match keys.iter().position(|&own| own == key) {
                Some(bit) => {
                    let action = f64::from((mask >> bit) & 1);
                    BinaryStrategy::new([1.0 - action, action]).unwrap()
                }
                None => original.strategy(key), // Copy the actual pair, never reconstruct it.
            };
            (key, strategy)
        }))
        .unwrap();
        let mut actual_mask = 0_u8;
        for key in information_sets() {
            if key.actor() != player {
                assert_eq!(candidate.strategy(key), original.strategy(key));
                assert!(!keys.contains(&key));
            } else {
                let bit = keys.iter().position(|&own| own == key).unwrap();
                assert_eq!(key.legal_actions().len(), 2);
                let pair = candidate.strategy(key).probabilities();
                assert!(pair == [1.0, 0.0] || pair == [0.0, 1.0]);
                if pair[1] == 1.0 {
                    actual_mask |= 1 << bit;
                }
            }
        }
        assert_eq!(actual_mask, mask);
        assert!(!seen[usize::from(actual_mask)]);
        seen[usize::from(actual_mask)] = true;
        let value = checked_terminal_value(&candidate, evaluations)[player_index];
        candidate_values[usize::from(mask)] = value;
        // Strict computed comparison: keep the first mask only on EXACT ties.
        if best.as_ref().is_none_or(|(_, _, old)| value > *old) {
            best = Some((candidate, mask, value));
        }
    }
    assert!(seen.into_iter().all(|visited| visited));
    let (profile, mask, value) = best.unwrap();
    assert!(candidate_values.iter().all(|&v| v <= value));
    assert_eq!(
        candidate_values.iter().position(|&v| v == value),
        Some(usize::from(mask))
    );
    let response = PureResponse {
        profile,
        mask,
        value,
        candidate_values,
    };
    assert_eq!(
        checked_terminal_value(&response.profile, evaluations)[player_index],
        response.value
    );
    response
}

fn independent_quality(original: &Profile) -> KuhnQuality {
    let before = *original;
    for key in information_sets() {
        let p = original.strategy(key).probabilities();
        assert!(p.iter().all(|x| x.is_finite() && (0.0..=1.0).contains(x)));
        near(p[0] + p[1], 1.0, 1e-12);
    }
    let mut evaluations = 0;
    let baseline = checked_terminal_value(original, &mut evaluations);
    let responses =
        [One, Two].map(|player| independent_response(original, player, &mut evaluations));
    let gains = std::array::from_fn(|i| responses[i].value - baseline[i]);
    assert!(gains.iter().all(|&g| g >= -AUD03_GAIN_ERROR));
    let nash_conv = gains[0] + gains[1];
    let exploitability = nash_conv / 2.0;
    assert_eq!(*original, before);
    assert_eq!(evaluations, 131); // 1 baseline +2*(64 candidates +1 readback).
    KuhnQuality {
        baseline,
        responses,
        gains,
        nash_conv,
        exploitability,
        evaluations,
    }
}

#[test]
fn aud03_equilibrium_has_no_material_legal_unilateral_improvement() {
    // ADR-0006 alpha=1/6 family, canonical groups Empty/K/B/Kb, ranks J/Q/K.
    let p = profile([
        1.0 / 6.0,
        0.0,
        0.5,
        1.0 / 3.0,
        0.0,
        1.0,
        0.0,
        1.0 / 3.0,
        1.0,
        0.0,
        0.5,
        1.0,
    ]);
    let q = independent_quality(&p);
    for (i, expected) in [-1.0 / 18.0, 1.0 / 18.0].into_iter().enumerate() {
        near(q.baseline[i], expected, AUD03_VALUE_ERROR);
        near(q.responses[i].value, expected, AUD03_VALUE_ERROR);
        near(q.gains[i], 0.0, AUD03_GAIN_ERROR);
    }
    near(q.nash_conv, 0.0, AUD03_NASH_ERROR);
    near(q.exploitability, 0.0, AUD03_EXPLOIT_ERROR);
    assert_eq!(
        quality_assessment(q.gains, q.exploitability),
        QualityAssessment::Pass
    );
    assert_eq!(q.evaluations, 131);
    println!(
        "AUD03 equilibrium: baseline={:?}, BR={:?}, gains={:?}, NashConv={}, exploitability={}, evaluations={}",
        q.baseline,
        q.responses.each_ref().map(|r| r.value),
        q.gains,
        q.nash_conv,
        q.exploitability,
        q.evaluations
    );
}

#[test]
fn aud03_value_matching_counterexample_is_exploitable_at_legal_information_sets() {
    // Complete profile: P1 always Check/Fold; P2 bets1/18 after Check,
    // and folds facing an opening Bet (unreachable against this original P1).
    let p = profile([
        0.0,
        0.0,
        0.0,
        1.0 / 18.0,
        1.0 / 18.0,
        1.0 / 18.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
    ]);
    let q = independent_quality(&p);
    near(q.baseline[0], -1.0 / 18.0, AUD03_VALUE_ERROR);
    assert!((q.baseline[0] + 1.0 / 18.0).abs() <= 0.01);
    // P1 bets with J/Q and checks/calls with K: conditional King value19/18,
    // so BR1=(1+1+19/18)/3=55/54, not merely the always-bet value1.
    near(q.responses[0].value, 55.0 / 54.0, AUD03_VALUE_ERROR);
    assert_eq!(q.responses[0].mask, 35);
    near(q.responses[1].value, 1.0, AUD03_VALUE_ERROR);
    near(q.gains[0], 29.0 / 27.0, AUD03_GAIN_ERROR);
    near(q.gains[1], 17.0 / 18.0, AUD03_GAIN_ERROR);
    near(q.nash_conv, 109.0 / 54.0, AUD03_NASH_ERROR);
    near(q.exploitability, 109.0 / 108.0, AUD03_EXPLOIT_ERROR);
    assert_eq!(
        quality_assessment(q.gains, q.exploitability),
        QualityAssessment::Miss
    );
    // P2's three opening-bet response bits are unreachable: all eight
    // extensions of each after-Check policy must have exactly the same value.
    let response = &q.responses[1];
    for mask in 0..64 {
        assert_eq!(
            response.candidate_values[mask],
            response.candidate_values[mask & 7]
        );
    }
    // King wins1 by either Check or Bet; the lowest tied mask checks King.
    assert_eq!(response.candidate_values[3], response.candidate_values[7]);
    assert_eq!(response.mask, 3); // Bet J/Q, Check K; unreachable B rows Fold.
    assert_eq!(q.evaluations, 131);
    println!(
        "AUD03 counterexample: baseline={:?}, BR={:?}, gains={:?}, NashConv={}, exploitability={}, evaluations={}",
        q.baseline,
        q.responses.each_ref().map(|r| r.value),
        q.gains,
        q.nash_conv,
        q.exploitability,
        q.evaluations
    );
}

#[test]
fn aud03_uniform_matches_independent_both_player_response_values() {
    // Own-rank conditional optima P1=[-1/2,1/2,3/2], P2=[-3/4,1/4,7/4].
    let q = independent_quality(&Profile::uniform());
    near(q.baseline[0], 1.0 / 8.0, AUD03_VALUE_ERROR);
    near(q.baseline[1], -1.0 / 8.0, AUD03_VALUE_ERROR);
    near(q.responses[0].value, 1.0 / 2.0, AUD03_VALUE_ERROR);
    near(q.responses[1].value, 5.0 / 12.0, AUD03_VALUE_ERROR);
    near(q.gains[0], 3.0 / 8.0, AUD03_GAIN_ERROR);
    near(q.gains[1], 13.0 / 24.0, AUD03_GAIN_ERROR);
    near(q.nash_conv, 11.0 / 12.0, AUD03_NASH_ERROR);
    near(q.exploitability, 11.0 / 24.0, AUD03_EXPLOIT_ERROR);
    assert_eq!(
        quality_assessment(q.gains, q.exploitability),
        QualityAssessment::Miss
    );
    assert_eq!(q.evaluations, 131);
    println!(
        "AUD03 uniform: baseline={:?}, BR={:?}, gains={:?}, NashConv={}, exploitability={}, evaluations={}",
        q.baseline,
        q.responses.each_ref().map(|r| r.value),
        q.gains,
        q.nash_conv,
        q.exploitability,
        q.evaluations
    );
}

#[test]
fn exact_chance_and_twelve_legitimate_information_sets() {
    let expected = [
        [Jack, Queen],
        [Jack, King],
        [Queen, Jack],
        [Queen, King],
        [King, Jack],
        [King, Queen],
    ];
    assert_eq!(deals().map(Deal::ranks), expected);
    assert!(
        (deals().iter().map(|d| d.probability()).sum::<f64>() - 1.0).abs() <= 6.0 * f64::EPSILON
    );
    for rank in [Jack, Queen, King] {
        assert_eq!(Deal::new(rank, rank), Err(KuhnError::DuplicateCard));
    }
    let keys = information_sets();
    for (group, (actor, history)) in [(One, Empty), (Two, K), (Two, B), (One, Kb)]
        .into_iter()
        .enumerate()
    {
        for (r, rank) in [Jack, Queen, King].into_iter().enumerate() {
            assert_eq!(
                keys[3 * group + r],
                InformationSet::new(actor, rank, history).unwrap()
            );
            assert_eq!(
                InformationSet::new(if actor == One { Two } else { One }, rank, history),
                Err(KuhnError::InvalidInformationSet)
            );
        }
    }
    for terminal in [Kk, Bf, Bc, Kbf, Kbc] {
        assert_eq!(
            InformationSet::new(One, Jack, terminal),
            Err(KuhnError::InvalidInformationSet)
        );
    }
}

#[test]
fn literal_complete_tree_and_every_illegal_transition() {
    for (history, actor, successors) in [
        (Empty, One, [(Check, K), (Bet, B)]),
        (K, Two, [(Check, Kk), (Bet, Kb)]),
        (B, Two, [(Fold, Bf), (Call, Bc)]),
        (Kb, One, [(Fold, Kbf), (Call, Kbc)]),
    ] {
        assert_eq!(history.actor(), Some(actor));
        assert_eq!(history.legal_actions(), successors.map(|v| v.0));
        for action in [Check, Bet, Fold, Call] {
            if let Some((_, next)) = successors.iter().find(|v| v.0 == action) {
                assert_eq!(history.successor(action).unwrap(), *next);
            } else {
                assert_eq!(history.successor(action), Err(KuhnError::IllegalAction));
            }
        }
    }
    for h in [Kk, Bf, Bc, Kbf, Kbc] {
        assert_eq!(h.actor(), None);
        assert!(h.legal_actions().is_empty());
        for action in [Check, Bet, Fold, Call] {
            assert_eq!(h.successor(action), Err(KuhnError::IllegalAction));
        }
    }
}

#[test]
fn all_thirty_terminal_accounts_and_hidden_opponent_noninterference() {
    // Independently authored terminal transfer table, NOT traversal output.
    let paths: [(&[Action], History, [i8; 2], i8); 5] = [
        (&[Check, Check], Kk, [1, 1], 2),
        (&[Bet, Fold], Bf, [2, 1], 3),
        (&[Bet, Call], Bc, [2, 2], 4),
        (&[Check, Bet, Fold], Kbf, [1, 2], 3),
        (&[Check, Bet, Call], Kbc, [2, 2], 4),
    ];
    let signs = [-1, -1, 1, -1, 1, 1];
    for (deal, d) in deals().into_iter().zip(signs) {
        let initial = State::new(deal);
        assert_eq!(initial.contributions(), [1, 1]);
        assert_eq!(initial.pot(), 2);
        assert_eq!(initial.utilities(), None);
        for (actions, h, contributions, pot) in paths {
            let mut state = initial;
            for action in actions {
                let before = state;
                state = state.apply(*action).unwrap();
                assert_eq!(before.apply(*action).unwrap(), state);
            }
            assert_eq!(state.history(), h);
            assert_eq!(state.contributions(), contributions);
            assert_eq!(state.pot(), pot);
            let p1 = match h {
                Kk => d,
                Bf => 1,
                Kbf => -1,
                Bc | Kbc => 2 * d,
                _ => unreachable!(),
            };
            let utility = state.utilities().unwrap();
            assert_eq!(utility, [p1, -p1]);
            assert_eq!(utility.iter().sum::<i8>(), 0);
            let awards = state.awards().unwrap();
            assert_eq!(awards.iter().sum::<i8>(), pot);
            assert_eq!(
                [awards[0] - contributions[0], awards[1] - contributions[1]],
                utility
            );
            assert_eq!(state.observation(), Err(KuhnError::TerminalObservation));
            for a in [Check, Bet, Fold, Call] {
                assert_eq!(state.apply(a), Err(KuhnError::IllegalAction));
            }
        }
    }
    for (actor, history, path) in [
        (One, Empty, &[][..]),
        (Two, K, &[Check][..]),
        (Two, B, &[Bet][..]),
        (One, Kb, &[Check, Bet][..]),
    ] {
        for own in [Jack, Queen, King] {
            let observations: Vec<_> = deals()
                .into_iter()
                .filter(|d| d.ranks()[if actor == One { 0 } else { 1 }] == own)
                .map(|d| {
                    path.iter()
                        .try_fold(State::new(d), |s, a| s.apply(*a))
                        .unwrap()
                        .observation()
                        .unwrap()
                })
                .collect();
            assert_eq!(observations.len(), 2);
            assert_eq!(observations[0], observations[1]);
            assert_eq!(
                observations[0].information_set(),
                InformationSet::new(actor, own, history).unwrap()
            );
        }
    }
}

#[test]
fn complete_profiles_reject_missing_and_duplicate_keys_and_preserve_lookup() {
    let entries: Vec<_> = information_sets()
        .into_iter()
        .map(|k| (k, BinaryStrategy::uniform()))
        .collect();
    assert_eq!(
        Profile::new(entries[..11].iter().copied()),
        Err(KuhnError::IncompleteProfile)
    );
    let mut duplicate = entries.clone();
    duplicate[11] = duplicate[0];
    assert_eq!(
        Profile::new(duplicate),
        Err(KuhnError::DuplicateInformationSet)
    );
    let mut extra = entries.clone();
    extra.push(entries[0]);
    assert_eq!(Profile::new(extra), Err(KuhnError::DuplicateInformationSet));
    let canonical = Profile::new(entries.iter().copied()).unwrap();
    assert_eq!(canonical, Profile::new(entries.into_iter().rev()).unwrap());
    for key in information_sets() {
        assert_eq!(canonical.strategy(key), BinaryStrategy::uniform());
    }
}

#[test]
fn direct_terminal_algebra_matches_equilibrium_family_per_deal_and_values() {
    // Primary action is Bet or Call; production profile stores [Check/Fold, Bet/Call].
    for alpha in [0.0, 1.0 / 6.0, 1.0 / 3.0] {
        let p = profile([
            alpha,
            0.0,
            3.0 * alpha,
            1.0 / 3.0,
            0.0,
            1.0,
            0.0,
            1.0 / 3.0,
            1.0,
            0.0,
            alpha + 1.0 / 3.0,
            1.0,
        ]);
        let value = evaluate_profile(&p).unwrap();
        let expected = [
            -1.0 + alpha,
            -1.0 - alpha,
            2.0 / 3.0 + alpha,
            -4.0 / 3.0 - alpha,
            4.0 / 3.0 - alpha,
            1.0 + alpha,
        ];
        // Five terminal products (<=5 factors), summation and input conversion:
        // conservative gamma_64 * 2 chip local bound; no HU fixture budget.
        let u = f64::EPSILON / 2.0;
        let budget = 64.0 * u / (1.0 - 64.0 * u) * 2.0;
        for (actual, reference) in value.per_deal().into_iter().zip(expected) {
            near(actual, reference, budget);
        }
        near(value.players()[0], -1.0 / 18.0, budget);
        near(value.players()[1], 1.0 / 18.0, budget);
        assert_eq!(value.players()[0] + value.players()[1], 0.0);
    }
    // All checks: each ordered deal pays +/-1, average 0.
    let checked = profile([0.0; 12]);
    assert_eq!(
        evaluate_profile(&checked).unwrap().per_deal(),
        [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0]
    );
    assert_eq!(evaluate_profile(&checked).unwrap().players(), [0.0, 0.0]);
    // Opening bets, all responses fold: P1 wins one, including at zero continuation reach.
    let folded = profile([1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(evaluate_profile(&folded).unwrap().per_deal(), [1.0; 6]);
    near(
        evaluate_profile(&folded).unwrap().players()[0],
        1.0,
        6.0 * f64::EPSILON,
    );
}

#[test]
fn direct_evaluator_rejects_lost_positive_products_with_original_typed_cause() {
    let tiny = study_poker_engine::cfr::regret_match([f64::from_bits(1), 1.0]).unwrap();
    let entries = information_sets().into_iter().enumerate().map(|(i, key)| {
        (
            key,
            if i == 0 {
                tiny
            } else {
                BinaryStrategy::uniform()
            },
        )
    });
    let p = Profile::new(entries).unwrap();
    let error = evaluate_profile(&p).unwrap_err();
    assert_eq!(
        error,
        KuhnError::Numerical(study_poker_engine::cfr::CfrError::NumericalDynamicRangeUnsupported)
    );
    assert!(std::error::Error::source(&error).is_some());
    assert!(std::error::Error::source(&KuhnError::IllegalAction).is_none());
}

// Units /24, independently derived from terminal algebra and two hidden ranks.
// Canonical groups: P1 empty, P2 k, P2 b, P1 kb; ranks J,Q,K.
const FIRST_Q24: [[f64; 2]; 12] = [
    [-10.0, -4.0],
    [-2.0, 4.0],
    [6.0, 12.0],
    [-4.0, -2.0],
    [0.0, 2.0],
    [4.0, 6.0],
    [-4.0, -8.0],
    [-4.0, 0.0],
    [-4.0, 8.0],
    [-4.0, -8.0],
    [-4.0, 0.0],
    [-4.0, 8.0],
];
const FIRST_V24: [f64; 12] = [
    -7.0, 1.0, 9.0, -3.0, 1.0, 5.0, -6.0, -2.0, 2.0, -6.0, -2.0, 2.0,
];
const FIRST_R24: [[f64; 2]; 12] = [
    [-3.0, 3.0],
    [-3.0, 3.0],
    [-3.0, 3.0],
    [-1.0, 1.0],
    [-1.0, 1.0],
    [-1.0, 1.0],
    [2.0, -2.0],
    [-2.0, 2.0],
    [-6.0, 6.0],
    [2.0, -2.0],
    [-2.0, 2.0],
    [-6.0, 6.0],
];
const NEXT_PRIMARY: [f64; 12] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];

// A Q path has <=3 behavioral factors, one 1/6 conversion and |u|<=2;
// two hidden terms, two continuation reductions: <=32 rounded operations.
// Absolute Q budget gamma32*2, V adds gamma4*2, r adds u*4.
fn budgets() -> (f64, f64, f64) {
    let u = f64::EPSILON / 2.0;
    let gamma = |n: f64| n * u / (1.0 - n * u);
    let q = gamma(32.0) * 2.0;
    let v = q + gamma(4.0) * 2.0;
    let r = q + v + u * 4.0;
    (q, v, r)
}

#[test]
fn complete_independent_uniform_counterfactual_reference_table() {
    let snapshot = counterfactual_snapshot(&Profile::uniform()).unwrap();
    let (bq, bv, br) = budgets();
    for (i, key) in information_sets().into_iter().enumerate() {
        let q = snapshot.action_values(key);
        for a in 0..2 {
            near(q[a], FIRST_Q24[i][a] / 24.0, bq);
        }
        let own = if i >= 9 { 0.5 } else { 1.0 };
        assert_eq!(snapshot.own_reach(key), own);
        near(
            snapshot.counterfactual_reach(key),
            if i < 3 { 1.0 / 3.0 } else { 1.0 / 6.0 },
            bq,
        );
        let ev = CounterfactualEvaluation::new(BinaryStrategy::uniform(), q).unwrap();
        near(ev.value(), FIRST_V24[i] / 24.0, bv);
        for (actual, reference) in ev.regrets().into_iter().zip(FIRST_R24[i]) {
            near(actual, reference / 24.0, br);
        }
        let average = AverageAccumulator::default()
            .accumulated(BinaryStrategy::uniform(), own)
            .unwrap();
        assert_eq!(average.numerator(), [own / 2.0; 2]);
        assert_eq!(average.denominator(), own);
    }
    near(snapshot.players()[0], 1.0 / 8.0, 6.0 * bv);
    near(
        snapshot.players()[0],
        evaluate_profile(&Profile::uniform()).unwrap().players()[0],
        6.0 * bv,
    );
    // Explicit ADR anchors, not expected values generated by the traversal.
    near(
        snapshot.action_values(InformationSet::new(One, Jack, Empty).unwrap())[0],
        -5.0 / 12.0,
        bq,
    );
    near(
        snapshot.action_values(InformationSet::new(One, Jack, Kb).unwrap())[0],
        -1.0 / 6.0,
        bq,
    );
}

#[test]
fn distinct_own_and_opponent_reach_zero_actions_and_hidden_aggregation() {
    let p = profile([1.0, 0.25, 0.75, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0]);
    let s = counterfactual_snapshot(&p).unwrap();
    let (bq, _, _) = budgets();
    for (rank, own) in [(Jack, 0.0), (Queen, 0.75), (King, 0.25)] {
        let key = InformationSet::new(One, rank, Kb).unwrap();
        assert_eq!(s.own_reach(key), own);
        near(s.counterfactual_reach(key), 1.0 / 3.0, bq);
    }
    let jack = InformationSet::new(One, Jack, Kb).unwrap();
    near(s.action_values(jack)[0], -1.0 / 3.0, bq);
    near(s.action_values(jack)[1], -2.0 / 3.0, bq);
    let opening = InformationSet::new(One, Jack, Empty).unwrap();
    // Current check probability zero, but Check (-1/3) beats Bet (-2/3).
    let ev = CounterfactualEvaluation::new(p.strategy(opening), s.action_values(opening)).unwrap();
    near(ev.regrets()[0], 1.0 / 3.0, budgets().2);
    let all_bet = profile(NEXT_PRIMARY);
    let zero = counterfactual_snapshot(&all_bet).unwrap();
    for rank in [Jack, Queen, King] {
        let key = InformationSet::new(Two, rank, K).unwrap();
        assert_eq!(zero.counterfactual_reach(key), 0.0);
        assert_eq!(zero.action_values(key), [0.0, 0.0]);
        assert_eq!(zero.own_reach(key), 1.0);
        let average = AverageAccumulator::default()
            .accumulated(all_bet.strategy(key), zero.own_reach(key))
            .unwrap();
        assert_eq!(average.denominator(), 1.0);
        assert_eq!(average.numerator(), [0.0, 1.0]);
    }
    near(
        s.players()[0],
        evaluate_profile(&p).unwrap().players()[0],
        12.0 * bq,
    );
}

#[test]
fn simultaneous_first_and_second_iterations_match_independent_literal_tables() {
    let mut solver = KuhnSolver::default();
    assert_eq!(solver.completed_iterations(), 0);
    assert_eq!(solver.current_profile(), Profile::uniform());
    assert_eq!(solver.average_profile().unwrap(), None);
    let first = solver.step().unwrap();
    assert_eq!(first.completed_iterations(), 1);
    assert_eq!(first.used_profile(), Profile::uniform());
    let (bq, bv, br) = budgets();
    for (i, key) in information_sets().into_iter().enumerate() {
        let local = solver.local(key);
        assert_eq!(local.completed_updates(), 1);
        for a in 0..2 {
            near(local.regrets().values()[a], FIRST_R24[i][a] / 24.0, br);
            near(
                first.snapshot().action_values(key)[a],
                FIRST_Q24[i][a] / 24.0,
                bq,
            );
        }
        assert_eq!(
            local.current().probabilities(),
            [1.0 - NEXT_PRIMARY[i], NEXT_PRIMARY[i]]
        );
        let own = if i >= 9 { 0.5 } else { 1.0 };
        assert_eq!(local.averages().denominator(), own);
        assert_eq!(local.averages().numerator(), [own / 2.0; 2]);
    }
    assert_eq!(solver.average_profile().unwrap(), Some(Profile::uniform()));
    // Second frozen profile: all openings bet, all P2 after-k bet, J folds
    // and Q/K call. Explicit branch arithmetic, never production-generated.
    let second_q24 = [
        [-8.0, -16.0],
        [0.0, -4.0],
        [16.0, 12.0],
        [0.0, 0.0],
        [0.0, 0.0],
        [0.0, 0.0],
        [-8.0, -16.0],
        [-8.0, 0.0],
        [-8.0, 16.0],
        [-8.0, -16.0],
        [-8.0, 0.0],
        [-8.0, 16.0],
    ];
    let second_r24 = [
        [8.0, 0.0],
        [4.0, 0.0],
        [4.0, 0.0],
        [0.0, 0.0],
        [0.0, 0.0],
        [0.0, 0.0],
        [0.0, -8.0],
        [-8.0, 0.0],
        [-24.0, 0.0],
        [0.0, -8.0],
        [-8.0, 0.0],
        [-24.0, 0.0],
    ];
    let next = [
        [5.0 / 8.0, 3.0 / 8.0],
        [0.25, 0.75],
        [0.25, 0.75],
        [0.0, 1.0],
        [0.0, 1.0],
        [0.0, 1.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [0.0, 1.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [0.0, 1.0],
    ];
    let second = solver.step().unwrap();
    assert_eq!(second.completed_iterations(), 2);
    assert_eq!(second.used_profile(), profile(NEXT_PRIMARY));
    near(second.snapshot().players()[0], -1.0 / 3.0, 12.0 * bv);
    near(
        evaluate_profile(&second.used_profile()).unwrap().players()[0],
        -1.0 / 3.0,
        12.0 * bv,
    );
    let average = solver.average_profile().unwrap().unwrap();
    for (i, key) in information_sets().into_iter().enumerate() {
        let local = solver.local(key);
        assert_eq!(local.completed_updates(), 2);
        let own = if i >= 9 { 0.0 } else { 1.0 };
        assert_eq!(second.snapshot().own_reach(key), own);
        let evaluation = CounterfactualEvaluation::new(
            second.used_profile().strategy(key),
            second.snapshot().action_values(key),
        )
        .unwrap();
        for a in 0..2 {
            near(
                second.snapshot().action_values(key)[a],
                second_q24[i][a] / 24.0,
                bq,
            );
            near(evaluation.regrets()[a], second_r24[i][a] / 24.0, br);
            let expected = (FIRST_R24[i][a] + second_r24[i][a]) / 24.0;
            // Two one-step budgets plus gamma1 * sum |reference increments|.
            let accumulation = 2.0 * br
                + (f64::EPSILON / 2.0) * ((FIRST_R24[i][a].abs() + second_r24[i][a].abs()) / 24.0);
            near(local.regrets().values()[a], expected, accumulation);
            near(local.current().probabilities()[a], next[i][a], 1e-12);
        }
        let numerator = if i >= 9 {
            [0.25, 0.25]
        } else {
            [1.5 - NEXT_PRIMARY[i], 0.5 + NEXT_PRIMARY[i]]
        };
        assert_eq!(local.averages().numerator(), numerator);
        let den = if i >= 9 { 0.5 } else { 2.0 };
        assert_eq!(local.averages().denominator(), den);
        for (actual, reference) in average
            .strategy(key)
            .probabilities()
            .into_iter()
            .zip(numerator)
        {
            near(actual, reference / den, 1e-12);
        }
    }
    // Identical initial states give identical bounded results in this runtime.
    let mut repeated = KuhnSolver::default();
    repeated.advance_to(2).unwrap();
    assert_eq!(repeated, solver);
}

fn print_checkpoint(solver: &KuhnSolver) {
    let count = solver.completed_iterations();
    let value = solver
        .average_profile()
        .unwrap()
        .map(|p| evaluate_profile(&p).unwrap().players());
    println!(
        "CHECKPOINT T={count}, average_value={value:?}, P1_error={:?}",
        value.map(|v| (v[0] + 1.0 / 18.0).abs())
    );
    for key in information_sets() {
        let local = solver.local(key);
        let p = local.current().probabilities();
        assert_eq!(local.completed_updates(), count);
        for probability in p {
            assert!(probability.is_finite() && (0.0..=1.0).contains(&probability));
        }
        near(p[0] + p[1], 1.0, 1e-12);
        let average = local.averages().average().unwrap();
        if let study_poker_engine::cfr::AverageStrategy::Defined(strategy) = average {
            let a = strategy.probabilities();
            for v in a {
                assert!(v.is_finite() && (0.0..=1.0).contains(&v));
            }
            near(a[0] + a[1], 1.0, 1e-12);
        }
        println!(
            "ROW {key:?} current={p:?}, average={average:?}, R={:?}, A={:?}, D={:?}",
            local.regrets().values(),
            local.averages().numerator(),
            local.averages().denominator()
        );
    }
}

#[test]
fn bounded_kuhn_trajectory_predeclared_checkpoints_and_value_criterion() {
    // One trajectory, not six runs. Do not raise this ceiling or widen 0.01.
    let mut solver = KuhnSolver::default();
    for target in [1, 2, 10, 100, 1_000, 10_000] {
        while solver.completed_iterations() < target {
            let before = solver;
            if let Err(error) = solver.step() {
                assert_eq!(solver, before, "failed iteration changed published state");
                println!(
                    "NUMERICAL BLOCKER: completed={}, attempted={}, error={error:?}; atomicity verified",
                    solver.completed_iterations(),
                    solver.completed_iterations() + 1
                );
                print_checkpoint(&solver);
                panic!("predeclared 10,000-iteration completion criterion failed: {error}");
            }
        }
        assert_eq!(solver.completed_iterations(), target);
        print_checkpoint(&solver);
    }
    let average = solver
        .average_profile()
        .unwrap()
        .expect("fully defined final average");
    let before = solver;
    let original_average = average;
    let quality = independent_quality(&average);
    assert_eq!(solver, before, "response evaluation changed solver state");
    assert_eq!(average, original_average);
    assert_eq!(solver.average_profile().unwrap(), Some(average));
    let rows = information_sets().map(|key| (key, average.strategy(key).probabilities()));
    println!("AUD03 LEARNED_ID timing=Average T=10000 rows={rows:?}");
    println!(
        "AUD03 LEARNED baseline={:?}, BR={:?}, gains={:?}, NashConv={:.17e}, exploitability={:.17e}, value_error={:.17e}, gain_error={:.17e}, NashConv_error={:.17e}, exploitability_error={:.17e}, evaluations={}, deals={}",
        quality.baseline,
        quality.responses.each_ref().map(|r| r.value),
        quality.gains,
        quality.nash_conv,
        quality.exploitability,
        AUD03_VALUE_ERROR,
        AUD03_GAIN_ERROR,
        AUD03_NASH_ERROR,
        AUD03_EXPLOIT_ERROR,
        quality.evaluations,
        6 * quality.evaluations
    );
    for (player, response) in [One, Two].into_iter().zip(&quality.responses) {
        let rows =
            response_keys(player).map(|key| (key, response.profile.strategy(key).probabilities()));
        println!(
            "AUD03 LEARNED_RESPONSE player={player:?} mask={} rows={rows:?}",
            response.mask
        );
    }
    // Retain the original game-value criterion independently of response quality.
    assert!(
        (quality.baseline[0] + 1.0 / 18.0).abs() <= 0.01,
        "authorized toy value threshold"
    );
    let assessment = quality_assessment(quality.gains, quality.exploitability);
    println!("AUD03 LEARNED quality={assessment:?}");
    assert_eq!(
        assessment,
        QualityAssessment::Pass,
        "predeclared toy quality criterion"
    );
}
