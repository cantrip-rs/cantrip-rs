use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may move any number of +1/+1 counters from this creature onto another target creature" (CR 122.5): the number is
/// chosen as this resolves, and none can be moved if the target is illegal or this has left (the ruling).
fn move_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let here = if g.is_on_battlefield(this) { g.obj(this).counters(CounterKind::PlusOne) } else { 0 };
    if here <= 0 {
        return Ok(());
    }
    let n = choose::number(g, item.controller, this, 0, here as u32, "How many +1/+1 counters to move onto the target creature")?;
    g.move_counters(this, creature, CounterKind::PlusOne, n as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        move_counters,
        "At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto another target creature.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::SCROUNGING_BANDAR
};
