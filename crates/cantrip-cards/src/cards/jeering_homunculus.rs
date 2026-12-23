use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, goad::goad_target_creature_if_you_choose, "When this creature enters, you may goad target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::JEERING_HOMUNCULUS
};
