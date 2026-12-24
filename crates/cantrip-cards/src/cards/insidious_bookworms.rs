use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Pay", "pay {cost}?", "If you do, target player discards a card at random", "Pay {cost}", "Don't pay").no_default();

/// "When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random." (CR 118.12, 701.9b, 603.10a):
/// the target is chosen as the trigger goes on the stack, before the payment; declining or being unable to pay discards nothing.
fn pay_to_discard_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{B}"), &PAY)? {
        effects::target_player_discards_at_random::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, pay_to_discard_at_random, "When this creature dies, you may pay {1}{B}. If you do, target player discards a card at random.")
        .targets(&[targets::PLAYER])],
    ..oracle::INSIDIOUS_BOOKWORMS
};
