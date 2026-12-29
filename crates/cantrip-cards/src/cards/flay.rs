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
/// 118.12a): the second discard happens only if the player doesn't pay, and they may pay with no card left to discard too. Nothing
/// happens if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_at_random(g, player, 1);
    if !g.may_pay(g.item_asker(item, player), item.object, cost("{1}"), &PAY_ONE)? {
        discard_at_random(g, player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::FLAY };
