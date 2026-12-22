use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The target is mandatory, so the creature itself is the target when it is the only creature.
    abilities: &[triggered(THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, it deals 2 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::CORRUPT_EUNUCHS
};
