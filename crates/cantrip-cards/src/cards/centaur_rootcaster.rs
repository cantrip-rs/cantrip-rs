use cantrip_api::*;
use cantrip_mechanics::{lands::may_fetch_basic, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put that card
/// onto the battlefield tapped, then shuffle." Only combat damage dealt to a player triggers it (CR 510.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| may_fetch_basic(g, item.controller, item.object, true),
        "Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::CENTAUR_ROOTCASTER
};
