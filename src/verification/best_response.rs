//! Legal-information unilateral responses. Research only; never invokes equity or CFR Q.
use super::policy_value::{FrozenPolicy, PolicyValue, VerificationWorkload};
use crate::cfr::BinaryStrategy;
use crate::chance::{ActionPolicy, PrivateDeal};
use crate::fixed_policy::{
    BbEvaluation, BoundedPayoffs, EvaluationError, MatchupPayoff, evaluate_bb, evaluate_sb,
};
use crate::game::{Action, GameConfig, GameState, Position};
use crate::hu_cfr::results::{ChipValue, ExternalCallbackActivity, ResearchClassification};
use crate::hu_cfr::{
    HuError, InputOrigin, Profile, ReferenceDescription, ReferenceIdentity, ReferenceModel,
};
use crate::information::{InformationSetKey, Observation};
use std::{convert::Infallible, fmt};

#[derive(Debug)]
pub enum ResponseError<E = Infallible> {
    Profile(HuError),
    Payoff(EvaluationError<E>),
    Identity,
    ModelMismatch,
    UnsupportedProfile,
    TraversalCapacity,
    AnalyticCapacity,
    InvalidCalculation,
    NumericalDynamicRangeUnsupported,
    NegativeGain,
    ResponseDisagreement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseProvenance {
    VerifiedSyntheticModel,
    UnverifiedPayoffModel,
}
#[derive(Debug, Clone)]
pub struct ResponseVerification {
    original: Profile,
    profile: Profile,
    position: Position,
    reference: Option<ReferenceIdentity>,
    candidate: ChipValue,
    independent: ChipValue,
    difference: ChipValue,
    provenance: ResponseProvenance,
    bound: Option<f64>,
    within: Option<bool>,
}
impl ResponseVerification {
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn independent_value(&self) -> ChipValue {
        self.independent
    }
    pub fn candidate_value(&self) -> ChipValue {
        self.candidate
    }
    pub fn signed_difference(&self) -> ChipValue {
        self.difference
    }
    pub fn provenance(&self) -> ResponseProvenance {
        self.provenance
    }
    pub fn specified_budget(&self) -> Option<f64> {
        self.bound
    }
    pub fn within_budget(&self) -> Option<bool> {
        self.within
    }
}
#[derive(Debug, Clone)]
pub struct IndividualGain {
    original: Profile,
    position: Position,
    baseline: ChipValue,
    response: ChipValue,
    gain: ChipValue,
    provenance: ResponseProvenance,
    bound: Option<f64>,
    nonnegative: Option<bool>,
}
impl IndividualGain {
    pub fn original_profile(&self) -> &Profile {
        &self.original
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn baseline_value(&self) -> ChipValue {
        self.baseline
    }
    pub fn response_value(&self) -> ChipValue {
        self.response
    }
    pub fn gain(&self) -> ChipValue {
        self.gain
    }
    pub fn provenance(&self) -> ResponseProvenance {
        self.provenance
    }
    pub fn specified_budget(&self) -> Option<f64> {
        self.bound
    }
    pub fn nonnegative_within_budget(&self) -> Option<bool> {
        self.nonnegative
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
}
fn common_model(
    a: Option<ReferenceIdentity>,
    b: Option<ReferenceIdentity>,
) -> Result<ResponseProvenance, ResponseError> {
    match (a, b) {
        (Some(a), Some(b)) if a != b => Err(ResponseError::ModelMismatch),
        (Some(_), Some(_)) => Ok(ResponseProvenance::VerifiedSyntheticModel),
        _ => Ok(ResponseProvenance::UnverifiedPayoffModel),
    }
}
fn role(position: Position) -> usize {
    usize::from(position == Position::BigBlind)
}
/// Check actual unilateral profile and actual immutable model identity. Supplied
/// arbitrary callback consistency is never established by callback reuse or labels.
pub fn verify_response(
    response: &BestResponse,
    independent: &PolicyValue,
    bound: Option<f64>,
) -> Result<ResponseVerification, ResponseError> {
    validate_bound(bound)?;
    if response.profile() != independent.profile() {
        return Err(ResponseError::Identity);
    }
    let provenance = common_model(response.reference, independent.reference_identity())?;
    let value = independent.values()[role(response.position)];
    let difference = response.value.chips() - value.chips();
    let within = if provenance == ResponseProvenance::VerifiedSyntheticModel {
        bound.map(|b| difference.abs() <= b)
    } else {
        None
    };
    if within == Some(false) {
        return Err(ResponseError::ResponseDisagreement);
    }
    Ok(ResponseVerification {
        original: response.original.profile().clone(),
        profile: response.profile.clone(),
        position: response.position,
        reference: response.reference,
        candidate: response.value,
        independent: value,
        difference: scalar(response.config(), difference)?,
        provenance,
        bound,
        within,
    })
}
/// One player's signed unilateral improvement. Never sums players' gains or
/// promotes a strategy. A negative discrepancy outside a justified supplied bound
/// fails for model-verified, independently checked response values.
pub fn individual_gain(
    response: &BestResponse,
    baseline: &PolicyValue,
    verification: &ResponseVerification,
    bound: Option<f64>,
) -> Result<IndividualGain, ResponseError> {
    validate_bound(bound)?;
    if baseline.profile() != response.original.profile()
        || verification.original != *response.original.profile()
        || verification.profile != response.profile
        || verification.position != response.position
        || verification.reference != response.reference
        || verification.candidate != response.value
    {
        return Err(ResponseError::Identity);
    }
    let model = common_model(response.reference, baseline.reference_identity())?;
    let provenance = if model == ResponseProvenance::VerifiedSyntheticModel
        && verification.provenance == model
    {
        model
    } else {
        ResponseProvenance::UnverifiedPayoffModel
    };
    let baseline_value = baseline.values()[role(response.position)];
    let gain = response.value.chips() - baseline_value.chips();
    let nonnegative = if provenance == ResponseProvenance::VerifiedSyntheticModel
        && verification.within == Some(true)
    {
        bound.map(|b| gain >= -b)
    } else {
        None
    };
    if nonnegative == Some(false) {
        return Err(ResponseError::NegativeGain);
    }
    Ok(IndividualGain {
        original: response.original.profile().clone(),
        position: response.position,
        baseline: baseline_value,
        response: response.value,
        gain: scalar(response.config(), gain)?,
        provenance,
        bound,
        nonnegative,
    })
}

fn opponent(position: Position) -> Position {
    if position == Position::SmallBlindButton {
        Position::BigBlind
    } else {
        Position::SmallBlindButton
    }
}
fn usage_since(after: VerificationWorkload, before: VerificationWorkload) -> VerificationWorkload {
    VerificationWorkload {
        pair_visits: after.pair_visits - before.pair_visits,
        callback_attempts: after.callback_attempts - before.callback_attempts,
        reference_callbacks: after.reference_callbacks - before.reference_callbacks,
        analytic_terms: after.analytic_terms - before.analytic_terms,
    }
}
/// One selected legal information set, not a complete whole-game best response.
pub fn evaluate_information_set<E, F>(
    original: &FrozenPolicy,
    obs: &Observation,
    source: &mut BoundedPayoffs<F>,
    budget: &mut ResponseBudget,
) -> Result<ResponseRow, ResponseError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    original
        .profile()
        .index()
        .slot(&obs.information_set())
        .map_err(ResponseError::Profile)?;
    let policy = original
        .profile()
        .action_policy(opponent(obs.position()))
        .map_err(ResponseError::Profile)?;
    source
        .check_config(original.config())
        .map_err(ResponseError::Payoff)?;
    supplied_row(obs, &policy, source, budget)
}
fn supplied_row<E, F>(
    obs: &Observation,
    policy: &ActionPolicy,
    source: &mut BoundedPayoffs<F>,
    budget: &mut ResponseBudget,
) -> Result<ResponseRow, ResponseError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    if budget.pair_limit - budget.used.pair_visits < 1225 {
        return Err(ResponseError::TraversalCapacity);
    }
    budget.used.pair_visits += 1225;
    let before = source.usage();
    let result = if obs.position() == Position::SmallBlindButton {
        evaluate_sb(obs, policy, None, source)
            .map(|r| (Some([r.fold().chips(), r.shove().chips()]), 1.0))
    } else {
        evaluate_bb(obs, policy, None, source).map(|r| match r {
            BbEvaluation::UnreachableInformationSet => (None, 0.0),
            BbEvaluation::Reachable(r) => {
                (Some([r.fold().chips(), r.call().chips()]), r.shove_reach())
            }
        })
    };
    let after = source.usage();
    budget.used.callback_attempts += (after.requests() - before.requests()) as u64;
    budget.used.reference_callbacks +=
        (after.reference_requests() - before.reference_requests()) as u64;
    let (values, reach) = result.map_err(ResponseError::Payoff)?;
    row(obs.information_set(), values, reach, None)
}
/// Complete supplied-payoff unilateral candidate. Nonzero support requires a full
/// conditional scan per own hand; capacity is cumulative and never auto-retried.
pub fn evaluate_supplied<E, F>(
    original: &FrozenPolicy,
    position: Position,
    source: &mut BoundedPayoffs<F>,
    budget: &mut ResponseBudget,
) -> Result<BestResponse, ResponseError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    let policy = original
        .profile()
        .action_policy(opponent(position))
        .map_err(ResponseError::Profile)?;
    source
        .check_config(original.config())
        .map_err(ResponseError::Payoff)?;
    let zero = original.profile().index().hands().iter().all(|&h| {
        policy.probability(h) == 0.0
            && (position == Position::BigBlind || policy.fold_probability(h) == 1.0)
    });
    let mut state = GameState::new(original.config()).expect("validated config");
    if position == Position::BigBlind {
        state = state
            .apply_action(
                original.config().seat(Position::SmallBlindButton),
                Action::Shove,
            )
            .expect("legal shove");
    }
    let before = budget.used;
    let mut rows = Vec::with_capacity(1326);
    for hand in original.profile().index().hands() {
        let obs = Observation::new(&state, original.config().seat(position), *hand)
            .expect("legitimate own-hand decision");
        let next = if zero {
            if position == Position::SmallBlindButton {
                row(
                    obs.information_set(),
                    Some([
                        -(original.config().posted_blind(position) as f64),
                        original.config().posted_blind(Position::BigBlind) as f64,
                    ]),
                    1.0,
                    None,
                )?
            } else {
                row(obs.information_set(), None, 0.0, None)?
            }
        } else {
            supplied_row(&obs, &policy, source, budget)?
        };
        rows.push(next);
    }
    let work = usage_since(budget.used, before);
    let origin = if work.callback_attempts == 0 {
        InputOrigin::NoShowdownInput
    } else if work.callback_attempts == work.reference_callbacks {
        InputOrigin::Reference
    } else if work.reference_callbacks == 0 {
        InputOrigin::CompleteShowdown
    } else {
        InputOrigin::Mixed
    };
    assemble(original, position, rows, None, origin, work)
}
impl<E: fmt::Debug> fmt::Display for ResponseError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Best response: {self:?}")
    }
}
impl<E: std::error::Error + 'static> std::error::Error for ResponseError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Profile(e) => Some(e),
            Self::Payoff(e) => Some(e),
            _ => None,
        }
    }
}
#[derive(Debug)]
pub struct ResponseBudget {
    pair_limit: u64,
    term_limit: u64,
    used: VerificationWorkload,
}
impl ResponseBudget {
    pub fn new(pair_limit: u64, term_limit: u64) -> Result<Self, ResponseError> {
        if pair_limit > 1_624_350 || term_limit > 75_000 {
            return Err(ResponseError::InvalidCalculation);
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
    fn term(&mut self) -> Result<(), ResponseError> {
        if self.used.analytic_terms == self.term_limit {
            return Err(ResponseError::AnalyticCapacity);
        }
        self.used.analytic_terms += 1;
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputedOrdering {
    Fold,
    Primary,
    Tie,
    Unreachable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankingStatus {
    InputAccuracyUnverified,
    BudgetRequired,
    Unresolved,
    ResolvedWithinSuppliedBudget,
    Unreachable,
}
#[derive(Debug, Clone)]
pub struct ResponseRow {
    key: InformationSetKey,
    fold: Option<ChipValue>,
    primary: Option<ChipValue>,
    reach: f64,
    strategy: BinaryStrategy,
    ordering: ComputedOrdering,
    model: Option<ReferenceIdentity>,
}
impl ResponseRow {
    pub fn key(&self) -> &InformationSetKey {
        &self.key
    }
    pub fn fold(&self) -> Option<ChipValue> {
        self.fold
    }
    pub fn primary(&self) -> Option<ChipValue> {
        self.primary
    }
    /// SB decision reach is one; BB reach conditions on own cards and observed shove.
    pub fn reach(&self) -> f64 {
        self.reach
    }
    pub fn strategy(&self) -> BinaryStrategy {
        self.strategy
    }
    pub fn ordering(&self) -> ComputedOrdering {
        self.ordering
    }
    /// A supplied engineering bound is not a proof of arbitrary input accuracy.
    pub fn ranking(&self, bound: Option<f64>) -> Result<RankingStatus, ResponseError> {
        validate_bound(bound)?;
        if self.ordering == ComputedOrdering::Unreachable {
            return Ok(RankingStatus::Unreachable);
        }
        if self.model.is_none() {
            return Ok(RankingStatus::InputAccuracyUnverified);
        }
        Ok(match bound {
            None => RankingStatus::BudgetRequired,
            Some(b) if (self.primary.unwrap().chips() - self.fold.unwrap().chips()).abs() <= b => {
                RankingStatus::Unresolved
            }
            Some(_) => RankingStatus::ResolvedWithinSuppliedBudget,
        })
    }
    fn selected(&self) -> f64 {
        match self.ordering {
            ComputedOrdering::Unreachable => 0.0,
            ComputedOrdering::Primary => self.primary.unwrap().chips(),
            _ => self.fold.unwrap().chips(),
        }
    }
}
#[derive(Debug, Clone)]
pub struct BestResponse {
    original: FrozenPolicy,
    position: Position,
    rows: Vec<ResponseRow>,
    profile: Profile,
    value: ChipValue,
    fold_contribution: ChipValue,
    reference: Option<ReferenceIdentity>,
    origin: InputOrigin,
    work: VerificationWorkload,
}
impl BestResponse {
    pub fn numerical_status(&self) -> super::policy_value::NumericalStatus {
        super::policy_value::NumericalStatus::FixtureSpecificBoundsRequired
    }
    pub fn original(&self) -> &FrozenPolicy {
        &self.original
    }
    pub fn config(&self) -> GameConfig {
        self.original.config()
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn rows(&self) -> &[ResponseRow] {
        &self.rows
    }
    pub fn profile(&self) -> &Profile {
        &self.profile
    }
    pub fn value(&self) -> ChipValue {
        self.value
    }
    /// Only BB has an SB-fold terminal contribution to its whole-game response.
    pub fn sb_fold_contribution(&self) -> ChipValue {
        self.fold_contribution
    }
    pub fn reference_identity(&self) -> Option<ReferenceIdentity> {
        self.reference
    }
    pub fn origin(&self) -> InputOrigin {
        self.origin
    }
    pub fn workload(&self) -> VerificationWorkload {
        self.work
    }
    pub fn classification(&self) -> ResearchClassification {
        ResearchClassification::ResearchOnly
    }
    pub fn engine_originated_equity_calculations(&self) -> u64 {
        0
    }
    pub fn external_callback_activity(&self) -> ExternalCallbackActivity {
        ExternalCallbackActivity::Unobserved
    }
}
fn scalar<E>(config: GameConfig, x: f64) -> Result<ChipValue, ResponseError<E>> {
    ChipValue::new(config, x).map_err(|_| ResponseError::InvalidCalculation)
}
fn validate_bound<E>(bound: Option<f64>) -> Result<(), ResponseError<E>> {
    if bound.is_some_and(|x| !x.is_finite() || x < 0.0) {
        Err(ResponseError::InvalidCalculation)
    } else {
        Ok(())
    }
}
fn product<E>(a: f64, b: f64) -> Result<f64, ResponseError<E>> {
    let x = a * b;
    if !x.is_finite() {
        return Err(ResponseError::InvalidCalculation);
    }
    if a != 0.0 && b != 0.0 && x == 0.0 {
        return Err(ResponseError::NumericalDynamicRangeUnsupported);
    }
    Ok(x)
}
fn divide<E>(a: f64, b: f64) -> Result<f64, ResponseError<E>> {
    let x = a / b;
    if !x.is_finite() || b <= 0.0 {
        return Err(ResponseError::InvalidCalculation);
    }
    if a != 0.0 && x == 0.0 {
        return Err(ResponseError::NumericalDynamicRangeUnsupported);
    }
    Ok(x)
}
#[derive(Default)]
struct Sum {
    hi: f64,
    lo: f64,
}
impl Sum {
    fn add<E>(&mut self, x: f64) -> Result<(), ResponseError<E>> {
        let next = self.hi + x;
        let e = if self.hi.abs() >= x.abs() {
            (self.hi - next) + x
        } else {
            (x - next) + self.hi
        };
        let lo = self.lo + e;
        if !next.is_finite() || !lo.is_finite() {
            return Err(ResponseError::InvalidCalculation);
        }
        if e != 0.0 && lo == self.lo {
            return Err(ResponseError::NumericalDynamicRangeUnsupported);
        }
        self.hi = next;
        self.lo = lo;
        Ok(())
    }
    fn total<E>(&self) -> Result<f64, ResponseError<E>> {
        let x = self.hi + self.lo;
        if x.is_finite() {
            Ok(x)
        } else {
            Err(ResponseError::InvalidCalculation)
        }
    }
}
fn row<E>(
    key: InformationSetKey,
    values: Option<[f64; 2]>,
    reach: f64,
    model: Option<ReferenceIdentity>,
) -> Result<ResponseRow, ResponseError<E>> {
    let cfg = key.config();
    if !reach.is_finite() || !(0.0..=1.0).contains(&reach) {
        return Err(ResponseError::InvalidCalculation);
    }
    let (fold, primary, ordering) = match values {
        None if key.position() == Position::BigBlind && reach == 0.0 => {
            (None, None, ComputedOrdering::Unreachable)
        }
        Some([f, p])
            if reach > 0.0
                && f.is_finite()
                && p.is_finite()
                && f.abs() <= cfg.starting_stack() as f64
                && p.abs() <= cfg.starting_stack() as f64 =>
        {
            (
                Some(scalar(cfg, f)?),
                Some(scalar(cfg, p)?),
                if p > f {
                    ComputedOrdering::Primary
                } else if p < f {
                    ComputedOrdering::Fold
                } else {
                    ComputedOrdering::Tie
                },
            )
        }
        _ => return Err(ResponseError::InvalidCalculation),
    };
    let probabilities = if ordering == ComputedOrdering::Primary {
        [0.0, 1.0]
    } else {
        [1.0, 0.0]
    };
    let strategy = BinaryStrategy::new(probabilities).expect("pure legal strategy");
    Ok(ResponseRow {
        key,
        fold,
        primary,
        reach,
        strategy,
        ordering,
        model,
    })
}
fn assemble<E>(
    original: &FrozenPolicy,
    position: Position,
    rows: Vec<ResponseRow>,
    reference: Option<ReferenceIdentity>,
    origin: InputOrigin,
    work: VerificationWorkload,
) -> Result<BestResponse, ResponseError<E>> {
    if rows.len() != 1326 {
        return Err(ResponseError::Identity);
    }
    let index = original.profile().index();
    let mut expectation = Sum::default();
    for (hand, r) in index.hands().iter().zip(&rows) {
        if r.key != *index.key(position, *hand) || r.model != reference {
            return Err(ResponseError::Identity);
        }
        expectation.add(product(r.reach, r.selected())?)?;
    }
    let mut fold = Sum::default();
    if position == Position::BigBlind {
        for hand in index.hands() {
            fold.add(
                original
                    .profile()
                    .strategy(index.key(Position::SmallBlindButton, *hand))
                    .map_err(ResponseError::Profile)?
                    .probabilities()[0],
            )?;
        }
    }
    let fold_chips = product(
        divide(fold.total()?, 1326.0)?,
        original.config().posted_blind(Position::SmallBlindButton) as f64,
    )?;
    let whole = fold_chips + divide(expectation.total()?, 1326.0)?;
    if !whole.is_finite() || whole.abs() > original.config().starting_stack() as f64 {
        return Err(ResponseError::InvalidCalculation);
    }
    let mut entries = Vec::with_capacity(2652);
    let mut responses = rows.iter();
    for key in index.keys() {
        let strategy = if key.position() == position {
            responses.next().ok_or(ResponseError::Identity)?.strategy
        } else {
            original
                .profile()
                .strategy(key)
                .map_err(ResponseError::Profile)?
        };
        entries.push((key.clone(), strategy));
    }
    let profile = Profile::new(index.clone(), entries).map_err(ResponseError::Profile)?;
    Ok(BestResponse {
        original: original.clone(),
        position,
        rows,
        profile,
        value: scalar(original.config(), whole)?,
        fold_contribution: scalar(original.config(), fold_chips)?,
        reference,
        origin,
        work,
    })
}
/// Independent exact conditional-count algebra for explicit synthetic models only.
pub fn evaluate_analytic(
    original: &FrozenPolicy,
    position: Position,
    model: &ReferenceModel,
    budget: &mut ResponseBudget,
) -> Result<BestResponse, ResponseError> {
    let identity = model.identity();
    if identity.config() != original.config() {
        return Err(ResponseError::Identity);
    }
    let (anchor, payoffs) = match identity.description() {
        ReferenceDescription::Constant(u) => (None, [[u; 2]; 2]),
        ReferenceDescription::CardPartition { anchor, values } => (Some(anchor), values),
    };
    let opponent = if position == Position::SmallBlindButton {
        Position::BigBlind
    } else {
        Position::SmallBlindButton
    };
    let mut groups: [Option<BinaryStrategy>; 2] = [None; 2];
    for key in original
        .profile()
        .index()
        .keys()
        .iter()
        .filter(|k| k.position() == opponent)
    {
        let group = usize::from(anchor.is_some_and(|a| key.own_hand().mask() & a.mask() != 0));
        let p = original
            .profile()
            .strategy(key)
            .map_err(ResponseError::Profile)?;
        if groups[group].is_some_and(|old| old != p) {
            return Err(ResponseError::UnsupportedProfile);
        }
        groups[group] = Some(p);
    }
    let before = budget.used;
    let mut rows = Vec::with_capacity(1326);
    let cfg = original.config();
    for hand in original.profile().index().hands() {
        let own = usize::from(anchor.is_some_and(|a| hand.mask() & a.mask() != 0));
        let counts = if anchor.is_none() {
            [1225, 0]
        } else if own == 0 {
            [1176, 49]
        } else {
            [1225, 0]
        };
        let key = original.profile().index().key(position, *hand).clone();
        if position == Position::SmallBlindButton {
            let mut value = Sum::default();
            for v in 0..2 {
                if counts[v] == 0 {
                    continue;
                }
                budget.term()?;
                let [g, c] = groups[v]
                    .ok_or(ResponseError::UnsupportedProfile)?
                    .probabilities();
                let branches = product(g, cfg.posted_blind(Position::BigBlind) as f64)?
                    + product(c, payoffs[own][v])?;
                value.add(product(counts[v] as f64 / 1225.0, branches)?)?;
            }
            rows.push(row(
                key,
                Some([-(cfg.posted_blind(position) as f64), value.total()?]),
                1.0,
                Some(identity),
            )?);
        } else {
            let mut weights = [0.0; 2];
            let maximum = (0..2)
                .filter(|&h| counts[h] > 0)
                .map(|h| groups[h].unwrap().probabilities()[1])
                .fold(0.0, f64::max);
            for h in 0..2 {
                if counts[h] == 0 {
                    continue;
                }
                budget.term()?;
                if maximum > 0.0 {
                    weights[h] = product(
                        counts[h] as f64,
                        divide(groups[h].unwrap().probabilities()[1], maximum)?,
                    )?;
                }
            }
            if maximum == 0.0 {
                rows.push(row(key, None, 0.0, Some(identity))?);
                continue;
            }
            let norm = weights[0] + weights[1];
            let reach = product(maximum, divide(norm, 1225.0)?)?;
            let mut call = Sum::default();
            let mut common = None;
            let mut constant = true;
            for h in 0..2 {
                if weights[h] == 0.0 {
                    continue;
                }
                let u = -payoffs[h][own];
                if common.is_some_and(|x| x != u) {
                    constant = false;
                }
                common = Some(u);
            }
            let call = if constant {
                common.ok_or(ResponseError::InvalidCalculation)?
            } else {
                for h in 0..2 {
                    if weights[h] > 0.0 {
                        call.add(product(divide(weights[h], norm)?, -payoffs[h][own])?)?;
                    }
                }
                call.total()?
            };
            rows.push(row(
                key,
                Some([-(cfg.posted_blind(position) as f64), call]),
                reach,
                Some(identity),
            )?);
        }
    }
    assemble(
        original,
        position,
        rows,
        Some(identity),
        InputOrigin::Reference,
        VerificationWorkload {
            analytic_terms: budget.used.analytic_terms - before.analytic_terms,
            ..VerificationWorkload::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::SeatId;
    use crate::hu_cfr::InformationSets;
    use crate::verification::policy_value::{self, VerificationBudget};
    fn config() -> GameConfig {
        GameConfig::new(SeatId::new(1), SeatId::new(2), 1000, 50, 100).unwrap()
    }
    #[test]
    fn invalid_private_response_metadata_and_short_arithmetic_fail_closed() {
        let cfg = config();
        let index = InformationSets::new(cfg);
        let key = index.keys()[0].clone();
        for (values, reach) in [
            (None, 1.0),
            (Some([-50.0, f64::NAN]), 1.0),
            (Some([-50.0, 1001.0]), 1.0),
            (Some([-50.0, 0.0]), -1.0),
            (Some([-50.0, 0.0]), 0.0),
        ] {
            assert!(row::<Infallible>(key.clone(), values, reach, None).is_err());
        }
        let original = FrozenPolicy::from_profile(Profile::uniform(index));
        let valid = row::<Infallible>(key, Some([-50.0, 0.0]), 1.0, None).unwrap();
        assert!(matches!(
            assemble(
                &original,
                Position::SmallBlindButton,
                vec![valid; 1326],
                None,
                InputOrigin::Reference,
                VerificationWorkload::default()
            ),
            Err(ResponseError::<Infallible>::Identity)
        ));
        assert!(matches!(
            product::<Infallible>(f64::from_bits(1), 0.25),
            Err(ResponseError::NumericalDynamicRangeUnsupported)
        ));
        assert!(product::<Infallible>(f64::INFINITY, 1.0).is_err());
        assert!(divide::<Infallible>(1.0, 0.0).is_err());
        assert!(divide::<Infallible>(f64::from_bits(1), 1326.0).is_err());
        let mut sum = Sum::default();
        sum.add::<Infallible>(2_f64.powi(100)).unwrap();
        sum.add::<Infallible>(1.0).unwrap();
        assert!(sum.add::<Infallible>(2_f64.powi(-100)).is_err());
    }
    #[test]
    fn private_comparison_seams_preserve_signed_negative_gains_and_require_association() {
        let cfg = config();
        let original = FrozenPolicy::from_profile(Profile::uniform(InformationSets::new(cfg)));
        let model = ReferenceModel::constant(cfg, 0.0).unwrap();
        let mut work = ResponseBudget::new(0, 1326).unwrap();
        let mut response =
            evaluate_analytic(&original, Position::SmallBlindButton, &model, &mut work).unwrap();
        let mut terminal = VerificationBudget::new(0, 2).unwrap();
        let baseline = policy_value::evaluate_analytic(&original, &model, &mut terminal).unwrap();
        let independent = policy_value::evaluate_analytic(
            &FrozenPolicy::from_profile(response.profile.clone()),
            &model,
            &mut terminal,
        )
        .unwrap();
        // Only a private test seam can falsify this sealed candidate value.
        // This exercises error/reporting branches, not a real negative-gain game.
        response.value = scalar::<Infallible>(cfg, -1e-8).unwrap();
        assert!(matches!(
            verify_response(&response, &independent, Some(1e-7)),
            Err(ResponseError::ResponseDisagreement)
        ));
        let checked = verify_response(&response, &independent, Some(51.0)).unwrap();
        let gain = individual_gain(&response, &baseline, &checked, Some(1e-7)).unwrap();
        assert_eq!(gain.gain().chips(), -1e-8);
        assert_eq!(gain.nonnegative_within_budget(), Some(true));
        assert!(matches!(
            individual_gain(&response, &baseline, &checked, Some(1e-9)),
            Err(ResponseError::NegativeGain)
        ));
        let mut forged = checked;
        forged.position = Position::BigBlind;
        assert!(matches!(
            individual_gain(&response, &baseline, &forged, Some(1e-7)),
            Err(ResponseError::Identity)
        ));
        assert_eq!(work.used().analytic_terms, 1326);
        assert_eq!(terminal.used().analytic_terms, 2);
    }
}
