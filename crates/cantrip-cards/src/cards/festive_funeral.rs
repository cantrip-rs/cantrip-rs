use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard." X is counted in the caster's
/// graveyard as the spell resolves (CR 608.2h, 109.5: "your"); a count is never negative, so no clamp is needed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.state().zone(Zone::graveyard(item.controller)).len() as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, -x, -x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::FESTIVE_FUNERAL };
