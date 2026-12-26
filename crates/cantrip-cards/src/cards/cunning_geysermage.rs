use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{U}")),
    abilities: &[triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, if it was kicked, return up to one other target creature to its owner's hand.")
        .targets(&[targets::OTHER_CREATURE.between(0, 1)])
        .condition(kicker::was_kicked)],
    ..oracle::CUNNING_GEYSERMAGE
};
