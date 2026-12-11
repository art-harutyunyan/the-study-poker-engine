// Reuse the unchanged integration-test oracle from private library unit tests.
#[cfg(test)]
extern crate self as study_poker_engine;

pub mod cards;
pub mod cfr;
pub mod chance;
pub mod combos;
pub mod equity;
pub mod evaluator;
pub mod fixed_policy;
pub mod game;
pub mod hu_cfr;
pub mod information;
pub mod kuhn;
pub mod matchup_outcomes;
pub mod matchup_source;
pub mod matchup_symmetry;
pub mod ranges;
pub mod utility;
pub mod verification;

#[cfg(test)]
mod tests {
    #[test]
    fn test_runner_smoke() {
        let sum: u32 = [1, 2, 3].into_iter().sum();
        assert_eq!(sum, 6);
    }
}
