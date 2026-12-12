use super::arithmetic::{Sum, pair, product};
use super::*;
use crate::chance::PrivateDeal;
use crate::fixed_policy::{BoundedPayoffs, MatchupPayoff};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOrigin {
    NoShowdownInput,
    Reference,
    CompleteShowdown,
    Mixed,
}
#[derive(Debug, Clone, Copy)]
pub struct HandValues {
    pub q: [f64; 2],
    /// C(h) for SB, Z(v) for BB; SB's C concerns future BB action, not prefix reach.
    pub opponent_action_mass: f64,
    pub counterfactual_reach: f64,
}
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub(super) profile: Profile,
    pub(super) q: Vec<[f64; 2]>,
    pub(super) reach: Vec<f64>,
    pub(super) cf_reach: Vec<f64>,
    pub(super) whole: f64,
    pub(super) origin: InputOrigin,
    pub(super) reference_identity: Option<ReferenceIdentity>,
}
impl Snapshot {
    /// Present only when the engine evaluated this actual immutable reference model.
    /// This attests one snapshot's synthetic semantics, never full solver history.
    pub fn reference_identity(&self) -> Option<ReferenceIdentity> {
        self.reference_identity
    }
    pub fn values(&self, key: &InformationSetKey) -> Result<HandValues, HuError> {
        let i = self.profile.index.slot(key)?;
        Ok(HandValues {
            q: self.q[i],
            opponent_action_mass: self.reach[i],
            counterfactual_reach: self.cf_reach[i],
        })
    }
    pub fn whole_chips(&self) -> [f64; 2] {
        [self.whole, -self.whole]
    }
    pub fn origin(&self) -> InputOrigin {
        self.origin
    }
    pub fn used_profile(&self) -> &Profile {
        &self.profile
    }
}

pub(super) fn counterfactual_reaches(action_mass: &[f64]) -> Result<Vec<f64>, CfrError> {
    action_mass
        .iter()
        .enumerate()
        .map(|(i, mass)| {
            if i < HANDS {
                Ok(1.0 / HANDS as f64)
            } else {
                product(*mass, 1.0 / HANDS as f64)
            }
        })
        .collect()
}

