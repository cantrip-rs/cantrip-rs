use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature
/// this turn" (CR 603.2, 603.4), a creature this ability's controller controls as the counters are put on it, entering with them
/// included (CR 122.6). A creature is a creature permanent (CR 109.2): the event's `types`, what it was as they were put, which a
/// card in another zone has none of - a void counter on a creature card in exile (Dauthi Voidwalker) or time counters on one
/// (Taigam, Master Opportunist) are put on no creature. The first time is asked of the turn's history, counters of every kind
/// (`history::first_time_counters_put_on_this_turn`): counters of several kinds put at once are one time, triggering it once
/// (CR 603.2c), and once for each creature they are put on. Being the first is a fact about the trigger event, so the ability
/// resolves however many more are put on that creature meanwhile; the counter it puts is a later time and does not trigger it again.
fn counters_put_on_a_creature_you_control_first_time(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, types, .. }
            if types.has(CardType::Creature)
                && q.controller(*object) == me.controller
                && history::first_time_counters_put_on_this_turn(q.history(), *object, None) =>
        {
            Some(Fired { subject: Target::Object(*object), data: [0, object.0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, counters_put_on_a_creature_you_control_first_time),
        // "Put a +1/+1 counter on that creature": not on one that has left the battlefield, a new object (CR 400.7).
        effects::plus_one_counter_on_that_permanent,
        "Whenever one or more counters are put on a creature you control, if it's the first time counters have been put on that creature this turn, put a +1/+1 counter on that creature.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::STALWART_SUCCESSOR
};
