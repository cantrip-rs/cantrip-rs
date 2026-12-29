use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}{R}"),
        effects::damage_first_target::<1>,
        "{1}{R}{R}: This creature deals 1 damage to target player.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::PYROCLASTIC_ELEMENTAL
};
