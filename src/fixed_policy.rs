//! Independent direct algebra for supplied policies and bounded supplied payoffs.
//! No implicit equity calculation, cache, solver traversal or strategy optimization.
//! Reference inputs yield mathematical reference values, not genuine poker equities.

use crate::chance::{
    ActionPolicy, COMPATIBLE_OPPONENTS, CallDistribution, ChanceError, ConditionalDistribution,
    EXACT_COMBINATIONS, ORDERED_DEALS, PolicyRole, PrivateDeal, ShoveDistribution,
};
use crate::game::{GameConfig, Position};
use crate::information::Observation;
use crate::utility::ExpectedShowdownUtility;
use std::error::Error;
use std::fmt;

/// Approved bounded chip-comparison budget, not solver-scale certification.
pub fn utility_tolerance(stack: u64) -> f64 {
    (4e-12 + 64.0 * f64::EPSILON) * stack as f64
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayoffOrigin {
    Reference,
    CompleteShowdown,
}

/// Validated ordered SB net payoff under an exact game configuration.
/// No unchecked public fields; this never fabricates an EquityResult.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MatchupPayoff {
    config: GameConfig,
    deal: PrivateDeal,
    sb_chips: f64,
    origin: PayoffOrigin,
}
impl MatchupPayoff {
    /// Explicit synthetic/historical mathematical reference, not attested poker equity.
    pub fn reference(
        config: GameConfig,
        deal: PrivateDeal,
        sb_chips: f64,
    ) -> Result<Self, PayoffError> {
        if !sb_chips.is_finite() || sb_chips.abs() > config.starting_stack() as f64 {
            return Err(PayoffError::InvalidValue);
        }
        Ok(Self {
            config,
            deal,
            sb_chips,
            origin: PayoffOrigin::Reference,
        })
    }
    /// Bind a complete PE4.4 result to a CALLER-SUPPLIED matchup identity.
    /// Configuration is retained by the result. EquityResult/utility carry no
    /// hand provenance: this binding does not independently attest the hands.
    pub fn from_showdown(deal: PrivateDeal, result: &ExpectedShowdownUtility) -> Self {
        Self {
            config: result.config(),
            deal,
            sb_chips: result.sb_chips(),
            origin: PayoffOrigin::CompleteShowdown,
        }
    }
    pub fn config(&self) -> GameConfig {
        self.config
    }
    pub fn deal(&self) -> PrivateDeal {
        self.deal
    }
    pub fn sb_chips(&self) -> f64 {
        self.sb_chips
    }
    pub fn origin(&self) -> PayoffOrigin {
        self.origin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayoffError {
    InvalidValue,
    ConfigurationMismatch,
    MatchupMismatch,
}
impl fmt::Display for PayoffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid supplied payoff: {self:?}")
    }
}
impl Error for PayoffError {}

/// Explicit finite request capacity for a caller-supplied payoff callback.
/// Calls consume capacity before invoking the provider, including failed calls.
/// No retry, implicit equity request, persistence or caching. Capacity alone does
/// not bound callback runtime: callers must supply independently bounded data.
pub struct BoundedPayoffs<F> {
    config: GameConfig,
    limit: usize,
    requests: usize,
    reference_requests: usize,
    provider: F,
}
impl<F> BoundedPayoffs<F> {
    pub fn new(config: GameConfig, limit: usize, provider: F) -> Self {
        Self {
            config,
            limit,
            requests: 0,
            reference_requests: 0,
            provider,
        }
    }
    pub fn requests(&self) -> usize {
        self.requests
    }
    pub(crate) fn usage(&self) -> PayoffUsage {
        PayoffUsage {
            requests: self.requests,
            reference_requests: self.reference_requests,
        }
    }
    pub(crate) fn check_config<E>(&self, config: GameConfig) -> Result<(), EvaluationError<E>> {
        if self.config == config {
            Ok(())
        } else {
            Err(EvaluationError::Input(PayoffError::ConfigurationMismatch))
        }
    }
    pub(crate) fn request<E>(&mut self, deal: PrivateDeal) -> Result<f64, EvaluationError<E>>
    where
        F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
    {
        if self.requests >= self.limit {
            return Err(EvaluationError::WorkloadExceeded { limit: self.limit });
        }
        self.requests += 1;
        let payoff = (self.provider)(deal)
            .map_err(EvaluationError::Provider)?
            .ok_or(EvaluationError::MissingPayoff { deal })?;
        if payoff.config != self.config {
            return Err(EvaluationError::Input(PayoffError::ConfigurationMismatch));
        }
        if payoff.deal != deal {
            return Err(EvaluationError::Input(PayoffError::MatchupMismatch));
        }
        if !payoff.sb_chips.is_finite()
            || payoff.sb_chips.abs() > self.config.starting_stack() as f64
        {
            return Err(EvaluationError::Input(PayoffError::InvalidValue));
        }
        if payoff.origin == PayoffOrigin::Reference {
            self.reference_requests += 1;
        }
        Ok(payoff.sb_chips)
    }
}

