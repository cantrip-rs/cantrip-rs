use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, hand, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards. You gain 3 life for each land card discarded this way." (CR 701.9b, 119.3): the target's
/// choice of two, discarded together; the life is gained for the land cards among them, by the record of their discard
/// (`hand::discarded_chars`), so a card put into a hidden zone unrevealed instead is no land card (CR 701.9c). Nothing happens if the
/// target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let chosen = choose_from_hand(g, player, item.object, 2)?;
    let discarded = g.discard_together(&chosen);
    let lands = discarded.iter().filter(|&&card| hand::discarded_chars(&*g, card).is_some_and(|c| c.is(CardType::Land))).count() as i32;
    g.gain_life(item.controller, 3 * lands);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::GERRARDS_VERDICT };
