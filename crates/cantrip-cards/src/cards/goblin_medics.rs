use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_TAPPED,
        effects::damage_first_target::<1>,
        "Whenever this creature becomes tapped, it deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::GOBLIN_MEDICS
};
