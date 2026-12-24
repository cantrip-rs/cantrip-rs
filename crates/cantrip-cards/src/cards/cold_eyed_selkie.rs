use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may draw that many cards" (CR 510.2, 121.3): the number is the damage
/// it dealt (`matched_damage_amount`). Islandwalk (CR 702.14c) is the keyword on the card.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        |g, item| effects::may_draw_that_many(g, item, item.matched_damage_amount()),
        "Whenever this creature deals combat damage to a player, you may draw that many cards.",
    )
    .damage_amount()],
    ..oracle::COLD_EYED_SELKIE
};
