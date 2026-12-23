use cantrip_api::*;
use cantrip_mechanics::{clash, discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Clash with an opponent. If you win, target player discards two cards. Otherwise, that player discards a card" (CR 701.9, 701.30).
/// The target is read before the clash, and the opponent clashed with need not be that player.
fn clash_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let count = if clash::with_an_opponent(g, item)?.won { 2 } else { 1 };
    discard_chosen(g, player, item.object, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], clash_then_discard), ..oracle::PULLING_TEETH };
