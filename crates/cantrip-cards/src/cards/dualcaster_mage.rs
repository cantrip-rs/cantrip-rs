use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, copy::copy_target_spell, "When Dualcaster Mage enters, copy target instant or sorcery spell. You may choose new targets for the copy.")
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL])],
    ..oracle::DUALCASTER_MAGE
};
