use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Another creature, if it's not a Kree" (CR 603.4), as the creature is, or last was on the battlefield (CR 608.2h); the word Kree is
/// read through this card's text (CR 612.2).
fn is_not_a_kree(q: &dyn Query, source: ObjectId, creature: ObjectId) -> bool {
    !q.chars(creature).has_subtype(q.words(source).subtype(Subtype::Kree))
}

/// "Whenever you put one or more counters on another creature" (CR 603.2c, 122.6), those it enters with included. The game records each
/// kind put as an event of its own; `sums_per_subject` makes one trigger for each creature of those put together, counting them in
/// `data[0]`, with `data[1]` the place in the history where they begin (the events are recorded after the triggers are found).
fn you_put_counters_on_another_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersPut { object, amount, by, types, .. }
            if object != me.source && by == me.controller && amount > 0 && types.has(CardType::Creature) && is_not_a_kree(q, me.source, object) =>
        {
            Some(Fired { subject: Target::Object(object), data: [1, q.history().head()] })
        }
        _ => None,
    }
}

const PUT_THE_SAME: Question = Question::new("PutCounters", "put the same number and kind of counters on {source}?", "", "Put them", "Don't");

/// "You may put the same number and kind of counters on Captain Marvel" (CR 122.1, 608.2h): every kind put on the creature in the event
/// that triggered this, as many of each as were put, all of them together. They need not be on the creature any more.
fn put_the_same_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !targets::permanent(g, item.object) || !is_not_a_kree(g, item.object, creature) {
        return Ok(());
    }
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_THE_SAME))? {
        return Ok(());
    }
    let [kinds_put, first] = item.data;
    let records = g.history().all().iter().skip(first as usize);
    let put = records.filter_map(|r| match r.event {
        Event::CountersPut { object, kind, amount, by, .. } if object == creature && by == item.controller && amount > 0 => Some((item.object, kind, amount as i32)),
        _ => None,
    });
    let counters: Vec<(ObjectId, CounterKind, i32)> = put.take(kinds_put as usize).collect();
    g.add_counters_together(&counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, you_put_counters_on_another_creature),
        put_the_same_counters_on_this,
        "Whenever you put one or more counters on another creature, if it's not a Kree, you may put the same number and kind of counters on Captain Marvel.",
    )
    .sums_per_subject()],
    ..oracle::CAPTAIN_MARVEL_APEX_AVENGER
};
