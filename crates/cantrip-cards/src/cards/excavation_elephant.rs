use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{W}")),
    abilities: &[triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, if it was kicked, return target artifact card from your graveyard to your hand.")
        .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])
        .condition(kicker::was_kicked)],
    ..oracle::EXCAVATION_ELEPHANT
};
