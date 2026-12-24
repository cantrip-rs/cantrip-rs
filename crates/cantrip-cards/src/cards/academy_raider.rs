use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may discard a card. If you do, draw a card." (CR 510.2, 603.2,
/// 701.9, 121.1): the shared recipe asks the controller whether to discard, and draws one only after a card was discarded.
/// Intimidate (CR 702.13b) is the keyword on the card, so it needs no text here.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::ACADEMY_RAIDER
};
