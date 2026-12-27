use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may destroy target enchantment that player controls" (CR 603.3d,
/// 701.8a): the target is chosen as the ability goes on the stack, among the damaged player's enchantments, and the "may" is asked
/// as it resolves (CR 608.2d). Morph {1}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{1}{W}")), "Morph {1}{W}")],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_destroy_first_target,
        "Whenever this creature deals combat damage to a player, you may destroy target enchantment that player controls.",
    )
    .targets(&[target(targets::enchantment_that_player_controls)])],
    ..oracle::DAWNING_PURIST
};
