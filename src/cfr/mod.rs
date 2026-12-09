//! Binary CFR mathematics; action order is supplied by the game.
//! Supplied Q already contains opponent-and-chance reach, in net chip units.
use std::fmt;

const TAU_P: f64 = 1e-12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CfrError {
    InvalidProbability,
    InvalidNormalization,
    InvalidOwnReach,
    NonfiniteActionValue,
    NonfiniteRegret,
    ArithmeticOverflow,
    NumericalDynamicRangeUnsupported,
    LostRequiredIncrement,
    UpdateCountLimit,
}
impl fmt::Display for CfrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CFR mathematics: {self:?}")
    }
}
impl std::error::Error for CfrError {}

fn finite(value: f64) -> Result<f64, CfrError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(CfrError::ArithmeticOverflow)
    }
}

// Magnitude-ordered FastTwoSum: an error-free expansion of a+b (no overflow).
fn two_sum(a: f64, b: f64) -> Result<(f64, f64), CfrError> {
    let (a, b) = if a.abs() >= b.abs() { (a, b) } else { (b, a) };
    let sum = finite(a + b)?;
    let residual = finite(b - finite(sum - a)?)?;
    Ok((sum, residual))
}

fn product(a: f64, b: f64) -> Result<f64, CfrError> {
    let value = finite(a * b)?;
    if a != 0.0 && b != 0.0 && value == 0.0 {
        return Err(CfrError::NumericalDynamicRangeUnsupported);
    }
    Ok(value)
}

