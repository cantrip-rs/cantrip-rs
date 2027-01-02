use cantrip_api::*;
use cantrip_mechanics::{lands::may_fetch_basic, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature deals combat damage to a player, you may search your library for a basic land card, put that card
/// onto the battlefield tapped, then shuffle." (CR 510.2, 701.23): "you" is this Aura's controller, whoever controls the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| may_fetch_basic(g, item.controller, item.object, true),
        "Whenever enchanted creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::ONE_WITH_NATURE
};
