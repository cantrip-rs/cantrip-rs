use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Silas Renn deals combat damage to a player, choose target artifact card in your graveyard. You may cast that card
/// this turn." The target is chosen as the ability goes on the stack (CR 603.3d); with no artifact card there, it is removed.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_cast_first_target_this_turn,
        "Whenever Silas Renn deals combat damage to a player, choose target artifact card in your graveyard. You may cast that card this turn.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::SILAS_RENN_SEEKER_ADEPT
};
