use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}").and(TAP), effects::damage_first_target::<1>, "{1}{R}, {T}: This creature deals 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::FALLEN_FERROMANCER
};
