use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{W}")),
    abilities: &[triggered(THIS_ENTERS, effects::tap_targets, "When this creature enters, if it was kicked, tap up to two target creatures.")
        .targets(&[targets::CREATURE.between(0, 2)])
        .condition(kicker::was_kicked)],
    ..oracle::KITESAIL_CLERIC
};
