use study_poker_engine::cfr::{
    AverageAccumulator, AverageStrategy, CumulativeRegrets, LocalCfrState,
};
use study_poker_engine::cfr::{BinaryStrategy, CfrError, CounterfactualEvaluation, regret_match};

fn close(actual: f64, expected: f64, budget: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= budget,
        "actual={actual:e}, expected={expected:e}, budget={budget:e}"
    );
}

#[test]
fn strategy_strict_scalars_and_external_complement() {
    for invalid in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -f64::EPSILON,
        1.0 + f64::EPSILON,
    ] {
        for p in [[invalid, 0.5], [0.5, invalid]] {
            assert_eq!(BinaryStrategy::new(p), Err(CfrError::InvalidProbability));
        }
    }
    assert_eq!(
        BinaryStrategy::new([0.2, 0.7]),
        Err(CfrError::InvalidNormalization)
    );
    assert_eq!(
        BinaryStrategy::new([0.25, 0.75 + 5e-13])
            .unwrap()
            .probabilities(),
        [0.25, 0.75]
    );
    assert_eq!(BinaryStrategy::uniform().probabilities(), [0.5, 0.5]);
    assert_eq!(
        BinaryStrategy::new([0.0, 1.0]).unwrap().probabilities(),
        [0.0, 1.0]
    );
    assert_eq!(
        BinaryStrategy::new([1.0, 0.0]).unwrap().probabilities(),
        [1.0, 0.0]
    );
}

#[test]
fn independent_matching_table_and_scale_invariance() {
    for (r, expected) in [
        ([0.0, 0.0], [0.5, 0.5]),
        ([-0.0, -0.0], [0.5, 0.5]),
        ([-2.0, -1.0], [0.5, 0.5]),
        ([-2.0, 3.0], [0.0, 1.0]),
        ([1.0, 3.0], [0.25, 0.75]),
        ([3.0, 1.0], [0.75, 0.25]),
        ([0.0, 2.0], [0.0, 1.0]),
        ([2.0, 0.0], [1.0, 0.0]),
        ([7.0, 7.0], [0.5, 0.5]),
    ] {
        for factor in [1.0, 8.0, 1e-15] {
            let actual = regret_match(r.map(|v| v * factor)).unwrap().probabilities();
            for i in 0..2 {
                close(actual[i], expected[i], 2.0 * f64::EPSILON);
            }
        }
    }
}

#[test]
fn large_tiny_and_unrepresentable_positive_mass() {
    let m = f64::MAX;
    let tiny = f64::from_bits(1);
    for (r, expected) in [
        ([m, m / 2.0], [2.0 / 3.0, 1.0 / 3.0]),
        ([m / 2.0, m], [1.0 / 3.0, 2.0 / 3.0]),
        ([m, m], [0.5, 0.5]),
        ([f64::MIN_POSITIVE, f64::MIN_POSITIVE], [0.5, 0.5]),
        ([tiny, tiny * 3.0], [0.25, 0.75]),
        ([tiny, -1.0], [1.0, 0.0]),
    ] {
        let actual = regret_match(r).unwrap().probabilities();
        for i in 0..2 {
            close(actual[i], expected[i], f64::EPSILON);
        }
    }
    for r in [[1.0, 1e-20], [1e-20, 1.0], [1.0, tiny], [tiny, 1.0]] {
        let p = regret_match(r).unwrap().probabilities();
        assert!(p[0] > 0.0 && p[1] > 0.0);
        close(p.iter().sum(), 1.0, 1e-12);
    }
    assert_eq!(
        regret_match([m, tiny]),
        Err(CfrError::NumericalDynamicRangeUnsupported)
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(regret_match([bad, 0.0]), Err(CfrError::NonfiniteRegret));
        assert_eq!(regret_match([0.0, bad]), Err(CfrError::NonfiniteRegret));
    }
}

