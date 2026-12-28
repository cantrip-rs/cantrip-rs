use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent discards a card, you may draw a card." (CR 603.2, 701.9): each opponent's discard is its own event,
/// and the controller of the Grimoire may draw once for each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DISCARDS,
        effects::may_draw_a_card,
        "Whenever an opponent discards a card, you may draw a card.",
    )],
    ..oracle::GETHS_GRIMOIRE
};
