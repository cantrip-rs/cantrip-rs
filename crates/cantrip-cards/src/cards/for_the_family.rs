use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If you control four or more creatures, that creature gets +4/+4 until end of turn
/// instead." (CR 611.2a, 608.2c): your creatures are counted as the spell resolves; either way it is one pump.
fn pump_by_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let size = if creatures_you_control(g, item.controller) >= 4 { 4 } else { 2 };
    pump(g, item.object, creature, size, size);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_by_creatures_you_control), ..oracle::FOR_THE_FAMILY };
