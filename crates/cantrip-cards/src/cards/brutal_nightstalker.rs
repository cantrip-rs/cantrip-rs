use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_have_first_target_player_discard_a_card,
        "When this creature enters, you may have target opponent discard a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::BRUTAL_NIGHTSTALKER
};
