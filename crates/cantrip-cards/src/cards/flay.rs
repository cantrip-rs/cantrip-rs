use cantrip_api::*;
use cantrip_mechanics::{discard_at_random, targets};
use cantrip_oracle as oracle;

static PAY_ONE: Question = Question::new(
    "Pay",
    "pay {cost} to avoid discarding another card?",
    "If you decline, discard another card at random",
    "Pay {cost}",
    "Decline",
);

/// "Target player discards a card at random. Then that player discards another card at random unless they pay {1}." (CR 701.9b,
/// 118.12): the second discard happens only if the player declines to pay, and is asked only while a card is left in hand to
/// discard (CR 608.2d). Nothing happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_at_random(g, player, 1);
    if !g.state().zone(Zone::hand(player)).is_empty() && !g.may_pay(g.item_asker(item, player), item.object, cost("{1}"), &PAY_ONE)? {
        discard_at_random(g, player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::FLAY };
