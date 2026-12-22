use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/-X until end of turn, where X is the number of cards in your hand." One instruction; the hand is
/// counted as the spell resolves (CR 608.2h), with this spell no longer in it. A count is never negative.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = cards_in_hand(g, item.controller) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, -x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::WARPED_PHYSIQUE };
