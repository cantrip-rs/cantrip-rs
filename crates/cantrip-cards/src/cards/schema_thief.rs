use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Flying" (from the JSON), and "Whenever this creature deals combat damage to a player, create a token that's a copy of target
/// artifact that player controls." (CR 510.2, 603.3d, 111.1, 707.2): the target is an artifact under the control of the player the
/// damage was dealt to, the trigger's subject (`targets::ARTIFACT_THAT_PLAYER_CONTROLS`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        copy::create_token_copy_of_target,
        "Whenever this creature deals combat damage to a player, create a token that's a copy of target artifact that player controls.",
    )
    .targets(&[targets::ARTIFACT_THAT_PLAYER_CONTROLS])],
    ..oracle::SCHEMA_THIEF
};
