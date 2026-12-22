use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn, where X is 7 minus the number of cards in that creature's controller's hand."
/// X is read as the spell resolves (CR 608.2h) from the hand of the creature's controller, not the caster's. A hand of more than
/// seven cards makes X negative, which counts as 0 (CR 107.1b), so the creature is not pumped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    let x = (7 - cards_in_hand(g, controller) as i32).max(0);
    instruction(g, |g| {
        pump(g, item.object, creature, -x, -x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::FLUNK };
