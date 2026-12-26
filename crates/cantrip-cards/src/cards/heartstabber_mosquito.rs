use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{B}")),
    abilities: &[triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, if it was kicked, destroy target creature.")
        .targets(&[targets::CREATURE])
        .condition(kicker::was_kicked)],
    ..oracle::HEARTSTABBER_MOSQUITO
};
