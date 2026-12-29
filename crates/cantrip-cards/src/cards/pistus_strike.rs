use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying. Its controller gets a poison counter." (CR 701.8a, 122.1f): the creature's controller is read
/// before it is destroyed, and that player gets the counter whether or not it was destroyed.
fn destroy_target_flier_its_controller_gets_a_poison_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    g.give_poison(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], destroy_target_flier_its_controller_gets_a_poison_counter),
    ..oracle::PISTUS_STRIKE
};
