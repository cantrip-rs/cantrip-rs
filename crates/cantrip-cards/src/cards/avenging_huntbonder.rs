use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Put a double strike counter on another target attacking creature": a permanent with a double strike counter has double strike.
fn double_strike_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::DoubleStrike, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        double_strike_counter_on_target,
        "Whenever this creature attacks, put a double strike counter on another target attacking creature.",
    )
    .targets(&[targets::ANOTHER_ATTACKING_CREATURE])],
    ..oracle::AVENGING_HUNTBONDER
};
