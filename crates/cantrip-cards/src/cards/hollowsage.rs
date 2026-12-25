use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::may_have_first_target_player_discard_a_card,
        "Whenever this creature becomes untapped, you may have target player discard a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::HOLLOWSAGE
};
