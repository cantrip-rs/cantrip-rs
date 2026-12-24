use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Draw a card if its power is 3 or greater. Otherwise, put two +1/+1 counters on it." (CR 603.6a, 608.2h, 122.1a, 121.1): the
/// creature that entered is the trigger's subject. Its power is read as the ability resolves; a creature that has left the
/// battlefield is read at the power it last had (CR 113.7a), and one that has left gets no counters (CR 400.7). The draw is for the trigger's controller whatever became of the creature.
fn draw_if_power_three_or_more_else_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if targets::power_or_last_known(g, creature) >= 3 {
        return effects::draw(g, item, 1);
    }
    g.add_counters(creature, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        draw_if_power_three_or_more_else_two_counters,
        "Whenever a creature you control enters, draw a card if its power is 3 or greater. Otherwise, put two +1/+1 counters on it.",
    )],
    ..oracle::TRIBUTE_TO_THE_WORLD_TREE
};
