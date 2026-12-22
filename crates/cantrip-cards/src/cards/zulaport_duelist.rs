use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, up to one target creature gets -2/-0 until end of turn. Its controller mills two cards." (CR
/// 611.2a, 701.17a): one ability with one target, so when the target is illegal as it resolves neither sentence happens and no
/// player mills (the ruling of 2020-09-25; CR 608.2b). Its controller is the target's controller as the ability resolves
/// (CR 608.2h), and with no creature chosen nothing happens.
fn target_creature_gets_minus_2_0_and_its_controller_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, -2, 0);
    g.end_sentence();
    let controller = g.controller(creature);
    g.mill(controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_creature_gets_minus_2_0_and_its_controller_mills_two,
        "When this creature enters, up to one target creature gets -2/-0 until end of turn. Its controller mills two cards.",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::ZULAPORT_DUELIST
};
