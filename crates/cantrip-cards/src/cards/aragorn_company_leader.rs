use cantrip_api::*;
use cantrip_mechanics::{choose, history, targets, the_ring};
use cantrip_oracle as oracle;

const COUNTERS: [CounterKind; 4] = [CounterKind::FirstStrike, CounterKind::Vigilance, CounterKind::Deathtouch, CounterKind::Lifelink];

/// "Put your choice of a counter from among first strike, vigilance, deathtouch, and lifelink on Aragorn" (CR 122.1b, 608.2d).
fn put_your_choice_of_a_counter_on_aragorn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let labels = (0..COUNTERS.len() as u8).map(|n| Label::Card(card, n)).collect();
    let chosen = choose::one_of(g, item.controller, item.object, labels)?;
    g.add_counters(item.object, COUNTERS[chosen as usize], 1);
    Ok(())
}

/// "Whenever you put one or more counters on Aragorn" (CR 603.2c, 122.6), those he enters with included. The game records each kind put
/// as an event of its own; `sums_per_subject` makes one trigger of those put together, counting them in `data[0]`, with `data[1]` the
/// place in the history where they begin (the events are recorded after the triggers are found).
fn you_put_counters_on_this(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::CountersPut { object, amount, by, .. } if object == me.source && by == me.controller && amount > 0 => {
            Some(Fired { subject: Target::Object(object), data: [1, q.history().head()] })
        }
        _ => None,
    }
}

/// "Put one of each of those kinds of counters on up to one other target creature" (CR 608.2b, 122.1): the kinds put on Aragorn in the
/// event that triggered this, one counter of each however many of it he got, put on together. They need not be on him any more.
fn put_one_of_each_of_those_kinds_on_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut kinds: Vec<CounterKind> = Vec::new();
    for (_, kind, _) in history::counters_put_together(g, item, |by| by == item.controller) {
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    let counters: Vec<(ObjectId, CounterKind, i32)> = kinds.into_iter().map(|kind| (creature, kind, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["First strike counter", "Vigilance counter", "Deathtouch counter", "Lifelink counter"],
    abilities: &[
        triggered(
            the_ring::RING_TEMPTS_YOU_CHOOSING_ANOTHER,
            put_your_choice_of_a_counter_on_aragorn,
            "Whenever the Ring tempts you, if you chose a creature other than Aragorn as your Ring-bearer, put your choice of a counter from among first strike, vigilance, deathtouch, and lifelink on Aragorn.",
        ),
        triggered(
            when_asked(EventMask::COUNTERS, you_put_counters_on_this),
            put_one_of_each_of_those_kinds_on_the_target,
            "Whenever you put one or more counters on Aragorn, put one of each of those kinds of counters on up to one other target creature.",
        )
        .sums_per_subject()
        .targets(&[targets::OTHER_CREATURE.between(0, 1)]),
    ],
    ..oracle::ARAGORN_COMPANY_LEADER
};
