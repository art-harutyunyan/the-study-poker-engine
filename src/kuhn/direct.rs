//! Explicit terminal algebra, independent of CFR traversal and state updates.
use super::arithmetic::{product, sum};
use super::{History, InformationSet, KuhnError, Player, Profile, deals};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProfileValue {
    deals: [f64; 6],
    players: [f64; 2],
}
impl ProfileValue {
    pub fn per_deal(self) -> [f64; 6] {
        self.deals
    }
    pub fn players(self) -> [f64; 2] {
        self.players
    }
}
pub fn evaluate_profile(profile: &Profile) -> Result<ProfileValue, KuhnError> {
    let mut values = [0.0; 6];
    for (i, deal) in deals().into_iter().enumerate() {
        let [p1, p2] = deal.ranks();
        let lookup = |actor, rank, history| {
            profile
                .strategy(InformationSet {
                    actor,
                    own: rank,
                    history,
                })
                .probabilities()
        };
        let [check, bet] = lookup(Player::One, p1, History::Empty);
        let [check_back, bet_after] = lookup(Player::Two, p2, History::K);
        let [fold_after, call_after] = lookup(Player::One, p1, History::Kb);
        let [fold_open, call_open] = lookup(Player::Two, p2, History::B);
        let d = if p1 > p2 { 1.0 } else { -1.0 };
        // Five explicit terminal branch terms, no recursion/game transition,
        // CF reach, CounterfactualEvaluation or regret state calls.
        let calculate = || {
            sum([
                product(product(check, check_back)?, d)?,
                -product(product(check, bet_after)?, fold_after)?,
                product(product(product(check, bet_after)?, call_after)?, 2.0 * d)?,
                product(bet, fold_open)?,
                product(product(bet, call_open)?, 2.0 * d)?,
            ])
        };
        values[i] = calculate().map_err(KuhnError::Numerical)?;
    }
    let mut terms = [0.0; 6];
    for (out, v) in terms.iter_mut().zip(values) {
        *out = product(v, 1.0 / 6.0).map_err(KuhnError::Numerical)?;
    }
    let p1 = sum(terms).map_err(KuhnError::Numerical)?;
    Ok(ProfileValue {
        deals: values,
        players: [p1, -p1],
    })
}
