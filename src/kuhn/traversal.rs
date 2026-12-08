//! Full deterministic frozen-profile traversal; chance enters Q exactly once.
use super::arithmetic::{product, sum};
use super::{InformationSet, KuhnError, Profile, State, deals, information_sets};
use crate::cfr::CounterfactualEvaluation;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CounterfactualSnapshot {
    q: [[f64; 2]; 12],
    own: [f64; 12],
    counterfactual: [f64; 12],
    players: [f64; 2],
}
impl CounterfactualSnapshot {
    pub fn action_values(&self, key: InformationSet) -> [f64; 2] {
        self.q[key.index()]
    }
    pub fn own_reach(&self, key: InformationSet) -> f64 {
        self.own[key.index()]
    }
    pub fn counterfactual_reach(&self, key: InformationSet) -> f64 {
        self.counterfactual[key.index()]
    }
    pub fn players(&self) -> [f64; 2] {
        self.players
    }
}
#[derive(Default)]
struct Histories {
    terms: [[[f64; 2]; 2]; 12],
    cf: [[f64; 2]; 12],
    own: [Option<f64>; 12],
    visits: [usize; 12],
}

fn walk(
    state: State,
    reach: [f64; 2],
    profile: &Profile,
    rows: &mut Histories,
) -> Result<f64, KuhnError> {
    if let Some(utility) = state.utilities() {
        return Ok(f64::from(utility[0]));
    }
    let key = state.observation()?.information_set();
    let i = key.index();
    let actor = key.actor().index();
    let n = rows.visits[i];
    if n >= 2 || rows.own[i].is_some_and(|own| own != reach[actor]) {
        return Err(KuhnError::InvalidInformationSet);
    }
    rows.own[i] = Some(reach[actor]);
    rows.visits[i] += 1;
    let error = |operation, source| KuhnError::AtInformationSet {
        key,
        operation,
        source,
    };
    let cf = product(1.0 / 6.0, reach[1 - actor]).map_err(|e| error("counterfactual reach", e))?;
    rows.cf[i][n] = cf;
    let strategy = profile.strategy(key);
    let p = strategy.probabilities();
    let mut branches = [0.0; 2];
    for (a, action) in key.legal_actions().iter().enumerate() {
        let mut next_reach = reach;
        next_reach[actor] =
            product(reach[actor], p[a]).map_err(|e| error("own prefix reach", e))?;
        // Never skip a zero-current-probability branch. Its forced continuation
        // still contributes to this actor's counterfactual alternative.
        branches[a] = walk(state.apply(*action)?, next_reach, profile, rows)?;
        let utility = if actor == 0 {
            branches[a]
        } else {
            -branches[a]
        };
        rows.terms[i][n][a] =
            product(cf, utility).map_err(|e| error("counterfactual contribution", e))?;
    }
    CounterfactualEvaluation::new(strategy, branches)
        .map(|v| v.value())
        .map_err(|e| error("conditional continuation", e))
}

/// Terminal returns are exact net chips converted to f64. Recurrence:
/// g_P1(x)=sum_a sigma(a|I)*g_P1(xa); at each decision accumulate
/// Q_i(I,a)+=(1/6)*reach_opp(x)*g_i(xa). The recursive return contains
/// continuation actions only, never prefix/chance weighting.
pub fn counterfactual_snapshot(profile: &Profile) -> Result<CounterfactualSnapshot, KuhnError> {
    let mut rows = Histories::default();
    let mut values = [0.0; 6];
    for (i, deal) in deals().into_iter().enumerate() {
        values[i] = product(
            walk(State::new(deal), [1.0, 1.0], profile, &mut rows)?,
            deal.probability(),
        )
        .map_err(KuhnError::Numerical)?;
    }
    let mut snapshot = CounterfactualSnapshot {
        q: [[0.0; 2]; 12],
        own: [0.0; 12],
        counterfactual: [0.0; 12],
        players: [0.0; 2],
    };
    for key in information_sets() {
        let i = key.index();
        if rows.visits[i] != 2 {
            return Err(KuhnError::InvalidInformationSet);
        }
        snapshot.own[i] = rows.own[i].ok_or(KuhnError::InvalidInformationSet)?;
        let error = |source| KuhnError::AtInformationSet {
            key,
            operation: "hidden-history aggregation",
            source,
        };
        for a in 0..2 {
            snapshot.q[i][a] = sum([rows.terms[i][0][a], rows.terms[i][1][a]]).map_err(error)?;
        }
        snapshot.counterfactual[i] = sum(rows.cf[i]).map_err(error)?;
    }
    let p1 = sum(values).map_err(KuhnError::Numerical)?;
    snapshot.players = [p1, -p1];
    Ok(snapshot)
}
