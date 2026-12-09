//! Bounded supplied-payoff HU CFR; no implicit equity, matrices or production advice.
use crate::cfr::{BinaryStrategy, CfrError};
use crate::chance::{ActionPolicy, PolicyRole};
use crate::combos::{Combo, all_combos};
use crate::fixed_policy::EvaluationError;
use crate::game::{Action, GameConfig, GameState, Position};
use crate::information::{InformationSetKey, Observation};
use std::{convert::Infallible, fmt, sync::Arc};
mod arithmetic;
mod evaluation;
mod reference;
pub mod results;
mod solver;
pub use evaluation::{HandValues, InputOrigin, Snapshot, evaluate_general, evaluate_selected};
pub use reference::{ReferenceDescription, ReferenceIdentity, ReferenceModel, evaluate_reference};
pub use solver::HuSolver;

pub const HANDS: usize = 1326;
pub const SETS: usize = 2652;
pub const PAIRS: u64 = 1_624_350;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputError {
    Identity,
    Duplicate,
    Incomplete,
    PolicyRepresentation,
    ReferenceValue,
    ReferenceProfile,
    Workload,
    Count,
}
#[derive(Debug)]
pub enum HuError<E = Infallible> {
    Input(InputError),
    Payoff(EvaluationError<E>),
    Numerical {
        slot: Option<usize>,
        source: CfrError,
    },
}
impl<E: fmt::Debug> fmt::Display for HuError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HU CFR: {self:?}")
    }
}
impl<E: std::error::Error + 'static> std::error::Error for HuError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Payoff(e) => Some(e),
            Self::Numerical { source, .. } => Some(source),
            _ => None,
        }
    }
}
fn input<E>(error: InputError) -> HuError<E> {
    HuError::Input(error)
}
fn numeric<E>(source: CfrError) -> HuError<E> {
    HuError::Numerical { slot: None, source }
}

#[derive(Debug, PartialEq, Eq)]
struct Layout {
    config: GameConfig,
    hands: Vec<Combo>,
    keys: Vec<InformationSetKey>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformationSets(Arc<Layout>);
impl InformationSets {
    pub fn new(config: GameConfig) -> Self {
        let hands: Vec<_> = all_combos().collect();
        let initial = GameState::new(config).expect("validated GameConfig");
        let response = initial
            .apply_action(config.seat(Position::SmallBlindButton), Action::Shove)
            .expect("legal initial shove");
        let mut keys = Vec::with_capacity(SETS);
        for (position, state) in [
            (Position::SmallBlindButton, &initial),
            (Position::BigBlind, &response),
        ] {
            for hand in &hands {
                keys.push(
                    Observation::new(state, config.seat(position), *hand)
                        .expect("legitimate decision")
                        .information_set(),
                );
            }
        }
        Self(Arc::new(Layout {
            config,
            hands,
            keys,
        }))
    }
    pub fn config(&self) -> GameConfig {
        self.0.config
    }
    pub fn hands(&self) -> &[Combo] {
        &self.0.hands
    }
    pub fn keys(&self) -> &[InformationSetKey] {
        &self.0.keys
    }
    pub fn slot(&self, key: &InformationSetKey) -> Result<usize, HuError> {
        self.0
            .keys
            .iter()
            .position(|k| k == key)
            .ok_or(input(InputError::Identity))
    }
    pub fn key(&self, position: Position, hand: Combo) -> &InformationSetKey {
        &self.0.keys[offset(position) + combo_index(hand)]
    }
}
fn offset(position: Position) -> usize {
    match position {
        Position::SmallBlindButton => 0,
        Position::BigBlind => HANDS,
    }
}
fn combo_index(hand: Combo) -> usize {
    let [a, b] = hand.cards().map(|c| usize::from(c.id()));
    a * (103 - a) / 2 + b - a - 1
}

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    index: InformationSets,
    strategies: Vec<BinaryStrategy>,
}
impl Profile {
    pub fn uniform(index: InformationSets) -> Self {
        Self {
            index,
            strategies: vec![BinaryStrategy::uniform(); SETS],
        }
    }
    pub fn new(
        index: InformationSets,
        entries: impl IntoIterator<Item = (InformationSetKey, BinaryStrategy)>,
    ) -> Result<Self, HuError> {
        let mut strategies = vec![None; SETS];
        for (key, p) in entries {
            let i = index.slot(&key)?;
            if strategies[i].replace(p).is_some() {
                return Err(input(InputError::Duplicate));
            }
        }
        let strategies = strategies
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(input(InputError::Incomplete))?;
        Ok(Self { index, strategies })
    }
    pub fn index(&self) -> &InformationSets {
        &self.index
    }
    pub fn strategy(&self, key: &InformationSetKey) -> Result<BinaryStrategy, HuError> {
        Ok(self.strategies[self.index.slot(key)?])
    }
    pub fn action_policy(&self, position: Position) -> Result<ActionPolicy, HuError> {
        let probabilities = &self.strategies[offset(position)..offset(position) + HANDS];
        if probabilities.iter().any(|p| {
            let [fold, primary] = p.probabilities();
            fold != 1.0 - primary
        }) {
            return Err(input(InputError::PolicyRepresentation));
        }
        let role = match position {
            Position::SmallBlindButton => PolicyRole::SmallBlindShove,
            Position::BigBlind => PolicyRole::BigBlindCall,
        };
        ActionPolicy::new(
            role,
            self.index
                .hands()
                .iter()
                .copied()
                .zip(probabilities.iter().map(|p| p.probabilities()[1])),
        )
        .map_err(|_| input(InputError::PolicyRepresentation))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub iterations: u64,
    pub pairs: u64,
    pub requests: u64,
    pub reference_terms: u64,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Workload {
    pub iterations: u64,
    pub pairs: u64,
    pub requests: u64,
    pub reference_requests: u64,
    pub reference_terms: u64,
}
impl Workload {
    pub fn engine_equity_calculations(self) -> u64 {
        0
    }
}
#[derive(Debug)]
pub struct Budget {
    limits: Limits,
    used: Workload,
}
impl Budget {
    pub fn new(limits: Limits) -> Result<Self, HuError> {
        if limits.iterations > 100
            || limits.pairs > 4 * PAIRS
            || limits.requests > 4 * PAIRS
            || limits.reference_terms > 530400
        {
            return Err(input(InputError::Workload));
        }
        Ok(Self {
            limits,
            used: Workload::default(),
        })
    }
    pub fn used(&self) -> Workload {
        self.used
    }
}
