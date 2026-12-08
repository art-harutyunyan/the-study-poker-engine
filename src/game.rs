//! Restricted heads-up push/fold configuration and public state (ADR-0005).
//! Atomic betting successors and exact terminal chips; no hidden cards or EV.

use std::fmt;

/// Nonnegative integer chips; the starting-stack domain is at most 2^52.
pub type Chips = u64;
/// Accepted maximum pre-hand stack per player.
pub const MAX_STARTING_STACK: Chips = 1 << 52;

/// An opaque seat label. Exactly two distinct labels are assigned by GameConfig.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeatId(u8);

impl SeatId {
    pub const fn new(value: u8) -> Self {
        Self(value)
    }
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// The only two positions; the small blind is always the Button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    SmallBlindButton,
    BigBlind,
}

impl Position {
    const fn index(self) -> usize {
        match self {
            Self::SmallBlindButton => 0,
            Self::BigBlind => 1,
        }
    }
}

/// Fixed two-seat, equal-stack, one-chip-unit game with no optional poker features.
/// Constructors cannot express extra players, unequal stacks or alternate positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameConfig {
    seats: [SeatId; 2],
    starting_stack: Chips,
    blinds: [Chips; 2],
    total_chips: Chips,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    ZeroStartingStack,
    ZeroBlind(Position),
    BlindOrder,
    InsufficientStack,
    /// Unsupported numerical domain, distinct from invalid poker ordering.
    StackLimitExceeded {
        supplied: Chips,
        maximum: Chips,
    },
    DuplicateSeats(SeatId),
    ArithmeticOverflow,
}

impl GameConfig {
    /// Assign SB/Button and BB by argument role, validating S > b > s > 0.
    pub fn new(
        small_blind: SeatId,
        big_blind: SeatId,
        starting_stack: Chips,
        small_blind_amount: Chips,
        big_blind_amount: Chips,
    ) -> Result<Self, ConfigError> {
        if starting_stack == 0 {
            return Err(ConfigError::ZeroStartingStack);
        }
        if starting_stack > MAX_STARTING_STACK {
            return Err(ConfigError::StackLimitExceeded {
                supplied: starting_stack,
                maximum: MAX_STARTING_STACK,
            });
        }
        if small_blind_amount == 0 {
            return Err(ConfigError::ZeroBlind(Position::SmallBlindButton));
        }
        if big_blind_amount == 0 {
            return Err(ConfigError::ZeroBlind(Position::BigBlind));
        }
        if big_blind_amount <= small_blind_amount {
            return Err(ConfigError::BlindOrder);
        }
        if starting_stack <= big_blind_amount {
            return Err(ConfigError::InsufficientStack);
        }
        if small_blind == big_blind {
            return Err(ConfigError::DuplicateSeats(small_blind));
        }
        let total_chips = starting_stack
            .checked_mul(2)
            .ok_or(ConfigError::ArithmeticOverflow)?;
        Ok(Self {
            seats: [small_blind, big_blind],
            starting_stack,
            blinds: [small_blind_amount, big_blind_amount],
            total_chips,
        })
    }
    pub fn seat(self, position: Position) -> SeatId {
        self.seats[position.index()]
    }
    pub fn position(self, seat: SeatId) -> Option<Position> {
        if self.seats[0] == seat {
            Some(Position::SmallBlindButton)
        } else if self.seats[1] == seat {
            Some(Position::BigBlind)
        } else {
            None
        }
    }
    pub fn starting_stack(self) -> Chips {
        self.starting_stack
    }
    pub fn posted_blind(self, position: Position) -> Chips {
        self.blinds[position.index()]
    }
    pub fn total_chips(self) -> Chips {
        self.total_chips
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid or unsupported HU game configuration: {self:?}")
    }
}
impl std::error::Error for ConfigError {}

/// Strategic actions only; there are no checks, limps or partial raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Fold,
    Shove,
    Call,
}

/// Actor-tagged public history entry. A description, not an applied action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionRecord {
    actor: SeatId,
    action: Action,
}

