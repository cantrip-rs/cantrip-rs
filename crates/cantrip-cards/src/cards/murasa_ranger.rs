use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayForTwoCounters", "pay {cost} to put two +1/+1 counters on this creature?", "", "Pay {cost}", "Don't");

/// "you may pay {3}{G}. If you do, put two +1/+1 counters on this creature" (CR 118.12): the payment is offered as the ability
/// resolves; the counters go on this creature only if it is paid.
fn may_pay_for_two_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{3}{G}"), &PAY)? {
        effects::two_plus_one_counters_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        may_pay_for_two_counters,
        "Landfall \u{2014} Whenever a land you control enters, you may pay {3}{G}. If you do, put two +1/+1 counters on this creature.",
    )],
    ..oracle::MURASA_RANGER
};
