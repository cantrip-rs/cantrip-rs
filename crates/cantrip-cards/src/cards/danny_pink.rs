use cantrip_api::*;
use cantrip_mechanics::{effects, history, mentor, statics};
use cantrip_oracle as oracle;

/// "Whenever one or more counters are put on this creature for the first time each turn" (CR 122.6, 603.2c), as a trigger condition
/// about the creature that has the ability: counters of any kind, any number of them at once, when the turn's history holds none
/// put on this object before (`history::first_time_counters_put_on_this_turn`), whether or not it had this ability then.
fn first_counters_put_on_this_this_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, .. }
            if *object == me.source && history::first_time_counters_put_on_this_turn(q.history(), me.source, None) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Each creature's own controller draws for the ability it is given (CR 113.6, 613.1f), Danny Pink among them.
pub static CARD: CardDef = CardDef {
    abilities: &[mentor::MENTOR],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have \"Whenever one or more counters are put on this creature for the first time each turn, draw a card.\"",
    )],
    delayed: &[triggered(
        when_asked(EventMask::COUNTERS, first_counters_put_on_this_this_turn).for_the_first_time(),
        effects::draw_a_card,
        "Whenever one or more counters are put on this creature for the first time each turn, draw a card.",
    )],
    ..oracle::DANNY_PINK
};
