use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. It phases out." (CR 122.1, 702.26b, 608.2c): the counter is put first, and stays on
/// it while it is phased out (CR 702.26d).
fn slip_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    g.phase_out(&[creature]);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], slip_out), ..oracle::SLIP_OUT_THE_BACK };