fn prepare<E, F>(
    profile: &Profile,
    source: &BoundedPayoffs<F>,
    budget: &Budget,
    pairs: u64,
) -> Result<(), HuError<E>> {
    source
        .check_config(profile.index.config())
        .map_err(HuError::Payoff)?;
    if pairs > budget.limits.pairs - budget.used.pairs {
        return Err(input(InputError::Workload));
    }
    Ok(())
}
fn request<E, F>(
    source: &mut BoundedPayoffs<F>,
    budget: &mut Budget,
    deal: PrivateDeal,
) -> Result<f64, HuError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    if budget.used.requests >= budget.limits.requests {
        return Err(input(InputError::Workload));
    }
    let before = source.usage();
    let result = source.request(deal);
    let after = source.usage();
    budget.used.requests += (after.requests() - before.requests()) as u64;
    budget.used.reference_requests +=
        (after.reference_requests() - before.reference_requests()) as u64;
    result.map_err(HuError::Payoff)
}
fn terms(q: [f64; 2], c: [f64; 2], u: f64, s: f64, b: f64) -> Result<[f64; 4], CfrError> {
    let shove = pair(product(c[0], b)?, product(c[1], u)?)?;
    let bb_fold = -product(q[1], b)?;
    let bb_call = -product(q[1], u)?;
    let whole = pair(-product(q[0], s)?, product(q[1], shove)?)?;
    Ok([shove, bb_fold, bb_call, whole])
}
/// Visits each compatible ordered pair once; q OR c defines required payoff.
/// Joint chance is factored out of compensated sums and applied once after them.
pub fn evaluate_general<E, F>(
    profile: &Profile,
    source: &mut BoundedPayoffs<F>,
    budget: &mut Budget,
) -> Result<Snapshot, HuError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    prepare(profile, source, budget, PAIRS)?;
    let before = source.usage();
    let config = profile.index.config();
    let s = config.posted_blind(Position::SmallBlindButton) as f64;
    let b = config.posted_blind(Position::BigBlind) as f64;
    let mut sums = vec![[Sum::default(); 2]; SETS];
    let mut reaches = vec![Sum::default(); SETS];
    let mut whole = Sum::default();
    for (h, sb) in profile.index.hands().iter().copied().enumerate() {
        let q = profile.strategies[h].probabilities();
        for (v, bb) in profile.index.hands().iter().copied().enumerate() {
            if !sb.compatible(bb) {
                continue;
            }
            budget.used.pairs += 1;
            let c = profile.strategies[HANDS + v].probabilities();
            let u = if q[1] > 0.0 || c[1] > 0.0 {
                request(
                    source,
                    budget,
                    PrivateDeal::new(sb, bb).expect("compatible exact hands"),
                )?
            } else {
                0.0
            };
            let t = terms(q, c, u, s, b).map_err(numeric)?;
            sums[h][1].add(t[0]).map_err(numeric)?;
            sums[HANDS + v][0].add(t[1]).map_err(numeric)?;
            sums[HANDS + v][1].add(t[2]).map_err(numeric)?;
            reaches[h].add(c[1]).map_err(numeric)?;
            reaches[HANDS + v].add(q[1]).map_err(numeric)?;
            whole.add(t[3]).map_err(numeric)?;
        }
    }
    let mut values = vec![[0.0; 2]; SETS];
    let mut reach = vec![0.0; SETS];
    for i in 0..SETS {
        values[i][0] = if i < HANDS {
            -s / HANDS as f64
        } else {
            product(sums[i][0].total().map_err(numeric)?, 1.0 / PAIRS as f64).map_err(numeric)?
        };
        values[i][1] =
            product(sums[i][1].total().map_err(numeric)?, 1.0 / PAIRS as f64).map_err(numeric)?;
        reach[i] = product(reaches[i].total().map_err(numeric)?, 1.0 / 1225.0).map_err(numeric)?;
    }
    let used = source.usage();
    let requests = used.requests() - before.requests();
    let refs = used.reference_requests() - before.reference_requests();
    let origin = if requests == 0 {
        InputOrigin::NoShowdownInput
    } else if refs == requests {
        InputOrigin::Reference
    } else if refs == 0 {
        InputOrigin::CompleteShowdown
    } else {
        InputOrigin::Mixed
    };
    let cf_reach = counterfactual_reaches(&reach).map_err(numeric)?;
    Ok(Snapshot {
        profile: profile.clone(),
        q: values,
        reach,
        cf_reach,
        whole: product(whole.total().map_err(numeric)?, 1.0 / PAIRS as f64).map_err(numeric)?,
        origin,
        reference_identity: None,
    })
}
pub fn evaluate_selected<E, F>(
    profile: &Profile,
    position: Position,
    own: Combo,
    source: &mut BoundedPayoffs<F>,
    budget: &mut Budget,
) -> Result<HandValues, HuError<E>>
where
    F: FnMut(PrivateDeal) -> Result<Option<MatchupPayoff>, E>,
{
    prepare(profile, source, budget, 1225)?;
    let config = profile.index.config();
    let s = config.posted_blind(Position::SmallBlindButton) as f64;
    let b = config.posted_blind(Position::BigBlind) as f64;
    let own_i = combo_index(own);
    let mut sums = [Sum::default(); 2];
    let mut reach = Sum::default();
    for (i, other) in profile.index.hands().iter().copied().enumerate() {
        if !own.compatible(other) {
            continue;
        }
        budget.used.pairs += 1;
        let (sb, bb, hi, vi) = match position {
            Position::SmallBlindButton => (own, other, own_i, i),
            Position::BigBlind => (other, own, i, own_i),
        };
        let q = profile.strategies[hi].probabilities();
        let c = profile.strategies[HANDS + vi].probabilities();
        // Only this information set's forced-action coefficient is required.
        let coefficient = match position {
            Position::SmallBlindButton => c[1],
            Position::BigBlind => q[1],
        };
        let u = if coefficient > 0.0 {
            request(
                source,
                budget,
                PrivateDeal::new(sb, bb).expect("compatible exact hands"),
            )?
        } else {
            0.0
        };
        let values = match position {
            Position::SmallBlindButton => [
                -s,
                pair(
                    product(c[0], b).map_err(numeric)?,
                    product(c[1], u).map_err(numeric)?,
                )
                .map_err(numeric)?,
            ],
            Position::BigBlind => [
                -product(q[1], b).map_err(numeric)?,
                -product(q[1], u).map_err(numeric)?,
            ],
        };
        for a in 0..2 {
            sums[a].add(values[a]).map_err(numeric)?;
        }
        reach.add(coefficient).map_err(numeric)?;
    }
    let mass = product(reach.total().map_err(numeric)?, 1.0 / 1225.0).map_err(numeric)?;
    let cf = match position {
        Position::SmallBlindButton => 1.0 / HANDS as f64,
        Position::BigBlind => product(mass, 1.0 / HANDS as f64).map_err(numeric)?,
    };
    Ok(HandValues {
        q: [
            product(sums[0].total().map_err(numeric)?, 1.0 / PAIRS as f64).map_err(numeric)?,
            product(sums[1].total().map_err(numeric)?, 1.0 / PAIRS as f64).map_err(numeric)?,
        ],
        opponent_action_mass: mass,
        counterfactual_reach: cf,
    })
}
