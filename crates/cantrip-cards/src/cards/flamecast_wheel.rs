use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}, {T}").and(SACRIFICE_THIS),
        effects::damage_first_target::<3>,
        "{5}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FLAMECAST_WHEEL
};
