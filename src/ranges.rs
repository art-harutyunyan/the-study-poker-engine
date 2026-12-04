//! Validated source weights and blocker-conditioned opponent probabilities.
use crate::combos::Combo;
use crate::equity::{EquityControl, EquityError, exact_equity};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Absolute tolerance for the sum of conditioned probabilities.
pub const NORMALIZATION_TOLERANCE: f64 = 1e-12;

/// Canonical validated exact-Combo source weights; construction never normalizes.
#[derive(Debug, Clone)]
pub struct WeightedRange {
    entries: Vec<(Combo, f64)>,
}

/// Immutable normalized probabilities, bound to one exact Hero Combo.
#[derive(Debug, Clone)]
pub struct ConditionedRange {
    hero: Combo,
    entries: Vec<(Combo, f64)>,
}

/// Source validation or conditional normalization failure; never an equity result.
#[derive(Debug, Clone, PartialEq)]
pub enum RangeEquityError {
    EmptyRange,
    DuplicateCombo { combo: Combo },
    InvalidWeight { combo: Combo, weight: f64 },
    NoCompatiblePositiveWeight { hero: Combo },
    WeightDynamicRangeUnsupported { combo: Combo },
    NumericalInvariantViolation { context: &'static str },
}

impl WeightedRange {
    /// Validate source weights without normalizing them.
    ///
    /// Errors are selected independently of input order: empty input, then the
    /// lowest canonical duplicate, then the lowest canonical invalid weight.
    /// Unique validated Combos inherently limit the inventory to C(52,2)=1326.
    pub fn try_from_entries(entries: &[(Combo, f64)]) -> Result<Self, RangeEquityError> {
        if entries.is_empty() {
            return Err(RangeEquityError::EmptyRange);
        }
        let mut entries = entries.to_vec();
        entries.sort_unstable_by_key(|(combo, _)| combo.cards().map(|card| card.id()));
        for pair in entries.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(RangeEquityError::DuplicateCombo { combo: pair[0].0 });
            }
        }
        for &(combo, weight) in &entries {
            if !weight.is_finite() || weight < 0.0 {
                return Err(RangeEquityError::InvalidWeight { combo, weight });
            }
        }
        Ok(Self { entries })
    }

    /// Canonically ordered source weights, including zero weights unchanged.
    pub fn entries(&self) -> &[(Combo, f64)] {
        &self.entries
    }

    /// Remove blockers and zero weights, then normalize compatible positive mass.
    ///
    /// Uses maximum-weight scaling and Neumaier summation in canonical order.
    /// Probabilities are floating approximations, not exact rational weights.
    /// A positive contribution that rounds to zero is rejected, never dropped.
    pub fn conditioned_for(&self, hero: Combo) -> Result<ConditionedRange, RangeEquityError> {
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .copied()
            .filter(|(combo, weight)| *weight > 0.0 && combo.compatible(hero))
            .collect();
        let scale = entries
            .iter()
            .map(|(_, weight)| *weight)
            .reduce(f64::max)
            .ok_or(RangeEquityError::NoCompatiblePositiveWeight { hero })?;
        for (combo, weight) in &mut entries {
            *weight /= scale;
            if *weight == 0.0 {
                return Err(RangeEquityError::WeightDynamicRangeUnsupported { combo: *combo });
            }
        }
        // Each scaled entry lies in (0,1], and one equals 1. With at most
        // 1326 entries this denominator cannot overflow or underflow.
        let denominator = compensated_sum(entries.iter().map(|(_, weight)| *weight));
        if !denominator.is_finite() || denominator < 1.0 {
            return Err(RangeEquityError::NumericalInvariantViolation {
                context: "invalid scaled denominator",
            });
        }
        for (combo, weight) in &mut entries {
            *weight /= denominator;
            if *weight == 0.0 {
                return Err(RangeEquityError::WeightDynamicRangeUnsupported { combo: *combo });
            }
        }
        validate_probabilities(&entries)?;
        Ok(ConditionedRange { hero, entries })
    }
}

impl ConditionedRange {
    /// The exact Hero identity for which this distribution was conditioned.
    pub fn hero(&self) -> Combo {
        self.hero
    }

