use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, untap up to one target creature" (CR 510.2, 603.3d, 115.1d, 701.26):
/// the target is optional, chosen as the trigger goes on the stack, and untapped as it resolves, if still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::untap_targets,
        "Whenever this creature deals combat damage to a player, untap up to one target creature.",
    )
    .targets(&[up_to_one(targets::creature_filter)])],
    ..oracle::ZEPHYR_WINDER
};
