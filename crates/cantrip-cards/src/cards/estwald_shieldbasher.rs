use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} so that it gains indestructible until end of turn?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of turn." (CR 508.1m,
/// 608.2d, 702.12a, 611.2a): the payment is chosen as the ability resolves, and the creature gains indestructible only if it
/// was paid.
fn pay_for_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        effects::gain_indestructible_until_end_of_turn(g, item.object, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_for_indestructible,
        "Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of turn.",
    )],
    ..oracle::ESTWALD_SHIELDBASHER
};
