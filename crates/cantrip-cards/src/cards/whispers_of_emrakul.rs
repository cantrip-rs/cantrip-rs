use cantrip_api::*;
use cantrip_mechanics::{delirium, discard_at_random, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards a card at random. Delirium — If there are four or more card types among cards in your graveyard,
/// that player discards two cards at random instead." (CR 207.2c, 701.9b): delirium is asked as it resolves, when this spell
/// is still on the stack.
fn whispers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = if delirium(g, item.controller) { 2 } else { 1 };
    discard_at_random(g, player, count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], whispers), ..oracle::WHISPERS_OF_EMRAKUL };
