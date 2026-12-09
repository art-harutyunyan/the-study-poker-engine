//! Simultaneous all-information-set publication using the accepted local state.
use super::{
    CounterfactualSnapshot, InformationSet, KuhnError, Profile, counterfactual_snapshot,
    information_sets,
};
use crate::cfr::{AverageStrategy, CounterfactualEvaluation, LocalCfrState, MAX_LOCAL_UPDATES};
pub const MAX_KUHN_ITERATIONS: u64 = 10_000;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct KuhnSolver {
    states: [LocalCfrState; 12],
    completed: u64,
    #[cfg(test)]
    fail_after: Option<usize>,
    #[cfg(test)]
    fail_at_completed: Option<u64>,
}
impl KuhnSolver {
    pub fn completed_iterations(&self) -> u64 {
        self.completed
    }
    pub fn local(&self, key: InformationSet) -> LocalCfrState {
        self.states[key.index()]
    }
    pub fn current_profile(&self) -> Profile {
        Profile(self.states.map(LocalCfrState::current))
    }
    pub fn average_profile(&self) -> Result<Option<Profile>, KuhnError> {
        let mut entries = [crate::cfr::BinaryStrategy::uniform(); 12];
        for key in information_sets() {
            match self.local(key).averages().average().map_err(|source| {
                KuhnError::AtInformationSet {
                    key,
                    operation: "average readout",
                    source,
                }
            })? {
                AverageStrategy::UndefinedAverage => return Ok(None),
                AverageStrategy::Defined(p) => entries[key.index()] = p,
            }
        }
        Ok(Some(Profile(entries)))
    }
    /// One global atomic iteration, capped by this task's Kuhn-only budget.
    pub fn step(&mut self) -> Result<IterationReport, KuhnError> {
        if self.completed >= MAX_KUHN_ITERATIONS {
            return Err(KuhnError::WorkloadLimit);
        }
        let completed = self
            .completed
            .checked_add(1)
            .filter(|t| *t <= MAX_LOCAL_UPDATES)
            .ok_or(KuhnError::WorkloadLimit)?;
        if self
            .states
            .iter()
            .any(|s| s.completed_updates() != self.completed)
        {
            return Err(KuhnError::CountInconsistency);
        }
        let used = self.current_profile();
        let snapshot = counterfactual_snapshot(&used)?;
        let mut states = self.states;
        for key in information_sets() {
            let i = key.index();
            let local = self.states[i];
            let q = snapshot.action_values(key);
            let own = snapshot.own_reach(key);
            states[i] = match local.candidate_update(q, own) {
                Ok((candidate, _)) => candidate,
                Err(source) => {
                    // Pure diagnostic probes locate the failing accepted
                    // primitive. They neither retry a solver step nor publish.
                    let operation = match CounterfactualEvaluation::new(local.current(), q) {
                        Err(_) => "information-set value/regret",
                        Ok(ev) => {
                            if local.regrets().accumulated(ev.regrets()).is_err() {
                                "signed cumulative regret"
                            } else if local.averages().accumulated(local.current(), own).is_err() {
                                "own-reach average"
                            } else {
                                "next strategy"
                            }
                        }
                    };
                    return Err(KuhnError::AtInformationSet {
                        key,
                        operation,
                        source,
                    });
                }
            };
            if states[i].completed_updates() != completed {
                return Err(KuhnError::CountInconsistency);
            }
            #[cfg(test)]
            if self.fail_after == Some(i)
                && self.fail_at_completed.is_none_or(|t| t == self.completed)
            {
                return Err(KuhnError::AtInformationSet {
                    key,
                    operation: "injected after candidate",
                    source: crate::cfr::CfrError::ArithmeticOverflow,
                });
            }
        }
        // No traversal/candidate computation reads states, only the frozen used.
        self.states = states;
        self.completed = completed;
        Ok(IterationReport {
            snapshot,
            used,
            completed,
        })
    }
    /// Successful earlier steps remain published if a later step fails; no retry.
    pub fn advance_to(&mut self, target: u64) -> Result<(), KuhnError> {
        if target > MAX_KUHN_ITERATIONS || target < self.completed {
            return Err(KuhnError::WorkloadLimit);
        }
        while self.completed < target {
            self.step()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IterationReport {
    snapshot: CounterfactualSnapshot,
    used: Profile,
    completed: u64,
}
impl IterationReport {
    pub fn snapshot(&self) -> &CounterfactualSnapshot {
        &self.snapshot
    }
    pub fn used_profile(&self) -> Profile {
        self.used
    }
    pub fn completed_iterations(&self) -> u64 {
        self.completed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfr::CfrError;
    use crate::kuhn::information_sets;
    #[test]
    fn late_candidate_failure_preserves_every_published_information_set() {
        let mut solver = KuhnSolver {
            fail_after: Some(10),
            ..KuhnSolver::default()
        };
        let before = solver;
        assert_eq!(
            solver.step(),
            Err(KuhnError::AtInformationSet {
                key: information_sets()[10],
                operation: "injected after candidate",
                source: CfrError::ArithmeticOverflow
            })
        );
        assert_eq!(solver, before);
        assert_eq!(solver.completed_iterations(), 0);
        // The already built first ten candidate states never become observable.
        for key in information_sets() {
            assert_eq!(solver.local(key), LocalCfrState::default());
        }
        solver.fail_after = None;
        solver.step().unwrap();
        solver.step().unwrap();
        solver.fail_after = Some(10);
        let before = solver;
        assert!(solver.step().is_err());
        assert_eq!(solver, before);
        assert_eq!(solver.completed_iterations(), 2);
    }
    #[test]
    fn inconsistent_counts_and_workload_ceiling_fail_without_publication() {
        let mut solver = KuhnSolver {
            completed: 1,
            ..KuhnSolver::default()
        };
        let before = solver;
        assert_eq!(solver.step(), Err(KuhnError::CountInconsistency));
        assert_eq!(solver, before);
        let mut solver = KuhnSolver {
            completed: MAX_KUHN_ITERATIONS,
            ..KuhnSolver::default()
        };
        let before = solver;
        assert_eq!(solver.step(), Err(KuhnError::WorkloadLimit));
        assert_eq!(solver, before);
        assert_eq!(
            solver.advance_to(MAX_KUHN_ITERATIONS + 1),
            Err(KuhnError::WorkloadLimit)
        );
        assert_eq!(solver, before);
    }
    #[test]
    fn incremental_run_retains_completed_steps_and_never_publishes_failed_step() {
        let mut solver = KuhnSolver {
            fail_after: Some(10),
            fail_at_completed: Some(2),
            ..KuhnSolver::default()
        };
        assert!(solver.advance_to(3).is_err());
        assert_eq!(solver.completed_iterations(), 2);
        let mut expected = KuhnSolver::default();
        expected.advance_to(2).unwrap();
        assert_eq!(solver.states, expected.states);
        let before = solver;
        assert!(solver.advance_to(1).is_err());
        assert_eq!(solver, before);
    }
    #[test]
    fn partial_average_is_not_filled_and_traversal_failure_is_atomic() {
        use crate::cfr::CumulativeRegrets;
        let mut solver = KuhnSolver::default();
        solver.states[0].try_update([0.0, 0.0], 1.0).unwrap();
        assert_eq!(solver.average_profile().unwrap(), None);
        let mut solver = KuhnSolver::default();
        solver.states[0] =
            LocalCfrState::new(CumulativeRegrets::new([f64::from_bits(1), 1.0]).unwrap()).unwrap();
        let before = solver;
        assert_eq!(
            solver.step(),
            Err(KuhnError::AtInformationSet {
                key: information_sets()[4],
                operation: "counterfactual reach",
                source: CfrError::NumericalDynamicRangeUnsupported
            })
        );
        assert_eq!(solver, before);
    }
}
