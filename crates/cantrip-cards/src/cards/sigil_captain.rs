use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

fn is_one_one(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.power == Some(1) && chars.toughness == Some(1)
}

/// "Whenever a creature you control enters, if that creature is 1/1" (CR 603.4, 603.6a): one that isn't 1/1 as it enters triggers
/// nothing. The creature is the trigger's subject.
fn a_one_one_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    is_one_one(q, creature).then_some(fired)
}

/// "Put two +1/+1 counters on it" (CR 603.4, 122.1a): "if" is asked again as the ability resolves, so a 1/1 that has grown by then
/// gets nothing.
fn two_counters_if_it_is_still_one_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && is_one_one(g, creature)
    {
        g.add_counters(creature, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_one_one_you_control_enters),
        two_counters_if_it_is_still_one_one,
        "Whenever a creature you control enters, if that creature is 1/1, put two +1/+1 counters on it.",
    )],
    ..oracle::SIGIL_CAPTAIN
};