#[test]
fn asymmetric_values_regrets_and_weighted_zero() {
    for (p, q, value, regrets) in [
        ([0.25, 0.75], [-4.0, 8.0], 5.0, [-9.0, 3.0]),
        ([0.75, 0.25], [8.0, -4.0], 5.0, [3.0, -9.0]),
        ([0.25, 0.75], [1.0, -0.5], -0.125, [1.125, -0.375]),
        ([1.0, 0.0], [2.0, 5.0], 2.0, [0.0, 3.0]),
    ] {
        let result = CounterfactualEvaluation::new(BinaryStrategy::new(p).unwrap(), q).unwrap();
        assert_eq!(result.value(), value);
        assert_eq!(result.regrets(), regrets);
        assert_eq!(p[0] * regrets[0] + p[1] * regrets[1], 0.0);
    }
}

#[test]
fn near_equal_values_use_value_scale_for_roundoff_budget() {
    let p = BinaryStrategy::new([0.25, 0.75]).unwrap();
    // Exact V=1+EPS/4 rounds to 1. The weighted residual EPS/4 is
    // legitimate rounding at VALUE scale, though large relative to regret.
    let result = CounterfactualEvaluation::new(p, [1.0 + f64::EPSILON, 1.0]).unwrap();
    assert_eq!(result.value(), 1.0);
    assert_eq!(result.regrets(), [f64::EPSILON, 0.0]);
    close(0.25 * result.regrets()[0], 0.0, f64::EPSILON);
}

#[test]
fn value_cancellation_subnormal_rescue_and_numerical_errors() {
    let uniform = BinaryStrategy::uniform();
    assert_eq!(
        CounterfactualEvaluation::new(uniform, [f64::MAX, -f64::MAX])
            .unwrap()
            .value(),
        0.0
    );
    let tiny = f64::from_bits(1);
    assert_eq!(
        CounterfactualEvaluation::new(uniform, [tiny, tiny])
            .unwrap()
            .value(),
        tiny
    );
    assert_eq!(
        CounterfactualEvaluation::new(uniform, [tiny, -tiny])
            .unwrap()
            .value(),
        0.0
    );
    assert_eq!(
        CounterfactualEvaluation::new(uniform, [tiny, 0.0]),
        Err(CfrError::NumericalDynamicRangeUnsupported)
    );
    assert_eq!(
        CounterfactualEvaluation::new(
            BinaryStrategy::new([1.0, 0.0]).unwrap(),
            [f64::MAX, -f64::MAX]
        ),
        Err(CfrError::ArithmeticOverflow)
    );
    for q in [
        [f64::NAN, 0.0],
        [0.0, f64::INFINITY],
        [f64::NEG_INFINITY, 0.0],
    ] {
        assert_eq!(
            CounterfactualEvaluation::new(uniform, q),
            Err(CfrError::NonfiniteActionValue)
        );
    }
}

#[test]
fn signed_cumulative_regrets_retain_history_and_cross_zero() {
    let r = CumulativeRegrets::new([-2.0, 3.0]).unwrap();
    assert_eq!(r.accumulated([1.0, 0.0]).unwrap().values(), [-1.0, 3.0]);
    assert_eq!(r.accumulated([3.0, -4.0]).unwrap().values(), [1.0, -1.0]);
    assert_eq!(r.accumulated([2.0, -3.0]).unwrap().values(), [0.0, 0.0]);
    assert_eq!(r.accumulated([0.0, 0.0]).unwrap(), r);
    let r = CumulativeRegrets::new([2_f64.powi(100), -2_f64.powi(100)])
        .unwrap()
        .accumulated([1.0, -1.0])
        .unwrap()
        .accumulated([-2_f64.powi(100), 2_f64.powi(100)])
        .unwrap();
    assert_eq!(r.values(), [1.0, -1.0]);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            CumulativeRegrets::new([bad, 0.0]),
            Err(CfrError::NonfiniteRegret)
        );
        assert_eq!(r.accumulated([0.0, bad]), Err(CfrError::NonfiniteRegret));
    }
    assert_eq!(
        CumulativeRegrets::new([f64::MAX, 0.0])
            .unwrap()
            .accumulated([f64::MAX, 0.0]),
        Err(CfrError::ArithmeticOverflow)
    );
}

