//! Immutable research readouts, not production strategy or solver-quality certification.
//! Extraction never evaluates a profile or observes callback internals.
use super::*;
use crate::cfr::{AverageStrategy, CounterfactualEvaluation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResearchClassification {
    ResearchOnly,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResearchModel {
    /// Two equal pre-hand stacks, SB [Fold,Shove], BB [Fold,Call], no later betting.
    HuEqualStackChipEvPushFoldV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverAlgorithm {
    /// Signed R, positive-part matching, uniform at structural zero; frozen
    /// simultaneous updates, own-reach averaging, unit weights, f64 net chips.
    SignedVanillaCfrSimultaneousOwnReachUnitWeightsV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChanceModel {
    UniformOrderedCompatibleExactCombosV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UtilityModel {
    ZeroSumNetChipsNoAnteRakeIcmBountyV1,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileTarget {
    LastUsed,
    Current,
    Average,
}
/// This label is a caller declaration, never evidence of input or run consistency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredSource {
    Unspecified,
    CallerProvided(String),
    SyntheticReference(String),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunHistory {
    Unverified,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompleteRunCounters {
    Unavailable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalCallbackActivity {
    Unobserved,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limitation {
    ResearchOnly,
    SuppliedPayoffDependence,
    DeclaredSourceNotAttested,
    RunPayoffHistoryUnverified,
    BudgetCountersNotLifetimeCounters,
    ExternalCallbackActivityUnobserved,
    GenuineDensePayoffFeasibilityUnverified,
    ProductionQualityUnverified,
    IndependentPe6VerificationPending,
    FloatingPointAndConditionalReachUncertainty,
    BbConversionCanLoseNonzeroMass,
    RoundedAccumulatorReadouts,
    RestrictedTwoPlayerChipEvModel,
    SyntheticReferenceWhenOriginIsReference,
}
const LIMITATIONS: &[Limitation] = &[
    Limitation::ResearchOnly,
    Limitation::SuppliedPayoffDependence,
    Limitation::DeclaredSourceNotAttested,
    Limitation::RunPayoffHistoryUnverified,
    Limitation::BudgetCountersNotLifetimeCounters,
    Limitation::ExternalCallbackActivityUnobserved,
    Limitation::GenuineDensePayoffFeasibilityUnverified,
    Limitation::ProductionQualityUnverified,
    Limitation::IndependentPe6VerificationPending,
    Limitation::FloatingPointAndConditionalReachUncertainty,
    Limitation::BbConversionCanLoseNonzeroMass,
    Limitation::RoundedAccumulatorReadouts,
    Limitation::RestrictedTwoPlayerChipEvModel,
    Limitation::SyntheticReferenceWhenOriginIsReference,
];
#[derive(Debug, Clone, PartialEq)]
pub enum ResultError {
    Identity,
    UndefinedProfile,
    DuplicateEvaluation,
    StateConsistency,
    Numerical(CfrError),
}
impl fmt::Display for ResultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HU research result: {self:?}")
    }
}
impl std::error::Error for ResultError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Numerical(e) => Some(e),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConditionalValues {
    Available(ConditionalActionValues),
    Unreachable,
    EvaluationUnavailable,
    UnsupportedNumericalConversion(ConversionError),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    Nonfinite,
    InvalidReach,
    InconsistentZeroReach,
    PrecisionLoss,
    OutsideChipBounds,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConditionalActionValues {
    config: GameConfig,
    chips: [f64; 2],
    difference: f64,
    rho: f64,
}
impl ConditionalActionValues {
    pub fn chips(self) -> [f64; 2] {
        self.chips
    }
    pub fn primary_minus_fold(self) -> f64 {
        self.difference
    }
    pub fn values(self) -> [ChipValue; 2] {
        self.chips.map(|chips| ChipValue {
            config: self.config,
            chips,
        })
    }
    pub fn difference(self) -> ChipValue {
        ChipValue {
            config: self.config,
            chips: self.difference,
        }
    }
    pub fn difference_resolution(self) -> DifferenceResolution {
        DifferenceResolution::UnresolvedInputUncertainty
    }
    pub fn uncertainty(self) -> ConditionalUncertainty {
        ConditionalUncertainty {
            config: self.config,
            rho: self.rho,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifferenceResolution {
    UnresolvedInputUncertainty,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConditionalUncertainty {
    config: GameConfig,
    rho: f64,
}
impl ConditionalUncertainty {
    pub fn counterfactual_reach(self) -> f64 {
        self.rho
    }
    /// PE4's 2*tau_U reference resolution, NOT a certified error bound for Q/rho.
    /// Unknown Q and reach errors are amplified approximately as
    /// delta_Q/rho + |Q|*delta_rho/rho^2, plus division rounding.
    /// No upper bound for these inputs is established by extraction.
    pub fn pe4_comparison_resolution_chips(self) -> f64 {
        2.0 * crate::fixed_policy::utility_tolerance(self.config.starting_stack())
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BbConversion {
    Value(f64),
    PrecisionLoss,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChipValue {
    config: GameConfig,
    chips: f64,
}
impl ChipValue {
    /// Unit conversion of a finite scalar only; does not attest poker provenance.
    pub fn new(config: GameConfig, chips: f64) -> Result<Self, ConversionError> {
        if !chips.is_finite() {
            return Err(ConversionError::Nonfinite);
        }
        Ok(Self { config, chips })
    }
    pub fn chips(self) -> f64 {
        self.chips
    }
    pub fn big_blinds(self) -> BbConversion {
        let bb = self.chips / self.config.posted_blind(Position::BigBlind) as f64;
        // b is a validated positive integer >=2; finite chips cannot overflow.
        if self.chips != 0.0 && bb == 0.0 {
            BbConversion::PrecisionLoss
        } else {
            BbConversion::Value(bb)
        }
    }
}
impl ConditionalValues {
    /// Numeric conversion only: caller inputs do not establish an evaluation's provenance.
    pub fn from_counterfactual(config: GameConfig, q: [f64; 2], rho: f64) -> Self {
        let convert = || -> Result<Self, ConversionError> {
            if !rho.is_finite() || q.iter().any(|x| !x.is_finite()) {
                return Err(ConversionError::Nonfinite);
            }
            if !(0.0..=1.0 / HANDS as f64).contains(&rho) {
                return Err(ConversionError::InvalidReach);
            }
            if rho == 0.0 {
                return if q == [0.0, 0.0] {
                    Ok(Self::Unreachable)
                } else {
                    Err(ConversionError::InconsistentZeroReach)
                };
            }
            let chips = [q[0] / rho, q[1] / rho];
            if chips.iter().any(|x| !x.is_finite()) {
                return Err(ConversionError::Nonfinite);
            }
            if q.iter().zip(chips).any(|(q, v)| *q != 0.0 && v == 0.0) {
                return Err(ConversionError::PrecisionLoss);
            }
            if chips
                .iter()
                .any(|x| x.abs() > config.starting_stack() as f64)
            {
                return Err(ConversionError::OutsideChipBounds);
            }
            let difference = super::arithmetic::pair(chips[1], -chips[0])
                .map_err(|_| ConversionError::Nonfinite)?;
            Ok(Self::Available(ConditionalActionValues {
                config,
                chips,
                difference,
                rho,
            }))
        };
        convert().unwrap_or_else(Self::UnsupportedNumericalConversion)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileRelationship {
    LastUsedIteration(u64),
    CurrentAfterCompleted(u64),
    AverageThroughCompleted(u64),
}
/// Association request. Extraction checks actual full profile equality.
pub struct EvaluationInput<'a> {
    target: ProfileTarget,
    snapshot: &'a Snapshot,
}
impl<'a> EvaluationInput<'a> {
    pub fn new(target: ProfileTarget, snapshot: &'a Snapshot) -> Self {
        Self { target, snapshot }
    }
}
#[derive(Debug, Clone)]
pub struct EvaluatedRow {
    key: InformationSetKey,
    q: [f64; 2],
    value: f64,
    rho: f64,
    mass: f64,
    conditional: ConditionalValues,
}
impl EvaluatedRow {
    pub fn key(&self) -> &InformationSetKey {
        &self.key
    }
    pub fn q(&self) -> [f64; 2] {
        self.q
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn counterfactual_reach(&self) -> f64 {
        self.rho
    }
    pub fn opponent_action_mass(&self) -> f64 {
        self.mass
    }
    pub fn conditional(&self) -> ConditionalValues {
        self.conditional
    }
}
#[derive(Debug, Clone)]
pub struct ProfileEvaluation {
    target: ProfileTarget,
    relationship: ProfileRelationship,
    profile: Profile,
    origin: InputOrigin,
    rows: Vec<EvaluatedRow>,
    whole: [f64; 2],
}
impl ProfileEvaluation {
    /// Target policy timing, not attestation of evaluation time or payoff history.
    pub fn relationship(&self) -> ProfileRelationship {
        self.relationship
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn origin(&self) -> InputOrigin {
        self.origin
    }
    pub fn rows(&self) -> &[EvaluatedRow] {
        &self.rows
    }
    pub fn row(&self, key: &InformationSetKey) -> Result<&EvaluatedRow, ResultError> {
        let i = self
            .profile
            .index()
            .slot(key)
            .map_err(|_| ResultError::Identity)?;
        Ok(&self.rows[i])
    }
    pub fn whole_chips(&self) -> [f64; 2] {
        self.whole
    }
    pub fn whole_values(&self) -> [ChipValue; 2] {
        self.whole.map(|chips| ChipValue {
            config: self.profile.index().config(),
            chips,
        })
    }
}

#[derive(Debug, Clone)]
pub struct StrategyRow {
    key: InformationSetKey,
    current: BinaryStrategy,
    average: AverageStrategy,
    regrets: [f64; 2],
    numerator: [f64; 2],
    denominator: f64,
    completed: u64,
}
impl StrategyRow {
    pub fn key(&self) -> &InformationSetKey {
        &self.key
    }
    pub fn actions(&self) -> [Action; 2] {
        match self.key.position() {
            Position::SmallBlindButton => [Action::Fold, Action::Shove],
            Position::BigBlind => [Action::Fold, Action::Call],
        }
    }
    pub fn current(&self) -> BinaryStrategy {
        self.current
    }
    pub fn average(&self) -> AverageStrategy {
        self.average
    }
    /// Rounded readout; not the complete compensated expansion.
    pub fn cumulative_regrets(&self) -> [f64; 2] {
        self.regrets
    }
    pub fn average_numerator(&self) -> [f64; 2] {
        self.numerator
    }
    pub fn average_denominator(&self) -> f64 {
        self.denominator
    }
    pub fn completed_updates(&self) -> u64 {
        self.completed
    }
}
#[derive(Debug, Clone)]
pub struct ResearchResult {
    current: Profile,
    average: Option<Profile>,
    last_used: Option<Profile>,
    completed: u64,
    rows: Vec<StrategyRow>,
    source: DeclaredSource,
    budget: Option<Workload>,
    evaluations: Vec<ProfileEvaluation>,
}
impl ResearchResult {
    pub fn extract(
        solver: &HuSolver,
        evaluations: &[EvaluationInput<'_>],
        source: DeclaredSource,
        budget: Option<&Budget>,
    ) -> Result<Self, ResultError> {
        let completed = solver.completed_iterations();
        let mut rows = Vec::with_capacity(SETS);
        for key in solver.index().keys() {
            let local = solver.local(key).map_err(|_| ResultError::Identity)?;
            if local.completed_updates() != completed
                || local.averages().denominator() != completed as f64
            {
                return Err(ResultError::StateConsistency);
            }
            rows.push(StrategyRow {
                key: key.clone(),
                current: local.current(),
                average: local.averages().average().map_err(ResultError::Numerical)?,
                regrets: local.regrets().values(),
                numerator: local.averages().numerator(),
                denominator: local.averages().denominator(),
                completed,
            });
        }
        let mut result = Self {
            current: solver.current_profile(),
            average: solver
                .average_profile()
                .map_err(|_| ResultError::StateConsistency)?,
            last_used: solver.last_used_profile().cloned(),
            completed,
            rows,
            source,
            budget: budget.map(Budget::used),
            evaluations: Vec::new(),
        };
        for input in evaluations {
            if result.evaluation(input.target).is_some() {
                return Err(ResultError::DuplicateEvaluation);
            }
            let (profile, relationship) = match input.target {
                ProfileTarget::Current => (
                    &result.current,
                    ProfileRelationship::CurrentAfterCompleted(completed),
                ),
                ProfileTarget::Average => (
                    result
                        .average
                        .as_ref()
                        .ok_or(ResultError::UndefinedProfile)?,
                    ProfileRelationship::AverageThroughCompleted(completed),
                ),
                ProfileTarget::LastUsed => (
                    result
                        .last_used
                        .as_ref()
                        .ok_or(ResultError::UndefinedProfile)?,
                    ProfileRelationship::LastUsedIteration(completed),
                ),
            };
            if profile != input.snapshot.used_profile() {
                return Err(ResultError::Identity);
            }
            let mut rows = Vec::with_capacity(SETS);
            for key in profile.index().keys() {
                let values = input
                    .snapshot
                    .values(key)
                    .map_err(|_| ResultError::Identity)?;
                let strategy = profile.strategy(key).map_err(|_| ResultError::Identity)?;
                let ev = CounterfactualEvaluation::new(strategy, values.q)
                    .map_err(ResultError::Numerical)?;
                rows.push(EvaluatedRow {
                    key: key.clone(),
                    q: values.q,
                    value: ev.value(),
                    rho: values.counterfactual_reach,
                    mass: values.opponent_action_mass,
                    conditional: ConditionalValues::from_counterfactual(
                        result.config(),
                        values.q,
                        values.counterfactual_reach,
                    ),
                });
            }
            result.evaluations.push(ProfileEvaluation {
                target: input.target,
                relationship,
                profile: profile.clone(),
                origin: input.snapshot.origin(),
                rows,
                whole: input.snapshot.whole_chips(),
            });
        }
        Ok(result)
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
    pub fn model(&self) -> ResearchModel {
        ResearchModel::HuEqualStackChipEvPushFoldV1
    }
    pub fn algorithm(&self) -> SolverAlgorithm {
        SolverAlgorithm::SignedVanillaCfrSimultaneousOwnReachUnitWeightsV1
    }
    pub fn chance_model(&self) -> ChanceModel {
        ChanceModel::UniformOrderedCompatibleExactCombosV1
    }
    pub fn utility_model(&self) -> UtilityModel {
        UtilityModel::ZeroSumNetChipsNoAnteRakeIcmBountyV1
    }
    pub fn config(&self) -> GameConfig {
        self.current.index().config()
    }
    pub fn completed_iterations(&self) -> u64 {
        self.completed
    }
    pub fn rows(&self) -> &[StrategyRow] {
        &self.rows
    }
    pub fn current_profile(&self) -> &Profile {
        &self.current
    }
    pub fn average_profile(&self) -> Option<&Profile> {
        self.average.as_ref()
    }
    pub fn last_used_profile(&self) -> Option<&Profile> {
        self.last_used.as_ref()
    }
    pub fn declared_source(&self) -> &DeclaredSource {
        &self.source
    }
    pub fn run_history(&self) -> RunHistory {
        RunHistory::Unverified
    }
    pub fn complete_run_counters(&self) -> CompleteRunCounters {
        CompleteRunCounters::Unavailable
    }
    /// The HU path/extractor initiates no equity calls; external callback work is unobserved.
    pub fn engine_originated_equity_calculations(&self) -> u64 {
        0
    }
    pub fn external_callback_activity(&self) -> ExternalCallbackActivity {
        ExternalCallbackActivity::Unobserved
    }
    /// Caller-supplied budget readout, without an association to this solver's lifetime.
    pub fn budget_counters(&self) -> Option<Workload> {
        self.budget
    }
    pub fn limitations(&self) -> &'static [Limitation] {
        LIMITATIONS
    }
    pub fn evaluation(&self, target: ProfileTarget) -> Option<&ProfileEvaluation> {
        self.evaluations.iter().find(|ev| ev.target == target)
    }
    pub fn conditional(
        &self,
        target: ProfileTarget,
        key: &InformationSetKey,
    ) -> Result<ConditionalValues, ResultError> {
        self.current
            .index()
            .slot(key)
            .map_err(|_| ResultError::Identity)?;
        match self.evaluation(target) {
            Some(ev) => Ok(ev.row(key)?.conditional()),
            None => Ok(ConditionalValues::EvaluationUnavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::SeatId;
    #[test]
    fn snapshot_origin_is_carried_without_certifying_solver_history() {
        let config = GameConfig::new(SeatId::new(1), SeatId::new(2), 1000, 50, 100).unwrap();
        let solver = HuSolver::new(config);
        let mut budget = Budget::new(Limits {
            iterations: 0,
            pairs: 0,
            requests: 0,
            reference_terms: 2652,
        })
        .unwrap();
        let mut snapshot = evaluate_reference(
            &solver.current_profile(),
            &ReferenceModel::constant(config, 0.0).unwrap(),
            &mut budget,
        )
        .unwrap();
        // Private metadata fixture only. This tests propagation, not a genuine
        // CompleteShowdown or Mixed provider execution; no EquityResult is fabricated.
        for origin in [
            InputOrigin::Reference,
            InputOrigin::CompleteShowdown,
            InputOrigin::Mixed,
            InputOrigin::NoShowdownInput,
        ] {
            snapshot.origin = origin;
            let result = ResearchResult::extract(
                &solver,
                &[EvaluationInput::new(ProfileTarget::Current, &snapshot)],
                DeclaredSource::CallerProvided("unattested label".into()),
                Some(&budget),
            )
            .unwrap();
            assert_eq!(
                result.evaluation(ProfileTarget::Current).unwrap().origin(),
                origin
            );
            assert_eq!(result.run_history(), RunHistory::Unverified);
            assert_eq!(
                result.complete_run_counters(),
                CompleteRunCounters::Unavailable
            );
            assert_eq!(result.budget_counters().unwrap().iterations, 0);
        }
        assert_eq!(budget.used().reference_terms, 2652);
        assert_eq!(budget.used().pairs, 0);
        assert_eq!(budget.used().requests, 0);
    }
}
