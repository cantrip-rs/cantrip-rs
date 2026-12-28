use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent discards a card and you draw a card." (CR 701.9, 121.1): the discard is the
/// target's choice; the draw is the controller's and happens after it (CR 608.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_player_discards_a_card_then_draw_a_card,
        "When this creature enters, target opponent discards a card and you draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::PSYCHIC_SYMBIONT
};
