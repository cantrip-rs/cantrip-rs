use cantrip_api::pay::PayRule;
use cantrip_api::*;
use cantrip_mechanics::{counters, pump, targets};
use cantrip_oracle as oracle;

/// "Remove all +1/+1 counters from this creature" as a cost (CR 118.3, 122.1): every one there is, with no number to announce.
/// With none on it the cost removes none, and is paid.
static REMOVE_ALL_PLUS_ONE_COUNTERS: PayRule = counters::remove_all_from_this::<{ CounterKind::PlusOne as usize }>(|_, _| "Remove all +1/+1 counters".into());

/// "Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's power" (CR 122.1, 608.2h): X is the power the sacrificed
/// creature last had on the battlefield (CR 113.7a), a negative power giving zero (CR 107.1b). If Vish Kal itself was the creature
/// sacrificed it is no longer on the battlefield, and no counter goes on it (CR 400.7).
fn put_counters_equal_to_sacrificed_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = match g.cost_objects(item).first().copied() {
        Some(creature) => targets::power_or_last_known(g, creature).max(0),
        None => 0,
    };
    g.add_counters(item.object, CounterKind::PlusOne, x);
    Ok(())
}

/// "Target creature gets -1/-1 until end of turn for each +1/+1 counter removed this way" (CR 611.2a, 608.2h): the counters Vish Kal
/// had as its last ability was activated (`counted`), all of which its cost removed. Nothing if the target is no longer legal (CR 608.2b).
fn target_creature_gets_minus_one_for_each_counter_removed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.counted as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            sacrifice(1, targets::filters::creature),
            put_counters_equal_to_sacrificed_power,
            "Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the sacrificed creature's power.",
        ),
        ability(
            part(&REMOVE_ALL_PLUS_ONE_COUNTERS, 1),
            target_creature_gets_minus_one_for_each_counter_removed,
            "Remove all +1/+1 counters from Vish Kal: Target creature gets -1/-1 until end of turn for each +1/+1 counter removed this way.",
        )
        .targets(&[targets::CREATURE])
        .counted_by(counters::on_this::<{ CounterKind::PlusOne as usize }>),
    ],
    ..oracle::VISH_KAL_BLOOD_ARBITER
};
