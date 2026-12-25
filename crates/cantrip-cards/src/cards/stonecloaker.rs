use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_you_control_to_hand,
            "When this creature enters, return a creature you control to its owner's hand.",
        ),
        triggered(
            THIS_ENTERS,
            effects::exile_first_target,
            "When this creature enters, exile target card from a graveyard.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::STONECLOAKER
};
