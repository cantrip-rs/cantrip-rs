use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{G}")),
    abilities: &[triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, if it was kicked, destroy target land.")
        .targets(&[targets::LAND])
        .condition(kicker::was_kicked)],
    ..oracle::BENALISH_EMISSARY
};
