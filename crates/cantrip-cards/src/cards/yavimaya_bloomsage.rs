use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature you control. Then if that creature has power 7 or greater, this creature becomes prepared."
/// (CR 122.1a, 608.2c, 723.3a): the power is read after the counter; with the target illegal nothing happens (CR 608.2b).
fn a_counter_then_maybe_prepared(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    if g.chars(creature).power.unwrap_or(0) >= 7 {
        g.become_prepared(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        a_counter_then_maybe_prepared,
        "At the beginning of your end step, put a +1/+1 counter on target creature you control. Then if that creature has power 7 or greater, this creature becomes prepared.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    prepare: Some(&crate::channel::CARD),
    ..oracle::YAVIMAYA_BLOOMSAGE
};