impl ActionRecord {
    pub const fn new(actor: SeatId, action: Action) -> Self {
        Self { actor, action }
    }
    pub const fn actor(self) -> SeatId {
        self.actor
    }
    pub const fn action(self) -> Action {
        self.action
    }
}

/// CalledAllIn is chance pending, not a settled terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    SmallBlindDecision,
    BigBlindResponse,
    CalledAllIn,
    Settled,
}

impl GamePhase {
    /// Derive the actor for this phase description. State/history consistency is
    /// checked by GameState::validate, not implied by constructing an enum value.
    pub fn acting_player(self, config: &GameConfig) -> Option<SeatId> {
        match self {
            Self::SmallBlindDecision => Some(config.seat(Position::SmallBlindButton)),
            Self::BigBlindResponse => Some(config.seat(Position::BigBlind)),
            Self::CalledAllIn | Self::Settled => None,
        }
    }
    pub fn legal_actions(self) -> &'static [Action] {
        match self {
            Self::SmallBlindDecision => &[Action::Fold, Action::Shove],
            Self::BigBlindResponse => &[Action::Fold, Action::Call],
            Self::CalledAllIn | Self::Settled => &[],
        }
    }
    /// Validate a history description, without constructing a state or moving chips.
    pub fn validate_history(
        self,
        config: &GameConfig,
        history: &[ActionRecord],
    ) -> Result<(), StateError> {
        let sb = config.seat(Position::SmallBlindButton);
        let bb = config.seat(Position::BigBlind);
        let sf = ActionRecord::new(sb, Action::Fold);
        let ss = ActionRecord::new(sb, Action::Shove);
        let bf = ActionRecord::new(bb, Action::Fold);
        let bc = ActionRecord::new(bb, Action::Call);
        let valid = match self {
            Self::SmallBlindDecision => history.is_empty(),
            Self::BigBlindResponse => history == [ss],
            Self::CalledAllIn => history == [ss, bc],
            Self::Settled => history == [sf] || history == [ss, bf] || history == [ss, bc],
        };
        if valid {
            Ok(())
        } else {
            Err(StateError::HistoryPhaseMismatch(self))
        }
    }
    /// Check one proposed action; does not append history or transfer chips.
    pub fn validate_action(
        self,
        config: &GameConfig,
        actor: SeatId,
        action: Action,
    ) -> Result<(), ActionError> {
        let expected = self
            .acting_player(config)
            .ok_or(ActionError::NoStrategicActions(self))?;
        if actor != expected {
            return Err(ActionError::WrongActor {
                expected,
                actual: actor,
            });
        }
        if !self.legal_actions().contains(&action) {
            return Err(ActionError::IllegalAction {
                phase: self,
                action,
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateError {
    ArithmeticOverflow(&'static str),
    HistoryPhaseMismatch(GamePhase),
    PlayerBalance(Position),
    PotMismatch,
    ChipConservation,
    PhaseAmountsMismatch,
    MissingSettlement,
    UnexpectedSettlement,
    SettlementHistoryMismatch,
    LiveFundsAfterSettlement,
    SettlementLedgerMismatch {
        field: &'static str,
        expected: [Chips; 2],
        observed: [Chips; 2],
    },
    SettlementPotExhaustion {
        committed: Chips,
        distributed: Chips,
    },
    SettlementFinalStack {
        position: Position,
        expected: Chips,
        observed: Chips,
    },
    UtilityConservation,
    UtilityBounds(Position),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    InvalidState(StateError),
    NoStrategicActions(GamePhase),
    WrongActor { expected: SeatId, actual: SeatId },
    IllegalAction { phase: GamePhase, action: Action },
}

/// Terminal event labels; a deterministic showdown result is supplied separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalOutcome {
    SmallBlindFold,
    BigBlindFold,
    SmallBlindWin,
    BigBlindWin,
    Tie,
}

/// Supplied deterministic chance result, not a poker-hand evaluation.
/// Fold outcomes cannot be passed to showdown settlement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowdownOutcome {
    SmallBlindWin,
    BigBlindWin,
    Tie,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionError {
    InvalidAction(ActionError),
    InvalidState(StateError),
    InvalidSuccessor(StateError),
    ShowdownNotPending(GamePhase),
    ArithmeticOverflow(&'static str),
}

/// Immutable historical accounting, with all arrays ordered [SB, BB].
/// No public constructor. Final balances are authoritative in GameState;
/// final_stacks/terminal_utilities expose those balances and derived net chips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlementRecord {
    outcome: TerminalOutcome,
    gross_contributions: [Chips; 2],
    returned: [Chips; 2],
    awards: [Chips; 2],
}

impl SettlementRecord {
    pub fn outcome(&self) -> TerminalOutcome {
        self.outcome
    }
    pub fn gross_contributions(&self) -> [Chips; 2] {
        self.gross_contributions
    }
    pub fn returned(&self) -> [Chips; 2] {
        self.returned
    }
    pub fn awards(&self) -> [Chips; 2] {
        self.awards
    }
}

/// Public chip/history state; contains no private cards, boards or solver data.
/// The constructor builds the post-blind SB decision. Immutable transition APIs
/// publish only validated successors; read-only validation never applies actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    config: GameConfig,
    remaining: [Chips; 2],
    contributions: [Chips; 2],
    pot: Chips,
    history: Vec<ActionRecord>,
    phase: GamePhase,
    settlement: Option<SettlementRecord>,
}

impl GameState {
    /// Return a complete validated successor; leave self unchanged on success/failure.
    pub fn apply_action(&self, actor: SeatId, action: Action) -> Result<Self, TransitionError> {
        self.validate_action(actor, action)
            .map_err(TransitionError::InvalidAction)?;
        let mut next = self.clone();
        next.history.push(ActionRecord::new(actor, action));
        match action {
            Action::Shove => {
                next.commit_remaining(Position::SmallBlindButton)?;
                next.phase = GamePhase::BigBlindResponse;
            }
            Action::Call => {
                next.commit_remaining(Position::BigBlind)?;
                next.phase = GamePhase::CalledAllIn;
            }
            Action::Fold => {
                let outcome = match self.phase {
                    GamePhase::SmallBlindDecision => TerminalOutcome::SmallBlindFold,
                    GamePhase::BigBlindResponse => TerminalOutcome::BigBlindFold,
                    _ => unreachable!("validated fold is at a player decision"),
                };
                next.settle_terminal(outcome)?;
            }
        }
        next.validate().map_err(TransitionError::InvalidSuccessor)?;
        Ok(next)
    }
    /// Resolve only CalledAllIn. This does not append a strategic action or evaluate cards.
    pub fn settle_showdown(&self, outcome: ShowdownOutcome) -> Result<Self, TransitionError> {
        self.validate().map_err(TransitionError::InvalidState)?;
        if self.phase != GamePhase::CalledAllIn {
            return Err(TransitionError::ShowdownNotPending(self.phase));
        }
        let outcome = match outcome {
            ShowdownOutcome::SmallBlindWin => TerminalOutcome::SmallBlindWin,
            ShowdownOutcome::BigBlindWin => TerminalOutcome::BigBlindWin,
            ShowdownOutcome::Tie => TerminalOutcome::Tie,
        };
        let mut next = self.clone();
        next.settle_terminal(outcome)?;
        next.validate().map_err(TransitionError::InvalidSuccessor)?;
        Ok(next)
    }
    /// Final balances in [SB, BB] order, absent until settlement.
    pub fn final_stacks(&self) -> Result<Option<[Chips; 2]>, StateError> {
        self.validate()?;
        Ok((self.phase == GamePhase::Settled).then_some(self.remaining))
    }
    /// Realized net chips relative to pre-hand S, in [SB, BB] order; no EV calculation.
    pub fn terminal_utilities(&self) -> Result<Option<[i64; 2]>, StateError> {
        self.validate()?;
        if self.phase != GamePhase::Settled {
            return Ok(None);
        }
        net_utilities(self.remaining, self.config.starting_stack).map(Some)
    }

    // Mutate only an unpublished candidate; callers validate before and after.
    fn commit_remaining(&mut self, position: Position) -> Result<(), TransitionError> {
        let i = position.index();
        let additional = self.remaining[i];
        self.remaining[i] = self.remaining[i].checked_sub(additional).ok_or(
            TransitionError::ArithmeticOverflow("action remaining subtraction"),
        )?;
        self.contributions[i] = self.contributions[i].checked_add(additional).ok_or(
            TransitionError::ArithmeticOverflow("action contribution addition"),
        )?;
        self.pot = self
            .pot
            .checked_add(additional)
            .ok_or(TransitionError::ArithmeticOverflow("action pot addition"))?;
        Ok(())
    }

    fn settle_terminal(&mut self, outcome: TerminalOutcome) -> Result<(), TransitionError> {
        let gross = self.contributions;
        let matched_each = gross[0].min(gross[1]);
        let returned = [
            gross[0]
                .checked_sub(matched_each)
                .ok_or(TransitionError::ArithmeticOverflow("SB unmatched return"))?,
            gross[1]
                .checked_sub(matched_each)
                .ok_or(TransitionError::ArithmeticOverflow("BB unmatched return"))?,
        ];
        let matched_pot = matched_each
            .checked_mul(2)
            .ok_or(TransitionError::ArithmeticOverflow("matched pot"))?;
        let awards = match outcome {
            TerminalOutcome::SmallBlindFold | TerminalOutcome::BigBlindWin => [0, matched_pot],
            TerminalOutcome::BigBlindFold | TerminalOutcome::SmallBlindWin => [matched_pot, 0],
            TerminalOutcome::Tie => [matched_each, matched_each],
        };
        for i in 0..2 {
            self.remaining[i] = self.remaining[i]
                .checked_add(returned[i])
                .and_then(|sum| sum.checked_add(awards[i]))
                .ok_or(TransitionError::ArithmeticOverflow("final stack transfer"))?;
        }
        self.contributions = [0, 0];
        self.pot = 0;
        self.settlement = Some(SettlementRecord {
            outcome,
            gross_contributions: gross,
            returned,
            awards,
        });
        self.phase = GamePhase::Settled;
        Ok(())
    }
    /// Construct the initial public state, atomically after mandatory posts.
    pub fn new(config: GameConfig) -> Result<Self, StateError> {
        let remaining = [
            config
                .starting_stack
                .checked_sub(config.blinds[0])
                .ok_or(StateError::ArithmeticOverflow("SB blind subtraction"))?,
            config
                .starting_stack
                .checked_sub(config.blinds[1])
                .ok_or(StateError::ArithmeticOverflow("BB blind subtraction"))?,
        ];
        let pot = config.blinds[0]
            .checked_add(config.blinds[1])
            .ok_or(StateError::ArithmeticOverflow("blind pot addition"))?;
        let state = Self {
            config,
            remaining,
            contributions: config.blinds,
            pot,
            history: Vec::new(),
            phase: GamePhase::SmallBlindDecision,
            settlement: None,
        };
        state.validate()?;
        Ok(state)
    }
    pub fn config(&self) -> GameConfig {
        self.config
    }
    pub fn starting_stack(&self, _position: Position) -> Chips {
        self.config.starting_stack()
    }
    pub fn posted_blind(&self, position: Position) -> Chips {
        self.config.posted_blind(position)
    }
    pub fn remaining(&self, position: Position) -> Chips {
        self.remaining[position.index()]
    }
    pub fn contribution(&self, position: Position) -> Chips {
        self.contributions[position.index()]
    }
    pub fn pot(&self) -> Chips {
        self.pot
    }
    pub fn history(&self) -> &[ActionRecord] {
        &self.history
    }
    pub fn phase(&self) -> GamePhase {
        self.phase
    }
    pub fn acting_player(&self) -> Option<SeatId> {
        self.phase.acting_player(&self.config)
    }
    pub fn legal_actions(&self) -> &'static [Action] {
        self.phase.legal_actions()
    }
    pub fn settlement(&self) -> Option<&SettlementRecord> {
        self.settlement.as_ref()
    }
    /// Validate live state invariants or complete historical terminal accounting.
    pub fn validate(&self) -> Result<(), StateError> {
        self.phase.validate_history(&self.config, &self.history)?;
        if self.phase == GamePhase::Settled {
            let record = self
                .settlement
                .as_ref()
                .ok_or(StateError::MissingSettlement)?;
            if self.pot != 0 || self.contributions != [0, 0] {
                return Err(StateError::LiveFundsAfterSettlement);
            }
            let total = self.remaining[0]
                .checked_add(self.remaining[1])
                .ok_or(StateError::ArithmeticOverflow("final stack sum"))?;
            if total != self.config.total_chips {
                return Err(StateError::ChipConservation);
            }
            let last = self.history.last().map(|entry| entry.action);
            let matching = match record.outcome {
                TerminalOutcome::SmallBlindFold => {
                    self.history.len() == 1 && last == Some(Action::Fold)
                }
                TerminalOutcome::BigBlindFold => {
                    self.history.len() == 2 && last == Some(Action::Fold)
                }
                TerminalOutcome::SmallBlindWin
                | TerminalOutcome::BigBlindWin
                | TerminalOutcome::Tie => last == Some(Action::Call),
            };
            if !matching {
                return Err(StateError::SettlementHistoryMismatch);
            }
            self.validate_settlement_finances(record)?;
            return Ok(());
        }
        if self.settlement.is_some() {
            return Err(StateError::UnexpectedSettlement);
        }
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            let i = position.index();
            let balance = self.remaining[i]
                .checked_add(self.contributions[i])
                .ok_or(StateError::ArithmeticOverflow("player balance"))?;
            if balance != self.config.starting_stack {
                return Err(StateError::PlayerBalance(position));
            }
        }
        let contributions = self.contributions[0]
            .checked_add(self.contributions[1])
            .ok_or(StateError::ArithmeticOverflow("contribution sum"))?;
        if contributions != self.pot {
            return Err(StateError::PotMismatch);
        }
        let total = self.remaining[0]
            .checked_add(self.remaining[1])
            .and_then(|sum| sum.checked_add(self.pot))
            .ok_or(StateError::ArithmeticOverflow("live total chips"))?;
        if total != self.config.total_chips {
            return Err(StateError::ChipConservation);
        }
        let expected = match self.phase {
            GamePhase::SmallBlindDecision => self.config.blinds,
            GamePhase::BigBlindResponse => [self.config.starting_stack, self.config.blinds[1]],
            GamePhase::CalledAllIn => [self.config.starting_stack; 2],
            GamePhase::Settled => unreachable!("settled branch returned above"),
        };
        if self.contributions != expected {
            return Err(StateError::PhaseAmountsMismatch);
        }
        Ok(())
    }
    pub fn validate_action(&self, actor: SeatId, action: Action) -> Result<(), ActionError> {
        self.validate().map_err(ActionError::InvalidState)?;
        self.phase.validate_action(&self.config, actor, action)
    }

    // Independently check the approved outcome table, not merely the transition's
    // total-chip sum or its min-contribution settlement algorithm.
    fn validate_settlement_finances(&self, record: &SettlementRecord) -> Result<(), StateError> {
        let stack = self.config.starting_stack;
        let [small, big] = self.config.blinds;
        let (gross, returned, awards) = match record.outcome {
            TerminalOutcome::SmallBlindFold => (
                [small, big],
                [
                    0,
                    big.checked_sub(small)
                        .ok_or(StateError::ArithmeticOverflow("blind difference"))?,
                ],
                [
                    0,
                    small
                        .checked_mul(2)
                        .ok_or(StateError::ArithmeticOverflow("twice SB"))?,
                ],
            ),
            TerminalOutcome::BigBlindFold => (
                [stack, big],
                [
                    stack
                        .checked_sub(big)
                        .ok_or(StateError::ArithmeticOverflow("uncalled shove"))?,
                    0,
                ],
                [
                    big.checked_mul(2)
                        .ok_or(StateError::ArithmeticOverflow("twice BB"))?,
                    0,
                ],
            ),
            TerminalOutcome::SmallBlindWin => {
                ([stack, stack], [0, 0], [self.config.total_chips, 0])
            }
            TerminalOutcome::BigBlindWin => ([stack, stack], [0, 0], [0, self.config.total_chips]),
            TerminalOutcome::Tie => ([stack, stack], [0, 0], [stack, stack]),
        };
        if record.gross_contributions != gross {
            return Err(StateError::SettlementLedgerMismatch {
                field: "gross_contributions",
                expected: gross,
                observed: record.gross_contributions,
            });
        }
        let committed = gross[0]
            .checked_add(gross[1])
            .ok_or(StateError::ArithmeticOverflow("historical pot"))?;
        let distributed = record
            .returned
            .iter()
            .chain(record.awards.iter())
            .try_fold(0_u64, |sum, &amount| {
                sum.checked_add(amount)
                    .ok_or(StateError::ArithmeticOverflow("returns and awards sum"))
            })?;
        if distributed != committed {
            return Err(StateError::SettlementPotExhaustion {
                committed,
                distributed,
            });
        }
        for (field, expected, observed) in [
            ("returned", returned, record.returned),
            ("awards", awards, record.awards),
        ] {
            if expected != observed {
                return Err(StateError::SettlementLedgerMismatch {
                    field,
                    expected,
                    observed,
                });
            }
        }
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            let i = position.index();
            let expected = stack
                .checked_sub(gross[i])
                .and_then(|rest| rest.checked_add(returned[i]))
                .and_then(|sum| sum.checked_add(awards[i]))
                .ok_or(StateError::ArithmeticOverflow("historical final stack"))?;
            if self.remaining[i] != expected {
                return Err(StateError::SettlementFinalStack {
                    position,
                    expected,
                    observed: self.remaining[i],
                });
            }
        }
        let utilities = net_utilities(self.remaining, stack)?;
        let bound = i64::try_from(stack)
            .map_err(|_| StateError::ArithmeticOverflow("utility bound conversion"))?;
        let lower = bound
            .checked_neg()
            .ok_or(StateError::ArithmeticOverflow("utility lower bound"))?;
        for position in [Position::SmallBlindButton, Position::BigBlind] {
            if utilities[position.index()] < lower || utilities[position.index()] > bound {
                return Err(StateError::UtilityBounds(position));
            }
        }
        if utilities[0]
            .checked_add(utilities[1])
            .ok_or(StateError::ArithmeticOverflow("utility sum"))?
            != 0
        {
            return Err(StateError::UtilityConservation);
        }
        Ok(())
    }
}

fn net_utilities(final_stacks: [Chips; 2], starting: Chips) -> Result<[i64; 2], StateError> {
    let starting = i64::try_from(starting)
        .map_err(|_| StateError::ArithmeticOverflow("starting stack signed conversion"))?;
    let mut utilities = [0; 2];
    for i in 0..2 {
        let final_stack = i64::try_from(final_stacks[i])
            .map_err(|_| StateError::ArithmeticOverflow("final stack signed conversion"))?;
        utilities[i] = final_stack
            .checked_sub(starting)
            .ok_or(StateError::ArithmeticOverflow("signed utility subtraction"))?;
    }
    Ok(utilities)
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid HU public state: {self:?}")
    }
}
impl std::error::Error for StateError {}
impl fmt::Display for ActionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid HU action: {self:?}")
    }
}
impl std::error::Error for ActionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidState(e) => Some(e),
            _ => None,
        }
    }
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HU transition failed: {self:?}")
    }
}
impl std::error::Error for TransitionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidAction(error) => Some(error),
            Self::InvalidState(error) | Self::InvalidSuccessor(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "game/tests.rs"]
mod tests;
