use cantrip_api::*;
use cantrip_mechanics::{counters, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Move any number of +1/+1 counters from other permanents you control onto this creature." (CR 122.5, 608.2d): from any number of them,
/// chosen as this resolves. Once this creature has left there is nothing to put them on, and nothing moves.
fn take_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !is_live(g, item.object) {
        return Ok(());
    }
    let mut pools: Vec<CounterPool> = Vec::new();
    for object in g.permanents_of(item.controller) {
        let count = g.obj(object).counters(CounterKind::PlusOne);
        if object != item.object && count > 0 {
            pools.push(CounterPool { object, kind: CounterKind::PlusOne, count: count as u32 });
        }
    }
    counters::move_any_number_of(g, item, pools, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        take_plus_one_counters,
        "When this creature enters, move any number of +1/+1 counters from other permanents you control onto this creature.",
    )],
    ..oracle::AETHERBORN_MARAUDER
};
