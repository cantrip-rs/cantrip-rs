use cantrip_api::*;
use cantrip_mechanics::{amplify, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn for each +1/+1 counter on this creature" (CR 611.2a, 608.2h): the counters are
/// counted once, as the ability resolves - on the Crawler as it last was on the battlefield if it has left (CR 113.7a).
fn target_creature_gets_one_for_each_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    pump(g, item.object, creature, counters, counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<1>),
    abilities: &[ability(
        TAP,
        target_creature_gets_one_for_each_counter,
        "{T}: Target creature gets +1/+1 until end of turn for each +1/+1 counter on this creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CANOPY_CRAWLER
};
