use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the number of lands you control." One instruction; the lands are
/// counted as the spell resolves (CR 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = lands_you_control(g, item.controller) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::STRENGTH_OF_CEDARS };