#[test]
fn two_updates_use_frozen_policy_and_publish_complete_candidates() {
    let mut state = LocalCfrState::default();
    assert_eq!(state.regrets().values(), [0.0, 0.0]);
    assert_eq!(state.current().probabilities(), [0.5, 0.5]);
    assert_eq!(
        state.averages().average().unwrap(),
        AverageStrategy::UndefinedAverage
    );
    let before = state;
    let (candidate, first) = state.candidate_update([-50.0, 30.0], 1.0).unwrap();
    assert_eq!(state, before);
    assert_eq!(first.used_strategy().probabilities(), [0.5, 0.5]);
    assert_eq!(first.evaluation().value(), -10.0);
    assert_eq!(first.evaluation().regrets(), [-40.0, 40.0]);
    assert_eq!(candidate.regrets().values(), [-40.0, 40.0]);
    assert_eq!(candidate.current().probabilities(), [0.0, 1.0]);
    assert_eq!(candidate.averages().numerator(), [0.5, 0.5]);
    assert_eq!(candidate.averages().denominator(), 1.0);
    assert_eq!(
        candidate.averages().average().unwrap(),
        AverageStrategy::Defined(BinaryStrategy::uniform())
    );
    assert_eq!(candidate.completed_updates(), 1);
    state = candidate;
    let second = state.try_update([-50.0, 30.0], 1.0).unwrap();
    assert_eq!(second.used_strategy().probabilities(), [0.0, 1.0]);
    assert_eq!(second.evaluation().value(), 30.0);
    assert_eq!(second.evaluation().regrets(), [-80.0, 0.0]);
    assert_eq!(state.regrets().values(), [-120.0, 40.0]);
    assert_eq!(state.current().probabilities(), [0.0, 1.0]);
    assert_eq!(state.averages().numerator(), [0.5, 1.5]);
    assert_eq!(state.averages().denominator(), 2.0);
    assert_eq!(
        state.averages().average().unwrap(),
        AverageStrategy::Defined(BinaryStrategy::new([0.25, 0.75]).unwrap())
    );
    assert_eq!(state.completed_updates(), 2);
}

#[test]
fn own_reach_weighted_average_not_arithmetic_average() {
    let initial = AverageAccumulator::default();
    assert_eq!(
        initial.average().unwrap(),
        AverageStrategy::UndefinedAverage
    );
    let first = initial
        .accumulated(BinaryStrategy::new([0.8, 0.2]).unwrap(), 0.25)
        .unwrap();
    let average = first
        .accumulated(BinaryStrategy::new([0.2, 0.8]).unwrap(), 0.75)
        .unwrap();
    for (actual, expected) in average.numerator().into_iter().zip([0.35, 0.65]) {
        // <=8 rounded operations and input conversions, unit scale.
        close(actual, expected, 8.0 * f64::EPSILON);
    }
    assert_eq!(average.denominator(), 1.0);
    let AverageStrategy::Defined(p) = average.average().unwrap() else {
        panic!("positive reach");
    };
    for (actual, expected) in p.probabilities().into_iter().zip([0.35, 0.65]) {
        close(actual, expected, 1e-12);
    }
    assert_ne!(p, BinaryStrategy::uniform());
    assert_eq!(
        average.accumulated(BinaryStrategy::uniform(), 0.0).unwrap(),
        average
    );
    let repeated = first
        .accumulated(BinaryStrategy::new([0.8, 0.2]).unwrap(), 0.75)
        .unwrap();
    let AverageStrategy::Defined(p) = repeated.average().unwrap() else {
        panic!("positive reach");
    };
    close(p.probabilities()[0], 0.8, 1e-12);
}

