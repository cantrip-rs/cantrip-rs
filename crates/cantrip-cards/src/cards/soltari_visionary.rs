use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to a player, destroy target enchantment that player controls" (CR 701.8, 603.2, 120.2):
/// any damage, combat or not, the trigger's subject is the damaged player; with no such enchantment the ability is removed (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        effects::destroy_first_target,
        "Whenever this creature deals damage to a player, destroy target enchantment that player controls.",
    )
    .targets(&[target(targets::enchantment_that_player_controls)])],
    ..oracle::SOLTARI_VISIONARY
};
