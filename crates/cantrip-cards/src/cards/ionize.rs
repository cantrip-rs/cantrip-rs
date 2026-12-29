use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. Ionize deals 2 damage to that spell's controller." (CR 701.6a, 120.3): the controller is read while the
/// spell is still on the stack (CR 608.2h), and is dealt the damage even if the spell can't be countered.
fn counter_and_two_damage_to_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(spell);
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    g.damage(item.object, Target::Player(controller), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_and_two_damage_to_its_controller),
    ..oracle::IONIZE
};
