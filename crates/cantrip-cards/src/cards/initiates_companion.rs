use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, untap target creature or land" (CR 510.2, 603.3d, 701.26): the
/// target is chosen as the trigger goes on the stack and is untapped as it resolves, if still legal.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::untap_targets,
        "Whenever this creature deals combat damage to a player, untap target creature or land.",
    )
    .targets(&[targets::CREATURE_OR_LAND])],
    ..oracle::INITIATES_COMPANION
};
