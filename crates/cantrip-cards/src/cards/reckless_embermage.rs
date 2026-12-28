use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{R}"), effects::damage_target_and_source::<1, 1>, "{1}{R}: This creature deals 1 damage to any target and 1 damage to itself.")
        .targets(&[targets::ANY])],
    ..oracle::RECKLESS_EMBERMAGE
};