fn divide(a: f64, b: f64) -> Result<f64, CfrError> {
    let value = finite(a / b)?;
    if a != 0.0 && value == 0.0 {
        return Err(CfrError::NumericalDynamicRangeUnsupported);
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BinaryStrategy([f64; 2]);
impl BinaryStrategy {
    /// External pair: validate BOTH scalars and sum, then retain action 0 and
    /// derive its complement, per ADR-0005. Tolerance never relaxes scalar bounds.
    pub fn new(probabilities: [f64; 2]) -> Result<Self, CfrError> {
        Self::internal(probabilities)?;
        Ok(Self([probabilities[0], 1.0 - probabilities[0]]))
    }
    pub fn uniform() -> Self {
        Self([0.5, 0.5])
    }
    pub fn probabilities(self) -> [f64; 2] {
        self.0
    }
    // Computed ratios are validated independently. Complement subtraction here
    // would erase small positive mass when the dominant side rounds to one.
    fn internal(probabilities: [f64; 2]) -> Result<Self, CfrError> {
        if probabilities
            .iter()
            .any(|p| !p.is_finite() || !(0.0..=1.0).contains(p))
        {
            return Err(CfrError::InvalidProbability);
        }
        if (probabilities[0] + probabilities[1] - 1.0).abs() > TAU_P {
            return Err(CfrError::InvalidNormalization);
        }
        Ok(Self(probabilities))
    }
}

/// Signed inputs remain untouched; only matching takes positive parts.
pub fn regret_match(regrets: [f64; 2]) -> Result<BinaryStrategy, CfrError> {
    if regrets.iter().any(|r| !r.is_finite()) {
        return Err(CfrError::NonfiniteRegret);
    }
    let positive = regrets.map(|r| r.max(0.0));
    let maximum = positive[0].max(positive[1]);
    if maximum == 0.0 {
        return Ok(BinaryStrategy::uniform());
    }
    let weights = [divide(positive[0], maximum)?, divide(positive[1], maximum)?];
    let (sum, residual) = two_sum(weights[0], weights[1])?;
    let mass = finite(sum + residual)?;
    BinaryStrategy::internal([divide(weights[0], mass)?, divide(weights[1], mass)?])
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CounterfactualEvaluation {
    value: f64,
    regrets: [f64; 2],
}
impl CounterfactualEvaluation {
    pub fn new(strategy: BinaryStrategy, q: [f64; 2]) -> Result<Self, CfrError> {
        if q.iter().any(|v| !v.is_finite()) {
            return Err(CfrError::NonfiniteActionValue);
        }
        let p = strategy.0;
        let terms = [product(p[0], q[0]), product(p[1], q[1])];
        let value = match terms {
            [Ok(a), Ok(b)] => {
                let (hi, lo) = two_sum(a, b)?;
                finite(hi + lo)?
            }
            // Rescue a representable mean/cancellation when individual products
            // underflow: reduce in max-|Q| units, then restore chip units once.
            [Err(CfrError::NumericalDynamicRangeUnsupported), _]
            | [_, Err(CfrError::NumericalDynamicRangeUnsupported)] => {
                let scale = q[0].abs().max(q[1].abs());
                let a = product(p[0], divide(q[0], scale)?)?;
                let b = product(p[1], divide(q[1], scale)?)?;
                let (hi, lo) = two_sum(a, b)?;
                product(finite(hi + lo)?, scale)?
            }
            [Err(e), _] | [_, Err(e)] => return Err(e),
        };
        let regrets = [finite(q[0] - value)?, finite(q[1] - value)?];
        // Scale before checking weighted zero to avoid an overflowing bound.
        // Product/sum/subtraction rounding is relative to Q, not the possibly
        // cancelling regrets. 16*EPS bounds these few rounded operations in
        // normal arithmetic; tau_p accounts only for normalization error.
        // This check can reject unsupported subnormal accuracy and establishes
        // no solver-wide guarantee.
        let scale = q[0].abs().max(q[1].abs());
        if scale > 0.0 {
            let weighted = p[0] * (regrets[0] / scale) + p[1] * (regrets[1] / scale);
            if weighted.abs() > TAU_P + 16.0 * f64::EPSILON {
                return Err(CfrError::NumericalDynamicRangeUnsupported);
            }
        }
        Ok(Self { value, regrets })
    }
    pub fn value(self) -> f64 {
        self.value
    }
    pub fn regrets(self) -> [f64; 2] {
        self.regrets
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Accumulator {
    hi: f64,
    lo: f64,
}
impl Accumulator {
    // Every two_sum is exact. Reject a nonzero third component rather than
    // rounding it away: two components are finite precision, not arbitrary
    // precision. An unchanged leading readout can still retain a changed lo.
    fn added(self, value: f64) -> Result<Self, CfrError> {
        let (s, e) = two_sum(self.hi, value)?;
        let (t, f) = two_sum(self.lo, e)?;
        let (h, l) = two_sum(s, t)?;
        let (l, tail) = two_sum(l, f)?;
        if tail != 0.0 {
            return Err(CfrError::LostRequiredIncrement);
        }
        let (hi, lo) = two_sum(h, l)?;
        finite(hi + lo)?;
        Ok(Self { hi, lo })
    }
    fn total(self) -> f64 {
        self.hi + self.lo
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CumulativeRegrets([Accumulator; 2]);
impl CumulativeRegrets {
    pub fn new(values: [f64; 2]) -> Result<Self, CfrError> {
        if values.iter().any(|r| !r.is_finite()) {
            return Err(CfrError::NonfiniteRegret);
        }
        Ok(Self(values.map(|hi| Accumulator { hi, lo: 0.0 })))
    }
    /// Rounded readouts of the retained two-component signed expansions.
    pub fn values(self) -> [f64; 2] {
        self.0.map(Accumulator::total)
    }
    /// Immutable candidate: neither component is published on failure.
    pub fn accumulated(self, increments: [f64; 2]) -> Result<Self, CfrError> {
        if increments.iter().any(|r| !r.is_finite()) {
            return Err(CfrError::NonfiniteRegret);
        }
        Ok(Self([
            self.0[0].added(increments[0])?,
            self.0[1].added(increments[1])?,
        ]))
    }
    pub fn strategy(self) -> Result<BinaryStrategy, CfrError> {
        regret_match(self.values())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AverageStrategy {
    UndefinedAverage,
    Defined(BinaryStrategy),
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AverageAccumulator {
    numerator: [Accumulator; 2],
    denominator: Accumulator,
}
impl AverageAccumulator {
    /// Accumulates a frozen strategy with own reach only; no iteration weighting.
    pub fn accumulated(self, strategy: BinaryStrategy, own_reach: f64) -> Result<Self, CfrError> {
        if !own_reach.is_finite() || !(0.0..=1.0).contains(&own_reach) {
            return Err(CfrError::InvalidOwnReach);
        }
        let p = strategy.0;
        let candidate = Self {
            numerator: [
                self.numerator[0].added(product(own_reach, p[0])?)?,
                self.numerator[1].added(product(own_reach, p[1])?)?,
            ],
            denominator: self.denominator.added(own_reach)?,
        };
        candidate.average()?;
        Ok(candidate)
    }
    pub fn numerator(self) -> [f64; 2] {
        self.numerator.map(Accumulator::total)
    }
    pub fn denominator(self) -> f64 {
        self.denominator.total()
    }
    pub fn average(self) -> Result<AverageStrategy, CfrError> {
        let denominator = self.denominator();
        if denominator == 0.0 {
            return Ok(AverageStrategy::UndefinedAverage);
        }
        let numerator = self.numerator();
        Ok(AverageStrategy::Defined(BinaryStrategy::internal([
            divide(numerator[0], denominator)?,
            divide(numerator[1], denominator)?,
        ])?))
    }
}

/// Structural representation ceiling, not a runtime or numerical accuracy budget.
pub const MAX_LOCAL_UPDATES: u64 = (1_u64 << 53) - 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalCfrState {
    regrets: CumulativeRegrets,
    average: AverageAccumulator,
    current: BinaryStrategy,
    completed: u64,
}
impl Default for LocalCfrState {
    fn default() -> Self {
        Self {
            regrets: CumulativeRegrets::default(),
            average: AverageAccumulator::default(),
            current: BinaryStrategy::uniform(),
            completed: 0,
        }
    }
}
impl LocalCfrState {
    /// Starts a local state from validated signed regrets, with no average history.
    pub fn new(regrets: CumulativeRegrets) -> Result<Self, CfrError> {
        Ok(Self {
            regrets,
            current: regrets.strategy()?,
            ..Self::default()
        })
    }
    pub fn regrets(self) -> CumulativeRegrets {
        self.regrets
    }
    pub fn averages(self) -> AverageAccumulator {
        self.average
    }
    pub fn current(self) -> BinaryStrategy {
        self.current
    }
    /// Local information-set updates, NOT a global simultaneous solver count.
    pub fn completed_updates(self) -> u64 {
        self.completed
    }
    /// Validates a complete immutable successor, including the next strategy.
    /// Future traversal must freeze BOTH players and publish all candidates
    /// together; this primitive does not coordinate global iteration atomicity.
    pub fn candidate_update(
        &self,
        q: [f64; 2],
        own_reach: f64,
    ) -> Result<(Self, LocalUpdate), CfrError> {
        let completed = self
            .completed
            .checked_add(1)
            .filter(|n| *n <= MAX_LOCAL_UPDATES)
            .ok_or(CfrError::UpdateCountLimit)?;
        let evaluation = CounterfactualEvaluation::new(self.current, q)?;
        let regrets = self.regrets.accumulated(evaluation.regrets)?;
        let average = self.average.accumulated(self.current, own_reach)?;
        let current = regrets.strategy()?;
        Ok((
            Self {
                regrets,
                average,
                current,
                completed,
            },
            LocalUpdate {
                used: self.current,
                evaluation,
            },
        ))
    }
    pub fn try_update(&mut self, q: [f64; 2], own_reach: f64) -> Result<LocalUpdate, CfrError> {
        let (next, report) = self.candidate_update(q, own_reach)?;
        *self = next;
        Ok(report)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalUpdate {
    used: BinaryStrategy,
    evaluation: CounterfactualEvaluation,
}
impl LocalUpdate {
    pub fn used_strategy(self) -> BinaryStrategy {
        self.used
    }
    pub fn evaluation(self) -> CounterfactualEvaluation {
        self.evaluation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compensated_increment_retained_then_recovered() {
        let a = Accumulator {
            hi: 2_f64.powi(100),
            lo: 0.0,
        }
        .added(1.0)
        .unwrap();
        assert_eq!(a.hi, 2_f64.powi(100));
        assert_eq!(a.lo, 1.0);
        assert_eq!(a.added(-2_f64.powi(100)).unwrap().total(), 1.0);
    }

    #[test]
    fn unretained_third_component_is_an_error_and_local_state_is_unchanged() {
        let a = Accumulator {
            hi: 2_f64.powi(100),
            lo: 1.0,
        };
        assert_eq!(
            a.added(2_f64.powi(-100)),
            Err(CfrError::LostRequiredIncrement)
        );
        let mut state = LocalCfrState::default();
        state.average.denominator = a;
        let before = state;
        assert_eq!(
            state.try_update([0.0, 0.0], 2_f64.powi(-100)),
            Err(CfrError::LostRequiredIncrement)
        );
        assert_eq!(state, before);

        let mut state =
            LocalCfrState::new(CumulativeRegrets::new([-2_f64.powi(100), 1.0]).unwrap()).unwrap();
        state.regrets.0[0].lo = 1.0;
        let before = state;
        assert_eq!(
            state.try_update([2_f64.powi(-100), 0.0], 1.0),
            Err(CfrError::LostRequiredIncrement)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn average_accumulator_overflow_preserves_local_state() {
        // Test-only representational boundary; no giant update loop or
        // unchecked public constructor is exposed.
        let mut state = LocalCfrState {
            average: AverageAccumulator {
                numerator: [Accumulator {
                    hi: f64::MAX,
                    lo: 0.0,
                }; 2],
                denominator: Accumulator {
                    hi: f64::MAX,
                    lo: f64::MAX,
                },
            },
            ..LocalCfrState::default()
        };
        let before = state;
        assert_eq!(
            state.try_update([0.0, 0.0], 1.0),
            Err(CfrError::ArithmeticOverflow)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn structural_count_boundary_is_checked_before_publication() {
        let mut state = LocalCfrState {
            completed: MAX_LOCAL_UPDATES - 1,
            ..LocalCfrState::default()
        };
        state.try_update([0.0, 0.0], 0.0).unwrap();
        assert_eq!(state.completed_updates(), MAX_LOCAL_UPDATES);
        let before = state;
        assert_eq!(
            state.try_update([0.0, 0.0], 0.0),
            Err(CfrError::UpdateCountLimit)
        );
        assert_eq!(state, before);
        state.completed = u64::MAX;
        let before = state;
        assert_eq!(
            state.try_update([0.0, 0.0], 0.0),
            Err(CfrError::UpdateCountLimit)
        );
        assert_eq!(state, before);
    }
}
