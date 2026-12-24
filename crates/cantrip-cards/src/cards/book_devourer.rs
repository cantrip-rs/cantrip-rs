use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may discard all the cards in your hand. If you do, draw that many
/// cards" (CR 510.2, 608.2c-d, 121.1): the shared discard-the-hand-then-draw effect; an empty hand draws nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::may_discard_hand_then_draw_that_many,
        "Whenever this creature deals combat damage to a player, you may discard all the cards in your hand. If you do, draw that many cards.",
    )],
    ..oracle::BOOK_DEVOURER
};
