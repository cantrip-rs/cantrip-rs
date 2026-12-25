use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_any_permanent_you_control_to_hand,
        "When this creature enters, return a permanent you control to its owner's hand.",
    )],
    ..oracle::EMANCIPATION_ANGEL
};
