use cantrip_api::*;
use cantrip_mechanics::{pump, triggers};
use cantrip_oracle as oracle;

/// "It gets +1/+0 until end of turn for each other attacking creature" (CR 608.2h, 611.2c): counted as the ability resolves.
fn grow_for_each_other_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().attackers.iter().filter(|a| a.id != item.object).count() as i32;
    pump(g, item.object, item.object, count, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow_for_each_other_attacker,
        "Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking creature.",
    )],
    ..oracle::RAMPAGING_CLASSMATE
};
