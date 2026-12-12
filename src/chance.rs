//! Uniform exact private-card chance and supplied action-conditioned distributions.
//! No board enumeration, equity calculation, policy optimization or action EV.

use crate::cards::Card;
use crate::combos::{Combo, all_combos};
use crate::game::Position;
use std::fmt;

/// C(52,2): each player's marginal exact-hand denominator.
pub const EXACT_COMBINATIONS: usize = 1326;
/// C(50,2): opponent-hand denominator conditional on one's known exact hand.
pub const COMPATIBLE_OPPONENTS: usize = 1225;
/// Ordered SB/BB compatible joint-deal denominator, 1326*1225.
pub const ORDERED_DEALS: u64 = 1_624_350;
const PROBABILITY_TOLERANCE: f64 = 1e-12;

/// Marginal probability of any particular exact hand, for either position.
pub fn marginal_probability() -> f64 {
    1.0 / EXACT_COMBINATIONS as f64
}
/// Joint probability of an ordered (SB, BB) exact deal; zero for overlap.
pub fn joint_probability(sb: Combo, bb: Combo) -> f64 {
    if sb.compatible(bb) {
        1.0 / ORDERED_DEALS as f64
    } else {
        0.0
    }
}
/// Uniform opponent prior given one's exact hand, before an action is observed.
pub fn conditional_probability(own: Combo, opponent: Combo) -> f64 {
    if own.compatible(opponent) {
        1.0 / COMPATIBLE_OPPONENTS as f64
    } else {
        0.0
    }
}
/// Lazy canonical scan: exactly 1225 distinct combinations, no class expansion.
pub fn compatible_opponents(own: Combo) -> impl Iterator<Item = Combo> {
    all_combos().filter(move |&other| own.compatible(other))
}

/// Internal mathematical deal, ordered by position. Never an observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrivateDeal {
    sb_hand: Combo,
    bb_hand: Combo,
}
impl PrivateDeal {
    /// Validate compatibility; Combo already guarantees distinct canonical cards.
    pub fn new(sb_hand: Combo, bb_hand: Combo) -> Result<Self, ChanceError> {
        if let Some(card) = sb_hand
            .cards()
            .into_iter()
            .find(|card| bb_hand.cards().contains(card))
        {
            return Err(ChanceError::OverlappingHands { card });
        }
        Ok(Self { sb_hand, bb_hand })
    }
    /// Internal payoff/traversal access, not player-visible information.
    pub fn hand(self, position: Position) -> Combo {
        match position {
            Position::SmallBlindButton => self.sb_hand,
            Position::BigBlind => self.bb_hand,
        }
    }
}

/// The primary action and decision role of a complete exact-combo policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyRole {
    SmallBlindShove,
    BigBlindCall,
}

/// Supplied action probabilities at 1326 separate own-hand information sets.
/// Values need not sum to one across hands. Each row retains [Fold, Primary].
/// This is neither a solver result nor a strategy serialization schema.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionPolicy {
    role: PolicyRole,
    probabilities: [[f64; 2]; EXACT_COMBINATIONS],
}
impl ActionPolicy {
    /// Validate the complete input before any blockers: unique full coverage and
    /// strict finite [0,1] scalars. Missing entries never default to zero.
    pub fn new(
        role: PolicyRole,
        entries: impl IntoIterator<Item = (Combo, f64)>,
    ) -> Result<Self, ChanceError> {
        Self::from_pairs(role, entries.into_iter().map(|(h, p)| (h, [1.0 - p, p])))
    }
    /// Checked complete [Fold, Primary] rows. Retains BOTH components unchanged,
    /// including tiny positive mass alongside a dominant component rounded to1.
    /// Unlike `new`, neither component is derived from its opposite.
    pub fn from_pairs(
        role: PolicyRole,
        entries: impl IntoIterator<Item = (Combo, [f64; 2])>,
    ) -> Result<Self, ChanceError> {
        let mut probabilities = [[0.0; 2]; EXACT_COMBINATIONS];
        let mut seen = [false; EXACT_COMBINATIONS];
        let mut supplied = 0;
        for (hand, pair) in entries {
            // Check primary first, preserving scalar constructor error semantics.
            for probability in [pair[1], pair[0]] {
                if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
                    return Err(ChanceError::InvalidProbability { hand, probability });
                }
            }
            if (pair[0] + pair[1] - 1.0).abs() > PROBABILITY_TOLERANCE {
                return Err(ChanceError::InvalidDistribution);
            }
            let index = combo_index(hand);
            if seen[index] {
                return Err(ChanceError::DuplicateCombination(hand));
            }
            seen[index] = true;
            probabilities[index] = pair;
            supplied += 1;
        }
        if supplied != EXACT_COMBINATIONS {
            return Err(ChanceError::MissingCombinations {
                supplied,
                expected: EXACT_COMBINATIONS,
            });
        }
        Ok(Self {
            role,
            probabilities,
        })
    }
    pub fn role(&self) -> PolicyRole {
        self.role
    }
    /// Primary action probability for this exact own hand, not a chance mass.
    pub fn probability(&self, hand: Combo) -> f64 {
        self.probabilities(hand)[1]
    }
    pub fn fold_probability(&self, hand: Combo) -> f64 {
        self.probabilities(hand)[0]
    }
    pub fn probabilities(&self, hand: Combo) -> [f64; 2] {
        self.probabilities[combo_index(hand)]
    }
    /// Canonical exact-combo order independent of supplied input order.
    pub fn entries(&self) -> impl Iterator<Item = (Combo, f64)> + '_ {
        self.paired_entries().map(|(h, p)| (h, p[1]))
    }
    /// Complete canonical own-hand coverage with unchanged [Fold, Primary] rows.
    pub fn paired_entries(&self) -> impl Iterator<Item = (Combo, [f64; 2])> + '_ {
        all_combos().zip(self.probabilities.iter().copied())
    }
    pub(crate) fn require_role(&self, expected: PolicyRole) -> Result<(), ChanceError> {
        if self.role == expected {
            Ok(())
        } else {
            Err(ChanceError::WrongPolicyRole {
                expected,
                actual: self.role,
            })
        }
    }
}

