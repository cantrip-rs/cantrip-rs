use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static PAY: Question = Question::new("Pay", "pay {cost}?", "If you do, target player discards a card", "Pay {cost}", "Don't pay").no_default();

/// "When this creature dies, you may pay {B}. If you do, target player discards a card." (CR 118.12, 701.9a, 603.10a): the target
/// is chosen as the trigger goes on the stack, before the payment; paying is doing it, so the discard follows, and declining or
/// being unable to pay discards nothing.
fn pay_to_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{B}"), &PAY)? {
        effects::target_player_discards::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, pay_to_discard, "When this creature dies, you may pay {B}. If you do, target player discards a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::DRAINPIPE_VERMIN
};
