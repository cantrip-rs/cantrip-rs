use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards a card at random, then discards a card" (CR 701.9a-b): the opponent discards one card picked at random,
/// then chooses and discards one of the cards left in hand.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_at_random(g, player, 1);
    discard_chosen(g, player, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    ..oracle::STUPOR
};
