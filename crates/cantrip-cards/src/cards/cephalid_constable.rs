use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent that player controls" (CR 603.3d): a permanent under the control of the player the combat damage was
/// dealt to, the trigger's subject (`targets::controlled_by_that_player`).
fn permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::return_each_target_to_hand,
        "Whenever this creature deals combat damage to a player, return up to that many target permanents that player controls to their owner's hand.",
    )
    .targets(&[target(permanent_that_player_controls).between(0, TargetSpec::COUNTED)])
    .counted_by_amount()],
    ..oracle::CEPHALID_CONSTABLE
};
