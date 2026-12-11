//! Legitimate acting-player snapshots and restricted HU information-set identity.
//! Internal deal access is deliberately absent from observations and keys.
use crate::chance::{
    self, ActionPolicy, CallDistribution, ChanceError, PolicyRole, PrivateDeal, ShoveDistribution,
};
use crate::combos::Combo;
use crate::game::{
    Action, ActionRecord, GameConfig, GamePhase, GameState, Position, SeatId, StateError,
};
use std::fmt;

/// Engine-internal composition, not a player observation or strategy input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InternalGameContext {
    public: GameState,
    deal: PrivateDeal,
}
impl InternalGameContext {
    pub fn new(public: GameState, deal: PrivateDeal) -> Result<Self, InformationError> {
        public.validate().map_err(InformationError::InvalidState)?;
        Ok(Self { public, deal })
    }
    pub fn public_state(&self) -> &GameState {
        &self.public
    }
    /// For internal mathematical consumers only; never retained by Observation.
    pub fn private_deal(&self) -> PrivateDeal {
        self.deal
    }
    pub fn observation(&self, actor: SeatId) -> Result<Observation, InformationError> {
        let position = decision_position(&self.public, actor)?;
        Observation::new(&self.public, actor, self.deal.hand(position))
    }
}

/// Immutable snapshot: public state values and only the acting player's hand.
/// No opponent hand, full deal, internal-state reference, outcome or EV accessor.
/// The direct constructor validates public applicability; it does not attest
/// the supplied own hand against a deal. InternalGameContext supplies that binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    identity: InformationSetKey,
    phase: GamePhase,
    remaining: [u64; 2],
    contributions: [u64; 2],
    pot: u64,
}
impl Observation {
    pub fn new(
        state: &GameState,
        actor: SeatId,
        own_hand: Combo,
    ) -> Result<Self, InformationError> {
        let position = decision_position(state, actor)?;
        let positions = [Position::SmallBlindButton, Position::BigBlind];
        Ok(Self {
            identity: InformationSetKey {
                config: state.config(),
                actor,
                position,
                own_hand,
                history: state.history().to_vec(),
            },
            phase: state.phase(),
            remaining: positions.map(|p| state.remaining(p)),
            contributions: positions.map(|p| state.contribution(p)),
            pot: state.pot(),
        })
    }
    pub fn config(&self) -> GameConfig {
        self.identity.config
    }
    pub fn actor(&self) -> SeatId {
        self.identity.actor
    }
    pub fn position(&self) -> Position {
        self.identity.position
    }
    pub fn own_hand(&self) -> Combo {
        self.identity.own_hand
    }
    pub fn history(&self) -> &[ActionRecord] {
        &self.identity.history
    }
    pub fn legal_actions(&self) -> &'static [Action] {
        self.phase.legal_actions()
    }
    pub fn remaining(&self, position: Position) -> u64 {
        self.remaining[position_index(position)]
    }
    pub fn contribution(&self, position: Position) -> u64 {
        self.contributions[position_index(position)]
    }
    pub fn pot(&self) -> u64 {
        self.pot
    }
    pub fn information_set(&self) -> InformationSetKey {
        self.identity.clone()
    }
    /// Compatible uniform prior P(opponent|own) before action conditioning.
    pub fn compatible_prior(&self) -> impl Iterator<Item = (Combo, f64)> {
        chance::compatible_opponents(self.own_hand())
            .map(|h| (h, 1.0 / chance::COMPATIBLE_OPPONENTS as f64))
    }
    /// Own primary action lookup at this legitimate decision; roles must match.
    pub fn action_probability(&self, policy: &ActionPolicy) -> Result<f64, InformationError> {
        let role = match self.position() {
            Position::SmallBlindButton => PolicyRole::SmallBlindShove,
            Position::BigBlind => PolicyRole::BigBlindCall,
        };
        policy
            .require_role(role)
            .map_err(InformationError::Chance)?;
        Ok(policy.probability(self.own_hand()))
    }
    /// Hypothetical BB call conditioning at the initial SB decision, not shove EV.
    pub fn calling_distribution(
        &self,
        policy: &ActionPolicy,
    ) -> Result<CallDistribution, InformationError> {
        self.require_position(Position::SmallBlindButton)?;
        chance::calling_distribution(self.own_hand(), policy).map_err(InformationError::Chance)
    }
    pub(crate) fn calling_distribution_with_fold(
        &self,
        policy: &ActionPolicy,
    ) -> Result<(CallDistribution, f64), InformationError> {
        self.require_position(Position::SmallBlindButton)?;
        chance::calling_distribution_with_fold(self.own_hand(), policy)
            .map_err(InformationError::Chance)
    }
    /// Posterior after the actually observed public SB shove, only at BB response.
    pub fn shove_posterior(
        &self,
        policy: &ActionPolicy,
    ) -> Result<ShoveDistribution, InformationError> {
        self.require_position(Position::BigBlind)?;
        chance::conditional_shove_distribution(self.own_hand(), policy)
            .map_err(InformationError::Chance)
    }
    fn require_position(&self, expected: Position) -> Result<(), InformationError> {
        if self.position() == expected {
            Ok(())
        } else {
            Err(InformationError::WrongDecision {
                expected,
                actual: self.position(),
            })
        }
    }
}

