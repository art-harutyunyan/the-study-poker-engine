//! Independent direct terminal expectation. Never uses CFR Q or regret mathematics.
use crate::cfr::BinaryStrategy;
use crate::chance::PrivateDeal;
use crate::fixed_policy::{
    BoundedPayoffs, EvaluationError, MatchupPayoff, TraversalBudget, evaluate_whole_game_counted,
};
use crate::game::{GameConfig, Position};
use crate::hu_cfr::results::{
    ChipValue, ExternalCallbackActivity, ProfileRelationship, ProfileTarget,
    ResearchClassification, ResearchResult,
};
use crate::hu_cfr::{
    HuError, InputOrigin, PAIRS, Profile, ReferenceDescription, ReferenceIdentity, ReferenceModel,
    Snapshot,
};
use std::{convert::Infallible, fmt};

#[derive(Debug)]
pub enum VerificationError<E = Infallible> {
    Profile(HuError),
    Payoff(EvaluationError<E>),
    UnavailableProfile,
    Identity,
    ModelMismatch,
    UnsupportedProfile,
    AnalyticLimitExceeded,
    InvalidCalculation,
    NumericalDynamicRangeUnsupported,
}
impl<E: fmt::Debug> fmt::Display for VerificationError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Policy value verification: {self:?}")
    }
}
impl<E: std::error::Error + 'static> std::error::Error for VerificationError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Profile(e) => Some(e),
            Self::Payoff(e) => Some(e),
            _ => None,
        }
    }
}
#[derive(Debug, Clone)]
pub struct FrozenPolicy {
    profile: Profile,
    relationship: Option<ProfileRelationship>,
}
impl FrozenPolicy {
    pub fn from_profile(profile: Profile) -> Self {
        Self {
            profile,
            relationship: None,
        }
    }
    pub fn from_research(
        result: &ResearchResult,
        target: ProfileTarget,
    ) -> Result<Self, VerificationError> {
        let t = result.completed_iterations();
        let (profile, relationship) = match target {
            ProfileTarget::Current => (
                result.current_profile(),
                ProfileRelationship::CurrentAfterCompleted(t),
            ),
            ProfileTarget::Average => (
                result
                    .average_profile()
                    .ok_or(VerificationError::UnavailableProfile)?,
                ProfileRelationship::AverageThroughCompleted(t),
            ),
            ProfileTarget::LastUsed => (
                result
                    .last_used_profile()
                    .ok_or(VerificationError::UnavailableProfile)?,
                ProfileRelationship::LastUsedIteration(t),
            ),
        };
        Ok(Self {
            profile: profile.clone(),
            relationship: Some(relationship),
        })
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn relationship(&self) -> Option<ProfileRelationship> {
        self.relationship
    }
    pub fn config(&self) -> GameConfig {
        self.profile.index().config()
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VerificationWorkload {
    pub pair_visits: u64,
    pub callback_attempts: u64,
    /// Successfully validated reference responses, not all attempted/failed inputs.
    pub reference_callbacks: u64,
    pub analytic_terms: u64,
}
#[derive(Debug)]
pub struct VerificationBudget {
    pair_limit: u64,
    term_limit: u64,
    used: VerificationWorkload,
}
impl VerificationBudget {
    /// Cumulative scope is this budget, never an inferred solver lifetime.
    pub fn new(pair_limit: u64, term_limit: u64) -> Result<Self, VerificationError> {
        if pair_limit > PAIRS || term_limit > 38_026 {
            return Err(VerificationError::InvalidCalculation);
        }
        Ok(Self {
            pair_limit,
            term_limit,
            used: VerificationWorkload::default(),
        })
    }
    pub fn used(&self) -> VerificationWorkload {
        self.used
    }
}
#[derive(Debug, Clone)]
pub struct PolicyValue {
    policy: FrozenPolicy,
    values: [ChipValue; 2],
    masses: [f64; 3],
    origin: InputOrigin,
    reference: Option<ReferenceIdentity>,
    work: VerificationWorkload,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericalStatus {
    FixtureSpecificBoundsRequired,
}
/// Reuses PE4 terminal algebra only; no CFR evaluation or provider-model attestation.
pub fn evaluate_supplied<E, F>(
    policy: &FrozenPolicy,
    source: &mut BoundedPayoffs<F>,
    budget: &mut VerificationBudget,
) -> Result<PolicyValue, VerificationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    let sb = policy
        .profile
        .action_policy(Position::SmallBlindButton)
        .map_err(VerificationError::Profile)?;
    let bb = policy
        .profile
        .action_policy(Position::BigBlind)
        .map_err(VerificationError::Profile)?;
    let before = source.usage();
    let mut visits = TraversalBudget::new(budget.pair_limit - budget.used.pair_visits);
    let result = evaluate_whole_game_counted(&policy.config(), &sb, &bb, source, &mut visits);
    let after = source.usage();
    let work = VerificationWorkload {
        pair_visits: visits.used(),
        callback_attempts: (after.requests() - before.requests()) as u64,
        reference_callbacks: (after.reference_requests() - before.reference_requests()) as u64,
        analytic_terms: 0,
    };
    budget.used.pair_visits += work.pair_visits;
    budget.used.callback_attempts += work.callback_attempts;
    budget.used.reference_callbacks += work.reference_callbacks;
    let result = result.map_err(VerificationError::Payoff)?;
    let masses = result
        .branch_masses()
        .ok_or(VerificationError::NumericalDynamicRangeUnsupported)?;
    let origin = if work.callback_attempts == 0 {
        InputOrigin::NoShowdownInput
    } else if work.callback_attempts == work.reference_callbacks {
        InputOrigin::Reference
    } else if work.reference_callbacks == 0 {
        InputOrigin::CompleteShowdown
    } else {
        InputOrigin::Mixed
    };
    Ok(PolicyValue {
        policy: policy.clone(),
        values: values(policy.config(), result.sb().chips(), masses)?,
        masses,
        origin,
        reference: None,
        work,
    })
}
/// Actual PE4 path with a controlled synthetic provider defined by the model,
/// not a caller label or a guess that arbitrary callbacks are consistent.
pub fn evaluate_supplied_reference(
    policy: &FrozenPolicy,
    model: &ReferenceModel,
    budget: &mut VerificationBudget,
) -> Result<PolicyValue, VerificationError> {
    let identity = model.identity();
    if identity.config() != policy.config() {
        return Err(VerificationError::Identity);
    }
    let mut source = BoundedPayoffs::new(
        policy.config(),
        (budget.pair_limit - budget.used.pair_visits) as usize,
        |deal: PrivateDeal| -> Result<_, Infallible> {
            let utility = match identity.description() {
                ReferenceDescription::Constant(value) => value,
                ReferenceDescription::CardPartition { anchor, values } => {
                    let h = usize::from(
                        deal.hand(Position::SmallBlindButton).mask() & anchor.mask() != 0,
                    );
                    let v = usize::from(deal.hand(Position::BigBlind).mask() & anchor.mask() != 0);
                    values[h][v]
                }
            };
            Ok(Some(
                MatchupPayoff::reference(identity.config(), deal, utility)
                    .expect("validated immutable synthetic model"),
            ))
        },
    );
    let mut result = evaluate_supplied(policy, &mut source, budget)?;
    result.reference = Some(identity);
    Ok(result)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonProvenance {
    VerifiedSyntheticModel,
    UnverifiedPayoffModel,
}
#[derive(Debug, Clone)]
pub struct PolicyComparison {
    profile: Profile,
    deltas: [ChipValue; 2],
    absolute: [ChipValue; 2],
    provenance: ComparisonProvenance,
    specified_budget: Option<f64>,
    within: Option<bool>,
}
impl PolicyComparison {
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn config(&self) -> GameConfig {
        self.profile.index().config()
    }
    pub fn deltas(&self) -> [ChipValue; 2] {
        self.deltas
    }
    pub fn absolute_differences(&self) -> [ChipValue; 2] {
        self.absolute
    }
    pub fn provenance(&self) -> ComparisonProvenance {
        self.provenance
    }
    pub fn specified_budget(&self) -> Option<f64> {
        self.specified_budget
    }
    /// Engineering discrepancy test only, never equilibrium/strategy-quality certification.
    /// None for unverified payoff semantics or unspecified numerical budget.
    pub fn within_budget(&self) -> Option<bool> {
        self.within
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
}
pub fn compare(
    independent: &PolicyValue,
    snapshot: &Snapshot,
    budget: Option<f64>,
) -> Result<PolicyComparison, VerificationError> {
    if independent.profile() != snapshot.used_profile() {
        return Err(VerificationError::Identity);
    }
    if budget.is_some_and(|b| !b.is_finite() || b < 0.0) {
        return Err(VerificationError::InvalidCalculation);
    }
    let provenance = match (
        independent.reference_identity(),
        snapshot.reference_identity(),
    ) {
        (Some(a), Some(b)) if a != b => return Err(VerificationError::ModelMismatch),
        (Some(_), Some(_)) => ComparisonProvenance::VerifiedSyntheticModel,
        _ => ComparisonProvenance::UnverifiedPayoffModel,
    };
    let delta = independent.values[0].chips() - snapshot.whole_chips()[0];
    let scalar = |x| {
        ChipValue::new(independent.config(), x).map_err(|_| VerificationError::InvalidCalculation)
    };
    Ok(PolicyComparison {
        profile: independent.profile().clone(),
        deltas: [scalar(delta)?, scalar(-delta)?],
        absolute: [scalar(delta.abs())?, scalar(delta.abs())?],
        provenance,
        specified_budget: budget,
        within: if provenance == ComparisonProvenance::VerifiedSyntheticModel {
            budget.map(|b| delta.abs() <= b)
        } else {
            None
        },
    })
}
impl PolicyValue {
    /// Finite output does not prove accuracy for arbitrary reductions/workloads.
    pub fn numerical_status(&self) -> NumericalStatus {
        NumericalStatus::FixtureSpecificBoundsRequired
    }
    pub fn engine_originated_equity_calculations(&self) -> u64 {
        0
    }
    pub fn external_callback_activity(&self) -> ExternalCallbackActivity {
        ExternalCallbackActivity::Unobserved
    }
    pub fn profile(&self) -> &Profile {
        self.policy.profile()
    }
    pub fn relationship(&self) -> Option<ProfileRelationship> {
        self.policy.relationship()
    }
    pub fn config(&self) -> GameConfig {
        self.policy.config()
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
    pub fn values(&self) -> [ChipValue; 2] {
        self.values
    }
    /// [SB fold, BB fold after shove, called].
    pub fn branch_masses(&self) -> [f64; 3] {
        self.masses
    }
    pub fn origin(&self) -> InputOrigin {
        self.origin
    }
    pub fn reference_identity(&self) -> Option<ReferenceIdentity> {
        self.reference
    }
    /// Per successful operation, not complete-run usage. On failure inspect budget/provider.
    pub fn workload(&self) -> VerificationWorkload {
        self.work
    }
}
fn values<E>(
    config: GameConfig,
    sb: f64,
    masses: [f64; 3],
) -> Result<[ChipValue; 2], VerificationError<E>> {
    let sum = masses.iter().sum::<f64>();
    if masses
        .iter()
        .any(|p| !p.is_finite() || !(0.0..=1.0).contains(p))
        || (sum - 1.0).abs() > 1e-12
        || !sb.is_finite()
        || sb.abs() > config.starting_stack() as f64
    {
        return Err(VerificationError::InvalidCalculation);
    }
    Ok([
        ChipValue::new(config, sb).map_err(|_| VerificationError::InvalidCalculation)?,
        ChipValue::new(config, -sb).map_err(|_| VerificationError::InvalidCalculation)?,
    ])
}
fn product(a: f64, b: f64) -> Result<f64, VerificationError> {
    let v = a * b;
    if !v.is_finite() {
        return Err(VerificationError::InvalidCalculation);
    }
    if a != 0.0 && b != 0.0 && v == 0.0 {
        return Err(VerificationError::NumericalDynamicRangeUnsupported);
    }
    Ok(v)
}
#[derive(Default)]
struct Sum {
    hi: f64,
    lo: f64,
}
impl Sum {
    fn add(&mut self, x: f64) -> Result<(), VerificationError> {
        let t = self.hi + x;
        let error = if self.hi.abs() >= x.abs() {
            (self.hi - t) + x
        } else {
            (x - t) + self.hi
        };
        let next = self.lo + error;
        if !t.is_finite() || !next.is_finite() {
            return Err(VerificationError::InvalidCalculation);
        }
        if error != 0.0 && next == self.lo {
            return Err(VerificationError::NumericalDynamicRangeUnsupported);
        }
        self.hi = t;
        self.lo = next;
        Ok(())
    }
    fn total(&self) -> Result<f64, VerificationError> {
        let result = self.hi + self.lo;
        if result.is_finite() {
            Ok(result)
        } else {
            Err(VerificationError::InvalidCalculation)
        }
    }
}
/// Explicit synthetic group-uniform terminal algebra, independent of CFR aggregation.
pub fn evaluate_analytic(
    policy: &FrozenPolicy,
    model: &ReferenceModel,
    budget: &mut VerificationBudget,
) -> Result<PolicyValue, VerificationError> {
    let identity = model.identity();
    if identity.config() != policy.config() {
        return Err(VerificationError::Identity);
    }
    let (anchor, payoffs, counts, terms) = match identity.description() {
        ReferenceDescription::Constant(u) => (None, [[u; 2]; 2], [[PAIRS, 0], [0, 0]], 1),
        ReferenceDescription::CardPartition { anchor, values } => (
            Some(anchor),
            values,
            [[1275 * 1176, 1275 * 49], [51 * 1225, 0]],
            3,
        ),
    };
    let mut groups: [[Option<BinaryStrategy>; 2]; 2] = [[None; 2]; 2];
    for key in policy.profile.index().keys() {
        let role = usize::from(key.position() == Position::BigBlind);
        let group = usize::from(anchor.is_some_and(|a| key.own_hand().mask() & a.mask() != 0));
        let p = policy
            .profile
            .strategy(key)
            .map_err(VerificationError::Profile)?;
        if groups[role][group].is_some_and(|old| old != p) {
            return Err(VerificationError::UnsupportedProfile);
        }
        groups[role][group] = Some(p);
    }
    if terms > budget.term_limit - budget.used.analytic_terms {
        return Err(VerificationError::AnalyticLimitExceeded);
    }
    let mut masses = [Sum::default(), Sum::default(), Sum::default()];
    let mut total = Sum::default();
    let before = budget.used;
    for h in 0..2 {
        for v in 0..2 {
            if counts[h][v] == 0 {
                continue;
            }
            budget.used.analytic_terms += 1;
            let [f, q] = groups[0][h]
                .ok_or(VerificationError::UnsupportedProfile)?
                .probabilities();
            let [g, c] = groups[1][v]
                .ok_or(VerificationError::UnsupportedProfile)?
                .probabilities();
            let weight = counts[h][v] as f64 / PAIRS as f64;
            let branches = [
                product(weight, f)?,
                product(weight, product(q, g)?)?,
                product(weight, product(q, c)?)?,
            ];
            for (sum, p) in masses.iter_mut().zip(branches) {
                sum.add(p)?;
            }
            total.add(product(
                branches[0],
                -(policy.config().posted_blind(Position::SmallBlindButton) as f64),
            )?)?;
            total.add(product(
                branches[1],
                policy.config().posted_blind(Position::BigBlind) as f64,
            )?)?;
            total.add(product(branches[2], payoffs[h][v])?)?;
        }
    }
    let masses = [masses[0].total()?, masses[1].total()?, masses[2].total()?];
    Ok(PolicyValue {
        policy: policy.clone(),
        values: values(policy.config(), total.total()?, masses)?,
        masses,
        origin: if masses[2] == 0.0 {
            InputOrigin::NoShowdownInput
        } else {
            InputOrigin::Reference
        },
        reference: Some(identity),
        work: VerificationWorkload {
            analytic_terms: budget.used.analytic_terms - before.analytic_terms,
            ..VerificationWorkload::default()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::SeatId;
    #[test]
    fn invalid_terminal_metadata_and_unsupported_short_arithmetic_fail_closed() {
        let config = GameConfig::new(SeatId::new(1), SeatId::new(2), 1000, 50, 100).unwrap();
        for (value, masses) in [
            (0.0, [0.0, 0.0, 0.0]),
            (0.0, [-0.1, 0.1, 1.0]),
            (f64::NAN, [1.0, 0.0, 0.0]),
            (1001.0, [1.0, 0.0, 0.0]),
            (0.0, [1.0, f64::INFINITY, 0.0]),
        ] {
            assert!(matches!(
                values::<Infallible>(config, value, masses),
                Err(VerificationError::InvalidCalculation)
            ));
        }
        assert!(matches!(
            product(f64::from_bits(1), 0.25),
            Err(VerificationError::NumericalDynamicRangeUnsupported)
        ));
        let mut sum = Sum::default();
        sum.add(2_f64.powi(100)).unwrap();
        sum.add(1.0).unwrap();
        assert!(matches!(
            sum.add(2_f64.powi(-100)),
            Err(VerificationError::NumericalDynamicRangeUnsupported)
        ));
    }
}
