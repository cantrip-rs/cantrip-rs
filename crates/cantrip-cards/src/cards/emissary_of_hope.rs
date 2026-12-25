use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you gain 1 life for each artifact that player controls." The
/// player is the trigger's subject; the artifacts are the ones that player controls as the ability resolves (CR 608.2h).
fn gain_life_for_each_artifact_that_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(that_player) = item.subject.player() else { return Ok(()) };
    let artifacts = artifacts_you_control(g, that_player) as i32;
    effects::gain_life(g, item, artifacts)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        gain_life_for_each_artifact_that_player_controls,
        "Whenever this creature deals combat damage to a player, you gain 1 life for each artifact that player controls.",
    )],
    ..oracle::EMISSARY_OF_HOPE
};
