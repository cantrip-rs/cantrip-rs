use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Fear (CR 702.36a) is the keyword on the card. "Whenever this creature deals combat damage to a player, you may draw a card"
/// (CR 510.2, 603.2, 121.1): the controller is asked whether to draw as the trigger resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::may_draw_a_card,
        "Whenever this creature deals combat damage to a player, you may draw a card.",
    )],
    ..oracle::SHADOWMAGE_INFILTRATOR
};
