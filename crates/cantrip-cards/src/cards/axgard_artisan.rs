use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on this creature for the first time each turn" (CR 603.2, 122.6): a +1/+1
/// counter is put on it and no earlier +1/+1 counter was put on it this turn. The history asked
/// here holds the turn's earlier events; `for_the_first_time` makes several counters put on at once one trigger.
fn first_plus_one_counters_put_on_this_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, .. }
            if *object == me.source
                && !q
                    .history()
                    .select(EventQuery::kind(EventMask::COUNTERS).this_turn().object(me.source))
                    .any(|r| matches!(r.event, Event::CountersPut { kind: CounterKind::PlusOne, .. })) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, first_plus_one_counters_put_on_this_turn).for_the_first_time(),
        tokens::create_a_treasure,
        "Whenever one or more +1/+1 counters are put on this creature for the first time each turn, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::AXGARD_ARTISAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
