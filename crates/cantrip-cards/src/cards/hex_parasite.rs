use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "{X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this creature gets +1/+0 until end
/// of turn." (CR 107.3, 122.1, 608.2d, 611.2a): the number removed is chosen as the ability resolves, from none up to X, and that
/// many +1/+0 effects are put on this creature. An illegal target removes nothing and pumps nothing (CR 608.2b).
fn remove_up_to_x_counters_then_pump_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let removed = g.remove_counters_up_to(item.controller, item.object, permanent, u32::from(item.x))?;
    pump(g, item.object, item.object, removed as i32, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B/P}"),
        remove_up_to_x_counters_then_pump_this,
        "{X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this creature gets +1/+0 until end of turn.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::HEX_PARASITE
};
