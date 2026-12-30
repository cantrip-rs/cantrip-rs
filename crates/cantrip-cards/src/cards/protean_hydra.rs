use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, prevention};
use cantrip_oracle as oracle;

/// "Whenever a +1/+1 counter is removed from this creature" (CR 122.1, 603.2c): once for each, whatever removed it (the rulings).
fn plus_one_counters_removed_from_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersRemoved { object, kind: CounterKind::PlusOne, .. } if *object == source => Fired::PLAIN,
        _ => None,
    }
}

/// The Hydra gets them only while it is still the same permanent (CR 400.7), whoever controls it by then.
fn put_two_counters_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.add_counters(it, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    preventions: &[PreventionDef {
        hint: "prevents the damage, and removes that many +1/+1 counters",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(prevention::remove_that_many_plus_one_counters_from_this),
    }],
    abilities: &[triggered(
        when(EventMask::COUNTERS, plus_one_counters_removed_from_this).each_counter(),
        |g, item| {
            delayed::at_next_end_step(g, item, 0, Target::Object(item.object));
            Ok(())
        },
        "Whenever a +1/+1 counter is removed from this creature, put two +1/+1 counters on it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(put_two_counters_on_it, "Put two +1/+1 counters on it at the beginning of the next end step.")],
    ..oracle::PROTEAN_HYDRA
};
