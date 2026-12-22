use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, pay X life. Target creature gets +X/+0 until end of turn." X is announced and the life
/// paid as the additional cost (CR 601.2b, 119.4), so X is the same number as the life paid; the pump is a fixed amount from then on.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = item.x as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, 0);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    // As an additional cost to cast this spell, pay X life (CR 601.2b, 119.4).
    additional_cost: Some(cantrip_api::pay_x_life()),
    ..oracle::HATRED
};
