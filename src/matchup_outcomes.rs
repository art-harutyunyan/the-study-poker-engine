//! Supplied exact-count arithmetic, not genuine generation or source attestation.
use crate::matchup_symmetry::{CanonicalMapping, CanonicalMatchup, MatchupOrientation};
use crate::{
    game::GameConfig,
    utility::{ExpectedShowdownUtility, UtilityError, utility_from_supplied_complete_counts},
};
use std::fmt;

/// Fixed C(48,5) denominator for the supported preflop model.
pub const COMPLETE_BOARDS: u32 = 1_712_304;
/// Eight-byte W,T payload. Validation is arithmetic only, not generation provenance.
/// This in-memory representation is not a finalized serialization format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactOutcomeCounts {
    wins: u32,
    ties: u32,
}
#[derive(Debug, PartialEq, Eq)]
pub enum OutcomeError {
    InvalidCounts {
        wins: u32,
        ties: u32,
    },
    ArithmeticOverflow(&'static str),
    CanonicalMismatch {
        expected: CanonicalMatchup,
        supplied: CanonicalMatchup,
    },
    AsymmetricSelfReversal,
    Utility(UtilityError),
}
impl fmt::Display for OutcomeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCounts { wins, ties } => write!(
                f,
                "invalid supplied outcome counts: W={wins}, T={ties}, N={COMPLETE_BOARDS}"
            ),
            Self::ArithmeticOverflow(operation) => {
                write!(f, "supplied outcome arithmetic overflow: {operation}")
            }
            Self::CanonicalMismatch { expected, supplied } => write!(
                f,
                "canonical outcome identity mismatch: expected {}, supplied {}",
                expected.key(),
                supplied.key()
            ),
            Self::AsymmetricSelfReversal => write!(
                f,
                "self-reversing outcome association requires symmetric win/loss counts"
            ),
            Self::Utility(source) => write!(f, "supplied outcome utility conversion: {source}"),
        }
    }
}
impl std::error::Error for OutcomeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Utility(source) => Some(source),
            _ => None,
        }
    }
}
impl ExactOutcomeCounts {
    pub fn new(wins: u32, ties: u32) -> Result<Self, OutcomeError> {
        let sum = wins
            .checked_add(ties)
            .ok_or(OutcomeError::ArithmeticOverflow("wins plus ties"))?;
        COMPLETE_BOARDS
            .checked_sub(sum)
            .ok_or(OutcomeError::InvalidCounts { wins, ties })?;
        Ok(Self { wins, ties })
    }
    pub fn wins(self) -> u32 {
        self.wins
    }
    pub fn ties(self) -> u32 {
        self.ties
    }
    pub fn losses(self) -> u32 {
        COMPLETE_BOARDS - self.wins - self.ties
    }
    pub fn total(self) -> u32 {
        COMPLETE_BOARDS
    }
    pub fn signed_difference(self) -> i128 {
        i128::from(self.wins) - i128::from(self.losses())
    }
    /// Exact fractions remain unreduced. Valid counts bound each numerator by2N.
    pub fn equity(self) -> ExactEquity {
        ExactEquity {
            sb: 2 * u64::from(self.wins) + u64::from(self.ties),
            bb: 2 * u64::from(self.losses()) + u64::from(self.ties),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactEquity {
    sb: u64,
    bb: u64,
}
impl ExactEquity {
    pub fn sb_numerator(self) -> u64 {
        self.sb
    }
    pub fn bb_numerator(self) -> u64 {
        self.bb
    }
    pub fn denominator(self) -> u64 {
        2 * u64::from(COMPLETE_BOARDS)
    }
}

#[derive(Debug, Clone, Copy)]
/// Supplied counts in canonical orientation. A sealed association is not source attestation.
pub struct CanonicalOutcomeRecord {
    canonical: CanonicalMatchup,
    counts: ExactOutcomeCounts,
    self_reversing: bool,
}
impl CanonicalOutcomeRecord {
    /// Counts must already be in canonical, not original requested, orientation.
    /// Arithmetic consistency cannot verify whether any genuine enumeration occurred.
    pub fn new(
        mapping: &CanonicalMapping,
        counts: ExactOutcomeCounts,
    ) -> Result<Self, OutcomeError> {
        if mapping.is_self_reversing() && counts.wins() != counts.losses() {
            return Err(OutcomeError::AsymmetricSelfReversal);
        }
        Ok(Self {
            canonical: mapping.canonical(),
            counts,
            self_reversing: mapping.is_self_reversing(),
        })
    }
    pub fn canonical(self) -> CanonicalMatchup {
        self.canonical
    }
    pub fn counts(self) -> ExactOutcomeCounts {
        self.counts
    }
    /// Reconstruct requested SB/BB counts without changing canonical stored evidence.
    pub fn for_mapping(
        self,
        mapping: &CanonicalMapping,
    ) -> Result<RequestedOutcomes, OutcomeError> {
        if self.canonical != mapping.canonical() {
            return Err(OutcomeError::CanonicalMismatch {
                expected: self.canonical,
                supplied: mapping.canonical(),
            });
        }
        if self.self_reversing != mapping.is_self_reversing() {
            return Err(OutcomeError::AsymmetricSelfReversal);
        }
        let counts = match mapping.orientation() {
            MatchupOrientation::Preserved => self.counts,
            MatchupOrientation::Exchanged => {
                ExactOutcomeCounts::new(self.counts.losses(), self.counts.ties())?
            }
        };
        Ok(RequestedOutcomes {
            mapping: *mapping,
            counts,
        })
    }
}
/// Original ordered private deal and reconstructed supplied counts. Never attested genuine data.
#[derive(Debug, Clone, Copy)]
pub struct RequestedOutcomes {
    mapping: CanonicalMapping,
    counts: ExactOutcomeCounts,
}
impl RequestedOutcomes {
    pub fn mapping(self) -> CanonicalMapping {
        self.mapping
    }
    pub fn counts(self) -> ExactOutcomeCounts {
        self.counts
    }
    pub fn equity(self) -> ExactEquity {
        self.counts.equity()
    }
    /// Arithmetic-only called-showdown expectation in the supplied valid config.
    /// No genuine origin is established, no equity is invoked and no state is settled.
    pub fn called_utility(
        self,
        config: &GameConfig,
    ) -> Result<ExpectedShowdownUtility, OutcomeError> {
        utility_from_supplied_complete_counts(
            config,
            self.counts.wins(),
            self.counts.losses(),
            self.counts.ties(),
        )
        .map_err(OutcomeError::Utility)
    }
}