/// Per-successful-evaluation workload evidence, including explicitly reference inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayoffUsage {
    requests: usize,
    reference_requests: usize,
}
impl PayoffUsage {
    pub fn requests(&self) -> usize {
        self.requests
    }
    pub fn reference_requests(&self) -> usize {
        self.reference_requests
    }
    fn since(self, before: Self) -> Self {
        Self {
            requests: self.requests - before.requests,
            reference_requests: self.reference_requests - before.reference_requests,
        }
    }
}

/// Finite mathematical net chip expectation or difference, with explicit BB units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChipExpectation {
    chips: f64,
    big_blind: u64,
}
impl ChipExpectation {
    pub fn chips(self) -> f64 {
        self.chips
    }
    pub fn big_blinds(self) -> f64 {
        self.chips / self.big_blind as f64
    }
}
fn value<E>(
    config: GameConfig,
    chips: f64,
    multiple: f64,
) -> Result<ChipExpectation, EvaluationError<E>> {
    if !chips.is_finite() || chips.abs() > multiple * config.starting_stack() as f64 {
        return Err(EvaluationError::InvalidCalculation);
    }
    let v = ChipExpectation {
        chips,
        big_blind: config.posted_blind(Position::BigBlind),
    };
    if !v.big_blinds().is_finite() {
        return Err(EvaluationError::InvalidCalculation);
    }
    Ok(v)
}

