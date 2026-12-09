//! The fixed one-ante, one-bet Kuhn research game (ADR-0006).
use crate::cfr::{BinaryStrategy, CfrError};
use std::fmt;
mod arithmetic;
mod direct;
mod solver;
mod traversal;
pub use direct::{ProfileValue, evaluate_profile};
pub use solver::{IterationReport, KuhnSolver, MAX_KUHN_ITERATIONS};
pub use traversal::{CounterfactualSnapshot, counterfactual_snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Jack,
    Queen,
    King,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    One,
    Two,
}
impl Player {
    fn index(self) -> usize {
        match self {
            Self::One => 0,
            Self::Two => 1,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Check,
    Bet,
    Fold,
    Call,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    Empty,
    K,
    B,
    Kb,
    Kk,
    Bf,
    Bc,
    Kbf,
    Kbc,
}
impl History {
    pub fn actor(self) -> Option<Player> {
        match self {
            Self::Empty | Self::Kb => Some(Player::One),
            Self::K | Self::B => Some(Player::Two),
            _ => None,
        }
    }
    pub fn legal_actions(self) -> &'static [Action] {
        match self {
            Self::Empty | Self::K => &[Action::Check, Action::Bet],
            Self::B | Self::Kb => &[Action::Fold, Action::Call],
            _ => &[],
        }
    }
    pub fn successor(self, action: Action) -> Result<Self, KuhnError> {
        match (self, action) {
            (Self::Empty, Action::Check) => Ok(Self::K),
            (Self::Empty, Action::Bet) => Ok(Self::B),
            (Self::K, Action::Check) => Ok(Self::Kk),
            (Self::K, Action::Bet) => Ok(Self::Kb),
            (Self::B, Action::Fold) => Ok(Self::Bf),
            (Self::B, Action::Call) => Ok(Self::Bc),
            (Self::Kb, Action::Fold) => Ok(Self::Kbf),
            (Self::Kb, Action::Call) => Ok(Self::Kbc),
            _ => Err(KuhnError::IllegalAction),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KuhnError {
    DuplicateCard,
    IllegalAction,
    InvalidInformationSet,
    TerminalObservation,
    DuplicateInformationSet,
    IncompleteProfile,
    Numerical(CfrError),
    CountInconsistency,
    WorkloadLimit,
    AtInformationSet {
        key: InformationSet,
        operation: &'static str,
        source: CfrError,
    },
}
impl fmt::Display for KuhnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Kuhn: {self:?}")
    }
}
impl std::error::Error for KuhnError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Numerical(source) | Self::AtInformationSet { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deal([Rank; 2]);
impl Deal {
    pub fn new(p1: Rank, p2: Rank) -> Result<Self, KuhnError> {
        if p1 == p2 {
            Err(KuhnError::DuplicateCard)
        } else {
            Ok(Self([p1, p2]))
        }
    }
    pub fn ranks(self) -> [Rank; 2] {
        self.0
    }
    pub fn probability(self) -> f64 {
        1.0 / 6.0
    }
}
pub fn deals() -> [Deal; 6] {
    use Rank::*;
    [
        Deal([Jack, Queen]),
        Deal([Jack, King]),
        Deal([Queen, Jack]),
        Deal([Queen, King]),
        Deal([King, Jack]),
        Deal([King, Queen]),
    ]
}

/// This type fixes the Kuhn rules identity; hidden opponent rank is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InformationSet {
    actor: Player,
    own: Rank,
    history: History,
}
impl InformationSet {
    pub fn new(actor: Player, own: Rank, history: History) -> Result<Self, KuhnError> {
        if history.actor() != Some(actor) {
            return Err(KuhnError::InvalidInformationSet);
        }
        Ok(Self {
            actor,
            own,
            history,
        })
    }
    pub fn actor(self) -> Player {
        self.actor
    }
    pub fn own_rank(self) -> Rank {
        self.own
    }
    pub fn history(self) -> History {
        self.history
    }
    pub fn legal_actions(self) -> &'static [Action] {
        self.history.legal_actions()
    }
    fn index(self) -> usize {
        let group = match self.history {
            History::Empty => 0,
            History::K => 1,
            History::B => 2,
            History::Kb => 3,
            _ => unreachable!("validated decision key"),
        };
        group * 3
            + match self.own {
                Rank::Jack => 0,
                Rank::Queen => 1,
                Rank::King => 2,
            }
    }
}
pub fn information_sets() -> [InformationSet; 12] {
    std::array::from_fn(|i| {
        let (actor, history) = [
            (Player::One, History::Empty),
            (Player::Two, History::K),
            (Player::Two, History::B),
            (Player::One, History::Kb),
        ][i / 3];
        InformationSet {
            actor,
            own: [Rank::Jack, Rank::Queen, Rank::King][i % 3],
            history,
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    key: InformationSet,
}
impl Observation {
    pub fn information_set(self) -> InformationSet {
        self.key
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    deal: Deal,
    history: History,
}
impl State {
    pub fn new(deal: Deal) -> Self {
        Self {
            deal,
            history: History::Empty,
        }
    }
    pub fn history(self) -> History {
        self.history
    }
    pub fn apply(self, action: Action) -> Result<Self, KuhnError> {
        Ok(Self {
            history: self.history.successor(action)?,
            ..self
        })
    }
    pub fn observation(self) -> Result<Observation, KuhnError> {
        let actor = self.history.actor().ok_or(KuhnError::TerminalObservation)?;
        Ok(Observation {
            key: InformationSet::new(actor, self.deal.0[actor.index()], self.history)?,
        })
    }
    pub fn contributions(self) -> [i8; 2] {
        match self.history {
            History::Empty | History::K | History::Kk => [1, 1],
            History::B | History::Bf => [2, 1],
            History::Kb | History::Kbf => [1, 2],
            History::Bc | History::Kbc => [2, 2],
        }
    }
    pub fn pot(self) -> i8 {
        self.contributions().iter().sum()
    }
    pub fn awards(self) -> Option<[i8; 2]> {
        if self.history.actor().is_some() {
            return None;
        }
        let winner = match self.history {
            History::Bf => 0,
            History::Kbf => 1,
            _ => usize::from(self.deal.0[0] < self.deal.0[1]),
        };
        let mut awards = [0, 0];
        awards[winner] = self.pot();
        Some(awards)
    }
    pub fn utilities(self) -> Option<[i8; 2]> {
        self.awards().map(|a| {
            let c = self.contributions();
            [a[0] - c[0], a[1] - c[1]]
        })
    }
}

/// Complete immutable profile, ordered by information_sets().
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Profile([BinaryStrategy; 12]);
impl Profile {
    pub fn new(
        entries: impl IntoIterator<Item = (InformationSet, BinaryStrategy)>,
    ) -> Result<Self, KuhnError> {
        let mut slots = [None; 12];
        for (key, strategy) in entries {
            if slots[key.index()].replace(strategy).is_some() {
                return Err(KuhnError::DuplicateInformationSet);
            }
        }
        let mut strategies = [BinaryStrategy::uniform(); 12];
        for (out, slot) in strategies.iter_mut().zip(slots) {
            *out = slot.ok_or(KuhnError::IncompleteProfile)?;
        }
        Ok(Self(strategies))
    }
    pub fn uniform() -> Self {
        Self([BinaryStrategy::uniform(); 12])
    }
    pub fn strategy(self, key: InformationSet) -> BinaryStrategy {
        self.0[key.index()]
    }
}
