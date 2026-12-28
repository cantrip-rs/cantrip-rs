use cantrip_api::*;
use cantrip_mechanics::{double, targets};
use cantrip_oracle as oracle;

/// "Double the power of target creature until end of turn." (CR 701.10a-c, 608.2h): +X/+0 for the power it has as this
/// resolves, or -X/-0 for a negative one. Nothing happens if the target is no longer legal (CR 608.2b).
fn double_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    double::power(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], double_power), ..oracle::UNLEASH_FURY };