    /// Canonically ordered compatible Combos with strictly positive probabilities.
    pub fn entries(&self) -> &[(Combo, f64)] {
        &self.entries
    }
}

impl fmt::Display for RangeEquityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hand = |combo: Combo| {
            let [a, b] = combo.cards();
            format!("{a} {b}")
        };
        match self {
            Self::EmptyRange => formatter.write_str("empty source range"),
            Self::DuplicateCombo { combo } => write!(formatter, "duplicate combo {}", hand(*combo)),
            Self::InvalidWeight { combo, weight } => write!(
                formatter,
                "invalid source weight {weight} for {}; expected finite nonnegative weight",
                hand(*combo)
            ),
            Self::NoCompatiblePositiveWeight { hero } => write!(
                formatter,
                "no compatible positive weight for Hero {}",
                hand(*hero)
            ),
            Self::WeightDynamicRangeUnsupported { combo } => write!(
                formatter,
                "weight dynamic range unsupported: positive weight for {} rounded to zero",
                hand(*combo)
            ),
            Self::NumericalInvariantViolation { context } => {
                write!(formatter, "numerical invariant violation: {context}")
            }
        }
    }
}

impl std::error::Error for RangeEquityError {}

fn compensated_sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum: f64 = 0.0;
    let mut correction = 0.0;
    for value in values {
        let next = sum + value;
        correction += if sum.abs() >= value.abs() {
            (sum - next) + value
        } else {
            (value - next) + sum
        };
        sum = next;
    }
    sum + correction
}

fn validate_probabilities(entries: &[(Combo, f64)]) -> Result<(), RangeEquityError> {
    for &(_, probability) in entries {
        if !probability.is_finite() || probability <= 0.0 || probability > 1.0 {
            return Err(RangeEquityError::NumericalInvariantViolation {
                context: "probability must be finite and in (0,1]",
            });
        }
    }
    let sum = compensated_sum(entries.iter().map(|(_, probability)| *probability));
    if !sum.is_finite() || (sum - 1.0).abs() > NORMALIZATION_TOLERANCE {
        return Err(RangeEquityError::NumericalInvariantViolation {
            context: "probability sum differs from one",
        });
    }
    Ok(())
}

/// One request's explicit cooperative controls and approved exact-call budget.
/// No default or unbounded budget is available.
pub struct RangeEquityControl<'a> {
    equity: EquityControl<'a>,
    cancelled: &'a AtomicBool,
    deadline: Instant,
    max_matchups: usize,
}

impl<'a> RangeEquityControl<'a> {
    /// Reuse one flag and absolute deadline for the range and embedded exact
    /// control. Reject maxima above one; zero is an explicit closed budget.
    pub fn new(
        cancelled: &'a AtomicBool,
        deadline: Instant,
        max_matchups: usize,
    ) -> Result<Self, RangeEvaluationError> {
        if max_matchups > 1 {
            return Err(RangeEvaluationError::UnapprovedRequestedMatchups {
                requested: max_matchups,
                approved: 1,
            });
        }
        Ok(Self {
            equity: EquityControl::new(cancelled, deadline),
            cancelled,
            deadline,
            max_matchups,
        })
    }

    fn check(&self, completed_matchups: usize) -> Result<(), RangeEvaluationError> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(RangeEvaluationError::Cancelled { completed_matchups });
        }
        if Instant::now() >= self.deadline {
            return Err(RangeEvaluationError::DeadlineExceeded { completed_matchups });
        }
        Ok(())
    }
}

/// Complete floating-point aggregate, not an exact board census.
#[derive(Debug)]
pub struct RangeEquityResult {
    hero_equity: f64,
    villain_equity: f64,
    compatible_positive_count: usize,
    completed_exact_matchups: usize,
}

impl RangeEquityResult {
    /// Normalized floating-point Hero showdown share.
    pub fn hero_equity(&self) -> f64 {
        self.hero_equity
    }
    /// Complement of the complete Hero aggregate.
    pub fn villain_equity(&self) -> f64 {
        self.villain_equity
    }
    /// Full workload after blocker conditioning, including only positive mass.
    pub fn compatible_positive_count(&self) -> usize {
        self.compatible_positive_count
    }
    /// Successful complete exact calls; equals required workload on success.
    pub fn completed_exact_matchups(&self) -> usize {
        self.completed_exact_matchups
    }
}

