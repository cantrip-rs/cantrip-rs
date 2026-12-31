use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a creature you control mutates" (CR 702.140d): a mutating creature spell of this card's controller merged with a
/// creature this card's controller controls, as it resolved. The subject is the creature it merged with (CR 702.140c).
fn creature_you_control_mutates(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::Mutated { permanent, .. } = *event else { return None };
    if q.controller(permanent) != q.controller(source) {
        return None;
    }
    Fired::about(Target::Object(permanent))
}

/// "Put a +1/+1 counter on that creature and you gain 2 life." Both happen even if the counter cannot be put (the ruling on the
/// card): the life is gained whatever happened to the creature.
fn counter_on_that_creature_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        g.add_counters_together(&[(creature, CounterKind::PlusOne, 1)]);
    }
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::MUTATED, creature_you_control_mutates),
        counter_on_that_creature_and_gain_two,
        "Whenever a creature you control mutates, put a +1/+1 counter on that creature and you gain 2 life.",
    )],
    ..oracle::ESSENCE_SYMBIOTE
};
