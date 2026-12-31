use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::plus_one_counters_put_on_a_creature_you_control};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on another creature you control" (CR 122.6, 603.2c): the shared trigger
/// (`plus_one_counters_put_on_a_creature_you_control`, one per creature the counters went on), narrowed to a creature other than
/// this one. Counters put on this creature itself do not trigger it.
fn plus_one_counters_put_on_another_creature(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    plus_one_counters_put_on_a_creature_you_control(q, asker, event).filter(|fired| fired.subject.object().is_some_and(|id| id != asker.source))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, plus_one_counters_put_on_another_creature),
        effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "Whenever one or more +1/+1 counters are put on another creature you control, you may put a +1/+1 counter on this creature.",
    )
    .sums_per_subject()],
    ..oracle::ENDURING_SCALELORD
};