/// Value identity for this fixed restricted HU game, with integer one-chip units,
/// no ante/rake/bounty/ICM and the accepted fold/shove, fold/call rules implicit
/// in this dedicated type. No production wire/hash format is selected.
/// Monetary state is derived from validated config/history, not a hidden key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformationSetKey {
    config: GameConfig,
    actor: SeatId,
    position: Position,
    own_hand: Combo,
    history: Vec<ActionRecord>,
}
impl InformationSetKey {
    pub fn config(&self) -> GameConfig {
        self.config
    }
    pub fn actor(&self) -> SeatId {
        self.actor
    }
    pub fn position(&self) -> Position {
        self.position
    }
    pub fn own_hand(&self) -> Combo {
        self.own_hand
    }
    pub fn history(&self) -> &[ActionRecord] {
        &self.history
    }
}

fn decision_position(state: &GameState, actor: SeatId) -> Result<Position, InformationError> {
    state.validate().map_err(InformationError::InvalidState)?;
    let expected = state
        .acting_player()
        .ok_or(InformationError::NoActingPlayer(state.phase()))?;
    if actor != expected {
        return Err(InformationError::WrongActor {
            expected,
            actual: actor,
        });
    }
    // Validated phase/actor fixes the position without accepting unknown seats.
    Ok(match state.phase() {
        GamePhase::SmallBlindDecision => Position::SmallBlindButton,
        GamePhase::BigBlindResponse => Position::BigBlind,
        _ => return Err(InformationError::NoActingPlayer(state.phase())),
    })
}
fn position_index(position: Position) -> usize {
    match position {
        Position::SmallBlindButton => 0,
        Position::BigBlind => 1,
    }
}
#[derive(Debug, PartialEq)]
pub enum InformationError {
    InvalidState(StateError),
    WrongActor {
        expected: SeatId,
        actual: SeatId,
    },
    NoActingPlayer(GamePhase),
    WrongDecision {
        expected: Position,
        actual: Position,
    },
    Chance(ChanceError),
}
impl fmt::Display for InformationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidState(e) => write!(f, "invalid observation state: {e}"),
            Self::WrongActor { expected, actual } => {
                write!(f, "expected acting seat {expected:?}, got {actual:?}")
            }
            Self::NoActingPlayer(phase) => write!(f, "no acting-player observation at {phase:?}"),
            Self::WrongDecision { expected, actual } => {
                write!(f, "requires {expected:?} decision, got {actual:?}")
            }
            Self::Chance(e) => write!(f, "conditional distribution failed: {e}"),
        }
    }
}
impl std::error::Error for InformationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidState(e) => Some(e),
            Self::Chance(e) => Some(e),
            _ => None,
        }
    }
}
