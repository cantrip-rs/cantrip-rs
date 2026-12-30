use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonartifact creature. Its controller mills cards equal to that creature's power." (CR 701.8, 701.17a).
/// The controller and the power are those the creature had as it last was on the battlefield (CR 608.2h); the power is what it
/// is now if the creature was not destroyed.
fn destroy_and_mill_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    g.mill(controller, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONARTIFACT_CREATURE], destroy_and_mill_its_controller),
    ..oracle::GRISLY_SPECTACLE
};
