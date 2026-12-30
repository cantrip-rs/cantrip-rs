use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature attacks you or a planeswalker you control, that creature's controller mills two cards." (CR 701.17a,
/// 508.1, 603.2): the attacking creature is the trigger's subject, and its controller, as the trigger resolves, mills two.
fn that_creatures_controller_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(creature);
    g.mill(controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        that_creatures_controller_mills_two,
        "Whenever a creature attacks you or a planeswalker you control, that creature's controller mills two cards.",
    )],
    ..oracle::RIDDLEKEEPER
};
