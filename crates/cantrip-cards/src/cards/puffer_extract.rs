use cantrip_api::*;
use cantrip_mechanics::{delayed, targets};
use cantrip_oracle as oracle;

/// "{X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy it at the beginning of the next end step." (CR 608.2, 611.2a).
fn pump_and_mark(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = i32::try_from(item.x).unwrap_or(i32::MAX);
    cantrip_mechanics::pump(g, item.object, creature, x, x);
    g.end_sentence();
    delayed::at_next_end_step_about(g, item, 0, &[creature]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), pump_and_mark,
        "{X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy it at the beginning of the next end step.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::destroy_carried, "Destroy it at the beginning of the next end step.")],
    ..oracle::PUFFER_EXTRACT
};
