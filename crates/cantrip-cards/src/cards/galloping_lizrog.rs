use cantrip_api::*;
use cantrip_mechanics::{counters, triggers};
use cantrip_oracle as oracle;

/// "You may remove any number of +1/+1 counters from among creatures you control. If you do, put twice that many +1/+1
/// counters on this creature." (CR 122.1, 608.2c-d): all while resolving, and removed even once this creature has left
/// (the ruling), when no counter is put.
fn move_twice_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let pools: Vec<CounterPool> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .filter_map(|object| {
            let count = g.obj(object).counters(CounterKind::PlusOne);
            (count > 0).then_some(CounterPool { object, kind: CounterKind::PlusOne, count: count as u32 })
        })
        .collect();
    let removed = counters::remove_any_number(g, item, pools)?;
    g.end_sentence();
    if removed > 0 {
        g.add_counters(item.object, CounterKind::PlusOne, 2 * removed);
    }
    Ok(())
}

/// Trample is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        move_twice_that_many,
        "When this creature enters, you may remove any number of +1/+1 counters from among creatures you control. If you do, put twice that many +1/+1 counters on this creature.",
    )],
    ..oracle::GALLOPING_LIZROG
};
