use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{artifacts_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this Vehicle deals combat damage to a player, create a Treasure token for each artifact they control" (CR 603.2,
/// 111.10a): the player it hit is the subject of the trigger, and the Treasures are the Vehicle controller's, counted on the
/// artifacts that player controls when the trigger resolves.
fn treasure_for_each_artifact_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let artifacts = artifacts_you_control(g, player);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, artifacts as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            treasure_for_each_artifact_they_control,
            "Whenever this Vehicle deals combat damage to a player, create a Treasure token for each artifact they control.",
        ),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::HOARD_HAULER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
