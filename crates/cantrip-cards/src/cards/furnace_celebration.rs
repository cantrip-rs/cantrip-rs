use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("DealDamage", "pay {cost} to deal 2 damage to the target?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, this enchantment deals 2 damage to any target" (CR 118.12, 120.3): the target was chosen as the ability
/// went on the stack; whether to pay is chosen as it resolves (the ruling).
fn may_pay_to_deal_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        damage_target(g, item, 0, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_ANOTHER_PERMANENT,
        may_pay_to_deal_two,
        "Whenever you sacrifice another permanent, you may pay {2}. If you do, this enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FURNACE_CELEBRATION
};