/// Execution errors preserve conditioning and exact-pair error chains.
#[derive(Debug)]
pub enum RangeEvaluationError {
    Conditioning(RangeEquityError),
    UnapprovedRequestedMatchups { requested: usize, approved: usize },
    MatchupBudgetExceeded { required: usize, permitted: usize },
    ExactMatchup { villain: Combo, source: EquityError },
    InvalidPairEquity { villain: Combo, equity: f64 },
    NumericalInvariantViolation { context: &'static str },
    Cancelled { completed_matchups: usize },
    DeadlineExceeded { completed_matchups: usize },
}

impl fmt::Display for RangeEvaluationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conditioning(source) => write!(f, "range conditioning failed: {source}"),
            Self::UnapprovedRequestedMatchups {
                requested,
                approved,
            } => write!(
                f,
                "requested {requested} matchups exceeds approved maximum {approved}"
            ),
            Self::MatchupBudgetExceeded {
                required,
                permitted,
            } => write!(
                f,
                "required {required} matchups exceeds permitted budget {permitted}"
            ),
            Self::ExactMatchup { villain, source } => {
                write!(f, "exact matchup against {villain:?} failed: {source}")
            }
            Self::InvalidPairEquity { villain, equity } => {
                write!(f, "invalid pair equity {equity} for {villain:?}")
            }
            Self::NumericalInvariantViolation { context } => {
                write!(f, "range aggregation invariant violation: {context}")
            }
            Self::Cancelled { completed_matchups } => write!(
                f,
                "range cancelled after {completed_matchups} completed matchups"
            ),
            Self::DeadlineExceeded { completed_matchups } => write!(
                f,
                "range deadline exceeded after {completed_matchups} completed matchups"
            ),
        }
    }
}

