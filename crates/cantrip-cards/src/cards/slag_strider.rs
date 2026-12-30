use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::artifact)),
        effects::damage_first_target::<1>,
        "{1}, Sacrifice an artifact: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SLAG_STRIDER
};
