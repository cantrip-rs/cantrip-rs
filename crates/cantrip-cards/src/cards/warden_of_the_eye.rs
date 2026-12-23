use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return target noncreature, nonland card from your graveyard to your hand" (CR 115.1): a card in your
/// graveyard that is neither a creature nor a land.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target noncreature, nonland card from your graveyard to your hand.",
    )
    .targets(&[target(targets::noncreature_nonland_card_in_your_graveyard)])],
    ..oracle::WARDEN_OF_THE_EYE
};
