use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {3}{B}{B} (CR 702.37). "That player discards two cards" (CR 701.9a) is the shared
/// `that_player_discards_cards::<2>`.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}{B}")), "Morph {3}{B}{B}")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_discards_cards::<2>,
        "Whenever this creature deals combat damage to a player, that player discards two cards.",
    )],
    ..oracle::SILENT_SPECTER
};
