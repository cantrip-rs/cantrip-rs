use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by more than one creature. Whenever this creature deals combat damage to a player, destroy
/// target artifact or enchantment that player controls." (CR 509.1b, 510.2, 603.3d)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::destroy_first_target,
        "Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.",
    )
    .targets(&[target(targets::artifact_or_enchantment_that_player_controls)])],
    ..oracle::SUNDER_SHAMAN
};