impl std::error::Error for RangeEvaluationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Conditioning(source) => Some(source),
            Self::ExactMatchup { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Condition and evaluate a complete request with at most one exact matchup.
///
/// Full workload preflight precedes all exact calls. Actual board evaluation
/// requires separately authorized, reviewed external resource supervision;
/// these library controls alone do not enforce memory, output or hard timeouts.
pub fn range_equity(
    hero: Combo,
    villain: &WeightedRange,
    control: &RangeEquityControl<'_>,
) -> Result<RangeEquityResult, RangeEvaluationError> {
    evaluate_with_provider(hero, villain, control, |opponent| {
        exact_equity(hero, opponent, &control.equity).map(|result| result.hero_equity())
    })
}

fn evaluate_with_provider(
    hero: Combo,
    villain: &WeightedRange,
    control: &RangeEquityControl<'_>,
    mut provider: impl FnMut(Combo) -> Result<f64, EquityError>,
) -> Result<RangeEquityResult, RangeEvaluationError> {
    let conditioned = villain
        .conditioned_for(hero)
        .map_err(RangeEvaluationError::Conditioning)?;
    if control.max_matchups > 1 {
        return Err(RangeEvaluationError::UnapprovedRequestedMatchups {
            requested: control.max_matchups,
            approved: 1,
        });
    }
    let required = conditioned.entries().len();
    if required > control.max_matchups {
        return Err(RangeEvaluationError::MatchupBudgetExceeded {
            required,
            permitted: control.max_matchups,
        });
    }
    control.check(0)?;
    let mut completed = 0;
    let result = aggregate_conditioned(&conditioned, |opponent| {
        control.check(completed)?;
        let equity = provider(opponent).map_err(|source| RangeEvaluationError::ExactMatchup {
            villain: opponent,
            source,
        })?;
        completed += 1;
        control.check(completed)?;
        Ok(equity)
    })?;
    control.check(completed)?;
    Ok(result)
}

fn aggregate_conditioned(
    range: &ConditionedRange,
    mut provider: impl FnMut(Combo) -> Result<f64, RangeEvaluationError>,
) -> Result<RangeEquityResult, RangeEvaluationError> {
    validate_probabilities(range.entries()).map_err(RangeEvaluationError::Conditioning)?;
    let mut contributions = Vec::with_capacity(range.entries().len());
    for &(villain, probability) in range.entries() {
        let equity = provider(villain)?;
        if !equity.is_finite() || !(0.0..=1.0).contains(&equity) {
            return Err(RangeEvaluationError::InvalidPairEquity { villain, equity });
        }
        let contribution = probability * equity;
        if !contribution.is_finite()
            || !(0.0..=1.0).contains(&contribution)
            || (probability > 0.0 && equity > 0.0 && contribution == 0.0)
        {
            return Err(RangeEvaluationError::NumericalInvariantViolation {
                context: "invalid weighted contribution",
            });
        }
        contributions.push(contribution);
    }
    checked_aggregate(
        compensated_sum(contributions.into_iter()),
        range.entries().len(),
    )
}

fn checked_aggregate(hero: f64, count: usize) -> Result<RangeEquityResult, RangeEvaluationError> {
    let villain = 1.0 - hero;
    if count == 0
        || !hero.is_finite()
        || !villain.is_finite()
        || !(0.0..=1.0).contains(&hero)
        || !(0.0..=1.0).contains(&villain)
        || (hero + villain - 1.0).abs() > NORMALIZATION_TOLERANCE
    {
        return Err(RangeEvaluationError::NumericalInvariantViolation {
            context: "invalid complete aggregate or complement",
        });
    }
    Ok(RangeEquityResult {
        hero_equity: hero,
        villain_equity: villain,
        compatible_positive_count: count,
        completed_exact_matchups: count,
    })
}

#[cfg(test)]
mod aggregation_tests {
    use super::*;
    use crate::cards::Card;
    use crate::combos::all_combos;
    use std::cell::Cell;
    use std::error::Error;
    use std::time::Duration;

    fn hand(a: &str, b: &str) -> Combo {
        Combo::new(Card::parse(a).unwrap(), Card::parse(b).unwrap()).unwrap()
    }
    fn hero() -> Combo {
        hand("Ac", "Ad")
    }
    fn distribution(entries: &[(Combo, f64)]) -> ConditionedRange {
        WeightedRange::try_from_entries(entries)
            .unwrap()
            .conditioned_for(hero())
            .unwrap()
    }
    fn near(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= NORMALIZATION_TOLERANCE,
            "{actual} != {expected}"
        );
    }

    #[test]
    fn independent_rational_averages_and_complements() {
        let a = hand("2c", "3d");
        let b = hand("4h", "5s");
        let range = distribution(&[(a, 2.0), (b, 3.0)]);
        let result = aggregate_conditioned(&range, |v| Ok(if v == a { 0.8 } else { 0.3 })).unwrap();
        near(result.hero_equity(), 0.5);
        near(result.villain_equity(), 0.5);
        println!(
            "PE3_SYNTHETIC two-hand expected=0.5 observed={:.17} complement={:.17}",
            result.hero_equity(),
            result.villain_equity()
        );
        assert_eq!(result.compatible_positive_count(), 2);
        assert_eq!(result.completed_exact_matchups(), 2);
        let range = distribution(&[(a, 1.0), (b, 3.0)]);
        let result = aggregate_conditioned(&range, |v| Ok(if v == a { 1.0 } else { 0.0 })).unwrap();
        assert_eq!(result.hero_equity(), 0.25);
        assert_eq!(result.villain_equity(), 0.75);
        println!(
            "PE3_SYNTHETIC unequal expected=0.25 observed={:.17} complement={:.17}",
            result.hero_equity(),
            result.villain_equity()
        );
    }

    #[test]
    fn blockers_are_never_requested_and_canonical_permutations_are_bit_identical() {
        let blocked = hand("Ac", "Kc");
        let aces = hand("Ah", "As");
        let kings = hand("Kd", "Ks");
        let mut entries = vec![(blocked, 5.0), (aces, 2.0), (kings, 3.0)];
        let mut expected = None;
        for _ in 0..3 {
            for input in [entries.clone(), entries.iter().copied().rev().collect()] {
                let range = distribution(&input);
                for _ in 0..2 {
                    let mut visited = Vec::new();
                    let result = aggregate_conditioned(&range, |v| {
                        assert_ne!(v, blocked);
                        visited.push(v);
                        Ok(if v == aces { 0.5 } else { 0.8 })
                    })
                    .unwrap();
                    assert_eq!(visited, vec![kings, aces]);
                    near(result.hero_equity(), 0.68);
                    near(result.villain_equity(), 0.32);
                    if expected.is_none() {
                        println!(
                            "PE3_SYNTHETIC blockers expected=0.68 observed={:.17} complement={:.17}",
                            result.hero_equity(),
                            result.villain_equity()
                        );
                    }
                    assert_eq!(
                        *expected.get_or_insert(result.hero_equity().to_bits()),
                        result.hero_equity().to_bits()
                    );
                }
            }
            entries.rotate_left(1);
        }
    }

    #[test]
    fn entire_workload_budget_preflight_makes_zero_provider_calls_on_rejection() {
        let flag = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(60);
        let a = hand("2c", "3d");
        let b = hand("4h", "5s");
        let one = WeightedRange::try_from_entries(&[(a, 1.0)]).unwrap();
        let two = WeightedRange::try_from_entries(&[(a, 1.0), (b, 1.0)]).unwrap();
        let full =
            WeightedRange::try_from_entries(&all_combos().map(|v| (v, 1.0)).collect::<Vec<_>>())
                .unwrap();
        for (range, max, required) in [(&one, 0, 1), (&two, 1, 2), (&full, 1, 1225)] {
            let control = RangeEquityControl::new(&flag, deadline, max).unwrap();
            let calls = Cell::new(0);
            let result = evaluate_with_provider(hero(), range, &control, |_| {
                calls.set(calls.get() + 1);
                Ok(0.5)
            });
            assert!(
                matches!(result,Err(RangeEvaluationError::MatchupBudgetExceeded {required:r,permitted:p}) if r==required && p==max)
            );
            assert_eq!(calls.get(), 0);
        }
        assert!(matches!(
            RangeEquityControl::new(&flag, deadline, 2),
            Err(RangeEvaluationError::UnapprovedRequestedMatchups {
                requested: 2,
                approved: 1
            })
        ));
        // Internal malformed control cannot bypass the redundant request preflight.
        let forged = RangeEquityControl {
            equity: EquityControl::new(&flag, deadline),
            cancelled: &flag,
            deadline,
            max_matchups: 2,
        };
        let calls = Cell::new(0);
        assert!(matches!(
            evaluate_with_provider(hero(), &two, &forged, |_| {
                calls.set(1);
                Ok(0.5)
            }),
            Err(RangeEvaluationError::UnapprovedRequestedMatchups { .. })
        ));
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn approved_single_synthetic_matchup_has_probability_one_and_identity_equity() {
        let flag = AtomicBool::new(false);
        let control =
            RangeEquityControl::new(&flag, Instant::now() + Duration::from_secs(60), 1).unwrap();
        let a = hand("2c", "3d");
        let range = WeightedRange::try_from_entries(&[
            (a, 7.0),
            (hand("Ac", "Kc"), 100.0),
            (hand("4h", "5s"), 0.0),
        ])
        .unwrap();
        assert_eq!(
            range.conditioned_for(hero()).unwrap().entries(),
            &[(a, 1.0)]
        );
        for equity in [0.0, f64::from_bits(1), 0.37, 1.0 - f64::EPSILON, 1.0] {
            let mut calls = 0;
            let result = evaluate_with_provider(hero(), &range, &control, |v| {
                assert_eq!(v, a);
                calls += 1;
                Ok(equity)
            })
            .unwrap();
            assert_eq!(calls, 1);
            assert_eq!(result.hero_equity().to_bits(), equity.to_bits());
            assert_eq!(result.compatible_positive_count(), 1);
            assert_eq!(result.completed_exact_matchups(), 1);
            near(result.hero_equity() + result.villain_equity(), 1.0);
        }
    }

    #[test]
    fn failed_provider_preserves_typed_errors_and_never_returns_a_partial_aggregate() {
        let a = hand("2c", "3d");
        let b = hand("4h", "5s");
        let range = distribution(&[(a, 1.0), (b, 1.0)]);
        for cause in [
            EquityError::Cancelled {
                completed_boards: 7,
            },
            EquityError::DeadlineExceeded {
                completed_boards: 11,
            },
            EquityError::BoardCountMismatch {
                expected: 1712304,
                observed: 3,
            },
        ] {
            let mut calls = 0;
            let mut cause = Some(cause);
            let error = aggregate_conditioned(&range, |villain| {
                calls += 1;
                if calls == 1 {
                    Ok(0.5)
                } else {
                    Err(RangeEvaluationError::ExactMatchup {
                        villain,
                        source: cause.take().unwrap(),
                    })
                }
            })
            .unwrap_err();
            assert_eq!(calls, 2);
            assert!(
                error
                    .source()
                    .unwrap()
                    .downcast_ref::<EquityError>()
                    .is_some()
            );
            assert!(matches!(error,RangeEvaluationError::ExactMatchup{villain,..} if villain==b));
        }
    }

    #[test]
    fn request_cancellation_and_deadline_are_checked_before_and_after_provider() {
        let a = hand("2c", "3d");
        let range = WeightedRange::try_from_entries(&[(a, 1.0)]).unwrap();
        let flag = AtomicBool::new(true);
        let control =
            RangeEquityControl::new(&flag, Instant::now() - Duration::from_secs(1), 1).unwrap();
        let calls = Cell::new(0);
        assert!(matches!(
            evaluate_with_provider(hero(), &range, &control, |_| {
                calls.set(1);
                Ok(0.5)
            }),
            Err(RangeEvaluationError::Cancelled {
                completed_matchups: 0
            })
        ));
        assert_eq!(calls.get(), 0);
        flag.store(false, Ordering::Relaxed);
        assert!(matches!(
            evaluate_with_provider(hero(), &range, &control, |_| {
                calls.set(1);
                Ok(0.5)
            }),
            Err(RangeEvaluationError::DeadlineExceeded {
                completed_matchups: 0
            })
        ));
        assert_eq!(calls.get(), 0);
        let control =
            RangeEquityControl::new(&flag, Instant::now() + Duration::from_secs(60), 1).unwrap();
        assert!(matches!(
            evaluate_with_provider(hero(), &range, &control, |_| {
                flag.store(true, Ordering::Relaxed);
                Ok(0.5)
            }),
            Err(RangeEvaluationError::Cancelled {
                completed_matchups: 1
            })
        ));
        flag.store(false, Ordering::Relaxed);
        let control =
            RangeEquityControl::new(&flag, Instant::now() + Duration::from_secs(1), 1).unwrap();
        assert!(matches!(
            evaluate_with_provider(hero(), &range, &control, |_| {
                std::thread::sleep(
                    control.deadline.saturating_duration_since(Instant::now())
                        + Duration::from_millis(1),
                );
                Ok(0.5)
            }),
            Err(RangeEvaluationError::DeadlineExceeded {
                completed_matchups: 1
            })
        ));
    }

    #[test]
    fn request_provider_errors_preserve_structured_causes_and_nested_sources() {
        let flag = AtomicBool::new(false);
        let control =
            RangeEquityControl::new(&flag, Instant::now() + Duration::from_secs(60), 1).unwrap();
        let opponent = hand("2c", "3d");
        let range = WeightedRange::try_from_entries(&[(opponent, 1.0)]).unwrap();
        for cause in [
            EquityError::Cancelled {
                completed_boards: 7,
            },
            EquityError::DeadlineExceeded {
                completed_boards: 11,
            },
            EquityError::EvaluatorFailure {
                source: crate::evaluator::EvalError::DuplicateCard(Card::parse("2c").unwrap()),
                board: [Card::parse("2c").unwrap(); 5],
            },
        ] {
            let mut cause = Some(cause);
            let error =
                evaluate_with_provider(hero(), &range, &control, |_| Err(cause.take().unwrap()))
                    .unwrap_err();
            let source = error
                .source()
                .unwrap()
                .downcast_ref::<EquityError>()
                .unwrap();
            match source {
                EquityError::Cancelled { completed_boards } => assert_eq!(*completed_boards, 7),
                EquityError::DeadlineExceeded { completed_boards } => {
                    assert_eq!(*completed_boards, 11)
                }
                EquityError::EvaluatorFailure { .. } => assert!(
                    source
                        .source()
                        .unwrap()
                        .downcast_ref::<crate::evaluator::EvalError>()
                        .is_some()
                ),
                other => panic!("unexpected {other}"),
            }
            assert!(
                matches!(error,RangeEvaluationError::ExactMatchup{villain,..} if villain==opponent)
            );
        }
    }

    #[test]
    fn invalid_pair_equities_and_underflowing_contributions_fail_closed() {
        let a = hand("2c", "3d");
        let range = distribution(&[(a, 1.0)]);
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.1] {
            assert!(
                matches!(aggregate_conditioned(&range,|_|Ok(value)),Err(RangeEvaluationError::InvalidPairEquity{villain,..}) if villain==a)
            );
        }
        let tiny = distribution(&[(a, f64::from_bits(1)), (hand("4h", "5s"), 1.0)]);
        assert!(matches!(
            aggregate_conditioned(&tiny, |v| Ok(if v == a { 0.25 } else { 0.0 })),
            Err(RangeEvaluationError::NumericalInvariantViolation { .. })
        ));
    }

    #[test]
    fn invalid_probabilities_and_aggregate_values_never_get_clamped() {
        let a = hand("2c", "3d");
        for p in [f64::NAN, f64::INFINITY, -0.1, 0.0, 1.1, 0.7] {
            let range = ConditionedRange {
                hero: hero(),
                entries: vec![(a, p)],
            };
            let mut calls = 0;
            assert!(
                aggregate_conditioned(&range, |_| {
                    calls += 1;
                    Ok(0.5)
                })
                .is_err()
            );
            assert_eq!(calls, 0);
        }
    }

    #[test]
    fn invalid_final_aggregate_and_empty_publication_fail_closed() {
        for equity in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            -f64::EPSILON,
            1.0 + f64::EPSILON,
        ] {
            assert!(matches!(
                checked_aggregate(equity, 1),
                Err(RangeEvaluationError::NumericalInvariantViolation { .. })
            ));
        }
        assert!(checked_aggregate(0.5, 0).is_err());
    }

    #[test]
    fn compensated_aggregate_retains_small_positive_contributions() {
        let range = ConditionedRange {
            hero: hero(),
            entries: all_combos()
                .filter(|v| v.compatible(hero()))
                .enumerate()
                .map(|(i, v)| {
                    (
                        v,
                        if i == 0 {
                            1.0 - 1224.0 * 2_f64.powi(-55)
                        } else {
                            2_f64.powi(-55)
                        },
                    )
                })
                .collect(),
        };
        let first = range.entries()[0].0;
        let result =
            aggregate_conditioned(&range, |v| Ok(if v == first { 0.5 } else { 1.0 })).unwrap();
        // 0.5*(1-1224*2^-55)+1224*2^-55 = 0.5+612*2^-55.
        assert_eq!(result.hero_equity(), 0.5 + 612.0 * 2_f64.powi(-55));
        let tiny = distribution(&[
            (hand("2c", "3d"), 2_f64.powi(-1000)),
            (hand("4h", "5s"), 1.0),
        ]);
        let result =
            aggregate_conditioned(&tiny, |v| Ok(if v == hand("2c", "3d") { 1.0 } else { 0.0 }))
                .unwrap();
        assert_eq!(result.hero_equity(), 2_f64.powi(-1000));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combos::all_combos;

    #[test]
    fn invalid_probability_states_fail_closed_without_clamping() {
        let combo = all_combos().next().unwrap();
        for weight in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 0.0, 1.1] {
            assert!(matches!(
                validate_probabilities(&[(combo, weight)]),
                Err(RangeEquityError::NumericalInvariantViolation { .. })
            ));
        }
        assert!(validate_probabilities(&[]).is_err());
        assert!(validate_probabilities(&[(combo, 0.75)]).is_err());
        assert_eq!(validate_probabilities(&[(combo, 1.0)]), Ok(()));
    }

    #[test]
    fn probability_sum_tolerance_is_fixed_and_not_widened_on_failure() {
        let combo = all_combos().next().unwrap();
        assert_eq!(NORMALIZATION_TOLERANCE, 1e-12);
        assert!(validate_probabilities(&[(combo, 1.0 - 0.5e-12)]).is_ok());
        assert!(validate_probabilities(&[(combo, 1.0 - 2e-12)]).is_err());
    }
}
