use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws cards equal to the number of cards in their hand, then discards that many cards." The number is the
/// player's hand as the spell resolves, before the draw, and is the number for both (CR 608.2h).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = cards_in_hand(g, player) as u32;
    effects::player_draws_then_discards(g, player, item.object, count, count)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::LAQUATUSS_CREATIVITY };
