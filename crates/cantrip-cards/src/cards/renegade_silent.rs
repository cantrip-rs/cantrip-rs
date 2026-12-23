use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, goad up to one target creature you don't control and put a +1/+1 counter on this
/// creature. This creature phases out." The goad (CR 701.15a) lasts until your next turn, and only if a creature was
/// chosen (CR 601.2c, 115.1). The counter goes on this creature and it phases out whether or not that happened, since the
/// sentences do not depend on the target (CR 702.26b).
fn goad_then_counter_then_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        goad::goad(g, item, creature);
    }
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.phase_out(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        goad_then_counter_then_phase_out,
        "At the beginning of your end step, goad up to one target creature you don't control and put a +1/+1 counter on this creature. This creature phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    ..oracle::RENEGADE_SILENT
};
