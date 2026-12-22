use cantrip_api::*;
use cantrip_mechanics::{triggers, unearth};
use cantrip_oracle as oracle;

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, tap {subject}", "Pay {cost}", "Don't pay").no_default();

/// "At the beginning of your upkeep, tap this creature unless you pay {3}." (CR 603.2, 118.12a, 701.26a): the payment is asked
/// (CR 608.2c), and a declined payment taps the Demolisher. The tap is not a cost, so the Demolisher stays on the battlefield.
fn tap_unless_pay_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{3}"), &PAY_QUESTION)? {
        g.tap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            tap_unless_pay_3,
            "At the beginning of your upkeep, tap this creature unless you pay {3}.",
        ),
        unearth::ability(mana("{6}{R}{R}"), "Unearth {6}{R}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::HEAVYWEIGHT_DEMOLISHER
};
