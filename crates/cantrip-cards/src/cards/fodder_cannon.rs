use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}").and(TAP).and(sacrifice(1, targets::filters::creature)), effects::damage_first_target::<4>, "{4}, {T}, Sacrifice a creature: This artifact deals 4 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::FODDER_CANNON
};
