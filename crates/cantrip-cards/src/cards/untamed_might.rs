use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn." One instruction; X is the value paid for {X}, fixed as the spell is cast.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.x as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::UNTAMED_MIGHT };
