use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on another permanent you control, if it's the first time +1/+1 counters have been
/// put on that permanent this turn" (CR 603.2, 603.4): asked of the turn's history (`history::first_time_counters_put_on_this_turn`),
/// whether or not this creature was on the battlefield then (its ruling). Being the first is a fact about the trigger event, so the
/// ability resolves however many more are put on that permanent meanwhile. A permanent is one on the battlefield (CR 109.2, 110.1): a
/// counter put on a card in another zone is put on no permanent. Triggers are collected as the event is recorded, so the object is
/// asked as the counters were put.
fn when_one_more_1_1_counters(
    q: &dyn Query,
    asker: &Asker,
    event: &Event,
) -> Option<Fired> {
    let Event::CountersPut { object, kind, amount, .. } = event else { return None };
    let id = *object;
    if *kind == CounterKind::PlusOne
        && asker.source != id
        && q.is_on_battlefield(id)
        && asker.controller == q.controller(id)
        && history::first_time_counters_put_on_this_turn(q.history(), id, Some(CounterKind::PlusOne))
    {
        return Some(Fired { subject: Target::Object(id), data: [*amount as u32, id.0] });
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
                when_asked(EventMask::COUNTERS, when_one_more_1_1_counters),
                effects::plus_one_counter_on_this,
                "Whenever one or more +1/+1 counters are put on another permanent you control, if it's the first time +1/+1 counters have been put on that permanent this turn, put a +1/+1 counter on this creature.",
            )
            .once_per_batch()
            .batch_by_data(),
    ],
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    ..oracle::BOTANICAL_BRAWLER
};
