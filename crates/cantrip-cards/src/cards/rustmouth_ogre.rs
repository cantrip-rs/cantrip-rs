use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The target is chosen whether or not its controller means to destroy it; that is asked as the ability resolves (CR 603.3d, 608.2d).
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_destroy_first_target,
        "Whenever this creature deals combat damage to a player, you may destroy target artifact that player controls.",
    )
    .targets(&[targets::ARTIFACT_THAT_PLAYER_CONTROLS])],
    ..oracle::RUSTMOUTH_OGRE
};
