//! Called-all-in showdown expectation, distinct from realized payoff or action EV.
use crate::combos::Combo;
use crate::equity::{EquityControl, EquityError, EquityResult, exact_equity};
use crate::game::{GameConfig, GamePhase, GameState, Position, StateError};
use std::fmt;
const COMPLETE_BOARDS: u64 = 1_712_304;

/// Validated net expectation relative to each player's pre-hand stack.
/// SB is Hero and BB is Villain. This does not represent realized balances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpectedShowdownUtility {
    numerator: i128,
    denominator: u64,
    config: GameConfig,
    sb_chips: f64,
}
impl ExpectedShowdownUtility {
    /// Exact configuration used for this expectation; does not attest hand provenance.
    pub fn config(&self) -> GameConfig {
        self.config
    }
    /// Exact signed SB chip numerator S*(W-L); the fraction may be unreduced.
    pub fn numerator(&self) -> i128 {
        self.numerator
    }
    /// Exact positive board-count denominator of the SB chip fraction.
    pub fn denominator(&self) -> u64 {
        self.denominator
    }
    /// SB/Button expected net chips, not a realized stack change.
    pub fn sb_chips(&self) -> f64 {
        self.sb_chips
    }
    /// BB expected net chips, derived by negation.
    pub fn bb_chips(&self) -> f64 {
        -self.sb_chips
    }
    /// SB/Button expectation in units of the configured big blind.
    pub fn sb_big_blinds(&self) -> f64 {
        self.sb_chips / self.config.posted_blind(Position::BigBlind) as f64
    }
    /// BB expectation in units of the configured big blind.
    pub fn bb_big_blinds(&self) -> f64 {
        -self.sb_big_blinds()
    }
}
/// Applicability, mathematical validation, arithmetic or original equity failure.
#[derive(Debug, PartialEq, Eq)]
pub enum UtilityError {
    InvalidState(StateError),
    WrongPhase(GamePhase),
    Equity(EquityError),
    ZeroBoards,
    InvalidCounts {
        wins: u64,
        losses: u64,
        ties: u64,
        total: u64,
    },
    IncompleteBoardCount {
        expected: u64,
        observed: u64,
    },
    ArithmeticOverflow(&'static str),
    NonFiniteUtility,
    UtilityBounds,
}
impl fmt::Display for UtilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidState(e) => write!(f, "invalid showdown state: {e}"),
            Self::WrongPhase(p) => {
                write!(f, "showdown expectation requires CalledAllIn, got {p:?}")
            }
            Self::Equity(e) => write!(f, "showdown equity failed: {e}"),
            Self::ZeroBoards => write!(f, "showdown expectation requires a nonzero board count"),
            Self::InvalidCounts {
                wins,
                losses,
                ties,
                total,
            } => write!(
                f,
                "invalid showdown counts: {wins}+{losses}+{ties} != {total}"
            ),
            Self::IncompleteBoardCount { expected, observed } => {
                write!(f, "expected {expected} complete boards, got {observed}")
            }
            Self::ArithmeticOverflow(op) => write!(f, "showdown arithmetic overflow: {op}"),
            Self::NonFiniteUtility => write!(f, "nonfinite showdown expectation"),
            Self::UtilityBounds => {
                write!(f, "showdown expectation exceeds configured stack bounds")
            }
        }
    }
}
impl std::error::Error for UtilityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidState(e) => Some(e),
            Self::Equity(e) => Some(e),
            _ => None,
        }
    }
}
// Private arithmetic fixture boundary; never constructs a production EquityResult.
#[derive(Clone, Copy)]
struct OutcomeCounts {
    wins: u64,
    losses: u64,
    ties: u64,
    total: u64,
}
impl From<&EquityResult> for OutcomeCounts {
    fn from(result: &EquityResult) -> Self {
        Self {
            wins: result.wins(),
            losses: result.losses(),
            ties: result.ties(),
            total: result.total_boards(),
        }
    }
}
fn from_counts(
    config: &GameConfig,
    counts: OutcomeCounts,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    let OutcomeCounts {
        wins,
        losses,
        ties,
        total,
    } = counts;
    if total == 0 {
        return Err(UtilityError::ZeroBoards);
    }
    if wins
        .checked_add(losses)
        .and_then(|sum| sum.checked_add(ties))
        != Some(total)
    {
        return Err(UtilityError::InvalidCounts {
            wins,
            losses,
            ties,
            total,
        });
    }
    let difference = i128::from(wins).checked_sub(i128::from(losses)).ok_or(
        UtilityError::ArithmeticOverflow("signed outcome difference"),
    )?;
    let numerator = i128::from(config.starting_stack())
        .checked_mul(difference)
        .ok_or(UtilityError::ArithmeticOverflow(
            "stack times outcome difference",
        ))?;
    let denominator = i128::from(total);
    // Convert only here. The exact integer quotient is <=2^52; separating its
    // remainder avoids rounding S*N above S at certain wins near the stack cap.
    let quotient = numerator
        .checked_div(denominator)
        .ok_or(UtilityError::ArithmeticOverflow("rational quotient"))?;
    let remainder = numerator
        .checked_rem(denominator)
        .ok_or(UtilityError::ArithmeticOverflow("rational remainder"))?;
    let sb_chips = quotient as f64 + remainder as f64 / total as f64;
    let result = ExpectedShowdownUtility {
        numerator,
        denominator: total,
        config: *config,
        sb_chips,
    };
    if !result.sb_chips().is_finite() || !result.sb_big_blinds().is_finite() {
        return Err(UtilityError::NonFiniteUtility);
    }
    let stack = config.starting_stack() as f64;
    if result.sb_chips().abs() > stack
        || result.sb_big_blinds().abs() > stack / config.posted_blind(Position::BigBlind) as f64
    {
        return Err(UtilityError::UtilityBounds);
    }
    // Other positional values are always derived by negation.
    Ok(result)
}
fn from_complete_counts(
    config: &GameConfig,
    counts: OutcomeCounts,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    if counts.total != COMPLETE_BOARDS {
        return Err(UtilityError::IncompleteBoardCount {
            expected: COMPLETE_BOARDS,
            observed: counts.total,
        });
    }
    from_counts(config, counts)
}
/// Crate-private arithmetic boundary for validated supplied outcome records.
/// This validates complete counts but does not attest their origin or hand binding.
/// Reuse the accepted converter without constructing an EquityResult.
pub(crate) fn utility_from_supplied_complete_counts(
    config: &GameConfig,
    wins: u32,
    losses: u32,
    ties: u32,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    from_complete_counts(
        config,
        OutcomeCounts {
            wins: u64::from(wins),
            losses: u64::from(losses),
            ties: u64::from(ties),
            total: COMPLETE_BOARDS,
        },
    )
}
/// Convert a complete equity result without calculating equity again.
///
/// Caller supplies SB/Hero, BB/Villain orientation. EquityResult has no hand
/// provenance, so this function cannot attest which hands produced it.
/// Uses the validated equal pre-hand stack, not the current pot or balances.
pub fn expected_showdown_utility(
    config: &GameConfig,
    result: &EquityResult,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    from_complete_counts(config, OutcomeCounts::from(result))
}
/// Expected net payoff of an unresolved valid called all-in for exact hands.
///
/// Validates applicability and overlap before calculation, then calls the real
/// equity kernel once with SB as Hero and the caller's unchanged control.
/// Publishes only complete expectations; never retries or modifies/settles state.
/// Hands are internal payoff inputs, not acting-player strategy observations.
pub fn calculate_called_showdown_utility(
    state: &GameState,
    sb_hand: Combo,
    bb_hand: Combo,
    control: &EquityControl<'_>,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    calculate_with(
        state,
        sb_hand,
        bb_hand,
        control,
        |hero, villain, control| {
            exact_equity(hero, villain, control).map(|result| OutcomeCounts::from(&result))
        },
    )
}
fn calculate_with(
    state: &GameState,
    sb: Combo,
    bb: Combo,
    control: &EquityControl<'_>,
    calculate: impl FnOnce(Combo, Combo, &EquityControl<'_>) -> Result<OutcomeCounts, EquityError>,
) -> Result<ExpectedShowdownUtility, UtilityError> {
    state.validate().map_err(UtilityError::InvalidState)?;
    if state.phase() != GamePhase::CalledAllIn {
        return Err(UtilityError::WrongPhase(state.phase()));
    }
    if let Some(card) = sb
        .cards()
        .into_iter()
        .find(|card| bb.cards().contains(card))
    {
        return Err(UtilityError::Equity(EquityError::OverlappingHoleCards {
            card,
        }));
    }
    let counts = calculate(sb, bb, control).map_err(UtilityError::Equity)?;
    from_complete_counts(&state.config(), counts)
}
#[cfg(test)]
mod tests;
