use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        effects::damage_first_target::<1>,
        "{R}: This creature deals 1 damage to target creature blocking it.",
    )
    .targets(&[targets::CREATURE_BLOCKING_SOURCE])],
    ..oracle::FLOWSTONE_SALAMANDER
};
