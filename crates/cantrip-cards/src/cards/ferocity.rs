use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature blocks or becomes blocked" (CR 509.3a, 509.3c): it blocks, or it becomes a blocked creature, once
/// however many creatures are in the block. The creature is the trigger's subject, the "it" the counter goes on.
fn enchanted_creature_blocks_or_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let creature = q.attached_to(asker.source)?;
    match event {
        Event::BecameBlocked { attacker } if *attacker == creature => Fired::about(Target::Object(creature)),
        _ => triggers::this_blocks(q, creature, event),
    }
}

/// "You may put a +1/+1 counter on it" (CR 122.1, 608.2d): asked of this Aura's controller as the ability resolves, for the creature
/// that blocked or became blocked, wherever the Aura is by then. A creature that has left is a new object (CR 400.7), so nothing is
/// asked and nothing is put.
fn may_put_a_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if g.is_on_battlefield(creature) && effects::ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 1))? {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, enchanted_creature_blocks_or_becomes_blocked),
        may_put_a_counter_on_it,
        "Whenever enchanted creature blocks or becomes blocked, you may put a +1/+1 counter on it.",
    )],
    ..oracle::FEROCITY
};
