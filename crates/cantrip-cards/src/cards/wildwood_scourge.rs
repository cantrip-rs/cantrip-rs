use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::plus_one_counters_put_on_a_creature_you_control;
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on another non-Hydra creature you control" (CR 122.6, 603.2c): the shared
/// trigger (`plus_one_counters_put_on_a_creature_you_control`, one per creature the counters went on, however many, entering
/// with them included), narrowed to a creature other than this one that is not a Hydra. "Non-Hydra" reads the Hydra word,
/// which a text-changing effect can change (CR 612.2).
fn plus_one_counters_put_on_another_non_hydra(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    plus_one_counters_put_on_a_creature_you_control(q, asker, event).filter(|fired| {
        fired.subject.object().is_some_and(|id| id != asker.source && !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Hydra)))
    })
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, plus_one_counters_put_on_another_non_hydra),
        effects::plus_one_counter_on_this,
        "Whenever one or more +1/+1 counters are put on another non-Hydra creature you control, put a +1/+1 counter on this creature.",
    )
    .sums_per_subject()],
    ..oracle::WILDWOOD_SCOURGE
};