// Offset in existing all_combos() low/high-ID order. Identity remains Combo's;
// this is only compact array addressing, not a second card representation.
fn combo_index(hand: Combo) -> usize {
    let [low, high] = hand.cards().map(|card| usize::from(card.id()));
    low * (103 - low) / 2 + high - low - 1
}

/// Valid positive action reach and normalized compatible opponent posterior.
/// Sparse entries contain positive mass only, in canonical exact-combo order.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalDistribution {
    reach: f64,
    entries: Vec<(Combo, f64)>,
}
impl ConditionalDistribution {
    /// Chance-averaged action probability conditional on one's known hand.
    pub fn reach(&self) -> f64 {
        self.reach
    }
    pub fn entries(&self) -> &[(Combo, f64)] {
        &self.entries
    }
    /// Zero for blocked or zero-action-probability combinations.
    pub fn probability(&self, hand: Combo) -> f64 {
        self.entries
            .iter()
            .find_map(|&(h, p)| (h == hand).then_some(p))
            .unwrap_or(0.0)
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum CallDistribution {
    /// All compatible BB call scalars are exactly zero; no posterior exists.
    NoCalls,
    Calls(ConditionalDistribution),
}
#[derive(Debug, Clone, PartialEq)]
pub enum ShoveDistribution {
    /// All compatible SB shove scalars are exactly zero; no posterior exists.
    UnreachableInformationSet,
    Reached(ConditionalDistribution),
}

/// C(h) and P(v|h,call) from SB's own hand and a validated BB call policy only.
pub fn calling_distribution(
    sb_hand: Combo,
    policy: &ActionPolicy,
) -> Result<CallDistribution, ChanceError> {
    policy.require_role(PolicyRole::BigBlindCall)?;
    Ok(match condition(sb_hand, policy, None)? {
        None => CallDistribution::NoCalls,
        Some(d) => CallDistribution::Calls(d),
    })
}
/// Independent fold reach is reduced during the SAME compatible-hand scan as
/// the primary distribution, never reconstructed from a rounded aggregate.
pub(crate) fn calling_distribution_with_fold(
    sb_hand: Combo,
    policy: &ActionPolicy,
) -> Result<(CallDistribution, f64), ChanceError> {
    policy.require_role(PolicyRole::BigBlindCall)?;
    let mut folds = 0.0;
    let distribution = match condition(sb_hand, policy, Some(&mut folds))? {
        None => CallDistribution::NoCalls,
        Some(d) => CallDistribution::Calls(d),
    };
    Ok((distribution, folds))
}
/// Mathematical Z(v) and P(h|v,shove), not evidence a shove was observed.
/// State-associated callers should use Observation::shove_posterior, which
/// requires an actual public shove and legitimate BB response decision.
pub fn conditional_shove_distribution(
    bb_hand: Combo,
    policy: &ActionPolicy,
) -> Result<ShoveDistribution, ChanceError> {
    policy.require_role(PolicyRole::SmallBlindShove)?;
    Ok(match condition(bb_hand, policy, None)? {
        None => ShoveDistribution::UnreachableInformationSet,
        Some(d) => ShoveDistribution::Reached(d),
    })
}

fn compensated_sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = 0.0_f64;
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

fn condition(
    own: Combo,
    policy: &ActionPolicy,
    fold_mass: Option<&mut f64>,
) -> Result<Option<ConditionalDistribution>, ChanceError> {
    let mut entries = Vec::new();
    let mut folds = Vec::new();
    for hand in compatible_opponents(own) {
        let [fold, weight] = policy.probabilities(hand);
        if fold_mass.is_some() {
            folds.push(fold);
        }
        if weight > 0.0 {
            entries.push((hand, weight));
        }
    }
    if let Some(mass) = fold_mass {
        let sum = compensated_sum(folds.into_iter());
        *mass = sum / COMPATIBLE_OPPONENTS as f64;
        if sum != 0.0 && *mass == 0.0 {
            return Err(ChanceError::NumericalDynamicRangeUnsupported("fold reach"));
        }
        if !mass.is_finite() || !(0.0..=1.0).contains(mass) {
            return Err(ChanceError::InvalidDistribution);
        }
    }
    if entries.is_empty() {
        return Ok(None);
    }
    let maximum = entries
        .iter()
        .map(|&(_, weight)| weight)
        .fold(0.0_f64, f64::max);
    for (_, weight) in &mut entries {
        *weight /= maximum;
        if *weight == 0.0 {
            return Err(ChanceError::NumericalDynamicRangeUnsupported(
                "scaled weight",
            ));
        }
    }
    let sum = compensated_sum(entries.iter().map(|&(_, weight)| weight));
    // Preserve uniform min-subnormal weights: divide the bounded scaled sum
    // before multiplying by maximum, rather than underflowing each w/1225.
    let reach = maximum * (sum / COMPATIBLE_OPPONENTS as f64);
    if reach == 0.0 {
        return Err(ChanceError::NumericalDynamicRangeUnsupported(
            "action reach",
        ));
    }
    if !reach.is_finite() || !(0.0..=1.0).contains(&reach) {
        return Err(ChanceError::InvalidDistribution);
    }
    for (_, weight) in &mut entries {
        *weight /= sum;
        if *weight == 0.0 {
            return Err(ChanceError::NumericalDynamicRangeUnsupported(
                "posterior probability",
            ));
        }
        if !weight.is_finite() || !(0.0..=1.0).contains(weight) {
            return Err(ChanceError::InvalidDistribution);
        }
    }
    let normalized = compensated_sum(entries.iter().map(|&(_, p)| p));
    if !normalized.is_finite() || (normalized - 1.0).abs() > PROBABILITY_TOLERANCE {
        return Err(ChanceError::InvalidDistribution);
    }
    Ok(Some(ConditionalDistribution { reach, entries }))
}

#[derive(Debug, PartialEq)]
pub enum ChanceError {
    OverlappingHands {
        card: Card,
    },
    MissingCombinations {
        supplied: usize,
        expected: usize,
    },
    DuplicateCombination(Combo),
    InvalidProbability {
        hand: Combo,
        probability: f64,
    },
    WrongPolicyRole {
        expected: PolicyRole,
        actual: PolicyRole,
    },
    NumericalDynamicRangeUnsupported(&'static str),
    InvalidDistribution,
}
impl fmt::Display for ChanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverlappingHands { card } => write!(f, "private hands overlap at {card}"),
            Self::MissingCombinations { supplied, expected } => write!(
                f,
                "policy covers {supplied} combinations; requires {expected}"
            ),
            Self::DuplicateCombination(hand) => write!(f, "duplicate policy combination {hand:?}"),
            Self::InvalidProbability { hand, probability } => {
                write!(f, "invalid action probability {probability} for {hand:?}")
            }
            Self::WrongPolicyRole { expected, actual } => {
                write!(f, "expected {expected:?} policy, got {actual:?}")
            }
            Self::NumericalDynamicRangeUnsupported(stage) => {
                write!(f, "numerical dynamic range unsupported at {stage}")
            }
            Self::InvalidDistribution => {
                write!(f, "nonfinite, out-of-bounds or non-normalized distribution")
            }
        }
    }
}
impl std::error::Error for ChanceError {}
