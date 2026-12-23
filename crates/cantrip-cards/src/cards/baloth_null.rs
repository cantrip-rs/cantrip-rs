use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return up to two target creature cards from your graveyard to your hand" (CR 115.1): between none and
/// two targets, each a creature card in your graveyard, returned together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_each_target_to_hand,
        "When this creature enters, return up to two target creature cards from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)])],
    ..oracle::BALOTH_NULL
};
