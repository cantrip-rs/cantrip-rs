use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That creature's controller loses 2 life and you gain 2 life." (CR 119.3, CR 119.4, CR 608.2h): the blocking creature's
/// controller as this resolves, or its last one if it has left.
fn that_creatures_controller_loses_2_and_you_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.lose_life(g.controller(creature), 2);
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        that_creatures_controller_loses_2_and_you_gain_2,
        "Whenever this creature becomes blocked by a creature, that creature's controller loses 2 life and you gain 2 life.",
    )],
    ..oracle::GLOOM_SOWER
};
