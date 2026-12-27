use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

const PAY_FOR_FLYING: Question = Question::new("Pay", "pay {cost}?", "If you do, the target creature gains flying until end of turn", "Pay {cost}", "Don't pay");

/// "You may pay {C}. If you do, another target creature gains flying until end of turn" (CR 118.12, 107.4c, 611.2a): the target is
/// chosen as the ability is put on the stack, the payment made as it resolves.
fn may_pay_for_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{C}"), &PAY_FOR_FLYING)? {
        effects::first_target_gains_flying(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        THIS_ATTACKS,
        may_pay_for_flying,
        "Whenever this creature attacks, you may pay {C}. If you do, another target creature gains flying until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::GRAVITY_NEGATOR
};
