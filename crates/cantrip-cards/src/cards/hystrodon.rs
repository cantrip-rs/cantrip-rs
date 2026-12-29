use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may draw a card" (CR 510.2).
/// Morph {1}{G}{G} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{G}{G}")), "Morph {1}{G}{G}")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::may_draw_a_card,
        "Whenever this creature deals combat damage to a player, you may draw a card.",
    )],
    ..oracle::HYSTRODON
};
