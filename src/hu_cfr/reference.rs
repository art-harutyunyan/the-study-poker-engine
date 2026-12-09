//! Explicit synthetic capability only; never infer constancy from callbacks.
use super::arithmetic::{Sum, pair, product};
use super::*;
use crate::cards::Card;
use crate::cfr::CounterfactualEvaluation;
#[derive(Debug, Clone)]
enum Kind {
    Constant(f64),
    Card(Card, [[f64; 2]; 2]),
}
#[derive(Debug, Clone)]
pub struct ReferenceModel {
    config: GameConfig,
    kind: Kind,
}
/// Exact validated synthetic semantics, not a caller provenance label.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReferenceDescription {
    Constant(f64),
    CardPartition { anchor: Card, values: [[f64; 2]; 2] },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReferenceIdentity {
    config: GameConfig,
    description: ReferenceDescription,
}
impl ReferenceIdentity {
    pub fn config(self) -> GameConfig {
        self.config
    }
    pub fn description(self) -> ReferenceDescription {
        self.description
    }
}
impl ReferenceModel {
    pub fn identity(&self) -> ReferenceIdentity {
        ReferenceIdentity {
            config: self.config,
            description: match self.kind {
                Kind::Constant(value) => ReferenceDescription::Constant(value),
                Kind::Card(anchor, values) => {
                    ReferenceDescription::CardPartition { anchor, values }
                }
            },
        }
    }
    pub fn constant(config: GameConfig, u: f64) -> Result<Self, HuError> {
        validate(config, [u])?;
        Ok(Self {
            config,
            kind: Kind::Constant(u),
        })
    }
    pub fn card_partition(
        config: GameConfig,
        card: Card,
        u: [[f64; 2]; 2],
    ) -> Result<Self, HuError> {
        validate(config, u.into_iter().flatten())?;
        Ok(Self {
            config,
            kind: Kind::Card(card, u),
        })
    }
    fn group(&self, hand: Combo) -> usize {
        match self.kind {
            Kind::Constant(_) => 0,
            Kind::Card(card, _) => usize::from(hand.mask() & card.mask() != 0),
        }
    }
    fn counts(&self, group: usize) -> [u64; 2] {
        match self.kind {
            Kind::Constant(_) => [1225, 0],
            Kind::Card(_, _) => {
                if group == 0 {
                    [1176, 49]
                } else {
                    [1225, 0]
                }
            }
        }
    }
    fn value(&self, sb: usize, bb: usize) -> f64 {
        match self.kind {
            Kind::Constant(u) => u,
            Kind::Card(_, u) => u[sb][bb],
        }
    }
}
fn validate(config: GameConfig, values: impl IntoIterator<Item = f64>) -> Result<(), HuError> {
    if values
        .into_iter()
        .any(|u| !u.is_finite() || u.abs() > config.starting_stack() as f64)
    {
        Err(input(InputError::ReferenceValue))
    } else {
        Ok(())
    }
}
pub fn evaluate_reference(
    profile: &Profile,
    model: &ReferenceModel,
    budget: &mut Budget,
) -> Result<Snapshot, HuError> {
    if profile.index.config() != model.config {
        return Err(input(InputError::Identity));
    }
    let mut groups = [[None; 2]; 2];
    for role in 0..2 {
        for (i, hand) in profile.index.hands().iter().copied().enumerate() {
            let group = model.group(hand);
            let p = profile.strategies[role * HANDS + i];
            if groups[role][group].is_some_and(|old| old != p) {
                return Err(input(InputError::ReferenceProfile));
            }
            groups[role][group] = Some(p);
        }
    }
    let term_count = match model.kind {
        Kind::Constant(_) => 2652,
        Kind::Card(_, _) => 5202,
    };
    if term_count > budget.limits.reference_terms - budget.used.reference_terms {
        return Err(input(InputError::Workload));
    }
    let b = model.config.posted_blind(Position::BigBlind) as f64;
    let s = model.config.posted_blind(Position::SmallBlindButton) as f64;
    let mut values = vec![[0.0; 2]; SETS];
    let mut reach = vec![0.0; SETS];
    let mut whole = Sum::default();
    for role in 0..2 {
        for (i, hand) in profile.index.hands().iter().copied().enumerate() {
            let own = model.group(hand);
            let mut sums = [Sum::default(); 2];
            let mut mass = Sum::default();
            let slot = role * HANDS + i;
            for (other, count) in model.counts(own).into_iter().enumerate() {
                if count == 0 {
                    continue;
                }
                budget.used.reference_terms += 1;
                let p = groups[1 - role][other]
                    .expect("nonempty compatible model group")
                    .probabilities();
                let weight = count as f64 / PAIRS as f64;
                let q = if role == 0 {
                    [
                        -s,
                        pair(
                            product(p[0], b).map_err(numeric)?,
                            product(p[1], model.value(own, other)).map_err(numeric)?,
                        )
                        .map_err(numeric)?,
                    ]
                } else {
                    [
                        -product(p[1], b).map_err(numeric)?,
                        -product(p[1], model.value(other, own)).map_err(numeric)?,
                    ]
                };
                for a in 0..2 {
                    sums[a]
                        .add(product(q[a], weight).map_err(numeric)?)
                        .map_err(numeric)?;
                }
                mass.add(product(p[1], count as f64 / 1225.0).map_err(numeric)?)
                    .map_err(numeric)?;
            }
            values[slot] = [
                sums[0].total().map_err(numeric)?,
                sums[1].total().map_err(numeric)?,
            ];
            reach[slot] = mass.total().map_err(numeric)?;
            if role == 0 {
                whole
                    .add(
                        CounterfactualEvaluation::new(profile.strategies[slot], values[slot])
                            .map_err(|source| HuError::Numerical {
                                slot: Some(slot),
                                source,
                            })?
                            .value(),
                    )
                    .map_err(numeric)?;
            }
        }
    }
    let cf_reach = super::evaluation::counterfactual_reaches(&reach).map_err(numeric)?;
    Ok(Snapshot {
        profile: profile.clone(),
        q: values,
        reach,
        cf_reach,
        whole: whole.total().map_err(numeric)?,
        origin: InputOrigin::Reference,
        reference_identity: Some(model.identity()),
    })
}
