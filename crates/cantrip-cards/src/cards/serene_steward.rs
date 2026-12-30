use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to put a +1/+1 counter on the target creature?", "", "Pay {cost}", "Don't pay");

/// "Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on target creature." (CR 603.2, 118.12, 122.1): the
/// target was chosen when the trigger went on the stack (CR 603.3d), and the payment is offered as it resolves. The counter goes on
/// the target only if the payment is made, by `effects::plus_one_counter_on_target`.
fn may_pay_w_then_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::mana(mana("{W}")), &PAY)? {
        effects::plus_one_counter_on_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        may_pay_w_then_counter_on_target,
        "Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SERENE_STEWARD
};
