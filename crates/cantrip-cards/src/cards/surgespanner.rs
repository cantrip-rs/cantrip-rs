use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_BECOMES_TAPPED;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayToReturnPermanent",
    "pay {cost} to return the target permanent to its owner's hand?",
    "If you do, return the target permanent to its owner's hand",
    "Pay {cost}",
    "Don't pay",
);

/// "You may pay {1}{U}. If you do, return target permanent to its owner's hand." (CR 118.12, 603.3d): one ability, so its target
/// is chosen as it goes on the stack, before anyone knows whether the payment will be made. The payment is asked as it resolves,
/// which it does only if the target is still legal (CR 608.2b).
fn may_pay_to_return_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U}"), &PAY)? {
        effects::return_first_target_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        may_pay_to_return_first_target,
        "Whenever this creature becomes tapped, you may pay {1}{U}. If you do, return target permanent to its owner's hand.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::SURGESPANNER
};
