use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP).and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{2}, {T}, Sacrifice this artifact: It deals 2 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::VIAL_OF_DRAGONFIRE
};
