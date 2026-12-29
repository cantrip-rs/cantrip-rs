use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// Morph {U} (CR 702.37). "That player discards a card" (CR 701.9a) is the shared `that_player_discards_a_card`.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_discards_a_card,
        "Whenever this creature deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::RIPTIDE_PILFERER
};
