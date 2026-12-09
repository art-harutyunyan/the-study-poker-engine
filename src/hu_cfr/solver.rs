use super::*;
use crate::cfr::{AverageStrategy, LocalCfrState};
use crate::chance::PrivateDeal;
use crate::fixed_policy::{BoundedPayoffs, MatchupPayoff};

#[derive(Debug, Clone, PartialEq)]
pub struct HuSolver {
    index: InformationSets,
    states: Vec<LocalCfrState>,
    completed: u64,
    last_used: Option<Profile>,
    #[cfg(test)]
    fail_after: Option<usize>,
}
impl HuSolver {
    pub fn new(config: GameConfig) -> Self {
        Self {
            index: InformationSets::new(config),
            states: vec![LocalCfrState::default(); SETS],
            completed: 0,
            last_used: None,
            #[cfg(test)]
            fail_after: None,
        }
    }
    pub fn index(&self) -> &InformationSets {
        &self.index
    }
    pub fn current_profile(&self) -> Profile {
        Profile {
            index: self.index.clone(),
            strategies: self.states.iter().map(|s| s.current()).collect(),
        }
    }
    pub fn local(&self, key: &InformationSetKey) -> Result<LocalCfrState, HuError> {
        Ok(self.states[self.index.slot(key)?])
    }
    pub fn completed_iterations(&self) -> u64 {
        self.completed
    }
    /// Complete profile used in the latest successfully published iteration.
    pub fn last_used_profile(&self) -> Option<&Profile> {
        self.last_used.as_ref()
    }
    pub fn average_profile(&self) -> Result<Option<Profile>, HuError> {
        let mut strategies = Vec::with_capacity(SETS);
        for (i, state) in self.states.iter().enumerate() {
            match state
                .averages()
                .average()
                .map_err(|source| HuError::Numerical {
                    slot: Some(i),
                    source,
                })? {
                AverageStrategy::UndefinedAverage => return Ok(None),
                AverageStrategy::Defined(p) => strategies.push(p),
            }
        }
        Ok(Some(Profile {
            index: self.index.clone(),
            strategies,
        }))
    }
    fn preflight<E>(&self, budget: &Budget) -> Result<(), HuError<E>> {
        if self.completed >= 100 || budget.used.iterations >= budget.limits.iterations {
            return Err(input(InputError::Workload));
        }
        if self
            .states
            .iter()
            .any(|s| s.completed_updates() != self.completed)
        {
            return Err(input(InputError::Count));
        }
        Ok(())
    }
    fn publish<E>(&mut self, snapshot: &Snapshot, budget: &mut Budget) -> Result<(), HuError<E>> {
        let completed = self
            .completed
            .checked_add(1)
            .filter(|t| *t <= crate::cfr::MAX_LOCAL_UPDATES)
            .ok_or(input(InputError::Count))?;
        let mut states = Vec::with_capacity(SETS);
        for (i, old) in self.states.iter().enumerate() {
            let (candidate, _) =
                old.candidate_update(snapshot.q[i], 1.0)
                    .map_err(|source| HuError::Numerical {
                        slot: Some(i),
                        source,
                    })?;
            if candidate.completed_updates() != completed {
                return Err(input(InputError::Count));
            }
            states.push(candidate);
            #[cfg(test)]
            if self.fail_after == Some(i) {
                return Err(HuError::Numerical {
                    slot: Some(i),
                    source: CfrError::ArithmeticOverflow,
                });
            }
        }
        self.states = states;
        self.completed = completed;
        self.last_used = Some(snapshot.used_profile().clone());
        budget.used.iterations += 1;
        Ok(())
    }
    /// One atomic solver iteration; provider side effects and budget usage are
    /// retained on failure. No automatic retry or external-activity atomicity.
    pub fn step_reference(
        &mut self,
        model: &ReferenceModel,
        budget: &mut Budget,
    ) -> Result<Snapshot, HuError> {
        self.preflight(budget)?;
        let snapshot = evaluate_reference(&self.current_profile(), model, budget)?;
        self.publish(&snapshot, budget)?;
        Ok(snapshot)
    }
    pub fn step_general<E, F>(
        &mut self,
        source: &mut BoundedPayoffs<F>,
        budget: &mut Budget,
    ) -> Result<Snapshot, HuError<E>>
    where
        F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
    {
        self.preflight(budget)?;
        let snapshot = evaluate_general(&self.current_profile(), source, budget)?;
        self.publish(&snapshot, budget)?;
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::SeatId;
    fn config() -> GameConfig {
        GameConfig::new(SeatId::new(17), SeatId::new(42), 1000, 50, 100).unwrap()
    }
    fn budget() -> Budget {
        Budget::new(Limits {
            iterations: 100,
            pairs: PAIRS,
            requests: 1,
            reference_terms: 530400,
        })
        .unwrap()
    }
    #[test]
    fn equal_current_average_associations_preserve_distinct_timing() {
        use super::super::results::*;
        let mut solver = HuSolver::new(config());
        let mut budget = Budget::new(Limits {
            iterations: 0,
            pairs: 0,
            requests: 0,
            reference_terms: 2652,
        })
        .unwrap();
        let snapshot = evaluate_reference(
            &solver.current_profile(),
            &ReferenceModel::constant(config(), 0.0).unwrap(),
            &mut budget,
        )
        .unwrap();
        // Private association fixture, NOT a HU iteration or its counterfactual Q.
        // Accepted local zero-Q updates give an exactly equal current and average.
        let (local, _) = LocalCfrState::default()
            .candidate_update([0.0, 0.0], 1.0)
            .unwrap();
        solver.states.fill(local);
        solver.completed = 1;
        solver.last_used = Some(snapshot.used_profile().clone());
        let before = solver.clone();
        let result = ResearchResult::extract(
            &solver,
            &[
                EvaluationInput::new(ProfileTarget::Current, &snapshot),
                EvaluationInput::new(ProfileTarget::Average, &snapshot),
            ],
            DeclaredSource::Unspecified,
            Some(&budget),
        )
        .unwrap();
        let current = result.evaluation(ProfileTarget::Current).unwrap();
        let average = result.evaluation(ProfileTarget::Average).unwrap();
        assert_eq!(current.profile(), average.profile());
        assert_eq!(
            current.relationship(),
            ProfileRelationship::CurrentAfterCompleted(1)
        );
        assert_eq!(
            average.relationship(),
            ProfileRelationship::AverageThroughCompleted(1)
        );
        assert_eq!(solver, before);
        assert_eq!(budget.used().reference_terms, 2652);
        assert_eq!(budget.used().iterations, 0);
        solver.completed += 1;
        let before = solver.clone();
        assert!(matches!(
            ResearchResult::extract(&solver, &[], DeclaredSource::Unspecified, None),
            Err(ResultError::StateConsistency)
        ));
        assert_eq!(solver, before);
    }
    #[test]
    fn late_candidate_and_count_failures_preserve_entire_solver() {
        let mut solver = HuSolver::new(config());
        let model = ReferenceModel::constant(config(), -200.0).unwrap();
        let mut budget = budget();
        solver.step_reference(&model, &mut budget).unwrap();
        solver.fail_after = Some(2000);
        let before = solver.clone();
        assert!(solver.step_reference(&model, &mut budget).is_err());
        assert_eq!(solver, before);
        assert_eq!(budget.used().iterations, 1);
        solver.fail_after = None;
        solver.completed += 1;
        let before = solver.clone();
        let usage = budget.used();
        assert!(matches!(
            solver.step_reference(&model, &mut budget),
            Err(HuError::Input(InputError::Count))
        ));
        assert_eq!(solver, before);
        assert_eq!(budget.used(), usage);
    }
    #[test]
    fn actual_lost_increment_and_iteration_exhaustion_are_atomic() {
        use crate::cfr::CumulativeRegrets;
        let regrets = CumulativeRegrets::new([-2_f64.powi(100), 1.0])
            .unwrap()
            .accumulated([1.0, 0.0])
            .unwrap();
        let local = LocalCfrState::new(regrets).unwrap();
        let mut solver = HuSolver::new(config());
        for state in &mut solver.states[HANDS..] {
            *state = local;
        }
        let before = solver.clone();
        let model = ReferenceModel::constant(config(), -200.0).unwrap();
        let mut budget = budget();
        assert!(matches!(
            solver.step_reference(&model, &mut budget),
            Err(HuError::Numerical {
                slot: Some(HANDS),
                source: CfrError::LostRequiredIncrement
            })
        ));
        assert_eq!(solver, before);
        assert_eq!(budget.used().iterations, 0);
        assert_eq!(budget.used().reference_terms, 2652);
        let mut budget = Budget::new(Limits {
            iterations: 0,
            pairs: 0,
            requests: 0,
            reference_terms: 0,
        })
        .unwrap();
        let before = solver.clone();
        assert!(matches!(
            solver.step_reference(&model, &mut budget),
            Err(HuError::Input(InputError::Workload))
        ));
        assert_eq!(solver, before);
        assert_eq!(budget.used(), Workload::default());
    }
    #[test]
    fn unsupported_next_policy_and_tiny_reach_fail_without_publication() {
        use crate::cfr::CumulativeRegrets;
        let mut solver = HuSolver::new(config());
        let local = LocalCfrState::new(CumulativeRegrets::new([f64::MAX, 0.0]).unwrap()).unwrap();
        for state in &mut solver.states[HANDS..] {
            *state = local;
        }
        let before = solver.clone();
        let mut work = budget();
        let model = ReferenceModel::constant(config(), 100.0 - 128.0 * f64::EPSILON).unwrap();
        assert!(matches!(
            solver.step_reference(&model, &mut work),
            Err(HuError::Numerical {
                slot: Some(HANDS),
                source: CfrError::NumericalDynamicRangeUnsupported
            })
        ));
        assert_eq!(solver, before);
        let tiny =
            LocalCfrState::new(CumulativeRegrets::new([1.0, f64::from_bits(1)]).unwrap()).unwrap();
        let mut solver = HuSolver::new(config());
        solver.states.fill(tiny);
        let before = solver.clone();
        let mut work = budget();
        let model = ReferenceModel::constant(config(), 0.0).unwrap();
        assert!(matches!(
            solver.step_reference(&model, &mut work),
            Err(HuError::Numerical {
                source: CfrError::NumericalDynamicRangeUnsupported,
                ..
            })
        ));
        assert_eq!(solver, before);
    }
}
