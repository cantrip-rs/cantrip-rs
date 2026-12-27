use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of enchanted creature" (CR 707.2, 608.2h): the creature the Aura is attached to as this resolves, or was
/// as the Aura left the battlefield - none if it had left before the Aura (CR 704.5m, this card's ruling).
fn copy_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object) else { return Ok(()) };
    g.create_token_copies_of(g.copiable_values(creature), item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        copy_enchanted_creature,
        "At the beginning of your upkeep, create a token that's a copy of enchanted creature.",
    )],
    ..oracle::FOLLOWED_FOOTSTEPS
};
