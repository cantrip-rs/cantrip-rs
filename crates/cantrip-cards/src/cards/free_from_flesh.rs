use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. Put two oil counters on it" (CR 608.2c, 611.2a, 122.1): two sentences on the one target;
/// neither happens if it is no longer legal as the spell resolves (CR 608.2b).
fn pump_and_oil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    cantrip_mechanics::pump(g, item.object, creature, 2, 2);
    g.end_sentence();
    g.add_counters(creature, CounterKind::Oil, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_oil), ..oracle::FREE_FROM_FLESH };
