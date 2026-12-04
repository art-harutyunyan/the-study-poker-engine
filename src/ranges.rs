//! Validated source weights and blocker-conditioned opponent probabilities.
use crate::combos::Combo;
use std::fmt;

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