/// Called equity is implied by supplied utility at (U/S+1)/2. Reference inputs
/// remain reference expectations; no genuine equity computation is implied.
#[derive(Debug, Clone, PartialEq)]
pub enum CalledShowdown {
    UndefinedNoCalls,
    Defined(CalledValues),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalledValues {
    equity: f64,
    utility: ChipExpectation,
}
impl CalledValues {
    pub fn equity(&self) -> f64 {
        self.equity
    }
    pub fn utility(&self) -> ChipExpectation {
        self.utility
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SbEvaluation {
    fold: ChipExpectation,
    shove: ChipExpectation,
    called: CalledShowdown,
    calling_mass: f64,
    mixed: Option<ChipExpectation>,
    resolved: bool,
    usage: PayoffUsage,
}
impl SbEvaluation {
    pub fn fold(&self) -> ChipExpectation {
        self.fold
    }
    pub fn shove(&self) -> ChipExpectation {
        self.shove
    }
    pub fn shove_minus_fold(&self) -> ChipExpectation {
        ChipExpectation {
            chips: self.shove.chips - self.fold.chips,
            big_blind: self.fold.big_blind,
        }
    }
    pub fn called(&self) -> &CalledShowdown {
        &self.called
    }
    pub fn calling_mass(&self) -> f64 {
        self.calling_mass
    }
    pub fn mixed(&self) -> Option<ChipExpectation> {
        self.mixed
    }
    /// Only whether the signed difference exceeds 2*tau_U, not a recommendation.
    pub fn difference_is_resolved(&self) -> bool {
        self.resolved
    }
    pub fn payoff_usage(&self) -> PayoffUsage {
        self.usage
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum BbEvaluation {
    UnreachableInformationSet,
    Reachable(BbValues),
}
#[derive(Debug, Clone, PartialEq)]
pub struct BbValues {
    fold: ChipExpectation,
    call: ChipExpectation,
    reach: f64,
    mixed: Option<ChipExpectation>,
    resolved: bool,
    usage: PayoffUsage,
}
impl BbValues {
    pub fn fold(&self) -> ChipExpectation {
        self.fold
    }
    pub fn call(&self) -> ChipExpectation {
        self.call
    }
    pub fn call_minus_fold(&self) -> ChipExpectation {
        ChipExpectation {
            chips: self.call.chips - self.fold.chips,
            big_blind: self.fold.big_blind,
        }
    }
    pub fn shove_reach(&self) -> f64 {
        self.reach
    }
    pub fn mixed(&self) -> Option<ChipExpectation> {
        self.mixed
    }
    pub fn difference_is_resolved(&self) -> bool {
        self.resolved
    }
    pub fn payoff_usage(&self) -> PayoffUsage {
        self.usage
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct WholeGameEvaluation {
    sb: ChipExpectation,
    usage: PayoffUsage,
    branches: Option<[f64; 3]>,
}
impl WholeGameEvaluation {
    /// [SB fold, BB fold after shove, called]; net utilities remain separate.
    /// None if extra metadata loses representability; legacy value/error behavior
    /// is retained rather than introducing a new diagnostic failure.
    pub fn branch_masses(&self) -> Option<[f64; 3]> {
        self.branches
    }
    pub fn sb(&self) -> ChipExpectation {
        self.sb
    }
    pub fn bb(&self) -> ChipExpectation {
        ChipExpectation {
            chips: -self.sb.chips,
            big_blind: self.sb.big_blind,
        }
    }
    pub fn payoff_usage(&self) -> PayoffUsage {
        self.usage
    }
}

#[derive(Debug, PartialEq)]
pub enum EvaluationError<E> {
    TraversalLimitExceeded {
        limit: u64,
    },
    Input(PayoffError),
    Chance(ChanceError),
    WrongDecision {
        expected: Position,
        actual: Position,
    },
    WorkloadExceeded {
        limit: usize,
    },
    MissingPayoff {
        deal: PrivateDeal,
    },
    Provider(E),
    NumericalDynamicRangeUnsupported(&'static str),
    InvalidCalculation,
}
impl<E: fmt::Display> fmt::Display for EvaluationError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TraversalLimitExceeded { limit } => {
                write!(f, "compatible-pair traversal capacity {limit} exhausted")
            }
            Self::Input(e) => write!(f, "{e}"),
            Self::Chance(e) => write!(f, "{e}"),
            Self::WrongDecision { expected, actual } => {
                write!(f, "requires {expected:?} decision, got {actual:?}")
            }
            Self::WorkloadExceeded { limit } => {
                write!(f, "payoff request capacity {limit} exhausted")
            }
            Self::MissingPayoff { deal } => {
                write!(f, "missing required supplied payoff for {deal:?}")
            }
            Self::Provider(e) => write!(f, "payoff provider failed: {e}"),
            Self::NumericalDynamicRangeUnsupported(stage) => {
                write!(f, "numerical dynamic range unsupported at {stage}")
            }
            Self::InvalidCalculation => {
                write!(f, "nonfinite or out-of-bounds fixed-policy calculation")
            }
        }
    }
}
impl<E: Error + 'static> Error for EvaluationError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Input(e) => Some(e),
            Self::Chance(e) => Some(e),
            Self::Provider(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Sum {
    sum: f64,
    correction: f64,
}
impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.sum + value;
        self.correction += if self.sum.abs() >= value.abs() {
            (self.sum - next) + value
        } else {
            (value - next) + self.sum
        };
        self.sum = next;
    }
    fn total(&self) -> f64 {
        self.sum + self.correction
    }
}
fn product<E>(a: f64, b: f64) -> Result<f64, EvaluationError<E>> {
    let result = a * b;
    if a != 0.0 && b != 0.0 && result == 0.0 {
        return Err(EvaluationError::NumericalDynamicRangeUnsupported(
            "weighted product",
        ));
    }
    if !result.is_finite() {
        return Err(EvaluationError::InvalidCalculation);
    }
    Ok(result)
}
fn divide<E>(a: f64, b: f64) -> Result<f64, EvaluationError<E>> {
    let result = a / b;
    if a != 0.0 && result == 0.0 {
        return Err(EvaluationError::NumericalDynamicRangeUnsupported(
            "chance weighting",
        ));
    }
    if !result.is_finite() {
        return Err(EvaluationError::InvalidCalculation);
    }
    Ok(result)
}
fn mixture<E>(p: [f64; 2], primary: f64, fold: f64) -> Result<f64, EvaluationError<E>> {
    let mut sum = Sum::default();
    sum.add(product(p[1], primary)?);
    sum.add(product(p[0], fold)?);
    Ok(sum.total())
}
fn require_decision<E>(obs: &Observation, expected: Position) -> Result<(), EvaluationError<E>> {
    if obs.position() == expected {
        Ok(())
    } else {
        Err(EvaluationError::WrongDecision {
            expected,
            actual: obs.position(),
        })
    }
}
fn conditional_payoff<E, F>(
    distribution: &ConditionalDistribution,
    obs: &Observation,
    source: &mut BoundedPayoffs<F>,
) -> Result<f64, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    let mut sum = Sum::default();
    let mut terms = Vec::with_capacity(distribution.entries().len());
    let mut maximum = 0.0_f64;
    let mut lost_product = false;
    for &(opponent, weight) in distribution.entries() {
        let deal = match obs.position() {
            Position::SmallBlindButton => PrivateDeal::new(obs.own_hand(), opponent),
            Position::BigBlind => PrivateDeal::new(opponent, obs.own_hand()),
        }
        .map_err(EvaluationError::Chance)?;
        let sb = source.request(deal)?;
        let utility = if obs.position() == Position::SmallBlindButton {
            sb
        } else {
            -sb
        };
        let weighted = weight * utility;
        lost_product |= utility != 0.0 && weighted == 0.0;
        maximum = maximum.max(utility.abs());
        sum.add(weighted);
        terms.push((weight, utility));
    }
    let ordinary = sum.total();
    if !lost_product && ordinary.is_finite() && ordinary.abs() <= maximum {
        return Ok(ordinary);
    }
    // A representable mean can survive when individual tiny products cannot.
    // Maximum-scale payoffs only when needed, preserving the ordinary path's
    // dynamic range (unnecessary scaling could lose a tiny mixed tail).
    // Divide by the compensated posterior sum to preserve constant endpoints.
    let mut scaled = Sum::default();
    let mut mass = Sum::default();
    for (weight, utility) in terms {
        scaled.add(product(weight, divide(utility, maximum)?)?);
        mass.add(weight);
    }
    product(divide(scaled.total(), mass.total())?, maximum)
}

/// Evaluate BOTH SB counterfactual actions, independent of own policy probability.
/// Uses only legitimate observation and supplied policies/data. Optional own
/// policy adds mixed value, never suppresses a required counterfactual lookup.
pub fn evaluate_sb<E, F>(
    obs: &Observation,
    bb_policy: &ActionPolicy,
    own_policy: Option<&ActionPolicy>,
    source: &mut BoundedPayoffs<F>,
) -> Result<SbEvaluation, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    require_decision(obs, Position::SmallBlindButton)?;
    bb_policy
        .require_role(PolicyRole::BigBlindCall)
        .map_err(EvaluationError::Chance)?;
    if let Some(p) = own_policy {
        p.require_role(PolicyRole::SmallBlindShove)
            .map_err(EvaluationError::Chance)?;
    }
    let config = obs.config();
    source.check_config(config)?;
    let before = source.usage();
    let fold = value(
        config,
        -(config.posted_blind(Position::SmallBlindButton) as f64),
        1.0,
    )?;
    let b = config.posted_blind(Position::BigBlind) as f64;
    let (distribution, fold_mass) =
        obs.calling_distribution_with_fold(bb_policy)
            .map_err(|e| match e {
                crate::information::InformationError::Chance(cause) => {
                    EvaluationError::Chance(cause)
                }
                _ => EvaluationError::InvalidCalculation,
            })?;
    let (mass, called, shove) = match distribution {
        CallDistribution::NoCalls => (
            0.0,
            CalledShowdown::UndefinedNoCalls,
            product(fold_mass, b)?,
        ),
        CallDistribution::Calls(d) => {
            let utility = value(config, conditional_payoff(&d, obs, source)?, 1.0)?;
            let equity = (utility.chips / config.starting_stack() as f64 + 1.0) / 2.0;
            if !equity.is_finite() || !(0.0..=1.0).contains(&equity) {
                return Err(EvaluationError::InvalidCalculation);
            }
            (
                d.reach(),
                CalledShowdown::Defined(CalledValues { equity, utility }),
                mixture([fold_mass, d.reach()], utility.chips, b)?,
            )
        }
    };
    let shove = value(config, shove, 1.0)?;
    let delta = value(config, shove.chips - fold.chips, 2.0)?;
    let mixed = own_policy
        .map(|p| {
            mixture(p.probabilities(obs.own_hand()), shove.chips, fold.chips)
                .and_then(|v| value(config, v, 1.0))
        })
        .transpose()?;
    Ok(SbEvaluation {
        fold,
        shove,
        called,
        calling_mass: mass,
        mixed,
        resolved: delta.chips.abs() > 2.0 * utility_tolerance(config.starting_stack()),
        usage: source.usage().since(before),
    })
}

/// Evaluate BOTH BB actions only after an observed shove. Provider identity stays
/// ordered SB/BB although BB is acting. Structural zero yields no conditional EVs.
pub fn evaluate_bb<E, F>(
    obs: &Observation,
    sb_policy: &ActionPolicy,
    own_policy: Option<&ActionPolicy>,
    source: &mut BoundedPayoffs<F>,
) -> Result<BbEvaluation, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    require_decision(obs, Position::BigBlind)?;
    sb_policy
        .require_role(PolicyRole::SmallBlindShove)
        .map_err(EvaluationError::Chance)?;
    if let Some(p) = own_policy {
        p.require_role(PolicyRole::BigBlindCall)
            .map_err(EvaluationError::Chance)?;
    }
    let config = obs.config();
    source.check_config(config)?;
    let before = source.usage();
    let distribution = obs.shove_posterior(sb_policy).map_err(|e| match e {
        crate::information::InformationError::Chance(cause) => EvaluationError::Chance(cause),
        _ => EvaluationError::InvalidCalculation,
    })?;
    let ShoveDistribution::Reached(d) = distribution else {
        return Ok(BbEvaluation::UnreachableInformationSet);
    };
    let fold = value(
        config,
        -(config.posted_blind(Position::BigBlind) as f64),
        1.0,
    )?;
    let call = value(config, conditional_payoff(&d, obs, source)?, 1.0)?;
    let delta = value(config, call.chips - fold.chips, 2.0)?;
    let mixed = own_policy
        .map(|p| {
            mixture(p.probabilities(obs.own_hand()), call.chips, fold.chips)
                .and_then(|v| value(config, v, 1.0))
        })
        .transpose()?;
    Ok(BbEvaluation::Reachable(BbValues {
        fold,
        call,
        reach: d.reach(),
        mixed,
        resolved: delta.chips.abs() > 2.0 * utility_tolerance(config.starting_stack()),
        usage: source.usage().since(before),
    }))
}

/// Independent factored direct form over supplied complete policies.
/// SB-fold chance is combined analytically. Only positive shove/call pairs are
/// visited; compatible zero-call BB folds are combined through their total mass.
/// Private chance appears once; supplied showdown payoffs already include board
/// chance. No conditional evaluator, CFR traversal or equity kernel is called.
/// A finite explicit callback budget is mandatory; dense real-poker feasibility
/// is unverified. Ordinary use/tests must supply independently bounded data.
pub fn evaluate_whole_game<E, F>(
    config: &GameConfig,
    sb_policy: &ActionPolicy,
    bb_policy: &ActionPolicy,
    source: &mut BoundedPayoffs<F>,
) -> Result<WholeGameEvaluation, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    evaluate_whole_game_inner(config, sb_policy, bb_policy, source, None)
}
/// Opt-in cumulative counting; no change to the uncounted entry point's formula.
#[derive(Debug)]
pub struct TraversalBudget {
    limit: u64,
    used: u64,
}
impl TraversalBudget {
    pub fn new(limit: u64) -> Self {
        Self { limit, used: 0 }
    }
    pub fn used(&self) -> u64 {
        self.used
    }
    fn visit<E>(&mut self) -> Result<(), EvaluationError<E>> {
        if self.used == self.limit {
            return Err(EvaluationError::TraversalLimitExceeded { limit: self.limit });
        }
        self.used += 1;
        Ok(())
    }
}
pub fn evaluate_whole_game_counted<E, F>(
    config: &GameConfig,
    sb_policy: &ActionPolicy,
    bb_policy: &ActionPolicy,
    source: &mut BoundedPayoffs<F>,
    budget: &mut TraversalBudget,
) -> Result<WholeGameEvaluation, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    evaluate_whole_game_inner(config, sb_policy, bb_policy, source, Some(budget))
}
fn evaluate_whole_game_inner<E, F>(
    config: &GameConfig,
    sb_policy: &ActionPolicy,
    bb_policy: &ActionPolicy,
    source: &mut BoundedPayoffs<F>,
    mut budget: Option<&mut TraversalBudget>,
) -> Result<WholeGameEvaluation, EvaluationError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    sb_policy
        .require_role(PolicyRole::SmallBlindShove)
        .map_err(EvaluationError::Chance)?;
    bb_policy
        .require_role(PolicyRole::BigBlindCall)
        .map_err(EvaluationError::Chance)?;
    source.check_config(*config)?;
    let before = source.usage();
    let mut folds = Sum::default();
    for (_, [fold, _]) in sb_policy.paired_entries() {
        folds.add(fold);
    }
    let sb_fold_mass = divide(folds.total(), EXACT_COMBINATIONS as f64)?;
    let mut total = Sum::default();
    total.add(product(
        sb_fold_mass,
        -(config.posted_blind(Position::SmallBlindButton) as f64),
    )?);
    let mut callers = Vec::new();
    let mut nonunit_folders = Vec::new();
    for (hand, p) in bb_policy.paired_entries() {
        if p[1] > 0.0 {
            callers.push((hand, p));
        } else if p[0] != 1.0 {
            nonunit_folders.push((hand, p[0]));
        }
    }
    let mut bb_fold_weights = Sum::default();
    let mut called_weights = Sum::default();
    for (h, [own_fold, q]) in sb_policy.paired_entries().filter(|&(_, p)| p[1] > 0.0) {
        let mut call_weights = Sum::default();
        let mut fold_weights = Sum::default();
        let mut visited = 0;
        for &(v, [fold, c]) in &callers {
            if !h.compatible(v) {
                continue;
            }
            if let Some(work) = budget.as_deref_mut() {
                work.visit()?;
            }
            visited += 1;
            fold_weights.add(fold);
            call_weights.add(c);
            let joint = divide(product(q, c)?, ORDERED_DEALS as f64)?;
            let deal = PrivateDeal::new(h, v).map_err(EvaluationError::Chance)?;
            let utility = source.request(deal)?;
            total.add(product(joint, utility)?);
        }
        // Scalar zero-call rows have fold exactly1. Count these compatible
        // rows as integers; no cancellation or dense scan is needed. Nonunit
        // retained zero-call rows are a distinct, budgeted exceptional scan.
        for &(v, fold) in &nonunit_folders {
            if !h.compatible(v) {
                continue;
            }
            if let Some(work) = budget.as_deref_mut() {
                work.visit()?;
            }
            visited += 1;
            fold_weights.add(fold);
        }
        fold_weights.add((COMPATIBLE_OPPONENTS - visited) as f64);
        let c = divide(call_weights.total(), COMPATIBLE_OPPONENTS as f64)?;
        let f = divide(fold_weights.total(), COMPATIBLE_OPPONENTS as f64)?;
        if !(0.0..=1.0).contains(&c) || !(0.0..=1.0).contains(&f) {
            return Err(EvaluationError::InvalidCalculation);
        }
        // Per-h three terminal masses normalize independently of the payoff.
        let qc = product(q, c)?;
        called_weights.add(qc);
        let qfold = product(q, f)?;
        let mut branches = Sum::default();
        branches.add(own_fold);
        branches.add(qfold);
        branches.add(qc);
        if (branches.total() - 1.0).abs() > 1e-12 {
            return Err(EvaluationError::InvalidCalculation);
        }
        // Verify positive per-h chance reach is representable before reduction.
        let _ = divide(qfold, EXACT_COMBINATIONS as f64)?;
        bb_fold_weights.add(qfold);
    }
    let bb_fold_mass = divide(bb_fold_weights.total(), EXACT_COMBINATIONS as f64)?;
    total.add(product(
        bb_fold_mass,
        config.posted_blind(Position::BigBlind) as f64,
    )?);
    let called_weight = called_weights.total();
    let called_mass = called_weight / EXACT_COMBINATIONS as f64;
    let branches = if called_weight != 0.0 && called_mass == 0.0 {
        None
    } else {
        Some([sb_fold_mass, bb_fold_mass, called_mass])
    };
    Ok(WholeGameEvaluation {
        sb: value(*config, total.total(), 1.0)?,
        usage: source.usage().since(before),
        branches,
    })
}
