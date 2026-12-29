use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target creature with power 2 or less. Its controller gains 4 life." (CR 701.13, 119.3, 608.2b): the controller is read
/// before the exile, and the life is gained even though the creature left the battlefield.
fn exile_target_creature_and_its_controller_gains_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.exile_all(&[creature]);
    g.gain_life(controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_2_OR_LESS], exile_target_creature_and_its_controller_gains_four),
    ..oracle::LAST_BREATH
};
