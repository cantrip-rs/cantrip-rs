use cantrip_api::*;
use cantrip_mechanics::{effects, history::times_tapped_this_turn, statics};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes tapped for the first time during each of your turns" (CR 701.26a, 603.2), by any means: on its
/// controller's turn, and only if it was not tapped before in the turn, by the turn's own history. A creature that was tapped before it
/// had this ability gets no counter for the second time.
fn this_becomes_tapped_for_the_first_time_on_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. }
            if *permanent == me.source && q.state().turn.active == me.controller && times_tapped_this_turn(q, *permanent) == 0 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::TAPPED, this_becomes_tapped_for_the_first_time_on_your_turn).for_the_first_time(),
        effects::plus_one_counter_on_this,
        "Whenever this creature becomes tapped for the first time during each of your turns, put a +1/+1 counter on it.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have \"Whenever this creature becomes tapped for the first time during each of your turns, put a +1/+1 counter on it.\"",
    )],
    ..oracle::TALE_OF_KATARA_AND_TOPH
};