#[test]
fn tiny_positive_own_reach_and_internal_strategy_mass_are_preserved() {
    let tiny = f64::from_bits(1);
    let p = BinaryStrategy::new([1.0, 0.0]).unwrap();
    let average = AverageAccumulator::default().accumulated(p, tiny).unwrap();
    assert_eq!(average.numerator(), [tiny, 0.0]);
    assert_eq!(average.denominator(), tiny);
    assert_eq!(average.average().unwrap(), AverageStrategy::Defined(p));
    let p = regret_match([1.0, tiny]).unwrap();
    let average = AverageAccumulator::default().accumulated(p, 1.0).unwrap();
    assert_eq!(average.numerator(), [1.0, tiny]);
    let AverageStrategy::Defined(result) = average.average().unwrap() else {
        panic!("positive reach");
    };
    assert_eq!(result.probabilities(), [1.0, tiny]);
    // A subsequent positive numerator cannot be silently normalized to zero.
    assert_eq!(
        average.accumulated(BinaryStrategy::new([1.0, 0.0]).unwrap(), 1.0),
        Err(CfrError::NumericalDynamicRangeUnsupported)
    );
    let zero = AverageAccumulator::default()
        .accumulated(BinaryStrategy::uniform(), 0.0)
        .unwrap();
    assert_eq!(zero.average().unwrap(), AverageStrategy::UndefinedAverage);
    assert_eq!(
        LocalCfrState::new(CumulativeRegrets::new([f64::MAX, tiny]).unwrap()),
        Err(CfrError::NumericalDynamicRangeUnsupported)
    );
}

#[test]
fn distinct_zero_reach_cases() {
    // Matched [1,3] supplies [.25,.75]; own reach never multiplies Q or r.
    let mut state = LocalCfrState::new(CumulativeRegrets::new([1.0, 3.0]).unwrap()).unwrap();
    let report = state.try_update([1.0, -0.5], 0.0).unwrap();
    assert_eq!(report.evaluation().value(), -0.125);
    assert_eq!(report.evaluation().regrets(), [1.125, -0.375]);
    assert_eq!(state.regrets().values(), [2.125, 2.625]);
    assert_eq!(state.averages().numerator(), [0.0, 0.0]);
    assert_eq!(state.averages().denominator(), 0.0);
    assert_eq!(
        state.averages().average().unwrap(),
        AverageStrategy::UndefinedAverage
    );
    let mut state = LocalCfrState::new(CumulativeRegrets::new([-2.0, 3.0]).unwrap()).unwrap();
    let report = state.try_update([0.0, 0.0], 0.75).unwrap();
    assert_eq!(report.evaluation().value(), 0.0);
    assert_eq!(report.evaluation().regrets(), [0.0, 0.0]);
    assert_eq!(state.regrets().values(), [-2.0, 3.0]);
    assert_eq!(state.current().probabilities(), [0.0, 1.0]);
    assert_eq!(state.averages().numerator(), [0.0, 0.75]);
    assert_eq!(state.averages().denominator(), 0.75);
    let mut state = LocalCfrState::default();
    for _ in 0..2 {
        state.try_update([0.0, 0.0], 1.0).unwrap();
    }
    assert_eq!(state.regrets().values(), [0.0, 0.0]);
    assert_eq!(state.current(), BinaryStrategy::uniform());
    assert_eq!(state.averages().numerator(), [1.0, 1.0]);
    assert_eq!(state.averages().denominator(), 2.0);
    assert_eq!(
        state.averages().average().unwrap(),
        AverageStrategy::Defined(BinaryStrategy::uniform())
    );
}

