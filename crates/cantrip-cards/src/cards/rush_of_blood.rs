use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+0 until end of turn, where X is its power." X is its power as the spell resolves (CR 608.2h); a
/// negative power counts as 0 (CR 107.1b), so the creature is never shrunk.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.chars(creature).power.unwrap_or(0).max(0);
    instruction(g, |g| {
        pump(g, item.object, creature, x, 0);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::RUSH_OF_BLOOD };
