use cantrip_api::*;
use cantrip_mechanics::{lands::may_fetch_basic, triggers};
use cantrip_oracle as oracle;

/// "Skilled Outrider — Whenever this creature deals combat damage to a player, you may search your library for a basic land
/// card, put it onto the battlefield tapped, then shuffle." The damage must be combat damage dealt to a player (CR 510.2); a
/// blocked Jackal that deals no damage to the player does not trigger it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| may_fetch_basic(g, item.controller, item.object, true),
        "Skilled Outrider — Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::ATALAN_JACKAL
};
