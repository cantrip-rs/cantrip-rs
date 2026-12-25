use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::{PROWESS, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When this creature enters, return target enchantment card from your graveyard to your hand" (CR 115.1, 603.3d): not a "may".
pub static CARD: CardDef = CardDef {
    abilities: &[
        PROWESS,
        triggered(
            THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When this creature enters, return target enchantment card from your graveyard to your hand.",
        )
        .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::LOTUS_EYE_MYSTICS
};
