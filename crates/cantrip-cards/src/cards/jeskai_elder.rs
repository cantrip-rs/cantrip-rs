use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Prowess (CR 702.108a): "Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn", the shared trigger.
/// "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card" (CR 510.2, 603.2,
/// 118.12, 121.1, 701.9): the shared loot, whose discard follows the draw the player chose.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_then_discard,
            "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.",
        ),
    ],
    ..oracle::JESKAI_ELDER
};
