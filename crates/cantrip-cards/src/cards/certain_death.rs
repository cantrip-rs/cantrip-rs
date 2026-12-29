use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Destroy target creature. Its controller loses 2 life and you gain 2 life." (CR 701.8a, 119.3, 608.2b): the controller is read
/// before the creature is destroyed, and the life happens whether or not the creature was destroyed (indestructible, regeneration).
fn destroy_target_creature_its_controller_loses_two_and_you_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.destroy(creature);
    g.lose_life(controller, 2);
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_target_creature_its_controller_loses_two_and_you_gain_two),
    ..oracle::CERTAIN_DEATH
};
