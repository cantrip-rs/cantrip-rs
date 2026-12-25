use cantrip_api::*;
use cantrip_mechanics::effects::return_first_target_to_hand;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to return the target creature to its owner's hand?", "", "Pay {cost}", "Don't pay");

/// "Whenever you cast a creature spell, you may pay {1}. If you do, return target creature to its owner's hand." (CR 603.3d,
/// 608.2b, 608.2d, 118.12): the target is chosen as the trigger goes on the stack; the payment is asked as it resolves, and the
/// creature returns only if it is still a legal target and the payment was made.
fn pay_then_return_target_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        return_first_target_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_SPELL_YOU_CAST,
        pay_then_return_target_to_hand,
        "Whenever you cast a creature spell, you may pay {1}. If you do, return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::EQUILIBRIUM
};
