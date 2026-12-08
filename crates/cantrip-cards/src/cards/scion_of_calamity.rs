use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, targets, triggers};
use cantrip_oracle as oracle;

/// "Myriad" (CR 702.116a) and "Whenever this creature deals combat damage to a player, destroy target artifact or
/// enchantment that player controls" (CR 701.8, 603.3d): the target is chosen as the ability goes on the stack, among the
/// damaged player's artifacts and enchantments; with none, the ability is removed from the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::destroy_first_target,
            "Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.",
        )
        .targets(&[target(targets::artifact_or_enchantment_that_player_controls)]),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::SCION_OF_CALAMITY
};
