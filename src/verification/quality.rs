//! Associated independent HU quality diagnostics. No evaluation, training or promotion.
use super::best_response::{
    BestResponse, IndividualGain, ResponseError, ResponseProvenance, ResponseVerification,
    individual_gain,
};
use super::policy_value::{FrozenPolicy, PolicyValue, VerificationWorkload};
use crate::game::{GameConfig, Position};
use crate::hu_cfr::results::{
    ChipValue, ExternalCallbackActivity, ProfileRelationship, ResearchClassification,
};
use crate::hu_cfr::{Profile, ReferenceIdentity};
use std::fmt;

#[derive(Debug)]
pub enum QualityError {
    Response(ResponseError),
    Identity,
    Roles,
    CandidateTiming,
    ModelMismatch,
    InvalidEngineeringBound,
    Nonfinite,
    NumericalDynamicRangeUnsupported,
    ZeroSumInconsistency,
    GainInconsistency,
    NegativeGainOutsideEngineeringBound {
        position: Position,
        observed: f64,
        bound: f64,
    },
}
impl fmt::Display for QualityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HU quality: {self:?}")
    }
}
impl std::error::Error for QualityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Response(e) => Some(e),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricInputKind {
    Diagnostic,
    AverageCandidate,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericalStatus {
    /// Model agreement and supplied tolerances do not certify payoff, conditional
    /// ranking, selected-policy optimality or whole-game input accuracy.
    UncertifiedInputAccuracy,
}
#[derive(Debug, Clone)]
pub struct QualityMetric {
    original: FrozenPolicy,
    kind: MetricInputKind,
    baseline: [ChipValue; 2],
    responses: [ChipValue; 2],
    gains: [IndividualGain; 2],
    arithmetic: Arithmetic,
    reference: Option<ReferenceIdentity>,
    provenance: ResponseProvenance,
    engineering_bounds: Option<[f64; 2]>,
}
impl QualityMetric {
    pub fn original(&self) -> &FrozenPolicy {
        &self.original
    }
    pub fn config(&self) -> GameConfig {
        self.original.config()
    }
    pub fn input_kind(&self) -> MetricInputKind {
        self.kind
    }
    pub fn relationship(&self) -> Option<ProfileRelationship> {
        self.original.relationship()
    }
    pub fn baseline_values(&self) -> [ChipValue; 2] {
        self.baseline
    }
    pub fn responses(&self) -> [ChipValue; 2] {
        self.responses
    }
    pub fn gains(&self) -> &[IndividualGain; 2] {
        &self.gains
    }
    /// Sum of the two signed gains, in expected net chips per INITIAL hand.
    pub fn nashconv(&self) -> ChipValue {
        self.arithmetic.nash
    }
    /// Exactly the NashConv/2 convention. ChipValue's BB readout is BB/hand,
    /// not BB/100; retain PrecisionLoss rather than silently reporting zero.
    pub fn exploitability(&self) -> ChipValue {
        self.arithmetic.exploitability
    }
    pub fn response_sum(&self) -> ChipValue {
        self.arithmetic.equivalent
    }
    pub fn consistency_difference(&self) -> ChipValue {
        self.arithmetic.difference
    }
    /// Short scalar roundoff only, never overall exploitability uncertainty.
    pub fn combination_roundoff_allowance(&self) -> ChipValue {
        self.arithmetic.allowance
    }
    pub fn reference_identity(&self) -> Option<ReferenceIdentity> {
        self.reference
    }
    pub fn provenance(&self) -> ResponseProvenance {
        self.provenance
    }
    pub fn engineering_gain_bounds(&self) -> Option<[f64; 2]> {
        self.engineering_bounds
    }
    pub fn numerical_status(&self) -> NumericalStatus {
        NumericalStatus::UncertifiedInputAccuracy
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
    /// Composition only. Input evaluations retain their separate consumed work.
    pub fn workload(&self) -> VerificationWorkload {
        VerificationWorkload::default()
    }
    pub fn engine_originated_equity_calculations(&self) -> u64 {
        0
    }
    pub fn external_callback_activity(&self) -> ExternalCallbackActivity {
        ExternalCallbackActivity::Unobserved
    }
}
fn validate_originals(
    profiles: [&Profile; 3],
    timings: [Option<ProfileRelationship>; 3],
    kind: MetricInputKind,
) -> Result<(), QualityError> {
    if profiles[0] != profiles[1] || profiles[0] != profiles[2] {
        return Err(QualityError::Identity);
    }
    if timings[0] != timings[1] || timings[0] != timings[2] {
        return Err(QualityError::CandidateTiming);
    }
    if kind == MetricInputKind::AverageCandidate
        && !matches!(timings[0],Some(ProfileRelationship::AverageThroughCompleted(t)) if t>0)
    {
        return Err(QualityError::CandidateTiming);
    }
    Ok(())
}
fn matching_model(
    models: [Option<ReferenceIdentity>; 3],
) -> Result<Option<ReferenceIdentity>, QualityError> {
    let mut first = None;
    for model in models.into_iter().flatten() {
        if first.is_some_and(|old| old != model) {
            return Err(QualityError::ModelMismatch);
        }
        first = Some(model);
    }
    Ok(if models.iter().all(Option::is_some) {
        first
    } else {
        None
    })
}
fn validate_bounds(bounds: Option<[f64; 2]>) -> Result<(), QualityError> {
    if bounds.is_some_and(|b| b.iter().any(|x| !x.is_finite() || *x < 0.0)) {
        return Err(QualityError::InvalidEngineeringBound);
    }
    Ok(())
}
fn check_engineering_gains(gains: [f64; 2], bounds: Option<[f64; 2]>) -> Result<(), QualityError> {
    validate_bounds(bounds)?;
    if gains.iter().any(|x| !x.is_finite()) {
        return Err(QualityError::Nonfinite);
    }
    if let Some(bounds) = bounds {
        for (i, position) in [Position::SmallBlindButton, Position::BigBlind]
            .into_iter()
            .enumerate()
        {
            if gains[i] < -bounds[i] {
                return Err(QualityError::NegativeGainOutsideEngineeringBound {
                    position,
                    observed: gains[i],
                    bound: bounds[i],
                });
            }
        }
    }
    Ok(())
}
fn classify_provenance(
    reference: Option<ReferenceIdentity>,
    gains: [ResponseProvenance; 2],
) -> ResponseProvenance {
    if reference.is_some()
        && gains
            .iter()
            .all(|&g| g == ResponseProvenance::VerifiedSyntheticModel)
    {
        ResponseProvenance::VerifiedSyntheticModel
    } else {
        ResponseProvenance::UnverifiedPayoffModel
    }
}
#[derive(Debug, Clone)]
struct Arithmetic {
    nash: ChipValue,
    exploitability: ChipValue,
    equivalent: ChipValue,
    difference: ChipValue,
    allowance: ChipValue,
}
fn scalar(config: GameConfig, x: f64) -> Result<ChipValue, QualityError> {
    ChipValue::new(config, x).map_err(|_| QualityError::Nonfinite)
}
fn arithmetic(
    config: GameConfig,
    baseline: [f64; 2],
    responses: [f64; 2],
    gains: [f64; 2],
) -> Result<Arithmetic, QualityError> {
    if baseline
        .into_iter()
        .chain(responses)
        .chain(gains)
        .any(|x| !x.is_finite())
    {
        return Err(QualityError::Nonfinite);
    }
    if baseline[0] != -baseline[1] {
        return Err(QualityError::ZeroSumInconsistency);
    }
    if (0..2).any(|i| gains[i] != responses[i] - baseline[i]) {
        return Err(QualityError::GainInconsistency);
    }
    let nash = gains[0] + gains[1];
    let equivalent = responses[0] + responses[1];
    let difference = nash - equivalent;
    let half = nash / 2.0;
    if nash != 0.0 && half == 0.0 {
        return Err(QualityError::NumericalDynamicRangeUnsupported);
    }
    // <=8 short-expression rounding operations. gamma(16) gives slack for
    // evaluating the bound itself;16min-subnormals cover absolute gradual-
    // underflow rounding. This is not a relative-error proof for tiny inputs.
    let magnitude = baseline
        .into_iter()
        .chain(responses)
        .chain(gains)
        .map(f64::abs)
        .sum::<f64>();
    let nu = 16.0 * (f64::EPSILON / 2.0);
    let allowance = nu / (1.0 - nu) * magnitude + f64::from_bits(16);
    if !allowance.is_finite() || !difference.is_finite() {
        return Err(QualityError::Nonfinite);
    }
    if difference.abs() > allowance {
        return Err(QualityError::ZeroSumInconsistency);
    }
    Ok(Arithmetic {
        nash: scalar(config, nash)?,
        exploitability: scalar(config, half)?,
        equivalent: scalar(config, equivalent)?,
        difference: scalar(config, difference)?,
        allowance: scalar(config, allowance)?,
    })
}
/// Pure composition of a baseline and two mandatory sealed response/check pairs.
/// Engineering bounds never certify candidate uncertainty or imply acceptance.
pub fn compose_diagnostic(
    baseline: &PolicyValue,
    sb: &BestResponse,
    sb_check: &ResponseVerification,
    bb: &BestResponse,
    bb_check: &ResponseVerification,
    engineering_bounds: Option<[f64; 2]>,
) -> Result<QualityMetric, QualityError> {
    compose(
        baseline,
        sb,
        sb_check,
        bb,
        bb_check,
        engineering_bounds,
        MetricInputKind::Diagnostic,
    )
}
/// Requires actual retained average timing, not merely equal probability vectors.
/// A valid average input is still research-only and has uncertified input error.
pub fn compose_average_candidate(
    baseline: &PolicyValue,
    sb: &BestResponse,
    sb_check: &ResponseVerification,
    bb: &BestResponse,
    bb_check: &ResponseVerification,
    engineering_bounds: Option<[f64; 2]>,
) -> Result<QualityMetric, QualityError> {
    compose(
        baseline,
        sb,
        sb_check,
        bb,
        bb_check,
        engineering_bounds,
        MetricInputKind::AverageCandidate,
    )
}
fn compose(
    baseline: &PolicyValue,
    sb: &BestResponse,
    sb_check: &ResponseVerification,
    bb: &BestResponse,
    bb_check: &ResponseVerification,
    engineering_bounds: Option<[f64; 2]>,
    kind: MetricInputKind,
) -> Result<QualityMetric, QualityError> {
    validate_bounds(engineering_bounds)?;
    if sb.position() != Position::SmallBlindButton || bb.position() != Position::BigBlind {
        return Err(QualityError::Roles);
    }
    validate_originals(
        [
            baseline.profile(),
            sb.original().profile(),
            bb.original().profile(),
        ],
        [
            baseline.relationship(),
            sb.original().relationship(),
            bb.original().relationship(),
        ],
        kind,
    )?;
    let reference = matching_model([
        baseline.reference_identity(),
        sb.reference_identity(),
        bb.reference_identity(),
    ])?;
    let gains = [
        individual_gain(sb, baseline, sb_check, engineering_bounds.map(|x| x[0]))
            .map_err(QualityError::Response)?,
        individual_gain(bb, baseline, bb_check, engineering_bounds.map(|x| x[1]))
            .map_err(QualityError::Response)?,
    ];
    let provenance = classify_provenance(reference, [gains[0].provenance(), gains[1].provenance()]);
    check_engineering_gains(
        [gains[0].gain().chips(), gains[1].gain().chips()],
        engineering_bounds,
    )?;
    let baseline_values = baseline.values();
    let responses = [sb.value(), bb.value()];
    let arithmetic = arithmetic(
        sb.config(),
        baseline_values.map(ChipValue::chips),
        responses.map(ChipValue::chips),
        [gains[0].gain().chips(), gains[1].gain().chips()],
    )?;
    Ok(QualityMetric {
        original: sb.original().clone(),
        kind,
        baseline: baseline_values,
        responses,
        gains,
        arithmetic,
        reference,
        provenance,
        engineering_bounds,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfr::{BinaryStrategy, regret_match};
    use crate::game::SeatId;
    use crate::hu_cfr::results::{BbConversion, DeclaredSource, ProfileTarget, ResearchResult};
    use crate::hu_cfr::{HuSolver, InformationSets, ReferenceModel};
    fn cfg() -> GameConfig {
        GameConfig::new(SeatId::new(1), SeatId::new(2), 1000, 50, 100).unwrap()
    }
    #[test]
    fn scalar_fixtures_preserve_signed_values_and_reject_material_engineering_discrepancy() {
        for (w, b, expected) in [
            ([0.0, 0.0], [0.0, 0.0], [0.0, 0.0]),
            ([-10.0, 10.0], [20.0, 115.0], [135.0, 67.5]),
            ([0.0, 0.0], [25.0, 25.0], [50.0, 25.0]),
            ([-50.0, 50.0], [-50.0, 125.0], [75.0, 37.5]),
            ([-87.5, 87.5], [-50.0, 125.0], [75.0, 37.5]),
            ([-250.0 / 3.0, 250.0 / 3.0], [-50.0, 100.0], [50.0, 25.0]),
        ] {
            let gains = [b[0] - w[0], b[1] - w[1]];
            let r = arithmetic(cfg(), w, b, gains).unwrap();
            assert!((r.nash.chips() - expected[0]).abs() <= 1e-12);
            assert!((r.exploitability.chips() - expected[1]).abs() <= 1e-12);
            assert!(r.difference.chips().abs() <= r.allowance.chips());
        }
        let r = arithmetic(cfg(), [0.0, 0.0], [-1e-8, 0.0], [-1e-8, 0.0]).unwrap();
        assert_eq!(r.nash.chips(), -1e-8);
        assert_eq!(r.exploitability.chips(), -5e-9);
        check_engineering_gains([-1e-8, 0.0], Some([1e-7; 2])).unwrap();
        assert!(matches!(
            check_engineering_gains([-1e-8, 0.0], Some([1e-9; 2])),
            Err(QualityError::NegativeGainOutsideEngineeringBound { .. })
        ));
        check_engineering_gains([-1.0, 0.0], None).unwrap();
    }
    #[test]
    fn units_and_invalid_arithmetic_preserve_precision_loss_and_typed_failures() {
        for config in [
            GameConfig::new(SeatId::new(1), SeatId::new(2), 3, 1, 2).unwrap(),
            cfg(),
            GameConfig::new(SeatId::new(1), SeatId::new(2), 101, 3, 7).unwrap(),
            GameConfig::new(SeatId::new(1), SeatId::new(2), 1 << 52, 3, 7).unwrap(),
        ] {
            let s = config.starting_stack() as f64;
            let r = arithmetic(config, [0.0, 0.0], [s, s], [s, s]).unwrap();
            assert_eq!(r.nash.chips(), 2.0 * s);
            assert_eq!(r.exploitability.chips(), s);
            assert_eq!(
                r.exploitability.big_blinds(),
                BbConversion::Value(s / config.posted_blind(Position::BigBlind) as f64)
            );
        }
        let r = arithmetic(cfg(), [0.0, 0.0], [30.0, 105.0], [30.0, 105.0]).unwrap();
        assert_eq!(r.nash.big_blinds(), BbConversion::Value(1.35));
        assert_eq!(r.exploitability.big_blinds(), BbConversion::Value(0.675));
        let tiny = f64::from_bits(2);
        let r = arithmetic(cfg(), [0.0, 0.0], [tiny, 0.0], [tiny, 0.0]).unwrap();
        assert_eq!(r.exploitability.chips(), f64::from_bits(1));
        assert_eq!(r.exploitability.big_blinds(), BbConversion::PrecisionLoss);
        assert!(matches!(
            arithmetic(
                cfg(),
                [0.0, 0.0],
                [f64::from_bits(1), 0.0],
                [f64::from_bits(1), 0.0]
            ),
            Err(QualityError::NumericalDynamicRangeUnsupported)
        ));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(matches!(
                arithmetic(cfg(), [0.0, 0.0], [bad, 0.0], [bad, 0.0]),
                Err(QualityError::Nonfinite)
            ));
            assert!(matches!(
                validate_bounds(Some([bad, 0.0])),
                Err(QualityError::InvalidEngineeringBound)
            ));
        }
        assert!(validate_bounds(Some([-1.0, 0.0])).is_err());
        assert!(arithmetic(cfg(), [0.0, 0.0], [f64::MAX; 2], [f64::MAX; 2]).is_err());
        assert!(matches!(
            arithmetic(cfg(), [1.0, -2.0], [0.0; 2], [0.0; 2]),
            Err(QualityError::ZeroSumInconsistency)
        ));
        assert!(matches!(
            arithmetic(cfg(), [0.0; 2], [1.0; 2], [2.0; 2]),
            Err(QualityError::GainInconsistency)
        ));
    }
    #[test]
    fn sealed_metadata_checks_distinguish_components_timing_and_actual_models() {
        let index = InformationSets::new(cfg());
        let p = Profile::uniform(index.clone());
        let average = Some(ProfileRelationship::AverageThroughCompleted(1));
        validate_originals([&p; 3], [average; 3], MetricInputKind::AverageCandidate).unwrap();
        for timing in [
            None,
            Some(ProfileRelationship::CurrentAfterCompleted(1)),
            Some(ProfileRelationship::LastUsedIteration(1)),
            Some(ProfileRelationship::AverageThroughCompleted(0)),
        ] {
            assert!(matches!(
                validate_originals([&p; 3], [timing; 3], MetricInputKind::AverageCandidate),
                Err(QualityError::CandidateTiming)
            ));
        }
        assert!(
            validate_originals(
                [&p; 3],
                [
                    average,
                    average,
                    Some(ProfileRelationship::AverageThroughCompleted(2))
                ],
                MetricInputKind::Diagnostic
            )
            .is_err()
        );
        assert!(
            validate_originals(
                [&p; 3],
                [
                    average,
                    average,
                    Some(ProfileRelationship::CurrentAfterCompleted(1))
                ],
                MetricInputKind::Diagnostic
            )
            .is_err()
        );
        let tiny_fold = regret_match([f64::from_bits(1), 1.0]).unwrap();
        let profiles = [BinaryStrategy::new([0.0, 1.0]).unwrap(), tiny_fold].map(|first| {
            Profile::new(
                index.clone(),
                index.keys().iter().enumerate().map(|(i, k)| {
                    (
                        k.clone(),
                        if i == 0 {
                            first
                        } else {
                            BinaryStrategy::uniform()
                        },
                    )
                }),
            )
            .unwrap()
        });
        assert_eq!(
            profiles[0]
                .strategy(&index.keys()[0])
                .unwrap()
                .probabilities()[1],
            profiles[1]
                .strategy(&index.keys()[0])
                .unwrap()
                .probabilities()[1]
        );
        assert!(matches!(
            validate_originals(
                [&profiles[0], &profiles[0], &profiles[1]],
                [None; 3],
                MetricInputKind::Diagnostic
            ),
            Err(QualityError::Identity)
        ));
        let a = ReferenceModel::constant(cfg(), 0.0).unwrap().identity();
        let b = ReferenceModel::constant(cfg(), -200.0).unwrap().identity();
        assert!(matches!(
            matching_model([Some(a), Some(b), Some(a)]),
            Err(QualityError::ModelMismatch)
        ));
        assert!(matches!(
            matching_model([None, Some(a), Some(b)]),
            Err(QualityError::ModelMismatch)
        ));
        assert_eq!(matching_model([Some(a), None, Some(a)]).unwrap(), None);
        assert_eq!(matching_model([Some(a); 3]).unwrap(), Some(a));
        assert_eq!(
            classify_provenance(None, [ResponseProvenance::VerifiedSyntheticModel; 2]),
            ResponseProvenance::UnverifiedPayoffModel
        );
        assert_eq!(
            classify_provenance(
                Some(a),
                [
                    ResponseProvenance::VerifiedSyntheticModel,
                    ResponseProvenance::UnverifiedPayoffModel
                ]
            ),
            ResponseProvenance::UnverifiedPayoffModel
        );
        assert_eq!(
            classify_provenance(Some(a), [ResponseProvenance::VerifiedSyntheticModel; 2]),
            ResponseProvenance::VerifiedSyntheticModel
        );
        let other = GameConfig::new(SeatId::new(9), SeatId::new(2), 1000, 50, 100).unwrap();
        let other_profile = Profile::uniform(InformationSets::new(other));
        assert!(matches!(
            validate_originals(
                [&p, &p, &other_profile],
                [None; 3],
                MetricInputKind::Diagnostic
            ),
            Err(QualityError::Identity)
        ));
        let solver = HuSolver::new(cfg());
        let before = solver.clone();
        let result =
            ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, None).unwrap();
        assert!(FrozenPolicy::from_research(&result, ProfileTarget::Average).is_err());
        assert_eq!(solver, before);
        // Identity/scalar fixtures only: no actual response, payoff callback,
        // reference evaluation, training step or mathematical work term occurs.
    }
}