#[test]
fn failed_public_updates_preserve_all_state() {
    let mut seeded = LocalCfrState::default();
    seeded.try_update([-50.0, 30.0], 1.0).unwrap();
    for own in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        let before = seeded;
        assert_eq!(
            seeded.try_update([1.0, 2.0], own),
            Err(CfrError::InvalidOwnReach)
        );
        assert_eq!(seeded, before);
    }
    let tiny = f64::from_bits(1);
    for (mut state, q, own, error) in [
        (seeded, [f64::NAN, 0.0], 1.0, CfrError::NonfiniteActionValue),
        (
            LocalCfrState::default(),
            [tiny, 0.0],
            1.0,
            CfrError::NumericalDynamicRangeUnsupported,
        ),
        (
            LocalCfrState::default(),
            [0.0, 0.0],
            tiny,
            CfrError::NumericalDynamicRangeUnsupported,
        ),
        (
            LocalCfrState::new(CumulativeRegrets::new([1.0, 0.0]).unwrap()).unwrap(),
            [f64::MAX, -f64::MAX],
            1.0,
            CfrError::ArithmeticOverflow,
        ),
        // Candidate regrets are finite but their next matched mass is unsupported.
        (
            LocalCfrState::new(CumulativeRegrets::new([f64::MAX, 0.0]).unwrap()).unwrap(),
            [-tiny, tiny],
            1.0,
            CfrError::NumericalDynamicRangeUnsupported,
        ),
        // Pure second action: candidate first signed regret would overflow.
        (
            LocalCfrState::new(CumulativeRegrets::new([-f64::MAX, 1.0]).unwrap()).unwrap(),
            [-f64::MAX / 2.0, 0.0],
            1.0,
            CfrError::ArithmeticOverflow,
        ),
    ] {
        let before = state;
        assert_eq!(state.try_update(q, own), Err(error));
        assert_eq!(state, before);
    }
    let average = AverageAccumulator::default();
    assert_eq!(
        average.accumulated(BinaryStrategy::uniform(), -1.0),
        Err(CfrError::InvalidOwnReach)
    );
}

fn gamma(n: f64) -> f64 {
    let u = f64::EPSILON / 2.0;
    n * u / (1.0 - n * u)
}

#[test]
fn supplied_hu_analytic_snapshots_with_approved_budgets() {
    let k = 1.0 / 1326.0;
    let mut sb = LocalCfrState::default();
    let mut bb = LocalCfrState::default();
    for (state, rho, qs, values, increments, cumulative, next, averages) in [
        (
            &mut sb,
            k,
            [[-50.0, -50.0], [-50.0, -200.0]],
            [-50.0, -125.0],
            [[0.0, 0.0], [75.0, -75.0]],
            [[0.0, 0.0], [75.0, -75.0]],
            [[0.5, 0.5], [1.0, 0.0]],
            [[0.5, 0.5], [0.5, 0.5]],
        ),
        (
            &mut bb,
            k / 2.0,
            [[-50.0, 100.0], [-50.0, 100.0]],
            [25.0, 100.0],
            [[-75.0, 75.0], [-150.0, 0.0]],
            [[-75.0, 75.0], [-225.0, 75.0]],
            [[0.0, 1.0], [0.0, 1.0]],
            [[0.5, 0.5], [0.25, 0.75]],
        ),
    ] {
        let tau_u = (4e-12 + 64.0 * f64::EPSILON) * 1000.0;
        let bq = rho * tau_u + gamma(4.0) * rho * (1000.0 + tau_u);
        let bv = bq + gamma(4.0) * rho * 1000.0;
        let br = bq + bv + (f64::EPSILON / 2.0) * 2.0 * rho * 1000.0;
        for t in 0..2 {
            let report = state.try_update(qs[t].map(|v| v * k), 1.0).unwrap();
            close(report.evaluation().value(), values[t] * k, bv);
            let used = report.used_strategy().probabilities();
            let r = report.evaluation().regrets();
            close(
                used[0] * r[0] + used[1] * r[1],
                0.0,
                br + gamma(4.0) * 2.0 * rho * 1000.0,
            );
            for a in 0..2 {
                close(r[a], increments[t][a] * k, br);
                let sum_abs = increments[..=t].iter().map(|r| r[a].abs() * k).sum::<f64>();
                close(
                    state.regrets().values()[a],
                    cumulative[t][a] * k,
                    (t + 1) as f64 * br + gamma(t as f64) * sum_abs,
                );
                close(state.current().probabilities()[a], next[t][a], 1e-12);
                close(
                    state.averages().numerator()[a],
                    averages[t][a] * (t + 1) as f64,
                    8.0 * f64::EPSILON,
                );
            }
            assert_eq!(state.averages().denominator(), (t + 1) as f64);
            assert_eq!(state.completed_updates(), (t + 1) as u64);
            let AverageStrategy::Defined(p) = state.averages().average().unwrap() else {
                panic!("positive reach");
            };
            for (actual, expected) in p.probabilities().into_iter().zip(averages[t]) {
                close(actual, expected, 1e-12);
            }
        }
    }
}
