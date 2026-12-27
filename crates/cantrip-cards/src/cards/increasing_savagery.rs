use cantrip_api::*;
use cantrip_mechanics::{flashback, targets, zone_cast_from};
use cantrip_oracle as oracle;

/// "Put five +1/+1 counters on target creature. If this spell was cast from a graveyard, put ten +1/+1 counters on that creature
/// instead." (CR 122.1, 601.2c; CR 601.2a for the zone it was cast from). The first target is still legal on resolution, or nothing
/// is put. Flashback {5}{G}{G} (CR 702.34a).
fn increasing_savagery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let n = if zone_cast_from(g, item.object) == Some(ZoneKind::Graveyard) { 10 } else { 5 };
    g.add_counters(creature, CounterKind::PlusOne, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], increasing_savagery),
    ways: &[flashback::way(cost("{5}{G}{G}"), "Flashback {5}{G}{G}")],
    ..oracle::INCREASING_SAVAGERY
};
